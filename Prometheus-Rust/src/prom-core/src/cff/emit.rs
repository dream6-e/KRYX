// the container function body: dispatch while loop plus block emission

use crate::ast::{Kind, NodeId, Num, SymId};
use crate::Error;

use super::compiler::Compiler;
use super::constants::MAX_REGS;

impl<'a> Compiler<'a> {
    pub fn emit_container_func_body(&mut self) -> Result<NodeId, Error> {
        let mut blocks = std::mem::take(&mut self.blocks);

        self.rng.shuffle(&mut blocks);

        // Assign each block a random dispatch rank. The condition tree
        // compares ranks (via the R table built at function entry), and
        // block transfers read T[rank], so no block id appears as a
        // literal in the generated code. The tables themselves are built
        // at the head of the enclosing function (see compiler.rs).
        {
            let n = blocks.len();
            let (rank, _) = crate::steps::rank_permutation(self.rng, n);
            self.enc_rank_of.clear();
            for (i, b) in blocks.iter().enumerate() {
                let _ = self.enc_rank_of.insert(b.id, rank[i]);
            }
        }
        let r_local = self.ast.fresh_sym();
        self.enc_rank_local = Some(r_local);

        for block in blocks.iter_mut() {
            let n = block.stmts.len();
            for i in 1..n {
                let (reads, writes, uses, cleanup) = {
                    let s = &block.stmts[i];
                    (
                        s.reads.clone(),
                        s.writes.clone(),
                        s.uses_upvals,
                        s.is_cleanup,
                    )
                };
                let mut max_shift = 0usize;
                for shift in 1..=i {
                    let s2 = &block.stmts[i - shift];
                    if cleanup || s2.is_cleanup {
                        break;
                    }
                    if s2.uses_upvals && uses {
                        break;
                    }
                    let mut f = true;
                    for r in s2.reads.iter() {
                        if writes.contains(r) {
                            f = false;
                            break;
                        }
                    }
                    if f {
                        for r in s2.writes.iter() {
                            if writes.contains(r) {
                                f = false;
                                break;
                            }
                            if reads.contains(r) {
                                f = false;
                                break;
                            }
                        }
                    }
                    if !f {
                        break;
                    }
                    max_shift = shift;
                }
                let shift = self.rng.range(0, max_shift as i64) as usize;
                for j in 1..=shift {
                    block.stmts.swap(i - j, i - j + 1);
                }
            }

            let mut merged = self.merge_adjacent(std::mem::take(&mut block.stmts));
            for _ in 0..7 {
                merged = self.merge_adjacent(merged);
            }
            block.stmts = merged;
        }

        let mut entries: Vec<(i64, NodeId)> = Vec::with_capacity(blocks.len());
        for block in blocks.iter() {
            let mut stmts = Vec::new();
            for stat in block.stmts.iter() {
                if let Some(s) = stat.stmt {
                    stmts.push(s);
                }
            }
            let b = self.block(stmts);
            entries.push((self.enc_rank_of[&block.id] as i64, b));
        }
        entries.sort_by_key(|(id, _)| *id);

        // replace literal block transfers inside the blocks with table
        // reads before the tree references them
        {
            let pos_sym = self.v.pos;
            let enc_t = self.enc_t.expect("enc table allocated");
            let mut create_syms = std::collections::HashSet::new();
            let _ = create_syms.insert(self.v.create_vararg_closure);
            for cv in self.create_closure_vars.values() {
                let _ = create_syms.insert(cv.sym);
            }
            let rank_of = self.enc_rank_of.clone();
            for (_, node) in entries.iter() {
                enc_replace_transfers(self.ast, *node, pos_sym, enc_t, &create_syms, &rank_of);
            }
        }

        let while_body = self.build_elseif_chain(&entries, 0, entries.len() - 1);
        let while_body = {
            let r_base = self.var(self.enc_r.expect("enc table allocated"));
            let r_key = self.pos();
            let r_idx = self.ast.add(Kind::Index {
                base: r_base,
                index: r_key,
                dot: false,
            });
            let r_decl = self.local_decl(vec![r_local], vec![r_idx]);
            match self.ast.kind(while_body).clone() {
                Kind::Block { mut stmts } => {
                    stmts.insert(0, r_decl);
                    self.block(stmts)
                }
                _ => self.block(vec![r_decl, while_body]),
            }
        };

        let mut stats = Vec::new();

        if self.max_used_register >= MAX_REGS {
            let spill = self.get_register_var_id(MAX_REGS);
            let empty = self.table(Vec::new());
            let d = self.local_decl(vec![spill], vec![empty]);
            stats.push(d);
        }

        let mut decls: Vec<_> = vec![self.v.return_var];
        let mut rest: Vec<(i64, u32)> = self
            .register_vars
            .iter()
            .filter(|(k, _)| **k != MAX_REGS)
            .map(|(k, s)| (*k, *s))
            .collect();
        rest.sort_by_key(|(k, _)| *k);
        for (_, s) in rest {
            decls.push(s);
        }
        self.rng.shuffle(&mut decls);
        let d = self.local_decl(decls, Vec::new());
        stats.push(d);

        let cond = self.pos();
        let w = self.while_stmt(while_body, cond);
        stats.push(w);

        let len = {
            let d = self.var(self.v.detect_gc_collect);
            self.len_(d)
        };
        let t = self.pos_assignment();
        let assign = self.assign(vec![t], vec![len]);
        stats.push(assign);

        let call = {
            let r = self.var(self.v.return_var);
            let u = self.unpack_p();
            self.callx(u, vec![r])
        };
        let ret = self.ret(vec![call]);
        stats.push(ret);

        Ok(self.block(stats))
    }

