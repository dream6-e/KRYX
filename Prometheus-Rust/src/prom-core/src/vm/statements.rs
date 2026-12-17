// statement lowering, ported from vm/statements.lua

use crate::ast::{CompoundOp, ElseIfStmt, Kind, NodeId, ScopeId};
use crate::Error;

use super::compiler::Compiler;
use super::opcodes::Op;
use super::{l, n, KConst};

pub(crate) struct LoopRec {
    node: NodeId,
    scope_depth: usize,
    continue_depth: usize,
    breaks: Vec<usize>,
    continues: Vec<usize>,
}

#[derive(Clone, Copy)]
enum Target {
    Var(ScopeId, u32),
    Index(u32, u32),
}

fn compound_op(op: CompoundOp) -> Op {
    match op {
        CompoundOp::Add => Op::Add,
        CompoundOp::Sub => Op::Sub,
        CompoundOp::Mul => Op::Mul,
        CompoundOp::Div => Op::Div,
        CompoundOp::IDiv => Op::IDiv,
        CompoundOp::Mod => Op::Mod,
        CompoundOp::Pow => Op::Pow,
        CompoundOp::Concat => Op::Concat,
    }
}

impl<'a> Compiler<'a> {
    pub(crate) fn cleanup(&mut self, scope: ScopeId) {
        if self.ast.scopes[scope as usize].is_global {
            return;
        }
        let count = self.ast.scopes[scope as usize].variables.len();
        for id in 1..=count as u32 {
            let local = self.local_register(scope, id);
            self.emit(Op::Clear, &[n(local)]);
        }
    }

    fn cleanup_to(&mut self, depth: usize) {
        let len = self.scope_stack.len();
        for i in (depth + 1..=len).rev() {
            let scope = self.scope_stack[i - 1];
            self.cleanup(scope);
        }
    }

    pub(crate) fn block(&mut self, block: NodeId, do_cleanup: bool) -> Result<(), Error> {
        let scope = self
            .ast
            .node(block)
            .scope
            .ok_or_else(|| Error::General("vm: block has no scope".into()))?;
        let stmts = match self.ast.node(block).kind.clone() {
            Kind::Block { stmts } => stmts,
            _ => return Err(Error::General("vm: expected a block".into())),
        };
        self.scope_stack.push(scope);
        let mut result = Ok(());
        for statement in stmts {
            result = self.statement(statement);
            if result.is_err() {
                break;
            }
        }
        if result.is_ok() && do_cleanup {
            self.cleanup(scope);
        }
        self.scope_stack.pop();
        result
    }

    fn loop_record(&mut self, node: NodeId, continue_depth: Option<usize>) -> usize {
        let depth = self.scope_stack.len();
        self.loops.push(LoopRec {
            node,
            scope_depth: depth,
            continue_depth: continue_depth.unwrap_or(depth),
            breaks: Vec::new(),
            continues: Vec::new(),
        });
        self.loops.len() - 1
    }

    fn finish_loop(&mut self, index: usize, break_target: i64, continue_target: i64) {
        let breaks = self.loops[index].breaks.clone();
        let continues = self.loops[index].continues.clone();
        for jump in breaks {
            self.patch(jump, 1, break_target);
        }
        for jump in continues {
            self.patch(jump, 1, continue_target);
        }
        self.loops.remove(index);
    }

    fn compile_if(
        &mut self,
        cond: NodeId,
        body: NodeId,
        elseifs: Vec<ElseIfStmt>,
        elsebody: Option<NodeId>,
    ) -> Result<(), Error> {
        let mut done: Vec<usize> = Vec::new();
        let mut branches = vec![(cond, body)];
        for clause in elseifs {
            branches.push((clause.cond, clause.body));
        }
        for (condition, branch_body) in branches {
            let condition = self.expression(condition, 1)?[0];
            let skip = self.emit(Op::JFalse, &[n(condition), n(0)]);
            self.free(condition);
            self.block(branch_body, true)?;
            done.push(self.emit(Op::Jmp, &[n(0)]));
            let after = self.position();
            self.patch(skip, 2, after);
        }
        if let Some(elsebody) = elsebody {
            self.block(elsebody, true)?;
        }
        let end = self.position();
        for jump in done {
            self.patch(jump, 1, end);
        }
        Ok(())
    }

    fn compile_while(&mut self, node: NodeId, cond: NodeId, body: NodeId) -> Result<(), Error> {
        let record = self.loop_record(node, None);
        let check = self.position();
        let condition = self.expression(cond, 1)?[0];
        let exit = self.emit(Op::JFalse, &[n(condition), n(0)]);
        self.block(body, true)?;
        let continue_target = self.position();
        self.emit(Op::Jmp, &[n(check)]);
        let clear_at = self.position();
        self.patch(exit, 2, clear_at);
        self.finish_loop(record, clear_at, continue_target);
        self.free(condition);
        Ok(())
    }

