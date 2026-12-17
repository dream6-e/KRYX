// top node, function and block compilation, plus the pre-scan marking
// function depths and upvalue captures.

use crate::ast::{Kind, NodeId};
use crate::Error;

use super::compiler::{Compiler, POS_REGISTER, RETURN_REGISTER};

impl<'a> Compiler<'a> {
    pub fn compile_top_node(&mut self, root: NodeId) -> Result<(), Error> {
        if !self.native_expressions.is_empty() {
            self.prepare_native_expressions()?;
        }
        let start = self.create_block();
        self.start_block_id = start;
        self.set_active_block(start);

        self.prescan(root, 0)?;

        self.vararg_reg = Some(self.alloc_register(true));
        let vr = self.vararg_reg.unwrap();
        let st = {
            let a = self.args();
            self.set_register(vr, a)
        };
        self.add(st, &[vr], &[], false, false);

        let body = match self.ast.kind(root).clone() {
            Kind::Top { body } => body,
            _ => return Err(Error::General("binding analysis expects a TopNode".into())),
        };
        self.compile_block(body, 0)?;

        if self.block_advances() {
            let st = self.set_pos(None);
            self.add(st, &[POS_REGISTER], &[], false, false);
            let p = self.pack(Vec::new());
            let st = self.set_return(p);
            self.add(st, &[RETURN_REGISTER], &[], false, false);
            self.stop_block();
        }

        self.reset_registers();
        Ok(())
    }

    fn note_access(&mut self, id: NodeId, depth: usize) {
        let (scope, bid) = {
            let n = self.ast.node(id);
            match (n.scope, n.id) {
                (Some(s), b) => (s, b),
                _ => return,
            }
        };
        if bid == 0 {
            return;
        }
        let sc = &self.ast.scopes[scope as usize];
        if sc.is_global {
            return;
        }
        let sd = sc.depth;
        if sd < depth as i32 && !self.is_upvalue(scope, bid) {
            self.make_upvalue(scope, bid);
        }
    }

