// step registry, shared settings validation, and the step trait.

use std::collections::{BTreeMap, HashSet};

use crate::ast::{Ast, Kind, NodeId, SymId};
use crate::pipeline::{ConfVal, Config, StepSpec};
use crate::rng::Rng;
use crate::Error;

// scripts that inspect or replace function environments lose their meaning
// when cff/vm wrap every function; leave those scripts structurally intact
pub(crate) fn ast_uses(ast: &Ast, names: &[&[u8]]) -> bool {
    let mut stack = vec![ast.root];
    let mut seen = HashSet::new();
    while let Some(n) = stack.pop() {
        if !seen.insert(n) {
            continue;
        }
        match &ast.node(n).kind {
            Kind::Global { name } => {
                if names.contains(&name.as_bytes()) {
                    return true;
                }
            }
            Kind::Var { sym } => {
                if names.contains(&ast.sym_name(*sym).as_bytes()) {
                    return true;
                }
            }
            Kind::Index { index, .. } => {
                if let Kind::Str { value } = &ast.node(*index).kind {
                    if names.contains(&value.as_slice()) {
                        return true;
                    }
                }
            }
            _ => {}
        }
        ast.children(n, &mut stack);
    }
    false
}

pub(crate) fn has_class(ast: &Ast) -> bool {
    ast.collect(ast.root)
        .into_iter()
        .any(|n| matches!(ast.kind(n), Kind::Class { .. }))
}

pub(crate) fn wrap_sensitive(ast: &Ast) -> bool {
    ast_uses(ast, &[b"pcall", b"xpcall"])
}

pub struct StepCtx<'a> {
    pub cfg: &'a Config,
    pub rng: &'a mut Rng,
    // steps appended by a step (WatermarkCheck)
    pub added: Vec<Box<dyn Step>>,
}

pub trait Step {
    fn name(&self) -> &'static str;
    fn apply(&mut self, ast: &mut Ast, ctx: &mut StepCtx) -> Result<Option<Ast>, Error>;
}

#[derive(Clone, Copy)]
pub enum Def {
    Bool(bool),
    Num(f64),
    Str(&'static str),
    StrList(&'static [&'static str]),
}

impl Def {
    fn to_conf(self) -> ConfVal {
        match self {
            Def::Bool(b) => ConfVal::Bool(b),
            Def::Num(n) => ConfVal::Num(n),
            Def::Str(s) => ConfVal::Str(s.to_string()),
            Def::StrList(l) => ConfVal::Table(
                l.iter()
                    .map(|s| (None, ConfVal::Str(s.to_string())))
                    .collect(),
            ),
        }
    }
}

pub struct Setting {
    pub key: &'static str,
    pub typ: &'static str,
    pub def: Option<Def>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub values: &'static [&'static str],
    // single legacy alias, empty when unused
    pub alias: &'static str,
}

impl Setting {
    pub const fn num(key: &'static str, def: f64) -> Setting {
        Setting {
            key,
            typ: "number",
            def: Some(Def::Num(def)),
            min: None,
            max: None,
            values: &[],
            alias: "",
        }
    }
    pub const fn boolean(key: &'static str, def: bool) -> Setting {
        Setting {
            key,
            typ: "boolean",
            def: Some(Def::Bool(def)),
            min: None,
            max: None,
            values: &[],
            alias: "",
        }
    }
    pub const fn string(key: &'static str, def: &'static str) -> Setting {
        Setting {
            key,
            typ: "string",
            def: Some(Def::Str(def)),
            min: None,
            max: None,
            values: &[],
            alias: "",
        }
    }
    pub const fn enumeration(
        key: &'static str,
        def: &'static str,
        values: &'static [&'static str],
    ) -> Setting {
        Setting {
            key,
            typ: "enum",
            def: Some(Def::Str(def)),
            min: None,
            max: None,
            values,
            alias: "",
        }
    }
    pub const fn strings(key: &'static str, def: &'static [&'static str]) -> Setting {
        Setting {
            key,
            typ: "table",
            def: Some(Def::StrList(def)),
            min: None,
            max: None,
            values: &[],
            alias: "",
        }
    }
    pub const fn min(mut self, v: f64) -> Setting {
        self.min = Some(v);
        self
    }
    pub const fn max(mut self, v: f64) -> Setting {
        self.max = Some(v);
        self
    }
    pub const fn alias(mut self, a: &'static str) -> Setting {
        self.alias = a;
        self
    }
}

pub struct Settings {
    map: BTreeMap<&'static str, ConfVal>,
}

