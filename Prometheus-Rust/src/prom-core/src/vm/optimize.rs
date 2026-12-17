// conservative basic-block-local peephole passes for vm prototypes.

use std::collections::HashSet;

use super::opcodes::Op;
use super::{n, Arg, Ins, Proto};

#[derive(Clone)]
struct Item {
    pc: usize,
    ins: Ins,
}

struct Out {
    ins: Ins,
    pcs: Vec<usize>,
}

fn is_unary(op: Op) -> bool {
    matches!(op, Op::Not | Op::Neg | Op::Len)
}

fn is_binary(op: Op) -> bool {
    matches!(
        op,
        Op::Add
            | Op::Sub
            | Op::Mul
            | Op::Div
            | Op::IDiv
            | Op::Mod
            | Op::Pow
            | Op::Concat
            | Op::Lt
            | Op::Le
            | Op::Gt
            | Op::Ge
            | Op::Eq
            | Op::Ne
    )
}

fn is_call(op: Op) -> bool {
    matches!(op, Op::Call | Op::Call0 | Op::Call1 | Op::Call2 | Op::Call3)
}

fn is_tail_call(op: Op) -> bool {
    matches!(
        op,
        Op::TailCall | Op::TailCall0 | Op::TailCall1 | Op::TailCall2 | Op::TailCall3
    )
}

fn is_return(op: Op) -> bool {
    matches!(
        op,
        Op::Return | Op::Return0 | Op::Return1 | Op::Return2 | Op::Return3
    )
}

fn is_write(op: Op) -> bool {
    matches!(
        op,
        Op::Load
            | Op::Cell
            | Op::GetCell
            | Op::GetUp
            | Op::Global
            | Op::GetTable
            | Op::Table
            | Op::Args
            | Op::Take
            | Op::Vararg
            | Op::Closure
    ) || is_unary(op)
        || is_binary(op)
}

fn producer(ins: &Ins) -> Option<i64> {
    if matches!(
        ins.op,
        Op::Load
            | Op::Nil
            | Op::Global
            | Op::GetUp
            | Op::GetCell
            | Op::GetTable
            | Op::Not
            | Op::Neg
            | Op::Len
    ) || is_binary(ins.op)
    {
        return Some(ins.args[0].num());
    }
    if is_call(ins.op) && ins.args.get(3).map(|a| a.num()) == Some(1) {
        return Some(ins.args[0].num());
    }
    None
}

fn terminal(op: Op) -> bool {
    op == Op::Jmp || is_return(op) || is_tail_call(op)
}

// track only values proven nil; an unknown writer invalidates the proof
fn update_nil(state: &mut HashSet<u32>, ins: &Ins) {
    let op = ins.op;
    if op == Op::Clear {
        state.insert(ins.args[0].num() as u32);
        return;
    }
    if op == Op::ClearS {
        if let Some(Arg::L(regs)) = ins.args.first() {
            for reg in regs {
                state.insert(*reg as u32);
            }
        }
        return;
    }
    if op == Op::Nil {
        state.insert(ins.args[0].num() as u32);
        return;
    }
    if op == Op::Move {
        let dst = ins.args[0].num() as u32;
        let src = ins.args[1].num() as u32;
        if state.contains(&src) {
            state.insert(dst);
        } else {
            state.remove(&dst);
        }
        return;
    }
    if op == Op::JTrue || op == Op::JFalse {
        state.insert(ins.args[0].num() as u32);
        return;
    }
    if op == Op::ForPrep {
        for i in 0..3 {
            state.remove(&(ins.args[i].num() as u32));
        }
        return;
    }
    if op == Op::ForCheck {
        state.remove(&(ins.args[0].num() as u32));
        return;
    }
    if op == Op::Expand {
        return;
    }
    if is_call(op) {
        if ins.args.get(3).map(|a| a.num()).unwrap_or(0) == 0 {
            return;
        }
        state.remove(&(ins.args[0].num() as u32));
        return;
    }
    if is_write(op) {
        state.remove(&(ins.args[0].num() as u32));
        return;
    }
    if op == Op::Jmp
        || op == Op::SetCell
        || op == Op::SetUp
        || op == Op::SetGlobal
        || op == Op::SetTable
        || is_tail_call(op)
        || is_return(op)
    {
        return;
    }
    state.clear();
}

