// native expression bridging: keep selected subtrees as plain lua and read
// captured locals through the cff upvalue cells.

use std::collections::{HashMap, HashSet};

use crate::ast::{Kind, NodeId, ScopeId, SymId};
use crate::Error;

use super::compiler::{Compiler, RETURN_ALL};

struct Caps {
    vars: Vec<(ScopeId, u32)>,
    lookup: HashMap<(ScopeId, u32), usize>,
    owned: HashSet<ScopeId>,
}

struct Bridge {
    proxy: SymId,
    env: SymId,
    values: SymId,
}

fn captures(ast: &crate::ast::Ast, expr: NodeId) -> Caps {
    let mut owned = HashSet::new();
    for id in ast.collect(expr) {
        if matches!(ast.kind(id), Kind::Block { .. }) {
            if let Some(s) = ast.node(id).scope {
                owned.insert(s);
            }
        }
    }
    let mut vars = Vec::new();
    let mut lookup = HashMap::new();
    for id in ast.collect(expr) {
        let sym = match ast.kind(id) {
            Kind::Var { sym } | Kind::AssignVar { sym } => Some(*sym),
            Kind::FuncDecl { sym: Some(s), .. } => Some(*s),
            Kind::Global { .. } | Kind::AssignGlobal { .. } | Kind::FuncDecl { sym: None, .. } => {
                None
            }
            _ => continue,
        };
        let Some(sym) = sym else { continue };
        let s = &ast.syms[sym as usize];
        let (Some(scope), bid) = (s.scope, s.id) else {
            continue;
        };
        if bid == 0 || owned.contains(&scope) {
            continue;
        }
        if lookup.contains_key(&(scope, bid)) {
            continue;
        }
        vars.push((scope, bid));
        let n = vars.len();
        lookup.insert((scope, bid), n);
    }
    Caps {
        vars,
        lookup,
        owned,
    }
}

impl<'a> Compiler<'a> {
    pub fn prepare_native_expressions(&mut self) -> Result<(), Error> {
        self.native_results.clear();
        let mut ids: Vec<NodeId> = self.native_expressions.iter().copied().collect();
        ids.sort();
        for id in ids {
            let caps = captures(self.ast, id);
            for (scope, bid) in caps.vars {
                self.make_upvalue(scope, bid);
            }
        }
        Ok(())
    }

    pub fn compile_native_expression(
        &mut self,
        id: NodeId,
        depth: usize,
        num_returns: i32,
    ) -> Result<Vec<i64>, Error> {
        let caps = captures(self.ast, id);
        if caps.vars.is_empty() {
            let result = self.alloc_register(false);
            let st = self.set_register(result, id);
            self.add(st, &[result], &[], true, false);
            self.native_results.insert(id, id);
            let n = if num_returns == RETURN_ALL {
                1
            } else {
                num_returns.max(1)
            };
            let mut registers = vec![result];
            for _ in 1..n {
                let r = self.alloc_register(false);
                let nil = self.nilv();
                let st = self.set_register(r, nil);
                self.add(st, &[r], &[], false, false);
                registers.push(r);
            }
            return Ok(registers);
        }

        let mut entries = Vec::new();
        let mut reads = Vec::new();
        for (scope, bid) in caps.vars.iter().copied() {
            let d = self.scope_fn_depths.get(&scope).copied();
            let id_expr = if d == Some(depth) {
                let reg = self.get_var_register(scope, bid, Some(depth), None);
                reads.push(reg);
                self.reg(reg)
            } else {
                let ix = self.get_upvalue_id(scope, bid)?;
                let c = self.var(self.v.current_upvalues);
                let k = self.num(ix);
                self.index(c, k)
            };
            let e = self.tentry(id_expr);
            entries.push(e);
        }

        let br = Bridge {
            proxy: self.ast.sym("native_proxy"),
            env: self.ast.sym("native_env"),
            values: self.ast.sym("native_values"),
        };
        let result_sym = self.ast.sym("native_result");

        let rewritten = self.rw_native(id, &caps, &br)?;

        let ld = self.local_decl(vec![result_sym], vec![rewritten]);
        let mut stmts = vec![ld];
        if matches!(self.ast.kind(rewritten), Kind::FuncLit { .. }) {
            let cond = self.var(self.v.setfenv);
            let sf = self.var(self.v.setfenv);
            let rs = self.var(result_sym);
            let ev = self.var(br.env);
            let call = self.callstm(sf, vec![rs, ev]);
            let body = self.block(vec![call]);
            let ifn = self.if_stmt(cond, body, Vec::new(), None);
            stmts.push(ifn);
        }
        let rs2 = self.var(result_sym);
        let ret = self.ret(vec![rs2]);
        stmts.push(ret);
        let p = self.var(br.proxy);
        let e2 = self.var(br.env);
        let vs = self.var(br.values);
        let fbody = self.block(stmts);
        let factory = self.func(vec![p, e2, vs], fbody);

        let proxy = if entries.is_empty() {
            self.nilv()
        } else {
            let t = self.table(entries);
            let base = self.var(self.v.upvalues_proxy_func);
            self.callx(base, vec![t])
        };
        let value = {
            let e = self.env();
            let t = self.var(self.v.upvalues_table);
            self.callx(factory, vec![proxy, e, t])
        };

        let result = self.alloc_register(false);
        let st = self.set_register(result, value);
        self.add(st, &[result], &reads, true, false);

        let n = if num_returns == RETURN_ALL {
            1
        } else {
            num_returns.max(1)
        };
        let mut registers = vec![result];
        for _ in 1..n {
            let r = self.alloc_register(false);
            let nil = self.nilv();
            let st = self.set_register(r, nil);
            self.add(st, &[r], &[], false, false);
            registers.push(r);
        }
        self.native_results.insert(id, rewritten);
        Ok(registers)
    }

