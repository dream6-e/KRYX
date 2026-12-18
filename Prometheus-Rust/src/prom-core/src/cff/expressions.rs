// expression handlers

use crate::ast::{Kind, NodeId, Num};
use crate::Error;

use super::compiler::{Compiler, RegState, POS_REGISTER, RETURN_ALL};

fn is_multi(c: &Compiler, id: NodeId) -> bool {
    matches!(
        c.ast.kind(id),
        Kind::Call { .. } | Kind::PassSelfCall { .. } | Kind::Vararg
    )
}

pub fn compile(
    c: &mut Compiler,
    id: NodeId,
    depth: usize,
    num_returns: i32,
) -> Result<Vec<i64>, Error> {
    match c.ast.kind(id).clone() {
        Kind::Str { .. } => c.ex_str(id, num_returns),
        Kind::Number { .. } => c.ex_number(id, num_returns),
        Kind::Bool { .. } => c.ex_bool(id, num_returns),
        Kind::Nil => c.ex_nil(num_returns),
        Kind::Var { .. } | Kind::Global { .. } => c.ex_var(id, depth, num_returns),
        Kind::Call { .. } => c.ex_call(id, depth, num_returns),
        Kind::PassSelfCall { .. } => c.ex_pass_self_call(id, depth, num_returns),
        Kind::Index { .. } => c.ex_index(id, depth, num_returns),
        Kind::Not { .. } => c.ex_unary(id, depth, num_returns, 0),
        Kind::Negate { .. } => c.ex_unary(id, depth, num_returns, 1),
        Kind::Len { .. } => c.ex_unary(id, depth, num_returns, 2),
        Kind::And { .. } => c.ex_logical(id, depth, num_returns, true),
        Kind::Or { .. } => c.ex_logical(id, depth, num_returns, false),
        Kind::Table { .. } => c.ex_table(id, depth, num_returns),
        Kind::FuncLit { .. } => c.ex_func(id, depth, num_returns),
        Kind::Vararg => c.ex_vararg(num_returns),
        Kind::IfElse { .. } => c.ex_if_else(id, depth, num_returns),
        Kind::Lt { .. }
        | Kind::Gt { .. }
        | Kind::Le { .. }
        | Kind::Ge { .. }
        | Kind::Ne { .. }
        | Kind::Eq { .. }
        | Kind::Concat { .. }
        | Kind::Add { .. }
        | Kind::Sub { .. }
        | Kind::Mul { .. }
        | Kind::Div { .. }
        | Kind::IDiv { .. }
        | Kind::Mod { .. }
        | Kind::Pow { .. } => c.ex_binary(id, depth, num_returns),
        other => Err(Error::General(format!(
            "{:?} is not a compileable expression!",
            std::mem::discriminant(&other)
        ))),
    }
}

impl<'a> Compiler<'a> {
    fn ex_str(&mut self, id: NodeId, num_returns: i32) -> Result<Vec<i64>, Error> {
        let value = match self.ast.kind(id).clone() {
            Kind::Str { value } => value,
            _ => return Err(Error::General("string expected".into())),
        };
        let n = num_returns.max(1);
        let mut regs = Vec::new();
        for i in 0..n {
            let r = self.alloc_register(false);
            if i == 0 {
                let s = self.stringv(value.clone());
                let st = self.set_register(r, s);
                self.add(st, &[r], &[], false, false);
            } else {
                let nil = self.nilv();
                let st = self.set_register(r, nil);
                self.add(st, &[r], &[], false, false);
            }
            regs.push(r);
        }
        Ok(regs)
    }

    fn stringv(&mut self, v: Vec<u8>) -> NodeId {
        self.ast.string(v)
    }

    fn ex_number(&mut self, id: NodeId, num_returns: i32) -> Result<Vec<i64>, Error> {
        let value = match self.ast.kind(id).clone() {
            Kind::Number { value } => value,
            _ => return Err(Error::General("number expected".into())),
        };
        let n = num_returns.max(1);
        let mut regs = Vec::new();
        for i in 0..n {
            let r = self.alloc_register(false);
            if i == 0 {
                match value.clone() {
                    Num::F(f) if f == 0.0 && 1.0 / f < 0.0 => {
                        let z = self.num(0);
                        let st = self.set_register(r, z);
                        self.add(st, &[r], &[], false, false);
                        let v = {
                            let rr = self.reg(r);
                            self.neg(rr)
                        };
                        let st = self.set_register(r, v);
                        self.add(st, &[r], &[r], false, false);
                    }
                    Num::F(f) => {
                        let v = self.numf(f);
                        let st = self.set_register(r, v);
                        self.add(st, &[r], &[], false, false);
                    }
                    Num::Raw(b) => {
                        let v = self.ast.num_raw(b);
                        let st = self.set_register(r, v);
                        self.add(st, &[r], &[], false, false);
                    }
                }
            } else {
                let nil = self.nilv();
                let st = self.set_register(r, nil);
                self.add(st, &[r], &[], false, false);
            }
            regs.push(r);
        }
        Ok(regs)
    }

