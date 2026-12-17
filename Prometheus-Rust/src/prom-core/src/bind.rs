// binding analysis: scopes, ids, upvalue capture. ported from bindinganalysis.lua

use std::collections::HashSet;

use crate::ast::*;
use crate::Error;

pub struct Analyzer<'a> {
    pub ast: &'a mut Ast,
    pub a: Analysis,
    active: HashSet<SymId>,
    blocks: HashSet<NodeId>,
    loops: Vec<NodeId>,
    depth: usize,
}

const MAX_DEPTH: usize = 1000;

pub fn analyze(ast: &mut Ast) -> Result<(), Error> {
    let root = ast.root;
    analyze_root(ast, root)
}

pub fn analyze_root(ast: &mut Ast, root: NodeId) -> Result<(), Error> {
    if !matches!(ast.node(root).kind, Kind::Top { .. }) {
        return Err(Error::General("Binding analysis expects a TopNode".into()));
    }
    ast.analysis = None;
    ast.scopes.clear();
    let mut an = Analyzer {
        ast,
        a: Analysis::default(),
        active: HashSet::new(),
        blocks: HashSet::new(),
        loops: Vec::new(),
        depth: 0,
    };
    let g = an.init_scope(None, None, true);
    an.ast.global_scope = g;
    an.function_body(root, g)?;
    an.ast.analysis = Some(std::mem::take(&mut an.a));
    Ok(())
}

impl<'a> Analyzer<'a> {
    fn init_scope(
        &mut self,
        parent: Option<ScopeId>,
        owner: Option<ScopeId>,
        global: bool,
    ) -> ScopeId {
        let level = parent
            .map(|p| self.ast.scopes[p as usize].level + 1)
            .unwrap_or(0);
        let id = self.ast.scopes.len() as ScopeId;
        self.ast.scopes.push(Scope {
            parent,
            level,
            is_global: global,
            ..Default::default()
        });
        if let Some(p) = parent {
            self.ast.scopes[p as usize].children.push(id);
        }
        self.a.owners.insert(id, owner.unwrap_or(id));
        id
    }

    fn bind(
        &mut self,
        sym: SymId,
        node: NodeId,
        scope: ScopeId,
        declared: &mut Vec<SymId>,
    ) -> Result<u32, Error> {
        if self.a.declarations.contains_key(&sym) {
            return Err(Error::General(format!(
                "Local symbol has multiple declarations: {}",
                self.ast.sym_name(sym)
            )));
        }
        self.a.declarations.insert(sym, node);
        self.ast.syms[sym as usize].decl = Some(node);
        let id = self.ast.scopes[scope as usize].variables.len() as u32 + 1;
        let mut name = self.ast.sym_name(sym).to_string();
        if name.is_empty() {
            name = format!("__Prometheus0x5b_binding_{}", id);
        }
        {
            let s = &mut self.ast.syms[sym as usize];
            s.scope = Some(scope);
            s.id = id;
            s.name = name.clone();
        }
        {
            let sc = &mut self.ast.scopes[scope as usize];
            sc.variables.push(name.clone());
            sc.symbols.push(Some(sym));
            sc.lookup.insert(name, id);
        }
        self.active.insert(sym);
        declared.push(sym);
        Ok(id)
    }

