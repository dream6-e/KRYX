// statement handlers

use crate::ast::{Kind, NodeId, ScopeId};
use crate::Error;

use super::compiler::{Compiler, RegState, POS_REGISTER, RETURN_ALL, RETURN_REGISTER};

fn side_effect_free(c: &Compiler, id: NodeId) -> bool {
    matches!(
        c.ast.kind(id),
        Kind::Nil | Kind::Bool { .. } | Kind::Number { .. } | Kind::Str { .. }
    )
}

fn is_multi(c: &Compiler, id: NodeId) -> bool {
    matches!(
        c.ast.kind(id),
        Kind::Call { .. } | Kind::PassSelfCall { .. } | Kind::Vararg
    )
}

pub fn compile(c: &mut Compiler, id: NodeId, depth: usize) -> Result<(), Error> {
    match c.ast.kind(id).clone() {
        Kind::Return { .. } => c.st_return(id, depth),
        Kind::LocalDecl { .. } => c.st_local_decl(id, depth),
        Kind::CallStmt { .. } => c.st_call(id, depth),
        Kind::PassSelfCallStmt { .. } => c.st_pass_self_call(id, depth),
        Kind::LocalFuncDecl { .. } => c.st_local_func(id, depth),
        Kind::FuncDecl { .. } => c.st_func_decl(id, depth),
        Kind::Assign { .. } => c.st_assign(id, depth),
        Kind::If { .. } => c.st_if(id, depth),
        Kind::Do { .. } => c.st_do(id, depth),
        Kind::While { .. } => c.st_while(id, depth),
        Kind::Repeat { .. } => c.st_repeat(id, depth),
        Kind::For { .. } => c.st_for(id, depth),
        Kind::ForIn { .. } => c.st_for_in(id, depth),
        Kind::Break { .. } => c.st_break(id),
        Kind::Continue { .. } => c.st_continue(id),
        Kind::Compound { .. } => c.st_compound(id, depth),
        Kind::Nop => Ok(()),
        other => Err(Error::General(format!(
            "{:?} is not a compileable statement!",
            std::mem::discriminant(&other)
        ))),
    }
}

impl<'a> Compiler<'a> {
    fn capture_target(&mut self, expr: NodeId, depth: usize) -> Result<i64, Error> {
        let reg = self.compile_expression(expr, depth, 1)?[0];
        if self.is_var_register(reg) {
            let snap = self.alloc_register(false);
            if let Some(st) = self.copy_registers(&[snap], &[reg]) {
                self.add(st, &[snap], &[reg], false, false);
            }
            Ok(snap)
        } else {
            Ok(reg)
        }
    }

    fn st_return(&mut self, id: NodeId, depth: usize) -> Result<(), Error> {
        let args = match self.ast.kind(id).clone() {
            Kind::Return { args } => args,
            _ => return Err(Error::General("return expected".into())),
        };
        let mut entries = Vec::new();
        let mut regs = Vec::new();
        let last = args.len();
        for (i, e) in args.iter().enumerate() {
            if i + 1 == last && is_multi(self, *e) {
                let reg = self.compile_expression(*e, depth, RETURN_ALL)?[0];
                let u = self.unpack_p();
                let r = self.reg(reg);
                let call = self.callx(u, vec![r]);
                entries.push(call);
                regs.push(reg);
            } else {
                let reg = self.compile_expression(*e, depth, 1)?[0];
                let r = self.reg(reg);
                entries.push(r);
                regs.push(reg);
            }
        }
        let packed = self.pack(entries);
        let st = self.set_return(packed);
        self.add(st, &[RETURN_REGISTER], &regs, false, false);
        for r in regs {
            self.free_register(r, false);
        }
        let st = self.set_pos(None);
        self.add(st, &[POS_REGISTER], &[], false, false);
        self.stop_block();
        Ok(())
    }

    fn st_local_decl(&mut self, id: NodeId, depth: usize) -> Result<(), Error> {
        let (exprs, ids) = match self.ast.kind(id).clone() {
            Kind::LocalDecl { exprs, ids, .. } => (exprs, ids),
            _ => return Err(Error::General("local declaration expected".into())),
        };
        let scope = self
            .ast
            .node(id)
            .scope
            .ok_or_else(|| Error::General("local declaration has no scope".into()))?;
        let mut exprregs = Vec::new();
        for (i, e) in exprs.iter().enumerate() {
            let idx = i + 1;
            if idx == exprs.len() && ids.len() > exprs.len() {
                let n = (ids.len() - exprs.len() + 1) as i32;
                let regs = self.compile_expression(*e, depth, n)?;
                for r in regs {
                    exprregs.push(r);
                }
            } else if idx <= ids.len() {
                let reg = self.compile_expression(*e, depth, 1)?[0];
                exprregs.push(reg);
            } else if !side_effect_free(self, *e) {
                let reg = self.compile_expression(*e, depth, 1)?[0];
                self.free_register(reg, false);
            }
        }
        if exprregs.is_empty() {
            for _ in 0..ids.len() {
                let nil = self.nilv();
                let reg = self.compile_expression(nil, depth, 1)?[0];
                exprregs.push(reg);
            }
        }
        for (i, bid) in ids.iter().enumerate() {
            let Some(&reg) = exprregs.get(i) else {
                continue;
            };
            if self.is_upvalue(scope, *bid) {
                let var_reg = self.get_var_register(scope, *bid, Some(depth), None);
                let call = {
                    let a = self.var(self.v.alloc_upval);
                    self.callx(a, Vec::new())
                };
                let st = self.set_register(var_reg, call);
                self.add(st, &[var_reg], &[], false, false);
                let id_expr = self.reg(var_reg);
                let val = self.reg(reg);
                let st = self.set_upvalue_member(id_expr, val, None);
                self.add(st, &[], &[var_reg, reg], true, false);
                self.free_register(reg, false);
            } else {
                let varreg = self.get_var_register(scope, *bid, Some(depth), Some(reg));
                if let Some(st) = self.copy_registers(&[varreg], &[reg]) {
                    self.add(st, &[varreg], &[reg], false, false);
                }
                self.free_register(reg, false);
            }
        }
        self.scope_fn_depths.entry(scope).or_insert(depth);
        Ok(())
    }