    fn ex_bool(&mut self, id: NodeId, num_returns: i32) -> Result<Vec<i64>, Error> {
        let value = match self.ast.kind(id).clone() {
            Kind::Bool { value } => value,
            _ => return Err(Error::General("boolean expected".into())),
        };
        let n = num_returns.max(1);
        let mut regs = Vec::new();
        for i in 0..n {
            let r = self.alloc_register(false);
            if i == 0 {
                let v = self.random_cflow_expr(value);
                let st = self.set_register(r, v);
                self.add(st, &[r], &[], false, false);
            } else {
                let nil = self.nilv();
                let st = self.set_register(r, nil);
                self.add(st, &[r], &[], false, false);
            }
            regs.push(r);
        }
        Ok(regs)
    }

    fn random_cflow_expr(&mut self, result: bool) -> NodeId {
        loop {
            let which = self.rng.range(1, 5);
            let l = self.rng.range(1, 1 << 24);
            let r = self.rng.range(1, 1 << 24);
            let b = match which {
                1 => l > r,
                2 => l < r,
                3 => l >= r,
                4 => l <= r,
                _ => l != r,
            };
            if b == result {
                let ln = self.num(l);
                let rn = self.num(r);
                return match which {
                    1 => self.gt(ln, rn),
                    2 => self.lt(ln, rn),
                    3 => self.ge(ln, rn),
                    4 => self.le(ln, rn),
                    _ => self.ne(ln, rn),
                };
            }
        }
    }

    fn ex_nil(&mut self, num_returns: i32) -> Result<Vec<i64>, Error> {
        let n = num_returns.max(1);
        let mut regs = Vec::new();
        for _ in 0..n {
            let r = self.alloc_register(false);
            let nil = self.nilv();
            let st = self.set_register(r, nil);
            self.add(st, &[r], &[], false, false);
            regs.push(r);
        }
        Ok(regs)
    }

    fn ex_var(&mut self, id: NodeId, depth: usize, num_returns: i32) -> Result<Vec<i64>, Error> {
        let n = num_returns.max(1);
        let mut regs = Vec::new();
        if let Kind::Global { name } = self.ast.kind(id).clone() {
            let r = self.alloc_register(false);
            let tmp = self.alloc_register(false);
            let s = self.strv(&name);
            let st = self.set_register(tmp, s);
            self.add(st, &[tmp], &[], false, false);
            let val = {
                let e = self.env();
                let t = self.reg(tmp);
                self.index(e, t)
            };
            let st = self.set_register(r, val);
            self.add(st, &[r], &[tmp], true, false);
            self.free_register(tmp, false);
            regs.push(r);
        } else {
            let (scope, bid) = {
                let nd = self.ast.node(id);
                match (nd.scope, nd.id) {
                    (Some(s), b) => (s, b),
                    _ => return Err(Error::General("variable has no binding".into())),
                }
            };
            if self.scope_fn_depths.get(&scope).copied() == Some(depth) {
                if self.is_upvalue(scope, bid) {
                    let r = self.alloc_register(false);
                    let var_reg = self.get_var_register(scope, bid, Some(depth), None);
                    let val = {
                        let v = self.reg(var_reg);
                        self.get_upvalue_member(v)
                    };
                    let st = self.set_register(r, val);
                    self.add(st, &[r], &[var_reg], true, false);
                    regs.push(r);
                } else {
                    let r = self.get_var_register(scope, bid, Some(depth), None);
                    regs.push(r);
                }
            } else {
                let r = self.alloc_register(false);
                let upval = self.get_upvalue_id(scope, bid)?;
                let val = {
                    let c = self.var(self.v.current_upvalues);
                    let k = self.num(upval);
                    let ix = self.index(c, k);
                    self.get_upvalue_member(ix)
                };
                let st = self.set_register(r, val);
                self.add(st, &[r], &[], true, false);
                regs.push(r);
            }
        }
        for _ in 1..n {
            let r = self.alloc_register(false);
            let nil = self.nilv();
            let st = self.set_register(r, nil);
            self.add(st, &[r], &[], false, false);
            regs.push(r);
        }
        Ok(regs)
    }

