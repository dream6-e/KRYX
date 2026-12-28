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

// Encoded-state dispatch tables for the flatten shapes below.
//
// State values never appear as literals in the generated code: at
// function entry a short generated chain builds T[1..n] (encoded
// state values) and R[enc] = rank. Leaves transfer control through
// T[next_rank] and the dispatch tree compares ranks, so the source
// text carries neither the state values nor the transition graph.
// The chain shape (loop / unrolled / string-seeded) and constants
// vary per build so the generated prologue is not a fixed template.
pub(crate) const ENC_MOD: f64 = 2147483647.0; // 2^31 - 1 (prime)

pub(crate) fn enc_chain_step(ast: &mut Ast, s_sym: SymId, a: i64, b: i64) -> NodeId {
    let lhs = ast.add(Kind::AssignVar { sym: s_sym });
    let sv = ast.var(s_sym);
    let an = ast.num(a as f64);
    let mul = ast.add(Kind::Mul {
        lhs: sv,
        rhs: an,
    });
    let bn = ast.num(b as f64);
    let add = ast.add(Kind::Add {
        lhs: mul,
        rhs: bn,
    });
    let mn = ast.num(ENC_MOD);
    let modu = ast.add(Kind::Mod {
        lhs: add,
        rhs: mn,
    });
    ast.add(Kind::Assign {
        lhs: vec![lhs],
        rhs: vec![modu],
    })
}

pub(crate) fn enc_guard(ast: &mut Ast, s_sym: SymId) -> NodeId {
    let sv = ast.var(s_sym);
    let zn = ast.num(0.0);
    let cond = ast.add(Kind::Eq {
        lhs: sv,
        rhs: zn,
    });
    let lhs = ast.add(Kind::AssignVar { sym: s_sym });
    let one = ast.num(1.0);
    let assign = ast.add(Kind::Assign {
        lhs: vec![lhs],
        rhs: vec![one],
    });
    let body = ast.block(vec![assign]);
    ast.add(Kind::If {
        cond,
        body,
        elseifs: Vec::new(),
        elsebody: None,
    })
}

pub(crate) fn enc_store(
    ast: &mut Ast,
    t_sym: SymId,
    r_sym: SymId,
    s_sym: SymId,
    t_idx: NodeId,
    r_val: NodeId,
) -> Vec<NodeId> {
    let tv = ast.var(t_sym);
    let tl = ast.add(Kind::AssignIndex {
        base: tv,
        index: t_idx,
        dot: false,
    });
    let sv = ast.var(s_sym);
    let ta = ast.add(Kind::Assign {
        lhs: vec![tl],
        rhs: vec![sv],
    });
    let rv = ast.var(r_sym);
    let sv2 = ast.var(s_sym);
    let rl = ast.add(Kind::AssignIndex {
        base: rv,
        index: sv2,
        dot: false,
    });
    let ra = ast.add(Kind::Assign {
        lhs: vec![rl],
        rhs: vec![r_val],
    });
    vec![ta, ra]
}

pub(crate) fn enc_loop_build(
    ast: &mut Ast,
    s_sym: SymId,
    t_sym: SymId,
    r_sym: SymId,
    n: usize,
    a: i64,
    b: i64,
) -> Vec<NodeId> {
    let i_sym = ast.fresh_sym();
    let mut body = vec![enc_chain_step(ast, s_sym, a, b), enc_guard(ast, s_sym)];
    let iv1 = ast.var(i_sym);
    let iv2 = ast.var(i_sym);
    body.extend(enc_store(ast, t_sym, r_sym, s_sym, iv1, iv2));
    let f_init = ast.num(1.0);
    let f_fin = ast.num(n as f64);
    let f_inc = ast.num(1.0);
    let f_body = ast.block(body);
    let for_node = ast.add(Kind::For {
        sym: i_sym,
        init: f_init,
        fin: f_fin,
        inc: f_inc,
        body: f_body,
        id: 0,
    });
    vec![for_node]
}

pub(crate) fn enc_table_init(
    ast: &mut Ast,
    rng: &mut Rng,
    n: usize,
    t_sym: SymId,
    r_sym: SymId,
) -> Vec<NodeId> {
    let mut a = rng.range(1025, 2097151);
    if a % 2 == 0 {
        a += 1;
    }
    let b = rng.range(1, 1000000006);
    let s_sym = ast.fresh_sym();
    let mut out = Vec::new();
    let tbl1 = ast.add(Kind::Table {
        entries: Vec::new(),
    });
    let tbl2 = ast.add(Kind::Table {
        entries: Vec::new(),
    });
    out.push(ast.add(Kind::LocalDecl {
        syms: vec![t_sym, r_sym],
        exprs: vec![tbl1, tbl2],
        ids: Vec::new(),
    }));
    let variant = rng.below(3);
    if variant == 2 {
        // string-seeded: hash a generated key string, then the chain loop
        let klen = 16 + rng.below(9);
        let key: Vec<u8> = (0..klen)
            .map(|_| {
                let v = rng.below(62);
                match v {
                    0..=25 => b'A' + v as u8,
                    26..=51 => b'a' + (v - 26) as u8,
                    _ => b'0' + (v - 52) as u8,
                }
            })
            .collect();
        let z = ast.num(0.0);
        out.push(ast.add(Kind::LocalDecl {
            syms: vec![s_sym],
            exprs: vec![z],
            ids: Vec::new(),
        }));
        let i_sym = ast.fresh_sym();
        let gstr = ast.global("string");
        let byte_base = ast.index_str(gstr, "byte");
        let key_node = ast.string(key.clone());
        let iv = ast.var(i_sym);
        let call = ast.call(byte_base, vec![key_node, iv]);
        let sv = ast.var(s_sym);
        let n33 = ast.num(33.0);
        let mul = ast.add(Kind::Mul {
            lhs: sv,
            rhs: n33,
        });
        let add = ast.add(Kind::Add {
            lhs: mul,
            rhs: call,
        });
        let mn = ast.num(ENC_MOD);
        let modu = ast.add(Kind::Mod {
            lhs: add,
            rhs: mn,
        });
        let lhs = ast.add(Kind::AssignVar { sym: s_sym });
        let assign = ast.add(Kind::Assign {
            lhs: vec![lhs],
            rhs: vec![modu],
        });
        let key_node2 = ast.string(key);
        let len_node = ast.add(Kind::Len {
            rhs: key_node2,
        });
        let f_init = ast.num(1.0);
        let f_inc = ast.num(1.0);
        let f_body = ast.block(vec![assign]);
        out.push(ast.add(Kind::For {
            sym: i_sym,
            init: f_init,
            fin: len_node,
            inc: f_inc,
            body: f_body,
            id: 0,
        }));
        out.push(enc_chain_step(ast, s_sym, a, b));
        out.extend(enc_loop_build(ast, s_sym, t_sym, r_sym, n, a, b));
        return out;
    }
    let seed0 = rng.range(1, 2147483646);
    let seed_node = ast.num(seed0 as f64);
    out.push(ast.add(Kind::LocalDecl {
        syms: vec![s_sym],
        exprs: vec![seed_node],
        ids: Vec::new(),
    }));
    if variant == 1 && n <= 12 {
        // unrolled assignments
        for i in 1..=n {
            out.push(enc_chain_step(ast, s_sym, a, b + (i as i64) * 7));
            out.push(enc_guard(ast, s_sym));
            let t_idx = ast.num(i as f64);
            let r_val = ast.num(i as f64);
            out.extend(enc_store(ast, t_sym, r_sym, s_sym, t_idx, r_val));
        }
    } else {
        out.extend(enc_loop_build(ast, s_sym, t_sym, r_sym, n, a, b));
    }
    out
}

/// (rank of each case, case of each rank), both 1-based over ranks.
pub(crate) fn rank_permutation(rng: &mut Rng, n: usize) -> (Vec<usize>, Vec<usize>) {
    let mut perm: Vec<usize> = (1..=n).collect();
    rng.shuffle(&mut perm);
    let mut rank = vec![0usize; n];
    let mut by_rank = vec![0usize; n + 1];
    for (case, &r) in perm.iter().enumerate() {
        rank[case] = r;
        by_rank[r] = case;
    }
    (rank, by_rank)
}

