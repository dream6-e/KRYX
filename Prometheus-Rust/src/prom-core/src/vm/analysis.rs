// adapt shared binding analysis to the vm's scope/slot lookup tables.

use std::collections::{HashMap, HashSet};

use crate::ast::{Ast, ScopeId};

pub struct VmAnalysis {
    pub owners: HashMap<ScopeId, ScopeId>,
    // (scope, binding id) pairs that must live in cells
    pub captured: HashSet<(ScopeId, u32)>,
}

pub fn build(ast: &Ast) -> VmAnalysis {
    let mut owners = HashMap::new();
    let mut captured = HashSet::new();
    if let Some(an) = &ast.analysis {
        owners = an.owners.clone();
        for sym in &an.captured {
            let s = &ast.syms[*sym as usize];
            if let Some(scope) = s.scope {
                captured.insert((scope, s.id));
            }
        }
    }
    VmAnalysis { owners, captured }
}
