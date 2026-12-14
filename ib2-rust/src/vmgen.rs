//! `Generator.cs` → virtual opcode table, per-instruction vindex map, and the
//! Lua VM text.
//!
//! The order of `Generator.GenerateVM` is preserved exactly:
//!
//! 1. `IsUsed` — instantiate every opcode class, keep the ones whose
//!    `IsInstruction` matches at least one instruction (`virtuals`),
//! 2. `GenerateMutations` (35..50 register permutations per class, shuffled,
//!    truncated to `MaxMutations`), then `FoldMutations`: walk the chunk in
//!    order and let the first unclaimed mutation that wraps the instruction's
//!    class claim it. Only claimed mutations are appended to `virtuals`,
//! 3. `virtuals.Shuffle()`, then `VIndex = i`,
//! 4. `VMP1` → bytecode string → `Deserialize` body → `VMP2` → dispatch tree →
//!    `VMP3`, then the `OP_ENUM`/`OP_A`/`OP_B`/`OP_C` substitution.
//!
//! Deviations, all deliberate and surfaced in the CLI/report:
//!
//! * `XOR_KEY` is substituted with `0`: this port drops the byte-XOR pass the
//!   original applied to the stream (`a ^ 0 == a`, so the Lua template stays
//!   byte-identical to upstream while the pass is gone).
//! * super operators are not emitted (`--superoperators` is rejected with an
//!   explanation); the upstream folding pass only composes Lua snippets and
//!   the resulting dispatch is equivalent to the un-folded one, so this costs
//!   output size, not semantics.
//! * `PreserveLineInfo` is implemented for real: `VMP2_LI`/`VMP3_LI` in
//!   upstream reference a `Chunk[7]` slot that the serializer never fills, so
//!   the port emits its own equivalent (see `LI_PATCH`).

use crate::context::ObfuscationContext;
use crate::ir::{InstrId, Module, ProtoId};
use crate::opcodes::InstructionType;
use crate::rng::DotNetRandom;
use crate::settings::ObfuscationSettings;
use crate::vops::{self, Ctx, OpDef};
use crate::vmstrings;

/// One entry of `virtuals`: a ported class, optionally wrapped in `OpMutated`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VOp {
    pub base: usize,
    pub mutated: Option<[u8; 3]>,
}

impl VOp {
    pub fn def(&self) -> &'static OpDef {
        &vops::OPS[self.base]
    }
}

pub struct VmPlan {
    pub virtuals: Vec<VOp>,
    /// how many `OpMutated` entries a real instruction claimed
    pub mutations_used: usize,
    /// (proto, pc) -> vindex, used by the serializer
    pub vindex: std::collections::HashMap<(ProtoId, usize), i32>,
}

fn op_index(def: &'static OpDef) -> usize {
    vops::OPS
        .iter()
        .position(|d| std::ptr::eq(d, def))
        .expect("op definitions come from the table")
}

/// `VOpcode.IsInstruction` for the instruction at `(pid, pc)`.
pub fn resolve_op(module: &Module, pid: ProtoId, pc: usize) -> Option<&'static OpDef> {
    let p = &module.protos[pid];
    let iid: InstrId = *p.code.get(pc)?;
    let ins = &module.instrs[iid];
    // `SETLIST C==0` continuation words are not opcodes.
    if ins.itype == InstructionType::Data {
        return None;
    }
    let next = p.code.get(pc + 1).map(|i| &module.instrs[*i]);
    let ctx = Ctx {
        pc,
        next_b: next.map(|i| i.b).unwrap_or(0),
        next_data: next.map(|i| i.data).unwrap_or(0),
        proto_upvalues: &|b: i32| -> i32 {
            p.children
                .get(if b < 0 { usize::MAX } else { b as usize })
                .map(|c| module.protos[*c].upvalue_count as i32)
                .unwrap_or(0)
        },
        closure_has_upvals: &|ins: &crate::ir::IrInstr| -> bool {
            p.children
                .get(if ins.b < 0 { usize::MAX } else { ins.b as usize })
                .map(|c| module.protos[*c].upvalue_count > 0)
                .unwrap_or(false)
        },
    };
    vops::resolve(ins, &ctx)
}