/// Dispatch tree over inclusive rank range [l, r]; conditions compare
/// the rank variable against literal split ranks (positions only --
/// case identities are assigned by the random permutation).
pub(crate) fn rank_tree(
    ast: &mut Ast,
    rng: &mut Rng,
    r_sym: SymId,
    leaves: &[NodeId],
    l: usize,
    r: usize,
) -> NodeId {
    if l == r {
        return leaves[l - 1];
    }
    let mid = (l + r) / 2;
    let left = rank_tree(ast, rng, r_sym, leaves, l, mid);
    let right = rank_tree(ast, rng, r_sym, leaves, mid + 1, r);
    let rv = ast.var(r_sym);
    let m = ast.num(mid as f64);
    let (cond, body, elsebody) = match rng.range(1, 3) {
        1 => (
            ast.add(Kind::Le {
                lhs: rv,
                rhs: m,
            }),
            left,
            Some(right),
        ),
        2 => (
            ast.add(Kind::Gt {
                lhs: rv,
                rhs: m,
            }),
            right,
            Some(left),
        ),
        _ => (
            ast.add(Kind::Ge {
                lhs: m,
                rhs: rv,
            }),
            left,
            Some(right),
        ),
    };
    let ifn = ast.add(Kind::If {
        cond,
        body,
        elseifs: Vec::new(),
        elsebody,
    });
    ast.block(vec![ifn])
}


// Trampoline threading helpers: slot permutation bookkeeping, the table
// transport rewrite, and the bit32 mask pair used to thunk selected
// threaded slots between hops.
//
// The mask is custom and provably involutive on every value it accepts:
//   mask(v)   = (bxor(v, K) + C) % 2^32                        (variant 0)
//   mask(v)   = bxor((v + C) % 2^32, K)                        (variant 1)
// with `unmask` applying the exact inverses in reverse. No modular
// multiplier is used: a 32-bit inverse times a 32-bit value would exceed
// the 2^53 exact-integer range of Lua doubles and silently lose low bits.
// bxor itself is spelled a + b - 2 * band(a, b) over a subtraction loop,
// so no plain bitwise operator ever appears. Values the mask cannot
// represent (non-numbers, negatives, fractions, magnitudes >= 2^32) pass
// through both directions unchanged: the eligibility predicate is part of
// each generated helper, and masked outputs always land back inside the
// eligible range, so producer/consumer pairing holds for every slot value.

pub(crate) const MOD32: f64 = 4294967296.0; // 2^32

fn assign_var_stmt(ast: &mut Ast, sym: SymId, rhs: NodeId) -> NodeId {
    let lhs = ast.add(Kind::AssignVar { sym });
    ast.add(Kind::Assign {
        lhs: vec![lhs],
        rhs: vec![rhs],
    })
}

fn assign_index_stmt(ast: &mut Ast, base_sym: SymId, idx: f64, rhs: NodeId) -> NodeId {
    let base = ast.var(base_sym);
    let index = ast.num(idx);
    let lhs = ast.add(Kind::AssignIndex {
        base,
        index,
        dot: false,
    });
    ast.add(Kind::Assign {
        lhs: vec![lhs],
        rhs: vec![rhs],
    })
}

fn index_expr(ast: &mut Ast, base_sym: SymId, idx: f64) -> NodeId {
    let base = ast.var(base_sym);
    let index = ast.num(idx);
    ast.index_bracket(base, index)
}

fn call1(ast: &mut Ast, f: SymId, arg: NodeId) -> NodeId {
    let base = ast.var(f);
    ast.call(base, vec![arg])
}

/// `s % 2` for a non-negative integer local.
fn rem2(ast: &mut Ast, s: SymId) -> NodeId {
    let v = ast.var(s);
    let two = ast.num(2.0);
    ast.add(Kind::Mod { lhs: v, rhs: two })
}

/// `floor(s / 2)` spelled `(s - s % 2) / 2` for a non-negative integer local.
fn half_of(ast: &mut Ast, s: SymId) -> NodeId {
    let v = ast.var(s);
    let r = rem2(ast, s);
    let sub = ast.add(Kind::Sub { lhs: v, rhs: r });
    let two = ast.num(2.0);
    ast.add(Kind::Div { lhs: sub, rhs: two })
}

/// Bitwise AND over 32-bit non-negative integers as a subtraction loop.
/// The loop shape (counter while / numeric for / bit while) and the bit
/// test spelling vary per generated function, and every shape runs the
/// full 32 iterations regardless of the inputs.
fn bit32_band_decl(ast: &mut Ast, rng: &mut Rng) -> (SymId, NodeId) {
    let fn_sym = ast.fresh_sym();
    let a = ast.fresh_sym();
    let b = ast.fresh_sym();
    let acc = ast.fresh_sym();
    let bit = ast.fresh_sym();
    let acc_zero = ast.num(0.0);
    let acc_decl = ast.add(Kind::LocalDecl {
        syms: vec![acc],
        exprs: vec![acc_zero],
        ids: Vec::new(),
    });
    let bit_one = ast.num(1.0);
    let bit_decl = ast.add(Kind::LocalDecl {
        syms: vec![bit],
        exprs: vec![bit_one],
        ids: Vec::new(),
    });
    let use_eq = rng.below(2) == 0;
    let ra = rem2(ast, a);
    let rb = rem2(ast, b);
    let ta = if use_eq {
        let one = ast.num(1.0);
        ast.add(Kind::Eq { lhs: ra, rhs: one })
    } else {
        let one = ast.num(1.0);
        ast.add(Kind::Ge { lhs: ra, rhs: one })
    };
    let tb = if use_eq {
        let one = ast.num(1.0);
        ast.add(Kind::Eq { lhs: rb, rhs: one })
    } else {
        let one = ast.num(1.0);
        ast.add(Kind::Ge { lhs: rb, rhs: one })
    };
    let test = ast.add(Kind::And { lhs: ta, rhs: tb });
    let acc_next = {
        let av = ast.var(acc);
        let bv = ast.var(bit);
        let t = ast.add(Kind::Add { lhs: av, rhs: bv });
        assign_var_stmt(ast, acc, t)
    };
    let if_body = ast.block(vec![acc_next]);
    let ifn = ast.add(Kind::If {
        cond: test,
        body: if_body,
        elseifs: Vec::new(),
        elsebody: None,
    });
    let a_half = half_of(ast, a);
    let a_asg = assign_var_stmt(ast, a, a_half);
    let b_half = half_of(ast, b);
    let b_asg = assign_var_stmt(ast, b, b_half);
    let bit_dbl = {
        let v1 = ast.var(bit);
        let v2 = ast.var(bit);
        let t = ast.add(Kind::Add { lhs: v1, rhs: v2 });
        assign_var_stmt(ast, bit, t)
    };
    let variant = rng.below(3);
    let mut body_stmts = vec![acc_decl, bit_decl];
    let loop_node = match variant {
        0 => {
            let cnt = ast.fresh_sym();
            let cnt_zero = ast.num(0.0);
            let cnt_decl = ast.add(Kind::LocalDecl {
                syms: vec![cnt],
                exprs: vec![cnt_zero],
                ids: Vec::new(),
            });
            body_stmts.push(cnt_decl);
            let cnt_next = {
                let cv = ast.var(cnt);
                let one = ast.num(1.0);
                let t = ast.add(Kind::Add { lhs: cv, rhs: one });
                assign_var_stmt(ast, cnt, t)
            };
            let body = ast.block(vec![ifn, a_asg, b_asg, bit_dbl, cnt_next]);
            let cv = ast.var(cnt);
            let fin = ast.num(32.0);
            let cond = ast.add(Kind::Lt { lhs: cv, rhs: fin });
            ast.add(Kind::While { body, cond })
        }
        1 => {
            let i_sym = ast.fresh_sym();
            let body = ast.block(vec![ifn, a_asg, b_asg, bit_dbl]);
            let init = ast.num(1.0);
            let fin = ast.num(32.0);
            let inc = ast.num(1.0);
            ast.add(Kind::For {
                sym: i_sym,
                init,
                fin,
                inc,
                body,
                id: 0,
            })
        }
        _ => {
            let body = ast.block(vec![ifn, a_asg, b_asg, bit_dbl]);
            let bv = ast.var(bit);
            let lim = ast.num(MOD32);
            let cond = ast.add(Kind::Lt { lhs: bv, rhs: lim });
            ast.add(Kind::While { body, cond })
        }
    };
    body_stmts.push(loop_node);
    let ret = {
        let av = ast.var(acc);
        ast.add(Kind::Return { args: vec![av] })
    };
    body_stmts.push(ret);
    let pa = ast.var(a);
    let pb = ast.var(b);
    let fn_body = ast.block(body_stmts);
    let decl = ast.add(Kind::LocalFuncDecl {
        sym: fn_sym,
        args: vec![pa, pb],
        body: fn_body,
    });
    (fn_sym, decl)
}