    fn st_call(&mut self, id: NodeId, depth: usize) -> Result<(), Error> {
        let (base, args) = match self.ast.kind(id).clone() {
            Kind::CallStmt { base, args } => (base, args),
            _ => return Err(Error::General("function call statement expected".into())),
        };
        let base_reg = self.compile_expression(base, depth, 1)?[0];
        let ret_reg = self.alloc_register(false);
        let mut regs = Vec::new();
        let mut call_args = Vec::new();
        let last = args.len();
        for (i, e) in args.iter().enumerate() {
            if i + 1 == last && is_multi(self, *e) {
                let reg = self.compile_expression(*e, depth, RETURN_ALL)?[0];
                let u = self.unpack_p();
                let r = self.reg(reg);
                let call = self.callx(u, vec![r]);
                call_args.push(call);
                regs.push(reg);
            } else {
                let reg = self.compile_expression(*e, depth, 1)?[0];
                let r = self.reg(reg);
                call_args.push(r);
                regs.push(reg);
            }
        }
        let call = self.function_call(base_reg, call_args);
        let st = self.set_register(ret_reg, call);
        let mut reads = vec![base_reg];
        reads.extend(regs.iter().copied());
        self.add(st, &[ret_reg], &reads, true, false);
        self.free_register(base_reg, false);
        self.free_register(ret_reg, false);
        for r in regs {
            self.free_register(r, false);
        }
        Ok(())
    }

    fn st_pass_self_call(&mut self, id: NodeId, depth: usize) -> Result<(), Error> {
        let (base, name, args) = match self.ast.kind(id).clone() {
            Kind::PassSelfCallStmt { base, name, args } => (base, name, args),
            _ => return Err(Error::General("pass self call statement expected".into())),
        };
        let base_reg = self.compile_expression(base, depth, 1)?[0];
        let tmp = self.alloc_register(false);
        let mut call_args = vec![self.reg(base_reg)];
        let mut regs = vec![base_reg];
        let last = args.len();
        for (i, e) in args.iter().enumerate() {
            if i + 1 == last && is_multi(self, *e) {
                let reg = self.compile_expression(*e, depth, RETURN_ALL)?[0];
                let u = self.unpack_p();
                let r = self.reg(reg);
                let call = self.callx(u, vec![r]);
                call_args.push(call);
                regs.push(reg);
            } else {
                let reg = self.compile_expression(*e, depth, 1)?[0];
                let r = self.reg(reg);
                call_args.push(r);
                regs.push(reg);
            }
        }
        let s = self.strv(&name);
        let st = self.set_register(tmp, s);
        self.add(st, &[tmp], &[], false, false);
        let idx = {
            let b = self.reg(base_reg);
            let t = self.reg(tmp);
            self.index(b, t)
        };
        let st = self.set_register(tmp, idx);
        self.add(st, &[tmp], &[tmp, base_reg], true, false);
        let call = self.function_call(tmp, call_args);
        let st = self.set_register(tmp, call);
        let mut reads = vec![tmp];
        reads.extend(regs.iter().copied());
        self.add(st, &[tmp], &reads, true, false);
        self.free_register(tmp, false);
        for r in regs {
            self.free_register(r, false);
        }
        Ok(())
    }

    fn st_local_func(&mut self, id: NodeId, depth: usize) -> Result<(), Error> {
        let (bid, scope) = match self.ast.kind(id).clone() {
            Kind::LocalFuncDecl { .. } => {
                let n = self.ast.node(id);
                (n.id, n.scope)
            }
            _ => return Err(Error::General("local function expected".into())),
        };
        let scope = scope.ok_or_else(|| Error::General("local function has no scope".into()))?;
        if self.is_upvalue(scope, bid) {
            let var_reg = self.get_var_register(scope, bid, Some(depth), None);
            let call = {
                let a = self.var(self.v.alloc_upval);
                self.callx(a, Vec::new())
            };
            let st = self.set_register(var_reg, call);
            self.add(st, &[var_reg], &[], false, false);
            let ret = self.compile_function(id, depth)?;
            let id_expr = self.reg(var_reg);
            let val = self.reg(ret);
            let st = self.set_upvalue_member(id_expr, val, None);
            self.add(st, &[], &[var_reg, ret], true, false);
            self.free_register(ret, false);
        } else {
            let ret = self.compile_function(id, depth)?;
            let var_reg = self.get_var_register(scope, bid, Some(depth), Some(ret));
            if let Some(st) = self.copy_registers(&[var_reg], &[ret]) {
                self.add(st, &[var_reg], &[ret], false, false);
            }
            self.free_register(ret, false);
        }
        Ok(())
    }

