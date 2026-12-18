// expression lowering, ported from vm/expressions.lua

use crate::ast::{Kind, NodeId, Num};
use crate::num;
use crate::Error;

use super::compiler::Compiler;
use super::opcodes::Op;
use super::{n, KConst};

pub(crate) fn bin_op(kind: &Kind) -> Option<Op> {
    Some(match kind {
        Kind::Add { .. } => Op::Add,
        Kind::Sub { .. } => Op::Sub,
        Kind::Mul { .. } => Op::Mul,
        Kind::Div { .. } => Op::Div,
        Kind::IDiv { .. } => Op::IDiv,
        Kind::Mod { .. } => Op::Mod,
        Kind::Pow { .. } => Op::Pow,
        Kind::Concat { .. } => Op::Concat,
        Kind::Lt { .. } => Op::Lt,
        Kind::Le { .. } => Op::Le,
        Kind::Gt { .. } => Op::Gt,
        Kind::Ge { .. } => Op::Ge,
        Kind::Eq { .. } => Op::Eq,
        Kind::Ne { .. } => Op::Ne,
        _ => return None,
    })
}

pub(crate) fn un_op(kind: &Kind) -> Option<Op> {
    Some(match kind {
        Kind::Not { .. } => Op::Not,
        Kind::Negate { .. } => Op::Neg,
        Kind::Len { .. } => Op::Len,
        _ => return None,
    })
}

pub(crate) fn number_value(value: &Num) -> Result<f64, Error> {
    match value {
        Num::F(v) => Ok(*v),
        Num::Raw(raw) => {
            if raw.len() >= 2 && raw[0] == b'0' && (raw[1] | 32) == b'b' {
                let mut result = 0.0;
                for &d in &raw[2..] {
                    if d != b'0' && d != b'1' {
                        return Err(Error::General(format!(
                            "invalid binary number: {}",
                            String::from_utf8_lossy(raw)
                        )));
                    }
                    result = result * 2.0 + if d == b'1' { 1.0 } else { 0.0 };
                }
                return Ok(result);
            }
            num::tonumber(raw).ok_or_else(|| {
                Error::General(format!(
                    "invalid numeric literal: {}",
                    String::from_utf8_lossy(raw)
                ))
            })
        }
    }
}

impl<'a> Compiler<'a> {
    pub(crate) fn expandable(&self, node: NodeId) -> bool {
        if self.ast.node(node).paren {
            return false;
        }
        matches!(
            self.ast.node(node).kind,
            Kind::Call { .. } | Kind::PassSelfCall { .. } | Kind::Vararg
        )
    }

    pub(crate) fn packed(&mut self, registers: &[u32], tail: u32) -> u32 {
        let result = self.alloc();
        self.emit(Op::Args, &[n(result), super::l(registers), n(tail)]);
        result
    }

    pub(crate) fn pack_list(
        &mut self,
        expressions: &[NodeId],
        prefix: &[u32],
    ) -> Result<u32, Error> {
        let mut regs: Vec<u32> = prefix.to_vec();
        let mut tail = 0u32;
        for (i, node) in expressions.iter().enumerate() {
            let last = i + 1 == expressions.len();
            if last && self.expandable(*node) {
                if matches!(self.ast.node(*node).kind, Kind::Vararg) {
                    tail = self.alloc();
                    self.emit(Op::Vararg, &[n(tail)]);
                } else {
                    tail = self.call(*node, -1, false)?[0];
                }
            } else {
                regs.push(self.expression(*node, 1)?[0]);
            }
        }
        let result = self.packed(&regs, tail);
        for reg in regs {
            self.free(reg);
        }
        if tail != 0 {
            self.free(tail);
        }
        Ok(result)
    }