    // half open range [l, r)
    // Rank dispatch tree over the inclusive, rank-sorted range tb[l..=r].
    // Conditions compare the per-iteration rank local (R[pos]) against
    // split ranks, so neither block ids nor source order appear.
    fn build_elseif_chain(&mut self, tb: &[(i64, NodeId)], l: usize, r: usize) -> NodeId {
        if l > r {
            return self.block(Vec::new());
        }
        if l == r {
            return tb[l].1;
        }
        let mid = l + (r - l) / 2;
        let left = self.build_elseif_chain(tb, l, mid);
        let right = self.build_elseif_chain(tb, mid + 1, r);
        let r_sym = self.enc_rank_local.expect("rank local allocated");
        let rv = self.var(r_sym);
        let bound = self.numf(tb[mid].0 as f64);
        let style = self.rng.range(1, 3);
        let (cond, tblock, fblock) = match style {
            1 => {
                let c = self.ast.add(Kind::Le {
                    lhs: rv,
                    rhs: bound,
                });
                (c, left, Some(right))
            }
            2 => {
                let c = self.ast.add(Kind::Lt {
                    lhs: bound,
                    rhs: rv,
                });
                (c, right, Some(left))
            }
            _ => {
                let c = self.ast.add(Kind::Gt {
                    lhs: rv,
                    rhs: bound,
                });
                (c, right, Some(left))
            }
        };
        let ifn = self.if_stmt(cond, tblock, Vec::new(), fblock);
        self.block(vec![ifn])
    }

    fn merge_adjacent(&mut self, stats: Vec<super::compiler::Stat>) -> Vec<super::compiler::Stat> {
        let mut merged: Vec<super::compiler::Stat> = Vec::new();
        let mut i = 0usize;
        while i < stats.len() {
            let mut stat = stats[i].clone();
            i += 1;
            while i < stats.len() && self.can_merge(&stat, &stats[i]) {
                stat = self.merge_stats(&stat, &stats[i]);
                i += 1;
            }
            merged.push(stat);
        }
        merged
    }

    fn can_merge(&self, a: &super::compiler::Stat, b: &super::compiler::Stat) -> bool {
        if a.is_cleanup != b.is_cleanup {
            return false;
        }
        if a.uses_upvals || b.uses_upvals {
            return false;
        }
        let (Some(ai), Some(bi)) = (a.stmt, b.stmt) else {
            return false;
        };
        if self.source_map && !crate::ast::Ast::same_line(self.ast.span(ai), self.ast.span(bi)) {
            return false;
        }
        let (al, ar) = match self.ast.kind(ai) {
            Kind::Assign { lhs, rhs } => (lhs, rhs),
            _ => return false,
        };
        let (bl, br) = match self.ast.kind(bi) {
            Kind::Assign { lhs, rhs } => (lhs, rhs),
            _ => return false,
        };
        if al.len() != ar.len() || bl.len() != br.len() {
            return false;
        }
        if slot_cost(self.ast, ai) + slot_cost(self.ast, bi) > MAX_REGS {
            return false;
        }
        if has_unsafe_rhs(self.ast, ar) || has_unsafe_rhs(self.ast, br) {
            return false;
        }
        if a.writes.is_empty() && b.writes.is_empty() {
            return false;
        }
        for r in a.reads.iter() {
            if b.writes.contains(r) {
                return false;
            }
        }
        for r in a.writes.iter() {
            if b.writes.contains(r) || b.reads.contains(r) {
                return false;
            }
        }
        true
    }