/// Bitwise XOR spelled through the band helper: `a + b - 2 * band(a, b)`.
fn bit32_xor_decl(ast: &mut Ast, band_sym: SymId) -> (SymId, NodeId) {
    let fn_sym = ast.fresh_sym();
    let a = ast.fresh_sym();
    let b = ast.fresh_sym();
    let va = ast.var(a);
    let vb = ast.var(b);
    let sum = ast.add(Kind::Add { lhs: va, rhs: vb });
    let f = ast.var(band_sym);
    let arg_a = ast.var(a);
    let arg_b = ast.var(b);
    let band_call = ast.call(f, vec![arg_a, arg_b]);
    let two = ast.num(2.0);
    let prod = ast.add(Kind::Mul {
        lhs: two,
        rhs: band_call,
    });
    let diff = ast.add(Kind::Sub {
        lhs: sum,
        rhs: prod,
    });
    let modu = {
        let mn = ast.num(MOD32);
        ast.add(Kind::Mod { lhs: diff, rhs: mn })
    };
    let ret = ast.add(Kind::Return { args: vec![modu] });
    let pa = ast.var(a);
    let pb = ast.var(b);
    let fn_body = ast.block(vec![ret]);
    let decl = ast.add(Kind::LocalFuncDecl {
        sym: fn_sym,
        args: vec![pa, pb],
        body: fn_body,
    });
    (fn_sym, decl)
}

/// The eligibility predicate shared by the mask pair: a plain number in
/// `[0, 2^32)` with no fractional part. Conjunct order is shuffled per
/// generated function (the tests are side-effect free).
fn eligible_expr(ast: &mut Ast, rng: &mut Rng, v: SymId) -> NodeId {
    let mut parts: Vec<NodeId> = Vec::with_capacity(4);
    {
        let tg = ast.global("type");
        let vv = ast.var(v);
        let tc = ast.call(tg, vec![vv]);
        let sn = ast.string("number");
        parts.push(ast.add(Kind::Eq { lhs: tc, rhs: sn }));
    }
    {
        let vv = ast.var(v);
        let zero = ast.num(0.0);
        parts.push(ast.add(Kind::Ge { lhs: vv, rhs: zero }));
    }
    {
        let vv = ast.var(v);
        let lim = ast.num(MOD32);
        parts.push(ast.add(Kind::Lt { lhs: vv, rhs: lim }));
    }
    {
        let vv = ast.var(v);
        let one = ast.num(1.0);
        let modu = ast.add(Kind::Mod { lhs: vv, rhs: one });
        let zero = ast.num(0.0);
        parts.push(ast.add(Kind::Eq { lhs: modu, rhs: zero }));
    }
    // the type test must stay first: Lua's `and` short-circuits, and the
    // arithmetic conjuncts would fault on non-number slot values
    let type_test = parts.remove(0);
    rng.shuffle(&mut parts);
    let mut acc = type_test;
    for part in parts.iter() {
        let rhs = *part;
        acc = ast.add(Kind::And { lhs: acc, rhs });
    }
    acc
}

fn bit32_mask_fn(
    ast: &mut Ast,
    rng: &mut Rng,
    xor_sym: SymId,
    kk: i64,
    cc: i64,
    variant: usize,
    is_mask: bool,
) -> (SymId, NodeId) {
    let fn_sym = ast.fresh_sym();
    let v = ast.fresh_sym();
    let cond = eligible_expr(ast, rng, v);
    // variant 0: mask   (bxor(v, K) + C) % 2^32
    //            unmask  bxor((v - C) % 2^32, K)
    // variant 1: mask   bxor((v + C) % 2^32, K)
    //            unmask  (bxor(v, K) - C) % 2^32
    let expr = if is_mask && variant == 0 {
        let vv = ast.var(v);
        let f = ast.var(xor_sym);
        let kn = ast.num(kk as f64);
        let xored = ast.call(f, vec![vv, kn]);
        let cn = ast.num(cc as f64);
        let added = ast.add(Kind::Add { lhs: xored, rhs: cn });
        let lim = ast.num(MOD32);
        ast.add(Kind::Mod { lhs: added, rhs: lim })
    } else if is_mask {
        let vv = ast.var(v);
        let cn = ast.num(cc as f64);
        let added = ast.add(Kind::Add { lhs: vv, rhs: cn });
        let lim = ast.num(MOD32);
        let shifted = ast.add(Kind::Mod { lhs: added, rhs: lim });
        let f = ast.var(xor_sym);
        let kn = ast.num(kk as f64);
        ast.call(f, vec![shifted, kn])
    } else if variant == 0 {
        let vv = ast.var(v);
        let cn = ast.num(cc as f64);
        let subbed = ast.add(Kind::Sub { lhs: vv, rhs: cn });
        let lim = ast.num(MOD32);
        let shifted = ast.add(Kind::Mod { lhs: subbed, rhs: lim });
        let f = ast.var(xor_sym);
        let kn = ast.num(kk as f64);
        ast.call(f, vec![shifted, kn])
    } else {
        let vv = ast.var(v);
        let f = ast.var(xor_sym);
        let kn = ast.num(kk as f64);
        let xored = ast.call(f, vec![vv, kn]);
        let cn = ast.num(cc as f64);
        let subbed = ast.add(Kind::Sub { lhs: xored, rhs: cn });
        let lim = ast.num(MOD32);
        ast.add(Kind::Mod { lhs: subbed, rhs: lim })
    };
    let ret_in = ast.add(Kind::Return { args: vec![expr] });
    let if_body = ast.block(vec![ret_in]);
    let ifn = ast.add(Kind::If {
        cond,
        body: if_body,
        elseifs: Vec::new(),
        elsebody: None,
    });
    let vv = ast.var(v);
    let ret_out = ast.add(Kind::Return { args: vec![vv] });
    let pa = ast.var(v);
    let fn_body = ast.block(vec![ifn, ret_out]);
    let decl = ast.add(Kind::LocalFuncDecl {
        sym: fn_sym,
        args: vec![pa],
        body: fn_body,
    });
    (fn_sym, decl)
}

/// Emits the band/xor helpers plus the matched mask/unmask pair for one
/// trampoline function. Returns (mask sym, unmask sym, declarations).
fn bit32_mask_decls(ast: &mut Ast, rng: &mut Rng) -> (SymId, SymId, Vec<NodeId>) {
    let (band_sym, band_decl) = bit32_band_decl(ast, rng);
    let (xor_sym, xor_decl) = bit32_xor_decl(ast, band_sym);
    let kk = rng.range(1, 2147483646);
    let cc = rng.range(1, 2147483646);
    let variant = rng.below(2);
    let (mask_sym, mask_decl) = bit32_mask_fn(ast, rng, xor_sym, kk, cc, variant, true);
    let (unmask_sym, unmask_decl) = bit32_mask_fn(ast, rng, xor_sym, kk, cc, variant, false);
    (
        mask_sym,
        unmask_sym,
        vec![band_decl, xor_decl, mask_decl, unmask_decl],
    )
}

