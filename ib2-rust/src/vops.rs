//! The 114 ported `VOpcode` classes.
//!
//! IronBrew implements each virtual opcode as a C# class with three virtuals:
//! `IsInstruction`, `GetObfuscated` and `Mutate`. Here they are three fields in
//! a static table (`generated.rs` is emitted from the C# sources by
//! `tools/gen_ops.py`). Most snippets stay byte-identical; the arithmetic
//! family is routed through one shared semantic handler below.
//!
//! Special cases handled outside the table:
//!   * The six arithmetic families share `Arith`; the serialized operand tag
//!     selects the operation and RK mask at runtime.
//!   * `OpClosure` — its snippet embeds the `VIndex` of the *Move* opcode,
//!     which is only known after the virtual opcode list is shuffled.
//!   * `OpMutated` / `OpSuperOperator` — not predicates, they *wrap* another op.

use crate::ir::IrInstr;
use crate::opcodes::{InstructionType, Opcode, MASK_RC};

pub use crate::generated::{Ctx, OPS, OP_INDEX};

/// The six RK arithmetic opcodes share one runtime handler. Their operator
/// identity is carried in a tagged A operand, rather than being implied by the
/// virtual-opcode index.
pub const ARITHMETIC_A_STRIDE: i32 = 256;
pub const ARITHMETIC_DESCRIPTOR_FLAG: u8 = 0x40;
pub const ARITHMETIC_OPS: [Opcode; 6] = [
    Opcode::Add,
    Opcode::Sub,
    Opcode::Mul,
    Opcode::Div,
    Opcode::Mod,
    Opcode::Pow,
];

pub fn arithmetic_opcode_index(opcode: Opcode) -> Option<usize> {
    ARITHMETIC_OPS
        .iter()
        .position(|candidate| *candidate == opcode)
}

fn arithmetic_name_index(name: &str) -> Option<usize> {
    match name {
        "OpAdd" | "OpAddB" | "OpAddC" | "OpAddBC" => Some(0),
        "OpSub" | "OpSubB" | "OpSubC" | "OpSubBC" => Some(1),
        "OpMul" | "OpMulB" | "OpMulC" | "OpMulBC" => Some(2),
        "OpDiv" | "OpDivB" | "OpDivC" | "OpDivBC" => Some(3),
        "OpMod" | "OpModB" | "OpModC" | "OpModBC" => Some(4),
        "OpPow" | "OpPowB" | "OpPowC" | "OpPowBC" => Some(5),
        _ => None,
    }
}

/// Emit the shared arithmetic interpreter body with per-run, permuted tags.
pub fn arithmetic_helper(codes: &[u8; 6]) -> String {
    const OPERATORS: [&str; 6] = ["+", "-", "*", "/", "%", "^"];
    let mut out = String::from(
        "local function Arith(Inst,Stk) local A=Inst[OP_A];local M=Inst[OP_TAG];local K=Inst[OP_MODE];local B=Inst[OP_B];if K%4<2 then B=Stk[B] end;local C=Inst[OP_C];if K%8<4 then C=Stk[C] end;",
    );
    for (index, operator) in OPERATORS.iter().enumerate() {
        if index == 0 {
            out.push_str(&format!(
                "if M=={} then Stk[A]=B{}C",
                codes[index], operator
            ));
        } else {
            out.push_str(&format!(
                ";elseif M=={} then Stk[A]=B{}C",
                codes[index], operator
            ));
        }
    }
    out.push_str(" end end;\n");
    out
}

/// Program counter helper: `.NET` code wrote `instruction.PC + k`.
#[inline]
pub fn pc(pc: usize) -> i32 {
    pc as i32
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mut {
    M0,
    M1,
    M2,
    M3,
    M4,
    M5,
    M6,
    M7,
    M8,
    M9,
    M10,
    M11,
    M12,
    M13,
    M14,
    M15,
    M16,
    M17,
    M18,
    M19,
    M20,
    M21,
}

pub struct OpDef {
    pub name: &'static str,
    pub cond: fn(&IrInstr, &Ctx) -> bool,
    /// `Mutate` body, translated 1:1 from the C# method
    pub mut_: Mut,
    /// `GetObfuscated` body, byte-identical Lua fragment
    pub obf: &'static str,
}

/// Everything `Mutate` may need to look at.
pub struct MutCtx<'a> {
    pub pc: usize,
    pub next_b: i32,
    pub next_data: u32,
    pub proto_upvalues: &'a dyn Fn(i32) -> i32,
}

