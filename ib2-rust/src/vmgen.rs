//! `Generator.cs` → mode-partitioned virtual opcode tables, per-instruction
//! vindex map, and the Lua VM text.
//!
//! The upstream `Generator.GenerateVM` stages are preserved, with one added
//! mode partition before opcode planning:
//!
//! 1. Assign each prototype one of two VM modes (guaranteeing both are used
//!    when the module has multiple prototypes).
//! 2. `IsUsed` — instantiate every opcode class and keep only classes used by
//!    instructions in that mode, producing two independent `virtuals` tables.
//! 3. Generate and fold mutations within the owning mode; shuffle each table
//!    independently, then assign mode-local `VIndex` values.
//! 4. `VMP1` → bytecode string → `Deserialize` body → `VMP2` → two mode-specific
//!    dispatch trees → `VMP3`, then the `OP_ENUM`/`OP_A`/`OP_B`/`OP_C` substitution.
//!
//! The mode byte is serialized beside each prototype's parameter count, so a
//! child closure may enter a different opcode namespace from its parent.
//!
//! Deviations, all deliberate and surfaced in the CLI/report:
//!
//! * `XOR_KEY` is substituted with `0`: this port drops the byte-XOR pass the
//!   original applied to the stream (`a ^ 0 == a`, so the Lua template stays
//!   byte-identical to upstream while the pass is gone).
//! * the six RK arithmetic operations share one `Arith` handler; a shuffled
//!   per-run operator tag and the preserved B/C mask carry their meaning
//!   through the descriptor, decoder and runtime instead of the VIndex alone.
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
use crate::vmstrings;
use crate::vops::{self, Ctx, OpDef};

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

pub const VM_MODE_COUNT: usize = 2;

pub struct VmPlan {
    /// Independent, per-mode opcode tables. A serialized vindex is meaningful
    /// only together with the owning proto's mode.
    pub virtuals: [Vec<VOp>; VM_MODE_COUNT],
    /// One dispatch mode per prototype. This is serialized beside its parameter
    /// count, so child functions can use a different opcode namespace.
    pub proto_modes: Vec<u8>,
    /// Per-run encoding for the shared arithmetic handler, in `ARITHMETIC_OPS`
    /// order. Values are non-zero so the high byte of A always carries a tag.
    pub arithmetic_codes: [u8; 6],
    /// how many `OpMutated` entries a real instruction claimed
    pub mutations_used: usize,
    /// (proto, pc) -> vindex within that proto's mode table, used by the serializer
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
                .get(if ins.b < 0 {
                    usize::MAX
                } else {
                    ins.b as usize
                })
                .map(|c| module.protos[*c].upvalue_count > 0)
                .unwrap_or(false)
        },
    };
    vops::resolve(ins, &ctx)
}