    fn prescan(&mut self, id: NodeId, depth: usize) -> Result<(), Error> {
        let k = self.ast.kind(id).clone();
        match k {
            Kind::Top { body } => self.prescan(body, depth),
            Kind::Block { stmts } => {
                if let Some(s) = self.ast.node(id).scope {
                    self.ast.scopes[s as usize].depth = depth as i32;
                }
                for s in stmts {
                    self.prescan(s, depth)?;
                }
                Ok(())
            }
            Kind::Do { body } => self.prescan(body, depth),
            Kind::While { body, cond } => {
                self.prescan(cond, depth)?;
                self.prescan(body, depth)
            }
            Kind::Repeat { cond, body } => {
                self.prescan(body, depth)?;
                self.prescan(cond, depth)
            }
            Kind::For {
                init,
                fin,
                inc,
                body,
                ..
            } => {
                self.prescan(init, depth)?;
                self.prescan(fin, depth)?;
                self.prescan(inc, depth)?;
                self.prescan(body, depth)
            }
            Kind::ForIn { exprs, body, .. } => {
                for e in exprs {
                    self.prescan(e, depth)?;
                }
                self.prescan(body, depth)
            }
            Kind::If {
                cond,
                body,
                elseifs,
                elsebody,
            } => {
                self.prescan(cond, depth)?;
                self.prescan(body, depth)?;
                for e in elseifs {
                    self.prescan(e.cond, depth)?;
                    self.prescan(e.body, depth)?;
                }
                if let Some(b) = elsebody {
                    self.prescan(b, depth)?;
                }
                Ok(())
            }
            Kind::FuncDecl { body, .. } | Kind::LocalFuncDecl { body, .. } => {
                self.note_access(id, depth);
                self.prescan(body, depth + 1)
            }
            Kind::FuncLit { body, .. } => self.prescan(body, depth + 1),
            Kind::LocalDecl { exprs, .. } => {
                for e in exprs {
                    self.prescan(e, depth)?;
                }
                Ok(())
            }
            Kind::CallStmt { base, args } | Kind::PassSelfCallStmt { base, args, .. } => {
                self.prescan(base, depth)?;
                for a in args {
                    self.prescan(a, depth)?;
                }
                Ok(())
            }
            Kind::Assign { lhs, rhs } => {
                for e in lhs {
                    self.prescan(e, depth)?;
                }
                for e in rhs {
                    self.prescan(e, depth)?;
                }
                Ok(())
            }
            Kind::Compound { lhs, rhs, .. } => {
                self.prescan(lhs, depth)?;
                self.prescan(rhs, depth)
            }
            Kind::Return { args } => {
                for a in args {
                    self.prescan(a, depth)?;
                }
                Ok(())
            }
            Kind::Var { .. }
            | Kind::AssignVar { .. }
            | Kind::Global { .. }
            | Kind::AssignGlobal { .. } => {
                self.note_access(id, depth);
                Ok(())
            }
            Kind::Or { lhs, rhs }
            | Kind::And { lhs, rhs }
            | Kind::Lt { lhs, rhs }
            | Kind::Gt { lhs, rhs }
            | Kind::Le { lhs, rhs }
            | Kind::Ge { lhs, rhs }
            | Kind::Ne { lhs, rhs }
            | Kind::Eq { lhs, rhs }
            | Kind::Concat { lhs, rhs }
            | Kind::Add { lhs, rhs }
            | Kind::Sub { lhs, rhs }
            | Kind::Mul { lhs, rhs }
            | Kind::Div { lhs, rhs }
            | Kind::IDiv { lhs, rhs }
            | Kind::Mod { lhs, rhs }
            | Kind::Pow { lhs, rhs } => {
                self.prescan(lhs, depth)?;
                self.prescan(rhs, depth)
            }
            Kind::Not { rhs } | Kind::Negate { rhs } | Kind::Len { rhs } => {
                self.prescan(rhs, depth)
            }
            Kind::Index { base, index, .. } | Kind::AssignIndex { base, index, .. } => {
                self.prescan(base, depth)?;
                self.prescan(index, depth)
            }
            Kind::Call { base, args } | Kind::PassSelfCall { base, args, .. } => {
                self.prescan(base, depth)?;
                for a in args {
                    self.prescan(a, depth)?;
                }
                Ok(())
            }
            Kind::Table { entries } => {
                for e in entries {
                    match self.ast.kind(e).clone() {
                        Kind::KeyedEntry { key, value } => {
                            self.prescan(key, depth)?;
                            self.prescan(value, depth)?;
                        }
                        Kind::TableEntry { value } => self.prescan(value, depth)?,
                        _ => {}
                    }
                }
                Ok(())
            }
            Kind::IfElse {
                cond,
                true_v,
                elseifs,
                false_v,
            } => {
                self.prescan(cond, depth)?;
                self.prescan(true_v, depth)?;
                for e in elseifs {
                    self.prescan(e.cond, depth)?;
                    self.prescan(e.value, depth)?;
                }
                self.prescan(false_v, depth)
            }
            Kind::Break { .. } | Kind::Continue { .. } | Kind::Nop => Ok(()),
            _ => Ok(()),
        }
    }