impl OpDef {
    pub fn is_instruction(&self, ins: &IrInstr, ctx: &Ctx) -> bool {
        (self.cond)(ins, ctx)
    }

    pub fn mutate(&self, ins: &mut IrInstr, ctx: &MutCtx) {
        match self.mut_ {
            Mut::M0 => {}
            Mut::M1 => ins.c = 0,
            Mut::M2 => {
                ins.a = ins.b - 255;
                ins.b -= 255;
                ins.b = pc(ctx.pc) + ctx.next_b + 2;
                ins.itype = InstructionType::AsBxC;
                ins.const_mask |= crate::opcodes::MASK_RA.0;
            }
            Mut::M3 => {
                ins.a = ins.b - 255;
                ins.b = pc(ctx.pc) + ctx.next_b + 2;
                ins.itype = InstructionType::AsBxC;
                ins.const_mask |= crate::opcodes::MASK_RA.0;
            }
            Mut::M4 => {
                ins.a = ins.b - 255;
                ins.c -= 255;
                ins.b = pc(ctx.pc) + ctx.next_b + 2;
                ins.itype = InstructionType::AsBxC;
                ins.const_mask |= crate::opcodes::MASK_RA.0 | MASK_RC.0;
            }
            Mut::M5 => {
                ins.a = ins.b;
                ins.b = pc(ctx.pc) + ctx.next_b + 2;
                ins.itype = InstructionType::AsBxC;
            }
            Mut::M6 => {
                ins.a = ins.b;
                ins.c -= 255;
                ins.b = pc(ctx.pc) + ctx.next_b + 2;
                ins.itype = InstructionType::AsBxC;
                ins.const_mask |= MASK_RC.0;
            }
            Mut::M7 => ins.b += ins.a - 1,
            Mut::M8 => {
                ins.b += ins.a - 1;
                ins.c += ins.a - 2;
            }
            Mut::M9 => ins.b += ins.a,
            Mut::M10 => ins.b += pc(ctx.pc) + 1,
            Mut::M11 => ins.b += pc(ctx.pc) + 2,
            Mut::M12 => {
                ins.b -= 255;
                ins.c -= 255;
                ins.const_mask |= crate::opcodes::MASK_RB.0 | MASK_RC.0;
            }
            Mut::M13 => {
                ins.b -= 255;
                ins.const_mask |= crate::opcodes::MASK_RB.0;
            }
            Mut::M14 => ins.b -= 2,
            Mut::M15 => {
                ins.b = ins.a + ctx.next_data as i32;
                ins.itype = InstructionType::ABx;
            }
            Mut::M16 => {
                ins.b = pc(ctx.pc) + ctx.next_b + 2;
                ins.itype = InstructionType::AsBxC;
            }
            Mut::M17 => {
                ins.b += 1;
                ins.const_mask |= crate::opcodes::MASK_RB.0;
            }
            Mut::M18 => ins.c += ins.a - 2,
            Mut::M19 => {
                ins.c -= 255;
                ins.const_mask |= MASK_RC.0;
            }
            Mut::M20 => {
                ins.c = ins.b;
                ins.b = pc(ctx.pc) + ctx.next_b + 2;
                ins.itype = InstructionType::AsBxC;
            }
            Mut::M21 => {
                ins.itype = InstructionType::AsBxC;
                ins.c = (ctx.proto_upvalues)(ins.b);
            }
        }
    }