/// Table-transport rewrite: in this leaf, logical slot `k` (threaded
/// index) lives at table index `pos_in[k] + 1`, so every reference to the
/// threaded local becomes a table access at that position.
fn rewrite_syms_table(
    ast: &mut Ast,
    root: NodeId,
    tv: SymId,
    threaded: &[SymId],
    pos_in: &[usize],
) {
    let idx_of: std::collections::HashMap<SymId, usize> =
        threaded.iter().enumerate().map(|(k, s)| (*s, k)).collect();
    for n in ast.collect(root) {
        match ast.kind(n).clone() {
            Kind::Var { sym } => {
                if let Some(&k) = idx_of.get(&sym) {
                    let base = ast.var(tv);
                    let index = ast.num((pos_in[k] + 1) as f64);
                    ast.node_mut(n).kind = Kind::Index {
                        base,
                        index,
                        dot: false,
                    };
                }
            }
            Kind::AssignVar { sym } => {
                if let Some(&k) = idx_of.get(&sym) {
                    let base = ast.var(tv);
                    let index = ast.num((pos_in[k] + 1) as f64);
                    ast.node_mut(n).kind = Kind::AssignIndex {
                        base,
                        index,
                        dot: false,
                    };
                }
            }
            _ => {}
        }
    }
}

/// Tuple-transport signature: slot parameters in position order with the
/// state parameter inserted at `state_pos`; varargs always trail (Lua
/// requires `...` last).
fn tuple_sig(
    ast: &mut Ast,
    state: SymId,
    slots: &[SymId],
    state_pos: usize,
    vararg: bool,
) -> Vec<NodeId> {
    let mut args: Vec<NodeId> = slots.iter().map(|s| ast.var(*s)).collect();
    let sv = ast.var(state);
    args.insert(state_pos, sv);
    if vararg {
        let va = ast.vararg();
        args.push(va);
    }
    args
}

/// Table-transport signature: state and table parameters in either order,
/// varargs trailing.
fn table_sig(ast: &mut Ast, xp: SymId, tv: SymId, xp_first: bool, vararg: bool) -> Vec<NodeId> {
    let first = if xp_first { xp } else { tv };
    let second = if xp_first { tv } else { xp };
    let f = ast.var(first);
    let s = ast.var(second);
    let mut args = vec![f, s];
    if vararg {
        let va = ast.vararg();
        args.push(va);
    }
    args
}

struct LeafCtx {
    tuple: bool,
    slots: Vec<SymId>,
    tv: Option<SymId>,
}

/// Builds one leaf body for case `idx`: entry unmasking of thunks slots
/// (except on the entry case, which the driver feeds raw values), the
/// case statement itself, then the exit transfer -- masked, permuted
/// slot values for tuple transport, or in-place masking plus entry
/// permutation for table transport.
/// Deep-copy a subtree. The in-process AST is a DAG: earlier steps (Vmify in
/// particular) happily mount one node under several parents. The trampoline
/// rewrites symbol references in place and moves each case into its own
/// leaf function, so a node shared between two cases (or between a case and a
/// hoisted declaration) must first be given an owned copy. Sharing *within*
/// the subtree is preserved through the memo; each call gets a fresh memo, so
/// copies made for different cases never alias each other.
fn clone_subtree(ast: &mut Ast, root: NodeId) -> NodeId {
    let mut map: std::collections::HashMap<NodeId, NodeId> = std::collections::HashMap::new();
    clone_node(ast, root, &mut map)
}