/// Steps 1–3 of `GenerateVM`, partitioned into per-prototype VM modes.
pub fn plan(module: &Module, settings: &ObfuscationSettings, rng: &mut DotNetRandom) -> VmPlan {
    // The operator tag is independent of virtual-opcode ordering, and varies
    // per run so the same arithmetic VIndex never implies the same operator.
    let mut arithmetic_pool: Vec<u8> = (1..=u8::MAX).collect();
    crate::rng::shuffle(rng, &mut arithmetic_pool);
    let mut arithmetic_codes = [0u8; 6];
    arithmetic_codes.copy_from_slice(&arithmetic_pool[..6]);

    // Each prototype selects one of two independent opcode namespaces. Force
    // both modes to appear when the module has multiple prototypes, while
    // keeping the root mode and normal assignments seed-dependent.
    let mut proto_modes: Vec<u8> = (0..module.protos.len())
        .map(|_| rng.next(VM_MODE_COUNT as i32) as u8)
        .collect();
    if proto_modes.len() > 1 && proto_modes.iter().all(|mode| *mode == proto_modes[0]) {
        let last = proto_modes.len() - 1;
        proto_modes[last] ^= 1;
    }

    // --- 1. IsUsed, independently for each mode ----------------------------
    // `FoldMutations` skips the upvalue pseudo-instructions that follow a
    // CLOSURE (`OpMove`/`OpGetUpval`, one per child upvalue): the CLOSURE
    // snippet compares them against the *base* OpMove vindex in its mode.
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
                    .get(if child < 0 {
                        usize::MAX
                    } else {
                        child as usize
                    })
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

    let mut used: [Vec<bool>; VM_MODE_COUNT] =
        std::array::from_fn(|_| vec![false; vops::OPS.len()]);
    // Per instruction: the base class that claims it. The owning mode comes
    // from the prototype and determines which table receives that class.
    let mut owner: std::collections::HashMap<(ProtoId, usize), usize> = Default::default();
    for pid in 0..module.protos.len() {
        let mode = proto_modes[pid] as usize;
        for pc in 0..module.protos[pid].code.len() {
            if let Some(def) = resolve_op(module, pid, pc) {
                let idx = op_index(def);
                used[mode][idx] = true;
                owner.insert((pid, pc), idx);
            }
        }
    }

    let mut virtuals: [Vec<VOp>; VM_MODE_COUNT] = std::array::from_fn(|mode| {
        used[mode]
            .iter()
            .enumerate()
            .filter(|(_, is_used)| **is_used)
            .map(|(base, _)| VOp {
                base,
                mutated: None,
            })
            .collect()
    });

    // The desired class and its namespace are kept across each table shuffle.
    let mut wanted: std::collections::HashMap<(ProtoId, usize), (usize, VOp)> = owner
        .iter()
        .map(|(key, base)| {
            let mode = proto_modes[key.0] as usize;
            (
                *key,
                (
                    mode,
                    VOp {
                        base: *base,
                        mutated: None,
                    },
                ),
            )
        })
        .collect();

    // --- 2. mutations, with each candidate bound to one mode ---------------
    let mut mutations_used = 0usize;
    if settings.mutate {
        let mut muts: Vec<(usize, VOp)> = Vec::new();
        for (mode, table) in virtuals.iter().enumerate() {
            for v in table {
                let n = rng.next_range(35, 50);
                for _ in 0..n {
                    let mut regs = [0u8, 1, 2];
                    crate::rng::shuffle(rng, &mut regs);
                    muts.push((
                        mode,
                        VOp {
                            base: v.base,
                            mutated: Some(regs),
                        },
                    ));
                }
            }
        }
        crate::rng::shuffle(rng, &mut muts);
        muts.truncate(settings.max_mutations.max(0) as usize);

        let mut claimed = vec![false; muts.len()];
        let mut pids: Vec<ProtoId> = (0..module.protos.len()).collect();
        pids.sort_unstable();
        for pid in pids {
            let mode = proto_modes[pid] as usize;
            for pc in 0..module.protos[pid].code.len() {
                if pseudo[pid][pc] {
                    continue;
                }
                let Some(&base) = owner.get(&(pid, pc)) else {
                    continue;
                };
                if let Some(real) = (0..muts.len())
                    .find(|i| !claimed[*i] && muts[*i].0 == mode && muts[*i].1.base == base)
                {
                    claimed[real] = true;
                    wanted.insert((pid, pc), (mode, muts[real].1));
                }
            }
        }
        for (i, (mode, v)) in muts.iter().enumerate() {
            if claimed[i] {
                virtuals[*mode].push(*v);
            }
        }
        mutations_used = claimed.iter().filter(|used| **used).count();
    }

    // --- 3. independent shuffle + mode-local VIndex ------------------------
    for table in &mut virtuals {
        crate::rng::shuffle(rng, table);
    }
    let mut vindex: std::collections::HashMap<(ProtoId, usize), i32> = Default::default();
    for (key, (mode, want)) in &wanted {
        // First match wins: base entries precede any appended mutation before
        // the per-mode shuffle, matching the upstream selection rule.
        if let Some(i) = virtuals[*mode].iter().position(|v| v == want) {
            vindex.insert(*key, i as i32);
        }
    }

    VmPlan {
        virtuals,
        proto_modes,
        arithmetic_codes,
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
/// not-yet-mutated instruction, exactly like upstream. After that class
/// mutation, arithmetic instructions pack the run's operator tag into A's high
/// byte; `Serializer` marks this interpretation in the descriptor.
pub fn mutate_all(module: &mut Module, plan: &VmPlan) {
    for pid in 0..module.protos.len() {
        let n = module.protos[pid].code.len();
        for pc in 0..n {
            let Some(&vi) = plan.vindex.get(&(pid, pc)) else {
                continue;
            };
            let mode = plan.proto_modes[pid] as usize;
            let base = plan.virtuals[mode][vi as usize].base;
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
            if let Some(operator) = vops::arithmetic_opcode_index(module.instrs[iid].opcode) {
                let ins = &mut module.instrs[iid];
                debug_assert!((0..=255).contains(&ins.a));
                let code = i32::from(plan.arithmetic_codes[operator]);
                debug_assert_ne!(code, 0);
                ins.a += code * vops::ARITHMETIC_A_STRIDE;
            }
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
    // Everything is one table: library `[key]=library` entries and one
    // `[letter]=function(s) ... end` per section, shuffled together so the
    // libraries are not a block at the front.
    let keys = LibKeys::random(rng);
    let nm = Names::random(rng);

    // `d`: the byte reader. `bytecode_lua` declares the blob inside it.
    let mut sec0 = String::new();
    sec0.push_str(&subst_constants(
        vmstrings::VMP1.trim_start_matches('\n'),
        ctx,
    ));
    sec0.push_str(&subst_constants(bytecode_lua, ctx));
    if !bytecode_lua.ends_with('\n') {
        sec0.push('\n');
    }
    sec0.push_str(&subst_constants(vmstrings::BITXOR, ctx));
    sec0.push_str("end;\n");

    // `e`: the deserializer, closed once the chunk steps are in.
    let mut sec1 = String::new();
    sec1.push_str(&subst_constants(vmstrings::DESER, ctx));
    sec1.push_str(&deserialize_driver(ctx, settings));
    sec1.push_str(vmstrings::DESER_STEP_END);

    // `w`: the interpreter wrapper with a separate dispatch tree for each
    // prototype mode. Arithmetic opcode variants still share the per-run
    // helper, but their vindex is independently shuffled in each mode.
    let mut sec2 = String::new();
    let vmp2 = vmstrings::VMP2.replace(
        "[ARITHMETIC_HELPER]",
        &vops::arithmetic_helper(&plan.arithmetic_codes),
    );
    sec2.push_str(&vmp2);
    for (mode, virtuals) in plan.virtuals.iter().enumerate() {
        if mode == 0 {
            sec2.push_str(&format!("if VmMode=={mode} then "));
        } else {
            sec2.push_str(&format!("elseif VmMode=={mode} then "));
        }
        sec2.push_str(&subst_constants(&dispatch_tree(virtuals, rng), ctx));
    }
    sec2.push_str("else [KEY15]('invalid VM mode') end;\n");
    sec2.push_str(vmstrings::VMP3);

    // `z`: the entry point.
    let sec3 = vmstrings::ENTRY.to_string();

    let fields = table_fields(&keys, &[sec0, sec1, sec2, sec3], rng);
    let mut vm = String::from("return({");
    vm.push_str(&fields);
    vm.push_str("}):[S3]();");

    let vm = resolve_names(&vm, &keys, &nm);
    vm.replace("OP_ENUM", "1")
        .replace("OP_A", "2")
        .replace("OP_B", "3")
        .replace("OP_C", "4")
        .replace("OP_TAG", "5")
        .replace("OP_MODE", "6")
}

/// The library table a result opens with.
///
/// Every library the VM touches lives here under a numeric key, and each
/// section of the program is a `[letter] = function(s) ... end` that reaches
/// them as `s[<random key>]` — the names `Byte`, `Char`, `Floor` no longer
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
    ("13", "pcall"),
    ("14", "ipairs"),
    ("15", "string.gsub"),
    ("16", "error"),
    ("17", "bit.bxor"),
];

/// The library keys for one run.
///
/// They are not `1..17` in order: consecutive numbers at the front of a table
/// literal are a signature ("this is a library table"). Instead a sparse set
/// of keys is drawn from a random range and shuffled, so neither the values nor
/// their positions repeat between runs. The mapping is generated once and
/// threaded through every section and decoder template.
pub struct LibKeys {
    pub keys: Vec<u64>,
}

impl LibKeys {
    /// Draw `LIBS.len()` distinct keys from `[1, 3*n)`, in a random order.
    pub fn random(rng: &mut DotNetRandom) -> LibKeys {
        let n = LIBS.len();
        let span = (n * 3) as u64;
        let mut pool: Vec<u64> = (1..span).collect();
        crate::rng::shuffle(rng, &mut pool);
        pool.truncate(n);
        LibKeys { keys: pool }
    }

    /// The key that holds library `i` (0-based, in [`LIBS`] order).
    pub fn get(&self, i: usize) -> u64 {
        self.keys[i]
    }

    /// `s[<key>]` for library `i`.
    pub fn idx(&self, i: usize) -> String {
        format!("s[{}]", self.keys[i])
    }
}

/// Every name a section refers to, randomised once per run.
///
/// The templates in `vmstrings.rs` stay readable (`s.Deserialize`, `s.gb`,
/// `[KEY0]`), and this struct turns them into the emitted text. Nothing in the
/// output is called `Deserialize` or `gb` any more, and two runs share no
/// field names at all.
pub struct Names {
    /// Section keys in the table: `d`, `e`, `w`, `z` in the template.
    pub sec: [String; 5],
    /// Fields the sections share through `s`.
    pub field: Vec<String>,
}

impl Names {
    pub fn random(rng: &mut DotNetRandom) -> Names {
        // Every name is drawn from the same small alphabet, so collisions are
        // likely: two fields landing on the same string makes `s.Pos` and
        // `s.Const` the same slot, and the reader silently corrupts itself.
        // Uniqueness is not cosmetic here.
        let mut used = std::collections::HashSet::new();
        let mut draw = |rng: &mut DotNetRandom| loop {
            let name = ident(rng);
            if used.insert(name.clone()) {
                return name;
            }
        };
        let sec = [draw(rng), draw(rng), draw(rng), draw(rng), draw(rng)];
        let mut field = Vec::new();
        for _ in 0..FIELD_NAMES.len() {
            field.push(draw(rng));
        }
        Names { sec, field }
    }
}

/// Field names the sections store on `s`, in `FIELD_NAMES` order.
pub const FIELD_NAMES: &[&str] = &[
    "gb",
    "gBit",
    "gBits8",
    "gBits16",
    "gBits32",
    "gFloat",
    "gString",
    "gSizet",
    "gInt",
    "_R",
    "BitXOR",
    "Pos",
    "Deserialize",
    "Wrap",
];

/// Turn the template's placeholders into this run's names.
///
/// `[KEY<i>]` becomes `s[<key>]`, `[F_<name>]` becomes that field's random
/// name, and the bare section keys `d`/`e`/`w`/`z` become the section
/// names. Doing it as one pass keeps `vmstrings.rs` readable.
pub fn resolve_names(text: &str, k: &LibKeys, nm: &Names) -> String {
    // Library keys: `[KEY<n>]` -> `s[<key>]`.
    let mut s = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find("[KEY") {
        let after = &rest[i + 4..];
        match after.find(']') {
            Some(end) => {
                let n: usize = match after[..end].parse() {
                    Ok(n) => n,
                    Err(_) => {
                        s.push_str(&rest[..i + 4]);
                        rest = after;
                        continue;
                    }
                };
                s.push_str(&rest[..i]);
                s.push_str("s[");
                s.push_str(&k.get(n).to_string());
                s.push(']');
                rest = &after[end + 1..];
            }
            None => {
                s.push_str(rest);
                rest = "";
                break;
            }
        }
    }
    s.push_str(rest);

    // Shared fields: `[F_<name>]` -> the bare random name.
    let mut out = String::with_capacity(s.len());
    let mut rest = &s[..];
    while let Some(i) = rest.find("[F_") {
        let after = &rest[i + 3..];
        let end = match after.find(']') {
            Some(e) => e,
            None => break,
        };
        let name = &after[..end];
        let pos = match FIELD_NAMES.iter().position(|f| *f == name) {
            Some(p) => p,
            None => {
                out.push_str(&rest[..i + 3]);
                rest = after;
                continue;
            }
        };
        out.push_str(&rest[..i]);
        out.push_str("s.");
        out.push_str(&nm.field[pos]);
        rest = &after[end + 1..];
    }
    out.push_str(rest);

    // Section names: `[S0]`..`[S3]`.
    for (i, sec) in nm.sec.iter().enumerate().take(4) {
        out = out.replace(&format!("[S{i}]"), sec);
    }
    out
}

/// Lua 5.1 reserved words. A generated field named `do` or `end` produces a
/// file that will not parse, which is how this list earned its place.
const RESERVED: &[&str] = &[
    "and", "break", "do", "else", "elseif", "end", "false", "for", "function", "if", "in", "local",
    "nil", "not", "or", "repeat", "return", "then", "true", "until", "while",
];

/// Draw one generated identifier: 1 or 2 characters, never 3.
///
/// The name is used for section keys and the shared fields on `s`, so it has
/// to stay short: a reader scanning the output should see `a`, `b`, `gv`, not
/// a mix of lengths that stands out. Two-letter names are drawn first in the
/// caller's loop, but the general shape here is "first letter, optional
/// second letter from the full identifier alphabet".
fn ident(rng: &mut DotNetRandom) -> String {
    const FIRST: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
    const REST: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    loop {
        let mut s = String::new();
        s.push(FIRST[rng.next(FIRST.len() as i32) as usize] as char);
        if rng.next(2) == 1 {
            s.push(REST[rng.next(REST.len() as i32) as usize] as char);
        }
        if !RESERVED.contains(&s.as_str()) {
            return s;
        }
    }
}

/// One `[<key>]=<library>` entry. `unpack` and `getfenv` need compatibility
/// fallbacks; `bit.bxor` is optional on stock Lua 5.1 and is stored as `nil`
/// when the host does not expose the bit library.
pub fn library_entry(k: &LibKeys, i: usize) -> String {
    let path = LIBS[i].1;
    match path {
        "unpack" => format!("[{}]=unpack or table.unpack", k.get(i)),
        "getfenv" => format!("[{}]=getfenv or function()return _ENV end", k.get(i)),
        "bit.bxor" => format!("[{}]=bit and bit.bxor", k.get(i)),
        _ => format!("[{}]={path}", k.get(i)),
    }
}

/// Order the table fields: all library entries and the four section functions,
/// shuffled together.
///
/// The library entries used to sit as one block at the front of the table.
/// A run of adjacent `[n]=<library>` fields can be lifted out in one go; mixed
/// in among the section functions they have to be picked
/// out of unrelated code, and nothing about the file's opening says "the
/// libraries are here". Every entry keeps its own key, so a library resolves
/// wherever it lands.
pub fn table_fields(k: &LibKeys, sections: &[String], rng: &mut DotNetRandom) -> String {
    // `Field::Lib(i)` or `Field::Sec(j)`, shuffled as one list.
    let mut items: Vec<(u8, usize)> = Vec::new();
    for i in 0..LIBS.len() {
        items.push((0, i));
    }
    for j in 0..sections.len() {
        items.push((1, j));
    }
    crate::rng::shuffle(rng, &mut items);
    let mut out = String::new();
    for (slot, (kind, idx)) in items.into_iter().enumerate() {
        if slot > 0 {
            out.push_str(",\n");
        }
        if kind == 0 {
            out.push_str(&library_entry(k, idx));
        } else {
            // `end;` would put a `;` between the field and its `,`; the table
            // separator supplies the punctuation, so drop the trailing `;`.
            let sec = sections[idx].trim_end();
            let sec = sec.strip_suffix(';').unwrap_or(sec);
            out.push_str(sec);
        }
    }
    out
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
/// The driver loop, in the shuffled step order. `Instructions` is the only step
/// that lives in `instr`; everything else happens here.
fn deserialize_driver(ctx: &ObfuscationContext, settings: &ObfuscationSettings) -> String {
    let mut out = String::new();
    for step in &ctx.chunk_steps {
        use crate::context::ChunkStep::*;
        match step {
            ParameterCount => out.push_str("\tChunk[3] = [F_gBits8](); Chunk[6] = [F_gBits8]();\n"),
            StringTable => {}
            Instructions => {
                out.push_str("\tfor Idx=1,[F_gBits32]() do ");
                out.push_str(INSTRUCTIONS_BODY.trim());
                out.push_str("\n\tend;\n")
            }
            Functions => {
                out.push_str("\tfor Idx=1,[F_gBits32]() do Functions[Idx-1]=Deserialize();end;\n")
            }
            LineInfo => {
                if settings.preserve_line_info {
                    out.push_str("\tfor Idx=1,[F_gBits32]() do Lines[Idx]=[F_gBits32]();end;\n");
                }
            }
            StepCount => {}
        }
    }
    out
}

const INSTRUCTIONS_BODY: &str = "
	local Descriptor = [F_gBits8]();
	if ([F_gBit](Descriptor, 1, 1) == 0) then
		local Type = [F_gBit](Descriptor, 2, 3);
		local Mask = [F_gBit](Descriptor, 4, 6);
		local Inst = { [F_gBits16](), [F_gBits16](), nil, nil };
		if (Type == 0) then
			Inst[OP_B] = [F_gBits16]();
			Inst[OP_C] = [F_gBits16]();
		elseif(Type==1) then
			Inst[OP_B] = [F_gBits32]();
		elseif(Type==2) then
			Inst[OP_B] = [F_gBits32]() - (2 ^ 16)
		elseif(Type==3) then
			Inst[OP_B] = [F_gBits32]() - (2 ^ 16)
			Inst[OP_C] = [F_gBits16]();
		end;
		-- Bit 6 marks the shared arithmetic format: split the tagged A word
		-- into its register lane and the virtual-operator tag before dispatch.
		if ([F_gBit](Descriptor, 7, 7) == 1) then
			local EncodedA = Inst[OP_A];
			Inst[OP_TAG] = (EncodedA - EncodedA % 256) / 256;
			Inst[OP_MODE] = Mask;
			Inst[OP_A] = EncodedA % 256;
		end;
		if ([F_gBit](Mask, 1, 1) == 1) then Inst[OP_A] = Consts[Inst[OP_A]] end
		if ([F_gBit](Mask, 2, 2) == 1) then Inst[OP_B] = Consts[Inst[OP_B]] end
		if ([F_gBit](Mask, 3, 3) == 1) then Inst[OP_C] = Consts[Inst[OP_C]] end
		Instrs[Idx] = Inst;
	end
";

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
local function Wrap(Chunk, Upvalues, Env)
	local Instr = Chunk[1];
	local Proto = Chunk[2];
	local Params = Chunk[3];
	local Lines = Chunk[4];

	return function(...)
		local InstrPoint = 1;
		local Top = -1;

		local Args = {...};
		local PCount = [KEY9]('#', ...) - 1;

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

		A, B = _R([KEY12](Loop))
		if not A[1] then
			local line = Lines[InstrPoint] or '?'
			[KEY15]('ERROR IN IRONBREW SCRIPT [LINE ' .. line .. ']:' .. A[2])
		else
			return [KEY10](A, 2, B)
		end;
	end;
end;	
return Wrap(Deserialize(), {}, [KEY7]())();
";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arithmetic_a_field_carries_the_planned_per_run_tag() {
        let program = crate::frontend::compile(
            b"local a,b=17,5 local x=a+b local y=a-b local z=a*b local d=a/b local m=a%b local p=a^b return x,y,z,d,m,p",
            "=arithmetic-tags",
        )
        .expect("compile arithmetic test source");
        let proto =
            crate::ircompile::lower_program(&program).expect("lower arithmetic test source");
        let original = Module::from_proto(&proto);
        let settings = ObfuscationSettings::minimal();
        let mut rng = DotNetRandom::new(2718);
        let plan = plan(&original, &settings, &mut rng);
        let mut mutated = original.clone();
        mutate_all(&mut mutated, &plan);

        let mut seen = [false; 6];
        for pid in 0..original.protos.len() {
            for (pc, iid) in original.protos[pid].code.iter().enumerate() {
                let ins = &original.instrs[*iid];
                let Some(operator) = vops::arithmetic_opcode_index(ins.opcode) else {
                    continue;
                };
                seen[operator] = true;
                let expected =
                    ins.a + i32::from(plan.arithmetic_codes[operator]) * vops::ARITHMETIC_A_STRIDE;
                assert_eq!(mutated.instrs[*iid].a, expected, "proto {pid}, pc {pc}");
            }
        }
        assert!(
            seen.into_iter().all(|found| found),
            "source must cover all six operators"
        );
        assert!(plan.arithmetic_codes.iter().all(|code| *code != 0));
        let mut codes = plan.arithmetic_codes;
        codes.sort_unstable();
        assert!(codes.windows(2).all(|pair| pair[0] < pair[1]));
    }

    #[test]
    fn prototypes_use_mode_local_opcode_tables() {
        let program = crate::frontend::compile(
            b"local function outer(x) local y=x+1 return function(z) if z>0 then return y+z end return y-z end end local f=outer(4) return f(2)",
            "=vm-modes",
        )
        .expect("compile mode test source");
        let proto = crate::ircompile::lower_program(&program).expect("lower mode test source");
        let module = Module::from_proto(&proto);
        assert!(module.protos.len() > 1, "test needs nested prototypes");

        let mut rng = DotNetRandom::new(31415);
        let plan = plan(&module, &ObfuscationSettings::minimal(), &mut rng);
        assert_eq!(plan.proto_modes.len(), module.protos.len());
        let modes: std::collections::HashSet<_> = plan.proto_modes.iter().copied().collect();
        assert_eq!(
            modes.len(),
            VM_MODE_COUNT,
            "both dispatch modes must be used"
        );

        for pid in 0..module.protos.len() {
            let mode = plan.proto_modes[pid] as usize;
            assert!(mode < VM_MODE_COUNT);
            assert!(!plan.virtuals[mode].is_empty());
            for pc in 0..module.protos[pid].code.len() {
                if let Some(def) = resolve_op(&module, pid, pc) {
                    let vi = *plan
                        .vindex
                        .get(&(pid, pc))
                        .expect("every executable instruction has a vindex");
                    let mapped = plan.virtuals[mode]
                        .get(vi as usize)
                        .expect("vindex is in this prototype's mode table");
                    assert_eq!(mapped.def().name, def.name, "proto {pid}, pc {pc}");
                }
            }
        }
    }
}