    fn st_func_decl(&mut self, id: NodeId, depth: usize) -> Result<(), Error> {
        let (sym, name, indices) = match self.ast.kind(id).clone() {
            Kind::FuncDecl {
                sym, name, indices, ..
            } => (sym, name, indices),
            _ => return Err(Error::General("function declaration expected".into())),
        };
        let ret_reg = self.compile_function(id, depth)?;

        if !indices.is_empty() {
            let tbl_reg;
            if sym.is_none() {
                let n = name.clone().ok_or_else(|| {
                    Error::General("global function declaration has no name".into())
                })?;
                tbl_reg = self.alloc_register(false);
                let s = self.strv(&n);
                let st = self.set_register(tbl_reg, s);
                self.add(st, &[tbl_reg], &[], false, false);
                let val = {
                    let e = self.env();
                    let t = self.reg(tbl_reg);
                    self.index(e, t)
                };
                let st = self.set_register(tbl_reg, val);
                self.add(st, &[tbl_reg], &[tbl_reg], true, false);
            } else {
                let scope = self.ast.node(id).scope;
                let bid = self.ast.node(id).id;
                let scope = scope
                    .ok_or_else(|| Error::General("function declaration has no scope".into()))?;
                if self.scope_fn_depths.get(&scope).copied() == Some(depth) {
                    if self.is_upvalue(scope, bid) {
                        tbl_reg = self.alloc_register(false);
                        let reg = self.get_var_register(scope, bid, Some(depth), None);
                        let val = {
                            let r = self.reg(reg);
                            self.get_upvalue_member(r)
                        };
                        let st = self.set_register(tbl_reg, val);
                        self.add(st, &[tbl_reg], &[reg], true, false);
                    } else {
                        tbl_reg = self.get_var_register(scope, bid, Some(depth), Some(ret_reg));
                    }
                } else {
                    tbl_reg = self.alloc_register(false);
                    let upval = self.get_upvalue_id(scope, bid)?;
                    let val = {
                        let c = self.var(self.v.current_upvalues);
                        let k = self.num(upval);
                        let ix = self.index(c, k);
                        self.get_upvalue_member(ix)
                    };
                    let st = self.set_register(tbl_reg, val);
                    self.add(st, &[tbl_reg], &[], true, false);
                }
            }

            let n = indices.len();
            let mut tbl = tbl_reg;
            for index in indices.iter().take(n - 1) {
                let index_reg = {
                    let s = self.strv(index);
                    self.compile_expression(s, depth, 1)?[0]
                };
                let tbl_old = tbl;
                tbl = self.alloc_register(false);
                let val = {
                    let b = self.reg(tbl_old);
                    let i = self.reg(index_reg);
                    self.index(b, i)
                };
                let st = self.set_register(tbl, val);
                self.add(st, &[tbl], &[tbl_old, index_reg], false, false);
                self.free_register(tbl_old, false);
                self.free_register(index_reg, false);
            }
            let last = indices.last().cloned().unwrap_or_default();
            self.finish_index_store(tbl, last, ret_reg, depth)
        } else if sym.is_none() {
            let n = name
                .clone()
                .ok_or_else(|| Error::General("global function declaration has no name".into()))?;
            let tmp = self.alloc_register(false);
            let s = self.strv(&n);
            let st = self.set_register(tmp, s);
            self.add(st, &[tmp], &[], false, false);
            let target = {
                let e = self.env();
                let t = self.reg(tmp);
                self.ast.add(Kind::AssignIndex {
                    base: e,
                    index: t,
                    dot: true,
                })
            };
            let val = self.reg(ret_reg);
            let st = self.assign(vec![target], vec![val]);
            self.add(st, &[], &[tmp, ret_reg], true, false);
            self.free_register(tmp, false);
            self.free_register(ret_reg, false);
            Ok(())
        } else {
            let scope = self.ast.node(id).scope;
            let bid = self.ast.node(id).id;
            let scope =
                scope.ok_or_else(|| Error::General("function declaration has no scope".into()))?;
            if self.scope_fn_depths.get(&scope).copied() == Some(depth) {
                if self.is_upvalue(scope, bid) {
                    let reg = self.get_var_register(scope, bid, Some(depth), None);
                    let id_expr = self.reg(reg);
                    let val = self.reg(ret_reg);
                    let st = self.set_upvalue_member(id_expr, val, None);
                    self.add(st, &[], &[reg, ret_reg], true, false);
                } else {
                    let reg = self.get_var_register(scope, bid, Some(depth), Some(ret_reg));
                    if reg != ret_reg {
                        let val = self.reg(ret_reg);
                        let st = self.set_register(reg, val);
                        self.add(st, &[reg], &[ret_reg], false, false);
                    }
                }
            } else {
                let upval = self.get_upvalue_id(scope, bid)?;
                let id_expr = {
                    let c = self.var(self.v.current_upvalues);
                    let k = self.num(upval);
                    self.index(c, k)
                };
                let val = self.reg(ret_reg);
                let st = self.set_upvalue_member(id_expr, val, None);
                self.add(st, &[], &[ret_reg], true, false);
            }
            self.free_register(ret_reg, false);
            Ok(())
        }
    }

    fn finish_index_store(
        &mut self,
        tbl_reg: i64,
        index: String,
        ret_reg: i64,
        depth: usize,
    ) -> Result<(), Error> {
        let index_reg = {
            let s = self.strv(&index);
            self.compile_expression(s, depth, 1)?[0]
        };
        let target = {
            let b = self.reg(tbl_reg);
            let i = self.reg(index_reg);
            self.ast.add(Kind::AssignIndex {
                base: b,
                index: i,
                dot: true,
            })
        };
        let val = self.reg(ret_reg);
        let st = self.assign(vec![target], vec![val]);
        self.add(st, &[], &[tbl_reg, index_reg, ret_reg], true, false);
        self.free_register(index_reg, false);
        self.free_register(tbl_reg, false);
        self.free_register(ret_reg, false);
        Ok(())
    }