    fn reference(
        &mut self,
        node: NodeId,
        scope: ScopeId,
        owner: ScopeId,
        read_write: bool,
    ) -> Result<(), Error> {
        let (target, id, sym_opt) = match self.ast.node(node).kind.clone() {
            Kind::Global { name } | Kind::AssignGlobal { name } => {
                let (target, id) = {
                    let g = &mut self.ast.scopes[0];
                    match g.lookup.get(&name).copied() {
                        Some(id) => (0u32, id),
                        None => {
                            let id = g.variables.len() as u32 + 1;
                            g.variables.push(name.clone());
                            g.symbols.push(None);
                            g.lookup.insert(name, id);
                            (0, id)
                        }
                    }
                };
                (target as ScopeId, id, None)
            }
            Kind::FuncDecl {
                sym: None,
                name: Some(name),
                ..
            } => {
                let (target, id) = {
                    let g = &mut self.ast.scopes[0];
                    match g.lookup.get(&name).copied() {
                        Some(id) => (0u32, id),
                        None => {
                            let id = g.variables.len() as u32 + 1;
                            g.variables.push(name.clone());
                            g.symbols.push(None);
                            g.lookup.insert(name, id);
                            (0, id)
                        }
                    }
                };
                (target as ScopeId, id, None)
            }
            Kind::Var { sym } | Kind::AssignVar { sym } => {
                if !self.active.contains(&sym) {
                    return Err(Error::General(format!(
                        "Local binding is not accessible at this point: {}",
                        self.ast
                            .syms
                            .get(sym as usize)
                            .map(|s| s.name.clone())
                            .unwrap_or_default()
                    )));
                }
                let s = &self.ast.syms[sym as usize];
                (s.scope.unwrap(), s.id, Some(sym))
            }
            Kind::FuncDecl { sym: Some(sym), .. } => {
                if !self.active.contains(&sym) {
                    return Err(Error::General(format!(
                        "Local binding is not accessible at this point: {}",
                        self.ast
                            .syms
                            .get(sym as usize)
                            .map(|s| s.name.clone())
                            .unwrap_or_default()
                    )));
                }
                let s = &self.ast.syms[sym as usize];
                (s.scope.unwrap(), s.id, Some(sym))
            }
            _ => return Err(Error::General("invalid reference node".into())),
        };

        if let Some(sym) = sym_opt {
            self.a.references.entry(sym).or_default().push(node);
            let writes = matches!(self.ast.node(node).kind, Kind::AssignVar { .. })
                || matches!(self.ast.node(node).kind, Kind::FuncDecl { sym: Some(_), ref indices, .. } if indices.is_empty());
            let map = if writes {
                self.a.writes.entry(sym).or_default()
            } else {
                self.a.reads.entry(sym).or_default()
            };
            map.push(node);
            if writes && read_write {
                self.a.reads.entry(sym).or_default().push(node);
            }
            if self.a.owners.get(&target).copied() != Some(owner) {
                self.a.captured.insert(sym);
            }
        }

        {
            let n = self.ast.node_mut(node);
            n.scope = Some(target);
            n.id = id;
        }
        {
            let sc = &mut self.ast.scopes[target as usize];
            *sc.refcounts.entry(id).or_insert(0) += 1;
        }
        let mut cur = scope;
        while cur != target {
            let sc = &mut self.ast.scopes[cur as usize];
            if let Some(e) = sc
                .higher
                .iter_mut()
                .find(|(s, i, _)| *s == target && *i == id)
            {
                e.2 += 1;
            } else {
                sc.higher.push((target, id, 1));
            }
            let p = self.ast.scopes[cur as usize].parent;
            match p {
                Some(p) => cur = p,
                None => {
                    return Err(Error::General(
                        "Local binding owner is not an enclosing scope".into(),
                    ))
                }
            }
        }
        Ok(())
    }

