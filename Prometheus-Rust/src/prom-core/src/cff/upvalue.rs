// upvalue cell allocation, proxy objects and gc helpers

use crate::ast::{Kind, NodeId};

use super::compiler::Compiler;

impl<'a> Compiler<'a> {
    pub fn create_upvalues_gc_func(&mut self) -> NodeId {
        let self_var = self.ast.fresh_sym();
        let iterator_var = self.ast.fresh_sym();
        let value_var = self.ast.fresh_sym();

        let one = self.num(1);
        let one2 = self.num(1);
        let self_idx = {
            let s = self.var(self_var);
            self.index(s, one2)
        };
        let decl = self.local_decl(vec![iterator_var, value_var], vec![one, self_idx]);

        // refcounts[value] = refcounts[value] - 1; iterator = iterator + 1
        let rc1 = {
            let tbl = self.var(self.v.upvalues_refcounts);
            let v = self.var(value_var);
            self.index(tbl, v)
        };
        let sub = {
            let one = self.num(1);
            self.sub_(rc1, one)
        };
        let it1 = self.var(iterator_var);
        let mut add_args = vec![it1, self.num(1)];
        self.rng.shuffle(&mut add_args);
        let add = self.add_(add_args[0], add_args[1]);
        let rc_target = {
            let tbl = self.var(self.v.upvalues_refcounts);
            let v = self.var(value_var);
            self.ast.add(Kind::AssignIndex {
                base: tbl,
                index: v,
                dot: true,
            })
        };
        let it_target = self.ast.add(Kind::AssignVar { sym: iterator_var });
        let assign = self.assign(vec![rc_target, it_target], vec![sub, add]);

        let mut eq_args = vec![
            {
                let tbl = self.var(self.v.upvalues_refcounts);
                let v = self.var(value_var);
                self.index(tbl, v)
            },
            self.num(0),
        ];
        self.rng.shuffle(&mut eq_args);
        let cond = self.eq(eq_args[0], eq_args[1]);
        let clear = {
            let rc_t = {
                let tbl = self.var(self.v.upvalues_refcounts);
                let v = self.var(value_var);
                self.ast.add(Kind::AssignIndex {
                    base: tbl,
                    index: v,
                    dot: true,
                })
            };
            let uv_t = {
                let tbl = self.var(self.v.upvalues_table);
                let v = self.var(value_var);
                self.ast.add(Kind::AssignIndex {
                    base: tbl,
                    index: v,
                    dot: true,
                })
            };
            let n1 = self.nilv();
            let n2 = self.nilv();
            self.assign(vec![rc_t, uv_t], vec![n1, n2])
        };
        let clear_block = self.block(vec![clear]);
        let ifn = self.if_stmt(cond, clear_block, Vec::new(), None);

        let next = {
            let s = self.var(self_var);
            let it = self.var(iterator_var);
            let e = self.index(s, it);
            let t = self.ast.add(Kind::AssignVar { sym: value_var });
            self.assign(vec![t], vec![e])
        };

        let vcond = self.var(value_var);
        let while_body = self.block(vec![assign, ifn, next]);
        let while_stmt = self.while_stmt(while_body, vcond);
        let body = self.block(vec![decl, while_stmt]);
        {
            let pv = self.var(self_var);
            self.func(vec![pv], body)
        }
    }

    pub fn create_free_upvalue_func(&mut self) -> NodeId {
        let arg_var = self.ast.fresh_sym();

        let target = {
            let tbl = self.var(self.v.upvalues_refcounts);
            let a = self.var(arg_var);
            self.ast.add(Kind::AssignIndex {
                base: tbl,
                index: a,
                dot: true,
            })
        };
        let value = {
            let tbl = self.var(self.v.upvalues_refcounts);
            let a = self.var(arg_var);
            let idx = self.index(tbl, a);
            let one = self.num(1);
            self.sub_(idx, one)
        };
        let assign = self.assign(vec![target], vec![value]);

        let mut eq_args = vec![
            {
                let tbl = self.var(self.v.upvalues_refcounts);
                let a = self.var(arg_var);
                self.index(tbl, a)
            },
            self.num(0),
        ];
        self.rng.shuffle(&mut eq_args);
        let cond = self.eq(eq_args[0], eq_args[1]);
        let clear = {
            let rc_t = {
                let tbl = self.var(self.v.upvalues_refcounts);
                let a = self.var(arg_var);
                self.ast.add(Kind::AssignIndex {
                    base: tbl,
                    index: a,
                    dot: true,
                })
            };
            let uv_t = {
                let tbl = self.var(self.v.upvalues_table);
                let a = self.var(arg_var);
                self.ast.add(Kind::AssignIndex {
                    base: tbl,
                    index: a,
                    dot: true,
                })
            };
            let n1 = self.nilv();
            let n2 = self.nilv();
            self.assign(vec![rc_t, uv_t], vec![n1, n2])
        };
        let clear_block = self.block(vec![clear]);
        let ifn = self.if_stmt(cond, clear_block, Vec::new(), None);
        let body = self.block(vec![assign, ifn]);
        {
            let pv = self.var(arg_var);
            self.func(vec![pv], body)
        }
    }