    fn compile_repeat(&mut self, node: NodeId, cond: NodeId, body: NodeId) -> Result<(), Error> {
        let continue_depth = self.scope_stack.len() + 1;
        let record = self.loop_record(node, Some(continue_depth));
        let body_scope = self
            .ast
            .node(body)
            .scope
            .ok_or_else(|| Error::General("vm: block has no scope".into()))?;
        let start = self.position();
        self.block(body, false)?;
        let condition_at = self.position();
        let condition = self.expression(cond, 1)?[0];
        let leave = self.emit(Op::JTrue, &[n(condition), n(0)]);
        self.free(condition);
        self.cleanup(body_scope);
        self.emit(Op::Jmp, &[n(start)]);
        let cleanup_exit = self.position();
        self.patch(leave, 2, cleanup_exit);
        self.cleanup(body_scope);
        let end = self.position();
        self.finish_loop(record, end, condition_at);
        Ok(())
    }

    fn compile_numeric_for(
        &mut self,
        node: NodeId,
        init: NodeId,
        fin: NodeId,
        inc: NodeId,
        body: NodeId,
        id: u32,
    ) -> Result<(), Error> {
        let control = self.list(&[init, fin, inc], Some(3))?;
        self.emit(Op::ForPrep, &[n(control[0]), n(control[1]), n(control[2])]);
        let record = self.loop_record(node, None);
        let check = self.position();
        let ok = self.alloc();
        self.emit(
            Op::ForCheck,
            &[n(ok), n(control[0]), n(control[1]), n(control[2])],
        );
        let exit = self.emit(Op::JFalse, &[n(ok), n(0)]);
        let scope = self
            .ast
            .node(node)
            .scope
            .ok_or_else(|| Error::General("vm: for has no scope".into()))?;
        self.init_variable(scope, id, Some(control[0]));
        self.block(body, true)?;
        let advance = self.position();
        let next_value = self.alloc();
        self.emit(Op::Add, &[n(next_value), n(control[0]), n(control[2])]);
        self.emit(Op::Move, &[n(control[0]), n(next_value)]);
        self.emit(Op::Clear, &[n(next_value)]);
        self.emit(Op::Jmp, &[n(check)]);
        let end = self.position();
        self.patch(exit, 2, end);
        self.finish_loop(record, end, advance);
        self.free(ok);
        self.free(next_value);
        for reg in control {
            self.free(reg);
        }
        Ok(())
    }

    fn compile_generic_for(
        &mut self,
        node: NodeId,
        exprs: Vec<NodeId>,
        body: NodeId,
        ids: Vec<u32>,
    ) -> Result<(), Error> {
        let values = self.list(&exprs, Some(3))?;
        let iterator = values[0];
        let state = values[1];
        let control = values[2];
        self.emit(Op::IterCheck, &[n(iterator)]);
        let record = self.loop_record(node, None);
        let check = self.position();
        let scope = self
            .ast
            .node(node)
            .scope
            .ok_or_else(|| Error::General("vm: for has no scope".into()))?;
        // two loop variables: take the iterator results straight into a
        // register pair instead of packing them into a table
        if ids.len() == 2 {
            let (first, second) = self.alloc_pair();
            self.emit(
                Op::Call2,
                &[n(first), n(iterator), l(&[state, control]), n(2)],
            );
            let nilreg = self.alloc();
            let ended = self.alloc();
            let temps = vec![first, second, nilreg, ended];
            self.emit(Op::Nil, &[n(nilreg)]);
            self.emit(Op::Eq, &[n(ended), n(first), n(nilreg)]);
            let exit = self.emit(Op::JTrue, &[n(ended), n(0)]);
            self.emit(Op::Move, &[n(control), n(first)]);
            self.init_variable(scope, ids[0], Some(first));
            self.init_variable(scope, ids[1], Some(second));
            for reg in &temps {
                self.emit(Op::Clear, &[n(*reg)]);
            }
            self.block(body, true)?;
            let continue_target = self.position();
            self.emit(Op::Jmp, &[n(check)]);
            let end = self.position();
            self.patch(exit, 2, end);
            self.finish_loop(record, end, continue_target);
            for reg in temps {
                self.free(reg);
            }
            for reg in values {
                self.free(reg);
            }
            return Ok(());
        }
        let results = self.alloc();
        self.emit(
            Op::Call2,
            &[n(results), n(iterator), l(&[state, control]), n(-1)],
        );
        let first = self.alloc();
        self.emit(Op::Take, &[n(first), n(results), n(1)]);
        let nilreg = self.alloc();
        let ended = self.alloc();
        let mut temps = vec![results, first, nilreg, ended];
        self.emit(Op::Nil, &[n(nilreg)]);
        self.emit(Op::Eq, &[n(ended), n(first), n(nilreg)]);
        let exit = self.emit(Op::JTrue, &[n(ended), n(0)]);
        self.emit(Op::Move, &[n(control), n(first)]);
        for (i, id) in ids.iter().enumerate() {
            let value = self.alloc();
            self.emit(Op::Take, &[n(value), n(results), n(i as i64 + 1)]);
            self.init_variable(scope, *id, Some(value));
            temps.push(value);
        }
        for reg in &temps {
            self.emit(Op::Clear, &[n(*reg)]);
        }
        self.block(body, true)?;
        let continue_target = self.position();
        self.emit(Op::Jmp, &[n(check)]);
        let end = self.position();
        self.patch(exit, 2, end);
        self.finish_loop(record, end, continue_target);
        for reg in temps {
            self.free(reg);
        }
        for reg in values {
            self.free(reg);
        }
        Ok(())
    }

