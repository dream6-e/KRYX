// One-to-one, seed-driven VM opcode variants. Each variant changes only the
// operand-field convention; it adds no VM instructions and performs the same
// Lua operation in the same operand order.

use crate::rng::Rng;

use super::opcodes::Op;
use super::{Arg, Ins, Proto};

const SWAP_TWO: &[usize] = &[1, 0];
const ROTATE_THREE: &[usize] = &[1, 2, 0];
const ROTATE_FOUR: &[usize] = &[1, 2, 3, 0];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MutationStats {
    pub eligible: usize,
    pub mutated: usize,
}

fn variant(op: Op) -> Option<(Op, &'static [usize])> {
    Some(match op {
        // [dst, constant] -> [constant, dst]
        Op::Load => (Op::LoadAlt, SWAP_TWO),
        // [dst, src] -> [src, dst]
        Op::Move => (Op::MoveAlt, SWAP_TWO),
        // [dst, table, key] -> [table, key, dst]
        Op::GetTable => (Op::GetTableAlt, ROTATE_THREE),
        // [table, key, value] -> [key, value, table]
        Op::SetTable => (Op::SetTableAlt, ROTATE_THREE),
        // [dst, lhs, rhs] -> [lhs, rhs, dst]. The source operand order is kept.
        Op::Add => (Op::AddAlt, ROTATE_THREE),
        Op::Sub => (Op::SubAlt, ROTATE_THREE),
        Op::Mul => (Op::MulAlt, ROTATE_THREE),
        Op::Div => (Op::DivAlt, ROTATE_THREE),
        Op::Concat => (Op::ConcatAlt, ROTATE_THREE),
        Op::Lt => (Op::LtAlt, ROTATE_THREE),
        Op::Eq => (Op::EqAlt, ROTATE_THREE),
        // [dst, src] -> [src, dst]
        Op::Not => (Op::NotAlt, SWAP_TWO),
        // [dst, x, y, k] -> [x, y, k, dst]
        Op::MulAddK => (Op::MulAddKAlt, ROTATE_FOUR),
        Op::MulSubK => (Op::MulSubKAlt, ROTATE_FOUR),
        Op::MulSubRK => (Op::MulSubRKAlt, ROTATE_FOUR),
        Op::AddModK => (Op::AddModKAlt, ROTATE_FOUR),
        Op::MulModK => (Op::MulModKAlt, ROTATE_FOUR),
        Op::ModAddK => (Op::ModAddKAlt, ROTATE_FOUR),
        Op::ModModK => (Op::ModModKAlt, ROTATE_FOUR),
        Op::AddAddK => (Op::AddAddKAlt, ROTATE_FOUR),
        Op::SubAddK => (Op::SubAddKAlt, ROTATE_FOUR),
        Op::SubSubK => (Op::SubSubKAlt, ROTATE_FOUR),
        Op::AddSubK => (Op::AddSubKAlt, ROTATE_FOUR),
        _ => return None,
    })
}

fn has_numeric_args(ins: &Ins, arity: usize) -> bool {
    ins.args.len() == arity && ins.args.iter().all(|arg| matches!(arg, Arg::N(_)))
}

fn mutate_instruction(ins: &mut Ins, rng: &mut Rng) -> bool {
    let Some((mutated_op, order)) = variant(ins.op) else {
        return false;
    };
    if !has_numeric_args(ins, order.len()) {
        return false;
    }

    // One bit per eligible instruction gives a mixed stream while keeping the
    // mutation pass cheap and reproducible for a given obfuscation seed.
    if rng.range(0, 1) == 0 {
        return false;
    }

    let original = ins.args.clone();
    ins.args = order.iter().map(|index| original[*index].clone()).collect();
    ins.op = mutated_op;
    true
}