fn clone_node(
    ast: &mut Ast,
    id: NodeId,
    map: &mut std::collections::HashMap<NodeId, NodeId>,
) -> NodeId {
    if let Some(&n) = map.get(&id) {
        return n;
    }
    let nid = ast.add(Kind::Nop);
    map.insert(id, nid);
    ast.node_mut(nid).span = ast.span(id);
    let kind = ast.kind(id).clone();
    let new_kind = match kind {
        Kind::Top { body } => {
            let body = clone_node(ast, body, map);
            Kind::Top { body }
        }
        Kind::Block { stmts } => {
            let stmts: Vec<NodeId> = stmts
                .into_iter()
                .map(|c| clone_node(ast, c, map))
                .collect();
            Kind::Block { stmts }
        }
        Kind::Continue { loop_ } => {
            let loop_ = loop_.map(|t| map.get(&t).copied().unwrap_or(t));
            Kind::Continue { loop_ }
        }
        Kind::Break { loop_ } => {
            let loop_ = loop_.map(|t| map.get(&t).copied().unwrap_or(t));
            Kind::Break { loop_ }
        }
        Kind::Do { body } => {
            let body = clone_node(ast, body, map);
            Kind::Do { body }
        }
        Kind::While { body, cond } => {
            let body = clone_node(ast, body, map);
            let cond = clone_node(ast, cond, map);
            Kind::While { body, cond }
        }
        Kind::Return { args } => {
            let args: Vec<NodeId> = args
                .into_iter()
                .map(|c| clone_node(ast, c, map))
                .collect();
            Kind::Return { args }
        }
        Kind::Repeat { cond, body } => {
            let cond = clone_node(ast, cond, map);
            let body = clone_node(ast, body, map);
            Kind::Repeat { cond, body }
        }
        Kind::ForIn {
            syms,
            exprs,
            body,
            ids,
        } => {
            let exprs: Vec<NodeId> = exprs
                .into_iter()
                .map(|c| clone_node(ast, c, map))
                .collect();
            let body = clone_node(ast, body, map);
            Kind::ForIn {
                syms,
                exprs,
                body,
                ids,
            }
        }
        Kind::For {
            sym,
            init,
            fin,
            inc,
            body,
            id,
        } => {
            let init = clone_node(ast, init, map);
            let fin = clone_node(ast, fin, map);
            let inc = clone_node(ast, inc, map);
            let body = clone_node(ast, body, map);
            Kind::For {
                sym,
                init,
                fin,
                inc,
                body,
                id,
            }
        }
        Kind::If {
            cond,
            body,
            elseifs,
            elsebody,
        } => {
            let cond = clone_node(ast, cond, map);
            let body = clone_node(ast, body, map);
            let mut ne: Vec<crate::ast::ElseIfStmt> = Vec::with_capacity(elseifs.len());
            for e in elseifs {
                let c2 = clone_node(ast, e.cond, map);
                let b2 = clone_node(ast, e.body, map);
                ne.push(crate::ast::ElseIfStmt {
                    cond: c2,
                    body: b2,
                });
            }
            let elsebody = elsebody.map(|b| clone_node(ast, b, map));
            Kind::If {
                cond,
                body,
                elseifs: ne,
                elsebody,
            }
        }
        Kind::FuncDecl {
            sym,
            name,
            indices,
            args,
            body,
        } => {
            let args: Vec<NodeId> = args
                .into_iter()
                .map(|c| clone_node(ast, c, map))
                .collect();
            let body = clone_node(ast, body, map);
            Kind::FuncDecl {
                sym,
                name,
                indices,
                args,
                body,
            }
        }
        Kind::LocalFuncDecl { sym, args, body } => {
            let args: Vec<NodeId> = args
                .into_iter()
                .map(|c| clone_node(ast, c, map))
                .collect();
            let body = clone_node(ast, body, map);
            Kind::LocalFuncDecl { sym, args, body }
        }
        Kind::LocalDecl { syms, exprs, ids } => {
            let exprs: Vec<NodeId> = exprs
                .into_iter()
                .map(|c| clone_node(ast, c, map))
                .collect();
            Kind::LocalDecl { syms, exprs, ids }
        }
        Kind::Class {
            modifier,
            open,
            name,
            target,
            sym,
            super_,
            members,
        } => {
            let target = target.map(|t| clone_node(ast, t, map));
            let super_ = super_.map(|t| clone_node(ast, t, map));
            let members: Vec<NodeId> = members
                .into_iter()
                .map(|c| clone_node(ast, c, map))
                .collect();
            Kind::Class {
                modifier,
                open,
                name,
                target,
                sym,
                super_,
                members,
            }
        }
        Kind::ClassProperty { access, name } => Kind::ClassProperty { access, name },
        Kind::ClassMethod {
            access,
            name,
            args,
            body,
        } => {
            let args: Vec<NodeId> = args
                .into_iter()
                .map(|c| clone_node(ast, c, map))
                .collect();
            let body = clone_node(ast, body, map);
            Kind::ClassMethod {
                access,
                name,
                args,
                body,
            }
        }
        Kind::CallStmt { base, args } => {
            let base = clone_node(ast, base, map);
            let args: Vec<NodeId> = args
                .into_iter()
                .map(|c| clone_node(ast, c, map))
                .collect();
            Kind::CallStmt { base, args }
        }
        Kind::PassSelfCallStmt { base, name, args } => {
            let base = clone_node(ast, base, map);
            let args: Vec<NodeId> = args
                .into_iter()
                .map(|c| clone_node(ast, c, map))
                .collect();
            Kind::PassSelfCallStmt { base, name, args }
        }
        Kind::Assign { lhs, rhs } => {
            let lhs: Vec<NodeId> = lhs
                .into_iter()
                .map(|c| clone_node(ast, c, map))
                .collect();
            let rhs: Vec<NodeId> = rhs
                .into_iter()
                .map(|c| clone_node(ast, c, map))
                .collect();
            Kind::Assign { lhs, rhs }
        }
        Kind::Compound { op, lhs, rhs } => {
            let lhs = clone_node(ast, lhs, map);
            let rhs = clone_node(ast, rhs, map);
            Kind::Compound { op, lhs, rhs }
        }
        Kind::AssignIndex { base, index, dot } => {
            let base = clone_node(ast, base, map);
            let index = clone_node(ast, index, map);
            Kind::AssignIndex { base, index, dot }
        }
        Kind::AssignVar { sym } => Kind::AssignVar { sym },
        Kind::AssignGlobal { name } => Kind::AssignGlobal { name },
        Kind::Bool { value } => Kind::Bool { value },
        Kind::Number { value } => Kind::Number { value },
        Kind::Str { value } => Kind::Str { value },
        Kind::Nil => Kind::Nil,
        Kind::Vararg => Kind::Vararg,
        Kind::Or { lhs, rhs } => {
            let lhs = clone_node(ast, lhs, map);
            let rhs = clone_node(ast, rhs, map);
            Kind::Or { lhs, rhs }
        }
        Kind::And { lhs, rhs } => {
            let lhs = clone_node(ast, lhs, map);
            let rhs = clone_node(ast, rhs, map);
            Kind::And { lhs, rhs }
        }
        Kind::Lt { lhs, rhs } => {
            let lhs = clone_node(ast, lhs, map);
            let rhs = clone_node(ast, rhs, map);
            Kind::Lt { lhs, rhs }
        }
        Kind::Gt { lhs, rhs } => {
            let lhs = clone_node(ast, lhs, map);
            let rhs = clone_node(ast, rhs, map);
            Kind::Gt { lhs, rhs }
        }
        Kind::Le { lhs, rhs } => {
            let lhs = clone_node(ast, lhs, map);
            let rhs = clone_node(ast, rhs, map);
            Kind::Le { lhs, rhs }
        }
        Kind::Ge { lhs, rhs } => {
            let lhs = clone_node(ast, lhs, map);
            let rhs = clone_node(ast, rhs, map);
            Kind::Ge { lhs, rhs }
        }
        Kind::Ne { lhs, rhs } => {
            let lhs = clone_node(ast, lhs, map);
            let rhs = clone_node(ast, rhs, map);
            Kind::Ne { lhs, rhs }
        }
        Kind::Eq { lhs, rhs } => {
            let lhs = clone_node(ast, lhs, map);
            let rhs = clone_node(ast, rhs, map);
            Kind::Eq { lhs, rhs }
        }
        Kind::Concat { lhs, rhs } => {
            let lhs = clone_node(ast, lhs, map);
            let rhs = clone_node(ast, rhs, map);
            Kind::Concat { lhs, rhs }
        }
        Kind::Add { lhs, rhs } => {
            let lhs = clone_node(ast, lhs, map);
            let rhs = clone_node(ast, rhs, map);
            Kind::Add { lhs, rhs }
        }
        Kind::Sub { lhs, rhs } => {
            let lhs = clone_node(ast, lhs, map);
            let rhs = clone_node(ast, rhs, map);
            Kind::Sub { lhs, rhs }
        }
        Kind::Mul { lhs, rhs } => {
            let lhs = clone_node(ast, lhs, map);
            let rhs = clone_node(ast, rhs, map);
            Kind::Mul { lhs, rhs }
        }
        Kind::Div { lhs, rhs } => {
            let lhs = clone_node(ast, lhs, map);
            let rhs = clone_node(ast, rhs, map);
            Kind::Div { lhs, rhs }
        }
        Kind::IDiv { lhs, rhs } => {
            let lhs = clone_node(ast, lhs, map);
            let rhs = clone_node(ast, rhs, map);
            Kind::IDiv { lhs, rhs }
        }
        Kind::Mod { lhs, rhs } => {
            let lhs = clone_node(ast, lhs, map);
            let rhs = clone_node(ast, rhs, map);
            Kind::Mod { lhs, rhs }
        }
        Kind::Pow { lhs, rhs } => {
            let lhs = clone_node(ast, lhs, map);
            let rhs = clone_node(ast, rhs, map);
            Kind::Pow { lhs, rhs }
        }
        Kind::Not { rhs } => {
            let rhs = clone_node(ast, rhs, map);
            Kind::Not { rhs }
        }
        Kind::Negate { rhs } => {
            let rhs = clone_node(ast, rhs, map);
            Kind::Negate { rhs }
        }
        Kind::Len { rhs } => {
            let rhs = clone_node(ast, rhs, map);
            Kind::Len { rhs }
        }
        Kind::Index { base, index, dot } => {
            let base = clone_node(ast, base, map);
            let index = clone_node(ast, index, map);
            Kind::Index { base, index, dot }
        }
        Kind::Call { base, args } => {
            let base = clone_node(ast, base, map);
            let args: Vec<NodeId> = args
                .into_iter()
                .map(|c| clone_node(ast, c, map))
                .collect();
            Kind::Call { base, args }
        }
        Kind::PassSelfCall { base, name, args } => {
            let base = clone_node(ast, base, map);
            let args: Vec<NodeId> = args
                .into_iter()
                .map(|c| clone_node(ast, c, map))
                .collect();
            Kind::PassSelfCall { base, name, args }
        }
        Kind::Var { sym } => Kind::Var { sym },
        Kind::Global { name } => Kind::Global { name },
        Kind::FuncLit { args, body } => {
            let args: Vec<NodeId> = args
                .into_iter()
                .map(|c| clone_node(ast, c, map))
                .collect();
            let body = clone_node(ast, body, map);
            Kind::FuncLit { args, body }
        }
        Kind::Table { entries } => {
            let entries: Vec<NodeId> = entries
                .into_iter()
                .map(|c| clone_node(ast, c, map))
                .collect();
            Kind::Table { entries }
        }
        Kind::TableEntry { value } => {
            let value = clone_node(ast, value, map);
            Kind::TableEntry { value }
        }
        Kind::KeyedEntry { key, value } => {
            let key = clone_node(ast, key, map);
            let value = clone_node(ast, value, map);
            Kind::KeyedEntry { key, value }
        }
        Kind::Nop => Kind::Nop,
        Kind::IfElse {
            cond,
            true_v,
            elseifs,
            false_v,
        } => {
            let cond = clone_node(ast, cond, map);
            let true_v = clone_node(ast, true_v, map);
            let mut ne: Vec<crate::ast::ElseIfExpr> = Vec::with_capacity(elseifs.len());
            for e in elseifs {
                let c2 = clone_node(ast, e.cond, map);
                let v2 = clone_node(ast, e.value, map);
                ne.push(crate::ast::ElseIfExpr {
                    cond: c2,
                    value: v2,
                });
            }
            let false_v = clone_node(ast, false_v, map);
            Kind::IfElse {
                cond,
                true_v,
                elseifs: ne,
                false_v,
            }
        }
    };
    ast.node_mut(nid).kind = new_kind;
    nid
}

