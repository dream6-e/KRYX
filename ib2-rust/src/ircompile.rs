//! Lower the tagged canonical ISA to Lua 5.1 instructions consumed by the
//! existing IR/VM backend.
//!
//! Registers are translated from 1-based to Lua's 0-based file, branch
//! instructions are expanded to the canonical compare/test + JMP pair, and
//! absolute ISA targets are remapped after those expansions (including
//! closure upvalue descriptors and SETLIST continuation words).

use crate::chunk::{Instruction, Proto};
use crate::isa::{Arg, AsmProto, CIns, COp, Program};
use crate::opcodes::{InstructionType, Opcode};
use std::collections::HashSet;

const BITRK: i32 = 1 << 8;
const MAX_RK_CONST: i32 = BITRK - 1;
const MAXARG_C: i32 = (1 << 9) - 1;
const MAXARG_BX: i32 = (1 << 18) - 1;
const MAX_SBX: i32 = (1 << 18) / 2;
const MIN_SBX: i32 = -MAX_SBX + 1;

/// Convert a compiled canonical-ISA program to the Lua 5.1 `Proto` tree the
/// current VM generator understands.
pub fn lower_program(program: &Program) -> Result<Proto, String> {
    if program.root >= program.protos.len() {
        return Err(format!("invalid root proto index {}", program.root));
    }
    lower_proto(program, program.root, &mut HashSet::new())
}

fn lower_proto(
    program: &Program,
    pid: usize,
    visiting: &mut HashSet<usize>,
) -> Result<Proto, String> {
    let src = program
        .protos
        .get(pid)
        .ok_or_else(|| format!("invalid proto index {pid}"))?;
    if !visiting.insert(pid) {
        return Err(format!("cyclic proto tree at proto {pid}"));
    }
    if src.upvals.len() > u8::MAX as usize {
        return Err(format!("proto {pid} has too many upvalues"));
    }

    let children = src
        .children
        .iter()
        .map(|&child| lower_proto(program, child, visiting))
        .collect::<Result<Vec<_>, _>>()?;

    let mut offsets = Vec::with_capacity(src.code.len() + 1);
    offsets.push(0usize);
    for (pc, ins) in src.code.iter().enumerate() {
        let extra = extra_instructions(program, pid, ins)?;
        offsets.push(
            offsets[pc]
                .checked_add(extra)
                .ok_or_else(|| format!("proto {pid} instruction count overflow"))?,
        );
    }

    let mut code = Vec::with_capacity(*offsets.last().unwrap_or(&0));
    for (pc, ins) in src.code.iter().enumerate() {
        let expected_pc = offsets[pc];
        if code.len() != expected_pc {
            return Err(format!("internal lowering offset mismatch in proto {pid} at pc {pc}"));
        }
        lower_instruction(program, pid, src, pc, ins, &offsets, &mut code)?;
    }

    let result = Proto {
        name: Vec::new(),
        line_defined: 0,
        last_line_defined: 0,
        upvalue_count: src.upvals.len() as u8,
        param_count: src.param_count,
        is_vararg: if src.is_vararg { 2 } else { 0 },
        max_stack: src.max_stack.max(2),
        code,
        constants: src.constants.clone(),
        protos: children,
        locvars: Vec::new(),
        upvalues: Vec::new(),
        upval_desc: src
            .upvals
            .iter()
            .map(|&(instack, index)| (instack, if instack { index - 1 } else { index }))
            .collect(),
    };

    visiting.remove(&pid);
    Ok(result)
}

/// Return the number of Lua instructions emitted for one canonical
/// instruction, including pseudo-instructions consumed by CLOSURE and data
/// words consumed by SETLIST.
fn extra_instructions(program: &Program, pid: usize, ins: &CIns) -> Result<usize, String> {
    Ok(match ins.op {
        COp::BrEqT
        | COp::BrEqF
        | COp::BrLtT
        | COp::BrLtF
        | COp::BrLeT
        | COp::BrLeF
        | COp::BrT
        | COp::BrF
        | COp::BrSetT
        | COp::BrSetF
        | COp::TForLoop => 2,
        COp::Closure => {
            let child = child_index(ins, pid)?;
            1 + program.protos[child].upvals.len()
        }
        COp::SetList => {
            let block = immediate(ins.c, "SETLIST.C")?;
            if block == 0 {
                return Err(format!("SETLIST block index cannot be zero at proto {pid}"));
            }
            if block > MAXARG_C as usize { 2 } else { 1 }
        }
        _ => 1,
    })
}