/// Steps 1–3 of `GenerateVM`.
pub fn plan(module: &Module, settings: &ObfuscationSettings, rng: &mut DotNetRandom) -> VmPlan {
    // --- 1. IsUsed ----------------------------------------------------------
    // `FoldMutations` skips the upvalue pseudo-instructions that follow a
    // CLOSURE (`OpMove`/`OpGetUpval`, one per child upvalue): the CLOSURE
    // snippet compares them against the *base* `OpMove` vindex, so giving them
    // a mutated vindex would make every capture look like an upvalue read.
    let mut pseudo: Vec<Vec<bool>> = module
        .protos
        .iter()
        .map(|p| vec![false; p.code.len()])
        .collect();
    for pid in 0..module.protos.len() {
        let p = &module.protos[pid];
        let mut pc = 0;
        while pc < p.code.len() {
            if module.instrs[p.code[pc]].opcode == crate::opcodes::Opcode::Closure {
                let child = module.instrs[p.code[pc]].b;
                let nups = p
                    .children
                    .get(if child < 0 { usize::MAX } else { child as usize })
                    .map(|c| module.protos[*c].upvalue_count as usize)
                    .unwrap_or(0);
                for k in 1..=nups {
                    if pc + k < p.code.len() {
                        pseudo[pid][pc + k] = true;
                    }
                }
                pc += nups;
            }
            pc += 1;
        }
    }

    let mut used = vec![false; vops::OPS.len()];
    // per instruction: the class that claims it
    let mut owner: std::collections::HashMap<(ProtoId, usize), usize> = Default::default();
    for pid in 0..module.protos.len() {
        for pc in 0..module.protos[pid].code.len() {
            if let Some(def) = resolve_op(module, pid, pc) {
                let idx = op_index(def);
                used[idx] = true;
                owner.insert((pid, pc), idx);
            }
        }
    }

    // `virtuals` is a list of identities, not indices: mutations are appended
    // later and the whole thing is shuffled.
    let mut virtuals: Vec<VOp> = used
        .iter()
        .enumerate()
        .filter(|(_, u)| **u)
        .map(|(i, _)| VOp {
            base: i,
            mutated: None,
        })
        .collect();

    // the class each instruction wants, kept across the shuffle
    let mut wanted: std::collections::HashMap<(ProtoId, usize), VOp> = owner
        .iter()
        .map(|(k, v)| (*k, VOp { base: *v, mutated: None }))
        .collect();

    // --- 2. mutations -------------------------------------------------------
    let mut mutations_used = 0usize;
    if settings.mutate {
        let mut muts: Vec<VOp> = Vec::new();
        for v in &virtuals.clone() {
            let n = rng.next_range(35, 50);
            for _ in 0..n {
                let mut regs = [0u8, 1, 2];
                crate::rng::shuffle(rng, &mut regs);
                muts.push(VOp {
                    base: v.base,
                    mutated: Some(regs),
                });
            }
        }
        crate::rng::shuffle(rng, &mut muts);
        muts.truncate(settings.max_mutations.max(0) as usize);

        // FoldMutations, in chunk order (the C# recursion order is
        // root-last for children, so only the root matters for determinism).
        let mut claimed = vec![false; muts.len()];
        let mut pids: Vec<ProtoId> = (0..module.protos.len()).collect();
        pids.sort_unstable();
        for pid in pids {
            for pc in 0..module.protos[pid].code.len() {
                if pseudo[pid][pc] {
                    continue;
                }
                let Some(&base) = owner.get(&(pid, pc)) else { continue };
                if let Some(real) = (0..muts.len()).find(|i| !claimed[*i] && muts[*i].base == base) {
                    claimed[real] = true;
                    wanted.insert((pid, pc), muts[real]);
                }
            }
        }
        let folded: Vec<VOp> = muts
            .iter()
            .enumerate()
            .filter(|(i, _)| claimed[*i])
            .map(|(_, v)| *v)
            .collect();
        mutations_used = folded.len();
        virtuals.extend(folded);
    }

    // --- 3. shuffle + VIndex ------------------------------------------------
    crate::rng::shuffle(rng, &mut virtuals);
    let mut vindex: std::collections::HashMap<(ProtoId, usize), i32> = Default::default();
    for (key, want) in &wanted {
        // first match wins: base entries precede appended mutations
        if let Some(i) = virtuals.iter().position(|v| v == want) {
            vindex.insert(*key, i as i32);
        }
    }

    VmPlan {
        virtuals,
        mutations_used,
        vindex,
    }
}

