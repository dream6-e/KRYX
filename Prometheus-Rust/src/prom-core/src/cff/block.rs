// block bookkeeping for the dispatcher

use crate::ast::NodeId;

use super::compiler::Compiler;

pub struct Block {
    pub id: i64,
    pub stmts: Vec<super::compiler::Stat>,
    pub advance: bool,
}

impl<'a> Compiler<'a> {
    pub fn create_block(&mut self) -> i64 {
        let id = loop {
            let x = self.rng.range(0, 1 << 24);
            if !self.used_block_ids.contains(&x) {
                break x;
            }
        };
        self.used_block_ids.insert(id);
        self.blocks.push(Block {
            id,
            stmts: Vec::new(),
            advance: true,
        });
        id
    }

    pub fn set_active_block(&mut self, id: i64) {
        self.active = self.blocks.iter().position(|b| b.id == id);
    }

    pub fn active_unwrap(&self) -> usize {
        self.active.expect("no active block")
    }

    pub fn stop_block(&mut self) {
        if let Some(i) = self.active {
            self.blocks[i].advance = false;
        }
    }

    pub fn block_advances(&self) -> bool {
        self.active.map(|i| self.blocks[i].advance).unwrap_or(false)
    }

    pub fn add_opt(
        &mut self,
        stmt: Option<NodeId>,
        writes: &[i64],
        reads: &[i64],
        uses_upvals: bool,
        is_cleanup: bool,
    ) {
        let Some(i) = self.active else { return };
        if !self.blocks[i].advance {
            return;
        }
        if let Some(s) = stmt {
            let sp = self.current_origin;
            self.ast.fill(s, sp);
        }
        self.blocks[i].stmts.push(super::compiler::Stat {
            stmt,
            writes: writes.iter().copied().collect(),
            reads: reads.iter().copied().collect(),
            uses_upvals,
            is_cleanup,
        });
    }

    pub fn add(
        &mut self,
        stmt: NodeId,
        writes: &[i64],
        reads: &[i64],
        uses_upvals: bool,
        is_cleanup: bool,
    ) {
        self.add_opt(Some(stmt), writes, reads, uses_upvals, is_cleanup);
    }
}