fn lower_instruction(
    program: &Program,
    pid: usize,
    src: &AsmProto,
    pc: usize,
    ins: &CIns,
    offsets: &[usize],
    out: &mut Vec<Instruction>,
) -> Result<(), String> {
    let new_pc = out.len();
    match ins.op {
        COp::Mov => out.push(abc(Opcode::Move, reg(ins.a, "MOV.A")?, reg(ins.b, "MOV.B")?, 0)),
        COp::LoadK => {
            let k = constant_index(ins.b, src, "LOADK.B")?;
            check_bx(k, "LOADK.B")?;
            out.push(abx(Opcode::LoadConst, reg(ins.a, "LOADK.A")?, k));
        }
        COp::LoadNil => {
            let first = reg(ins.a, "LOADNIL.A")?;
            let last = match ins.b {
                Arg::R(r) => reg(Arg::R(r), "LOADNIL.B")?,
                Arg::I(end) => checked_register(
                    end.checked_sub(1)
                        .ok_or_else(|| "LOADNIL.B register underflow".to_string())?,
                    "LOADNIL.B",
                )?,
                other => return Err(format!("LOADNIL.B expected inclusive end register, got {other:?}")),
            };
            if last < first {
                return Err(format!("invalid LOADNIL range {first}..={last} at proto {pid} pc {pc}"));
            }
            out.push(abc(Opcode::LoadNil, first, last, 0));
        }
        COp::LoadBool => out.push(abc(
            Opcode::LoadBool,
            reg(ins.a, "LOADBOOL.A")?,
            immediate_i32(ins.b, "LOADBOOL.B")?,
            0,
        )),
        COp::GetUp => out.push(abc(
            Opcode::GetUpval,
            reg(ins.a, "GETUP.B")?,
            upvalue(ins.b, src, "GETUP.B")?,
            0,
        )),
        COp::SetUp => out.push(abc(
            Opcode::SetUpval,
            reg(ins.a, "SETUP.A")?,
            upvalue(ins.b, src, "SETUP.B")?,
            0,
        )),
        COp::GetGlob => {
            let k = constant_index(ins.b, src, "GETGLOB.B")?;
            check_bx(k, "GETGLOB.B")?;
            out.push(abx(Opcode::GetGlobal, reg(ins.a, "GETGLOB.A")?, k));
        }
        COp::SetGlob => {
            let k = constant_index(ins.b, src, "SETGLOB.B")?;
            check_bx(k, "SETGLOB.B")?;
            out.push(abx(Opcode::SetGlobal, reg(ins.a, "SETGLOB.A")?, k));
        }
        COp::GetTab => out.push(abc(
            Opcode::GetTable,
            reg(ins.a, "GETTAB.A")?,
            reg(ins.b, "GETTAB.B")?,
            rk(ins.c, src, "GETTAB.C")?,
        )),
        COp::SetTab => out.push(abc(
            Opcode::SetTable,
            reg(ins.a, "SETTAB.A")?,
            rk(ins.b, src, "SETTAB.B")?,
            rk(ins.c, src, "SETTAB.C")?,
        )),
        COp::NewTab => out.push(abc(
            Opcode::NewTable,
            reg(ins.a, "NEWTAB.A")?,
            immediate_i32(ins.b, "NEWTAB.B")?,
            immediate_i32(ins.c, "NEWTAB.C")?,
        )),
        COp::SelfOp => out.push(abc(
            Opcode::Self_,
            reg(ins.a, "SELF.A")?,
            reg(ins.b, "SELF.B")?,
            rk(ins.c, src, "SELF.C")?,
        )),
        COp::Add | COp::Sub | COp::Mul | COp::Div | COp::Mod | COp::Pow => {
            let op = match ins.op {
                COp::Add => Opcode::Add,
                COp::Sub => Opcode::Sub,
                COp::Mul => Opcode::Mul,
                COp::Div => Opcode::Div,
                COp::Mod => Opcode::Mod,
                COp::Pow => Opcode::Pow,
                _ => unreachable!(),
            };
            out.push(abc(
                op,
                reg(ins.a, "ARITH.A")?,
                rk(ins.b, src, "ARITH.B")?,
                rk(ins.c, src, "ARITH.C")?,
            ));
        }
        COp::Unm | COp::Not | COp::Len => {
            let op = match ins.op {
                COp::Unm => Opcode::Unm,
                COp::Not => Opcode::Not,
                COp::Len => Opcode::Len,
                _ => unreachable!(),
            };
            out.push(abc(op, reg(ins.a, "UNARY.A")?, reg(ins.b, "UNARY.B")?, 0));
        }
        COp::Concat => out.push(abc(
            Opcode::Concat,
            reg(ins.a, "CONCAT.A")?,
            reg(ins.b, "CONCAT.B")?,
            reg(ins.c, "CONCAT.C")?,
        )),
        COp::Jmp => {
            let target = absolute_target(ins.a, offsets, pid, pc, "JMP.A")?;
            out.push(asbx(Opcode::Jmp, 0, relative_offset(new_pc, target, pid, pc)?));
        }
        COp::BrEqT
        | COp::BrEqF
        | COp::BrLtT
        | COp::BrLtF
        | COp::BrLeT
        | COp::BrLeF => {
            let (op, condition) = match ins.op {
                COp::BrEqT => (Opcode::Eq, 1),
                COp::BrEqF => (Opcode::Eq, 0),
                COp::BrLtT => (Opcode::Lt, 1),
                COp::BrLtF => (Opcode::Lt, 0),
                COp::BrLeT => (Opcode::Le, 1),
                COp::BrLeF => (Opcode::Le, 0),
                _ => unreachable!(),
            };
            let target = absolute_target(ins.c, offsets, pid, pc, "BRANCH.C")?;
            out.push(abc(
                op,
                condition,
                rk(ins.a, src, "BRANCH.A")?,
                rk(ins.b, src, "BRANCH.B")?,
            ));
            let jump_pc = out.len();
            out.push(asbx(
                Opcode::Jmp,
                0,
                relative_offset(jump_pc, target, pid, pc)?,
            ));
        }
        COp::BrT | COp::BrF => {
            let target = absolute_target(ins.c, offsets, pid, pc, "TEST.C")?;
            let condition = if ins.op == COp::BrT { 1 } else { 0 };
            out.push(abc(Opcode::Test, reg(ins.a, "TEST.A")?, 0, condition));
            let jump_pc = out.len();
            out.push(asbx(
                Opcode::Jmp,
                0,
                relative_offset(jump_pc, target, pid, pc)?,
            ));
        }
        COp::BrSetT | COp::BrSetF => {
            let target = absolute_target(ins.c, offsets, pid, pc, "TESTSET.C")?;
            let condition = if ins.op == COp::BrSetT { 1 } else { 0 };
            out.push(abc(
                Opcode::TestSet,
                reg(ins.a, "TESTSET.A")?,
                reg(ins.b, "TESTSET.B")?,
                condition,
            ));
            let jump_pc = out.len();
            out.push(asbx(
                Opcode::Jmp,
                0,
                relative_offset(jump_pc, target, pid, pc)?,
            ));
        }
        COp::Call => out.push(abc(
            Opcode::Call,
            reg(ins.a, "CALL.A")?,
            immediate_i32(ins.b, "CALL.B")?,
            immediate_i32(ins.c, "CALL.C")?,
        )),
        COp::TailCall => out.push(abc(
            Opcode::TailCall,
            reg(ins.a, "TAILCALL.A")?,
            immediate_i32(ins.b, "TAILCALL.B")?,
            0,
        )),
        COp::Return => out.push(abc(
            Opcode::Return,
            reg(ins.a, "RETURN.A")?,
            immediate_i32(ins.b, "RETURN.B")?,
            0,
        )),
        COp::ForPrep | COp::ForLoop => {
            let (op, field) = if ins.op == COp::ForPrep {
                (Opcode::ForPrep, "FORPREP.B")
            } else {
                (Opcode::ForLoop, "FORLOOP.B")
            };
            let target = absolute_target(ins.b, offsets, pid, pc, field)?;
            out.push(asbx(
                op,
                reg(ins.a, "FOR.A")?,
                relative_offset(new_pc, target, pid, pc)?,
            ));
        }
        COp::TForLoop => {
            let target = absolute_target(ins.b, offsets, pid, pc, "TFORLOOP.B")?;
            out.push(abc(
                Opcode::TForLoop,
                reg(ins.a, "TFORLOOP.A")?,
                0,
                immediate_i32(ins.c, "TFORLOOP.C")?,
            ));
            let jump_pc = out.len();
            out.push(asbx(
                Opcode::Jmp,
                0,
                relative_offset(jump_pc, target, pid, pc)?,
            ));
        }
        COp::SetList => {
            let block = immediate(ins.c, "SETLIST.C")?;
            let c = if block > MAXARG_C as usize {
                0
            } else {
                block as i32
            };
            out.push(abc(
                Opcode::SetList,
                reg(ins.a, "SETLIST.A")?,
                immediate_i32(ins.b, "SETLIST.B")?,
                c,
            ));
            if c == 0 {
                let mut data = Instruction::new(Opcode::Move);
                data.itype = InstructionType::Data;
                data.data = u32::try_from(block)
                    .map_err(|_| format!("SETLIST block index overflow at proto {pid} pc {pc}"))?;
                out.push(data);
            }
        }
        COp::Close => out.push(abc(Opcode::Close, reg(ins.a, "CLOSE.A")?, 0, 0)),
        COp::Closure => {
            let child = child_index(ins, pid)?;
            let child_ordinal = src
                .children
                .iter()
                .position(|&candidate| candidate == child)
                .ok_or_else(|| format!("proto {pid} closure at pc {pc} refers to non-child proto {child}"))?;
            check_bx(child_ordinal as i32, "CLOSURE.B")?;
            out.push(abx(
                Opcode::Closure,
                reg(ins.a, "CLOSURE.A")?,
                child_ordinal as i32,
            ));
            for &(instack, index) in &program.protos[child].upvals {
                let b = if instack {
                    checked_register(index - 1, "CLOSURE capture register")?
                } else {
                    index
                };
                out.push(abc(
                    if instack { Opcode::Move } else { Opcode::GetUpval },
                    0,
                    b,
                    0,
                ));
            }
        }
        COp::VarArg => out.push(abc(
            Opcode::VarArg,
            reg(ins.a, "VARARG.A")?,
            immediate_i32(ins.b, "VARARG.B")?,
            0,
        )),
    }
    Ok(())
}