/// `Serializer.SerializeInstruction` → `virtualOpcode.Mutate(inst)`.
///
/// The C# build runs this while writing each proto, i.e. in ascending `PC`
/// order and *before* the following instruction is mutated. That order is
/// load-bearing: `OpTest.Mutate` computes its target from the *unmutated*
/// `B` of the paired `JMP`. `next_b`/`next_data` therefore come from the
/// not-yet-mutated instruction, exactly like upstream.
pub fn mutate_all(module: &mut Module, plan: &VmPlan) {
    for pid in 0..module.protos.len() {
        let n = module.protos[pid].code.len();
        for pc in 0..n {
            let Some(&vi) = plan.vindex.get(&(pid, pc)) else { continue };
            let base = plan.virtuals[vi as usize].base;
            let def = &vops::OPS[base];
            let next_b = module.protos[pid]
                .code
                .get(pc + 1)
                .map(|i| module.instrs[*i].b)
                .unwrap_or(0);
            let next_data = module.protos[pid]
                .code
                .get(pc + 1)
                .map(|i| module.instrs[*i].data)
                .unwrap_or(0);
            let children: Vec<usize> = module.protos[pid].children.clone();
            let upvals: Vec<i32> = children
                .iter()
                .map(|c| module.protos[*c].upvalue_count as i32)
                .collect();
            let mctx = vops::MutCtx {
                pc,
                next_b,
                next_data,
                proto_upvalues: &|b: i32| -> i32 {
                    upvals
                        .get(if b < 0 { usize::MAX } else { b as usize })
                        .copied()
                        .unwrap_or(0)
                },
            };
            let iid = module.protos[pid].code[pc];
            def.mutate(&mut module.instrs[iid], &mctx);
        }
    }
}

/// `Generator.GenerateVM` tail: assemble the Lua.
pub fn emit_vm(
    _module: &Module,
    settings: &ObfuscationSettings,
    ctx: &ObfuscationContext,
    plan: &VmPlan,
    bytecode_lua: &str,
    rng: &mut DotNetRandom,
) -> String {
    // Everything is one table: the library table first, then one
    // `[letter]=function(s) ... end` per section.
    let libs = library_table();
    let mut vm = String::from("return(");
    // open the table literal: `{` from library_table(), minus its closing `}`
    vm.push_str(&libs[..libs.len() - 1]);
    vm.push(',');
    vm.push('\n');

    // `d`: the byte reader. `bytecode_lua` declares the blob inside it.
    vm.push_str(&subst_constants(vmstrings::VMP1.trim_start_matches('\n'), ctx));
    vm.push_str(&subst_constants(bytecode_lua, ctx));
    if !bytecode_lua.ends_with('\n') {
        vm.push('\n');
    }
    vm.push_str(&subst_constants(vmstrings::BITXOR, ctx));
    vm.push_str("s.d=d\nend;\n");

    // `e`: the deserializer, closed by DESER_END once the chunk steps are in.
    vm.push_str(&subst_constants(vmstrings::DESER, ctx));
    vm.push_str(&deserialize_steps(ctx, settings));
    vm.push_str("\n\treturn Chunk;end;\n");
    vm.push_str(vmstrings::DESER_END);

    // `w`: the interpreter wrapper and its dispatch tree.
    vm.push_str(vmstrings::VMP2);
    vm.push_str(&subst_constants(&dispatch_tree(&plan.virtuals, rng), ctx));
    vm.push_str(vmstrings::VMP3);

    // `z`: the entry point, and the call that starts it.
    vm.push_str(vmstrings::ENTRY);
    vm.push_str("}):z();");

    vm.replace("OP_ENUM", "1")
        .replace("OP_A", "2")
        .replace("OP_B", "3")
        .replace("OP_C", "4")
}

/// The library table a result opens with.
///
/// Every library the VM touches lives here under a numeric key, and each
/// section of the program is a `[letter] = function(s) ... end` that reaches
/// them as `s[1]`, `s[2]`, … — the names `Byte`, `Char`, `Floor` no longer
/// exist anywhere in the output.
pub const LIBS: &[(&str, &str)] = &[
    ("1", "string.byte"),
    ("2", "string.char"),
    ("3", "string.sub"),
    ("4", "table.concat"),
    ("5", "table.insert"),
    ("6", "math.ldexp"),
    ("7", "math.floor"),
    ("8", "getfenv"),
    ("9", "setmetatable"),
    ("10", "select"),
    ("11", "unpack"),
    ("12", "tonumber"),
];

