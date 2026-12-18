// generic ast walker matching visitast.lua pre/post semantics.

use crate::ast::*;

pub struct VData {
    pub scope: ScopeId,
    pub global: ScopeId,
    pub scope_stack: Vec<ScopeId>,
    pub fn_depth: usize,
    pub fn_scope: ScopeId,
    pub fn_node: NodeId,
}

pub enum Act {
    Continue,
    Skip,
    Replace(NodeId),
}

pub trait Visitor {
    fn pre(&mut self, _ast: &mut Ast, _id: NodeId, _d: &mut VData) -> Act {
        Act::Continue
    }
    fn post(&mut self, _ast: &mut Ast, _id: NodeId, _d: &mut VData) -> Option<Vec<NodeId>> {
        None
    }
}

fn body_of(ast: &Ast, id: NodeId) -> Option<NodeId> {
    match ast.node(id).kind {
        Kind::Top { body } => Some(body),
        _ => None,
    }
}

pub fn walk(ast: &mut Ast, v: &mut impl Visitor) {
    let root = ast.root;
    let body = body_of(ast, root).expect("walk needs a TopNode");
    let scope = ast.node(body).scope.unwrap_or(0);
    let mut d = VData {
        scope,
        global: ast.global_scope,
        scope_stack: Vec::new(),
        fn_depth: 0,
        fn_scope: scope,
        fn_node: root,
    };
    let mut root2 = root;
    match v.pre(ast, root, &mut d) {
        Act::Skip => return,
        Act::Replace(x) => root2 = x,
        Act::Continue => {}
    }
    if let Some(b) = body_of(ast, root2) {
        let nb = visit_block(ast, v, b, &mut d, true);
        if let Kind::Top { body } = &mut ast.node_mut(root2).kind {
            *body = nb;
        }
    }
    if let Some(r) = v.post(ast, root2, &mut d) {
        if let Some(x) = r.first() {
            root2 = *x;
        }
    }
    ast.root = root2;
}

fn visit_block(
    ast: &mut Ast,
    v: &mut impl Visitor,
    id: NodeId,
    d: &mut VData,
    fn_block: bool,
) -> NodeId {
    ast.node_mut(id).fn_block = fn_block;
    let parent_scope = d.scope;
    let bscope = ast.node(id).scope;
    if let Some(s) = bscope {
        d.scope = s;
        d.scope_stack.push(s);
    }
    let mut block = id;
    match v.pre(ast, id, d) {
        Act::Skip => {
            if bscope.is_some() {
                d.scope_stack.pop();
            }
            d.scope = parent_scope;
            return id;
        }
        Act::Replace(x) => block = x,
        Act::Continue => {}
    }
    let stmts = match ast.node(block).kind.clone() {
        Kind::Block { stmts } => stmts,
        _ => Vec::new(),
    };
    let mut out = Vec::with_capacity(stmts.len());
    for s in stmts {
        let mut r = visit_statement(ast, v, s, d);
        out.append(&mut r);
    }
    if let Kind::Block { stmts } = &mut ast.node_mut(block).kind {
        *stmts = out;
    }
    if let Some(r) = v.post(ast, block, d) {
        if let Some(x) = r.first() {
            block = *x;
        }
    }
    if bscope.is_some() {
        d.scope_stack.pop();
    }
    d.scope = parent_scope;
    block
}