    pub fn compile_function(&mut self, node: NodeId, depth: usize) -> Result<i64, Error> {
        let depth = depth + 1;
        let old_active = self.active;
        let upper_vararg = self.vararg_reg.take();

        let ctx_depth = depth;
        self.upval_stack.push(super::compiler::UpvalCtx {
            depth: ctx_depth,
            top: false,
            ids: Default::default(),
            entries: Vec::new(),
            used_regs: Vec::new(),
        });

        let block = self.create_block();
        self.set_active_block(block);
        self.push_register_usage_info();

        let (args, body) = match self.ast.kind(node).clone() {
            Kind::FuncLit { args, body } => (args, body),
            Kind::LocalFuncDecl { args, body, .. } => (args, body),
            Kind::FuncDecl { args, body, .. } => (args, body),
            _ => return Err(Error::General("function node expected".into())),
        };

        for (i, arg) in args.iter().enumerate() {
            let idx = (i + 1) as i64;
            match self.ast.kind(*arg).clone() {
                Kind::Var { .. } | Kind::Global { .. } => {
                    let (scope, bid) = {
                        let n = self.ast.node(*arg);
                        match (n.scope, n.id) {
                            (Some(s), b) => (s, b),
                            _ => return Err(Error::General("unbound function argument".into())),
                        }
                    };
                    if self.is_upvalue(scope, bid) {
                        let arg_reg = self.get_var_register(scope, bid, Some(depth), None);
                        let alloc = {
                            let a = self.var(self.v.alloc_upval);
                            self.callx(a, Vec::new())
                        };
                        let st = self.set_register(arg_reg, alloc);
                        self.add(st, &[arg_reg], &[], false, false);
                        let id_expr = self.reg(arg_reg);
                        let a = self.args();
                        let key = self.num(idx);
                        let val = self.index(a, key);
                        let st = self.set_upvalue_member(id_expr, val, None);
                        self.add(st, &[], &[arg_reg], true, false);
                    } else {
                        let arg_reg = self.get_var_register(scope, bid, Some(depth), None);
                        let a = self.args();
                        let key = self.num(idx);
                        let val = self.index(a, key);
                        let st = self.set_register(arg_reg, val);
                        self.add(st, &[arg_reg], &[], false, false);
                    }
                }
                _ => {
                    let vr = self.alloc_register(true);
                    self.vararg_reg = Some(vr);
                    let sel = self.var(self.v.select);
                    let one = self.num(idx);
                    let unpacked = {
                        let a = self.args();
                        let u = self.unpack_p();
                        self.callx(u, vec![a])
                    };
                    let call = self.callx(sel, vec![one, unpacked]);
                    let packed = self.pack(vec![call]);
                    let st = self.set_register(vr, packed);
                    self.add(st, &[vr], &[], false, false);
                }
            }
        }

        self.compile_block(body, depth)?;

        if self.block_advances() {
            let st = self.set_pos(None);
            self.add(st, &[POS_REGISTER], &[], false, false);
            let p = self.pack(Vec::new());
            let st = self.set_return(p);
            self.add(st, &[RETURN_REGISTER], &[], false, false);
            self.stop_block();
        }

        if let Some(v) = self.vararg_reg {
            self.free_register(v, true);
        }
        self.vararg_reg = upper_vararg;

        let ctx = self.upval_stack.pop().expect("upvalue context");
        self.pop_register_usage_info()?;
        if let Some(a) = old_active {
            self.active = Some(a);
        } else {
            self.active = None;
        }
        let ret_reg = self.alloc_register(false);

        let is_vararg_function = args
            .last()
            .map(|a| matches!(self.ast.kind(*a), Kind::Vararg))
            .unwrap_or(false);

        let retrieve = if is_vararg_function {
            let base = self.var(self.v.create_vararg_closure);
            let num = self.num(block);
            let tbl = self.table(ctx.entries);
            let e = self.env();
            self.callx(base, vec![num, tbl, e])
        } else {
            let extra = self.rng.range(0, 5) as usize;
            let var = self.get_create_closure_var(args.len() + extra);
            let base = self.var(var);
            let num = self.num(block);
            let tbl = self.table(ctx.entries);
            let e = self.env();
            self.callx(base, vec![num, tbl, e])
        };

        let st = self.set_register(ret_reg, retrieve);
        self.add(st, &[ret_reg], &ctx.used_regs, false, false);
        Ok(ret_reg)
    }

    pub fn compile_block(&mut self, block: NodeId, depth: usize) -> Result<(), Error> {
        let stmts = match self.ast.kind(block).clone() {
            Kind::Block { stmts } => stmts,
            _ => return Err(Error::General("expected a block".into())),
        };
        for s in stmts {
            self.compile_statement(s, depth)?;
        }
        let scope = match self.ast.node(block).scope {
            Some(s) => s,
            None => return Ok(()),
        };
        let n = self.ast.scopes[scope as usize].variables.len();
        for id in 1..=n {
            let id = id as u32;
            let var_reg = self.get_var_register(scope, id, Some(depth), None);
            if self.is_upvalue(scope, id) {
                let r = self.reg(var_reg);
                let base = self.var(self.v.free_upvalue);
                let call = self.callx(base, vec![r]);
                let st = self.set_register(var_reg, call);
                self.add(st, &[var_reg], &[var_reg], false, false);
            } else {
                let nil = self.nilv();
                let st = self.set_register(var_reg, nil);
                self.add(st, &[var_reg], &[], false, false);
            }
            self.free_register(var_reg, true);
        }
        Ok(())
    }
}
