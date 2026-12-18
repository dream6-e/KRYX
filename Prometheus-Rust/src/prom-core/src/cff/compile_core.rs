// dispatch into the statement and expression handlers

use crate::ast::{Kind, NodeId};

use super::compiler::{Compiler, RETURN_ALL};

impl<'a> Compiler<'a> {
    pub fn compile_statement(&mut self, id: NodeId, depth: usize) -> Result<(), crate::Error> {
        let previous = self.current_origin;
        if let Some(sp) = self.ast.span(id) {
            self.current_origin = Some(sp);
        }
        let r = crate::cff::statements::compile(self, id, depth);
        self.current_origin = previous;
        r
    }

    pub fn compile_expression(
        &mut self,
        id: NodeId,
        depth: usize,
        num_returns: i32,
    ) -> Result<Vec<i64>, crate::Error> {
        let previous = self.current_origin;
        if let Some(sp) = self.ast.span(id) {
            self.current_origin = Some(sp);
        }
        let r = self.compile_expression_inner(id, depth, num_returns);
        self.current_origin = previous;
        r
    }

    fn compile_expression_inner(
        &mut self,
        id: NodeId,
        depth: usize,
        num_returns: i32,
    ) -> Result<Vec<i64>, crate::Error> {
        if self.native_expressions.contains(&id) {
            return self.compile_native_expression(id, depth, num_returns);
        }
        let paren = self.ast.node(id).paren;
        let kind = self.ast.kind(id).clone();
        if paren
            && matches!(
                kind,
                Kind::Call { .. } | Kind::PassSelfCall { .. } | Kind::Vararg
            )
            && (num_returns == RETURN_ALL || num_returns > 1)
        {
            let mut regs = crate::cff::expressions::compile(self, id, depth, 1)?;
            if num_returns == RETURN_ALL {
                let packed = self.alloc_register(false);
                let first = regs[0];
                let value = {
                    let r = self.reg(first);
                    self.pack(vec![r])
                };
                let st = self.set_register(packed, value);
                self.add(st, &[packed], &[first], false, false);
                self.free_register(first, false);
                return Ok(vec![packed]);
            }
            for _ in 1..num_returns {
                let r = self.alloc_register(false);
                let nil = self.nilv();
                let st = self.set_register(r, nil);
                self.add(st, &[r], &[], false, false);
                regs.push(r);
            }
            return Ok(regs);
        }
        crate::cff::expressions::compile(self, id, depth, num_returns)
    }
}