    pub(crate) fn expression(&mut self, node: NodeId, count: i64) -> Result<Vec<u32>, Error> {
        if let Some(span) = self.ast.span(node) {
            self.cur_line = span.start_line;
        }
        let mut count = count;
        let force_scalar_pack = count == -1 && self.ast.node(node).paren;
        if force_scalar_pack {
            count = 1;
        }
        let call_like = matches!(
            self.ast.node(node).kind,
            Kind::Call { .. } | Kind::PassSelfCall { .. }
        );
        if count == 0 {
            if call_like {
                self.call(node, 0, false)?;
            } else {
                let reg = self.scalar(node)?;
                self.free(reg);
            }
            return Ok(Vec::new());
        }
        if call_like {
            let results = self.call(node, count, false)?;
            if force_scalar_pack {
                let tuple = self.packed(&results[..1], 0);
                self.free(results[0]);
                return Ok(vec![tuple]);
            }
            return Ok(results);
        }
        if matches!(self.ast.node(node).kind, Kind::Vararg) && count != 1 {
            let tuple = self.alloc();
            self.emit(Op::Vararg, &[n(tuple)]);
            if count == -1 {
                return Ok(vec![tuple]);
            }
            let mut results = Vec::new();
            for i in 1..=count {
                let reg = self.alloc();
                self.emit(Op::Take, &[n(reg), n(tuple), n(i)]);
                results.push(reg);
            }
            self.free(tuple);
            return Ok(results);
        }
        let value = self.scalar(node)?;
        if force_scalar_pack {
            let tuple = self.packed(&[value], 0);
            self.free(value);
            return Ok(vec![tuple]);
        }
        if count == -1 {
            let tuple = self.packed(&[value], 0);
            self.free(value);
            return Ok(vec![tuple]);
        }
        let mut results = vec![value];
        while (results.len() as i64) < count {
            let nil_reg = self.alloc();
            self.emit(Op::Nil, &[n(nil_reg)]);
            results.push(nil_reg);
        }
        Ok(results)
    }

    pub(crate) fn scalar(&mut self, node: NodeId) -> Result<u32, Error> {
        if let Some(span) = self.ast.span(node) {
            self.cur_line = span.start_line;
        }
        let kind = self.ast.node(node).kind.clone();
        let bin = bin_op(&kind);
        let un = un_op(&kind);
        let bin_ids = two(&kind);
        let un_id = one(&kind);
        let is_and = matches!(kind, Kind::And { .. });
        match kind {
            Kind::Nil => {
                let reg = self.alloc();
                self.emit(Op::Nil, &[n(reg)]);
                Ok(reg)
            }
            Kind::Number { value } => {
                let value = number_value(&value)?;
                Ok(self.load(Some(KConst::Num(value))))
            }
            Kind::Bool { value } => Ok(self.load(Some(KConst::Bool(value)))),
            Kind::Str { value } => Ok(self.load(Some(KConst::Str(value)))),
            Kind::Var { .. } | Kind::Global { .. } => {
                let scope = self.ast.node(node).scope.unwrap();
                let id = self.ast.node(node).id;
                Ok(self.read_variable(scope, id))
            }
            Kind::Vararg => {
                let tuple = self.alloc();
                self.emit(Op::Vararg, &[n(tuple)]);
                let reg = self.alloc();
                self.emit(Op::Take, &[n(reg), n(tuple), n(1)]);
                self.free(tuple);
                Ok(reg)
            }
            Kind::Index { base, index, .. } => {
                if let Kind::Str { value } = self.ast.kind(index) {
                    if value.as_slice() == b"sort" {
                        let table_global = matches!(
                            self.ast.kind(base),
                            Kind::Global { name } if name.as_bytes() == b"table"
                        );
                        if table_global {
                            let result = self.alloc();
                            self.emit(Op::GetSort, &[n(result)]);
                            return Ok(result);
                        }
                    }
                }
                let (base, base_tmp) = self.eval_operand(base)?;
                let (key, key_tmp) = self.eval_operand(index)?;
                let result = self.alloc();
                self.emit(Op::GetTable, &[n(result), n(base), n(key)]);
                if key_tmp {
                    self.free(key);
                }
                if base_tmp {
                    self.free(base);
                }
                Ok(result)
            }
            Kind::And { lhs, rhs } | Kind::Or { lhs, rhs } => {
                let left = self.expression(lhs, 1)?[0];
                let result = self.alloc();
                self.emit(Op::Move, &[n(result), n(left)]);
                let branch_op = if is_and { Op::JFalse } else { Op::JTrue };
                let branch = self.emit(branch_op, &[n(left), n(0)]);
                self.free(left);
                let right = self.expression(rhs, 1)?[0];
                self.emit(Op::Move, &[n(result), n(right)]);
                self.free(right);
                let end_jump = self.emit(Op::Jmp, &[n(0)]);
                let skipped = self.position();
                self.emit(Op::Clear, &[n(left)]);
                let finish = self.position();
                self.patch(branch, 2, skipped);
                self.patch(end_jump, 1, finish);
                Ok(result)
            }
            Kind::IfElse {
                cond,
                true_v,
                elseifs,
                false_v,
            } => {
                let result = self.alloc();
                let mut end_jumps: Vec<usize> = Vec::new();
                let condition = self.expression(cond, 1)?[0];
                let mut next_branch = self.emit(Op::JFalse, &[n(condition), n(0)]);
                self.free(condition);
                let value = self.expression(true_v, 1)?[0];
                self.emit(Op::Move, &[n(result), n(value)]);
                self.free(value);
                end_jumps.push(self.emit(Op::Jmp, &[n(0)]));
                let mut false_start = self.position();
                self.patch(next_branch, 2, false_start);
                self.emit(Op::Clear, &[n(condition)]);
                for clause in elseifs {
                    let condition = self.expression(clause.cond, 1)?[0];
                    next_branch = self.emit(Op::JFalse, &[n(condition), n(0)]);
                    self.free(condition);
                    let value = self.expression(clause.value, 1)?[0];
                    self.emit(Op::Move, &[n(result), n(value)]);
                    self.free(value);
                    end_jumps.push(self.emit(Op::Jmp, &[n(0)]));
                    false_start = self.position();
                    self.patch(next_branch, 2, false_start);
                    self.emit(Op::Clear, &[n(condition)]);
                }
                let value = self.expression(false_v, 1)?[0];
                self.emit(Op::Move, &[n(result), n(value)]);
                self.free(value);
                let finish = self.position();
                for jump in end_jumps {
                    self.patch(jump, 1, finish);
                }
                Ok(result)
            }
            Kind::FuncLit { .. } => self.function_literal(node),
            Kind::Table { .. } => self.compile_table(node),
            Kind::Call { .. } | Kind::PassSelfCall { .. } => Ok(self.call(node, 1, false)?[0]),
            _ => {
                if let Some(op) = bin {
                    let (lhs, rhs) = bin_ids.unwrap();
                    let (left, left_tmp) = self.eval_operand(lhs)?;
                    let (right, right_tmp) = self.eval_operand(rhs)?;
                    let result = self.alloc();
                    self.emit(op, &[n(result), n(left), n(right)]);
                    if right_tmp {
                        self.free(right);
                    }
                    if left_tmp {
                        self.free(left);
                    }
                    return Ok(result);
                }
                if let Some(op) = un {
                    let (source, source_tmp) = self.eval_operand(un_id.unwrap())?;
                    let result = self.alloc();
                    self.emit(op, &[n(result), n(source)]);
                    if source_tmp {
                        self.free(source);
                    }
                    return Ok(result);
                }
                Err(Error::General(format!(
                    "unsupported expression kind at node {}",
                    node
                )))
            }
        }
    }