    /// The Lua snippet for this opcode. `move_vindex` is only used by `OpClosure`.
    pub fn obfuscate(&self, move_vindex: Option<i32>) -> String {
        if self.name == "OpClosure" {
            let idx = move_vindex.unwrap_or(-1);
            return closure_snippet(idx);
        }
        if arithmetic_name_index(self.name).is_some() {
            return "Arith(Inst,Stk);".to_string();
        }
        match self.name {
            // Upstream's `SETLIST` family appends with `table.insert`, which
            // ignores the block index in `C` and truncates tables that contain
            // holes (`#{1,nil,3}` becomes 1 instead of 3). The port keeps the
            // same instruction shape but writes the real Lua indices; see
            // `setlist_snippet`.
            "OpSetList" => setlist_snippet(SetListKind::Indexed),
            "OpSetListB0" => setlist_snippet(SetListKind::IndexedTop),
            "OpSetListC0" => setlist_snippet(SetListKind::Tail),
            // `NEWTABLE A B C` pre-sizes the array part to `fb2int(C)` fields
            // (`luaH_resize`), which is what decides `#` on tables with holes.
            // Upstream wrote `{}` and changed the observable length of
            // `{1,nil,3,4,nil,6}` from 6 to 4; the port keeps Lua's sizing.
            "OpNewTableB0" => NEWTABLE_PRESIZED.to_string(),
            _ => self.obf.to_string(),
        }
    }
}

/// `OpClosure.GetObfuscated` — identical to the C# string, with `OP_MOVE`
/// replaced by the index the Move opcode ended up at.
pub fn closure_snippet(move_vindex: i32) -> String {
    let base = "local NewProto=Proto[Inst[OP_B]];local NewUvals;local Indexes={};NewUvals=Setmetatable({},{__index=function(_,Key)local Val=Indexes[Key];return Val[1][Val[2]];end,__newindex=function(_,Key,Value)local Val=Indexes[Key] Val[1][Val[2]]=Value;end;});for Idx=1,Inst[OP_C] do InstrPoint=InstrPoint+1;local Mvm=Instr[InstrPoint];if Mvm[OP_ENUM]==OP_MOVE then Indexes[Idx-1]={Stk,Mvm[OP_B]};else Indexes[Idx-1]={Upvalues,Mvm[OP_B]};end;Lupvals[#Lupvals+1]=Indexes;end;Stk[Inst[OP_A]]=Wrap(NewProto,NewUvals,Env);";
    base.replace("OP_MOVE", &move_vindex.to_string())
}

/// The three `SETLIST` shapes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetListKind {
    /// `B != 0, C != 0`: fixed range, block index in `C`
    Indexed,
    /// `B == 0, C != 0`: range ends at `Top`, block index in `C`
    IndexedTop,
    /// `C == 0` upstream: the block index came from the following data word.
    /// (`Mutate` turns it into `ABx`, so `C` here is really that word's value
    /// and `B` is `A + 2*(n-1) - 1`.)
    Tail,
}

/// `NEWTABLE A B C`: the array part is pre-sized to `fb2int(B)` fields and
/// the hash part to `fb2int(C)` (see `luaK_setmultret`/`OP_NEWTABLE` in
/// `lvm.c`: `luaH_resize(L, t, GETARG_B(i), GETARG_C(i))`).
///
/// Lua's `#` on a table with holes is *unspecified* and depends on how the
/// array part was allocated, so an exact emulation is impossible from Lua: the
/// closest observable behaviour is to fill the pre-sized part with a non-nil
/// value and clear it again, which leaves `sizearray` at `n` and makes the
/// length land where a real chunk put it (`{1,nil,3,4,nil,6}` → 6).
pub const NEWTABLE_PRESIZED: &str = "\
local A=Inst[OP_A];local C=Inst[OP_B];\
local n=(C<8 and C) or (C>=32 and (1*2^(C-32)) or ((C-7)*2));\
local T={}for i=1,n do T[i]=false end;for i=1,n do T[i]=nil end;Stk[A]=T;";

/// `LFIELDS_PER_FLUSH` from `lopcodes.h` — `SETLIST`'s block size.
pub const LFIELDS_PER_FLUSH: i32 = 50;

