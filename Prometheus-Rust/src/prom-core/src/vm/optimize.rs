// conservative basic-block-local peephole passes for vm prototypes.

use std::collections::HashSet;

use super::opcodes::Op;
use super::{n, Arg, Ins, KConst, Proto};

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
    matches!(op, Op::Not | Op::Neg | Op::Len | Op::NotAlt)
}

fn is_binary(op: Op) -> bool {
    matches!(
        op,
        Op::Add
            | Op::AddAlt
            | Op::Sub
            | Op::SubAlt
            | Op::Mul
            | Op::MulAlt
            | Op::Div
            | Op::DivAlt
            | Op::IDiv
            | Op::Mod
            | Op::Pow
            | Op::Concat
            | Op::ConcatAlt
            | Op::Lt
            | Op::LtAlt
            | Op::Le
            | Op::Gt
            | Op::Ge
            | Op::Eq
            | Op::EqAlt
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

fn destination_index(op: Op) -> usize {
    match op {
        Op::LoadAlt | Op::MoveAlt | Op::NotAlt => 1,
        Op::GetTableAlt
        | Op::AddAlt
        | Op::SubAlt
        | Op::MulAlt
        | Op::DivAlt
        | Op::ConcatAlt
        | Op::LtAlt
        | Op::EqAlt => 2,
        _ => 0,
    }
}

fn destination(ins: &Ins) -> Option<i64> {
    ins.args.get(destination_index(ins.op)).map(Arg::num)
}

fn is_write(op: Op) -> bool {
    matches!(
        op,
        Op::Load
            | Op::LoadAlt
            | Op::Cell
            | Op::GetCell
            | Op::GetUp
            | Op::Global
            | Op::GetTable
            | Op::GetTableAlt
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
            | Op::LoadAlt
            | Op::Nil
            | Op::Global
            | Op::GetUp
            | Op::GetCell
            | Op::GetTable
            | Op::GetTableAlt
            | Op::Not
            | Op::Neg
            | Op::Len
            | Op::NotAlt
    ) || is_binary(ins.op)
    {
        return destination(ins);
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
    if op == Op::Move || op == Op::MoveAlt {
        let (dst_index, src_index) = if op == Op::MoveAlt { (1, 0) } else { (0, 1) };
        let dst = ins.args[dst_index].num() as u32;
        let src = ins.args[src_index].num() as u32;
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
    if op == Op::ForNext {
        state.remove(&(ins.args[0].num() as u32));
        return;
    }
    if op == Op::IterNext {
        state.remove(&(ins.args[2].num() as u32));
        if let Some(Arg::L(list)) = ins.args.get(3) {
            for v in list.iter().skip(1).take(2) {
                state.remove(&(v.unsigned_abs() as u32));
            }
        }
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
        if let Some(dst) = destination(ins) {
            state.remove(&(dst as u32));
        }
        return;
    }
    if op == Op::Jmp
        || op == Op::SetCell
        || op == Op::SetUp
        || op == Op::SetGlobal
        || op == Op::SetTable
        || op == Op::SetTableAlt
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
            || (ins.op == Op::ForNext && ins.args[3].num() == 1)
            || (ins.op == Op::IterNext
                && matches!(ins.args.get(3), Some(Arg::L(list))
                    if !list.is_empty() && (list[0] == 1 || list.get(3) == Some(&1))))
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
                    if ok && is_call(ins.op) && reads_reg(proto, &ins, target as u32) {
                        ok = false;
                    }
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

fn successors_of(ins: &Ins, pc: usize, count: usize) -> Vec<usize> {
    let mut out = Vec::new();
    let push = |out: &mut Vec<usize>, target: i64| {
        if target >= 1 && target as usize <= count {
            out.push(target as usize);
        }
    };
    match ins.op {
        Op::Jmp => push(&mut out, ins.args[0].num()),
        Op::JTrue | Op::JFalse => {
            push(&mut out, ins.args[1].num());
            if pc < count {
                out.push(pc + 1);
            }
        }
        Op::ForNext => {
            push(&mut out, ins.args[3].num());
            if pc < count {
                out.push(pc + 1);
            }
        }
        Op::IterNext => {
            if let Some(Arg::L(list)) = ins.args.get(3) {
                if !list.is_empty() {
                    push(&mut out, list[0]);
                }
                if let Some(back) = list.get(3) {
                    if *back > 0 {
                        push(&mut out, *back);
                    } else if pc < count {
                        out.push(pc + 1);
                    }
                } else if pc < count {
                    out.push(pc + 1);
                }
            } else if pc < count {
                out.push(pc + 1);
            }
        }
        op if terminal(op) => {}
        _ => {
            if pc < count {
                out.push(pc + 1);
            }
        }
    }
    out
}

fn is_hazard(op: Op) -> bool {
    !matches!(
        op,
        Op::Load
            | Op::LoadAlt
            | Op::Nil
            | Op::Move
            | Op::MoveAlt
            | Op::Clear
            | Op::ClearS
            | Op::Jmp
            | Op::JTrue
            | Op::JFalse
            | Op::ForCheck
            | Op::ForNext
            | Op::GetCell
            | Op::SetCell
            | Op::GetUp
            | Op::SetUp
            | Op::Take
            | Op::Vararg
            | Op::GetSort
            | Op::Return0
            | Op::Return1
            | Op::Return2
            | Op::Return3
    )
}

fn list_has_reg(ins: &Ins, idx: usize, r: u32) -> bool {
    match ins.args.get(idx) {
        Some(Arg::L(list)) => list.iter().any(|v| *v >= 0 && *v as u32 == r),
        _ => false,
    }
}

fn reads_reg(proto: &Proto, ins: &Ins, r: u32) -> bool {
    let num = |i: usize| ins.args.get(i).map(|a| a.num() as u32);
    let eq = |i: usize| num(i) == Some(r);
    match ins.op {
        Op::Move | Op::Cell | Op::GetCell | Op::SetUp | Op::SetGlobal | Op::Take => eq(1),
        Op::MoveAlt => eq(0),
        Op::SetCell => eq(0) || eq(1),
        Op::IterCheck => eq(0),
        Op::GetTable => eq(1) || eq(2),
        Op::GetTableAlt => eq(0) || eq(1),
        Op::CheckMethod | Op::SetTable | Op::SetTableAlt => eq(0) || eq(1) || eq(2),
        Op::Expand => {
            eq(0)
                || list_has_reg(ins, 2, r)
                || matches!(ins.args.get(2), Some(Arg::N(v)) if *v >= 0 && *v as u32 == r)
        }
        Op::Args => {
            list_has_reg(ins, 1, r)
                || matches!(ins.args.get(2), Some(Arg::N(v)) if *v != 0 && *v as u32 == r)
        }
        Op::Call => eq(1) || eq(2),
        Op::TailCall => eq(0) || eq(1),
        Op::Call0 | Op::Call1 | Op::Call2 | Op::Call3 => eq(1) || list_has_reg(ins, 2, r),
        Op::TailCall0 | Op::TailCall1 | Op::TailCall2 | Op::TailCall3 => {
            eq(0) || list_has_reg(ins, 1, r)
        }
        Op::Return | Op::Return1 => eq(0),
        Op::Return2 => eq(0) || eq(1),
        Op::Return3 => eq(0) || eq(1) || eq(2),
        Op::JTrue | Op::JFalse => eq(0),
        Op::Add
        | Op::AddAlt
        | Op::Sub
        | Op::SubAlt
        | Op::Mul
        | Op::MulAlt
        | Op::Div
        | Op::DivAlt
        | Op::IDiv
        | Op::Mod
        | Op::Pow
        | Op::Concat
        | Op::ConcatAlt
        | Op::Lt
        | Op::LtAlt
        | Op::Le
        | Op::Gt
        | Op::Ge
        | Op::Eq
        | Op::EqAlt
        | Op::Ne => {
            if matches!(
                ins.op,
                Op::AddAlt
                    | Op::SubAlt
                    | Op::MulAlt
                    | Op::DivAlt
                    | Op::ConcatAlt
                    | Op::LtAlt
                    | Op::EqAlt
            ) {
                eq(0) || eq(1)
            } else {
                eq(1) || eq(2)
            }
        }
        Op::AddSub => eq(1) || eq(2) || eq(3),
        Op::Not | Op::Neg | Op::Len => eq(1),
        Op::NotAlt => eq(0),
        Op::ForPrep => eq(0) || eq(1) || eq(2),
        Op::ForCheck => eq(1) || eq(2) || eq(3),
        Op::ForNext => eq(0) || eq(1) || (num(2) != Some(0) && eq(2)),
        Op::IterNext => eq(0) || eq(1) || eq(2),
        Op::Closure => {
            let child = num(1).and_then(|b| {
                if b > 0 {
                    proto.children.get(b as usize - 1)
                } else {
                    None
                }
            });
            match child {
                Some(ch) => ch
                    .captures
                    .iter()
                    .any(|(kind, index)| *kind == 0 && *index == r),
                None => true,
            }
        }
        Op::Load
        | Op::LoadAlt
        | Op::Nil
        | Op::Clear
        | Op::ClearS
        | Op::GetUp
        | Op::Global
        | Op::GlobalV
        | Op::GetSort
        | Op::Table
        | Op::Jmp
        | Op::Vararg
        | Op::Return0 => false,
    }
}

fn writes_reg(proto: &Proto, ins: &Ins, r: u32) -> bool {
    let num = |i: usize| ins.args.get(i).map(|a| a.num() as u32);
    let dst = num(0);
    match ins.op {
        Op::Load
        | Op::Nil
        | Op::Cell
        | Op::GetCell
        | Op::GetUp
        | Op::Global
        | Op::GlobalV
        | Op::GetTable
        | Op::GetSort
        | Op::Table
        | Op::Args
        | Op::Take
        | Op::Vararg
        | Op::Closure
        | Op::Add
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
        | Op::AddSub
        | Op::Not
        | Op::Neg
        | Op::Len
        | Op::ForCheck
        | Op::Move
        | Op::Clear
        | Op::JTrue
        | Op::JFalse
        | Op::ForNext => dst == Some(r),
        Op::LoadAlt | Op::MoveAlt | Op::NotAlt => num(1) == Some(r),
        Op::GetTableAlt
        | Op::AddAlt
        | Op::SubAlt
        | Op::MulAlt
        | Op::DivAlt
        | Op::ConcatAlt
        | Op::LtAlt
        | Op::EqAlt => num(2) == Some(r),
        Op::ForPrep => (0..3).any(|i| num(i) == Some(r)),
        Op::ClearS => list_has_reg(ins, 0, r),
        Op::Call | Op::Call0 | Op::Call1 | Op::Call2 | Op::Call3 => {
            dst == Some(r)
                || (ins.args.get(3).map(|a| a.num()) == Some(2)
                    && dst.and_then(|d| d.checked_add(1)) == Some(r))
        }
        Op::IterNext => {
            num(2) == Some(r)
                || match ins.args.get(3) {
                    Some(Arg::L(list)) => list
                        .iter()
                        .skip(1)
                        .take(2)
                        .any(|v| v.unsigned_abs() as u32 == r),
                    _ => false,
                }
        }
        _ => {
            let _ = proto;
            false
        }
    }
}

fn preclears_reg(proto: &Proto, ins: &Ins, r: u32) -> bool {
    let dest = destination(ins).map(|d| d as u32);
    if dest != Some(r) {
        return false;
    }
    match ins.op {
        Op::Table | Op::Global => true,
        Op::Cell | Op::GetTable | Op::GetTableAlt | Op::Call => !reads_reg(proto, ins, r),
        Op::Call0 | Op::Call1 | Op::Call2 | Op::Call3 => {
            if ins.args.get(1).map(|a| a.num() as u32) == Some(r) {
                return false;
            }
            match ins.args.get(2) {
                Some(Arg::L(list)) => !list.iter().any(|v| *v as u32 == r),
                Some(Arg::N(v)) => *v as u32 != r,
                _ => true,
            }
        }
        _ => false,
    }
}

fn bit_get(state: &[u64], bit: usize) -> bool {
    state
        .get(bit / 64)
        .map(|w| (w >> (bit % 64)) & 1 != 0)
        .unwrap_or(false)
}

fn bit_set(state: &mut [u64], bit: usize, value: bool) {
    if let Some(w) = state.get_mut(bit / 64) {
        let mask = 1u64 << (bit % 64);
        if value {
            *w |= mask;
        } else {
            *w &= !mask;
        }
    }
}

// each register has two bits: bit 2r = GC-safe value (nil/bool/number),
// bit 2r+1 = proven number (implied by safe when set)
fn safe_get(state: &[u64], reg: u32) -> bool {
    bit_get(state, reg as usize * 2)
}

fn num_get(state: &[u64], reg: u32) -> bool {
    bit_get(state, reg as usize * 2 + 1)
}

fn safe_clear(state: &mut [u64], reg: u32) {
    bit_set(state, reg as usize * 2, false);
    bit_set(state, reg as usize * 2 + 1, false);
}

fn safe_mark(state: &mut [u64], reg: u32) {
    bit_set(state, reg as usize * 2, true);
    bit_set(state, reg as usize * 2 + 1, false);
}

fn num_mark(state: &mut [u64], reg: u32) {
    bit_set(state, reg as usize * 2, true);
    bit_set(state, reg as usize * 2 + 1, true);
}

fn drop_num(state: &mut [u64], reg: u32) {
    bit_set(state, reg as usize * 2 + 1, false);
}

fn safe_transfer(proto: &Proto, ins: &Ins, state: &[u64]) -> Vec<u64> {
    let mut out = state.to_vec();
    let num = |i: usize| ins.args.get(i).map(|a| a.num() as u32);
    let dst = destination(ins).map(|d| d as u32);
    let clear_dst = |out: &mut Vec<u64>| {
        if let Some(d) = dst {
            safe_clear(out, d);
        }
    };
    match ins.op {
        Op::Load => {
            clear_dst(&mut out);
            if let (Some(d), Some(k)) = (dst, ins.args.get(1).map(|a| a.num() as usize)) {
                if let Some(c) = proto.constants.get(k.saturating_sub(1)) {
                    match c {
                        KConst::Num(_) => num_mark(&mut out, d),
                        KConst::Bool(_) | KConst::Nil => safe_mark(&mut out, d),
                        KConst::Str(_) => {}
                    }
                }
            }
        }
        Op::LoadAlt => {
            clear_dst(&mut out);
            if let (Some(d), Some(k)) = (dst, ins.args.first().map(|a| a.num() as usize)) {
                if let Some(c) = proto.constants.get(k.saturating_sub(1)) {
                    match c {
                        KConst::Num(_) => num_mark(&mut out, d),
                        KConst::Bool(_) | KConst::Nil => safe_mark(&mut out, d),
                        KConst::Str(_) => {}
                    }
                }
            }
        }
        Op::Nil => {
            if let Some(d) = dst {
                safe_mark(&mut out, d);
            }
        }
        // Clear/ClearS may themselves be removed by simplify, so their transfer
        // is the intersection of "kept" (nil) and "removed" (input state): a
        // register stays safe only if it was already GC-safe and is no longer
        // proven to be a number.
        Op::Clear => {
            if let Some(d) = dst {
                drop_num(&mut out, d);
            }
        }
        Op::ClearS => {
            if let Some(Arg::L(list)) = ins.args.first() {
                for v in list {
                    drop_num(&mut out, *v as u32);
                }
            }
        }
        Op::Move | Op::MoveAlt => {
            let src_index = if ins.op == Op::MoveAlt { 0 } else { 1 };
            if let Some(d) = dst {
                if let Some(src) = num(src_index) {
                    if safe_get(state, src) {
                        if num_get(state, src) {
                            num_mark(&mut out, d);
                        } else {
                            safe_mark(&mut out, d);
                        }
                    } else {
                        safe_clear(&mut out, d);
                    }
                } else {
                    safe_clear(&mut out, d);
                }
            }
        }
        Op::JTrue | Op::JFalse => {
            if let Some(d) = dst {
                safe_mark(&mut out, d);
            }
        }
        Op::ForPrep => {
            for i in 0..3 {
                if let Some(r) = num(i) {
                    num_mark(&mut out, r);
                }
            }
        }
        Op::ForCheck => {
            if let Some(d) = dst {
                safe_mark(&mut out, d);
            }
        }
        Op::ForNext => {
            if let Some(a) = num(0) {
                let step_num = match num(2) {
                    Some(0) => true,
                    Some(c) => num_get(state, c),
                    None => false,
                };
                if num_get(state, a) && step_num {
                    num_mark(&mut out, a);
                } else {
                    safe_clear(&mut out, a);
                }
            }
        }
        Op::Add
        | Op::AddAlt
        | Op::Sub
        | Op::SubAlt
        | Op::Mul
        | Op::MulAlt
        | Op::Div
        | Op::DivAlt
        | Op::IDiv
        | Op::Mod
        | Op::Pow => {
            let (left_index, right_index) =
                if matches!(ins.op, Op::AddAlt | Op::SubAlt | Op::MulAlt | Op::DivAlt) {
                    (0, 1)
                } else {
                    (1, 2)
                };
            if let Some(d) = dst {
                let left = num(left_index).map(|r| num_get(state, r)).unwrap_or(false);
                let right = num(right_index).map(|r| num_get(state, r)).unwrap_or(false);
                if left && right {
                    num_mark(&mut out, d);
                } else {
                    safe_clear(&mut out, d);
                }
            }
        }
        Op::AddSub => {
            if let Some(d) = dst {
                let left = num(1).map(|r| num_get(state, r)).unwrap_or(false);
                let right = num(2).map(|r| num_get(state, r)).unwrap_or(false);
                let third = num(3).map(|r| num_get(state, r)).unwrap_or(false);
                if left && right && third {
                    num_mark(&mut out, d);
                } else {
                    safe_clear(&mut out, d);
                }
            }
        }
        Op::Lt
        | Op::LtAlt
        | Op::Le
        | Op::Gt
        | Op::Ge
        | Op::Eq
        | Op::EqAlt
        | Op::Ne
        | Op::Not
        | Op::NotAlt => {
            if let Some(d) = dst {
                safe_mark(&mut out, d);
            }
        }
        Op::Neg => {
            if let Some(d) = dst {
                if num(1).map(|r| num_get(state, r)).unwrap_or(false) {
                    num_mark(&mut out, d);
                } else {
                    safe_clear(&mut out, d);
                }
            }
        }
        Op::Concat
        | Op::ConcatAlt
        | Op::Len
        | Op::Global
        | Op::GlobalV
        | Op::Cell
        | Op::GetCell
        | Op::GetUp
        | Op::GetTable
        | Op::GetTableAlt
        | Op::GetSort
        | Op::Table
        | Op::Args
        | Op::Take
        | Op::Vararg
        | Op::Closure => clear_dst(&mut out),
        Op::Call | Op::Call0 | Op::Call1 | Op::Call2 | Op::Call3 => {
            if let Some(d) = dst {
                safe_clear(&mut out, d);
                if ins.args.get(3).map(|a| a.num()) == Some(2) {
                    safe_clear(&mut out, d + 1);
                }
            }
        }
        Op::IterNext => {
            if let Some(c) = num(2) {
                safe_clear(&mut out, c);
            }
            if let Some(Arg::L(list)) = ins.args.get(3) {
                for v in list.iter().skip(1).take(2) {
                    safe_clear(&mut out, v.unsigned_abs() as u32);
                }
            }
        }
        Op::SetCell
        | Op::SetUp
        | Op::SetGlobal
        | Op::SetTable
        | Op::SetTableAlt
        | Op::Expand
        | Op::CheckMethod
        | Op::IterCheck
        | Op::Jmp
        | Op::Return0
        | Op::Return1
        | Op::Return2
        | Op::Return3
        | Op::Return
        | Op::TailCall
        | Op::TailCall0
        | Op::TailCall1
        | Op::TailCall2
        | Op::TailCall3 => {}
    }
    out
}

fn compute_safe(proto: &Proto, reachable: &[bool], successors: &[Vec<usize>]) -> Vec<Vec<u64>> {
    let count = proto.code.len();
    let words = (proto.max_register as usize * 2) / 64 + 1;
    let full = vec![u64::MAX; words];
    let mut safe = vec![full; count + 1];
    let mut initial = vec![0u64; words];
    for r in 1..=proto.max_register {
        safe_mark(&mut initial, r);
    }
    for (reg, _) in &proto.params {
        safe_clear(&mut initial, *reg);
    }
    if count > 0 {
        safe[1] = initial;
    }
    let mut changed = true;
    let mut rounds = 0usize;
    let limit = count.saturating_mul(4).max(64);
    while changed && rounds < limit {
        rounds += 1;
        changed = false;
        for pc in 1..=count {
            if !reachable[pc] {
                continue;
            }
            let out = safe_transfer(proto, &proto.code[pc - 1], &safe[pc]);
            for next in &successors[pc] {
                if *next == 0 || *next > count || !reachable[*next] {
                    continue;
                }
                let mut new_in = safe[*next].clone();
                for w in 0..words {
                    new_in[w] &= out[w];
                }
                if new_in != safe[*next] {
                    safe[*next] = new_in;
                    changed = true;
                }
            }
        }
    }
    if changed {
        // no fixed point within the budget: disable clear elision rather than
        // trusting states that may still be optimistic
        return vec![vec![0u64; words]; count + 1];
    }
    safe
}

fn clear_can_go(
    proto: &Proto,
    reachable: &[bool],
    safe: &[Vec<u64>],
    pc: usize,
    r: u32,
    successors: &[Vec<usize>],
) -> bool {
    let count = proto.code.len();
    let r_safe = safe_get(&safe[pc], r);
    let mut stack = successors[pc].clone();
    let mut seen = std::collections::HashSet::new();
    while let Some(at) = stack.pop() {
        if at == pc {
            continue;
        }
        if !reachable[at] {
            continue;
        }
        if !seen.insert(at) {
            continue;
        }
        let ins = &proto.code[at - 1];
        if is_hazard(ins.op) {
            if preclears_reg(proto, ins, r) {
                continue;
            }
            if reads_reg(proto, ins, r) {
                return false;
            }
            if writes_reg(proto, ins, r) {
                if r_safe {
                    continue;
                }
                return false;
            }
            if r_safe {
                for next in &successors[at] {
                    stack.push(*next);
                }
                continue;
            }
            return false;
        }
        if reads_reg(proto, ins, r) {
            return false;
        }
        if writes_reg(proto, ins, r) {
            continue;
        }
        for next in &successors[at] {
            stack.push(*next);
        }
    }
    let _ = count;
    true
}

fn simplify(proto: &mut Proto) {
    let count = proto.code.len();
    if count == 0 {
        return;
    }
    let mut successors: Vec<Vec<usize>> = vec![Vec::new(); count + 1];
    for (pc, slot) in successors.iter_mut().enumerate().skip(1) {
        *slot = successors_of(&proto.code[pc - 1], pc, count);
    }
    let mut reachable = vec![false; count + 1];
    let mut stack = vec![1usize];
    while let Some(pc) = stack.pop() {
        if pc == 0 || pc > count || reachable[pc] {
            continue;
        }
        reachable[pc] = true;
        for next in &successors[pc] {
            stack.push(*next);
        }
    }
    let safe = compute_safe(proto, &reachable, &successors);
    let mut remove = vec![false; count + 1];
    let mut clear_lists: Vec<Option<Vec<i64>>> = vec![None; count + 1];
    for pc in 1..=count {
        if !reachable[pc] {
            remove[pc] = true;
            continue;
        }
        let ins = proto.code[pc - 1].clone();
        match ins.op {
            Op::Clear => {
                let r = ins.args[0].num() as u32;
                if clear_can_go(proto, &reachable, &safe, pc, r, &successors) {
                    remove[pc] = true;
                }
            }
            Op::ClearS => {
                if let Some(Arg::L(list)) = ins.args.first() {
                    let kept: Vec<i64> = list
                        .iter()
                        .copied()
                        .filter(|v| {
                            !clear_can_go(proto, &reachable, &safe, pc, *v as u32, &successors)
                        })
                        .collect();
                    if kept.is_empty() {
                        remove[pc] = true;
                    } else if kept.len() != list.len() {
                        clear_lists[pc] = Some(kept);
                    }
                }
            }
            _ => {}
        }
    }
    let mut targeted = vec![false; count + 2];
    for ins in &proto.code {
        let mut mark = |target: i64| {
            if target >= 1 && target as usize <= count {
                targeted[target as usize] = true;
            }
        };
        match ins.op {
            Op::Jmp => mark(ins.args[0].num()),
            Op::JTrue | Op::JFalse => mark(ins.args[1].num()),
            Op::ForNext => mark(ins.args[3].num()),
            Op::IterNext => {
                if let Some(Arg::L(list)) = ins.args.get(3) {
                    if !list.is_empty() {
                        mark(list[0]);
                    }
                    if let Some(&target) = list.get(3) {
                        mark(target);
                    }
                }
            }
            _ => {}
        }
    }
    let mut old_to_new = vec![0i64; count + 2];
    let mut new_code: Vec<Ins> = Vec::new();
    let mut pc = 1usize;
    while pc <= count {
        if remove[pc] {
            pc += 1;
            continue;
        }
        let mut ins = proto.code[pc - 1].clone();
        if let Some(list) = clear_lists[pc].take() {
            ins.args = vec![Arg::L(list)];
        }
        if pc < count
            && !remove[pc + 1]
            && clear_lists[pc + 1].is_none()
            && !targeted[pc + 1]
            && ins.line == proto.code[pc].line
        {
            let second = &proto.code[pc];
            let fused_op = match (ins.op, second.op) {
                (Op::Add, Op::Sub) => Some(Op::AddSub),
                _ => None,
            };
            if let Some(fused_op) = fused_op {
                let first = &ins;
                if first.args.len() >= 3 && second.args.len() >= 3 {
                    let d = first.args[0].num();
                    if second.args[0].num() == d
                        && second.args[1].num() == d
                        && second.args[2].num() != d
                    {
                        let fused = Ins {
                            op: fused_op,
                            args: vec![
                                n(d),
                                n(first.args[1].num()),
                                n(first.args[2].num()),
                                n(second.args[2].num()),
                            ],
                            line: first.line,
                        };
                        new_code.push(fused);
                        let idx = new_code.len() as i64;
                        old_to_new[pc] = idx;
                        old_to_new[pc + 1] = idx;
                        pc += 2;
                        continue;
                    }
                }
            }
        }
        new_code.push(ins);
        old_to_new[pc] = new_code.len() as i64;
        pc += 1;
    }
    let new_len = new_code.len() as i64;
    let mut next = new_len + 1;
    for pc in (1..=count).rev() {
        if old_to_new[pc] != 0 {
            next = old_to_new[pc];
        } else {
            old_to_new[pc] = next;
        }
    }
    old_to_new[count + 1] = new_len + 1;
    for ins in &mut new_code {
        match ins.op {
            Op::Jmp => {
                let target = ins.args[0].num() as usize;
                ins.args[0] = n(old_to_new[target]);
            }
            Op::JTrue | Op::JFalse => {
                let target = ins.args[1].num() as usize;
                ins.args[1] = n(old_to_new[target]);
            }
            Op::ForNext => {
                let target = ins.args[3].num() as usize;
                ins.args[3] = n(old_to_new[target]);
            }
            Op::IterNext => {
                if let Some(Arg::L(list)) = ins.args.get_mut(3) {
                    if !list.is_empty() {
                        let target = list[0] as usize;
                        list[0] = old_to_new[target];
                    }
                    if let Some(v) = list.get_mut(3) {
                        if *v > 0 {
                            *v = old_to_new[*v as usize];
                        }
                    }
                }
            }
            _ => {}
        }
    }
    proto.code = new_code;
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
            Op::ForNext => {
                leaders[pc + 1] = true;
                leaders[ins.args[3].num() as usize] = true;
            }
            Op::IterNext => {
                leaders[pc + 1] = true;
                if let Some(Arg::L(list)) = ins.args.get(3) {
                    if !list.is_empty() {
                        leaders[list[0] as usize] = true;
                    }
                    if let Some(&target) = list.get(3) {
                        if target > 0 {
                            leaders[target as usize] = true;
                        }
                    }
                }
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
            Op::ForNext => {
                let target = entry.ins.args[3].num() as usize;
                entry.ins.args[3] = n(old_to_new[target]);
            }
            Op::IterNext => {
                if let Some(Arg::L(list)) = entry.ins.args.get_mut(3) {
                    if !list.is_empty() {
                        let target = list[0] as usize;
                        list[0] = old_to_new[target];
                    }
                    if let Some(v) = list.get_mut(3) {
                        if *v > 0 {
                            *v = old_to_new[*v as usize];
                        }
                    }
                }
            }
            _ => {}
        }
    }
    proto.code = output.into_iter().map(|entry| entry.ins).collect();
    simplify(proto);
}

pub fn run(proto: &mut Proto) {
    for child in &mut proto.children {
        run(child);
    }
    optimize_code(proto);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn proto(code: Vec<Ins>, constants: Vec<KConst>, max_register: u32) -> Proto {
        Proto {
            code,
            constants,
            max_register,
            ..Proto::default()
        }
    }

    #[test]
    fn primitive_metatable_arithmetic_results_are_not_safe() {
        // true + 1 can yield an arbitrary value through a type metatable; the
        // clear before the call hazard must stay.
        let mut p = proto(
            vec![
                Ins::new(Op::Load, vec![n(3), n(1)]),
                Ins::new(Op::Load, vec![n(4), n(2)]),
                Ins::new(Op::Add, vec![n(5), n(3), n(4)]),
                Ins::new(Op::Clear, vec![n(5)]),
                Ins::new(Op::Call0, vec![n(0), n(1), Arg::L(vec![]), n(0)]),
                Ins::new(Op::Return0, vec![]),
            ],
            vec![KConst::Bool(true), KConst::Num(1.0)],
            5,
        );
        run(&mut p);
        assert!(p
            .code
            .iter()
            .any(|ins| ins.op == Op::Clear && ins.args[0].num() == 5));
    }

    #[test]
    fn duplicate_clears_before_hazard_keep_one_clear() {
        // Two clears in separate basic blocks (split by a jump to the second
        // clear), both preceding a call hazard. Under the old transfer, the
        // first clear made R5 safe and the second clear could also be elided,
        // dropping both; the conservative Clear transfer keeps one.
        let mut p = proto(
            vec![
                Ins::new(Op::Table, vec![n(5)]),
                Ins::new(Op::Clear, vec![n(5)]),
                Ins::new(Op::Jmp, vec![n(5)]),
                Ins::new(Op::Nil, vec![n(1)]),
                Ins::new(Op::Clear, vec![n(5)]),
                Ins::new(Op::Call0, vec![n(0), n(6), Arg::L(vec![]), n(0)]),
                Ins::new(Op::Return0, vec![]),
            ],
            vec![],
            6,
        );
        run(&mut p);
        assert!(p
            .code
            .iter()
            .any(|ins| ins.op == Op::Clear && ins.args[0].num() == 5));
    }
}