    fn expression(
        &mut self,
        node: NodeId,
        scope: ScopeId,
        owner: ScopeId,
        read_write: bool,
    ) -> Result<(), Error> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(Error::General("ast nesting too deep".into()));
        }
        let r = self.expression_inner(node, scope, owner, read_write);
        self.depth -= 1;
        r
    }

    fn expression_inner(
        &mut self,
        node: NodeId,
        scope: ScopeId,
        owner: ScopeId,
        read_write: bool,
    ) -> Result<(), Error> {
        let kind = self.ast.node(node).kind.clone();
        match kind {
            Kind::Var { .. }
            | Kind::AssignVar { .. }
            | Kind::Global { .. }
            | Kind::AssignGlobal { .. } => self.reference(node, scope, owner, read_write),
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
                self.expression(lhs, scope, owner, false)?;
                self.expression(rhs, scope, owner, false)
            }
            Kind::Not { rhs } | Kind::Negate { rhs } | Kind::Len { rhs } => {
                self.expression(rhs, scope, owner, false)
            }
            Kind::Index { base, index, .. } | Kind::AssignIndex { base, index, .. } => {
                self.expression(base, scope, owner, false)?;
                self.expression(index, scope, owner, false)
            }
            Kind::Call { base, args } | Kind::PassSelfCall { base, args, .. } => {
                self.expression(base, scope, owner, false)?;
                for a in args {
                    self.expression(a, scope, owner, false)?;
                }
                Ok(())
            }
            Kind::FuncLit { .. } => self.function_body(node, scope),
            Kind::Table { entries } => {
                for e in entries {
                    if let Kind::KeyedEntry { key, value } = self.ast.node(e).kind.clone() {
                        self.expression(key, scope, owner, false)?;
                        self.expression(value, scope, owner, false)?;
                    } else if let Kind::TableEntry { value } = self.ast.node(e).kind.clone() {
                        self.expression(value, scope, owner, false)?;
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
                self.expression(cond, scope, owner, false)?;
                self.expression(true_v, scope, owner, false)?;
                for e in elseifs {
                    self.expression(e.cond, scope, owner, false)?;
                    self.expression(e.value, scope, owner, false)?;
                }
                self.expression(false_v, scope, owner, false)
            }
            Kind::Bool { .. }
            | Kind::Number { .. }
            | Kind::Str { .. }
            | Kind::Nil
            | Kind::Vararg => Ok(()),
            _ => Err(Error::General(format!(
                "Unknown expression kind: {:?}",
                std::mem::discriminant(&kind)
            ))),
        }
    }

    fn function_body(&mut self, node: NodeId, parent: ScopeId) -> Result<(), Error> {
        let saved = std::mem::take(&mut self.loops);
        let args = match self.ast.node(node).kind.clone() {
            Kind::FuncLit { args, .. }
            | Kind::LocalFuncDecl { args, .. }
            | Kind::FuncDecl { args, .. } => args,
            _ => Vec::new(),
        };
        let body = body_of(self.ast, node).unwrap();
        self.block(body, parent, None, Pre::FuncArgs(args), None)?;
        self.loops = saved;
        Ok(())
    }

    fn block(
        &mut self,
        node: NodeId,
        parent: ScopeId,
        owner: Option<ScopeId>,
        pre: Pre,
        post: Option<NodeId>,
    ) -> Result<ScopeId, Error> {
        if !matches!(self.ast.node(node).kind, Kind::Block { .. }) {
            return Err(Error::General("Expected a block".into()));
        }
        if !self.blocks.insert(node) {
            return Err(Error::General(
                "A block occurs multiple times in the AST".into(),
            ));
        }
        let scope = self.init_scope(Some(parent), owner, false);
        self.ast.node_mut(node).scope = Some(scope);
        let owner = owner.unwrap_or(scope);
        let mut declared = Vec::new();
        match pre {
            Pre::None => {}
            Pre::FuncArgs(args) => {
                for a in args {
                    if let Kind::Var { sym } = self.ast.node(a).kind.clone() {
                        let id = self.bind(sym, a, scope, &mut declared)?;
                        self.ast.node_mut(a).scope = Some(scope);
                        self.ast.node_mut(a).id = id;
                    }
                }
            }
            Pre::For(stmt) => {
                if let Kind::For { sym, .. } = self.ast.node(stmt).kind.clone() {
                    let id = self.bind(sym, stmt, scope, &mut declared)?;
                    self.ast.node_mut(stmt).scope = Some(scope);
                    if let Kind::For { id: nid, .. } = &mut self.ast.node_mut(stmt).kind {
                        *nid = id;
                    }
                }
            }
            Pre::ForIn(stmt) => {
                if let Kind::ForIn { syms, .. } = self.ast.node(stmt).kind.clone() {
                    let mut ids = Vec::new();
                    for s in syms {
                        ids.push(self.bind(s, stmt, scope, &mut declared)?);
                    }
                    self.ast.node_mut(stmt).scope = Some(scope);
                    if let Kind::ForIn { ids: nids, .. } = &mut self.ast.node_mut(stmt).kind {
                        *nids = ids;
                    }
                }
            }
        }
        let stmts = match self.ast.node(node).kind.clone() {
            Kind::Block { stmts } => stmts,
            _ => Vec::new(),
        };
        for s in stmts {
            self.statement(s, scope, owner, &mut declared)?;
        }
        if let Some(rep) = post {
            if let Kind::Repeat { cond, .. } = self.ast.node(rep).kind.clone() {
                self.expression(cond, scope, owner, false)?;
            }
        }
        for s in declared {
            self.active.remove(&s);
        }
        Ok(scope)
    }

    fn statement(
        &mut self,
        node: NodeId,
        scope: ScopeId,
        owner: ScopeId,
        declared: &mut Vec<SymId>,
    ) -> Result<(), Error> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(Error::General("ast nesting too deep".into()));
        }
        let r = self.statement_inner(node, scope, owner, declared);
        self.depth -= 1;
        r
    }

    fn statement_inner(
        &mut self,
        node: NodeId,
        scope: ScopeId,
        owner: ScopeId,
        declared: &mut Vec<SymId>,
    ) -> Result<(), Error> {
        let kind = self.ast.node(node).kind.clone();
        match kind {
            Kind::LocalDecl { syms, exprs, .. } => {
                for e in exprs {
                    self.expression(e, scope, owner, false)?;
                }
                self.ast.node_mut(node).scope = Some(scope);
                let mut ids = Vec::new();
                for s in syms {
                    ids.push(self.bind(s, node, scope, declared)?);
                }
                if let Kind::LocalDecl { ids: nids, .. } = &mut self.ast.node_mut(node).kind {
                    *nids = ids;
                }
                Ok(())
            }
            Kind::LocalFuncDecl { sym, .. } => {
                let id = self.bind(sym, node, scope, declared)?;
                self.ast.node_mut(node).scope = Some(scope);
                self.ast.node_mut(node).id = id;
                self.function_body(node, scope)
            }
            Kind::FuncDecl { .. } => {
                self.reference(node, scope, owner, false)?;
                self.function_body(node, scope)
            }
            Kind::Assign { lhs, rhs } => {
                for e in lhs {
                    self.expression(e, scope, owner, false)?;
                }
                for e in rhs {
                    self.expression(e, scope, owner, false)?;
                }
                Ok(())
            }
            Kind::Compound { lhs, rhs, .. } => {
                self.expression(lhs, scope, owner, true)?;
                self.expression(rhs, scope, owner, false)
            }
            Kind::Return { args } => {
                for e in args {
                    self.expression(e, scope, owner, false)?;
                }
                Ok(())
            }
            Kind::CallStmt { base, args } | Kind::PassSelfCallStmt { base, args, .. } => {
                self.expression(base, scope, owner, false)?;
                for e in args {
                    self.expression(e, scope, owner, false)?;
                }
                Ok(())
            }
            Kind::Do { body } => {
                self.block(body, scope, Some(owner), Pre::None, None)?;
                Ok(())
            }
            Kind::If {
                cond,
                body,
                elseifs,
                elsebody,
            } => {
                self.expression(cond, scope, owner, false)?;
                self.block(body, scope, Some(owner), Pre::None, None)?;
                for e in elseifs {
                    self.expression(e.cond, scope, owner, false)?;
                    self.block(e.body, scope, Some(owner), Pre::None, None)?;
                }
                if let Some(b) = elsebody {
                    self.block(b, scope, Some(owner), Pre::None, None)?;
                }
                Ok(())
            }
            Kind::While { cond, body } => {
                let id = node;
                self.loops.push(id);
                self.expression(cond, scope, owner, false)?;
                self.block(body, scope, Some(owner), Pre::None, None)?;
                self.loops.pop();
                Ok(())
            }
            Kind::Repeat { cond: _, body } => {
                let id = node;
                self.loops.push(id);
                self.block(body, scope, Some(owner), Pre::None, Some(node))?;
                self.loops.pop();
                Ok(())
            }
            Kind::For {
                init,
                fin,
                inc,
                body,
                ..
            } => {
                let id = node;
                self.loops.push(id);
                self.expression(init, scope, owner, false)?;
                self.expression(fin, scope, owner, false)?;
                self.expression(inc, scope, owner, false)?;
                self.block(body, scope, Some(owner), Pre::For(node), None)?;
                self.loops.pop();
                Ok(())
            }
            Kind::ForIn { exprs, body, .. } => {
                let id = node;
                self.loops.push(id);
                for e in exprs {
                    self.expression(e, scope, owner, false)?;
                }
                self.block(body, scope, Some(owner), Pre::ForIn(node), None)?;
                self.loops.pop();
                Ok(())
            }
            Kind::Break { .. } | Kind::Continue { .. } => {
                if self.loops.is_empty() {
                    return Err(Error::General("Loop control outside a loop".into()));
                }
                let top = *self.loops.last().unwrap();
                if let Kind::Break { loop_: Some(l) } | Kind::Continue { loop_: Some(l) } =
                    self.ast.node(node).kind
                {
                    if l != top {
                        return Err(Error::General(
                            "Loop control targets a non-enclosing loop".into(),
                        ));
                    }
                }
                match &mut self.ast.node_mut(node).kind {
                    Kind::Break { loop_ } | Kind::Continue { loop_ } => *loop_ = Some(top),
                    _ => {}
                }
                self.ast.node_mut(node).scope = Some(scope);
                Ok(())
            }
            Kind::Class {
                target,
                sym,
                super_,
                members,
                ..
            } => {
                if let Some(s) = sym {
                    let id = self.bind(s, node, scope, declared)?;
                    self.ast.node_mut(node).scope = Some(scope);
                    self.ast.node_mut(node).id = id;
                } else if let Some(t) = target {
                    self.reference(t, scope, owner, false)?;
                }
                if let Some(s) = super_ {
                    self.expression(s, scope, owner, false)?;
                }
                for m in members {
                    if let Kind::ClassMethod { args, body, .. } = self.ast.node(m).kind.clone() {
                        self.block(body, scope, None, Pre::FuncArgs(args), None)?;
                    }
                }
                Ok(())
            }
            Kind::Nop => Ok(()),
            _ => Err(Error::General(format!(
                "Unknown statement kind: {:?}",
                std::mem::discriminant(&kind)
            ))),
        }
    }
}

enum Pre {
    None,
    FuncArgs(Vec<NodeId>),
    For(NodeId),
    ForIn(NodeId),
}

fn body_of(ast: &Ast, id: NodeId) -> Option<NodeId> {
    match ast.node(id).kind {
        Kind::Top { body }
        | Kind::Do { body }
        | Kind::While { body, .. }
        | Kind::Repeat { body, .. } => Some(body),
        Kind::FuncDecl { body, .. }
        | Kind::LocalFuncDecl { body, .. }
        | Kind::FuncLit { body, .. } => Some(body),
        Kind::If { body, .. } => Some(body),
        _ => None,
    }
}