fn initial_nil(proto: &Proto, first: usize) -> HashSet<u32> {
    let mut state = HashSet::new();
    if first != 1 {
        return state;
    }
    // a back edge to the first block can carry values from an earlier pass
    for ins in &proto.code {
        if (ins.op == Op::Jmp && ins.args[0].num() == 1)
            || ((ins.op == Op::JTrue || ins.op == Op::JFalse) && ins.args[1].num() == 1)
        {
            return state;
        }
    }
    for reg in 1..=proto.max_register {
        state.insert(reg);
    }
    for (reg, _) in &proto.params {
        state.remove(reg);
    }
    state
}

fn emit_item(result: &mut Vec<Item>, state: &mut HashSet<u32>, item: Item) {
    update_nil(state, &item.ins);
    result.push(item);
}

fn rewrite_block(block: Vec<Item>, proto: &Proto) -> Vec<Item> {
    let mut result: Vec<Item> = Vec::new();
    let mut state = initial_nil(proto, block[0].pc);
    let mut i = 0usize;
    while i < block.len() {
        let item = block[i].clone();
        let ins = item.ins.clone();
        let dst = producer(&ins);
        let handled_dst = if let Some(dst) = dst {
            if state.contains(&(dst as u32)) {
                let mut move_at = i + 1;
                while move_at < block.len() && block[move_at].ins.op == Op::Clear {
                    move_at += 1;
                }
                let move_candidate = move_at < block.len()
                    && block[move_at].ins.op == Op::Move
                    && block[move_at].ins.args[1].num() == dst;
                if move_candidate {
                    let target = block[move_at].ins.args[0].num();
                    let mut ok = target != dst;
                    for item in &block[i + 1..move_at] {
                        let reg = item.ins.args[0].num();
                        if reg == dst || reg == target {
                            ok = false;
                        }
                    }
                    let mut last = move_at + 1;
                    let mut found = false;
                    while ok && last < block.len() && block[last].ins.op == Op::Clear {
                        let reg = block[last].ins.args[0].num();
                        if reg == target {
                            ok = false;
                        }
                        if reg == dst {
                            found = true;
                            break;
                        }
                        last += 1;
                    }
                    if ok && found {
                        let mut changed = ins.clone();
                        changed.args[0] = n(target);
                        emit_item(
                            &mut result,
                            &mut state,
                            Item {
                                pc: item.pc,
                                ins: changed,
                            },
                        );
                        for entry in &block[i + 1..move_at] {
                            emit_item(&mut result, &mut state, entry.clone());
                        }
                        for entry in &block[move_at + 1..=last] {
                            if entry.ins.args[0].num() != dst {
                                emit_item(&mut result, &mut state, entry.clone());
                            }
                        }
                        i = last + 1;
                        true
                    } else {
                        false
                    }
                } else {
                    false
                }
            } else {
                false
            }
        } else {
            false
        };
        if handled_dst {
            continue;
        }
        if ins.op == Op::Move {
            let temp = ins.args[0].num();
            let source = ins.args[1].num();
            let mut handled = false;
            if temp != source && state.contains(&(temp as u32)) {
                let mut consumer = i + 1;
                while consumer < block.len() {
                    let pure = block[consumer].ins.op;
                    if pure != Op::Load && pure != Op::Nil {
                        break;
                    }
                    let written = block[consumer].ins.args[0].num();
                    if written == temp || written == source {
                        break;
                    }
                    consumer += 1;
                }
                if consumer < block.len() {
                    let use_ins = block[consumer].ins.clone();
                    let use_op = use_ins.op;
                    let used = (is_unary(use_op)
                        && use_ins.args.get(2).map(|a| a.num()) == Some(temp))
                        || (is_binary(use_op)
                            && (use_ins.args.get(2).map(|a| a.num()) == Some(temp)
                                || use_ins.args.get(3).map(|a| a.num()) == Some(temp)));
                    if used && use_ins.args[0].num() != temp {
                        let mut last = consumer + 1;
                        let mut found = false;
                        while last < block.len() && block[last].ins.op == Op::Clear {
                            if block[last].ins.args[0].num() == temp {
                                found = true;
                                break;
                            }
                            last += 1;
                        }
                        if found {
                            for entry in &block[i + 1..consumer] {
                                emit_item(&mut result, &mut state, entry.clone());
                            }
                            let mut changed = use_ins.clone();
                            if changed.args[2].num() == temp {
                                changed.args[2] = n(source);
                            }
                            if changed.args.len() > 3 && changed.args[3].num() == temp {
                                changed.args[3] = n(source);
                            }
                            emit_item(
                                &mut result,
                                &mut state,
                                Item {
                                    pc: block[consumer].pc,
                                    ins: changed,
                                },
                            );
                            for entry in &block[consumer + 1..=last] {
                                if entry.ins.args[0].num() != temp {
                                    emit_item(&mut result, &mut state, entry.clone());
                                }
                            }
                            i = last + 1;
                            handled = true;
                        }
                    }
                }
            }
            if handled {
                continue;
            }
        }
        emit_item(&mut result, &mut state, item);
        i += 1;
    }
    result
}