    fn st_assign(&mut self, id: NodeId, depth: usize) -> Result<(), Error> {
        let (lhs, rhs) = match self.ast.kind(id).clone() {
            Kind::Assign { lhs, rhs } => (lhs, rhs),
            _ => return Err(Error::General("assignment expected".into())),
        };
        let mut exprregs: Vec<i64> = Vec::new();
        let mut indexed: std::collections::HashMap<usize, (i64, i64)> = Default::default();

        for (i, t) in lhs.iter().enumerate() {
            if let Kind::AssignIndex { base, index, .. } = self.ast.kind(*t).clone() {
                let b = self.capture_target(base, depth)?;
                let x = self.capture_target(index, depth)?;
                indexed.insert(i, (b, x));
            }
        }

        let nr = rhs.len();
        for (i, e) in rhs.iter().enumerate() {
            if i + 1 == nr && lhs.len() > nr {
                let n = (lhs.len() - nr + 1) as i32;
                let regs = self.compile_expression(*e, depth, n)?;
                for reg in regs {
                    let reg = if self.is_var_register(reg) {
                        let ro = reg;
                        let r = self.alloc_register(false);
                        if let Some(st) = self.copy_registers(&[r], &[ro]) {
                            self.add(st, &[r], &[ro], false, false);
                        }
                        r
                    } else {
                        reg
                    };
                    exprregs.push(reg);
                }
            } else if i < lhs.len() {
                let reg = self.compile_expression(*e, depth, 1)?[0];
                let reg = if self.is_var_register(reg) {
                    let ro = reg;
                    let r = self.alloc_register(false);
                    if let Some(st) = self.copy_registers(&[r], &[ro]) {
                        self.add(st, &[r], &[ro], false, false);
                    }
                    r
                } else {
                    reg
                };
                exprregs.push(reg);
            } else if !side_effect_free(self, *e) {
                let reg = self.compile_expression(*e, depth, 1)?[0];
                self.free_register(reg, false);
            }
        }

        for i in (0..lhs.len()).rev() {
            let target = lhs[i];
            let Some(&exprreg) = exprregs.get(i) else {
                continue;
            };
            match self.ast.kind(target).clone() {
                Kind::AssignGlobal { name } => {
                    let tmp = self.alloc_register(false);
                    let s = self.strv(&name);
                    let st = self.set_register(tmp, s);
                    self.add(st, &[tmp], &[], false, false);
                    let (e, t, v) = (self.env(), self.reg(tmp), self.reg(exprreg));
                    let target = self.ast.add(Kind::AssignIndex {
                        base: e,
                        index: t,
                        dot: true,
                    });
                    let st = self.assign(vec![target], vec![v]);
                    self.add(st, &[], &[tmp, exprreg], true, false);
                    self.free_register(tmp, false);
                }
                Kind::AssignVar { sym } => {
                    let _ = sym;
                    let n = self.ast.node(target);
                    let scope = match (n.scope, n.id) {
                        (Some(s), b) => (s, b),
                        _ => return Err(Error::General("assignment target has no binding".into())),
                    };
                    let (scope, bid) = scope;
                    if self.scope_fn_depths.get(&scope).copied() == Some(depth) {
                        if self.is_upvalue(scope, bid) {
                            let reg = self.get_var_register(scope, bid, Some(depth), None);
                            let id_expr = self.reg(reg);
                            let val = self.reg(exprreg);
                            let st = self.set_upvalue_member(id_expr, val, None);
                            self.add(st, &[], &[reg, exprreg], true, false);
                        } else {
                            let reg = self.get_var_register(scope, bid, Some(depth), Some(exprreg));
                            if reg != exprreg {
                                let val = self.reg(exprreg);
                                let st = self.set_register(reg, val);
                                self.add(st, &[reg], &[exprreg], false, false);
                            }
                        }
                    } else {
                        let upval = self.get_upvalue_id(scope, bid)?;
                        let id_expr = {
                            let c = self.var(self.v.current_upvalues);
                            let k = self.num(upval);
                            self.index(c, k)
                        };
                        let val = self.reg(exprreg);
                        let st = self.set_upvalue_member(id_expr, val, None);
                        self.add(st, &[], &[exprreg], true, false);
                    }
                }
                Kind::AssignIndex { .. } => {
                    let (b, x) = match indexed.get(&i) {
                        Some(v) => *v,
                        None => {
                            return Err(Error::General("missing captured indexing target".into()))
                        }
                    };
                    let target = {
                        let bb = self.reg(b);
                        let xx = self.reg(x);
                        self.ast.add(Kind::AssignIndex {
                            base: bb,
                            index: xx,
                            dot: true,
                        })
                    };
                    let val = self.reg(exprreg);
                    let st = self.assign(vec![target], vec![val]);
                    self.add(st, &[], &[exprreg, b, x], true, false);
                    self.free_register(b, false);
                    self.free_register(x, false);
                }
                _ => return Err(Error::General("invalid assignment lhs".into())),
            }
            self.free_register(exprreg, false);
        }
        Ok(())
    }

    fn st_if(&mut self, id: NodeId, depth: usize) -> Result<(), Error> {
        let (cond, body, elseifs, elsebody) = match self.ast.kind(id).clone() {
            Kind::If {
                cond,
                body,
                elseifs,
                elsebody,
            } => (cond, body, elseifs, elsebody),
            _ => return Err(Error::General("if expected".into())),
        };
        let mut condition_reg = self.compile_expression(cond, depth, 1)?[0];
        let final_block = self.create_block();

        let mut next_block = if elsebody.is_some() || !elseifs.is_empty() {
            self.create_block()
        } else {
            final_block
        };
        let inner = self.create_block();

        let v = {
            let c = self.reg(condition_reg);
            let ib = self.num(inner);
            let nb = self.num(next_block);
            let and = self.and_(c, ib);
            self.or_(and, nb)
        };
        let st = self.set_register(POS_REGISTER, v);
        self.add(st, &[POS_REGISTER], &[condition_reg], false, false);
        self.free_register(condition_reg, false);

        self.set_active_block(inner);
        self.compile_block(body, depth)?;
        let b = self.num(final_block);
        let st = self.set_register(POS_REGISTER, b);
        self.add(st, &[POS_REGISTER], &[], false, false);

        for (i, eif) in elseifs.iter().enumerate() {
            self.set_active_block(next_block);
            condition_reg = self.compile_expression(eif.cond, depth, 1)?[0];
            let inner2 = self.create_block();
            if elsebody.is_some() || i + 1 < elseifs.len() {
                next_block = self.create_block();
            } else {
                next_block = final_block;
            }
            let v = {
                let c = self.reg(condition_reg);
                let ib = self.num(inner2);
                let nb = self.num(next_block);
                let and = self.and_(c, ib);
                self.or_(and, nb)
            };
            let st = self.set_register(POS_REGISTER, v);
            self.add(st, &[POS_REGISTER], &[condition_reg], false, false);
            self.free_register(condition_reg, false);

            self.set_active_block(inner2);
            self.compile_block(eif.body, depth)?;
            let b = self.num(final_block);
            let st = self.set_register(POS_REGISTER, b);
            self.add(st, &[POS_REGISTER], &[], false, false);
        }

        if let Some(eb) = elsebody {
            self.set_active_block(next_block);
            self.compile_block(eb, depth)?;
            let b = self.num(final_block);
            let st = self.set_register(POS_REGISTER, b);
            self.add(st, &[POS_REGISTER], &[], false, false);
        }

        self.set_active_block(final_block);
        Ok(())
    }