    pub(crate) fn list(
        &mut self,
        expressions: &[NodeId],
        count: Option<usize>,
    ) -> Result<Vec<u32>, Error> {
        let Some(count) = count else {
            let tuple = self.pack_list(expressions, &[])?;
            return Ok(vec![tuple]);
        };
        if count == 0 {
            for node in expressions {
                self.expression(*node, 0)?;
            }
            return Ok(Vec::new());
        }
        let mut results: Vec<u32> = Vec::new();
        for (i, node) in expressions.iter().enumerate() {
            let remaining = count as i64 - results.len() as i64;
            if remaining <= 0 {
                self.expression(*node, 0)?;
            } else if i + 1 == expressions.len() && self.expandable(*node) {
                for register in self.expression(*node, remaining)? {
                    results.push(register);
                }
            } else {
                results.push(self.expression(*node, 1)?[0]);
            }
        }
        while results.len() < count {
            let reg = self.load(None);
            results.push(reg);
        }
        Ok(results)
    }
}

pub(crate) fn two(kind: &Kind) -> Option<(NodeId, NodeId)> {
    Some(match kind {
        Kind::Add { lhs, rhs }
        | Kind::Sub { lhs, rhs }
        | Kind::Mul { lhs, rhs }
        | Kind::Div { lhs, rhs }
        | Kind::IDiv { lhs, rhs }
        | Kind::Mod { lhs, rhs }
        | Kind::Pow { lhs, rhs }
        | Kind::Concat { lhs, rhs }
        | Kind::Lt { lhs, rhs }
        | Kind::Le { lhs, rhs }
        | Kind::Gt { lhs, rhs }
        | Kind::Ge { lhs, rhs }
        | Kind::Eq { lhs, rhs }
        | Kind::Ne { lhs, rhs } => (*lhs, *rhs),
        _ => return None,
    })
}

pub(crate) fn one(kind: &Kind) -> Option<NodeId> {
    Some(match kind {
        Kind::Not { rhs } | Kind::Negate { rhs } | Kind::Len { rhs } => *rhs,
        _ => return None,
    })
}