fn flush_pending(pending: &mut Vec<Item>, output: &mut Vec<Out>) {
    if pending.is_empty() {
        return;
    }
    if pending.len() > 1 {
        let regs: Vec<i64> = pending.iter().map(|item| item.ins.args[0].num()).collect();
        let pcs: Vec<usize> = pending.iter().map(|item| item.pc).collect();
        output.push(Out {
            ins: Ins {
                op: Op::ClearS,
                args: vec![Arg::L(regs)],
                line: pending[0].ins.line,
            },
            pcs,
        });
    } else {
        for item in pending.drain(..) {
            output.push(Out {
                ins: item.ins,
                pcs: vec![item.pc],
            });
        }
    }
    pending.clear();
}

fn compact_block(block: &[Item], proto: &Proto, output: &mut Vec<Out>) {
    let mut state = initial_nil(proto, block[0].pc);
    let mut pending: Vec<Item> = Vec::new();
    for item in block {
        let ins = &item.ins;
        if ins.op == Op::Clear {
            let reg = ins.args[0].num() as u32;
            if !state.contains(&reg) {
                pending.push(item.clone());
                state.insert(reg);
            }
        } else {
            flush_pending(&mut pending, output);
            update_nil(&mut state, ins);
            output.push(Out {
                ins: ins.clone(),
                pcs: vec![item.pc],
            });
        }
    }
    flush_pending(&mut pending, output);
}

fn optimize_code(proto: &mut Proto) {
    let count = proto.code.len();
    if count == 0 {
        return;
    }
    let mut leaders = vec![false; count + 2];
    leaders[1] = true;
    leaders[count + 1] = true;
    for pc in 1..=count {
        let ins = &proto.code[pc - 1];
        match ins.op {
            Op::Jmp => {
                leaders[pc + 1] = true;
                leaders[ins.args[0].num() as usize] = true;
            }
            Op::JTrue | Op::JFalse => {
                leaders[pc + 1] = true;
                leaders[ins.args[1].num() as usize] = true;
            }
            op if terminal(op) => leaders[pc + 1] = true,
            _ => {}
        }
    }
    let mut starts = Vec::new();
    for (off, &is_leader) in leaders[1..=count + 1].iter().enumerate() {
        if is_leader {
            starts.push(off + 1);
        }
    }
    let mut output: Vec<Out> = Vec::new();
    let mut old_to_new = vec![0i64; count + 2];
    for b in 0..starts.len() - 1 {
        let first = starts[b];
        let last = starts[b + 1] - 1;
        let block: Vec<Item> = (first..=last)
            .map(|pc| Item {
                pc,
                ins: proto.code[pc - 1].clone(),
            })
            .collect();
        let rewritten = rewrite_block(block, proto);
        let before = output.len();
        compact_block(&rewritten, proto, &mut output);
        // map retained and batched original instructions to their emitted pc
        for index in before + 1..=output.len() {
            for pc in &output[index - 1].pcs {
                old_to_new[*pc] = index as i64;
            }
        }
        let mut next_pc = output.len() as i64 + 1;
        for pc in (first..=last).rev() {
            if old_to_new[pc] != 0 {
                next_pc = old_to_new[pc];
            } else {
                old_to_new[pc] = next_pc;
            }
        }
    }
    old_to_new[count + 1] = output.len() as i64 + 1;
    for entry in &mut output {
        match entry.ins.op {
            Op::Jmp => {
                let target = entry.ins.args[0].num() as usize;
                entry.ins.args[0] = n(old_to_new[target]);
            }
            Op::JTrue | Op::JFalse => {
                let target = entry.ins.args[1].num() as usize;
                entry.ins.args[1] = n(old_to_new[target]);
            }
            _ => {}
        }
    }
    proto.code = output.into_iter().map(|entry| entry.ins).collect();
}

pub fn run(proto: &mut Proto) {
    for child in &mut proto.children {
        run(child);
    }
    optimize_code(proto);
}