impl Settings {
    pub fn parse(
        spec: &StepSpec,
        display_name: &str,
        descs: &[Setting],
    ) -> Result<Settings, Error> {
        let mut map = BTreeMap::new();
        for d in descs {
            let mut val = spec
                .settings
                .iter()
                .find(|(k, _)| k == d.key)
                .map(|(_, v)| v.clone());
            if val.is_none() && !d.alias.is_empty() {
                if let Some((_, v)) = spec.settings.iter().find(|(k, _)| k == d.alias) {
                    val = Some(v.clone());
                }
            }
            let val = match val {
                Some(v) => {
                    if d.typ == "enum" {
                        match &v {
                            ConfVal::Str(s) if d.values.contains(&s.as_str()) => v,
                            _ => {
                                return Err(Error::General(format!(
                                    "Invalid value for the Setting \"{}\" of the Step \"{}\". It must be one of the following: {}",
                                    d.key,
                                    display_name,
                                    d.values.join(",")
                                )))
                            }
                        }
                    } else {
                        let ok = match d.typ {
                            "number" => matches!(v, ConfVal::Num(_)),
                            "boolean" => matches!(v, ConfVal::Bool(_)),
                            "string" => matches!(v, ConfVal::Str(_)),
                            "table" => matches!(v, ConfVal::Table(_)),
                            _ => true,
                        };
                        if !ok {
                            return Err(Error::General(format!(
                                "Invalid value for the Setting \"{}\" of the Step \"{}\". It must be a {}",
                                d.key, display_name, d.typ
                            )));
                        }
                        if let ConfVal::Num(n) = v {
                            if let Some(m) = d.min {
                                if n < m {
                                    return Err(Error::General(format!(
                                        "Invalid value for the Setting \"{}\" of the Step \"{}\". It must be at least {}",
                                        d.key, display_name, m as i64
                                    )));
                                }
                            }
                            if let Some(m) = d.max {
                                if n > m {
                                    return Err(Error::General(format!(
                                        "Invalid value for the Setting \"{}\" of the Step \"{}\". The biggest allowed value is {}",
                                        d.key, display_name, m as i64
                                    )));
                                }
                            }
                        }
                        v
                    }
                }
                None => match d.def {
                    Some(x) => x.to_conf(),
                    None => {
                        return Err(Error::General(format!(
                            "The Setting \"{}\" was not provided for the Step \"{}\"",
                            d.key, display_name
                        )))
                    }
                },
            };
            map.insert(d.key, val);
        }
        Ok(Settings { map })
    }

    pub fn num(&self, k: &str) -> f64 {
        self.map.get(k).and_then(|v| v.as_num()).unwrap_or(0.0)
    }
    pub fn boolean(&self, k: &str) -> bool {
        self.map.get(k).and_then(|v| v.as_bool()).unwrap_or(false)
    }
    pub fn string(&self, k: &str) -> &str {
        self.map.get(k).and_then(|v| v.as_str()).unwrap_or("")
    }
    pub fn str_list(&self, k: &str) -> Vec<String> {
        match self.map.get(k) {
            Some(ConfVal::Table(items)) => items
                .iter()
                .filter_map(|(_, v)| v.as_str().map(|s| s.to_string()))
                .collect(),
            _ => Vec::new(),
        }
    }
}

pub mod add_vararg;
pub mod anti_tamper;
pub mod cff;
pub mod constant_array;
pub mod encrypt_strings;
pub mod numbers_to_expr;
pub mod pack;
pub mod proxify_locals;
pub mod split_strings;
pub mod vmify;
pub mod watermark;
pub mod watermark_check;
pub mod wrap_in_function;

// syms referenced by the given statements (closures included)
fn referenced_syms(ast: &Ast, roots: &[NodeId]) -> std::collections::HashSet<SymId> {
    let mut out = std::collections::HashSet::new();
    for root in roots {
        for n in ast.collect(*root) {
            match ast.kind(n) {
                Kind::Var { sym } | Kind::AssignVar { sym } => {
                    out.insert(*sym);
                }
                _ => {}
            }
        }
    }
    out
}

// syms a closure inside these statements captures: those must keep sharing one
// variable, so they stay upvalues instead of becoming step parameters
fn closure_syms(ast: &Ast, roots: &[NodeId]) -> std::collections::HashSet<SymId> {
    let mut fns = Vec::new();
    for root in roots {
        for n in ast.collect(*root) {
            if matches!(
                ast.kind(n),
                Kind::FuncLit { .. }
                    | Kind::FuncDecl { .. }
                    | Kind::LocalFuncDecl { .. }
                    | Kind::ClassMethod { .. }
            ) {
                fns.push(n);
            }
        }
    }
    let mut out = std::collections::HashSet::new();
    for f in fns {
        for n in ast.collect(f) {
            match ast.kind(n) {
                Kind::Var { sym } | Kind::AssignVar { sym } => {
                    out.insert(*sym);
                }
                _ => {}
            }
        }
    }
    out
}