    fn ex_call(&mut self, id: NodeId, depth: usize, num_returns: i32) -> Result<Vec<i64>, Error> {
        let (base, args) = match self.ast.kind(id).clone() {
            Kind::Call { base, args } => (base, args),
            _ => return Err(Error::General("call expected".into())),
        };
        let base_reg = self.compile_expression(base, depth, 1)?[0];

        let return_all = num_returns == RETURN_ALL;
        let mut ret_regs = Vec::new();
        if return_all {
            ret_regs.push(self.alloc_register(false));
        } else {
            for _ in 0..num_returns {
                ret_regs.push(self.alloc_register(false));
            }
        }

        let mut regs = Vec::new();
        let mut call_args = Vec::new();
        let last = args.len();
        for (i, e) in args.iter().enumerate() {
            if i + 1 == last && is_multi(self, *e) {
                let reg = self.compile_expression(*e, depth, RETURN_ALL)?[0];
                let u = self.unpack_p();
                let r = self.reg(reg);
                call_args.push(self.callx(u, vec![r]));
                regs.push(reg);
            } else {
                let reg = self.compile_expression(*e, depth, 1)?[0];
                let r = self.reg(reg);
                call_args.push(r);
                regs.push(reg);
            }
        }

        let mut reads = vec![base_reg];
        reads.extend(regs.iter().copied());

        if return_all {
            let call = self.function_call(base_reg, call_args);
            let packed = self.pack(vec![call]);
            let st = self.set_register(ret_regs[0], packed);
            self.add(st, &[ret_regs[0]], &reads, true, false);
        } else if num_returns > 1 {
            let tmp = self.alloc_register(false);
            let call = self.function_call(base_reg, call_args);
            let entry = self.tentry(call);
            let tbl = self.table(vec![entry]);
            let st = self.set_register(tmp, tbl);
            self.add(st, &[tmp], &reads, true, false);
            for (i, reg) in ret_regs.iter().enumerate() {
                let val = {
                    let t = self.reg(tmp);
                    let k = self.num((i + 1) as i64);
                    self.index(t, k)
                };
                let st = self.set_register(*reg, val);
                self.add(st, &[*reg], &[tmp], false, false);
            }
            self.free_register(tmp, false);
        } else {
            let call = self.function_call(base_reg, call_args);
            let st = self.set_register(ret_regs[0], call);
            self.add(st, &[ret_regs[0]], &reads, true, false);
        }

        self.free_register(base_reg, false);
        for r in regs {
            self.free_register(r, false);
        }
        Ok(ret_regs)
    }

