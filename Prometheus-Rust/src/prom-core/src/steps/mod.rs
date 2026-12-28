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

// The dispatcher state is intentionally visible as `_` in generated output.
fn dispatcher_state_sym(ast: &mut Ast) -> SymId {
    let sym = ast.sym("_");
    ast.syms[sym as usize].keep_name = true;
    sym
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
    let state = dispatcher_state_sym(ast);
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
//   local X = <rank of the first case>
//   while X do X, a, b = S(X, a, b) end
//   return H(R, 1, R.n)                   -- only when the body returns values
// The rank permutation and successor edges are rebuilt at load time by the
// shared init helper (per-machine algorithm family and encoded store layout,
// mirrored by init_perm), so neither appears in the output.
fn prime_at_least(mut c: i64) -> i64 {
    fn is_prime(v: i64) -> bool {
        if v < 2 {
            return false;
        }
        let mut d = 2i64;
        while d * d <= v {
            if v % d == 0 {
                return false;
            }
            d += 1;
        }
        true
    }
    while !is_prime(c) {
        c += 1;
    }
    c
}

// Rank permutation for one machine, mirrored by the shared load-time helper
// so compiler and artifact agree while the permutation never appears in the
// output. mode 1: backward Fisher-Yates over a Lehmer LCG (seed, p1 =
// multiplier, p2 = modulus); mode 2: forward Fisher-Yates; mode 3: keyed
// permutation by order statistics of (p1*k+p2)%p3. Returns perm[c] = rank
// (0-based) of case c.
fn init_perm(n: usize, mode: i64, seed: i64, p1: i64, p2: i64, p3: i64) -> Vec<usize> {
    let mut perm: Vec<usize> = (0..n).collect();
    match mode {
        1 => {
            let mut x = seed.rem_euclid(p2).max(1);
            let mut i = n;
            while i >= 2 {
                i -= 1;
                x = (x * p1) % p2;
                let j = (x % (i as i64 + 1)) as usize;
                perm.swap(i, j);
            }
        }
        2 => {
            let mut x = seed.rem_euclid(p2).max(1);
            for i in 0..n.saturating_sub(1) {
                x = (x * p1) % p2;
                let j = i + (x % ((n - i) as i64)) as usize;
                perm.swap(i, j);
            }
        }
        _ => {
            let v: Vec<i64> = (0..n).map(|k| (p1 * k as i64 + p2) % p3).collect();
            for k in 0..n {
                perm[k] = (0..n).filter(|&j| v[j] < v[k]).count();
            }
        }
    }
    perm
}

fn flatten_method(
    ast: &mut Ast,
    body: NodeId,
    rng: &mut crate::rng::Rng,
    store: SymId,
    init_helper: SymId,
    init_method: &str,
    pack_sym: SymId,
    needs_pack: &mut bool,
    slot: &mut usize,
    inits: &mut Vec<NodeId>,
) {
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
    // The dispatcher runs on *ranks* 1..n: small integers, so the tree compares
    // against literal bounds and no threshold table has to be read per step.
    // The case bodies sit at shuffled ranks, and the successor of a rank lives
    // in `store`, which the artifact rebuilds at load time from a seed -- neither
    // the edge set nor the source order is written out anywhere.
    // per-machine load-time init: algorithm family, its parameters, and the
    // encoded store layout (stride/offset), all drawn per flattened function
    const LEHMER_MULTS: [i64; 4] = [48271, 69621, 16807, 39373];
    let mode: i64 = if n > 512 {
        1 + rng.below(2) as i64
    } else {
        1 + rng.below(3) as i64
    };
    let seed = rng.range(1, 2_147_483_646);
    let (p1, p2, p3): (i64, i64, i64) = if mode == 3 {
        let prime = prime_at_least((n + 1 + rng.below(64)) as i64);
        (rng.range(1, prime - 1), rng.range(0, prime - 1), prime)
    } else {
        (LEHMER_MULTS[rng.below(LEHMER_MULTS.len())], 2_147_483_647, 0)
    };
    let stride = 1 + rng.below(4) as i64;
    let off = rng.range(0, 3);
    let perm = init_perm(n, mode, seed, p1, p2, p3);
    let mut body_of_rank = vec![0usize; n];
    for k in 0..n {
        body_of_rank[perm[k]] = k;
    }
    let base = *slot;
    *slot += stride as usize * (n + 1) + off as usize + 1;

    let xp = dispatcher_state_sym(ast);
    let xo = dispatcher_state_sym(ast);
    let step_sym = ast.fresh_sym();
    let param_vars: Vec<NodeId> = params.iter().map(|p| ast.var(*p)).collect();
    let vararg_body = case_nodes.iter().any(|c| uses_vararg(ast, *c));
    let has_return = case_nodes.iter().any(|c| contains_return(ast, *c));
    let ret_sym = ast.fresh_sym();
    let unpack_sym = ast.fresh_sym();
    if has_return {
        *needs_pack = true;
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

    // The shared load-time helper builds this machine's permutation and edges.
    let n_arg = ast.num(n.max(1) as f64);
    let seed_arg = ast.num(seed as f64);
    let base_arg = ast.num(base as f64);
    let mode_arg = ast.num(mode as f64);
    let p1_arg = ast.num(p1 as f64);
    let p2_arg = ast.num(p2 as f64);
    let p3_arg = ast.num(p3 as f64);
    let stride_arg = ast.num(stride as f64);
    let off_arg = ast.num(off as f64);
    let helper = ast.var(init_helper);
    let init_call = ast.add(Kind::PassSelfCallStmt {
        base: helper,
        name: init_method.to_string(),
        args: vec![
            n_arg, seed_arg, base_arg, mode_arg, p1_arg, p2_arg, p3_arg, stride_arg, off_arg,
        ],
    });
    inits.push(init_call);

    // one leaf per rank, body = the case that was shuffled onto that rank
    let mut leaves: Vec<(i64, NodeId)> = Vec::with_capacity(n);
    for r in 0..n {
        let idx = body_of_rank[r];
        let (case, terminal) = cases[idx];
        let mut body_stmts: Vec<NodeId> = Vec::new();
        if let Some(c) = case {
            body_stmts.push(c);
        }
        let mut args: Vec<NodeId> = Vec::new();
        if terminal || idx + 1 >= n {
            args.push(ast.nil());
        } else {
            // next rank from the table the artifact rebuilt at load time;
            // the key is computed from X with this machine's stride/offset
            let xv = ast.var(xp);
            let stride_n = ast.num(stride as f64);
            let prod = ast.add(Kind::Mul {
                lhs: stride_n,
                rhs: xv,
            });
            let base_off = ast.num((base + off as usize) as f64);
            let key = ast.add(Kind::Add {
                lhs: base_off,
                rhs: prod,
            });
            let st = ast.var(store);
            args.push(ast.index_bracket(st, key));
        }
        args.extend(param_vars.iter().copied());
        if vararg_body {
            args.push(ast.vararg());
        }
        body_stmts.push(ast.add(Kind::Return { args }));
        leaves.push(((r + 1) as i64, ast.block(body_stmts)));
    }

    fn tree(
        ast: &mut Ast,
        rng: &mut crate::rng::Rng,
        xp: SymId,
        leaves: &[(i64, NodeId)],
        l: usize,
        r: usize,
    ) -> NodeId {
        if r - l == 1 {
            return leaves[l].1;
        }
        let mid = l + (r - l) / 2;
        let left = tree(ast, rng, xp, leaves, l, mid);
        let right = tree(ast, rng, xp, leaves, mid, r);
        let style = rng.range(1, 3);
        let x = ast.var(xp);
        // leaves are laid out by rank, so the split is the literal boundary
        let cond = match style {
            1 => {
                let mid_n = ast.num(mid as f64);
                ast.add(Kind::Le { lhs: x, rhs: mid_n })
            }
            2 => {
                let mid_n = ast.num(mid as f64);
                ast.add(Kind::Ge { lhs: mid_n, rhs: x })
            }
            _ => {
                let next = ast.num((mid + 1) as f64);
                ast.add(Kind::Lt { lhs: x, rhs: next })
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

    let step_tree = tree(ast, rng, xp, &leaves, 0, n);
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
    }
    out.push(step_fn);

    let state_decl = {
        // case 0 starts the machine, at whatever rank it was shuffled onto
        let start = ast.num((perm[0] + 1) as f64);
        ast.add(Kind::LocalDecl {
            syms: vec![xo],
            exprs: vec![start],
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

fn random_init_method(rng: &mut Rng) -> String {
    // An uppercase first letter keeps the colon-call name valid in both targets.
    let first = (b'A' + rng.range(0, 25) as u8) as char;
    let second = (b'a' + rng.range(0, 25) as u8) as char;
    format!("{first}{second}")
}

fn hx_set_var(ast: &mut Ast, s: SymId, e: NodeId) -> NodeId {
    let l = ast.add(Kind::AssignVar { sym: s });
    ast.add(Kind::Assign { lhs: vec![l], rhs: vec![e] })
}

fn hx_decl(ast: &mut Ast, s: SymId, e: NodeId) -> NodeId {
    ast.add(Kind::LocalDecl {
        syms: vec![s],
        exprs: vec![e],
        ids: Vec::new(),
    })
}

fn hx_index(ast: &mut Ast, base: SymId, idx: NodeId) -> NodeId {
    let b = ast.var(base);
    ast.add(Kind::Index {
        base: b,
        index: idx,
        dot: false,
    })
}

fn hx_set_index(ast: &mut Ast, base: SymId, idx: NodeId, val: NodeId) -> NodeId {
    let b = ast.var(base);
    let l = ast.add(Kind::AssignIndex {
        base: b,
        index: idx,
        dot: false,
    });
    ast.add(Kind::Assign {
        lhs: vec![l],
        rhs: vec![val],
    })
}

fn hx_for(
    ast: &mut Ast,
    s: SymId,
    init: NodeId,
    fin: NodeId,
    inc: f64,
    body: Vec<NodeId>,
) -> NodeId {
    let step = ast.num(inc);
    let b = ast.block(body);
    ast.add(Kind::For {
        sym: s,
        init,
        fin,
        inc: step,
        body: b,
        id: 0,
    })
}

fn hx_add(ast: &mut Ast, a: NodeId, b: NodeId) -> NodeId {
    ast.add(Kind::Add { lhs: a, rhs: b })
}

fn hx_sub(ast: &mut Ast, a: NodeId, b: NodeId) -> NodeId {
    ast.add(Kind::Sub { lhs: a, rhs: b })
}

fn hx_mul(ast: &mut Ast, a: NodeId, b: NodeId) -> NodeId {
    ast.add(Kind::Mul { lhs: a, rhs: b })
}

fn hx_mod(ast: &mut Ast, a: NodeId, b: NodeId) -> NodeId {
    ast.add(Kind::Mod { lhs: a, rhs: b })
}

fn hx_lt(ast: &mut Ast, a: NodeId, b: NodeId) -> NodeId {
    ast.add(Kind::Lt { lhs: a, rhs: b })
}

fn hx_eq(ast: &mut Ast, a: NodeId, b: NodeId) -> NodeId {
    ast.add(Kind::Eq { lhs: a, rhs: b })
}

fn hx_sub_one(ast: &mut Ast, a: NodeId) -> NodeId {
    let one = ast.num(1.0);
    hx_sub(ast, a, one)
}

/// Shared load-time helper: rebuilds one machine's rank permutation and
/// successor edges into the shared store. (c, S, F, k, mode, p1, p2, p3,
/// stride, off): mode 1/2 = Fisher-Yates (backward/forward) over a Lehmer
/// LCG with multiplier p1 modulo p2 seeded by F; mode 3 = keyed permutation
/// by order statistics of (p1*i+p2)%p3. Edges are written at encoded keys
/// k + stride*(rank+1) + off, matching the leaf tails' computed index.
/// Every local below is declared exactly once: bind rejects a symbol with
/// multiple declarations even across sibling scopes, so each branch gets
/// its own x/i/j symbols.
fn build_init_helper(ast: &mut Ast, store: SymId, sym: SymId, method_name: &str) -> NodeId {
    let n_s = ast.fresh_sym();
    let seed_s = ast.fresh_sym();
    let base_s = ast.fresh_sym();
    let mode_s = ast.fresh_sym();
    let p1_s = ast.fresh_sym();
    let p2_s = ast.fresh_sym();
    let p3_s = ast.fresh_sym();
    let stride_s = ast.fresh_sym();
    let off_s = ast.fresh_sym();
    let t_s = ast.fresh_sym();
    let bx1_s = ast.fresh_sym();
    let bi1_s = ast.fresh_sym();
    let bj1_s = ast.fresh_sym();
    let bx2_s = ast.fresh_sym();
    let bi2_s = ast.fresh_sym();
    let bj2_s = ast.fresh_sym();
    let v_s = ast.fresh_sym();
    let iv_s = ast.fresh_sym();
    let irk_s = ast.fresh_sym();
    let j2_s = ast.fresh_sym();
    let r_s = ast.fresh_sym();
    let kk_s = ast.fresh_sym();
    let nk_s = ast.fresh_sym();

    // local t = {[0]=0}  (identity defaults via `or` fallbacks, as before)
    let zero_key = ast.num(0.0);
    let zero_value = ast.num(0.0);
    let zero_entry = ast.add(Kind::KeyedEntry {
        key: zero_key,
        value: zero_value,
    });
    let t_table = ast.add(Kind::Table {
        entries: vec![zero_entry],
    });
    let t_decl = hx_decl(ast, t_s, t_table);

    // x = (x*p1)%p2, shared by both Fisher-Yates branches (per-branch x sym)
    let make_update_x = |ast: &mut Ast, xs: SymId| {
        let xv = ast.var(xs);
        let p1v = ast.var(p1_s);
        let mul = hx_mul(ast, xv, p1v);
        let p2v = ast.var(p2_s);
        let m = hx_mod(ast, mul, p2v);
        hx_set_var(ast, xs, m)
    };
    // t[i],t[j] = t[j]or j, t[i]or i  (per-branch i/j syms)
    let make_swap = |ast: &mut Ast, is: SymId, js: SymId| {
        let lib = ast.var(t_s);
        let lik = ast.var(is);
        let li = ast.add(Kind::AssignIndex {
            base: lib,
            index: lik,
            dot: false,
        });
        let ljb = ast.var(t_s);
        let ljk = ast.var(js);
        let lj = ast.add(Kind::AssignIndex {
            base: ljb,
            index: ljk,
            dot: false,
        });
        let rjb = ast.var(t_s);
        let rjk = ast.var(js);
        let rj_idx = ast.add(Kind::Index {
            base: rjb,
            index: rjk,
            dot: false,
        });
        let rjf = ast.var(js);
        let rj_or = ast.add(Kind::Or {
            lhs: rj_idx,
            rhs: rjf,
        });
        let rib = ast.var(t_s);
        let rik = ast.var(is);
        let ri_idx = ast.add(Kind::Index {
            base: rib,
            index: rik,
            dot: false,
        });
        let rif = ast.var(is);
        let ri_or = ast.add(Kind::Or {
            lhs: ri_idx,
            rhs: rif,
        });
        ast.add(Kind::Assign {
            lhs: vec![li, lj],
            rhs: vec![rj_or, ri_or],
        })
    };

    // mode 1: backward Fisher-Yates
    let seed_read1 = ast.var(seed_s);
    let x_decl1 = hx_decl(ast, bx1_s, seed_read1);
    let upd1 = make_update_x(ast, bx1_s);
    let x_for_j = ast.var(bx1_s);
    let i_for_j = ast.var(bi1_s);
    let one_a = ast.num(1.0);
    let j_bound = hx_add(ast, i_for_j, one_a);
    let j_val1 = hx_mod(ast, x_for_j, j_bound);
    let j_decl1 = hx_decl(ast, bj1_s, j_val1);
    let swap1 = make_swap(ast, bi1_s, bj1_s);
    let loop1_body = ast.block(vec![upd1, j_decl1, swap1]);
    let n_for_start = ast.var(n_s);
    let start1 = hx_sub_one(ast, n_for_start);
    let fin1 = ast.num(1.0);
    let inc1 = ast.num(-1.0);
    let loop1 = ast.add(Kind::For {
        sym: bi1_s,
        init: start1,
        fin: fin1,
        inc: inc1,
        body: loop1_body,
        id: 0,
    });
    let branch1 = ast.block(vec![x_decl1, loop1]);

    // mode 2: forward Fisher-Yates
    let seed_read2 = ast.var(seed_s);
    let x_decl2 = hx_decl(ast, bx2_s, seed_read2);
    let upd2 = make_update_x(ast, bx2_s);
    let n_for_range = ast.var(n_s);
    let i_for_range = ast.var(bi2_s);
    let range_span = hx_sub(ast, n_for_range, i_for_range);
    let x_for_mod = ast.var(bx2_s);
    let mod_val = hx_mod(ast, x_for_mod, range_span);
    let i_for_j2 = ast.var(bi2_s);
    let j_val2 = hx_add(ast, i_for_j2, mod_val);
    let j_decl2 = hx_decl(ast, bj2_s, j_val2);
    let swap2 = make_swap(ast, bi2_s, bj2_s);
    let loop2_body = ast.block(vec![upd2, j_decl2, swap2]);
    let init2 = ast.num(0.0);
    let n_for_fin = ast.var(n_s);
    let two = ast.num(2.0);
    let fin2 = hx_sub(ast, n_for_fin, two);
    let inc2 = ast.num(1.0);
    let loop2 = ast.add(Kind::For {
        sym: bi2_s,
        init: init2,
        fin: fin2,
        inc: inc2,
        body: loop2_body,
        id: 0,
    });
    let branch2 = ast.block(vec![x_decl2, loop2]);

    // mode 3: keyed permutation by counting (p1*i+p2)%p3 order statistics
    let v_table = ast.add(Kind::Table {
        entries: Vec::new(),
    });
    let v_decl = hx_decl(ast, v_s, v_table);
    let p1_i2 = ast.var(p1_s);
    let i2_a = ast.var(iv_s);
    let prod = hx_mul(ast, p1_i2, i2_a);
    let p2v = ast.var(p2_s);
    let keyed = hx_add(ast, prod, p2v);
    let p3v = ast.var(p3_s);
    let v_val = hx_mod(ast, keyed, p3v);
    let i2_for_set = ast.var(iv_s);
    let v_set = hx_set_index(ast, v_s, i2_for_set, v_val);
    let v_init = ast.num(0.0);
    let n_for_vfin = ast.var(n_s);
    let v_fin = hx_sub_one(ast, n_for_vfin);
    let v_loop = hx_for(ast, iv_s, v_init, v_fin, 1.0, vec![v_set]);
    let r_zero = ast.num(0.0);
    let r_decl = hx_decl(ast, r_s, r_zero);
    let j2_for_index = ast.var(j2_s);
    let v_j = hx_index(ast, v_s, j2_for_index);
    let i2_for_index = ast.var(irk_s);
    let v_i2 = hx_index(ast, v_s, i2_for_index);
    let cmp = hx_lt(ast, v_j, v_i2);
    let r_cur = ast.var(r_s);
    let r_one = ast.num(1.0);
    let r_next = hx_add(ast, r_cur, r_one);
    let r_inc = hx_set_var(ast, r_s, r_next);
    let if_body = ast.block(vec![r_inc]);
    let if_node = ast.add(Kind::If {
        cond: cmp,
        body: if_body,
        elseifs: Vec::new(),
        elsebody: None,
    });
    let inner_init = ast.num(0.0);
    let n_for_inner = ast.var(n_s);
    let inner_fin = hx_sub_one(ast, n_for_inner);
    let inner_loop = hx_for(ast, j2_s, inner_init, inner_fin, 1.0, vec![if_node]);
    let i2_for_tset = ast.var(irk_s);
    let r_for_tset = ast.var(r_s);
    let t_set = hx_set_index(ast, t_s, i2_for_tset, r_for_tset);
    let rk_init = ast.num(0.0);
    let n_for_rkfin = ast.var(n_s);
    let rk_fin = hx_sub_one(ast, n_for_rkfin);
    let rk_loop = hx_for(ast, irk_s, rk_init, rk_fin, 1.0, vec![r_decl, inner_loop, t_set]);
    let branch3 = ast.block(vec![v_decl, v_loop, rk_loop]);

    let mode_read1 = ast.var(mode_s);
    let one_mode = ast.num(1.0);
    let cond1 = hx_eq(ast, mode_read1, one_mode);
    let mode_read2 = ast.var(mode_s);
    let two_mode = ast.num(2.0);
    let cond2 = hx_eq(ast, mode_read2, two_mode);
    let mode_if = ast.add(Kind::If {
        cond: cond1,
        body: branch1,
        elseifs: vec![crate::ast::ElseIfStmt {
            cond: cond2,
            body: branch2,
        }],
        elsebody: Some(branch3),
    });

    // materialize identity defaults the sparse swaps never wrote (the
    // forward shuffle may leave the last slot untouched)
    let nk_for_read = ast.var(nk_s);
    let tk_existing = hx_index(ast, t_s, nk_for_read);
    let nk_for_default = ast.var(nk_s);
    let tk_or = ast.add(Kind::Or {
        lhs: tk_existing,
        rhs: nk_for_default,
    });
    let nk_for_set = ast.var(nk_s);
    let t_norm = hx_set_index(ast, t_s, nk_for_set, tk_or);
    let norm_init = ast.num(0.0);
    let n_for_normfin = ast.var(n_s);
    let norm_fin = hx_sub_one(ast, n_for_normfin);
    let norm_loop = hx_for(ast, nk_s, norm_init, norm_fin, 1.0, vec![t_norm]);

    // store[base + stride*(t[kk]+1) + off] = t[(kk+1)%S]+1
    let kk_for_t = ast.var(kk_s);
    let tk_rank = hx_index(ast, t_s, kk_for_t);
    let tk_one = ast.num(1.0);
    let tk_plus = hx_add(ast, tk_rank, tk_one);
    let stride_v = ast.var(stride_s);
    let prod2 = hx_mul(ast, stride_v, tk_plus);
    let base_v = ast.var(base_s);
    let key_part = hx_add(ast, base_v, prod2);
    let off_v = ast.var(off_s);
    let edge_key = hx_add(ast, key_part, off_v);
    let kk_for_wrap = ast.var(kk_s);
    let kk_one = ast.num(1.0);
    let kk_plus = hx_add(ast, kk_for_wrap, kk_one);
    let n_for_wrap = ast.var(n_s);
    let wrap = hx_mod(ast, kk_plus, n_for_wrap);
    let next_rank = hx_index(ast, t_s, wrap);
    let next_one = ast.num(1.0);
    let edge_value = hx_add(ast, next_rank, next_one);
    let write_edge = hx_set_index(ast, store, edge_key, edge_value);
    let edge_init = ast.num(0.0);
    let n_for_edgefin = ast.var(n_s);
    let edge_fin = hx_sub_one(ast, n_for_edgefin);
    let edge_loop = hx_for(ast, kk_s, edge_init, edge_fin, 1.0, vec![write_edge]);

    let body = ast.block(vec![t_decl, mode_if, norm_loop, edge_loop]);
    let self_s = ast.fresh_sym();
    let self_arg = ast.var(self_s);
    let n_arg = ast.var(n_s);
    let seed_arg = ast.var(seed_s);
    let base_arg = ast.var(base_s);
    let mode_arg = ast.var(mode_s);
    let p1_arg = ast.var(p1_s);
    let p2_arg = ast.var(p2_s);
    let p3_arg = ast.var(p3_s);
    let stride_arg = ast.var(stride_s);
    let off_arg = ast.var(off_s);
    let method = ast.add(Kind::FuncLit {
        args: vec![
            self_arg, n_arg, seed_arg, base_arg, mode_arg, p1_arg, p2_arg, p3_arg, stride_arg,
            off_arg,
        ],
        body,
    });
    let method_key = ast.str_expr(method_name);
    let method_entry = ast.add(Kind::KeyedEntry {
        key: method_key,
        value: method,
    });
    let helper_table = ast.add(Kind::Table {
        entries: vec![method_entry],
    });
    ast.add(Kind::LocalDecl {
        syms: vec![sym],
        exprs: vec![helper_table],
        ids: Vec::new(),
    })
}

// Preserve vararg counts (including trailing nils) with one packer shared by all
// flattened functions that return values.
fn build_return_pack_helper(ast: &mut Ast, sym: SymId) -> NodeId {
    let va = ast.vararg();
    let select = ast.global("select");
    let hash = ast.string("#");
    let count = ast.call(select, vec![hash, va]);
    let key = ast.string("n");
    let keyed = ast.add(Kind::KeyedEntry { key, value: count });
    let tail = ast.vararg();
    let item = ast.add(Kind::TableEntry { value: tail });
    let table = ast.add(Kind::Table {
        entries: vec![keyed, item],
    });
    let ret = ast.add(Kind::Return { args: vec![table] });
    let body = ast.block(vec![ret]);
    let args = vec![ast.vararg()];
    ast.add(Kind::LocalFuncDecl { sym, args, body })
}

pub(crate) fn flatten_dispatch(ast: &mut Ast, rng: &mut crate::rng::Rng) {
    if ast.dispatched || ast.line_mode {
        return;
    }
    ast.dispatched = true;
    // Exemption: the VM runtime subtree (interpreter loop, unseal, string
    // decryption, proto runners) is already VM-obfuscated; flattening its
    // host functions again only adds a pack/unpack state machine around
    // every VM call. Exempt the whole runtime subtree (and its data
    // table) from flattening, for every caller of flatten_dispatch.
    let mut native: std::collections::HashSet<NodeId> = std::collections::HashSet::new();
    if let Some(rt) = ast.vm_runtime {
        native.extend(ast.collect(rt));
    }
    if let Some(data) = ast.vm_data {
        native.extend(ast.collect(data));
    }
    let nodes: Vec<NodeId> = ast.collect(ast.root);
    let mut fns = Vec::new();
    for n in nodes {
        match ast.kind(n).clone() {
            Kind::FuncLit { body, .. }
            | Kind::FuncDecl { body, .. }
            | Kind::LocalFuncDecl { body, .. }
            | Kind::ClassMethod { body, .. } => {
                if !native.contains(&body) {
                    fns.push(body);
                }
            }
            _ => {}
        }
    }
    // One edge table and one init helper are shared by all machines. Each
    // machine passes its size, seed, and table offset to the helper at load time.
    let store = ast.fresh_sym();
    let init_helper = ast.fresh_sym();
    let pack_sym = ast.fresh_sym();
    let init_method = random_init_method(rng);
    let mut needs_pack = false;
    let mut inits: Vec<NodeId> = Vec::new();
    let mut slot = 0usize;
    for b in fns {
        flatten_method(
            ast,
            b,
            rng,
            store,
            init_helper,
            &init_method,
            pack_sym,
            &mut needs_pack,
            &mut slot,
            &mut inits,
        );
    }
    if let Kind::Top { body } = ast.node(ast.root).kind {
        flatten_method(
            ast,
            body,
            rng,
            store,
            init_helper,
            &init_method,
            pack_sym,
            &mut needs_pack,
            &mut slot,
            &mut inits,
        );
    }
    if !inits.is_empty() {
        let empty = ast.add(Kind::Table { entries: Vec::new() });
        let decl = ast.add(Kind::LocalDecl {
            syms: vec![store],
            exprs: vec![empty],
            ids: Vec::new(),
        });
        let helper = build_init_helper(ast, store, init_helper, &init_method);
        let mut prelude: Vec<NodeId> = vec![decl, helper];
        if needs_pack {
            prelude.push(build_return_pack_helper(ast, pack_sym));
        }
        prelude.extend(inits);
        if let Kind::Top { body } = ast.node_mut(ast.root).kind {
            if let Kind::Block { stmts } = &mut ast.node_mut(body).kind {
                let mut all = prelude;
                all.extend(std::mem::take(stmts));
                *stmts = all;
            }
        }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lex::LuaVersion;
    use crate::names::{GenKind, NameGen};
    use crate::parse::Parser;
    use crate::unparse::Unparser;

    #[test]
    fn dispatcher_state_stays_underscore_after_renaming() {
        let source = "local value = 1; value = value + 1; value = value + 2; value = value + 3; return value";
        let mut ast = Ast::new();
        let source_id = ast.source("test", Some(source.as_bytes().to_vec()), false);
        ast.root = Parser::parse_top(
            &mut ast,
            source.as_bytes(),
            source_id,
            LuaVersion::Lua51,
            false,
        )
        .unwrap();

        let mut rng = Rng::new(17);
        flatten_dispatch(&mut ast, &mut rng);
        crate::bind::analyze(&mut ast).unwrap();

        let mut gen = NameGen::new(GenKind::Letters);
        gen.prepare(&mut rng);
        crate::names::rename(
            &mut ast,
            &gen,
            "",
            crate::lex::conventions(LuaVersion::Lua51).keywords,
        )
        .unwrap();

        let mut unparser = Unparser::new(LuaVersion::Lua51, false, false, true);
        let (output, _) = unparser.unparse(&mut ast, &mut rng).unwrap();
        assert!(output.contains("local _"), "{output}");
        assert!(output.contains("while _ do"), "{output}");
        assert!(output.contains("_<") || output.contains(">=_"), "{output}");
    }
}