pub fn setlist_snippet(kind: SetListKind) -> String {
    match kind {
        // `T[O+Idx-A] = ...` drops every element past a hole. Lua's own
        // `SETLIST` writes descending (`luaH_setnum(h, last--)`), and the
        // difference is observable through `#`: `#{1,nil,3}` is 3 in a real
        // chunk, so holes have to be written too.
        SetListKind::Indexed => format!(
            "local A=Inst[OP_A];local T=Stk[A];local O=(Inst[OP_C]-1)*{LFIELDS_PER_FLUSH};\
for Idx=Inst[OP_B],A+1,-1 do T[O+Idx-A]=Stk[Idx];end;"
        ),
        SetListKind::IndexedTop => format!(
            "local A=Inst[OP_A];local T=Stk[A];local O=(Inst[OP_C]-1)*{LFIELDS_PER_FLUSH};\
for Idx=Top,A+1,-1 do T[O+Idx-A]=Stk[Idx];end;"
        ),
        // `C` came from the following data word (`c > 255`) and `B` was
        // rewritten to `A + 2*(n-1) - 1` by `Mutate`, so the *first* element
        // goes to `(c-1)*50 + 1` and the last one to `(c-1)*50 + n`.
        SetListKind::Tail => format!(
            "InstrPoint=InstrPoint+1;local A=Inst[OP_A];local T=Stk[A];\
local O=(Inst[OP_C]-1)*{LFIELDS_PER_FLUSH};local B=Inst[OP_B];\
for Idx=(B-A+1)/2,A+1,-1 do T[O+Idx-A]=Stk[Idx];end;"
        ),
    }
}

/// `OpClosureNU.GetObfuscated`
pub const CLOSURE_NU: &str = "Stk[Inst[OP_A]]=Wrap(Proto[Inst[OP_B]],nil,Env);";

/// Look up an op definition by class name (used by generated code + tests).
pub fn by_name(name: &str) -> Option<&'static OpDef> {
    OP_INDEX
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, i)| &OPS[*i])
}

/// First matching op for an instruction, exactly like the C#
/// `IsUsed()`/`SerializeInstruction` path: metadata order, first hit wins.
pub fn resolve(ins: &IrInstr, ctx: &Ctx) -> Option<&'static OpDef> {
    OPS.iter().find(|d| d.is_instruction(ins, ctx))
}

/// Debug helper: the opcode an instruction would be resolved to.
pub fn resolve_name(ins: &IrInstr, ctx: &Ctx) -> &'static str {
    match resolve(ins, ctx) {
        Some(d) => d.name,
        None => "<none>",
    }
}

/// Quirk kept from the original: `ReadSetList` in `Deserializer` records a
/// SETLIST continuation word as `InstructionType.Data`, and the C# serializer
/// emits it back as a bare `1` byte. `OpSetListC0` counts on the *next* word.
pub fn is_data_word(ins: &IrInstr) -> bool {
    ins.itype == InstructionType::Data
}

/// Opcodes whose snippet consumes the following instruction word itself.
pub fn consumes_next_word(ins: &IrInstr) -> bool {
    matches!(
        ins.opcode,
        Opcode::SetList if ins.c == 0
    ) || (ins.itype == InstructionType::Data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arithmetic_opcode_shapes_share_one_virtual_handler() {
        for name in [
            "OpAdd", "OpAddB", "OpAddC", "OpAddBC", "OpSub", "OpSubB", "OpSubC", "OpSubBC",
            "OpMul", "OpMulB", "OpMulC", "OpMulBC", "OpDiv", "OpDivB", "OpDivC", "OpDivBC",
            "OpMod", "OpModB", "OpModC", "OpModBC", "OpPow", "OpPowB", "OpPowC", "OpPowBC",
        ] {
            assert_eq!(
                by_name(name).unwrap().obfuscate(None),
                "Arith(Inst,Stk);",
                "{name} should dispatch through the shared semantic family"
            );
        }
    }

    #[test]
    fn arithmetic_helper_uses_the_supplied_operator_permutation() {
        let codes = [6, 5, 4, 3, 2, 1];
        let body = arithmetic_helper(&codes);
        for code in codes {
            assert!(body.contains(&format!("M=={code} then")));
        }
        assert!(body.contains("Inst[OP_TAG]"));
    }
}