    fn ex_pass_self_call(
        &mut self,
        id: NodeId,
        depth: usize,
        num_returns: i32,
    ) -> Result<Vec<i64>, Error> {
        let (base, name, args) = match self.ast.kind(id).clone() {
            Kind::PassSelfCall { base, name, args } => (base, name, args),
            _ => return Err(Error::General("pass self call expected".into())),
        };
        let base_reg = self.compile_expression(base, depth, 1)?[0];
        let return_all = num_returns == RETURN_ALL;
        let mut ret_regs = Vec::new();
        if return_all {
            ret_regs.push(self.alloc_register(false));
        } else {
            for _ in 0..num_returns {
                ret_regs.push(self.alloc_register(false));
            }
        }

        let mut call_args = vec![self.reg(base_reg)];
        let mut regs = vec![base_reg];
        let last = args.len();
        for (i, e) in args.iter().enumerate() {
            if i + 1 == last && is_multi(self, *e) {
                let reg = self.compile_expression(*e, depth, RETURN_ALL)?[0];
                let u = self.unpack_p();
                let r = self.reg(reg);
                call_args.push(self.callx(u, vec![r]));
                regs.push(reg);
            } else {
                let reg = self.compile_expression(*e, depth, 1)?[0];
                let r = self.reg(reg);
                call_args.push(r);
                regs.push(reg);
            }
        }

        if return_all || num_returns > 1 {
            let tmp = self.alloc_register(false);
            let s = self.strv(&name);
            let st = self.set_register(tmp, s);
            self.add(st, &[tmp], &[], false, false);
            let idx = {
                let b = self.reg(base_reg);
                let t = self.reg(tmp);
                self.index(b, t)
            };
            let st = self.set_register(tmp, idx);
            self.add(st, &[tmp], &[base_reg, tmp], true, false);

            let mut reads = vec![tmp];
            reads.extend(regs.iter().copied());

            if return_all {
                let call = self.function_call(tmp, call_args);
                let packed = self.pack(vec![call]);
                let st = self.set_register(ret_regs[0], packed);
                self.add(st, &[ret_regs[0]], &reads, true, false);
            } else {
                let call = self.function_call(tmp, call_args);
                let entry = self.tentry(call);
                let tbl = self.table(vec![entry]);
                let st = self.set_register(tmp, tbl);
                self.add(st, &[tmp], &reads, true, false);
                for (i, reg) in ret_regs.iter().enumerate() {
                    let val = {
                        let t = self.reg(tmp);
                        let k = self.num((i + 1) as i64);
                        self.index(t, k)
                    };
                    let st = self.set_register(*reg, val);
                    self.add(st, &[*reg], &[tmp], false, false);
                }
            }
            self.free_register(tmp, false);
        } else {
            let tmp = if ret_regs.is_empty() {
                self.alloc_register(false)
            } else {
                ret_regs[0]
            };
            let s = self.strv(&name);
            let st = self.set_register(tmp, s);
            self.add(st, &[tmp], &[], false, false);
            let idx = {
                let b = self.reg(base_reg);
                let t = self.reg(tmp);
                self.index(b, t)
            };
            let st = self.set_register(tmp, idx);
            self.add(st, &[tmp], &[base_reg, tmp], true, false);
            let call = self.function_call(tmp, call_args);
            let st = self.set_register(ret_regs[0], call);
            let mut call_reads = vec![base_reg];
            call_reads.extend(regs.iter().copied());
            self.add(st, &[ret_regs[0]], &call_reads, true, false);
        }

        for r in regs {
            self.free_register(r, false);
        }
        Ok(ret_regs)
    }

    fn ex_index(&mut self, id: NodeId, depth: usize, num_returns: i32) -> Result<Vec<i64>, Error> {
        let (base, index) = match self.ast.kind(id).clone() {
            Kind::Index { base, index, .. } => (base, index),
            _ => return Err(Error::General("index expected".into())),
        };
        let n = num_returns.max(1);
        let mut regs = Vec::new();
        for i in 0..n {
            let r = self.alloc_register(false);
            if i == 0 {
                let base_reg = self.compile_expression(base, depth, 1)?[0];
                let index_reg = self.compile_expression(index, depth, 1)?[0];
                let v = {
                    let b = self.reg(base_reg);
                    let x = self.reg(index_reg);
                    self.index(b, x)
                };
                let st = self.set_register(r, v);
                self.add(st, &[r], &[base_reg, index_reg], true, false);
                self.free_register(base_reg, false);
                self.free_register(index_reg, false);
            } else {
                let nil = self.nilv();
                let st = self.set_register(r, nil);
                self.add(st, &[r], &[], false, false);
            }
            regs.push(r);
        }
        Ok(regs)
    }

    // 0 = not, 1 = negate, 2 = len
    fn ex_unary(
        &mut self,
        id: NodeId,
        depth: usize,
        num_returns: i32,
        which: u8,
    ) -> Result<Vec<i64>, Error> {
        let rhs = match self.ast.kind(id).clone() {
            Kind::Not { rhs } | Kind::Negate { rhs } | Kind::Len { rhs } => rhs,
            _ => return Err(Error::General("unary expected".into())),
        };
        let n = num_returns.max(1);
        let mut regs = Vec::new();
        for i in 0..n {
            let r = self.alloc_register(false);
            if i == 0 {
                let rhs_reg = self.compile_expression(rhs, depth, 1)?[0];
                let v = {
                    let x = self.reg(rhs_reg);
                    match which {
                        0 => self.not_(x),
                        1 => self.neg(x),
                        _ => self.len_(x),
                    }
                };
                let uses = which != 0;
                let st = self.set_register(r, v);
                self.add(st, &[r], &[rhs_reg], uses, false);
                self.free_register(rhs_reg, false);
            } else {
                let nil = self.nilv();
                let st = self.set_register(r, nil);
                self.add(st, &[r], &[], false, false);
            }
            regs.push(r);
        }
        Ok(regs)
    }