// `return` anywhere inside the flattened statements has to leave the step
// function, so it becomes "store the values, then report the end state"
fn lower_returns(
    ast: &mut Ast,
    block: NodeId,
    ret_sym: SymId,
    pack_sym: SymId,
    params: &[NodeId],
    vararg: bool,
) {
    let stmts = match ast.kind(block).clone() {
        Kind::Block { stmts } => stmts,
        _ => return,
    };
    let mut out: Vec<NodeId> = Vec::with_capacity(stmts.len());
    for s in stmts {
        match ast.kind(s).clone() {
            Kind::Return { args } => {
                let sp = ast.span(s);
                let call = {
                    let p = ast.var(pack_sym);
                    ast.call(p, args)
                };
                let lhs = ast.add(Kind::AssignVar { sym: ret_sym });
                let store = ast.add(Kind::Assign {
                    lhs: vec![lhs],
                    rhs: vec![call],
                });
                ast.node_mut(store).span = sp;
                let mut rargs: Vec<NodeId> = vec![ast.nil()];
                rargs.extend(params.iter().copied());
                if vararg {
                    rargs.push(ast.vararg());
                }
                let ret = ast.add(Kind::Return { args: rargs });
                ast.node_mut(ret).span = sp;
                out.push(store);
                out.push(ret);
            }
            Kind::If {
                cond,
                body,
                elseifs,
                elsebody,
            } => {
                lower_returns(ast, body, ret_sym, pack_sym, params, vararg);
                for e in elseifs.iter() {
                    lower_returns(ast, e.body, ret_sym, pack_sym, params, vararg);
                }
                if let Some(eb) = elsebody {
                    lower_returns(ast, eb, ret_sym, pack_sym, params, vararg);
                }
                let _ = cond;
                out.push(s);
            }
            Kind::While { .. }
            | Kind::For { .. }
            | Kind::ForIn { .. }
            | Kind::Repeat { .. }
            | Kind::Do { .. } => {
                let mut kids = Vec::new();
                ast.children(s, &mut kids);
                for k in kids {
                    lower_returns(ast, k, ret_sym, pack_sym, params, vararg);
                }
                out.push(s);
            }
            _ => out.push(s),
        }
    }
    if let Kind::Block { stmts } = &mut ast.node_mut(block).kind {
        *stmts = out;
    }
}

fn contains_return(ast: &Ast, root: NodeId) -> bool {
    let mut stack = vec![root];
    while let Some(n) = stack.pop() {
        match ast.kind(n) {
            Kind::Return { .. } => return true,
            Kind::FuncLit { .. }
            | Kind::FuncDecl { .. }
            | Kind::LocalFuncDecl { .. }
            | Kind::ClassMethod { .. } => continue,
            _ => {}
        }
        let mut kids = Vec::new();
        ast.children(n, &mut kids);
        stack.extend(kids.iter().copied());
    }
    false
}

// `...` cannot cross a non vararg helper, so a body that reads varargs keeps a
// vararg step function (the super power of `return x, a, ...`).
fn uses_vararg(ast: &Ast, root: NodeId) -> bool {
    let mut stack = vec![root];
    while let Some(n) = stack.pop() {
        match ast.kind(n) {
            Kind::Vararg => return true,
            Kind::FuncLit { .. }
            | Kind::FuncDecl { .. }
            | Kind::LocalFuncDecl { .. }
            | Kind::ClassMethod { .. } => continue,
            _ => {}
        }
        let mut kids = Vec::new();
        ast.children(n, &mut kids);
        stack.extend(kids.iter().copied());
    }
    false
}

fn rewrite_syms(ast: &mut Ast, root: NodeId, map: &std::collections::HashMap<SymId, SymId>) {
    for n in ast.collect(root) {
        match ast.kind(n).clone() {
            Kind::Var { sym } => {
                if let Some(new) = map.get(&sym).copied() {
                    if let Kind::Var { sym } = &mut ast.node_mut(n).kind {
                        *sym = new;
                    }
                }
            }
            Kind::AssignVar { sym } => {
                if let Some(new) = map.get(&sym).copied() {
                    if let Kind::AssignVar { sym } = &mut ast.node_mut(n).kind {
                        *sym = new;
                    }
                }
            }
            _ => {}
        }
    }
}

