// register allocation and the small expression builders around registers

use crate::ast::{CompoundOp, Kind, NodeId, ScopeId, SymId};

use super::compiler::{Compiler, RegState, POS_REGISTER, RETURN_REGISTER};
use super::constants::{MAX_REGS, MAX_REGS_MUL};

impl<'a> Compiler<'a> {
    pub fn free_register(&mut self, id: i64, force: bool) {
        if force || !self.is_var_register(id) {
            if id != POS_REGISTER && id != RETURN_REGISTER {
                let nil = self.ast.nil();
                let st = self.set_register(id, nil);
                self.add(st, &[id], &[], false, true);
            }
            self.used_registers -= 1;
            self.registers.remove(&id);
        }
    }

    pub fn is_var_register(&self, id: i64) -> bool {
        self.registers.get(&id) == Some(&RegState::Var)
    }

    pub fn alloc_register(&mut self, is_var: bool) -> i64 {
        self.used_registers += 1;

        let mut id = 0i64;
        if self.used_registers < MAX_REGS * MAX_REGS_MUL {
            loop {
                id = self.rng.range(1, MAX_REGS - 1);
                if !self.registers.contains_key(&id) {
                    break;
                }
            }
        } else {
            loop {
                id += 1;
                if !self.registers.contains_key(&id) {
                    break;
                }
            }
        }

        if id > self.max_used_register {
            self.max_used_register = id;
        }
        self.registers.insert(
            id,
            if is_var {
                RegState::Var
            } else {
                RegState::Temp
            },
        );
        id
    }

    pub fn is_upvalue(&self, scope: ScopeId, id: u32) -> bool {
        self.upval_vars.contains(&(scope, id))
    }

    pub fn make_upvalue(&mut self, scope: ScopeId, id: u32) {
        self.upval_vars.insert((scope, id));
    }

    pub fn get_var_register(
        &mut self,
        scope: ScopeId,
        id: u32,
        depth: Option<usize>,
        potential: Option<i64>,
    ) -> i64 {
        if let std::collections::hash_map::Entry::Vacant(e) = self.registers_for_var.entry(scope) {
            e.insert(Default::default());
            if let Some(d) = depth {
                self.scope_fn_depths.insert(scope, d);
            }
        }
        if let Some(r) = self
            .registers_for_var
            .get(&scope)
            .and_then(|m| m.get(&id))
            .copied()
        {
            return r;
        }
        let reg = match potential {
            Some(pid)
                if pid != POS_REGISTER
                    && pid != RETURN_REGISTER
                    && self.registers.get(&pid) != Some(&RegState::Var) =>
            {
                self.registers.insert(pid, RegState::Var);
                pid
            }
            _ => self.alloc_register(true),
        };
        self.registers_for_var
            .get_mut(&scope)
            .expect("scope entry")
            .insert(id, reg);
        reg
    }

    pub fn get_register_var_id(&mut self, id: i64) -> SymId {
        if let Some(s) = self.register_vars.get(&id) {
            return *s;
        }
        let s = self.ast.fresh_sym();
        self.register_vars.insert(id, s);
        s
    }

    pub fn reg(&mut self, id: i64) -> NodeId {
        if id == POS_REGISTER {
            return self.pos();
        }
        if id == RETURN_REGISTER {
            return self.get_return();
        }
        if id < MAX_REGS {
            let vid = self.get_register_var_id(id);
            return self.var(vid);
        }
        let vid = self.get_register_var_id(MAX_REGS);
        let base = self.var(vid);
        let key = self.num((id - MAX_REGS) + 1);
        self.index(base, key)
    }

    pub fn register_list(&mut self, ids: &[i64]) -> Vec<NodeId> {
        ids.iter().map(|id| self.reg(*id)).collect()
    }

    pub fn reg_assign(&mut self, id: i64) -> NodeId {
        if id == POS_REGISTER {
            return self.pos_assignment();
        }
        if id == RETURN_REGISTER {
            return self.return_assignment();
        }
        if id < MAX_REGS {
            let vid = self.get_register_var_id(id);
            return self.ast.add(Kind::AssignVar { sym: vid });
        }
        let vid = self.get_register_var_id(MAX_REGS);
        let base = self.var(vid);
        let key = self.num((id - MAX_REGS) + 1);
        self.ast.add(Kind::AssignIndex {
            base,
            index: key,
            dot: true,
        })
    }