    fn ex_binary(&mut self, id: NodeId, depth: usize, num_returns: i32) -> Result<Vec<i64>, Error> {
        let (lhs, rhs) = match self.ast.kind(id).clone() {
            Kind::Lt { lhs, rhs }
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
            | Kind::Pow { lhs, rhs } => (lhs, rhs),
            _ => return Err(Error::General("binary expected".into())),
        };
        let n = num_returns.max(1);
        let mut regs = Vec::new();
        for i in 0..n {
            let r = self.alloc_register(false);
            if i == 0 {
                let lhs_reg = self.compile_expression(lhs, depth, 1)?[0];
                let rhs_reg = self.compile_expression(rhs, depth, 1)?[0];
                let v = {
                    let a = self.reg(lhs_reg);
                    let b = self.reg(rhs_reg);
                    match self.ast.kind(id).clone() {
                        Kind::Lt { .. } => self.lt(a, b),
                        Kind::Gt { .. } => self.gt(a, b),
                        Kind::Le { .. } => self.le(a, b),
                        Kind::Ge { .. } => self.ge(a, b),
                        Kind::Ne { .. } => self.ne(a, b),
                        Kind::Eq { .. } => self.eq(a, b),
                        Kind::Concat { .. } => self.ast.add(Kind::Concat { lhs: a, rhs: b }),
                        Kind::Add { .. } => self.add_(a, b),
                        Kind::Sub { .. } => self.sub_(a, b),
                        Kind::Mul { .. } => self.ast.add(Kind::Mul { lhs: a, rhs: b }),
                        Kind::Div { .. } => self.ast.add(Kind::Div { lhs: a, rhs: b }),
                        Kind::IDiv { .. } => self.ast.add(Kind::IDiv { lhs: a, rhs: b }),
                        Kind::Mod { .. } => self.ast.add(Kind::Mod { lhs: a, rhs: b }),
                        _ => self.ast.add(Kind::Pow { lhs: a, rhs: b }),
                    }
                };
                let st = self.set_register(r, v);
                self.add(st, &[r], &[lhs_reg, rhs_reg], true, false);
                self.free_register(rhs_reg, false);
                self.free_register(lhs_reg, false);
            } else {
                let nil = self.nilv();
                let st = self.set_register(r, nil);
                self.add(st, &[r], &[], false, false);
            }
            regs.push(r);
        }
        Ok(regs)
    }

    fn ex_logical(
        &mut self,
        id: NodeId,
        depth: usize,
        num_returns: i32,
        is_and: bool,
    ) -> Result<Vec<i64>, Error> {
        let (lhs, rhs) = match self.ast.kind(id).clone() {
            Kind::And { lhs, rhs } | Kind::Or { lhs, rhs } => (lhs, rhs),
            _ => return Err(Error::General("logical operation expected".into())),
        };
        let pos_state = self.registers.get(&POS_REGISTER).copied();
        self.registers.insert(POS_REGISTER, RegState::Var);

        let n = num_returns.max(1);
        let mut regs = Vec::new();
        for i in 0..n {
            let r = self.alloc_register(false);
            if i != 0 {
                let nil = self.nilv();
                let st = self.set_register(r, nil);
                self.add(st, &[r], &[], false, false);
            }
            regs.push(r);
        }
        let res = regs[0];
        let mut tmp = None;
        if pos_state.is_some() {
            let t = self.alloc_register(false);
            if let Some(st) = self.copy_registers(&[t], &[POS_REGISTER]) {
                self.add(st, &[t], &[POS_REGISTER], false, false);
            }
            tmp = Some(t);
        }

        let lhs_reg = self.compile_expression(lhs, depth, 1)?[0];
        if self.ast.node(rhs).is_const {
            let rhs_reg = self.compile_expression(rhs, depth, 1)?[0];
            let v = {
                let a = self.reg(lhs_reg);
                let b = self.reg(rhs_reg);
                if is_and {
                    self.and_(a, b)
                } else {
                    self.or_(a, b)
                }
            };
            let st = self.set_register(res, v);
            self.add(st, &[res], &[lhs_reg, rhs_reg], false, false);
            if let Some(t) = tmp {
                self.free_register(t, false);
            }
            self.free_register(lhs_reg, false);
            self.free_register(rhs_reg, false);
            return Ok(regs);
        }

        let block1 = self.create_block();
        let block2 = self.create_block();
        if let Some(st) = self.copy_registers(&[res], &[lhs_reg]) {
            self.add(st, &[res], &[lhs_reg], false, false);
        }
        let v = {
            let a = self.reg(lhs_reg);
            let b1 = self.num(block1);
            let b2 = self.num(block2);
            if is_and {
                let and = self.and_(a, b1);
                self.or_(and, b2)
            } else {
                let and = self.and_(a, b2);
                self.or_(and, b1)
            }
        };
        let st = self.set_register(POS_REGISTER, v);
        self.add(st, &[POS_REGISTER], &[lhs_reg], false, false);
        self.free_register(lhs_reg, false);

        self.set_active_block(block1);
        let rhs_reg = self.compile_expression(rhs, depth, 1)?[0];
        if let Some(st) = self.copy_registers(&[res], &[rhs_reg]) {
            self.add(st, &[res], &[rhs_reg], false, false);
        }
        self.free_register(rhs_reg, false);
        let b = self.num(block2);
        let st = self.set_register(POS_REGISTER, b);
        self.add(st, &[POS_REGISTER], &[], false, false);

        match pos_state {
            Some(s) => {
                self.registers.insert(POS_REGISTER, s);
            }
            None => {
                self.registers.remove(&POS_REGISTER);
            }
        }
        self.set_active_block(block2);
        if let Some(t) = tmp {
            if let Some(st) = self.copy_registers(&[POS_REGISTER], &[t]) {
                self.add(st, &[POS_REGISTER], &[t], false, false);
            }
            self.free_register(t, false);
        }
        Ok(regs)
    }