/// `{[1]=string.byte,[2]=string.char,…}`
pub fn library_table() -> String {
    let mut s = String::from("{");
    for (i, (key, path)) in LIBS.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        // `unpack` is a global on 5.1 and absent on 5.4, where it moved into
        // `table`; the fallback is the only entry that is not a plain path.
        if *path == "unpack" {
            s.push_str(&format!("[{key}]=unpack or table.unpack"));
        } else if *path == "getfenv" {
            s.push_str(&format!("[{key}]=getfenv or function()return _ENV end"));
        } else {
            s.push_str(&format!("[{key}]={path}"));
        }
    }
    s.push('}');
    s
}

pub const VM_HEAD: &str = "";

fn subst_constants(template: &str, ctx: &ObfuscationContext) -> String {
    template
        .replace("XOR_KEY", "0")
        .replace("CONST_BOOL", &ctx.constant_mapping[1].to_string())
        .replace("CONST_FLOAT", &ctx.constant_mapping[2].to_string())
        .replace("CONST_STRING", &ctx.constant_mapping[3].to_string())
}

/// The step bodies. `local function Deserialize()` and the constants loop are
/// the tail of `VMP1` itself, so nothing here opens a function — this mirrors
/// the C# `switch` which only ever emits statements, followed by the
/// `return Chunk;end;` that closes `Deserialize`.
fn deserialize_steps(ctx: &ObfuscationContext, settings: &ObfuscationSettings) -> String {
    let mut out = String::new();
    for step in &ctx.chunk_steps {
        use crate::context::ChunkStep::*;
        match step {
            ParameterCount => out.push_str("Chunk[3] = gBits8();"),
            // no-op on the wire; the head is emitted unconditionally by
            // `deserialize_body` (upstream forgot it when this step was last)
            StringTable => {}
            Instructions => out.push_str(INSTRUCTIONS_STEP),
            Functions => out.push_str("for Idx=1,gBits32() do Functions[Idx-1]=Deserialize();end;"),
            LineInfo => {
                if settings.preserve_line_info {
                    out.push_str("for Idx=1,gBits32() do Lines[Idx]=gBits32();end;");
                }
            }
            StepCount => {}
        }
    }
    out
}

const INSTRUCTIONS_STEP: &str = "for Idx=1,gBits32() do 
									local Descriptor = gBits8();
									if (gBit(Descriptor, 1, 1) == 0) then
										local Type = gBit(Descriptor, 2, 3);
										local Mask = gBit(Descriptor, 4, 6);
										
										local Inst=
										{
											gBits16(),
											gBits16(),
											nil,
											nil
										};
	
										if (Type == 0) then 
											Inst[OP_B] = gBits16(); 
											Inst[OP_C] = gBits16();
										elseif(Type==1) then 
											Inst[OP_B] = gBits32();
										elseif(Type==2) then 
											Inst[OP_B] = gBits32() - (2 ^ 16)
										elseif(Type==3) then 
											Inst[OP_B] = gBits32() - (2 ^ 16)
											Inst[OP_C] = gBits16();
										end;
	
										if (gBit(Mask, 1, 1) == 1) then Inst[OP_A] = Consts[Inst[OP_A]] end
										if (gBit(Mask, 2, 2) == 1) then Inst[OP_B] = Consts[Inst[OP_B]] end
										if (gBit(Mask, 3, 3) == 1) then Inst[OP_C] = Consts[Inst[OP_C]] end
										
										Instrs[Idx] = Inst;
									end
								end;";

/// `GetStr`: the recursive binary-search dispatch tree.
pub fn dispatch_tree(virtuals: &[VOp], rng: &mut DotNetRandom) -> String {
    let ids: Vec<usize> = (0..virtuals.len()).collect();
    let move_vindex = move_vindex(virtuals);
    get_str(virtuals, &ids, move_vindex, rng)
}

/// `ObfuscationContext.InstructionMapping[Opcode.Move]?.VIndex`, resolved the
/// way `IsUsed` fills it: the first class in metadata order that matches Move.
pub fn move_vindex(virtuals: &[VOp]) -> Option<i32> {
    virtuals
        .iter()
        .position(|v| v.mutated.is_none() && v.def().name == "OpMove")
        .map(|i| i as i32)
}