// Fallback for bodies where a step function would need too many upvalues
// (Lua 5.1 allows 60): keep everything in one function and dispatch in place.
fn flatten_method_legacy(ast: &mut Ast, body: NodeId, rng: &mut crate::rng::Rng) {
    let stmts = match ast.kind(body).clone() {
        Kind::Block { stmts } => stmts,
        _ => return,
    };
    if stmts.is_empty() {
        return;
    }
    let state = ast.fresh_sym();
    let mut hoisted = Vec::new();
    let mut cases: Vec<(Option<NodeId>, bool)> = Vec::new();
    for s in stmts {
        match ast.kind(s).clone() {
            Kind::Nop => {}
            Kind::LocalDecl { syms, exprs, .. } => {
                let d = ast.add(Kind::LocalDecl {
                    syms: syms.clone(),
                    exprs: Vec::new(),
                    ids: Vec::new(),
                });
                let sp = ast.span(s);
                ast.node_mut(d).span = sp;
                hoisted.push(d);
                if !exprs.is_empty() {
                    let lhs: Vec<NodeId> = syms
                        .iter()
                        .map(|x| ast.add(Kind::AssignVar { sym: *x }))
                        .collect();
                    let node = ast.add(Kind::Assign { lhs, rhs: exprs });
                    ast.node_mut(node).span = sp;
                    cases.push((Some(node), false));
                }
            }
            Kind::LocalFuncDecl { .. } => {
                // Keep the declaration form: Luau derives function debug names
                // from `local function f` declarations, not from assignments.
                // The body has already been flattened in place.
                hoisted.push(s);
            }
            Kind::Class {
                modifier,
                open,
                name,
                target: _,
                sym,
                super_,
                members,
            } if sym.is_some() && modifier != crate::ast::ClassModifier::None => {
                let sym = sym.unwrap();
                let d = ast.add(Kind::LocalDecl {
                    syms: vec![sym],
                    exprs: Vec::new(),
                    ids: Vec::new(),
                });
                let sp = ast.span(s);
                ast.node_mut(d).span = sp;
                hoisted.push(d);
                let target = Some(ast.add(Kind::Var { sym }));
                let node = ast.add(Kind::Class {
                    modifier: crate::ast::ClassModifier::None,
                    open,
                    name,
                    target,
                    sym: None,
                    super_,
                    members,
                });
                ast.node_mut(node).span = sp;
                cases.push((Some(node), false));
            }
            Kind::Return { .. } => cases.push((Some(s), true)),
            _ => cases.push((Some(s), false)),
        }
    }
    if cases.is_empty() {
        return;
    }
    // dispatch state values live in one flat table: the tree compares against
    // `T[k]` instead of a bare literal, so the split positions cannot be read
    // off the source, and each leaf only has to run its own statement (the
    // descent has already picked exactly one leaf, so no equality test).
    let total = cases.len();
    let mut values: Vec<i64> = Vec::with_capacity(total);
    let mut v = rng.range(11, 601);
    for i in 0..total {
        if i > 0 {
            v += rng.range(3, 71);
        }
        values.push(v);
    }
    let table = ast.fresh_sym();
    let mut entries: Vec<NodeId> = Vec::with_capacity(total);
    for val in values.iter().copied() {
        let n = ast.num(val as f64);
        entries.push(ast.add(Kind::TableEntry { value: n }));
    }
    let tbl = ast.add(Kind::Table { entries });
    let tbl_decl = ast.add(Kind::LocalDecl {
        syms: vec![table],
        exprs: vec![tbl],
        ids: Vec::new(),
    });
    hoisted.push(tbl_decl);
    let base = ast.var(table);
    let one = ast.num(1.0);
    let init = ast.index_bracket(base, one);
    let state_decl = ast.add(Kind::LocalDecl {
        syms: vec![state],
        exprs: vec![init],
        ids: Vec::new(),
    });
    fn leaf(
        ast: &mut Ast,
        state: crate::ast::SymId,
        values: &[i64],
        idx: usize,
        case: Option<NodeId>,
        terminal: bool,
    ) -> NodeId {
        let total = values.len();
        let mut body_stmts = Vec::new();
        if let Some(c) = case {
            body_stmts.push(c);
        }
        if !terminal {
            let lhs = ast.add(Kind::AssignVar { sym: state });
            let rhs = if idx + 1 == total {
                ast.num(0.0)
            } else {
                ast.num(values[idx + 1] as f64)
            };
            let next = ast.add(Kind::Assign {
                lhs: vec![lhs],
                rhs: vec![rhs],
            });
            body_stmts.push(next);
        }
        ast.block(body_stmts)
    }

    fn tree(
        ast: &mut Ast,
        state: crate::ast::SymId,
        table: crate::ast::SymId,
        values: &[i64],
        cases: &[(Option<NodeId>, bool)],
        l: usize,
        r: usize,
    ) -> NodeId {
        if r - l == 1 {
            let (case, terminal) = cases[l];
            return leaf(ast, state, values, l, case, terminal);
        }
        let mid = (l + r) / 2;
        let left = tree(ast, state, table, values, cases, l, mid);
        let right = tree(ast, state, table, values, cases, mid, r);
        let lhs = ast.add(Kind::Var { sym: state });
        let base = ast.var(table);
        let key = ast.num(mid as f64);
        let rhs = ast.index_bracket(base, key);
        let cond = ast.add(Kind::Le { lhs, rhs });
        let ifnode = ast.add(Kind::If {
            cond,
            body: left,
            elseifs: Vec::new(),
            elsebody: Some(right),
        });
        ast.block(vec![ifnode])
    }

    let cases_ref = cases.clone();
    let tree_block = tree(ast, state, table, &values, &cases_ref, 0, cases.len());
    let lhs = ast.add(Kind::Var { sym: state });
    let zero = ast.num(0.0);
    let done_cond = ast.add(Kind::Eq { lhs, rhs: zero });
    let brk = ast.add(Kind::Break { loop_: None });
    let done_body = ast.block(vec![brk]);
    let done_if = ast.add(Kind::If {
        cond: done_cond,
        body: done_body,
        elseifs: Vec::new(),
        elsebody: None,
    });
    let mut wstmts = match ast.kind(tree_block).clone() {
        Kind::Block { stmts } => stmts,
        _ => Vec::new(),
    };
    wstmts.push(done_if);
    let wbody = ast.block(wstmts);
    let cond = ast.add(Kind::Bool { value: true });
    let while_node = ast.add(Kind::While { body: wbody, cond });
    let mut out = hoisted;
    out.push(state_decl);
    out.push(while_node);
    if let Kind::Block { stmts } = &mut ast.node_mut(body).kind {
        *stmts = out;
    }
}