    fn native_access(
        &mut self,
        id: NodeId,
        assignment: bool,
        caps: &Caps,
        br: &Bridge,
    ) -> Result<Option<NodeId>, Error> {
        match self.ast.kind(id).clone() {
            Kind::Global { name } | Kind::AssignGlobal { name } => {
                if name == "_ENV" && !assignment {
                    return Ok(Some(self.var(br.env)));
                }
                let base = self.var(br.env);
                let idx = self.strv(&name);
                return Ok(Some(if assignment {
                    self.ast.add(Kind::AssignIndex {
                        base,
                        index: idx,
                        dot: true,
                    })
                } else {
                    self.index(base, idx)
                }));
            }
            Kind::FuncDecl {
                sym: None,
                name: Some(name),
                ..
            } => {
                if name == "_ENV" && !assignment {
                    return Ok(Some(self.var(br.env)));
                }
                let base = self.var(br.env);
                let idx = self.strv(&name);
                return Ok(Some(if assignment {
                    self.ast.add(Kind::AssignIndex {
                        base,
                        index: idx,
                        dot: true,
                    })
                } else {
                    self.index(base, idx)
                }));
            }
            _ => {}
        }
        let sym = match self.ast.kind(id).clone() {
            Kind::Var { sym } | Kind::AssignVar { sym } => Some(sym),
            Kind::FuncDecl { sym: Some(s), .. } => Some(s),
            _ => None,
        };
        let Some(sym) = sym else { return Ok(None) };
        let (scope, bid) = {
            let s = &self.ast.syms[sym as usize];
            (s.scope, s.id)
        };
        let (Some(scope), bid) = (scope, bid) else {
            return Ok(None);
        };
        if bid == 0 {
            return Ok(None);
        }
        let Some(&slot) = caps.lookup.get(&(scope, bid)) else {
            return Ok(None);
        };
        let base = self.var(br.values);
        let proxy = self.var(br.proxy);
        let k = self.num(slot as i64);
        let index = self.index(proxy, k);
        Ok(Some(if assignment {
            self.ast.add(Kind::AssignIndex {
                base,
                index,
                dot: true,
            })
        } else {
            self.index(base, index)
        }))
    }

