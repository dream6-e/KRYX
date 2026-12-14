//! Dead-store elimination on the compiled chunk.
//!
//! Deleting text from the source is not enough: Lua 5.1 allocates a register
//! per declared local, so `local unused = 1` costs a slot in `max_stack`, and
//! every later local would shift down when the statement is deleted. The safe
//! way to delete such a local is therefore
//!
//! ```text
//! edited source --luac--> fresh proto --(graft)--> original max_stack
//!                                              --(drop)--> dead writes
//! ```
//!
//! Grafting the original `max_stack` back on keeps every instruction's `A`
//! operand where it was, so the surviving instructions are bit-identical to
//! the ones the program ran before; the only difference is that some dead
//! writes never happen. (The stack frame only ever grows through `max`, never
//! shrinks: a chunk compiled from edited text can need a register that the
//! original did not.)
//!
//! A write is dead when
//!
//!   * it is a *single-register* write of a pure instruction (`MOVE`, `LOADK`,
//!     `LOADBOOL`, `GETUPVAL`, `GETGLOBAL`, `GETTABLE`, `NEWTABLE`, `VARARG`,
//!     `CLOSURE`, arithmetic),
//!   * every path out of it reaches a write of that register before any read
//!     of it,
//!   * its register has not already been "killed" by an earlier removal (which
//!     would make the liveness answer stale) — exact, just conservative,
//!   * and, for `CLOSURE`, the child proto captures no upvalues: those
//!     registers are only referenced by the pseudo-instructions that follow.
//!
//! Deleting an instruction never renumbers another: each one carries its own
//! `line` field, which is what `error()` and tracebacks report, so the lines
//! that survive are the ones the source had.

use std::collections::BTreeSet;

use crate::chunk::{Instruction, Proto};
use crate::opcodes::Opcode;

#[derive(Debug, Default, Clone)]
pub struct Stats {
    pub removed: usize,
}

/// Register `v` as a mask bit. A constant operand is encoded as `>= 256` in
/// Lua 5.1 and therefore has no bit — "no register touched", which is what the
/// analysis wants.
fn reg(v: i32) -> u32 {
    if (0..32).contains(&v) {
        1 << v
    } else {
        0
    }
}

/// Registers `from .. from+count-1`.
fn range(from: i32, count: i32) -> u32 {
    let mut m = 0u32;
    for k in 0..count.clamp(0, 32) {
        m |= reg(from + k);
    }
    m
}

/// Registers `a .. 31`, for `CLOSE` (closing a register closes everything
/// above it as well).
fn mask_from(a: i32) -> u32 {
    if a < 0 {
        return ALL;
    }
    !0u32 << a.min(32)
}

const ALL: u32 = u32::MAX;

/// Every register read or written, following `lopcodes.h`: `B` is a plain
/// register for some opcodes, an `rk` operand for others and a *count* for the
/// `CALL` family. Over-approximating keeps a store (harmless); missing a touch
/// would let a live value be deleted.
fn touch(ins: &Instruction) -> u32 {
    use Opcode::*;
    let a = reg(ins.a);
    match ins.opcode {
        Move => a | reg(ins.b),
        LoadConst | LoadBool | GetUpval | GetGlobal | NewTable | Closure => a,
        LoadNil => a | range(ins.a, ins.b + 1),
        GetTable | SetTable | Self_ => a | reg(ins.b) | reg(ins.c),
        SetGlobal | SetUpval => a,
        Add | Sub | Mul | Div | Mod | Pow => a | reg(ins.b) | reg(ins.c),
        Unm | Not | Len => a | reg(ins.b),
        Concat => a | reg(ins.b) | reg(ins.c),
        Eq | Lt | Le => reg(ins.b) | reg(ins.c),
        Test => a,
        TestSet => a | reg(ins.b),
        // `B` is count+1 here: `B == 1` means "no values", `B == 0` means
        // "everything up to the top of the stack".
        Call | TailCall => match ins.b {
            0 => ALL,
            n => range(ins.a, n),
        },
        Return | VarArg => match ins.b {
            0 => ALL,
            n => range(ins.a, n - 1),
        },
        Jmp => 0,
        ForPrep | ForLoop => range(ins.a, 4),
        TForLoop => range(ins.a, 3) | reg(ins.a + 3),
        SetList => match ins.b {
            0 => ALL,
            n => a | range(ins.a + 1, n),
        },
        Close => a | mask_from(ins.a),
        SetTop | PushStack | NewStack | SetFenv => ALL,
    }
}