    pub fn create_upvalues_proxy_func(&mut self) -> NodeId {
        let entries_var = self.ast.fresh_sym();
        let proxy_var = self.ast.fresh_sym();
        let metatable_var = self.ast.fresh_sym();
        let for_arg = self.ast.fresh_sym();

        // refcounts[entries[i]] = refcounts[entries[i]] + 1
        let for_body = {
            let entries = self.var(entries_var);
            let fa = self.var(for_arg);
            let idx = self.index(entries, fa);
            let target = {
                let tbl = self.var(self.v.upvalues_refcounts);
                self.ast.add(Kind::AssignIndex {
                    base: tbl,
                    index: idx,
                    dot: true,
                })
            };
            let value = {
                let tbl = self.var(self.v.upvalues_refcounts);
                let entries2 = self.var(entries_var);
                let fa2 = self.var(for_arg);
                let idx2 = self.index(entries2, fa2);
                let cur = self.index(tbl, idx2);
                let mut add_args = vec![cur, self.num(1)];
                self.rng.shuffle(&mut add_args);
                self.add_(add_args[0], add_args[1])
            };
            let st = self.assign(vec![target], vec![value]);
            self.block(vec![st])
        };
        let for_init = self.num(1);
        let for_fin = {
            let e = self.var(entries_var);
            self.len_(e)
        };
        let for_inc = self.num(1);
        let for_stmt = self.ast.add(Kind::For {
            sym: for_arg,
            init: for_init,
            fin: for_fin,
            inc: for_inc,
            body: for_body,
            id: 0,
        });

        let cond = self.var(self.v.newproxy);
        let then_block = {
            let true_arg = self.boolv(true);
            let np = self.var(self.v.newproxy);
            let newproxy_call = self.callx(np, vec![true_arg]);
            let pdecl = self.local_decl(vec![proxy_var], vec![newproxy_call]);

            let gmt = self.var(self.v.getmetatable);
            let pvv = self.var(proxy_var);
            let gmt_call = self.callx(gmt, vec![pvv]);
            let mdecl = self.local_decl(vec![metatable_var], vec![gmt_call]);

            let i1 = {
                let mt = self.var(metatable_var);
                let key = self.strv("__index");
                self.ast.add(Kind::AssignIndex {
                    base: mt,
                    index: key,
                    dot: true,
                })
            };
            let i2 = {
                let mt = self.var(metatable_var);
                let key = self.strv("__gc");
                self.ast.add(Kind::AssignIndex {
                    base: mt,
                    index: key,
                    dot: true,
                })
            };
            let i3 = {
                let mt = self.var(metatable_var);
                let key = self.strv("__len");
                self.ast.add(Kind::AssignIndex {
                    base: mt,
                    index: key,
                    dot: true,
                })
            };
            let entries = self.var(entries_var);
            let gc = self.var(self.v.upvalues_gc_func);
            let len_fn = {
                let num = self.num(self.upvals_proxy_len_return);
                let r = self.ret(vec![num]);
                let b = self.block(vec![r]);
                let empty = Vec::new();
                self.func(empty, b)
            };
            let set = self.assign(vec![i1, i2, i3], vec![entries, gc, len_fn]);
            let pvr = self.var(proxy_var);
            let ret = self.ret(vec![pvr]);
            self.block(vec![pdecl, mdecl, set, ret])
        };

        let else_block = {
            let empty_tbl = self.table(Vec::new());
            let gc = self.var(self.v.upvalues_gc_func);
            let gc_key = self.strv("__gc");
            let gc_entry = self.kentry(gc_key, gc);
            let entries = self.var(entries_var);
            let idx_key = self.strv("__index");
            let idx_entry = self.kentry(idx_key, entries);
            let len_fn = {
                let num = self.num(self.upvals_proxy_len_return);
                let r = self.ret(vec![num]);
                let b = self.block(vec![r]);
                let empty = Vec::new();
                self.func(empty, b)
            };
            let len_key = self.strv("__len");
            let len_entry = self.kentry(len_key, len_fn);
            let meta = self.table(vec![gc_entry, idx_entry, len_entry]);
            let sm = self.var(self.v.setmetatable);
            let call = self.callx(sm, vec![empty_tbl, meta]);
            let r = self.ret(vec![call]);
            self.block(vec![r])
        };

        let ifn = self.if_stmt(cond, then_block, Vec::new(), Some(else_block));
        let body = self.block(vec![for_stmt, ifn]);
        {
            let pv = self.var(entries_var);
            self.func(vec![pv], body)
        }
    }

    pub fn create_alloc_upval_function(&mut self) -> NodeId {
        let target = self.ast.add(Kind::AssignVar {
            sym: self.v.current_upval_id,
        });
        let value = {
            let cur = self.var(self.v.current_upval_id);
            let mut add_args = vec![cur, self.num(1)];
            self.rng.shuffle(&mut add_args);
            self.add_(add_args[0], add_args[1])
        };
        let assign = self.assign(vec![target], vec![value]);

        let rc_target = {
            let tbl = self.var(self.v.upvalues_refcounts);
            let cur = self.var(self.v.current_upval_id);
            self.ast.add(Kind::AssignIndex {
                base: tbl,
                index: cur,
                dot: true,
            })
        };
        let one = self.num(1);
        let set_rc = self.assign(vec![rc_target], vec![one]);

        let cu = self.var(self.v.current_upval_id);
        let ret = self.ret(vec![cu]);
        let body = self.block(vec![assign, set_rc, ret]);
        let empty = Vec::new();
        self.func(empty, body)
    }
}