fn abc(op: Opcode, a: i32, b: i32, c: i32) -> Instruction {
    Instruction::with(op, a, b, c)
}

fn abx(op: Opcode, a: i32, bx: i32) -> Instruction {
    Instruction::with(op, a, bx, 0)
}

fn asbx(op: Opcode, a: i32, sbx: i32) -> Instruction {
    Instruction::with(op, a, sbx, 0)
}

fn arg_i32(arg: Arg, what: &str) -> Result<i32, String> {
    match arg {
        Arg::I(v) => Ok(v),
        other => Err(format!("{what} expected immediate, got {other:?}")),
    }
}

fn immediate(arg: Arg, what: &str) -> Result<usize, String> {
    let value = arg_i32(arg, what)?;
    usize::try_from(value).map_err(|_| format!("{what} must be non-negative, got {value}"))
}

fn immediate_i32(arg: Arg, what: &str) -> Result<i32, String> {
    arg_i32(arg, what)
}

fn checked_register(r: i32, what: &str) -> Result<i32, String> {
    if (0..=249).contains(&r) {
        Ok(r)
    } else {
        Err(format!("{what} register index {r} is outside Lua 5.1's 0..=249 range"))
    }
}

fn reg(arg: Arg, what: &str) -> Result<i32, String> {
    match arg {
        Arg::R(r) if (1..=250).contains(&r) => Ok(r - 1),
        Arg::R(r) => Err(format!("{what} register R{r} is outside canonical 1..=250 range")),
        other => Err(format!("{what} expected register, got {other:?}")),
    }
}