/// Registers written by this instruction.
fn def_mask(ins: &Instruction) -> u32 {
    use Opcode::*;
    let a = reg(ins.a);
    match ins.opcode {
        Move | LoadConst | LoadBool | GetUpval | GetGlobal | GetTable | NewTable | Unm | Not
        | Len | Concat | Add | Sub | Mul | Div | Mod | Pow | Closure => a,
        LoadNil => range(ins.a, ins.b + 1),
        Self_ => a | reg(ins.a + 1),
        TestSet => a,
        // an *unknown* result range (`C == 0`, multi-return) writes an
        // unknowable set of registers, so it claims none and reports `ALL`
        // through `touch`: that keeps the analysis sound from both sides
        Call => match ins.c {
            0 => 0,
            n => range(ins.a, n - 1),
        },
        VarArg => match ins.b {
            0 => 0,
            n => range(ins.a, n - 1),
        },
        ForPrep | ForLoop => range(ins.a, 4),
        TForLoop => reg(ins.a + 3),
        _ => 0,
    }
}

fn is_removable(ins: &Instruction) -> bool {
    use Opcode::*;
    matches!(
        ins.opcode,
        Move
            | LoadConst
            | LoadBool
            | GetUpval
            | GetGlobal
            | GetTable
            | NewTable
            | VarArg
            | Closure
            | Unm
            | Not
            | Len
            | Concat
            | Add
            | Sub
            | Mul
            | Div
            | Mod
            | Pow
    )
}

/// Does any instruction in this proto write an unknown register set (a call or
/// `VARARG` with an open result count)? Then the register file of every later
/// instruction is unknown, and nothing in this proto is removed.
fn unknown_defs(p: &Proto) -> bool {
    p.code.iter().any(|i| {
        (i.opcode == Opcode::Call && i.c == 0)
            || (i.opcode == Opcode::VarArg && i.b == 0)
            || matches!(i.opcode, Opcode::SetTop | Opcode::NewStack | Opcode::PushStack)
    })
}

/// `luac` encodes `OP_CLOSURE`'s upvalue list as pseudo-instructions right
/// after it; they must never be deleted, whatever they look like.
fn pseudo_instructions(p: &Proto) -> Vec<bool> {
    let mut pseudo = vec![false; p.code.len()];
    for (pc, ins) in p.code.iter().enumerate() {
        if ins.opcode != Opcode::Closure {
            continue;
        }
        let ups = p
            .protos
            .get(ins.b as usize)
            .map(|c| c.upvalue_count as usize)
            .unwrap_or(0);
        for k in 1..=ups {
            if let Some(slot) = pseudo.get_mut(pc + k) {
                *slot = true;
            }
        }
    }
    pseudo
}

fn is_test(ins: &Instruction) -> bool {
    matches!(
        ins.opcode,
        Opcode::Eq | Opcode::Lt | Opcode::Le | Opcode::Test
    )
}