    pub fn set_register(&mut self, id: i64, val: NodeId) -> NodeId {
        let t = self.reg_assign(id);
        self.assign(vec![t], vec![val])
    }

    pub fn set_register_op(&mut self, id: i64, val: NodeId, op: CompoundOp) -> NodeId {
        let t = self.reg_assign(id);
        self.ast.add(Kind::Compound {
            op,
            lhs: t,
            rhs: val,
        })
    }

    pub fn set_registers(&mut self, ids: &[i64], vals: Vec<NodeId>) -> NodeId {
        let lhs = ids.iter().map(|id| self.reg_assign(*id)).collect();
        self.assign(lhs, vals)
    }

    pub fn copy_registers(&mut self, to: &[i64], from: &[i64]) -> Option<NodeId> {
        let mut lhs = Vec::new();
        let mut rhs = Vec::new();
        for (i, id) in to.iter().enumerate() {
            let fid = from[i];
            if fid != *id {
                lhs.push(self.reg_assign(*id));
                rhs.push(self.reg(fid));
            }
        }
        if !lhs.is_empty() && !rhs.is_empty() {
            Some(self.assign(lhs, rhs))
        } else {
            None
        }
    }

    pub fn reset_registers(&mut self) {
        self.registers.clear();
    }

    pub fn pos(&mut self) -> NodeId {
        self.var(self.v.pos)
    }

    pub fn pos_assignment(&mut self) -> NodeId {
        self.ast.add(Kind::AssignVar { sym: self.v.pos })
    }

    pub fn args(&mut self) -> NodeId {
        self.var(self.v.args)
    }

    pub fn unpack_p(&mut self) -> NodeId {
        self.var(self.v.unpack_packed)
    }

    pub fn pack(&mut self, values: Vec<NodeId>) -> NodeId {
        let base = self.var(self.v.pack);
        self.callx(base, values)
    }

    pub fn env(&mut self) -> NodeId {
        self.var(self.v.current_env)
    }

    pub fn function_call(&mut self, reg: i64, args: Vec<NodeId>) -> NodeId {
        let mut call_args = vec![self.reg(reg), self.env()];
        call_args.extend(args);
        let base = self.var(self.v.call_function);
        self.callx(base, call_args)
    }

    pub fn jmp(&mut self, to: NodeId) -> NodeId {
        let t = self.pos_assignment();
        self.assign(vec![t], vec![to])
    }

    pub fn set_pos(&mut self, val: Option<i64>) -> NodeId {
        let t = self.pos_assignment();
        let v = match val {
            Some(n) => self.num(n),
            None => self.ast.nil(),
        };
        self.assign(vec![t], vec![v])
    }

    pub fn set_return(&mut self, val: NodeId) -> NodeId {
        let t = self.return_assignment();
        self.assign(vec![t], vec![val])
    }

    pub fn get_return(&mut self) -> NodeId {
        self.var(self.v.return_var)
    }

    pub fn return_assignment(&mut self) -> NodeId {
        self.ast.add(Kind::AssignVar {
            sym: self.v.return_var,
        })
    }

    pub fn set_upvalue_member(
        &mut self,
        id_expr: NodeId,
        val_expr: NodeId,
        op: Option<CompoundOp>,
    ) -> NodeId {
        let tbl = self.var(self.v.upvalues_table);
        let target = self.ast.add(Kind::AssignIndex {
            base: tbl,
            index: id_expr,
            dot: true,
        });
        match op {
            Some(op) => self.ast.add(Kind::Compound {
                op,
                lhs: target,
                rhs: val_expr,
            }),
            None => self.assign(vec![target], vec![val_expr]),
        }
    }

    pub fn get_upvalue_member(&mut self, id_expr: NodeId) -> NodeId {
        let tbl = self.var(self.v.upvalues_table);
        self.index(tbl, id_expr)
    }
}
