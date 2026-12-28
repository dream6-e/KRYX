// Shuffle VM basic-block chains and indirect all explicit branch targets.
//
// Blocks that rely on the VM's implicit pc+1 path stay in the same physical
// chain, so the transform adds no bytecode instructions. Explicit branches use
// per-prototype random tokens, resolved once during runtime bytecode unsealing.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::mem;

use crate::rng::Rng;

use super::opcodes::is_cmp_jump;
use super::{Arg, Ins, Op, Proto};

#[derive(Clone, Copy)]
enum TargetSlot {
    Arg(usize),
    List { arg: usize, index: usize },
}

#[derive(Clone, Copy)]
struct Block {
    start: usize,
    end: usize,
    falls_through: bool,
}

fn target_slots(ins: &Ins) -> Option<Vec<TargetSlot>> {
    let arg = |index| ins.args.get(index).map(|_| vec![TargetSlot::Arg(index)]);
    match ins.op {
        Op::Jmp => arg(0),
        Op::JTrue | Op::JFalse => arg(1),
        op if is_cmp_jump(op) => arg(2),
        Op::ForNext => arg(3),
        Op::IterNext => match ins.args.get(3) {
            Some(Arg::L(list)) if list.len() >= 4 => {
                let mut slots = vec![TargetSlot::List { arg: 3, index: 0 }];
                if list[3] != 0 {
                    slots.push(TargetSlot::List { arg: 3, index: 3 });
                }
                Some(slots)
            }
            _ => None,
        },
        _ => Some(Vec::new()),
    }
}

fn read_target(ins: &Ins, slot: TargetSlot) -> Option<i64> {
    match slot {
        TargetSlot::Arg(index) => match ins.args.get(index) {
            Some(Arg::N(value)) => Some(*value),
            _ => None,
        },
        TargetSlot::List { arg, index } => match ins.args.get(arg) {
            Some(Arg::L(values)) => values.get(index).copied(),
            _ => None,
        },
    }
}

fn write_target(ins: &mut Ins, slot: TargetSlot, value: i64) -> bool {
    match slot {
        TargetSlot::Arg(index) => match ins.args.get_mut(index) {
            Some(Arg::N(target)) => {
                *target = value;
                true
            }
            _ => false,
        },
        TargetSlot::List { arg, index } => match ins.args.get_mut(arg) {
            Some(Arg::L(values)) => match values.get_mut(index) {
                Some(target) => {
                    *target = value;
                    true
                }
                None => false,
            },
            _ => false,
        },
    }
}

fn is_return(op: Op) -> bool {
    matches!(
        op,
        Op::Return | Op::Return0 | Op::Return1 | Op::Return2 | Op::Return3
    )
}

fn is_tail_call(op: Op) -> bool {
    matches!(
        op,
        Op::TailCall | Op::TailCall0 | Op::TailCall1 | Op::TailCall2 | Op::TailCall3
    )
}

fn ends_block(op: Op) -> bool {
    matches!(
        op,
        Op::Jmp | Op::JTrue | Op::JFalse | Op::ForNext | Op::IterNext
    ) || is_cmp_jump(op)
        || is_return(op)
        || is_tail_call(op)
}

fn falls_through(ins: &Ins) -> Option<bool> {
    match ins.op {
        Op::Jmp => Some(false),
        Op::Return | Op::Return0 | Op::Return1 | Op::Return2 | Op::Return3 => Some(false),
        Op::TailCall | Op::TailCall0 | Op::TailCall1 | Op::TailCall2 | Op::TailCall3 => Some(false),
        Op::IterNext => match ins.args.get(3) {
            Some(Arg::L(list)) if list.len() >= 4 => Some(list[3] == 0),
            _ => None,
        },
        _ => Some(true),
    }
}