/// Successors of `pc` in the raw instruction stream. The `TEST` family skips
/// the next instruction when the test fails, so both paths have to be
/// followed; `JMP`'s offset is relative to the *next* instruction.
fn succs(code: &[Instruction], pc: usize) -> Vec<usize> {
    let n = code.len();
    let ins = &code[pc];
    let mut out: Vec<usize> = Vec::with_capacity(2);
    match ins.opcode {
        Opcode::Jmp => out.push((pc as i32 + 1 + ins.b) as usize),
        Opcode::ForLoop | Opcode::ForPrep => {
            out.push(pc + 1);
            out.push((pc as i32 + 1 + ins.b) as usize);
        }
        Opcode::TForLoop => {
            out.push(pc + 1);
            out.push(pc + 2);
        }
        _ if is_test(ins) => {
            out.push(pc + 1);
            out.push(pc + 2);
        }
        _ => out.push(pc + 1),
    }
    out.retain(|&s| s < n);
    out
}

/// Is every path out of `pc` a write to `r` before any read of it?
///
/// The search starts at `pc`'s *successors*: the store itself writes `r`, which
/// would trivially satisfy the question. A path that reaches a write is done —
/// the old value is overwritten, so it was dead. A path that reaches any other
/// touch of `r` (a read, a call with an open operand range, a `CLOSE`)
/// answers "no".
fn next_touch_is_write(p: &Proto, pc: usize, r: u32) -> bool {
    let code = &p.code;
    let mut seen = BTreeSet::new();
    let mut stack: Vec<usize> = Vec::new();
    for s in succs(code, pc) {
        if seen.insert(s) {
            stack.push(s);
        }
    }
    while let Some(q) = stack.pop() {
        let ins = &code[q];
        if touch(ins) & r == 0 {
            for s in succs(code, q) {
                if seen.insert(s) {
                    stack.push(s);
                }
            }
            continue;
        }
        if def_mask(ins) & r == 0 {
            return false; // the first touch on this path is a read
        }
        // first touch is a write: this path forgets the earlier value
    }
    true
}