    fn ex_table(&mut self, id: NodeId, depth: usize, num_returns: i32) -> Result<Vec<i64>, Error> {
        let entries = match self.ast.kind(id).clone() {
            Kind::Table { entries } => entries,
            _ => return Err(Error::General("table expected".into())),
        };
        let n = num_returns.max(1);
        let mut regs = Vec::new();
        for i in 0..n {
            let r = self.alloc_register(false);
            if i == 0 {
                let mut out = Vec::new();
                let mut entry_regs = Vec::new();
                let last = entries.len();
                for (j, e) in entries.iter().enumerate() {
                    match self.ast.kind(*e).clone() {
                        Kind::TableEntry { value } => {
                            if j + 1 == last && is_multi(self, value) {
                                let reg = self.compile_expression(value, depth, RETURN_ALL)?[0];
                                let u = self.unpack_p();
                                let rr = self.reg(reg);
                                let call = self.callx(u, vec![rr]);
                                let te = self.tentry(call);
                                out.push(te);
                                entry_regs.push(reg);
                            } else {
                                let reg = self.compile_expression(value, depth, 1)?[0];
                                let rr = self.reg(reg);
                                let te = self.tentry(rr);
                                out.push(te);
                                entry_regs.push(reg);
                            }
                        }
                        Kind::KeyedEntry { key, value } => {
                            let key_reg = self.compile_expression(key, depth, 1)?[0];
                            let val_reg = self.compile_expression(value, depth, 1)?[0];
                            let ke = {
                                let k = self.reg(key_reg);
                                let v = self.reg(val_reg);
                                self.kentry(k, v)
                            };
                            out.push(ke);
                            entry_regs.push(val_reg);
                            entry_regs.push(key_reg);
                        }
                        _ => {}
                    }
                }
                let tbl = self.table(out);
                let st = self.set_register(r, tbl);
                self.add(st, &[r], &entry_regs, false, false);
                for reg in entry_regs {
                    self.free_register(reg, false);
                }
            } else {
                let nil = self.nilv();
                let st = self.set_register(r, nil);
                self.add(st, &[r], &[], false, false);
            }
            regs.push(r);
        }
        Ok(regs)
    }

    fn ex_func(&mut self, id: NodeId, depth: usize, num_returns: i32) -> Result<Vec<i64>, Error> {
        let n = num_returns.max(1);
        let mut regs = Vec::new();
        for i in 0..n {
            if i == 0 {
                let r = self.compile_function(id, depth)?;
                regs.push(r);
            } else {
                let r = self.alloc_register(false);
                let nil = self.nilv();
                let st = self.set_register(r, nil);
                self.add(st, &[r], &[], false, false);
                regs.push(r);
            }
        }
        Ok(regs)
    }