    fn assignment_target(&mut self, target: NodeId) -> Result<Target, Error> {
        match self.ast.node(target).kind.clone() {
            Kind::AssignVar { .. } | Kind::AssignGlobal { .. } => {
                let node = self.ast.node(target);
                let scope = node.scope.unwrap_or(self.ast.global_scope);
                let id = node.id;
                Ok(Target::Var(scope, id))
            }
            Kind::AssignIndex { base, index, .. } => {
                let base = self.expression(base, 1)?[0];
                let key = self.expression(index, 1)?[0];
                Ok(Target::Index(base, key))
            }
            _ => Err(Error::General("vm: invalid assignment target".into())),
        }
    }

    fn store_target(&mut self, target: Target, value: u32) {
        match target {
            Target::Var(scope, id) => self.write_variable(scope, id, value),
            Target::Index(base, key) => {
                self.emit(Op::SetTable, &[n(base), n(key), n(value)]);
            }
        }
    }

    fn compile_assignment(&mut self, lhs: Vec<NodeId>, rhs: Vec<NodeId>) -> Result<(), Error> {
        let mut targets = Vec::new();
        for target in &lhs {
            targets.push(self.assignment_target(*target)?);
        }
        let values = self.list(&rhs, Some(targets.len()))?;
        // lua stores a parallel assignment from right to left after evaluating rhs
        for i in (0..targets.len()).rev() {
            let value = values[i];
            self.store_target(targets[i], value);
        }
        for reg in values {
            self.free(reg);
        }
        for target in targets {
            if let Target::Index(base, key) = target {
                self.free(base);
                self.free(key);
            }
        }
        Ok(())
    }

    fn compile_compound(&mut self, op: CompoundOp, lhs: NodeId, rhs: NodeId) -> Result<(), Error> {
        let target = self.assignment_target(lhs)?;
        let old = self.alloc();
        match target {
            Target::Var(scope, id) => {
                let value = self.read_variable(scope, id);
                self.emit(Op::Move, &[n(old), n(value)]);
                self.free(value);
            }
            Target::Index(base, key) => {
                self.emit(Op::GetTable, &[n(old), n(base), n(key)]);
            }
        }
        let rhs_reg = self.expression(rhs, 1)?[0];
        let result = self.alloc();
        self.emit(compound_op(op), &[n(result), n(old), n(rhs_reg)]);
        self.store_target(target, result);
        for reg in [old, rhs_reg, result] {
            self.free(reg);
        }
        if let Target::Index(base, key) = target {
            self.free(base);
            self.free(key);
        }
        Ok(())
    }

    fn compile_local(
        &mut self,
        node: NodeId,
        ids: Vec<u32>,
        exprs: Vec<NodeId>,
    ) -> Result<(), Error> {
        let values = self.list(&exprs, Some(ids.len()))?;
        let scope = self
            .ast
            .node(node)
            .scope
            .ok_or_else(|| Error::General("vm: declaration has no scope".into()))?;
        for (i, id) in ids.iter().enumerate() {
            self.init_variable(scope, *id, Some(values[i]));
        }
        for reg in values {
            self.free(reg);
        }
        Ok(())
    }