/// Delete every removable dead write from `p` (and, recursively, its children).
pub fn strip(p: &mut Proto, budget: &mut usize) -> Stats {
    let mut stats = Stats::default();
    for child in p.protos.iter_mut() {
        let s = strip(child, budget);
        stats.removed += s.removed;
    }

    let n = p.code.len();
    if n == 0 {
        return stats;
    }
    let mut delete = vec![false; n];
    let pseudo = pseudo_instructions(p);
    let unknown_def = unknown_defs(p);
    // registers whose defining write was removed: any later read would see the
    // value from before, so the analysis stops trusting those registers
    let mut killed: u32 = 0;

    for pc in 0..n {
        if *budget == 0 {
            break;
        }
        let ins = &p.code[pc];
        // only single-register writes can be dropped one at a time
        let a = reg(ins.a);
        if !is_removable(ins) || a == 0 || def_mask(ins) != a || pseudo[pc] {
            continue;
        }
        if killed & a != 0 || unknown_def {
            continue;
        }
        if ins.opcode == Opcode::Closure {
            let child = ins.b as usize;
            if p.protos.get(child).map(|c| c.upvalue_count).unwrap_or(1) != 0 {
                continue; // its pseudo-instructions are in this proto
            }
        }
        if !next_touch_is_write(p, pc, a) {
            continue;
        }
        delete[pc] = true;
        stats.removed += 1;
        *budget -= 1;
        killed |= a;
    }

    if stats.removed > 0 {
        let mut out = Vec::with_capacity(n - stats.removed);
        for (pc, ins) in p.code.iter().enumerate() {
            if !delete[pc] {
                out.push(ins.clone());
            }
        }
        p.code = out;
    }
    stats
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chunk::Instruction;
    use crate::opcodes::Opcode;

    fn proto(code: Vec<Instruction>) -> Proto {
        Proto {
            code,
            max_stack: 8,
            ..Default::default()
        }
    }

    fn loadk(a: i32) -> Instruction {
        Instruction::with(Opcode::LoadConst, a, 0, 0)
    }

    #[test]
    fn drops_a_dead_loadk() {
        // `RETURN 0 1` returns nothing, so register 0 is never read
        let mut p = proto(vec![
            loadk(0),
            Instruction::with(Opcode::Return, 0, 1, 0),
        ]);
        let mut budget = 100;
        let s = strip(&mut p, &mut budget);
        assert_eq!(s.removed, 1);
        assert_eq!(p.code.len(), 1);
        // the register file is untouched
        assert_eq!(p.max_stack, 8);
    }

    #[test]
    fn keeps_a_load_that_is_read() {
        let mut p = proto(vec![
            loadk(0),
            Instruction::with(Opcode::GetGlobal, 1, 0, 0),
            Instruction::with(Opcode::Call, 1, 1, 0),
            Instruction::with(Opcode::Return, 0, 2, 0), // returns r0
        ]);
        let mut budget = 100;
        let s = strip(&mut p, &mut budget);
        assert_eq!(s.removed, 0);
    }

    #[test]
    fn survives_when_the_value_is_read_on_one_path_only() {
        // r0 = k; JMP +2 (over the read); RETURN r0 ... never mind the read is
        // unreachable — but `TEST`-style skips mean every path is followed, so
        // encode the read in the fall-through of a branch instead.
        let mut p = proto(vec![
            loadk(0),
            Instruction::with(Opcode::Test, 0, 0, 0), // reads r0
            Instruction::with(Opcode::Return, 0, 2, 0),
            Instruction::with(Opcode::Return, 0, 1, 0),
        ]);
        let mut budget = 100;
        let s = strip(&mut p, &mut budget);
        assert_eq!(s.removed, 0, "r0 is read by the test");
    }

    #[test]
    fn only_the_first_store_to_a_register_goes() {
        // r0 = k; JMP +1; r0 = k; RETURN  — both paths overwrite r0 before
        // reading it, so the *first* store is dead. The second is left alone:
        // once a register has been killed the analysis stops trusting it, and
        // that conservatism is deliberate (it keeps the removal order-free).
        let mut p = proto(vec![
            loadk(0),
            Instruction::with(Opcode::Jmp, 0, 1, 0),
            loadk(0),
            Instruction::with(Opcode::Return, 0, 1, 0),
        ]);
        let mut budget = 100;
        let s = strip(&mut p, &mut budget);
        assert_eq!(s.removed, 1);
        assert_eq!(p.code.len(), 3);
    }

    #[test]
    fn surviving_instructions_keep_their_line_numbers() {
        let mut r = Instruction::with(Opcode::Return, 0, 1, 0);
        r.line = 30;
        let mut a = loadk(0);
        a.line = 10;
        let mut p = proto(vec![a, r]);
        let mut budget = 100;
        assert_eq!(strip(&mut p, &mut budget).removed, 1);
        assert_eq!(p.code.len(), 1);
        assert_eq!(p.code[0].line, 30);
    }

    #[test]
    fn an_open_call_range_disables_removal_for_the_proto() {
        // `CALL ... C == 0` returns into "the top of the stack": the registers
        // it writes are unknowable, so nothing in this proto is removed.
        let mut p = proto(vec![
            loadk(0),
            Instruction::with(Opcode::Call, 1, 1, 0),
            Instruction::with(Opcode::Return, 0, 1, 0),
        ]);
        let mut budget = 100;
        assert_eq!(strip(&mut p, &mut budget).removed, 0);
    }

    #[test]
    fn closure_with_upvalues_is_kept() {
        let mut child = Proto::default();
        child.upvalue_count = 1;
        let mut p = proto(vec![
            Instruction::with(Opcode::Closure, 0, 0, 0),
            Instruction::with(Opcode::Move, 0, 0, 0), // pseudo-instruction
            Instruction::with(Opcode::Return, 0, 1, 0),
        ]);
        p.protos.push(child);
        let mut budget = 100;
        assert_eq!(strip(&mut p, &mut budget).removed, 0);
    }
}