fn visit_statement(ast: &mut Ast, v: &mut impl Visitor, id: NodeId, d: &mut VData) -> Vec<NodeId> {
    let mut stmt = id;
    match v.pre(ast, id, d) {
        Act::Skip => return vec![id],
        Act::Replace(x) => stmt = x,
        Act::Continue => {}
    }
    let kind = ast.node(stmt).kind.clone();
    match kind {
        Kind::Return { args } => {
            let na: Vec<NodeId> = args.iter().map(|a| visit_expr(ast, v, *a, d)).collect();
            if let Kind::Return { args } = &mut ast.node_mut(stmt).kind {
                *args = na;
            }
        }
        Kind::CallStmt { base, args } => {
            let nb = visit_expr(ast, v, base, d);
            let na: Vec<NodeId> = args.iter().map(|a| visit_expr(ast, v, *a, d)).collect();
            if let Kind::CallStmt { base, args } = &mut ast.node_mut(stmt).kind {
                *base = nb;
                *args = na;
            }
        }
        Kind::PassSelfCallStmt { base, args, .. } => {
            let nb = visit_expr(ast, v, base, d);
            let na: Vec<NodeId> = args.iter().map(|a| visit_expr(ast, v, *a, d)).collect();
            if let Kind::PassSelfCallStmt { base, args, .. } = &mut ast.node_mut(stmt).kind {
                *base = nb;
                *args = na;
            }
        }
        Kind::Assign { lhs, rhs } => {
            let nl: Vec<NodeId> = lhs.iter().map(|a| visit_expr(ast, v, *a, d)).collect();
            let nr: Vec<NodeId> = rhs.iter().map(|a| visit_expr(ast, v, *a, d)).collect();
            if let Kind::Assign { lhs, rhs } = &mut ast.node_mut(stmt).kind {
                *lhs = nl;
                *rhs = nr;
            }
        }
        Kind::FuncDecl { body, .. } | Kind::LocalFuncDecl { body, .. } => {
            let pf = (d.fn_depth, d.fn_scope, d.fn_node);
            let bscope = ast.node(body).scope.unwrap_or(d.scope);
            d.fn_depth += 1;
            d.fn_scope = bscope;
            d.fn_node = stmt;
            let nb = visit_block(ast, v, body, d, true);
            match &mut ast.node_mut(stmt).kind {
                Kind::FuncDecl { body, .. } | Kind::LocalFuncDecl { body, .. } => *body = nb,
                _ => {}
            }
            d.fn_depth = pf.0;
            d.fn_scope = pf.1;
            d.fn_node = pf.2;
        }
        Kind::Do { body } => {
            visit_block(ast, v, body, d, false);
        }
        Kind::While { cond, body } => {
            let nc = visit_expr(ast, v, cond, d);
            if let Kind::While { cond, .. } = &mut ast.node_mut(stmt).kind {
                *cond = nc;
            }
            visit_block(ast, v, body, d, false);
        }
        Kind::Repeat { cond, body } => {
            visit_block(ast, v, body, d, false);
            let saved = d.scope;
            d.scope = ast.node(body).scope.unwrap_or(saved);
            let nc = visit_expr(ast, v, cond, d);
            d.scope = saved;
            if let Kind::Repeat { cond, .. } = &mut ast.node_mut(stmt).kind {
                *cond = nc;
            }
        }
        Kind::For {
            init,
            fin,
            inc,
            body,
            ..
        } => {
            let ni = visit_expr(ast, v, init, d);
            let nf = visit_expr(ast, v, fin, d);
            let ninc = visit_expr(ast, v, inc, d);
            if let Kind::For { init, fin, inc, .. } = &mut ast.node_mut(stmt).kind {
                *init = ni;
                *fin = nf;
                *inc = ninc;
            }
            visit_block(ast, v, body, d, false);
        }
        Kind::ForIn { exprs, body, .. } => {
            let ne: Vec<NodeId> = exprs.iter().map(|e| visit_expr(ast, v, *e, d)).collect();
            if let Kind::ForIn { exprs, .. } = &mut ast.node_mut(stmt).kind {
                *exprs = ne;
            }
            visit_block(ast, v, body, d, false);
        }
        Kind::If {
            cond,
            body,
            elseifs,
            elsebody,
        } => {
            let nc = visit_expr(ast, v, cond, d);
            visit_block(ast, v, body, d, false);
            let mut ne = Vec::with_capacity(elseifs.len());
            for e in &elseifs {
                let c = visit_expr(ast, v, e.cond, d);
                let b = visit_block(ast, v, e.body, d, false);
                ne.push(ElseIfStmt { cond: c, body: b });
            }
            let nb = elsebody.map(|b| visit_block(ast, v, b, d, false));
            if let Kind::If {
                cond,
                elseifs,
                elsebody,
                ..
            } = &mut ast.node_mut(stmt).kind
            {
                *cond = nc;
                *elseifs = ne;
                *elsebody = nb;
            }
        }
        Kind::Class {
            super_, members, ..
        } => {
            if let Some(s) = super_ {
                let ns = visit_expr(ast, v, s, d);
                if let Kind::Class { super_, .. } = &mut ast.node_mut(stmt).kind {
                    *super_ = Some(ns);
                }
            }
            for m in members {
                if let Kind::ClassMethod { body, .. } = ast.node(m).kind.clone() {
                    let pf = (d.fn_depth, d.fn_scope, d.fn_node);
                    let bscope = ast.node(body).scope.unwrap_or(d.scope);
                    d.fn_depth += 1;
                    d.fn_scope = bscope;
                    d.fn_node = m;
                    let nb = visit_block(ast, v, body, d, true);
                    if let Kind::ClassMethod { body, .. } = &mut ast.node_mut(m).kind {
                        *body = nb;
                    }
                    d.fn_depth = pf.0;
                    d.fn_scope = pf.1;
                    d.fn_node = pf.2;
                }
            }
        }
        Kind::LocalDecl { exprs, .. } => {
            let ne: Vec<NodeId> = exprs.iter().map(|e| visit_expr(ast, v, *e, d)).collect();
            if let Kind::LocalDecl { exprs, .. } = &mut ast.node_mut(stmt).kind {
                *exprs = ne;
            }
        }
        Kind::Compound { lhs, rhs, .. } => {
            let nl = visit_expr(ast, v, lhs, d);
            let nr = visit_expr(ast, v, rhs, d);
            if let Kind::Compound { lhs, rhs, .. } = &mut ast.node_mut(stmt).kind {
                *lhs = nl;
                *rhs = nr;
            }
        }
        _ => {}
    }
    match v.post(ast, stmt, d) {
        Some(r) => r,
        None => vec![stmt],
    }
}