    fn st_do(&mut self, id: NodeId, depth: usize) -> Result<(), Error> {
        let body = match self.ast.kind(id).clone() {
            Kind::Do { body } => body,
            _ => return Err(Error::General("do expected".into())),
        };
        self.compile_block(body, depth)
    }

    fn st_while(&mut self, id: NodeId, depth: usize) -> Result<(), Error> {
        let (cond, body) = match self.ast.kind(id).clone() {
            Kind::While { body, cond } => (cond, body),
            _ => return Err(Error::General("while expected".into())),
        };
        let inner = self.create_block();
        let final_block = self.create_block();
        let check = self.create_block();
        self.start_blocks.insert(id, check);
        self.continue_blocks.insert(id, check);
        self.final_blocks.insert(id, final_block);

        let st = self.set_pos(Some(check));
        self.add(st, &[POS_REGISTER], &[], false, false);

        self.set_active_block(check);
        let condition_reg = self.compile_expression(cond, depth, 1)?[0];
        let v = {
            let c = self.reg(condition_reg);
            let ib = self.num(inner);
            let fb = self.num(final_block);
            let and = self.and_(c, ib);
            self.or_(and, fb)
        };
        let st = self.set_register(POS_REGISTER, v);
        self.add(st, &[POS_REGISTER], &[condition_reg], false, false);
        self.free_register(condition_reg, false);

        self.set_active_block(inner);
        self.compile_block(body, depth)?;
        let st = self.set_pos(Some(check));
        self.add(st, &[POS_REGISTER], &[], false, false);
        self.set_active_block(final_block);
        Ok(())
    }

