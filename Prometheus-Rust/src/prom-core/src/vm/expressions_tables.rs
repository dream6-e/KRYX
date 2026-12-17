// table constructor lowering, ported from vm/expressions_tables.lua

use crate::ast::{Kind, NodeId};
use crate::Error;

use super::compiler::Compiler;
use super::n;
use super::opcodes::Op;

impl<'a> Compiler<'a> {
    fn flush_table(&mut self, table_reg: u32, batch: &mut Vec<u32>, first_index: i64) {
        if batch.is_empty() {
            return;
        }
        let registers = std::mem::take(batch);
        let tuple = self.packed(&registers, 0);
        self.emit(Op::Expand, &[n(table_reg), n(first_index), n(tuple)]);
        self.free(tuple);
        for reg in registers {
            self.free(reg);
        }
    }

    pub(crate) fn compile_table(&mut self, node: NodeId) -> Result<u32, Error> {
        let entries = match self.ast.node(node).kind.clone() {
            Kind::Table { entries } => entries,
            _ => return Err(Error::General("vm: not a table constructor".into())),
        };
        let table_reg = self.alloc();
        self.emit(Op::Table, &[n(table_reg)]);
        let mut array_index = 1i64;
        let mut batch_start = 1i64;
        let mut batch: Vec<u32> = Vec::new();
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
                        let tuple = self.packed(&batch, tail);
                        self.emit(Op::Expand, &[n(table_reg), n(batch_start), n(tuple)]);
                        self.free(tuple);
                        for reg in std::mem::take(&mut batch) {
                            self.free(reg);
                        }
                        self.free(tail);
                    } else {
                        let value = self.expression(value, 1)?[0];
                        batch.push(value);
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
                    let key = self.expression(key, 1)?[0];
                    let value = self.expression(value, 1)?[0];
                    self.emit(Op::SetTable, &[n(table_reg), n(key), n(value)]);
                    self.free(value);
                    self.free(key);
                }
                _ => return Err(Error::General("vm: bad table entry".into())),
            }
        }
        self.flush_table(table_reg, &mut batch, batch_start);
        Ok(table_reg)
    }
}