fn visit_expr(ast: &mut Ast, v: &mut impl Visitor, id: NodeId, d: &mut VData) -> NodeId {
    let mut e = id;
    match v.pre(ast, id, d) {
        Act::Skip => return id,
        Act::Replace(x) => e = x,
        Act::Continue => {}
    }
    match ast.node(e).kind.clone() {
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
            let nl = visit_expr(ast, v, lhs, d);
            let nr = visit_expr(ast, v, rhs, d);
            set_lhs_rhs(ast, e, nl, nr);
        }
        Kind::Not { rhs } | Kind::Negate { rhs } | Kind::Len { rhs } => {
            let n = visit_expr(ast, v, rhs, d);
            set_rhs(ast, e, n);
        }
        Kind::Call { base, args } | Kind::PassSelfCall { base, args, .. } => {
            let nb = visit_expr(ast, v, base, d);
            let mut na = Vec::with_capacity(args.len());
            for a in args {
                na.push(visit_expr(ast, v, a, d));
            }
            match &mut ast.node_mut(e).kind {
                Kind::Call { base, args } | Kind::PassSelfCall { base, args, .. } => {
                    *base = nb;
                    *args = na;
                }
                _ => {}
            }
        }
        Kind::FuncLit { body, .. } => {
            let pf = (d.fn_depth, d.fn_scope, d.fn_node);
            let bscope = ast.node(body).scope.unwrap_or(d.scope);
            d.fn_depth += 1;
            d.fn_scope = bscope;
            d.fn_node = e;
            let nb = visit_block(ast, v, body, d, true);
            if let Kind::FuncLit { body, .. } = &mut ast.node_mut(e).kind {
                *body = nb;
            }
            d.fn_depth = pf.0;
            d.fn_scope = pf.1;
            d.fn_node = pf.2;
        }
        Kind::Table { entries } => {
            for ent in entries {
                match ast.node(ent).kind.clone() {
                    Kind::KeyedEntry { key, value } => {
                        let nk = visit_expr(ast, v, key, d);
                        let nv = visit_expr(ast, v, value, d);
                        if let Kind::KeyedEntry { key, value } = &mut ast.node_mut(ent).kind {
                            *key = nk;
                            *value = nv;
                        }
                    }
                    Kind::TableEntry { value } => {
                        let nv = visit_expr(ast, v, value, d);
                        if let Kind::TableEntry { value } = &mut ast.node_mut(ent).kind {
                            *value = nv;
                        }
                    }
                    _ => {}
                }
            }
        }
        Kind::Index { base, index, dot } | Kind::AssignIndex { base, index, dot } => {
            let nb = visit_expr(ast, v, base, d);
            // dot keys are ordinary string keys and reach the string steps.
            // generated keys stay locked, and class syntax keeps its fields and
            // metamethods literal.
            let keep = dot
                && (ast.node(index).locked
                    || ast.class_syntax
                    || matches!(
                        ast.node(index).kind,
                        Kind::Str { ref value } if value.starts_with(b"__")
                    ));
            let ni = if keep {
                index
            } else {
                visit_expr(ast, v, index, d)
            };
            match &mut ast.node_mut(e).kind {
                Kind::Index { base, index, .. } | Kind::AssignIndex { base, index, .. } => {
                    *base = nb;
                    *index = ni;
                }
                _ => {}
            }
        }
        Kind::IfElse {
            cond,
            true_v,
            elseifs,
            false_v,
        } => {
            let nc = visit_expr(ast, v, cond, d);
            let nt = visit_expr(ast, v, true_v, d);
            let mut ne = Vec::with_capacity(elseifs.len());
            for x in elseifs {
                let c = visit_expr(ast, v, x.cond, d);
                let vv = visit_expr(ast, v, x.value, d);
                ne.push(ElseIfExpr { cond: c, value: vv });
            }
            let nf = visit_expr(ast, v, false_v, d);
            if let Kind::IfElse {
                cond,
                true_v,
                elseifs,
                false_v,
            } = &mut ast.node_mut(e).kind
            {
                *cond = nc;
                *true_v = nt;
                *elseifs = ne;
                *false_v = nf;
            }
        }
        _ => {}
    }
    if let Some(r) = v.post(ast, e, d) {
        if let Some(x) = r.first() {
            e = *x;
        }
    }
    e
}

fn set_lhs_rhs(ast: &mut Ast, id: NodeId, l: NodeId, r: NodeId) {
    match &mut ast.node_mut(id).kind {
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
            *lhs = l;
            *rhs = r;
        }
        _ => {}
    }
}

fn set_rhs(ast: &mut Ast, id: NodeId, v: NodeId) {
    match &mut ast.node_mut(id).kind {
        Kind::Not { rhs } | Kind::Negate { rhs } | Kind::Len { rhs } => *rhs = v,
        _ => {}
    }
}