    fn rw_native(&mut self, id: NodeId, caps: &Caps, br: &Bridge) -> Result<NodeId, Error> {
        let k = self.ast.kind(id).clone();
        match k {
            Kind::Top { body } => {
                let nb = self.rw_native(body, caps, br)?;
                if let Kind::Top { body } = &mut self.ast.node_mut(id).kind {
                    *body = nb;
                }
            }
            Kind::Block { stmts } => {
                let mut out = Vec::with_capacity(stmts.len());
                for s in stmts {
                    out.push(self.rw_native(s, caps, br)?);
                }
                if let Kind::Block { stmts } = &mut self.ast.node_mut(id).kind {
                    *stmts = out;
                }
            }
            Kind::Do { body } => {
                let nb = self.rw_native(body, caps, br)?;
                if let Kind::Do { body } = &mut self.ast.node_mut(id).kind {
                    *body = nb;
                }
            }
            Kind::While { body, cond } => {
                let nc = self.rw_native(cond, caps, br)?;
                let nb = self.rw_native(body, caps, br)?;
                if let Kind::While { body, cond } = &mut self.ast.node_mut(id).kind {
                    *cond = nc;
                    *body = nb;
                }
            }
            Kind::Repeat { cond, body } => {
                let nb = self.rw_native(body, caps, br)?;
                let nc = self.rw_native(cond, caps, br)?;
                if let Kind::Repeat { cond, body } = &mut self.ast.node_mut(id).kind {
                    *cond = nc;
                    *body = nb;
                }
            }
            Kind::Return { args } => {
                let na = self.rw_list(args, caps, br)?;
                if let Kind::Return { args } = &mut self.ast.node_mut(id).kind {
                    *args = na;
                }
            }
            Kind::ForIn { exprs, body, .. } => {
                let ne = self.rw_list(exprs, caps, br)?;
                let nb = self.rw_native(body, caps, br)?;
                if let Kind::ForIn { exprs, body, .. } = &mut self.ast.node_mut(id).kind {
                    *exprs = ne;
                    *body = nb;
                }
            }
            Kind::For {
                init,
                fin,
                inc,
                body,
                ..
            } => {
                let ni = self.rw_native(init, caps, br)?;
                let nf = self.rw_native(fin, caps, br)?;
                let nc = self.rw_native(inc, caps, br)?;
                let nb = self.rw_native(body, caps, br)?;
                if let Kind::For {
                    init,
                    fin,
                    inc,
                    body,
                    ..
                } = &mut self.ast.node_mut(id).kind
                {
                    *init = ni;
                    *fin = nf;
                    *inc = nc;
                    *body = nb;
                }
            }
            Kind::If {
                cond,
                body,
                elseifs,
                elsebody,
            } => {
                let nc = self.rw_native(cond, caps, br)?;
                let nb = self.rw_native(body, caps, br)?;
                let mut ne = Vec::with_capacity(elseifs.len());
                for e in elseifs {
                    let c = self.rw_native(e.cond, caps, br)?;
                    let b = self.rw_native(e.body, caps, br)?;
                    ne.push(crate::ast::ElseIfStmt { cond: c, body: b });
                }
                let nelse = match elsebody {
                    Some(b) => Some(self.rw_native(b, caps, br)?),
                    None => None,
                };
                if let Kind::If {
                    cond,
                    body,
                    elseifs,
                    elsebody,
                } = &mut self.ast.node_mut(id).kind
                {
                    *cond = nc;
                    *body = nb;
                    *elseifs = ne;
                    *elsebody = nelse;
                }
            }
            Kind::FuncDecl { body, .. } | Kind::LocalFuncDecl { body, .. } => {
                let nb = self.rw_native(body, caps, br)?;
                match &mut self.ast.node_mut(id).kind {
                    Kind::FuncDecl { body, .. } | Kind::LocalFuncDecl { body, .. } => *body = nb,
                    _ => {}
                }
            }
            Kind::LocalDecl { exprs, .. } => {
                let ne = self.rw_list(exprs, caps, br)?;
                if let Kind::LocalDecl { exprs, .. } = &mut self.ast.node_mut(id).kind {
                    *exprs = ne;
                }
            }
            Kind::CallStmt { base, args } | Kind::PassSelfCallStmt { base, args, .. } => {
                let nb = self.rw_native(base, caps, br)?;
                let na = self.rw_list(args, caps, br)?;
                match &mut self.ast.node_mut(id).kind {
                    Kind::CallStmt { base, args } | Kind::PassSelfCallStmt { base, args, .. } => {
                        *base = nb;
                        *args = na;
                    }
                    _ => {}
                }
            }
            Kind::Assign { lhs, rhs } => {
                let nl = self.rw_list(lhs, caps, br)?;
                let nr = self.rw_list(rhs, caps, br)?;
                if let Kind::Assign { lhs, rhs } = &mut self.ast.node_mut(id).kind {
                    *lhs = nl;
                    *rhs = nr;
                }
            }
            Kind::Compound { lhs, rhs, .. } => {
                let nl = self.rw_native(lhs, caps, br)?;
                let nr = self.rw_native(rhs, caps, br)?;
                if let Kind::Compound { lhs, rhs, .. } = &mut self.ast.node_mut(id).kind {
                    *lhs = nl;
                    *rhs = nr;
                }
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
                let nl = self.rw_native(lhs, caps, br)?;
                let nr = self.rw_native(rhs, caps, br)?;
                match &mut self.ast.node_mut(id).kind {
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
                        *lhs = nl;
                        *rhs = nr;
                    }
                    _ => {}
                }
            }
            Kind::Not { rhs } | Kind::Negate { rhs } | Kind::Len { rhs } => {
                let nr = self.rw_native(rhs, caps, br)?;
                match &mut self.ast.node_mut(id).kind {
                    Kind::Not { rhs } | Kind::Negate { rhs } | Kind::Len { rhs } => *rhs = nr,
                    _ => {}
                }
            }
            Kind::Index { base, index, .. } | Kind::AssignIndex { base, index, .. } => {
                let nb = self.rw_native(base, caps, br)?;
                let ni = self.rw_native(index, caps, br)?;
                match &mut self.ast.node_mut(id).kind {
                    Kind::Index { base, index, .. } | Kind::AssignIndex { base, index, .. } => {
                        *base = nb;
                        *index = ni;
                    }
                    _ => {}
                }
            }
            Kind::Call { base, args } | Kind::PassSelfCall { base, args, .. } => {
                let nb = self.rw_native(base, caps, br)?;
                let na = self.rw_list(args, caps, br)?;
                match &mut self.ast.node_mut(id).kind {
                    Kind::Call { base, args } | Kind::PassSelfCall { base, args, .. } => {
                        *base = nb;
                        *args = na;
                    }
                    _ => {}
                }
            }
            Kind::FuncLit { body, .. } => {
                let nb = self.rw_native(body, caps, br)?;
                if let Kind::FuncLit { body, .. } = &mut self.ast.node_mut(id).kind {
                    *body = nb;
                }
            }
            Kind::Table { entries } => {
                let mut out = Vec::with_capacity(entries.len());
                for e in entries {
                    match self.ast.kind(e).clone() {
                        Kind::KeyedEntry { key, value } => {
                            let nk = self.rw_native(key, caps, br)?;
                            let nv = self.rw_native(value, caps, br)?;
                            if let Kind::KeyedEntry { key, value } = &mut self.ast.node_mut(e).kind
                            {
                                *key = nk;
                                *value = nv;
                            }
                        }
                        Kind::TableEntry { value } => {
                            let nv = self.rw_native(value, caps, br)?;
                            if let Kind::TableEntry { value } = &mut self.ast.node_mut(e).kind {
                                *value = nv;
                            }
                        }
                        _ => {}
                    }
                    out.push(e);
                }
                if let Kind::Table { entries } = &mut self.ast.node_mut(id).kind {
                    *entries = out;
                }
            }
            Kind::IfElse {
                cond,
                true_v,
                elseifs,
                false_v,
            } => {
                let nc = self.rw_native(cond, caps, br)?;
                let nt = self.rw_native(true_v, caps, br)?;
                let mut ne = Vec::with_capacity(elseifs.len());
                for e in elseifs {
                    let c = self.rw_native(e.cond, caps, br)?;
                    let v = self.rw_native(e.value, caps, br)?;
                    ne.push(crate::ast::ElseIfExpr { cond: c, value: v });
                }
                let nf = self.rw_native(false_v, caps, br)?;
                if let Kind::IfElse {
                    cond,
                    true_v,
                    elseifs,
                    false_v,
                } = &mut self.ast.node_mut(id).kind
                {
                    *cond = nc;
                    *true_v = nt;
                    *elseifs = ne;
                    *false_v = nf;
                }
            }
            _ => {}
        }
        self.native_post(id, caps, br)
    }

    fn rw_list(
        &mut self,
        list: Vec<NodeId>,
        caps: &Caps,
        br: &Bridge,
    ) -> Result<Vec<NodeId>, Error> {
        let mut out = Vec::with_capacity(list.len());
        for x in list {
            out.push(self.rw_native(x, caps, br)?);
        }
        Ok(out)
    }

    fn native_post(&mut self, id: NodeId, caps: &Caps, br: &Bridge) -> Result<NodeId, Error> {
        let k = self.ast.kind(id).clone();
        match k {
            Kind::Var { .. } | Kind::Global { .. } => {
                if let Some(rep) = self.native_access(id, false, caps, br)? {
                    return Ok(rep);
                }
            }
            Kind::AssignVar { .. } | Kind::AssignGlobal { .. } => {
                if let Some(rep) = self.native_access(id, true, caps, br)? {
                    return Ok(rep);
                }
            }
            Kind::FuncDecl {
                name,
                indices,
                args,
                body,
                ..
            } => {
                let owned = self
                    .ast
                    .node(id)
                    .scope
                    .map(|s| caps.owned.contains(&s))
                    .unwrap_or(false);
                if owned {
                    return Ok(id);
                }
                let target = match self.native_access(id, false, caps, br)? {
                    Some(t) => t,
                    None => return Ok(id),
                };
                let mut t = target;
                for key in indices.iter() {
                    let k = self.strv(key);
                    t = self.index(t, k);
                }
                let (base, index) = match self.ast.kind(t).clone() {
                    Kind::Index { base, index, .. } => (base, index),
                    _ => return Ok(id),
                };
                let at = self.ast.add(Kind::AssignIndex {
                    base,
                    index,
                    dot: true,
                });
                let lit = self.func(args, body);
                let st = self.assign(vec![at], vec![lit]);
                let _ = name;
                return Ok(st);
            }
            _ => {}
        }
        Ok(id)
    }
}