fn make_leaf(
    ast: &mut Ast,
    ctx: &LeafCtx,
    case: Option<NodeId>,
    terminal: bool,
    idx: usize,
    pos_in: &[usize],
    out_perm: &[usize],
    masked: &std::collections::BTreeSet<usize>,
    mask_pair: Option<(SymId, SymId)>,
    enc_t: SymId,
    rank: &[usize],
    n: usize,
    vararg: bool,
) -> NodeId {
    let mut stmts: Vec<NodeId> = Vec::new();
    if idx > 0 {
        if let Some((_, unmask_sym)) = mask_pair {
            for &k in masked.iter() {
                let cur = if ctx.tuple {
                    let s = ctx.slots[pos_in[k]];
                    ast.var(s)
                } else {
                    index_expr(ast, ctx.tv.unwrap(), (pos_in[k] + 1) as f64)
                };
                let plain = call1(ast, unmask_sym, cur);
                let stmt = if ctx.tuple {
                    assign_var_stmt(ast, ctx.slots[pos_in[k]], plain)
                } else {
                    assign_index_stmt(ast, ctx.tv.unwrap(), (pos_in[k] + 1) as f64, plain)
                };
                stmts.push(stmt);
            }
        }
    }
    if let Some(c) = case {
        stmts.push(c);
    }
    let state_expr = if terminal || idx + 1 >= n {
        ast.nil()
    } else {
        index_expr(ast, enc_t, rank[idx + 1] as f64)
    };
    if ctx.tuple {
        let mut args: Vec<NodeId> = vec![state_expr];
        for j in 0..ctx.slots.len() {
            let k = out_perm[j];
            let s = ctx.slots[pos_in[k]];
            let mut e = ast.var(s);
            if masked.contains(&k) {
                if let Some((mask_sym, _)) = mask_pair {
                    e = call1(ast, mask_sym, e);
                }
            }
            args.push(e);
        }
        if vararg {
            let va = ast.vararg();
            args.push(va);
        }
        let ret = ast.add(Kind::Return { args });
        stmts.push(ret);
    } else {
        let tv = ctx.tv.unwrap();
        if let Some((mask_sym, _)) = mask_pair {
            for &k in masked.iter() {
                let cur = index_expr(ast, tv, (pos_in[k] + 1) as f64);
                let masked_v = call1(ast, mask_sym, cur);
                let stmt = assign_index_stmt(ast, tv, (pos_in[k] + 1) as f64, masked_v);
                stmts.push(stmt);
            }
        }
        // In-place permutation through a scratch slot at index M+1 (the
        // driver-built table carries one extra nil entry for this). A
        // scratch local would risk being renamed onto the table
        // parameter's name and shadowing it for the assignments below.
        {
            let mm = out_perm.len();
            let scratch = (mm + 1) as f64;
            let src_of: Vec<usize> = (0..mm).map(|j| pos_in[out_perm[j]]).collect();
            let mut visited = vec![false; mm];
            for start in 0..mm {
                if visited[start] || src_of[start] == start {
                    visited[start] = true;
                    continue;
                }
                let mut cyc: Vec<usize> = vec![start];
                visited[start] = true;
                let mut cur = src_of[start];
                while cur != start {
                    cyc.push(cur);
                    visited[cur] = true;
                    cur = src_of[cur];
                }
                let first = index_expr(ast, tv, (cyc[0] + 1) as f64);
                stmts.push(assign_index_stmt(ast, tv, scratch, first));
                for w in cyc.windows(2) {
                    let rhs = index_expr(ast, tv, (w[1] + 1) as f64);
                    stmts.push(assign_index_stmt(ast, tv, (w[0] + 1) as f64, rhs));
                }
                let last = cyc[cyc.len() - 1];
                let rhs = index_expr(ast, tv, scratch);
                stmts.push(assign_index_stmt(ast, tv, (last + 1) as f64, rhs));
            }
        }
        let mut args: Vec<NodeId> = vec![state_expr];
        let tv_var = ast.var(tv);
        args.push(tv_var);
        if vararg {
            let va = ast.vararg();
            args.push(va);
        }
        let ret = ast.add(Kind::Return { args });
        stmts.push(ret);
    }
    ast.block(stmts)
}

/// Equality-chain dispatch over ranks: `if r == a then ... elseif r == b
/// ... else <last> end` with the rank order shuffled per function, so the
/// chain cannot be read as a sorted table.
fn eq_chain(ast: &mut Ast, rng: &mut Rng, r_sym: SymId, leaves_by_rank: &[NodeId]) -> NodeId {
    let n = leaves_by_rank.len();
    let mut ranks: Vec<usize> = (1..=n).collect();
    rng.shuffle(&mut ranks);
    let first = ranks[0];
    let last = ranks[n - 1];
    let rv = ast.var(r_sym);
    let rn = ast.num(first as f64);
    let cond = ast.add(Kind::Eq { lhs: rv, rhs: rn });
    let mut elseifs = Vec::new();
    for &r in ranks.iter().skip(1).take(n - 2) {
        let rv2 = ast.var(r_sym);
        let rn2 = ast.num(r as f64);
        let c = ast.add(Kind::Eq { lhs: rv2, rhs: rn2 });
        elseifs.push(crate::ast::ElseIfStmt {
            cond: c,
            body: leaves_by_rank[r - 1],
        });
    }
    let ifn = ast.add(Kind::If {
        cond,
        body: leaves_by_rank[first - 1],
        elseifs,
        elsebody: Some(leaves_by_rank[last - 1]),
    });
    ast.block(vec![ifn])
}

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


// Control flow flattening in the "multi return state machine" (trampoline)
// shape, hardened per function:
//
//   local function S(X, p1, p2, ...)   -- one branch per original statement
//       ...                            -- every branch ends with
//   end                                --   return <next state>, p1, p2, ...
//   local X = T[<entry rank>]
//   while X do X, a, b = S(X, a, b) end
//   return H(R, 1, R.n)                -- only when the body returns values
//
// Stage 1 (encoded states): state values never appear in the text.
// `enc_table_init` builds T[rank] = encoded state and R[enc] = rank at
// entry; ranks are a random permutation of the cases, leaves return
// T[next_rank], and dispatch compares R[X], so neither source order nor
// the transition graph is visible statically.
//
// Stage 2 (threading): slot positions are permuted on every hop (each
// leaf returns its values in its own order and interprets the incoming
// positions its predecessor chose), decoy slots ride along as extra
// parameters, and a random subset of slots (plus every decoy) is thunked
// through the matched bit32 mask pair from `bit32_mask_decls` -- masked
// by the producer leaf, unmasked by the consumer leaf.
//
// Stage 4 (shape): dispatch (rank tree / equality chain / handler
// table), driver (while / repeat-until / tail recursion), state
// parameter position, and tuple vs table transport are all chosen per
// function, so no single template fingerprints the output.