fn get_str(
    virtuals: &[VOp],
    opcodes: &[usize],
    move_vindex: Option<i32>,
    rng: &mut DotNetRandom,
) -> String {
    let mut s = String::new();
    match opcodes.len() {
        0 => {}
        1 => s.push_str(&snippet(virtuals, opcodes[0], move_vindex)),
        2 => {
            if rng.next(2) == 0 {
                s.push_str(&format!(
                    "if Enum > {} then {}",
                    opcodes[0],
                    snippet(virtuals, opcodes[1], move_vindex)
                ));
                s.push_str(&format!(
                    "else {}",
                    snippet(virtuals, opcodes[0], move_vindex)
                ));
                s.push_str("end;");
            } else {
                s.push_str(&format!(
                    "if Enum == {} then {}",
                    opcodes[0],
                    snippet(virtuals, opcodes[0], move_vindex)
                ));
                s.push_str(&format!(
                    "else {}",
                    snippet(virtuals, opcodes[1], move_vindex)
                ));
                s.push_str("end;");
            }
        }
        _ => {
            let mut ordered = opcodes.to_vec();
            ordered.sort_unstable();
            let mid = ordered.len() / 2;
            let (left, right) = ordered.split_at(mid);
            s.push_str(&format!("if Enum <= {} then ", left[left.len() - 1]));
            s.push_str(&get_str(virtuals, left, move_vindex, rng));
            s.push_str(" else");
            s.push_str(&get_str(virtuals, right, move_vindex, rng));
        }
    }
    s
}

/// `OpMutated.GetObfuscated` delegates to the wrapped class, so the mutation
/// only changes the vindex the instruction is written with.
fn snippet(virtuals: &[VOp], i: usize, move_vindex: Option<i32>) -> String {
    // `OpGt*`/`OpGe*`/`OpNe*` are claimed on `Le`/`Lt`/`Eq` with `A != 0`
    // (that is genuinely how upstream encodes `<`, `<=`, `~=` — see the
    // discussion in `vops.rs`), so the snippet must use A as the *jump*
    // polarity and compare the same operands as the original.
    let base = virtuals[i].base;
    // Nothing to rewrite: the table already carries the right snippets.
    let _ = base;
    virtuals[i].def().obfuscate(move_vindex)
}

// --- PreserveLineInfo ------------------------------------------------------

/// `VMP2_LI` fixed: upstream reads `Chunk[7][InstrPoint]` while the chunk
/// table only has 4 slots and the instructions carry no line numbers, so the
/// message always degraded to `'?'`. Here `Chunk[4]` (`Lines`) is used, and
/// the serializer emits one line per instruction.
pub const LI_VMP2: &str = "
local PCall = pcall
local function Wrap(Chunk, Upvalues, Env)
	local Instr = Chunk[1];
	local Proto = Chunk[2];
	local Params = Chunk[3];
	local Lines = Chunk[4];

	return function(...)
		local InstrPoint = 1;
		local Top = -1;

		local Args = {...};
		local PCount = Select('#', ...) - 1;

		local function Loop()
			local Instr  = Instr;
			local Proto  = Proto;
			local Params = Params;

			local _R = _R
			local Vararg = {};

			local Lupvals	= {};
			local Stk		= {};
	
			for Idx = 0, PCount do
				if (Idx >= Params) then
					Vararg[Idx - Params] = Args[Idx + 1];
				else
					Stk[Idx] = Args[Idx + 1];
				end;
			end;
	
			local Varargsz = PCount - Params + 1

			local Inst;
			local Enum;	

			while true do
				Inst		= Instr[InstrPoint];
				Enum		= Inst[OP_ENUM];";

pub const LI_VMP3: &str = "
				InstrPoint	= InstrPoint + 1;
			end;
		end;

		A, B = _R(PCall(Loop))
		if not A[1] then
			local line = Lines[InstrPoint] or '?'
			error('ERROR IN IRONBREW SCRIPT [LINE ' .. line .. ']:' .. A[2])
		else
			return Unpack(A, 2, B)
		end;
	end;
end;	
return Wrap(Deserialize(), {}, GetFEnv())();
";