    fn compile_function_declaration(&mut self, node: NodeId) -> Result<(), Error> {
        let indices = match self.ast.node(node).kind.clone() {
            Kind::FuncDecl { indices, .. } => indices,
            _ => return Err(Error::General("vm: not a function declaration".into())),
        };
        let indexed = !indices.is_empty();
        let mut base = 0u32;
        if indexed {
            let n = self.ast.node(node);
            let scope = n.scope.unwrap_or(self.ast.global_scope);
            let id = n.id;
            base = self.read_variable(scope, id);
        }
        if indexed {
            for index in &indices[..indices.len() - 1] {
                let key = self.load(Some(KConst::Str(index.as_bytes().to_vec())));
                let next = self.alloc();
                self.emit(Op::GetTable, &[n(next), n(base), n(key)]);
                self.free(base);
                self.free(key);
                base = next;
            }
        }
        let function = self.function_literal(node)?;
        if indexed {
            let key = self.load(Some(KConst::Str(
                indices.last().unwrap().as_bytes().to_vec(),
            )));
            self.emit(Op::SetTable, &[n(base), n(key), n(function)]);
            self.free(key);
            self.free(base);
        } else {
            let n = self.ast.node(node);
            let scope = n.scope.unwrap_or(self.ast.global_scope);
            let id = n.id;
            self.write_variable(scope, id, function);
        }
        self.free(function);
        Ok(())
    }

    pub(crate) fn statement(&mut self, node: NodeId) -> Result<(), Error> {
        if let Some(span) = self.ast.span(node) {
            self.cur_line = span.start_line;
        }
        let kind = self.ast.node(node).kind.clone();
        match kind {
            Kind::Nop => Ok(()),
            Kind::Do { body } => self.block(body, true),
            Kind::If {
                cond,
                body,
                elseifs,
                elsebody,
            } => self.compile_if(cond, body, elseifs, elsebody),
            Kind::While { cond, body } => self.compile_while(node, cond, body),
            Kind::Repeat { cond, body } => self.compile_repeat(node, cond, body),
            Kind::For {
                init,
                fin,
                inc,
                body,
                id,
                ..
            } => self.compile_numeric_for(node, init, fin, inc, body, id),
            Kind::ForIn {
                exprs, body, ids, ..
            } => self.compile_generic_for(node, exprs, body, ids),
            Kind::LocalDecl { ids, exprs, .. } => self.compile_local(node, ids, exprs),
            Kind::Assign { lhs, rhs } => self.compile_assignment(lhs, rhs),
            Kind::Compound { op, lhs, rhs } => self.compile_compound(op, lhs, rhs),
            Kind::LocalFuncDecl { .. } => {
                let scope = self
                    .ast
                    .node(node)
                    .scope
                    .ok_or_else(|| Error::General("vm: declaration has no scope".into()))?;
                let id = self.ast.node(node).id;
                let nilreg = self.load(None);
                self.init_variable(scope, id, Some(nilreg));
                self.free(nilreg);
                let function = self.function_literal(node)?;
                self.write_variable(scope, id, function);
                self.free(function);
                Ok(())
            }
            Kind::FuncDecl { .. } => self.compile_function_declaration(node),
            Kind::Break { loop_ } => self.loop_control(loop_, false),
            Kind::Continue { loop_ } => self.loop_control(loop_, true),
            Kind::Return { args } => {
                if args.len() == 1
                    && !self.ast.node(args[0]).paren
                    && matches!(
                        self.ast.node(args[0]).kind,
                        Kind::Call { .. } | Kind::PassSelfCall { .. }
                    )
                {
                    self.call(args[0], -1, true)?;
                    return Ok(());
                }
                if self.fixed_return(&args)? {
                    return Ok(());
                }
                let values = self.list(&args, None)?;
                self.emit(Op::Return, &[n(values[0])]);
                for reg in values {
                    self.free(reg);
                }
                Ok(())
            }
            Kind::CallStmt { .. } | Kind::PassSelfCallStmt { .. } => {
                self.call(node, 0, false)?;
                Ok(())
            }
            _ => Err(Error::General(format!(
                "unsupported statement at node {}",
                node
            ))),
        }
    }

    fn loop_control(&mut self, target: Option<NodeId>, is_continue: bool) -> Result<(), Error> {
        let target = match target {
            Some(t) => t,
            None => return Err(Error::General("loop statement is not active".into())),
        };
        let index = self
            .loops
            .iter()
            .rposition(|rec| rec.node == target)
            .ok_or_else(|| Error::General("loop statement is not active".into()))?;
        let depth = if is_continue {
            self.loops[index].continue_depth
        } else {
            self.loops[index].scope_depth
        };
        self.cleanup_to(depth);
        let jump = self.emit(Op::Jmp, &[n(0)]);
        if is_continue {
            self.loops[index].continues.push(jump);
        } else {
            self.loops[index].breaks.push(jump);
        }
        Ok(())
    }
}