fn basic_blocks(code: &[Ins]) -> Option<Vec<Block>> {
    let count = code.len();
    if count == 0 {
        return Some(Vec::new());
    }

    let mut leaders = vec![false; count + 2];
    leaders[1] = true;
    leaders[count + 1] = true;

    for (index, ins) in code.iter().enumerate() {
        let pc = index + 1;
        for slot in target_slots(ins)? {
            let target = read_target(ins, slot)?;
            if target < 1 || target > count as i64 + 1 {
                return None;
            }
            if target <= count as i64 {
                leaders[target as usize] = true;
            }
        }
        if ends_block(ins.op) {
            leaders[pc + 1] = true;
        }
    }

    let starts: Vec<usize> = (1..=count + 1).filter(|pc| leaders[*pc]).collect();
    let mut blocks = Vec::with_capacity(starts.len().saturating_sub(1));
    for pair in starts.windows(2) {
        let start = pair[0];
        let end = pair[1] - 1;
        let tail = code.get(end - 1)?;
        blocks.push(Block {
            start,
            end,
            falls_through: falls_through(tail)?,
        });
    }
    Some(blocks)
}

fn reorder_blocks(code: &mut Vec<Ins>, rng: &mut Rng) -> Option<()> {
    let blocks = basic_blocks(code)?;
    if blocks.len() < 2 {
        return Some(());
    }

    // Coalesce adjacent blocks connected by the VM's implicit pc+1 edge.
    // Shuffling these chains preserves that edge without inserting extra JMPs.
    let mut chains: Vec<Vec<usize>> = Vec::new();
    let mut chain = Vec::new();
    for (index, block) in blocks.iter().enumerate() {
        chain.push(index);
        if !block.falls_through || index + 1 == blocks.len() {
            chains.push(mem::take(&mut chain));
        }
    }
    debug_assert!(chain.is_empty());
    if chains.len() < 2 {
        return Some(());
    }

    // Entry must remain at pc=1 because VM tail-calls restart at that address.
    // If the final instruction falls off the end, keep its chain last as well.
    let exit_chain = blocks
        .last()
        .filter(|block| block.falls_through)
        .map(|_| chains.len() - 1);
    let mut movable: Vec<usize> = (1..chains.len())
        .filter(|index| Some(*index) != exit_chain)
        .collect();
    let original = movable.clone();
    rng.shuffle(&mut movable);
    if movable.len() > 1 && movable == original {
        movable.rotate_left(1);
    }

    let mut order = Vec::with_capacity(chains.len());
    order.push(0);
    order.extend(movable);
    if let Some(exit) = exit_chain {
        if exit != 0 {
            order.push(exit);
        }
    }
    debug_assert_eq!(order.len(), chains.len());

    let count = code.len();
    let mut old_to_new = vec![0i64; count + 2];
    old_to_new[count + 1] = count as i64 + 1;
    let mut reordered = Vec::with_capacity(count);
    for chain_index in order {
        for &block_index in &chains[chain_index] {
            let block = blocks[block_index];
            for old_pc in block.start..=block.end {
                old_to_new[old_pc] = reordered.len() as i64 + 1;
                reordered.push(code[old_pc - 1].clone());
            }
        }
    }
    debug_assert_eq!(reordered.len(), count);

    for ins in &mut reordered {
        for slot in target_slots(ins)? {
            let old_target = read_target(ins, slot)?;
            let new_target = *old_to_new.get(old_target as usize)?;
            if new_target == 0 || !write_target(ins, slot, new_target) {
                return None;
            }
        }
    }
    *code = reordered;
    Some(())
}

fn make_jump_map(proto: &mut Proto, rng: &mut Rng) -> Option<()> {
    let mut targets = BTreeSet::new();
    for ins in &proto.code {
        for slot in target_slots(ins)? {
            targets.insert(read_target(ins, slot)?);
        }
    }
    if targets.is_empty() {
        proto.jump_map.clear();
        return Some(());
    }

    let targets: Vec<i64> = targets.into_iter().collect();
    let target_count = i64::try_from(targets.len()).ok()?;
    let token_limit = target_count
        .saturating_mul(4)
        .max(16)
        .min(1_000_000_000)
        .max(target_count);
    let mut used = HashSet::with_capacity(targets.len());
    let mut tokens = Vec::with_capacity(targets.len());
    while tokens.len() < targets.len() {
        let token = rng.range(1, token_limit);
        if used.insert(token) {
            tokens.push(token);
        }
    }

    let mut target_to_token = HashMap::with_capacity(targets.len());
    let mut jump_map = Vec::with_capacity(targets.len());
    for (target, token) in targets.into_iter().zip(tokens) {
        target_to_token.insert(target, token);
        // Key = encoded branch operand; value = physical instruction address.
        jump_map.push((token, target));
    }

    for ins in &mut proto.code {
        for slot in target_slots(ins)? {
            let target = read_target(ins, slot)?;
            let token = *target_to_token.get(&target)?;
            if !write_target(ins, slot, token) {
                return None;
            }
        }
    }
    proto.jump_map = jump_map;
    Some(())
}