// Control flow flattening in the "multi return state machine" shape:
//
//   local function S(X, p1, p2, ...)      -- one branch per original statement
//       if X < t then ... end             -- the branches are not in source order
//       ...                               -- every branch ends with
//   end                                   --   return <next state>, p1, p2, ...
//   local X = <random state>
//   while X do X, a, b = S(X, a, b) end
//   return H(R, 1, R.n)                   -- only when the body returns values
fn flatten_method(ast: &mut Ast, body: NodeId, rng: &mut crate::rng::Rng) {
    let stmts = match ast.kind(body).clone() {
        Kind::Block { stmts } => stmts,
        _ => return,
    };
    if stmts.is_empty() {
        return;
    }
    let mut hoisted = Vec::new();
    let mut locals: Vec<SymId> = Vec::new();
    let mut cases: Vec<(Option<NodeId>, bool)> = Vec::new();
    for s in stmts {
        match ast.kind(s).clone() {
            Kind::Nop => {}
            Kind::LocalDecl { syms, exprs, .. } => {
                let d = ast.add(Kind::LocalDecl {
                    syms: syms.clone(),
                    exprs: Vec::new(),
                    ids: Vec::new(),
                });
                let sp = ast.span(s);
                ast.node_mut(d).span = sp;
                hoisted.push(d);
                locals.extend(syms.iter().copied());
                if !exprs.is_empty() {
                    let lhs: Vec<NodeId> = syms
                        .iter()
                        .map(|x| ast.add(Kind::AssignVar { sym: *x }))
                        .collect();
                    let node = ast.add(Kind::Assign { lhs, rhs: exprs });
                    ast.node_mut(node).span = sp;
                    cases.push((Some(node), false));
                }
            }
            Kind::LocalFuncDecl { .. } => {
                // Keep the declaration form: Luau derives function debug names
                // from `local function f` declarations, not from assignments.
                // The body has already been flattened in place.
                hoisted.push(s);
            }
            Kind::Class {
                modifier,
                open,
                name,
                target: _,
                sym,
                super_,
                members,
            } if sym.is_some() && modifier != crate::ast::ClassModifier::None => {
                let sym = sym.unwrap();
                let d = ast.add(Kind::LocalDecl {
                    syms: vec![sym],
                    exprs: Vec::new(),
                    ids: Vec::new(),
                });
                let sp = ast.span(s);
                ast.node_mut(d).span = sp;
                hoisted.push(d);
                locals.push(sym);
                let target = Some(ast.add(Kind::Var { sym }));
                let node = ast.add(Kind::Class {
                    modifier: crate::ast::ClassModifier::None,
                    open,
                    name,
                    target,
                    sym: None,
                    super_,
                    members,
                });
                ast.node_mut(node).span = sp;
                cases.push((Some(node), false));
            }
            Kind::Return { .. } => cases.push((Some(s), true)),
            _ => cases.push((Some(s), false)),
        }
    }
    if cases.is_empty() {
        return;
    }

    // only locals the statements actually touch travel through the step tuple,
    // and never one that a closure inside those statements captures
    let case_nodes: Vec<NodeId> = cases.iter().filter_map(|(c, _)| *c).collect();
    let touched = referenced_syms(ast, &case_nodes);
    // any closure in the body keeps sharing the outer variable, whether it
    // sits in a statement or in one of the hoisted `local function` decls
    let captured = closure_syms(ast, &[body]);
    let mut threaded: Vec<SymId> = Vec::new();
    for s in locals.iter().copied() {
        if touched.contains(&s) && !captured.contains(&s) && !threaded.contains(&s) {
            threaded.push(s);
        }
    }
    // a step function may only hold 60 upvalues in Lua 5.1: every local we
    // cannot thread would cost one, so fall back to the in place dispatcher
    let upvalue_estimate = touched.len().saturating_sub(threaded.len());
    if upvalue_estimate > 45 {
        flatten_method_legacy(ast, body, rng);
        return;
    }
    let params: Vec<SymId> = threaded.iter().map(|_| ast.fresh_sym()).collect();
    if !params.is_empty() {
        let map: std::collections::HashMap<SymId, SymId> =
            threaded.iter().copied().zip(params.iter().copied()).collect();
        let nodes: Vec<NodeId> = cases.iter().filter_map(|(c, _)| *c).collect();
        for n in nodes {
            rewrite_syms(ast, n, &map);
        }
    }

    let n = cases.len();
    // random state numbers, at most five digits, never zero (zero ends the loop)
    let mut states: Vec<i64> = Vec::with_capacity(n);
    let mut used = std::collections::HashSet::new();
    while states.len() < n {
        let v = rng.range(1024, 99999);
        if used.insert(v) {
            states.push(v);
        }
    }
    // the dispatch tree is ordered by value, so the source order is not visible
    let mut order: Vec<(i64, usize)> = states.iter().copied().zip(0..n).collect();
    order.sort_by_key(|(v, _)| *v);

    let xp = ast.fresh_sym();
    let xo = ast.fresh_sym();
    let step_sym = ast.fresh_sym();
    let param_vars: Vec<NodeId> = params.iter().map(|p| ast.var(*p)).collect();
    let vararg_body = case_nodes.iter().any(|c| uses_vararg(ast, *c));
    let has_return = case_nodes.iter().any(|c| contains_return(ast, *c));
    let ret_sym = ast.fresh_sym();
    let pack_sym = ast.fresh_sym();
    let unpack_sym = ast.fresh_sym();
    if has_return {
        // a `return` stores its values and ends the machine: the bare form
        // becomes the store itself, nested ones are rewritten in place
        for (case, terminal) in cases.iter_mut() {
            let Some(c) = *case else { continue };
            if *terminal {
                let Kind::Return { args } = ast.kind(c).clone() else {
                    continue;
                };
                let sp = ast.span(c);
                let call = {
                    let p = ast.var(pack_sym);
                    ast.call(p, args)
                };
                let lhs = ast.add(Kind::AssignVar { sym: ret_sym });
                let store = ast.add(Kind::Assign {
                    lhs: vec![lhs],
                    rhs: vec![call],
                });
                ast.node_mut(store).span = sp;
                *case = Some(store);
            } else {
                // the case is a single statement: wrap it so nested returns
                // (inside `if`/loops) are rewritten around it
                let sp = ast.span(c);
                let blk = ast.add(Kind::Block { stmts: vec![c] });
                ast.node_mut(blk).span = sp;
                lower_returns(ast, blk, ret_sym, pack_sym, &param_vars, vararg_body);
                let stmts = match ast.kind(blk).clone() {
                    Kind::Block { stmts } => stmts,
                    _ => vec![c],
                };
                *case = Some(if stmts.len() == 1 { stmts[0] } else { blk });
            }
        }
    }

    // the dispatch bounds live in one flat table (sorted state values), so the
    // tree compares against `t[k]` instead of a literal, and the leaves no
    // longer need their own `if X == <state>` test
    let table = ast.fresh_sym();
    let mut entries: Vec<NodeId> = Vec::with_capacity(n);
    for &(state, _) in order.iter() {
        let v = ast.num(state as f64);
        entries.push(ast.add(Kind::TableEntry { value: v }));
    }
    let tbl = ast.add(Kind::Table { entries });
    let tbl_decl = ast.add(Kind::LocalDecl {
        syms: vec![table],
        exprs: vec![tbl],
        ids: Vec::new(),
    });

    // position of every case inside the sorted table, so a leaf can address the
    // state of the *next statement* without writing its value out literally
    let mut rank = vec![0usize; n];
    for (pos, &(_, idx)) in order.iter().enumerate() {
        rank[idx] = pos;
    }

    let mut leaves: Vec<(i64, NodeId)> = Vec::with_capacity(n);
    for &(state, idx) in order.iter() {
        let (case, terminal) = cases[idx];
        let mut body_stmts: Vec<NodeId> = Vec::new();
        if let Some(c) = case {
            body_stmts.push(c);
        }
        let mut args: Vec<NodeId> = Vec::new();
        if terminal || idx + 1 >= n {
            args.push(ast.nil());
        } else {
            args.push(ast.num(states[idx + 1] as f64));
        }
        args.extend(param_vars.iter().copied());
        if vararg_body {
            args.push(ast.vararg());
        }
        body_stmts.push(ast.add(Kind::Return { args }));
        leaves.push((state, ast.block(body_stmts)));
    }

    fn tree(
        ast: &mut Ast,
        rng: &mut crate::rng::Rng,
        xp: SymId,
        table: SymId,
        leaves: &[(i64, NodeId)],
        l: usize,
        r: usize,
    ) -> NodeId {
        if r - l == 1 {
            return leaves[l].1;
        }
        let mid = l + (r - l) / 2;
        let left = tree(ast, rng, xp, table, leaves, l, mid);
        let right = tree(ast, rng, xp, table, leaves, mid, r);
        let style = rng.range(1, 3);
        let tmid = {
            let base = ast.var(table);
            let key = ast.num(mid as f64);
            ast.index_bracket(base, key)
        };
        let x = ast.var(xp);
        let cond = match style {
            1 => ast.add(Kind::Le { lhs: x, rhs: tmid }),
            2 => ast.add(Kind::Ge { lhs: tmid, rhs: x }),
            _ => {
                let base = ast.var(table);
                let key = ast.num((mid + 1) as f64);
                let rhs = ast.index_bracket(base, key);
                ast.add(Kind::Lt { lhs: x, rhs })
            }
        };
        let ifn = ast.add(Kind::If {
            cond,
            body: left,
            elseifs: Vec::new(),
            elsebody: Some(right),
        });
        ast.block(vec![ifn])
    }

    let step_tree = tree(ast, rng, xp, table, &leaves, 0, n);
    let mut step_args: Vec<NodeId> = vec![ast.var(xp)];
    step_args.extend(params.iter().map(|p| ast.var(*p)));
    if vararg_body {
        step_args.push(ast.vararg());
    }
    let step_fn = ast.add(Kind::LocalFuncDecl {
        sym: step_sym,
        args: step_args,
        body: step_tree,
    });

    let mut out = hoisted;
    if has_return {
        // the return values are packed so the driver can hand them back out
        out.push(ast.add(Kind::LocalDecl {
            syms: vec![ret_sym],
            exprs: Vec::new(),
            ids: Vec::new(),
        }));
        let table_unpack = {
            let t = ast.global("table");
            ast.index_str(t, "unpack")
        };
        let unpack_global = ast.global("unpack");
        let either = ast.add(Kind::Or {
            lhs: table_unpack,
            rhs: unpack_global,
        });
        out.push(ast.add(Kind::LocalDecl {
            syms: vec![unpack_sym],
            exprs: vec![either],
            ids: Vec::new(),
        }));
        let pack_table = {
            let va = ast.vararg();
            let select = ast.global("select");
            let hash = ast.string("#");
            let count = ast.call(select, vec![hash, va]);
            let key = ast.string("n");
            let keyed = ast.add(Kind::KeyedEntry {
                key,
                value: count,
            });
            let tail = ast.vararg();
            let item = ast.add(Kind::TableEntry { value: tail });
            ast.add(Kind::Table {
                entries: vec![keyed, item],
            })
        };
        let pack_body = {
            let ret = ast.add(Kind::Return {
                args: vec![pack_table],
            });
            ast.block(vec![ret])
        };
        let pack_args = vec![ast.vararg()];
        out.push(ast.add(Kind::LocalFuncDecl {
            sym: pack_sym,
            args: pack_args,
            body: pack_body,
        }));
    }
    out.push(tbl_decl);
    out.push(step_fn);

    let state_decl = {
        let base = ast.var(table);
        let key = ast.num((rank[0] + 1) as f64);
        let init = ast.index_bracket(base, key);
        ast.add(Kind::LocalDecl {
            syms: vec![xo],
            exprs: vec![init],
            ids: Vec::new(),
        })
    };
    out.push(state_decl);

    let while_node = {
        let mut lhs: Vec<NodeId> = vec![ast.add(Kind::AssignVar { sym: xo })];
        let mut call_args: Vec<NodeId> = vec![ast.var(xo)];
        for s in threaded.iter().copied() {
            lhs.push(ast.add(Kind::AssignVar { sym: s }));
            call_args.push(ast.var(s));
        }
        if vararg_body {
            call_args.push(ast.vararg());
        }
        let call = {
            let f = ast.var(step_sym);
            ast.call(f, call_args)
        };
        let assign = ast.add(Kind::Assign {
            lhs,
            rhs: vec![call],
        });
        let body = ast.block(vec![assign]);
        let cond = ast.var(xo);
        ast.add(Kind::While { body, cond })
    };
    out.push(while_node);

    if has_return {
        // a body that falls off its end never filled the buffer: just end
        let call = {
            let h = ast.var(unpack_sym);
            let r = ast.var(ret_sym);
            let one = ast.num(1.0);
            let buf = ast.var(ret_sym);
            let len = ast.index_str(buf, "n");
            ast.call(h, vec![r, one, len])
        };
        let ret = ast.add(Kind::Return { args: vec![call] });
        let cond = ast.var(ret_sym);
        let body = ast.block(vec![ret]);
        out.push(ast.add(Kind::If {
            cond,
            body,
            elseifs: Vec::new(),
            elsebody: None,
        }));
    }

    if let Kind::Block { stmts } = &mut ast.node_mut(body).kind {
        *stmts = out;
    }
}