    fn merge_stats(
        &mut self,
        a: &super::compiler::Stat,
        b: &super::compiler::Stat,
    ) -> super::compiler::Stat {
        let ai = a.stmt.expect("merge source");
        let bi = b.stmt.expect("merge source");
        let mut lhs = Vec::new();
        let mut rhs = Vec::new();
        if let Kind::Assign { lhs: al, rhs: ar } = self.ast.kind(ai).clone() {
            lhs.extend(al);
            rhs.extend(ar);
        }
        if let Kind::Assign { lhs: bl, rhs: br } = self.ast.kind(bi).clone() {
            lhs.extend(bl);
            rhs.extend(br);
        }
        let stmt = self.assign(lhs, rhs);
        self.ast.inherit(stmt, ai);
        let mut writes = a.writes.clone();
        writes.extend(b.writes.iter().copied());
        let mut reads = a.reads.clone();
        reads.extend(b.reads.iter().copied());
        super::compiler::Stat {
            stmt: Some(stmt),
            writes,
            reads,
            uses_upvals: a.uses_upvals || b.uses_upvals,
            is_cleanup: a.is_cleanup,
        }
    }
}

fn slot_cost(ast: &crate::ast::Ast, id: NodeId) -> i64 {
    let mut slots = 0i64;
    if let Kind::Assign { lhs, rhs } = ast.kind(id) {
        slots += rhs.len() as i64;
        for t in lhs {
            if matches!(ast.kind(*t), Kind::AssignIndex { .. }) {
                slots += 2;
            }
        }
    }
    slots
}

fn has_unsafe_rhs(ast: &crate::ast::Ast, rhs: &[NodeId]) -> bool {
    for e in rhs {
        match ast.kind(*e) {
            Kind::Call { .. } | Kind::PassSelfCall { .. } | Kind::Vararg => return true,
            _ => {}
        }
    }
    false
}

/// Rewrite transfers inside one generated block: `pos = <block id>`
/// assignments and closure-maker calls whose first argument is a block
/// id literal become table reads `T[rank]`, so no block id survives as
/// a literal. Values not in the rank table keep their original form.
fn enc_replace_transfers(
    ast: &mut crate::ast::Ast,
    id: NodeId,
    pos_sym: SymId,
    enc_t: SymId,
    create_syms: &std::collections::HashSet<SymId>,
    rank_of: &std::collections::HashMap<i64, usize>,
) {
    let num_val = |n: NodeId| -> Option<i64> {
        match ast.node(n).kind {
            Kind::Number { value: Num::F(f) } => Some(f as i64),
            _ => None,
        }
    };
    let table_read = |ast: &mut crate::ast::Ast, block_id: i64| -> Option<NodeId> {
        rank_of.get(&block_id).map(|&rk| {
            let base = ast.var(enc_t);
            let key = ast.num(rk as f64);
            ast.index_bracket(base, key)
        })
    };
    match ast.node(id).kind.clone() {
        Kind::Assign { lhs, rhs } if lhs.len() == 1 && rhs.len() == 1 => {
            let is_pos = matches!(ast.node(lhs[0]).kind, Kind::AssignVar { sym } if sym == pos_sym);
            if is_pos {
                if let Some(v) = num_val(rhs[0]) {
                    if let Some(idx) = table_read(ast, v) {
                        ast.node_mut(id).kind = Kind::Assign {
                            lhs,
                            rhs: vec![idx],
                        };
                    }
                }
            }
        }
        Kind::Call { base, args } if !args.is_empty() => {
            let is_create = matches!(ast.node(base).kind, Kind::Var { sym } if create_syms.contains(&sym));
            if is_create {
                if let Some(v) = num_val(args[0]) {
                    if let Some(idx) = table_read(ast, v) {
                        let mut args = args;
                        args[0] = idx;
                        ast.node_mut(id).kind = Kind::Call { base, args };
                    }
                }
            }
        }
        _ => {}
    }
    let mut kids = Vec::new();
    ast.children(id, &mut kids);
    for k in kids {
        enc_replace_transfers(ast, k, pos_sym, enc_t, create_syms, rank_of);
    }
}