fn identity_jump_map(proto: &mut Proto) {
    let mut targets = BTreeSet::new();
    for ins in &proto.code {
        if let Some(slots) = target_slots(ins) {
            for slot in slots {
                if let Some(target) = read_target(ins, slot) {
                    targets.insert(target);
                }
            }
        }
    }
    proto.jump_map = targets.into_iter().map(|target| (target, target)).collect();
}

/// Apply bytecode-level control-flow indirection to this prototype and children.
/// The pass is intended to run once, immediately before VM data is encoded.
pub fn run(proto: &mut Proto, rng: &mut Rng) {
    if proto.jump_map.is_empty() {
        let transformed =
            reorder_blocks(&mut proto.code, rng).is_some() && make_jump_map(proto, rng).is_some();
        if !transformed {
            identity_jump_map(proto);
        }
    }
    for child in &mut proto.children {
        run(child, rng);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marked(op: Op, args: Vec<Arg>, line: u32) -> Ins {
        let mut ins = Ins::new(op, args);
        ins.line = line;
        ins
    }

    fn branch_program() -> Proto {
        Proto {
            code: vec![
                marked(Op::JFalse, vec![crate::vm::n(1), crate::vm::n(4)], 1),
                marked(Op::Nil, vec![crate::vm::n(10)], 2),
                marked(Op::Jmp, vec![crate::vm::n(9)], 3),
                marked(Op::JFalse, vec![crate::vm::n(2), crate::vm::n(7)], 4),
                marked(Op::Nil, vec![crate::vm::n(11)], 5),
                marked(Op::Jmp, vec![crate::vm::n(9)], 6),
                marked(Op::Nil, vec![crate::vm::n(12)], 7),
                marked(Op::Jmp, vec![crate::vm::n(9)], 8),
                marked(Op::Return0, vec![], 9),
            ],
            ..Proto::default()
        }
    }

    fn resolved_target(proto: &Proto, encoded: i64) -> usize {
        proto
            .jump_map
            .iter()
            .find_map(|(token, target)| (*token == encoded).then_some(*target as usize))
            .unwrap_or(encoded as usize)
    }

    fn trace(proto: &Proto, first: bool, second: bool) -> Vec<u32> {
        let mut values = HashMap::from([(1i64, first), (2i64, second)]);
        let mut pc = 1usize;
        let mut seen = Vec::new();
        for _ in 0..64 {
            let ins = proto.code.get(pc - 1).expect("valid pc");
            match ins.op {
                Op::Jmp => {
                    pc = resolved_target(proto, ins.args[0].num());
                }
                Op::JFalse | Op::JTrue => {
                    let reg = ins.args[0].num();
                    let value = values.remove(&reg).unwrap_or(false);
                    let take = if ins.op == Op::JFalse { !value } else { value };
                    if take {
                        pc = resolved_target(proto, ins.args[1].num());
                    } else {
                        pc += 1;
                    }
                }
                op if is_return(op) => return seen,
                _ => {
                    if ins.line != 0 {
                        seen.push(ins.line);
                    }
                    pc += 1;
                }
            }
        }
        panic!("control-flow trace did not return");
    }

    #[test]
    fn randomizes_branch_arms_without_changing_their_behavior() {
        let original = branch_program();
        let mut transformed = original.clone();
        run(&mut transformed, &mut Rng::new(27));

        assert_eq!(transformed.code.len(), original.code.len());
        assert!(!transformed.jump_map.is_empty());
        let original_order: Vec<u32> = original.code.iter().map(|ins| ins.line).collect();
        let transformed_order: Vec<u32> = transformed.code.iter().map(|ins| ins.line).collect();
        assert_ne!(transformed_order, original_order);

        for (first, second, expected) in [
            (true, true, vec![2]),
            (true, false, vec![2]),
            (false, true, vec![5]),
            (false, false, vec![7]),
        ] {
            assert_eq!(trace(&original, first, second), expected);
            assert_eq!(trace(&transformed, first, second), expected);
        }

        let map: HashMap<i64, i64> = transformed.jump_map.iter().copied().collect();
        for ins in &transformed.code {
            for slot in target_slots(ins).unwrap() {
                let token = read_target(ins, slot).unwrap();
                assert!(map.contains_key(&token));
                assert!((1..=transformed.code.len() as i64 + 1).contains(&map[&token]));
            }
        }
    }

    #[test]
    fn remaps_every_branch_operand_kind_and_preserves_zero_iter_target() {
        let original = Proto {
            code: vec![
                marked(Op::JFalse, vec![crate::vm::n(1), crate::vm::n(4)], 1),
                marked(Op::Nil, vec![crate::vm::n(9)], 2),
                marked(Op::Jmp, vec![crate::vm::n(11)], 3),
                marked(Op::JTrue, vec![crate::vm::n(2), crate::vm::n(7)], 4),
                marked(
                    Op::ForNext,
                    vec![
                        crate::vm::n(3),
                        crate::vm::n(4),
                        crate::vm::n(1),
                        crate::vm::n(8),
                    ],
                    5,
                ),
                marked(Op::Nil, vec![crate::vm::n(10)], 6),
                marked(
                    Op::IterNext,
                    vec![
                        crate::vm::n(1),
                        crate::vm::n(2),
                        crate::vm::n(3),
                        Arg::L(vec![10, 4, 5, 9]),
                    ],
                    7,
                ),
                marked(Op::Nil, vec![crate::vm::n(11)], 8),
                marked(Op::Jmp, vec![crate::vm::n(11)], 9),
                marked(
                    Op::IterNext,
                    vec![
                        crate::vm::n(1),
                        crate::vm::n(2),
                        crate::vm::n(3),
                        Arg::L(vec![8, 4, 5, 0]),
                    ],
                    10,
                ),
                marked(Op::Return0, vec![], 11),
            ],
            ..Proto::default()
        };
        let mut transformed = original.clone();
        run(&mut transformed, &mut Rng::new(81));
        let map: HashMap<i64, i64> = transformed.jump_map.iter().copied().collect();

        for old_ins in &original.code {
            let new_ins = transformed
                .code
                .iter()
                .find(|ins| ins.line == old_ins.line)
                .expect("instruction preserved");
            for slot in target_slots(old_ins).unwrap() {
                let old_target = read_target(old_ins, slot).unwrap();
                let expected_line = if old_target <= original.code.len() as i64 {
                    Some(original.code[old_target as usize - 1].line)
                } else {
                    None
                };
                let token = read_target(new_ins, slot).unwrap();
                let actual_target = *map.get(&token).expect("target token mapped");
                let actual_line = if actual_target <= transformed.code.len() as i64 {
                    Some(transformed.code[actual_target as usize - 1].line)
                } else {
                    None
                };
                assert_eq!(
                    actual_line, expected_line,
                    "branch at line {}",
                    old_ins.line
                );
            }
        }

        let zero_iter = transformed
            .code
            .iter()
            .find(|ins| ins.line == 10)
            .expect("zero-target iterator");
        assert!(matches!(
            zero_iter.args.get(3),
            Some(Arg::L(list)) if list[3] == 0
        ));
    }

    #[test]
    fn uses_the_same_layout_for_the_same_seed_and_transforms_children() {
        let mut first = branch_program();
        let mut second = branch_program();
        run(&mut first, &mut Rng::new(123));
        run(&mut second, &mut Rng::new(123));
        assert_eq!(first.code, second.code);
        assert_eq!(first.jump_map, second.jump_map);

        let mut parent = Proto {
            code: vec![Ins::new(Op::Return0, vec![])],
            children: vec![branch_program()],
            ..Proto::default()
        };
        run(&mut parent, &mut Rng::new(2));
        assert!(!parent.children[0].jump_map.is_empty());
    }
}
