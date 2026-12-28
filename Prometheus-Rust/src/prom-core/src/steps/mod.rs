// step registry, shared settings validation, and the step trait.

use std::collections::{BTreeMap, HashSet};

use crate::ast::{Ast, Kind, NodeId};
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
// In-place flattening: keep everything in one function and dispatch on a
// state variable in a while loop. Compared with a step-function form this
// avoids a function call (and a pack/unpack for returns) per statement
// segment, and it never runs into the Lua 5.1 upvalue limit.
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
    // Coalesce runs of consecutive cases into single leaves (stopping at
    // terminal returns): every dispatch transition costs a tree descent,
    // so grouping straight-line statements cuts transitions roughly threefold
    // while the state graph stays scrambled.
    {
        const LEAF_CHUNK: usize = 3;
        let mut merged: Vec<(Option<NodeId>, bool)> = Vec::with_capacity(cases.len());
        let mut run: Vec<NodeId> = Vec::new();
        let flush = |ast: &mut Ast, run: &mut Vec<NodeId>, merged: &mut Vec<(Option<NodeId>, bool)>, terminal: bool| {
            if run.is_empty() {
                return;
            }
            let node = if run.len() == 1 {
                run[0]
            } else {
                ast.block(std::mem::take(run))
            };
            run.clear();
            merged.push((Some(node), terminal));
        };
        let orig_cases = cases.clone();
        for (node, terminal) in cases.into_iter() {
            if let Some(n) = node {
                run.push(n);
            }
            if terminal || run.len() >= LEAF_CHUNK {
                flush(ast, &mut run, &mut merged, terminal);
            }
        }
        flush(ast, &mut run, &mut merged, false);
        // a single merged leaf would put the tree's done-check right after
        // a spliced `return` in the same block, which Lua forbids
        if merged.len() >= 2 {
            cases = merged;
        } else {
            cases = orig_cases;
        }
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
            // coalesced leaves arrive as a Block: splice their statements
            // in instead of nesting a Block inside the leaf Block
            match ast.kind(c).clone() {
                Kind::Block { stmts } => body_stmts.extend(stmts),
                _ => body_stmts.push(c),
            }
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
    // Count dispatch cases the way the in-place form builds them. Bodies
    // with one or two cases gain almost no hiding from a state machine (a
    // single leaf is pure dispatch overhead), and these are
    // disproportionately the hot helpers - constant getters, decrypt
    // trampolines - so leave them straight-line.
    let stmts = match ast.kind(body).clone() {
        Kind::Block { stmts } => stmts,
        _ => return,
    };
    let cases = stmts
        .iter()
        .filter(|&&s| match ast.kind(s) {
            Kind::Nop | Kind::LocalFuncDecl { .. } => false,
            Kind::LocalDecl { exprs, .. } => !exprs.is_empty(),
            _ => true,
        })
        .count();
    if cases <= 2 {
        return;
    }
    flatten_method_legacy(ast, body, rng);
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
