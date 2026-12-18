// table constructor lowering, ported from vm/expressions_tables.lua

use crate::ast::{Kind, NodeId};
use crate::Error;

use super::compiler::Compiler;
use super::n;
use super::opcodes::Op;

impl<'a> Compiler<'a> {
    fn flush_table(&mut self, table_reg: u32, batch: &mut Vec<(u32, bool)>, first_index: i64) {
        if batch.is_empty() {
            return;
        }
        let items = std::mem::take(batch);
        let registers: Vec<u32> = items.iter().map(|(reg, _)| *reg).collect();
        self.emit(
            Op::Expand,
            &[n(table_reg), n(first_index), super::l(&registers)],
        );
        for (reg, owned) in items {
            if owned {
                self.free(reg);
            }
        }
    }

    pub(crate) fn compile_table(&mut self, node: NodeId) -> Result<u32, Error> {
        self.compile_table_into(node, None)
    }

    pub(crate) fn compile_table_into(
        &mut self,
        node: NodeId,
        dst: Option<u32>,
    ) -> Result<u32, Error> {
        let entries = match self.ast.node(node).kind.clone() {
            Kind::Table { entries } => entries,
            _ => return Err(Error::General("vm: not a table constructor".into())),
        };
        let self_reference = match dst {
            Some(register) => entries
                .iter()
                .any(|entry| self.node_reads_register(*entry, register)),
            None => false,
        };
        let table_reg = if self_reference {
            // build into a temporary so entries still see the old destination
            self.alloc()
        } else {
            dst.unwrap_or_else(|| self.alloc())
        };
        self.emit(Op::Table, &[n(table_reg)]);
        let mut array_index = 1i64;
        let mut batch_start = 1i64;
        let mut batch: Vec<(u32, bool)> = Vec::new();
        let total = entries.len();
        for (index, entry) in entries.iter().enumerate() {
            match self.ast.node(*entry).kind.clone() {
                Kind::TableEntry { value } => {
                    if index + 1 == total && self.expandable(value) {
                        let tail = if matches!(self.ast.node(value).kind, Kind::Vararg) {
                            let tail = self.alloc();
                            self.emit(Op::Vararg, &[n(tail)]);
                            tail
                        } else {
                            self.call(value, -1, false)?[0]
                        };
                        let registers: Vec<u32> = batch.iter().map(|(reg, _)| *reg).collect();
                        let tuple = self.packed(&registers, tail);
                        self.emit(Op::Expand, &[n(table_reg), n(batch_start), n(tuple)]);
                        self.free(tuple);
                        for (reg, owned) in std::mem::take(&mut batch) {
                            if owned {
                                self.free(reg);
                            }
                        }
                        self.free(tail);
                    } else {
                        let (value, owned) = self.eval_operand(value)?;
                        batch.push((value, owned));
                        array_index += 1;
                        if batch.len() == 1 {
                            batch_start = array_index - 1;
                        }
                        if batch.len() == 50 {
                            self.flush_table(table_reg, &mut batch, batch_start);
                            batch_start = array_index;
                        }
                    }
                }
                Kind::KeyedEntry { key, value } => {
                    let (key, key_owned) = self.eval_operand(key)?;
                    let (value, value_owned) = self.eval_operand(value)?;
                    self.emit(Op::SetTable, &[n(table_reg), n(key), n(value)]);
                    if value_owned {
                        self.free(value);
                    }
                    if key_owned {
                        self.free(key);
                    }
                }
                _ => return Err(Error::General("vm: bad table entry".into())),
            }
        }
        self.flush_table(table_reg, &mut batch, batch_start);
        if self_reference {
            if let Some(register) = dst {
                self.emit(Op::Move, &[n(register), n(table_reg)]);
                self.free(table_reg);
                return Ok(register);
            }
        }
        Ok(table_reg)
    }
}