pub(crate) fn flatten_dispatch(ast: &mut Ast, rng: &mut crate::rng::Rng) {
    if ast.dispatched || ast.line_mode {
        return;
    }
    ast.dispatched = true;
    let nodes: Vec<NodeId> = ast.collect(ast.root);
    let mut fns = Vec::new();
    for n in nodes {
        match ast.kind(n).clone() {
            Kind::FuncLit { body, .. }
            | Kind::FuncDecl { body, .. }
            | Kind::LocalFuncDecl { body, .. }
            | Kind::ClassMethod { body, .. } => fns.push(body),
            _ => {}
        }
    }
    for b in fns {
        flatten_method(ast, b, rng);
    }
    if let Kind::Top { body } = ast.node(ast.root).kind {
        flatten_method(ast, body, rng);
    }
}

pub fn build(cfg: &Config) -> Result<Vec<Box<dyn Step>>, Error> {
    let mut out: Vec<Box<dyn Step>> = Vec::new();
    for spec in &cfg.steps {
        out.push(make(spec)?);
    }
    Ok(out)
}

pub fn make(spec: &StepSpec) -> Result<Box<dyn Step>, Error> {
    let s = match spec.name.as_str() {
        "WrapInFunction" => Box::new(wrap_in_function::WrapInFunction::new(spec)?) as Box<dyn Step>,
        "AddVararg" => Box::new(add_vararg::AddVararg::new(spec)?),
        "SplitStrings" => Box::new(split_strings::SplitStrings::new(spec)?),
        "Cff" | "ControlFlowFlattening" => Box::new(cff::Cff::new(spec)?),
        "FlattenDispatch" => Box::new(cff::FlattenDispatch::new(spec)?),
        "Vmify" => Box::new(vmify::Vmify::new(spec)?),
        "ConstantArray" => Box::new(constant_array::ConstantArray::new(spec)?),
        "ProxifyLocals" => Box::new(proxify_locals::ProxifyLocals::new(spec)?),
        "AntiTamper" => Box::new(anti_tamper::AntiTamper::new(spec)?),
        "EncryptStrings" => Box::new(encrypt_strings::EncryptStrings::new(spec)?),
        "NumbersToExpressions" => Box::new(numbers_to_expr::NumbersToExpressions::new(spec)?),
        "WatermarkCheck" => Box::new(watermark_check::WatermarkCheck::new(spec)?),
        "Pack" => Box::new(pack::Pack::new(spec)?),
        other => {
            return Err(Error::General(format!(
                "The Step \"{}\" was not found!",
                other
            )))
        }
    };
    Ok(s)
}