    fn ex_vararg(&mut self, num_returns: i32) -> Result<Vec<i64>, Error> {
        let vr = self
            .vararg_reg
            .ok_or_else(|| Error::General("vararg outside a vararg function".into()))?;
        if num_returns == RETURN_ALL {
            return Ok(vec![vr]);
        }
        let mut regs = Vec::new();
        for i in 0..num_returns.max(1) {
            let r = self.alloc_register(false);
            let v = {
                let a = self.reg(vr);
                let k = self.num((i + 1) as i64);
                self.index(a, k)
            };
            let st = self.set_register(r, v);
            self.add(st, &[r], &[vr], false, false);
            regs.push(r);
        }
        Ok(regs)
    }

    fn ex_if_else(
        &mut self,
        id: NodeId,
        depth: usize,
        num_returns: i32,
    ) -> Result<Vec<i64>, Error> {
        let (cond, true_v, elseifs, false_v) = match self.ast.kind(id).clone() {
            Kind::IfElse {
                cond,
                true_v,
                elseifs,
                false_v,
            } => (cond, true_v, elseifs, false_v),
            _ => return Err(Error::General("if else expression expected".into())),
        };
        let pos_state = self.registers.get(&POS_REGISTER).copied();
        self.registers.insert(POS_REGISTER, RegState::Var);

        let n = num_returns.max(1);
        let mut regs = Vec::new();
        for i in 0..n {
            let r = self.alloc_register(false);
            if i != 0 {
                let nil = self.nilv();
                let st = self.set_register(r, nil);
                self.add(st, &[r], &[], false, false);
            }
            regs.push(r);
        }
        let res = regs[0];
        let mut tmp = None;
        if pos_state.is_some() {
            let t = self.alloc_register(false);
            if let Some(st) = self.copy_registers(&[t], &[POS_REGISTER]) {
                self.add(st, &[t], &[POS_REGISTER], false, false);
            }
            tmp = Some(t);
        }

        let condition_reg = self.compile_expression(cond, depth, 1)?[0];

        let final_block = self.create_block();
        let mut next_block = self.create_block();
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
        let true_reg = self.compile_expression(true_v, depth, 1)?[0];
        if let Some(st) = self.copy_registers(&[res], &[true_reg]) {
            self.add(st, &[res], &[true_reg], false, false);
        }
        let b = self.num(final_block);
        let st = self.set_register(POS_REGISTER, b);
        self.add(st, &[POS_REGISTER], &[], false, false);

        for eif in elseifs.iter() {
            self.set_active_block(next_block);
            let c = self.compile_expression(eif.cond, depth, 1)?[0];
            let elif_block = self.create_block();
            next_block = self.create_block();
            let v = {
                let c = self.reg(c);
                let ib = self.num(elif_block);
                let nb = self.num(next_block);
                let and = self.and_(c, ib);
                self.or_(and, nb)
            };
            let st = self.set_register(POS_REGISTER, v);
            self.add(st, &[POS_REGISTER], &[c], false, false);
            self.set_active_block(elif_block);
            let value_reg = self.compile_expression(eif.value, depth, 1)?[0];
            if let Some(st) = self.copy_registers(&[res], &[value_reg]) {
                self.add(st, &[res], &[value_reg], false, false);
            }
            let b = self.num(final_block);
            let st = self.set_register(POS_REGISTER, b);
            self.add(st, &[POS_REGISTER], &[], false, false);
        }

        self.set_active_block(next_block);
        let false_reg = self.compile_expression(false_v, depth, 1)?[0];
        if let Some(st) = self.copy_registers(&[res], &[false_reg]) {
            self.add(st, &[res], &[false_reg], false, false);
        }
        let b = self.num(final_block);
        let st = self.set_register(POS_REGISTER, b);
        self.add(st, &[POS_REGISTER], &[], false, false);

        match pos_state {
            Some(s) => {
                self.registers.insert(POS_REGISTER, s);
            }
            None => {
                self.registers.remove(&POS_REGISTER);
            }
        }
        self.set_active_block(final_block);
        if let Some(t) = tmp {
            if let Some(st) = self.copy_registers(&[POS_REGISTER], &[t]) {
                self.add(st, &[POS_REGISTER], &[t], false, false);
            }
            self.free_register(t, false);
        }
        Ok(regs)
    }
}