/// Mutate eligible instructions in every prototype without changing code size
/// or control-flow addresses. Run after compiler optimization and before the
/// VM layout/data encoder.
pub fn run(proto: &mut Proto, rng: &mut Rng) -> MutationStats {
    let mut stats = MutationStats::default();
    for ins in &mut proto.code {
        let Some((_, order)) = variant(ins.op) else {
            continue;
        };
        if !has_numeric_args(ins, order.len()) {
            continue;
        }
        stats.eligible += 1;
        if mutate_instruction(ins, rng) {
            stats.mutated += 1;
        }
    }
    for child in &mut proto.children {
        let child_stats = run(child, rng);
        stats.eligible += child_stats.eligible;
        stats.mutated += child_stats.mutated;
    }
    stats
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::n;

    fn candidates() -> Vec<Ins> {
        vec![
            Ins::new(Op::Load, vec![n(1), n(2)]),
            Ins::new(Op::Move, vec![n(1), n(2)]),
            Ins::new(Op::GetTable, vec![n(1), n(2), n(3)]),
            Ins::new(Op::SetTable, vec![n(1), n(2), n(3)]),
            Ins::new(Op::Add, vec![n(1), n(2), n(3)]),
            Ins::new(Op::Sub, vec![n(1), n(2), n(3)]),
            Ins::new(Op::Mul, vec![n(1), n(2), n(3)]),
            Ins::new(Op::Div, vec![n(1), n(2), n(3)]),
            Ins::new(Op::Concat, vec![n(1), n(2), n(3)]),
            Ins::new(Op::Lt, vec![n(1), n(2), n(3)]),
            Ins::new(Op::Eq, vec![n(1), n(2), n(3)]),
            Ins::new(Op::Not, vec![n(1), n(2)]),
            Ins::new(Op::MulAddK, vec![n(1), n(2), n(3), n(4)]),
        ]
    }

    fn original_form(ins: &Ins) -> Ins {
        let (op, args) = match ins.op {
            Op::LoadAlt => (Op::Load, vec![ins.args[1].clone(), ins.args[0].clone()]),
            Op::MoveAlt => (Op::Move, vec![ins.args[1].clone(), ins.args[0].clone()]),
            Op::GetTableAlt => (
                Op::GetTable,
                vec![
                    ins.args[2].clone(),
                    ins.args[0].clone(),
                    ins.args[1].clone(),
                ],
            ),
            Op::SetTableAlt => (
                Op::SetTable,
                vec![
                    ins.args[2].clone(),
                    ins.args[0].clone(),
                    ins.args[1].clone(),
                ],
            ),
            Op::AddAlt => (
                Op::Add,
                vec![
                    ins.args[2].clone(),
                    ins.args[0].clone(),
                    ins.args[1].clone(),
                ],
            ),
            Op::SubAlt => (
                Op::Sub,
                vec![
                    ins.args[2].clone(),
                    ins.args[0].clone(),
                    ins.args[1].clone(),
                ],
            ),
            Op::MulAlt => (
                Op::Mul,
                vec![
                    ins.args[2].clone(),
                    ins.args[0].clone(),
                    ins.args[1].clone(),
                ],
            ),
            Op::DivAlt => (
                Op::Div,
                vec![
                    ins.args[2].clone(),
                    ins.args[0].clone(),
                    ins.args[1].clone(),
                ],
            ),
            Op::ConcatAlt => (
                Op::Concat,
                vec![
                    ins.args[2].clone(),
                    ins.args[0].clone(),
                    ins.args[1].clone(),
                ],
            ),
            Op::LtAlt => (
                Op::Lt,
                vec![
                    ins.args[2].clone(),
                    ins.args[0].clone(),
                    ins.args[1].clone(),
                ],
            ),
            Op::EqAlt => (
                Op::Eq,
                vec![
                    ins.args[2].clone(),
                    ins.args[0].clone(),
                    ins.args[1].clone(),
                ],
            ),
            Op::MulAddKAlt => (
                Op::MulAddK,
                vec![
                    ins.args[3].clone(),
                    ins.args[0].clone(),
                    ins.args[1].clone(),
                    ins.args[2].clone(),
                ],
            ),
            Op::NotAlt => (Op::Not, vec![ins.args[1].clone(), ins.args[0].clone()]),
            _ => return ins.clone(),
        };
        Ins {
            op,
            args,
            line: ins.line,
        }
    }

    fn sample_proto(repeats: usize) -> Proto {
        let candidates = candidates();
        Proto {
            code: (0..repeats).flat_map(|_| candidates.clone()).collect(),
            ..Proto::default()
        }
    }

    #[test]
    fn mutation_is_seeded_and_preserves_instruction_count_and_operands() {
        let original = sample_proto(64);
        let mut a = original.clone();
        let mut b = original.clone();
        let mut c = original.clone();
        let stats_a = run(&mut a, &mut Rng::new(42));
        let stats_b = run(&mut b, &mut Rng::new(42));
        run(&mut c, &mut Rng::new(43));

        assert_eq!(stats_a, stats_b);
        assert_eq!(stats_a.eligible, original.code.len());
        assert!(stats_a.mutated > 0);
        assert!(stats_a.mutated < stats_a.eligible);
        assert_eq!(a.code, b.code);
        assert_ne!(a.code, c.code);
        assert_eq!(a.code.len(), original.code.len());
        assert!(a
            .code
            .iter()
            .zip(&original.code)
            .all(|(mutated, original)| original_form(mutated) == *original));
    }

    #[test]
    fn mutation_recurses_into_child_prototypes() {
        let mut proto = Proto {
            children: vec![sample_proto(16)],
            ..Proto::default()
        };
        let stats = run(&mut proto, &mut Rng::new(7));
        assert_eq!(stats.eligible, 16 * candidates().len());
        assert!(stats.mutated > 0);
        assert!(proto.children[0]
            .code
            .iter()
            .any(|ins| matches!(ins.op, Op::LoadAlt | Op::MoveAlt | Op::AddAlt)));
    }

    #[test]
    fn mutation_accepts_compiler_generated_instruction_streams() {
        let (mut ast, _) = crate::parse_str(
            b"local t = {}\nlocal x = 1\nx = x + 2\nt[x] = x\nreturn t[x]",
            crate::lex::LuaVersion::Lua51,
        )
        .unwrap();
        let mut proto = crate::vm::compile(&mut ast).unwrap();
        let original_len = proto.code.len();
        let stats = run(&mut proto, &mut Rng::new(42));
        assert!(stats.eligible > 0);
        assert!(stats.mutated > 0);
        assert_eq!(proto.code.len(), original_len);
    }
}