    fn st_repeat(&mut self, id: NodeId, depth: usize) -> Result<(), Error> {
        let (cond, body) = match self.ast.kind(id).clone() {
            Kind::Repeat { cond, body } => (cond, body),
            _ => return Err(Error::General("repeat expected".into())),
        };
        let inner = self.create_block();
        let check = self.create_block();
        let final_block = self.create_block();
        self.start_blocks.insert(id, inner);
        self.continue_blocks.insert(id, check);
        self.final_blocks.insert(id, final_block);

        let b = self.num(inner);
        let st = self.set_register(POS_REGISTER, b);
        self.add(st, &[POS_REGISTER], &[], false, false);
        self.set_active_block(inner);

        let stmts = match self.ast.kind(body).clone() {
            Kind::Block { stmts } => stmts,
            _ => Vec::new(),
        };
        for s in stmts {
            self.compile_statement(s, depth)?;
        }
        let st = self.set_pos(Some(check));
        self.add(st, &[POS_REGISTER], &[], false, false);
        self.set_active_block(check);

        let condition_reg = self.compile_expression(cond, depth, 1)?[0];
        let v = {
            let c = self.reg(condition_reg);
            let fb = self.num(final_block);
            let ib = self.num(inner);
            let and = self.and_(c, fb);
            self.or_(and, ib)
        };
        let st = self.set_register(POS_REGISTER, v);
        self.add(st, &[POS_REGISTER], &[condition_reg], false, false);
        self.free_register(condition_reg, false);

        let bscope = self.ast.node(body).scope;
        if let Some(scope) = bscope {
            let n = self.ast.scopes[scope as usize].variables.len();
            for bid in 1..=n {
                let bid = bid as u32;
                let var_reg = self.get_var_register(scope, bid, Some(depth), None);
                if self.is_upvalue(scope, bid) {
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
        }

        self.set_active_block(final_block);
        Ok(())
    }

    fn st_for(&mut self, id: NodeId, depth: usize) -> Result<(), Error> {
        let (bid, init, fin, inc, body) = match self.ast.kind(id).clone() {
            Kind::For {
                sym: _,
                init,
                fin,
                inc,
                body,
                id: bid,
            } => (bid, init, fin, inc, body),
            _ => return Err(Error::General("for expected".into())),
        };
        let scope = self
            .ast
            .node(id)
            .scope
            .ok_or_else(|| Error::General("for has no scope".into()))?;
        let check = self.create_block();
        let inner = self.create_block();
        let final_block = self.create_block();
        self.start_blocks.insert(id, check);
        self.continue_blocks.insert(id, check);
        self.final_blocks.insert(id, final_block);

        let pos_state = self.registers.get(&POS_REGISTER).copied();
        self.registers.insert(POS_REGISTER, RegState::Var);

        let initial_expr = self.compile_expression(init, depth, 1)?[0];
        let initial_reg = self.alloc_register(false);
        if let Some(st) = self.copy_registers(&[initial_reg], &[initial_expr]) {
            self.add(st, &[initial_reg], &[initial_expr], false, false);
        }
        self.free_register(initial_expr, false);

        let final_expr = self.compile_expression(fin, depth, 1)?[0];
        let final_reg = self.alloc_register(false);
        if let Some(st) = self.copy_registers(&[final_reg], &[final_expr]) {
            self.add(st, &[final_reg], &[final_expr], false, false);
        }
        self.free_register(final_expr, false);

        let inc_expr = self.compile_expression(inc, depth, 1)?[0];
        let increment_reg = self.alloc_register(false);
        if let Some(st) = self.copy_registers(&[increment_reg], &[inc_expr]) {
            self.add(st, &[increment_reg], &[inc_expr], false, false);
        }
        self.free_register(inc_expr, false);

        for (reg, name) in [
            (initial_reg, "initial value"),
            (final_reg, "limit"),
            (increment_reg, "step"),
        ] {
            let r = self.reg(reg);
            let tn = self.var(self.v.tonumber);
            let ton = self.callx(tn, vec![r]);
            let msg = self.strv(&format!("'for' {} must be a number", name));
            let ev = self.var(self.v.error);
            let err = self.callx(ev, vec![msg]);
            let v = self.or_(ton, err);
            let st = self.set_register(reg, v);
            self.add(st, &[reg], &[reg], true, false);
        }

        let tmp_reg = self.alloc_register(false);
        let z = self.num(0);
        let st = self.set_register(tmp_reg, z);
        self.add(st, &[tmp_reg], &[], false, false);
        let inc_neg = self.alloc_register(false);
        let swap = self.rng.range(1, 2) == 2;
        let shuffled = if swap {
            vec![increment_reg, tmp_reg]
        } else {
            vec![tmp_reg, increment_reg]
        };
        let cmp = {
            let a = self.reg(shuffled[0]);
            let b = self.reg(shuffled[1]);
            if swap {
                self.lt(a, b)
            } else {
                self.gt(a, b)
            }
        };
        let st = self.set_register(inc_neg, cmp);
        self.add(st, &[inc_neg], &[shuffled[0], shuffled[1]], false, false);
        self.free_register(tmp_reg, false);

        let current = self.alloc_register(true);
        let v = {
            let a = self.reg(initial_reg);
            let b = self.reg(increment_reg);
            self.sub_(a, b)
        };
        let st = self.set_register(current, v);
        self.add(st, &[current], &[initial_reg, increment_reg], false, false);
        self.free_register(initial_reg, false);

        let b = self.num(check);
        let st = self.jmp(b);
        self.add(st, &[POS_REGISTER], &[], false, false);

        self.set_active_block(check);
        let shuffled2 = self.rng.shuffled(&[current, increment_reg]);
        let v = {
            let a = self.reg(shuffled2[0]);
            let b = self.reg(shuffled2[1]);
            self.add_(a, b)
        };
        let st = self.set_register(current, v);
        self.add(st, &[current], &[shuffled2[0], shuffled2[1]], false, false);

        let tmp1 = self.alloc_register(false);
        let tmp2 = self.alloc_register(false);
        let v = {
            let a = self.reg(inc_neg);
            self.not_(a)
        };
        let st = self.set_register(tmp2, v);
        self.add(st, &[tmp2], &[inc_neg], false, false);

        let swap2 = self.rng.range(1, 2) == 2;
        let shuffled3 = if swap2 {
            vec![current, final_reg]
        } else {
            vec![final_reg, current]
        };
        let cmp = {
            let a = self.reg(shuffled3[0]);
            let b = self.reg(shuffled3[1]);
            if swap2 {
                self.le(a, b)
            } else {
                self.ge(a, b)
            }
        };
        let st = self.set_register(tmp1, cmp);
        self.add(st, &[tmp1], &[shuffled3[0], shuffled3[1]], false, false);
        let v = {
            let a = self.reg(tmp2);
            let b = self.reg(tmp1);
            self.and_(a, b)
        };
        let st = self.set_register(tmp1, v);
        self.add(st, &[tmp1], &[tmp1, tmp2], false, false);

        let swap3 = self.rng.range(1, 2) == 2;
        let shuffled4 = if swap3 {
            vec![current, final_reg]
        } else {
            vec![final_reg, current]
        };
        let cmp = {
            let a = self.reg(shuffled4[0]);
            let b = self.reg(shuffled4[1]);
            if swap3 {
                self.ge(a, b)
            } else {
                self.le(a, b)
            }
        };
        let st = self.set_register(tmp2, cmp);
        self.add(st, &[tmp2], &[shuffled4[0], shuffled4[1]], false, false);

        let v = {
            let a = self.reg(inc_neg);
            let b = self.reg(tmp2);
            self.and_(a, b)
        };
        let st = self.set_register(tmp2, v);
        self.add(st, &[tmp2], &[tmp2, inc_neg], false, false);
        let v = {
            let a = self.reg(tmp2);
            let b = self.reg(tmp1);
            self.or_(a, b)
        };
        let st = self.set_register(tmp1, v);
        self.add(st, &[tmp1], &[tmp1, tmp2], false, false);
        self.free_register(tmp2, false);

        let inner_num = self.num(inner);
        let tmp2b = self.compile_expression(inner_num, depth, 1)?[0];
        let v = {
            let a = self.reg(tmp1);
            let b = self.reg(tmp2b);
            self.and_(a, b)
        };
        let st = self.set_register(POS_REGISTER, v);
        self.add(st, &[POS_REGISTER], &[tmp1, tmp2b], false, false);
        self.free_register(tmp2b, false);
        self.free_register(tmp1, false);

        let final_num = self.num(final_block);
        let tmp2c = self.compile_expression(final_num, depth, 1)?[0];
        let v = {
            let a = self.reg(POS_REGISTER);
            let b = self.reg(tmp2c);
            self.or_(a, b)
        };
        let st = self.set_register(POS_REGISTER, v);
        self.add(st, &[POS_REGISTER], &[POS_REGISTER, tmp2c], false, false);
        self.free_register(tmp2c, false);

        self.set_active_block(inner);
        self.restore_pos(pos_state);

        let var_reg = self.get_var_register(scope, bid, Some(depth), None);
        if self.is_upvalue(scope, bid) {
            let call = {
                let a = self.var(self.v.alloc_upval);
                self.callx(a, Vec::new())
            };
            let st = self.set_register(var_reg, call);
            self.add(st, &[var_reg], &[], false, false);
            let id_expr = self.reg(var_reg);
            let val = self.reg(current);
            let st = self.set_upvalue_member(id_expr, val, None);
            self.add(st, &[], &[var_reg, current], true, false);
        } else {
            let val = self.reg(current);
            let st = self.set_register(var_reg, val);
            self.add(st, &[var_reg], &[current], false, false);
        }

        self.compile_block(body, depth)?;
        let b = self.num(check);
        let st = self.set_register(POS_REGISTER, b);
        self.add(st, &[POS_REGISTER], &[], false, false);

        self.set_active_block(final_block);
        self.registers.insert(POS_REGISTER, RegState::Var);
        self.free_register(final_reg, false);
        self.free_register(inc_neg, false);
        self.free_register(increment_reg, false);
        self.free_register(current, true);
        self.restore_pos(pos_state);
        Ok(())
    }

    fn restore_pos(&mut self, state: Option<RegState>) {
        match state {
            Some(s) => {
                self.registers.insert(POS_REGISTER, s);
            }
            None => {
                self.registers.remove(&POS_REGISTER);
            }
        }
    }

    fn st_for_in(&mut self, id: NodeId, depth: usize) -> Result<(), Error> {
        let (ids, exprs, body) = match self.ast.kind(id).clone() {
            Kind::ForIn {
                syms: _,
                exprs,
                body,
                ids,
            } => (ids, exprs, body),
            _ => return Err(Error::General("for in expected".into())),
        };
        let scope = self
            .ast
            .node(id)
            .scope
            .ok_or_else(|| Error::General("for in has no scope".into()))?;
        let elen = exprs.len();
        let mut exprregs: Vec<i64> = Vec::new();
        for (i, e) in exprs.iter().enumerate() {
            let idx = i + 1;
            if idx == elen && elen < 3 {
                let regs = self.compile_expression(*e, depth, (4 - elen) as i32)?;
                for r in regs.into_iter().take(4 - elen) {
                    exprregs.push(r);
                }
            } else if idx <= 3 {
                let r = self.compile_expression(*e, depth, 1)?[0];
                exprregs.push(r);
            } else {
                let r = self.compile_expression(*e, depth, 1)?[0];
                self.free_register(r, false);
            }
        }
        for slot in exprregs.iter_mut() {
            let reg = *slot;
            if self.registers.get(&reg) != Some(&RegState::Var)
                && reg != POS_REGISTER
                && reg != RETURN_REGISTER
            {
                self.registers.insert(reg, RegState::Var);
            } else {
                let nr = self.alloc_register(true);
                if let Some(st) = self.copy_registers(&[nr], &[reg]) {
                    self.add(st, &[nr], &[reg], false, false);
                }
                *slot = nr;
            }
        }
        if exprregs.len() < 3 {
            return Err(Error::General("for in needs three registers".into()));
        }

        let check = self.create_block();
        let body_block = self.create_block();
        let final_block = self.create_block();
        self.start_blocks.insert(id, check);
        self.continue_blocks.insert(id, check);
        self.final_blocks.insert(id, final_block);

        let st = self.set_pos(Some(check));
        self.add(st, &[POS_REGISTER], &[], false, false);

        self.set_active_block(check);
        let mut var_regs = Vec::new();
        for bid in ids.iter() {
            var_regs.push(self.get_var_register(scope, *bid, Some(depth), None));
        }

        let mut result_regs = vec![exprregs[2]];
        let mut result_targets = vec![self.reg_assign(exprregs[2])];
        for &vr in var_regs.iter().skip(1) {
            result_regs.push(vr);
            result_targets.push(self.reg_assign(vr));
        }
        let call = {
            let base = self.reg(exprregs[0]);
            let a = self.reg(exprregs[1]);
            let b = self.reg(exprregs[2]);
            self.callx(base, vec![a, b])
        };
        let st = self.assign(result_targets, vec![call]);
        self.add(
            st,
            &result_regs,
            &[exprregs[0], exprregs[1], exprregs[2]],
            true,
            false,
        );

        let v = {
            let c = self.reg(exprregs[2]);
            let bb = self.num(body_block);
            let fb = self.num(final_block);
            let and = self.and_(c, bb);
            self.or_(and, fb)
        };
        let target = self.pos_assignment();
        let st = self.assign(vec![target], vec![v]);
        self.add(st, &[POS_REGISTER], &[exprregs[2]], false, false);

        self.set_active_block(body_block);
        if let Some(st) = self.copy_registers(&[var_regs[0]], &[exprregs[2]]) {
            self.add(st, &[var_regs[0]], &[exprregs[2]], false, false);
        }

        for (i, bid) in ids.iter().enumerate() {
            if self.is_upvalue(scope, *bid) {
                let varreg = var_regs[i];
                let tmp = self.alloc_register(false);
                let call = {
                    let a = self.var(self.v.alloc_upval);
                    self.callx(a, Vec::new())
                };
                let st = self.set_register(tmp, call);
                self.add(st, &[tmp], &[], false, false);
                let id_expr = self.reg(tmp);
                let val = self.reg(varreg);
                let st = self.set_upvalue_member(id_expr, val, None);
                self.add(st, &[], &[tmp, varreg], true, false);
                if let Some(st) = self.copy_registers(&[varreg], &[tmp]) {
                    self.add(st, &[varreg], &[tmp], false, false);
                }
                self.free_register(tmp, false);
            }
        }

        self.compile_block(body, depth)?;
        let st = self.set_pos(Some(check));
        self.add(st, &[POS_REGISTER], &[], false, false);
        self.set_active_block(final_block);

        for r in exprregs {
            self.free_register(r, true);
        }
        Ok(())
    }

    fn loop_body_scope(&self, loop_id: NodeId) -> Option<ScopeId> {
        let body = match self.ast.kind(loop_id) {
            Kind::While { body, .. }
            | Kind::Repeat { body, .. }
            | Kind::For { body, .. }
            | Kind::ForIn { body, .. } => *body,
            _ => return None,
        };
        self.ast.node(body).scope
    }

    fn free_loop_vars(&mut self, id: NodeId) -> Result<(), Error> {
        let loop_id = match self.ast.kind(id).clone() {
            Kind::Break { loop_ } | Kind::Continue { loop_ } => {
                loop_.ok_or_else(|| Error::General("loop control without loop".into()))?
            }
            _ => return Err(Error::General("loop control expected".into())),
        };
        let body_scope = self.loop_body_scope(loop_id);
        let is_repeat_continue = matches!(self.ast.kind(id), Kind::Continue { .. })
            && matches!(self.ast.kind(loop_id), Kind::Repeat { .. });
        let ctrl_off = self.ast.node(id).span.map(|sp| sp.start_off).unwrap_or(0);
        let mut to_free: Vec<(ScopeId, u32)> = Vec::new();
        let mut scope = self.ast.node(id).scope;
        while let Some(s) = scope {
            if is_repeat_continue && Some(s) == body_scope {
                break;
            }
            let n = self.ast.scopes[s as usize].variables.len();
            for bid in 1..=n {
                let active = self.ast.scopes[s as usize]
                    .symbols
                    .get(bid - 1)
                    .and_then(|x| *x)
                    .and_then(|sym| self.ast.syms[sym as usize].decl)
                    .and_then(|d| self.ast.node(d).span)
                    .map(|sp| sp.start_off < ctrl_off)
                    .unwrap_or(true);
                if active {
                    to_free.push((s, bid as u32));
                }
            }
            if Some(s) == body_scope {
                break;
            }
            scope = self.ast.scopes[s as usize].parent;
        }
        for (s, bid) in to_free {
            let var_reg = self.get_var_register(s, bid, None, None);
            if self.is_upvalue(s, bid) {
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
        }
        let target = match self.ast.kind(id) {
            Kind::Break { .. } => *self.final_blocks.get(&loop_id).unwrap_or(&0),
            _ => *self
                .continue_blocks
                .get(&loop_id)
                .or_else(|| self.start_blocks.get(&loop_id))
                .unwrap_or(&0),
        };
        let st = self.set_pos(Some(target));
        self.add(st, &[POS_REGISTER], &[], false, false);
        self.stop_block();
        Ok(())
    }

    fn st_break(&mut self, id: NodeId) -> Result<(), Error> {
        self.free_loop_vars(id)
    }

    fn st_continue(&mut self, id: NodeId) -> Result<(), Error> {
        self.free_loop_vars(id)
    }

    fn st_compound(&mut self, id: NodeId, depth: usize) -> Result<(), Error> {
        let (op, lhs, rhs) = match self.ast.kind(id).clone() {
            Kind::Compound { op, lhs, rhs } => (op, lhs, rhs),
            _ => return Err(Error::General("compound expected".into())),
        };
        if let Kind::AssignIndex { base, index, .. } = self.ast.kind(lhs).clone() {
            let base_reg = self.compile_expression(base, depth, 1)?[0];
            let index_reg = self.compile_expression(index, depth, 1)?[0];
            let value_reg = self.compile_expression(rhs, depth, 1)?[0];
            let target = {
                let b = self.reg(base_reg);
                let i = self.reg(index_reg);
                self.ast.add(Kind::AssignIndex {
                    base: b,
                    index: i,
                    dot: true,
                })
            };
            let val = self.reg(value_reg);
            let st = self.ast.add(Kind::Compound {
                op,
                lhs: target,
                rhs: val,
            });
            self.add(st, &[], &[base_reg, index_reg, value_reg], true, false);
            self.free_register(base_reg, false);
            self.free_register(index_reg, false);
            self.free_register(value_reg, false);
            return Ok(());
        }
        let value_reg = self.compile_expression(rhs, depth, 1)?[0];
        match self.ast.kind(lhs).clone() {
            Kind::AssignGlobal { name } => {
                let tmp = self.alloc_register(false);
                let s = self.strv(&name);
                let st = self.set_register(tmp, s);
                self.add(st, &[tmp], &[], false, false);
                let target = {
                    let e = self.env();
                    let t = self.reg(tmp);
                    self.ast.add(Kind::AssignIndex {
                        base: e,
                        index: t,
                        dot: true,
                    })
                };
                let val = self.reg(value_reg);
                let st = self.ast.add(Kind::Compound {
                    op,
                    lhs: target,
                    rhs: val,
                });
                self.add(st, &[], &[tmp, value_reg], true, false);
                self.free_register(tmp, false);
                self.free_register(value_reg, false);
            }
            Kind::AssignVar { .. } => {
                let (scope, bid) = {
                    let n = self.ast.node(lhs);
                    match (n.scope, n.id) {
                        (Some(s), b) => (s, b),
                        _ => return Err(Error::General("compound target has no binding".into())),
                    }
                };
                if self.scope_fn_depths.get(&scope).copied() == Some(depth) {
                    if self.is_upvalue(scope, bid) {
                        let reg = self.get_var_register(scope, bid, Some(depth), None);
                        let id_expr = self.reg(reg);
                        let val = self.reg(value_reg);
                        let st = self.set_upvalue_member(id_expr, val, Some(op));
                        self.add(st, &[], &[reg, value_reg], true, false);
                    } else {
                        let reg = self.get_var_register(scope, bid, Some(depth), Some(value_reg));
                        if reg != value_reg {
                            let val = self.reg(value_reg);
                            let st = self.set_register_op(reg, val, op);
                            self.add(st, &[reg], &[value_reg], false, false);
                        }
                    }
                } else {
                    let upval = self.get_upvalue_id(scope, bid)?;
                    let id_expr = {
                        let c = self.var(self.v.current_upvalues);
                        let k = self.num(upval);
                        self.index(c, k)
                    };
                    let val = self.reg(value_reg);
                    let st = self.set_upvalue_member(id_expr, val, Some(op));
                    self.add(st, &[], &[value_reg], true, false);
                }
                self.free_register(value_reg, false);
            }
            _ => return Err(Error::General("invalid compound lhs".into())),
        }
        Ok(())
    }
}