fn rk(arg: Arg, proto: &AsmProto, what: &str) -> Result<i32, String> {
    match arg {
        Arg::R(r) => reg(Arg::R(r), what),
        Arg::K(k) => {
            if k < 0 || k > MAX_RK_CONST {
                return Err(format!("{what} constant index {k} cannot be encoded as Lua RK"));
            }
            if k as usize >= proto.constants.len() {
                return Err(format!("{what} refers to missing constant {k}"));
            }
            Ok(BITRK + k)
        }
        other => Err(format!("{what} expected register or constant, got {other:?}")),
    }
}

fn constant_index(arg: Arg, proto: &AsmProto, what: &str) -> Result<i32, String> {
    let k = match arg {
        Arg::K(k) => k,
        other => return Err(format!("{what} expected constant, got {other:?}")),
    };
    if k < 0 || k as usize >= proto.constants.len() {
        return Err(format!("{what} refers to missing constant {k}"));
    }
    Ok(k)
}

fn upvalue(arg: Arg, proto: &AsmProto, what: &str) -> Result<i32, String> {
    let i = match arg {
        Arg::U(i) => i,
        other => return Err(format!("{what} expected upvalue, got {other:?}")),
    };
    if i < 0 || i as usize >= proto.upvals.len() {
        return Err(format!("{what} refers to missing upvalue {i}"));
    }
    Ok(i)
}