fn flatten_method_tramp(ast: &mut Ast, body: NodeId, rng: &mut Rng) {
    let stmts = match ast.kind(body).clone() {
        Kind::Block { stmts } => stmts,
        _ => return,
    };
    if stmts.is_empty() {
        return;
    }
    let mut hoisted: Vec<NodeId> = Vec::new();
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

    let vararg_body = case_nodes.iter().any(|c| uses_vararg(ast, *c));
    let has_return = case_nodes.iter().any(|c| contains_return(ast, *c));
    let ret_sym = ast.fresh_sym();
    let pack_sym = ast.fresh_sym();
    let unpack_sym = ast.fresh_sym();
    if has_return {
        // a `return` stores its values and ends the machine: the bare form
        // becomes the store itself, nested ones are rewritten in place
        // further below, once the leaf context is known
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
            }
        }
    }

    let n = cases.len();
    // stage 1: encoded states under a random rank permutation
    let (rank, by_rank) = rank_permutation(rng, n);
    let enc_t = ast.fresh_sym();
    let enc_r = ast.fresh_sym();
    let enc_init = enc_table_init(ast, rng, n, enc_t, enc_r);

    // stage 2: logical slots = threaded locals + decoys; per-hop output
    // permutations and the matching incoming-position maps; masked subset
    let m = threaded.len();
    let decoy_count = 1 + rng.below(3);
    let big_m = m + decoy_count;
    let mut decoy_syms: Vec<SymId> = Vec::with_capacity(decoy_count);
    for _ in 0..decoy_count {
        decoy_syms.push(ast.fresh_sym());
    }
    let mut masked: std::collections::BTreeSet<usize> = (m..big_m).collect();
    if m > 0 {
        let take = 1 + rng.below(2.min(m));
        let mut idxs: Vec<usize> = (0..m).collect();
        rng.shuffle(&mut idxs);
        for &k in idxs.iter().take(take) {
            masked.insert(k);
        }
    }
    let mut outs: Vec<Vec<usize>> = Vec::with_capacity(n);
    for idx in 0..n {
        if idx + 1 >= n {
            outs.push((0..big_m).collect());
        } else {
            let mut p: Vec<usize> = (0..big_m).collect();
            rng.shuffle(&mut p);
            outs.push(p);
        }
    }
    // posins[idx][k] = position slot of logical k inside leaf idx
    let mut posins: Vec<Vec<usize>> = Vec::with_capacity(n);
    posins.push((0..big_m).collect());
    for idx in 1..n {
        let mut inv = vec![0usize; big_m];
        for (j, &k) in outs[idx - 1].iter().enumerate() {
            inv[k] = j;
        }
        posins.push(inv);
    }

    // stage 4: per-function shapes
    let dispatch_shape = rng.below(3); // 0 rank tree, 1 equality chain, 2 handler table
    let driver_shape = rng.below(3); // 0 while, 1 repeat-until, 2 tail recursion
    let table_transport = rng.below(2) == 1;
    let state_pos = if table_transport {
        0
    } else {
        rng.below(big_m + 1)
    };
    let xp_first = rng.below(2) == 0;
    let xp = ast.fresh_sym();
    let xo = ast.fresh_sym();
    let step_sym = ast.fresh_sym();

    // primary step/router context symbols
    let mut primary_slots: Vec<SymId> = Vec::new();
    let mut primary_tv: Option<SymId> = None;
    // driver-side slot table local; distinct from the step parameter
    let mut outer_tv: Option<SymId> = None;
    if table_transport {
        primary_tv = Some(ast.fresh_sym());
        outer_tv = Some(ast.fresh_sym());
    } else {
        for _ in 0..big_m {
            primary_slots.push(ast.fresh_sym());
        }
        let decoy_decl = ast.add(Kind::LocalDecl {
            syms: decoy_syms.clone(),
            exprs: Vec::new(),
            ids: Vec::new(),
        });
        hoisted.push(decoy_decl);
    }

    let (mask_sym, unmask_sym, mask_decls) = bit32_mask_decls(ast, rng);
    let mask_pair = Some((mask_sym, unmask_sym));

    let mut handler_syms: Vec<SymId> = Vec::new();
    if dispatch_shape == 2 {
        for _ in 0..n {
            handler_syms.push(ast.fresh_sym());
        }
    }
    let mut handler_decls: Vec<NodeId> = Vec::new();
    let mut leaves_by_rank: Vec<NodeId> = Vec::with_capacity(n);
    for _ in 0..n {
        let nil_node = ast.nil();
        leaves_by_rank.push(nil_node);
    }

    for rnk in 1..=n {
        let idx = by_rank[rnk];
        let (case_opt, terminal) = cases[idx];
        let mut handler_xp: Option<SymId> = None;
        let ctx: LeafCtx = if dispatch_shape == 2 {
            handler_xp = Some(ast.fresh_sym());
            if table_transport {
                let htv = ast.fresh_sym();
                LeafCtx {
                    tuple: false,
                    slots: Vec::new(),
                    tv: Some(htv),
                }
            } else {
                let mut hs: Vec<SymId> = Vec::with_capacity(big_m);
                for _ in 0..big_m {
                    hs.push(ast.fresh_sym());
                }
                LeafCtx {
                    tuple: true,
                    slots: hs,
                    tv: None,
                }
            }
        } else if table_transport {
            LeafCtx {
                tuple: false,
                slots: Vec::new(),
                tv: primary_tv,
            }
        } else {
            LeafCtx {
                tuple: true,
                slots: primary_slots.clone(),
                tv: None,
            }
        };

        // earlier steps share nodes between statements (the AST is a DAG);
        // give this case an owned deep copy before rewriting references in it
        let mut case_node = case_opt.map(|c| clone_subtree(ast, c));
        if let Some(c) = case_node {
            // rewrite this case's threaded references to wherever its
            // logical values sit in this leaf's incoming permutation
            if table_transport {
                let tvh = ctx.tv.unwrap();
                rewrite_syms_table(ast, c, tvh, &threaded, &posins[idx]);
            } else if !threaded.is_empty() {
                let mut map: std::collections::HashMap<SymId, SymId> =
                    std::collections::HashMap::new();
                for (k, &t) in threaded.iter().enumerate() {
                    map.insert(t, ctx.slots[posins[idx][k]]);
                }
                rewrite_syms(ast, c, &map);
            }
            if has_return && !terminal {
                // the case is a single statement: wrap it so nested returns
                // (inside `if`/loops) are rewritten around it
                let param_vars: Vec<NodeId> = if table_transport {
                    let tvv = ast.var(ctx.tv.unwrap());
                    vec![tvv]
                } else {
                    let mut pv: Vec<NodeId> = Vec::with_capacity(ctx.slots.len());
                    for s in ctx.slots.iter() {
                        let v = ast.var(*s);
                        pv.push(v);
                    }
                    pv
                };
                let sp = ast.span(c);
                let blk = ast.add(Kind::Block { stmts: vec![c] });
                ast.node_mut(blk).span = sp;
                lower_returns(ast, blk, ret_sym, pack_sym, &param_vars, vararg_body);
                let inner = match ast.kind(blk).clone() {
                    Kind::Block { stmts } => stmts,
                    _ => vec![c],
                };
                case_node = Some(if inner.len() == 1 { inner[0] } else { blk });
            }
        }

        let leaf = make_leaf(
            ast,
            &ctx,
            case_node,
            terminal,
            idx,
            &posins[idx],
            &outs[idx],
            &masked,
            mask_pair,
            enc_t,
            &rank,
            n,
            vararg_body,
        );
        if dispatch_shape == 2 {
            let h_xp = handler_xp.unwrap();
            let h_args = if table_transport {
                table_sig(ast, h_xp, ctx.tv.unwrap(), xp_first, vararg_body)
            } else {
                tuple_sig(ast, h_xp, &ctx.slots, state_pos, vararg_body)
            };
            let hdecl = ast.add(Kind::LocalFuncDecl {
                sym: handler_syms[rnk - 1],
                args: h_args,
                body: leaf,
            });
            handler_decls.push(hdecl);
        }
        leaves_by_rank[rnk - 1] = leaf;
    }

    // step function (tree/chain dispatch) or router (handler table)
    let mut pre_step: Vec<NodeId> = Vec::new();
    let step_decl: NodeId = if dispatch_shape == 2 {
        pre_step.extend(handler_decls.into_iter());
        let ht = ast.fresh_sym();
        let mut entries: Vec<NodeId> = Vec::with_capacity(n);
        for &h in handler_syms.iter() {
            let v = ast.var(h);
            entries.push(ast.add(Kind::TableEntry { value: v }));
        }
        let tbl = ast.add(Kind::Table { entries });
        let h_decl = ast.add(Kind::LocalDecl {
            syms: vec![ht],
            exprs: vec![tbl],
            ids: Vec::new(),
        });
        pre_step.push(h_decl);
        let router_args = if table_transport {
            table_sig(ast, xp, primary_tv.unwrap(), xp_first, vararg_body)
        } else {
            tuple_sig(ast, xp, &primary_slots, state_pos, vararg_body)
        };
        let call_args = if table_transport {
            table_sig(ast, xp, primary_tv.unwrap(), xp_first, vararg_body)
        } else {
            tuple_sig(ast, xp, &primary_slots, state_pos, vararg_body)
        };
        let rv = ast.var(enc_r);
        let xv = ast.var(xp);
        let r_idx = ast.index_bracket(rv, xv);
        let hv = ast.var(ht);
        let handler_expr = ast.index_bracket(hv, r_idx);
        let call = ast.call(handler_expr, call_args);
        let ret = ast.add(Kind::Return { args: vec![call] });
        let router_body = ast.block(vec![ret]);
        ast.add(Kind::LocalFuncDecl {
            sym: step_sym,
            args: router_args,
            body: router_body,
        })
    } else {
        let r_sym = ast.fresh_sym();
        let rv = ast.var(enc_r);
        let xv = ast.var(xp);
        let r_expr = ast.index_bracket(rv, xv);
        let r_decl = ast.add(Kind::LocalDecl {
            syms: vec![r_sym],
            exprs: vec![r_expr],
            ids: Vec::new(),
        });
        let dispatch_node = if dispatch_shape == 0 {
            rank_tree(ast, rng, r_sym, &leaves_by_rank, 1, n)
        } else {
            eq_chain(ast, rng, r_sym, &leaves_by_rank)
        };
        let mut step_stmts: Vec<NodeId> = vec![r_decl];
        match ast.kind(dispatch_node).clone() {
            Kind::Block { stmts } => step_stmts.extend(stmts),
            _ => step_stmts.push(dispatch_node),
        }
        let step_args = if table_transport {
            table_sig(ast, xp, primary_tv.unwrap(), xp_first, vararg_body)
        } else {
            tuple_sig(ast, xp, &primary_slots, state_pos, vararg_body)
        };
        let step_body = ast.block(step_stmts);
        ast.add(Kind::LocalFuncDecl {
            sym: step_sym,
            args: step_args,
            body: step_body,
        })
    };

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
    out.extend(enc_init);
    out.extend(mask_decls);
    out.extend(pre_step);
    out.push(step_decl);

    // transport initial values: decoy driver locals (tuple) or the slot
    // table itself (table transport, logical slot k at index k + 1)
    let mut drv: Vec<SymId> = Vec::new();
    if table_transport {
        let tv = outer_tv.unwrap();
        let mut entries: Vec<NodeId> = Vec::with_capacity(big_m);
        for k in 0..big_m {
            let value = if k < m {
                let t = threaded[k];
                ast.var(t)
            } else {
                let r = (1 + rng.below(n)) as f64;
                index_expr(ast, enc_t, r)
            };
            entries.push(ast.add(Kind::TableEntry { value }));
        }
        // one extra nil entry: the permutation scratch slot (index M+1)
        let scratch_nil = ast.nil();
        entries.push(ast.add(Kind::TableEntry { value: scratch_nil }));
        let tbl = ast.add(Kind::Table { entries });
        let tv_decl = ast.add(Kind::LocalDecl {
            syms: vec![tv],
            exprs: vec![tbl],
            ids: Vec::new(),
        });
        out.push(tv_decl);
    } else {
        drv.extend(threaded.iter().copied());
        drv.extend(decoy_syms.iter().copied());
        for &dsym in decoy_syms.iter() {
            let r = (1 + rng.below(n)) as f64;
            let e = index_expr(ast, enc_t, r);
            let stmt = assign_var_stmt(ast, dsym, e);
            out.push(stmt);
        }
    }

    let state_decl = {
        let init = index_expr(ast, enc_t, rank[0] as f64);
        ast.add(Kind::LocalDecl {
            syms: vec![xo],
            exprs: vec![init],
            ids: Vec::new(),
        })
    };
    out.push(state_decl);

    // driver shapes: while / repeat-until / tail-recursive helper
    if driver_shape == 2 {
        let d_sym = ast.fresh_sym();
        let dx = ast.fresh_sym();
        let mut d_slots: Vec<SymId> = Vec::new();
        let mut d_tv: Option<SymId> = None;
        if table_transport {
            d_tv = Some(ast.fresh_sym());
        } else {
            for _ in 0..big_m {
                d_slots.push(ast.fresh_sym());
            }
        }
        let d_args = if table_transport {
            table_sig(ast, dx, d_tv.unwrap(), xp_first, vararg_body)
        } else {
            tuple_sig(ast, dx, &d_slots, state_pos, vararg_body)
        };
        let inner_args = if table_transport {
            table_sig(ast, dx, d_tv.unwrap(), xp_first, vararg_body)
        } else {
            tuple_sig(ast, dx, &d_slots, state_pos, vararg_body)
        };
        let sf = ast.var(step_sym);
        let step_call = ast.call(sf, inner_args);
        let mut lhs_syms: Vec<SymId> = vec![dx];
        if table_transport {
            lhs_syms.push(d_tv.unwrap());
        } else {
            lhs_syms.extend(d_slots.iter().copied());
        }
        let mut lhs: Vec<NodeId> = Vec::with_capacity(lhs_syms.len());
        for s in lhs_syms.iter() {
            lhs.push(ast.add(Kind::AssignVar { sym: *s }));
        }
        let assign = ast.add(Kind::Assign {
            lhs,
            rhs: vec![step_call],
        });
        let tail_args = if table_transport {
            table_sig(ast, dx, d_tv.unwrap(), xp_first, vararg_body)
        } else {
            tuple_sig(ast, dx, &d_slots, state_pos, vararg_body)
        };
        let df = ast.var(d_sym);
        let tail_call = ast.call(df, tail_args);
        let tail_ret = ast.add(Kind::Return {
            args: vec![tail_call],
        });
        let if_body = ast.block(vec![assign, tail_ret]);
        let cond = ast.var(dx);
        let ifn = ast.add(Kind::If {
            cond,
            body: if_body,
            elseifs: Vec::new(),
            elsebody: None,
        });
        let mut ret_args: Vec<NodeId> = Vec::new();
        if table_transport {
            let v = ast.var(d_tv.unwrap());
            ret_args.push(v);
        } else {
            for s in d_slots.iter() {
                let v = ast.var(*s);
                ret_args.push(v);
            }
        }
        let ret_final = ast.add(Kind::Return { args: ret_args });
        let d_body = ast.block(vec![ifn, ret_final]);
        let d_decl = ast.add(Kind::LocalFuncDecl {
            sym: d_sym,
            args: d_args,
            body: d_body,
        });
        out.push(d_decl);
        let outer_args = if table_transport {
            table_sig(ast, xo, outer_tv.unwrap(), xp_first, vararg_body)
        } else {
            tuple_sig(ast, xo, &drv, state_pos, vararg_body)
        };
        let df2 = ast.var(d_sym);
        let outer_call = ast.call(df2, outer_args);
        let outer_lhs: Vec<SymId> = if table_transport {
            vec![outer_tv.unwrap()]
        } else {
            drv.clone()
        };
        let mut lhs2: Vec<NodeId> = Vec::with_capacity(outer_lhs.len());
        for s in outer_lhs.iter() {
            lhs2.push(ast.add(Kind::AssignVar { sym: *s }));
        }
        let outer_assign = ast.add(Kind::Assign {
            lhs: lhs2,
            rhs: vec![outer_call],
        });
        out.push(outer_assign);
    } else {
        let call_args = if table_transport {
            table_sig(ast, xo, outer_tv.unwrap(), xp_first, vararg_body)
        } else {
            tuple_sig(ast, xo, &drv, state_pos, vararg_body)
        };
        let sf = ast.var(step_sym);
        let call = ast.call(sf, call_args);
        let mut lhs_syms: Vec<SymId> = vec![xo];
        if table_transport {
            lhs_syms.push(outer_tv.unwrap());
        } else {
            lhs_syms.extend(drv.iter().copied());
        }
        let mut lhs: Vec<NodeId> = Vec::with_capacity(lhs_syms.len());
        for s in lhs_syms.iter() {
            lhs.push(ast.add(Kind::AssignVar { sym: *s }));
        }
        let assign = ast.add(Kind::Assign {
            lhs,
            rhs: vec![call],
        });
        let body_block = ast.block(vec![assign]);
        if driver_shape == 0 {
            let cond = ast.var(xo);
            out.push(ast.add(Kind::While {
                body: body_block,
                cond,
            }));
        } else {
            let xv = ast.var(xo);
            let cond = ast.add(Kind::Not { rhs: xv });
            out.push(ast.add(Kind::Repeat {
                body: body_block,
                cond,
            }));
        }
    }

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
        let body_block = ast.block(vec![ret]);
        out.push(ast.add(Kind::If {
            cond,
            body: body_block,
            elseifs: Vec::new(),
            elsebody: None,
        }));
    }

    if let Kind::Block { stmts } = &mut ast.node_mut(body).kind {
        *stmts = out;
    }
}

fn flatten_method(ast: &mut Ast, body: NodeId, rng: &mut crate::rng::Rng) {
    // Count dispatch cases the way the trampoline builds them. Bodies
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
    flatten_method_tramp(ast, body, rng);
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
