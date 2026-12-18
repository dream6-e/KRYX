// the container function body: dispatch while loop plus block emission

use crate::ast::{Kind, NodeId};
use crate::Error;

use super::compiler::Compiler;
use super::constants::MAX_REGS;

impl<'a> Compiler<'a> {
    pub fn emit_container_func_body(&mut self) -> Result<NodeId, Error> {
        let mut blocks = std::mem::take(&mut self.blocks);

        self.rng.shuffle(&mut blocks);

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
            entries.push((block.id, b));
        }
        entries.sort_by_key(|(id, _)| *id);

        let while_body = self.build_elseif_chain(&entries, 0, entries.len());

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
    fn build_block_threshold_condition(&mut self, left: i64, right: i64) -> NodeId {
        let bound = (left + right) as f64 / 2.0;
        let pos = self.pos();
        let b = self.numf(bound);
        if self.rng.range(1, 2) == 1 {
            self.lt(pos, b)
        } else {
            self.gt(b, pos)
        }
    }

    fn build_elseif_chain(&mut self, tb: &[(i64, NodeId)], l: usize, r: usize) -> NodeId {
        if r <= l {
            return self.block(Vec::new());
        }
        let len = r - l;
        if len == 1 {
            return tb[l].1;
        }

        if len <= 4 {
            let first_cond = self.build_block_threshold_condition(tb[l].0, tb[l + 1].0);
            let first_block = tb[l].1;
            let mut elseifs = Vec::new();
            for i in (l + 1)..(r - 1) {
                let condition = self.build_block_threshold_condition(tb[i].0, tb[i + 1].0);
                elseifs.push(crate::ast::ElseIfStmt {
                    cond: condition,
                    body: tb[i].1,
                });
            }
            let else_block = tb[r - 1].1;
            let ifn = self.if_stmt(first_cond, first_block, elseifs, Some(else_block));
            return self.block(vec![ifn]);
        }

        let mid = l + len.div_ceil(2);
        let left_max = tb[mid - 1].0;
        let right_min = tb[mid].0;
        let bound = (left_max + right_min) as f64 / 2.0;
        let lblock = self.build_elseif_chain(tb, l, mid);
        let rblock = self.build_elseif_chain(tb, mid, r);

        let style = self.rng.range(1, 3);
        let cond;
        let (tblock, fblock);
        match style {
            1 => {
                let pos = self.pos();
                let b = self.numf(bound);
                cond = self.lt(pos, b);
                tblock = lblock;
                fblock = rblock;
            }
            2 => {
                let b = self.numf(bound);
                let pos = self.pos();
                cond = self.gt(b, pos);
                tblock = lblock;
                fblock = rblock;
            }
            _ => {
                let pos = self.pos();
                let b = self.numf(bound);
                cond = self.gt(pos, b);
                tblock = rblock;
                fblock = lblock;
            }
        }
        let ifn = self.if_stmt(cond, tblock, Vec::new(), Some(fblock));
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