fn child_index(ins: &CIns, pid: usize) -> Result<usize, String> {
    match ins.b {
        Arg::P(child) if child >= 0 => Ok(child as usize),
        other => Err(format!("proto {pid} CLOSURE.B expected child proto, got {other:?}")),
    }
}

fn absolute_target(arg: Arg, offsets: &[usize], pid: usize, pc: usize, what: &str) -> Result<usize, String> {
    let target = match arg {
        Arg::J(target) => target,
        other => return Err(format!("proto {pid} pc {pc} {what} expected absolute label, got {other:?}")),
    };
    let target = usize::try_from(target)
        .map_err(|_| format!("proto {pid} pc {pc} {what} has negative target {target}"))?;
    offsets
        .get(target)
        .copied()
        .ok_or_else(|| format!("proto {pid} pc {pc} {what} target {target} is outside 0..={}", offsets.len() - 1))
}

fn relative_offset(from_pc: usize, target: usize, pid: usize, source_pc: usize) -> Result<i32, String> {
    let offset = target as i64 - from_pc as i64 - 1;
    if offset < MIN_SBX as i64 || offset > MAX_SBX as i64 {
        return Err(format!("proto {pid} pc {source_pc} branch offset {offset} exceeds Lua 5.1 sBx"));
    }
    Ok(offset as i32)
}

fn check_bx(bx: i32, what: &str) -> Result<(), String> {
    if (0..=MAXARG_BX).contains(&bx) {
        Ok(())
    } else {
        Err(format!("{what} index {bx} exceeds Lua 5.1 Bx"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frontend;

    fn lower(source: &str) -> Proto {
        let program = frontend::compile(source.as_bytes(), "=ircompile-test").unwrap();
        lower_program(&program).unwrap()
    }

    #[test]
    fn lowers_registers_and_fused_tests_to_lua_bytecode() {
        let p = lower("local x = 4 if x < 5 then return x else return 0 end");
        assert_eq!(p.max_stack >= 2, true);
        assert!(p.code.iter().any(|i| i.opcode == Opcode::Lt));
        assert!(p.code.iter().any(|i| i.opcode == Opcode::Jmp));
        assert!(p.code.iter().all(|i| i.a >= 0));
    }

    #[test]
    fn closure_captures_are_lowered_to_lua_pseudo_instructions() {
        let p = lower("local x=1 return function() return x end");
        let closure = p.code.iter().position(|i| i.opcode == Opcode::Closure).unwrap();
        assert_eq!(p.protos.len(), 1);
        assert_eq!(p.protos[0].upvalue_count, 1);
        assert_eq!(p.code[closure + 1].opcode, Opcode::Move);
        assert_eq!(p.code[closure + 1].b, 0);
        assert_eq!(p.protos[0].upval_desc, vec![(true, 0)]);
    }

    #[test]
    fn targets_are_remapped_after_branch_expansion() {
        let p = lower("if a then b() end c()");
        let jumps: Vec<_> = p
            .code
            .iter()
            .enumerate()
            .filter(|(_, ins)| ins.opcode == Opcode::Jmp)
            .map(|(pc, ins)| (pc, pc as i32 + 1 + ins.b))
            .collect();
        assert!(jumps.iter().all(|(_, target)| (0..=p.code.len() as i32).contains(target)));
    }

    #[test]
    fn lowered_chunk_roundtrips_through_chunk_reader() {
        let p = lower("local t={1,2,3} return t[2]");
        let encoded = crate::chunk::write_chunk(&p);
        let decoded = crate::chunk::read_chunk(&encoded).unwrap();
        assert_eq!(decoded.code.len(), p.code.len());
        assert_eq!(decoded.constants, p.constants);
    }
}
