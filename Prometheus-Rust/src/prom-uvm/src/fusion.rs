//! Stage-1 Vmify fusion: absorb the first layer's VM into our own.
//!
//! When the input chunk is raw Prometheus Vmify output (the format emitted
//! by `prom-core/src/vm/`), the outer runtime is statically decoded here:
//! the shipped `rebuild`/`unseal` decoder is simulated to materialize every
//! prototype's instruction columns, the decoder helpers are deleted, and
//! the interpreter loop's binary opcode-dispatch tree is replaced by a
//! per-prototype pc-ifchain whose branches hold *verbatim clones* of the
//! original handler bodies. The payload therefore reaches our compiler as
//! one fused instruction stream: no packed inner bytecode, no decoder, no
//! opcode dispatch table to lift back into a two-stage decompilation.
//!
//! Recognition is structural (identifier-name agnostic) and total: any
//! shape mismatch bails out and the caller compiles the untouched chunk
//! (the previous nested composition). No new symbols are created; every
//! name referenced by synthesized nodes is an existing Rf local.

use std::collections::{BTreeMap, HashMap, HashSet};

use prom_core::ast::{Ast, ElseIfStmt, Kind, NodeId, Num, SymId};

fn dbg_on() -> bool {
    std::env::var_os("PROM_UVM_FUSION_DEBUG").is_some()
}

macro_rules! bail {
    ($msg:literal) => {{
        if dbg_on() {
            eprintln!("fusion bail: {}", $msg);
        }
        return None;
    }};
}

// ---------------------------------------------------------------------------
// small AST accessors

fn kind<'a>(ast: &'a Ast, id: NodeId) -> &'a Kind {
    ast.kind(id)
}

fn num_f(ast: &Ast, id: NodeId) -> Option<f64> {
    match kind(ast, id) {
        Kind::Number { value: Num::F(v) } => Some(*v),
        _ => None,
    }
}

fn int_f(ast: &Ast, id: NodeId) -> Option<i64> {
    let v = num_f(ast, id)?;
    if v.fract() == 0.0 && v.abs() <= 9.0e15 {
        Some(v as i64)
    } else {
        None
    }
}

fn var_sym(ast: &Ast, id: NodeId) -> Option<SymId> {
    match kind(ast, id) {
        Kind::Var { sym } => Some(*sym),
        _ => None,
    }
}

/// (base, index) for Index reads and AssignIndex writes alike.
fn index_parts(ast: &Ast, id: NodeId) -> Option<(NodeId, NodeId)> {
    match kind(ast, id) {
        Kind::Index { base, index, .. } | Kind::AssignIndex { base, index, .. } => {
            Some((*base, *index))
        }
        _ => None,
    }
}

fn block_stmts(ast: &Ast, id: NodeId) -> Option<Vec<NodeId>> {
    match kind(ast, id) {
        Kind::Block { stmts } => Some(stmts.clone()),
        _ => None,
    }
}

/// Invoke `f` on every direct child node id of `k`.
fn for_each_child(k: &Kind, f: &mut dyn FnMut(NodeId)) {
    match k {
        Kind::Top { body } => f(*body),
        Kind::Block { stmts } => stmts.iter().for_each(|s| f(*s)),
        Kind::Continue { loop_ } => {
            if let Some(x) = loop_ {
                f(*x)
            }
        }
        Kind::Break { loop_ } => {
            if let Some(x) = loop_ {
                f(*x)
            }
        }
        Kind::Do { body } => f(*body),
        Kind::While { body, cond } => {
            f(*body);
            f(*cond);
        }
        Kind::Return { args } => args.iter().for_each(|s| f(*s)),
        Kind::Repeat { cond, body } => {
            f(*cond);
            f(*body);
        }
        Kind::ForIn { exprs, body, .. } => {
            exprs.iter().for_each(|s| f(*s));
            f(*body);
        }
        Kind::For {
            init,
            fin,
            inc,
            body,
            ..
        } => {
            f(*init);
            f(*fin);
            f(*inc);
            f(*body);
        }
        Kind::If {
            cond,
            body,
            elseifs,
            elsebody,
        } => {
            f(*cond);
            f(*body);
            for e in elseifs {
                f(e.cond);
                f(e.body);
            }
            if let Some(b) = elsebody {
                f(*b);
            }
        }
        Kind::FuncDecl { args, body, .. } => {
            args.iter().for_each(|s| f(*s));
            f(*body);
        }
        Kind::LocalFuncDecl { args, body, .. } => {
            args.iter().for_each(|s| f(*s));
            f(*body);
        }
        Kind::LocalDecl { exprs, .. } => exprs.iter().for_each(|s| f(*s)),
        Kind::Class { target, members, .. } => {
            if let Some(t) = target {
                f(*t);
            }
            members.iter().for_each(|s| f(*s));
        }
        Kind::ClassProperty { .. } => {}
        Kind::ClassMethod { args, body, .. } => {
            args.iter().for_each(|s| f(*s));
            f(*body);
        }
        Kind::CallStmt { base, args } => {
            f(*base);
            args.iter().for_each(|s| f(*s));
        }
        Kind::PassSelfCallStmt { base, args, .. } => {
            f(*base);
            args.iter().for_each(|s| f(*s));
        }
        Kind::Assign { lhs, rhs } => {
            lhs.iter().for_each(|s| f(*s));
            rhs.iter().for_each(|s| f(*s));
        }
        Kind::Compound { lhs, rhs, .. } => {
            f(*lhs);
            f(*rhs);
        }
        Kind::AssignIndex { base, index, .. } => {
            f(*base);
            f(*index);
        }
        Kind::AssignVar { .. }
        | Kind::AssignGlobal { .. }
        | Kind::Bool { .. }
        | Kind::Number { .. }
        | Kind::Str { .. }
        | Kind::Nil
        | Kind::Vararg
        | Kind::Var { .. }
        | Kind::Global { .. }
        | Kind::Nop => {}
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
            f(*lhs);
            f(*rhs);
        }
        Kind::Not { rhs } | Kind::Negate { rhs } | Kind::Len { rhs } => f(*rhs),
        Kind::Index { base, index, .. } => {
            f(*base);
            f(*index);
        }
        Kind::Call { base, args } => {
            f(*base);
            args.iter().for_each(|s| f(*s));
        }
        Kind::PassSelfCall { base, args, .. } => {
            f(*base);
            args.iter().for_each(|s| f(*s));
        }
        Kind::FuncLit { args, body } => {
            args.iter().for_each(|s| f(*s));
            f(*body);
        }
        Kind::Table { entries } => entries.iter().for_each(|s| f(*s)),
        Kind::TableEntry { value } => f(*value),
        Kind::KeyedEntry { key, value } => {
            f(*key);
            f(*value);
        }
        Kind::IfElse {
            cond,
            true_v,
            elseifs,
            false_v,
        } => {
            f(*cond);
            f(*true_v);
            for e in elseifs {
                f(e.cond);
                f(e.value);
            }
            f(*false_v);
        }
    }
}

/// Rebuild a Kind with child ids remapped through `map`.
fn remap_kind(k: &Kind, m: &dyn Fn(NodeId) -> NodeId) -> Kind {
    match k.clone() {
        Kind::Top { body } => Kind::Top { body: m(body) },
        Kind::Block { stmts } => Kind::Block {
            stmts: stmts.iter().map(|s| m(*s)).collect(),
        },
        Kind::Continue { loop_ } => Kind::Continue {
            loop_: loop_.map(m),
        },
        Kind::Break { loop_ } => Kind::Break { loop_: loop_.map(m) },
        Kind::Do { body } => Kind::Do { body: m(body) },
        Kind::While { body, cond } => Kind::While {
            body: m(body),
            cond: m(cond),
        },
        Kind::Return { args } => Kind::Return {
            args: args.iter().map(|s| m(*s)).collect(),
        },
        Kind::Repeat { cond, body } => Kind::Repeat {
            cond: m(cond),
            body: m(body),
        },
        Kind::ForIn {
            syms,
            exprs,
            ids,
            body,
        } => Kind::ForIn {
            syms,
            exprs: exprs.iter().map(|s| m(*s)).collect(),
            body: m(body),
            ids,
        },
        Kind::For {
            sym,
            init,
            fin,
            inc,
            body,
            id,
        } => Kind::For {
            sym,
            init: m(init),
            fin: m(fin),
            inc: m(inc),
            body: m(body),
            id,
        },
        Kind::If {
            cond,
            body,
            elseifs,
            elsebody,
        } => Kind::If {
            cond: m(cond),
            body: m(body),
            elseifs: elseifs
                .iter()
                .map(|e| ElseIfStmt {
                    cond: m(e.cond),
                    body: m(e.body),
                })
                .collect(),
            elsebody: elsebody.map(m),
        },
        Kind::FuncDecl {
            sym,
            name,
            indices,
            args,
            body,
        } => Kind::FuncDecl {
            sym,
            name,
            indices,
            args: args.iter().map(|s| m(*s)).collect(),
            body: m(body),
        },
        Kind::LocalFuncDecl { sym, args, body } => Kind::LocalFuncDecl {
            sym,
            args: args.iter().map(|s| m(*s)).collect(),
            body: m(body),
        },
        Kind::LocalDecl { syms, exprs, ids } => Kind::LocalDecl {
            syms,
            exprs: exprs.iter().map(|s| m(*s)).collect(),
            ids,
        },
        Kind::Class {
            modifier,
            open,
            name,
            target,
            sym,
            super_,
            members,
        } => Kind::Class {
            modifier,
            open,
            name,
            target: target.map(m),
            sym,
            super_,
            members: members.iter().map(|s| m(*s)).collect(),
        },
        c @ Kind::ClassProperty { .. } => c,
        Kind::ClassMethod {
            access,
            name,
            args,
            body,
        } => Kind::ClassMethod {
            access,
            name,
            args: args.iter().map(|s| m(*s)).collect(),
            body: m(body),
        },
        Kind::CallStmt { base, args } => Kind::CallStmt {
            base: m(base),
            args: args.iter().map(|s| m(*s)).collect(),
        },
        Kind::PassSelfCallStmt { base, name, args } => Kind::PassSelfCallStmt {
            base: m(base),
            name,
            args: args.iter().map(|s| m(*s)).collect(),
        },
        Kind::Assign { lhs, rhs } => Kind::Assign {
            lhs: lhs.iter().map(|s| m(*s)).collect(),
            rhs: rhs.iter().map(|s| m(*s)).collect(),
        },
        Kind::Compound { op, lhs, rhs } => Kind::Compound {
            op,
            lhs: m(lhs),
            rhs: m(rhs),
        },
        Kind::AssignIndex { base, index, dot } => Kind::AssignIndex {
            base: m(base),
            index: m(index),
            dot,
        },
        Kind::AssignVar { sym } => Kind::AssignVar { sym },
        Kind::AssignGlobal { name } => Kind::AssignGlobal { name },
        Kind::Bool { value } => Kind::Bool { value },
        Kind::Number { value } => Kind::Number { value },
        Kind::Str { value } => Kind::Str { value },
        Kind::Nil => Kind::Nil,
        Kind::Vararg => Kind::Vararg,
        Kind::Or { lhs, rhs } => Kind::Or {
            lhs: m(lhs),
            rhs: m(rhs),
        },
        Kind::And { lhs, rhs } => Kind::And {
            lhs: m(lhs),
            rhs: m(rhs),
        },
        Kind::Lt { lhs, rhs } => Kind::Lt {
            lhs: m(lhs),
            rhs: m(rhs),
        },
        Kind::Gt { lhs, rhs } => Kind::Gt {
            lhs: m(lhs),
            rhs: m(rhs),
        },
        Kind::Le { lhs, rhs } => Kind::Le {
            lhs: m(lhs),
            rhs: m(rhs),
        },
        Kind::Ge { lhs, rhs } => Kind::Ge {
            lhs: m(lhs),
            rhs: m(rhs),
        },
        Kind::Ne { lhs, rhs } => Kind::Ne {
            lhs: m(lhs),
            rhs: m(rhs),
        },
        Kind::Eq { lhs, rhs } => Kind::Eq {
            lhs: m(lhs),
            rhs: m(rhs),
        },
        Kind::Concat { lhs, rhs } => Kind::Concat {
            lhs: m(lhs),
            rhs: m(rhs),
        },
        Kind::Add { lhs, rhs } => Kind::Add {
            lhs: m(lhs),
            rhs: m(rhs),
        },
        Kind::Sub { lhs, rhs } => Kind::Sub {
            lhs: m(lhs),
            rhs: m(rhs),
        },
        Kind::Mul { lhs, rhs } => Kind::Mul {
            lhs: m(lhs),
            rhs: m(rhs),
        },
        Kind::Div { lhs, rhs } => Kind::Div {
            lhs: m(lhs),
            rhs: m(rhs),
        },
        Kind::IDiv { lhs, rhs } => Kind::IDiv {
            lhs: m(lhs),
            rhs: m(rhs),
        },
        Kind::Mod { lhs, rhs } => Kind::Mod {
            lhs: m(lhs),
            rhs: m(rhs),
        },
        Kind::Pow { lhs, rhs } => Kind::Pow {
            lhs: m(lhs),
            rhs: m(rhs),
        },
        Kind::Not { rhs } => Kind::Not { rhs: m(rhs) },
        Kind::Negate { rhs } => Kind::Negate { rhs: m(rhs) },
        Kind::Len { rhs } => Kind::Len { rhs: m(rhs) },
        Kind::Index { base, index, dot } => Kind::Index {
            base: m(base),
            index: m(index),
            dot,
        },
        Kind::Call { base, args } => Kind::Call {
            base: m(base),
            args: args.iter().map(|s| m(*s)).collect(),
        },
        Kind::PassSelfCall { base, name, args } => Kind::PassSelfCall {
            base: m(base),
            name,
            args: args.iter().map(|s| m(*s)).collect(),
        },
        Kind::Var { sym } => Kind::Var { sym },
        Kind::Global { name } => Kind::Global { name },
        Kind::FuncLit { args, body } => Kind::FuncLit {
            args: args.iter().map(|s| m(*s)).collect(),
            body: m(body),
        },
        Kind::Table { entries } => Kind::Table {
            entries: entries.iter().map(|s| m(*s)).collect(),
        },
        Kind::TableEntry { value } => Kind::TableEntry { value: m(value) },
        Kind::KeyedEntry { key, value } => Kind::KeyedEntry {
            key: m(key),
            value: m(value),
        },
        Kind::Nop => Kind::Nop,
        Kind::IfElse {
            cond,
            true_v,
            elseifs,
            false_v,
        } => Kind::IfElse {
            cond: m(cond),
            true_v: m(true_v),
            elseifs: elseifs
                .iter()
                .map(|e| prom_core::ast::ElseIfExpr {
                    cond: m(e.cond),
                    value: m(e.value),
                })
                .collect(),
            false_v: m(false_v),
        },
    }
}

/// Deep-clone a subtree into the same arena, preserving node metadata
/// (span/paren/scope/binding id) so the binder's resolution stays valid.
fn clone_subtree(ast: &mut Ast, root: NodeId, map: &mut HashMap<NodeId, NodeId>) -> NodeId {
    if let Some(&n) = map.get(&root) {
        return n;
    }
    let (k, span, paren, scope, bid, is_const, fn_block) = {
        let node = &ast.nodes[root as usize];
        (
            node.kind.clone(),
            node.span,
            node.paren,
            node.scope,
            node.id,
            node.is_const,
            node.fn_block,
        )
    };
    let mut child_map: HashMap<NodeId, NodeId> = HashMap::new();
    let mut children = Vec::new();
    for_each_child(&k, &mut |c| children.push(c));
    for c in children {
        let nc = clone_subtree(ast, c, map);
        child_map.insert(c, nc);
    }
    let new_kind = remap_kind(&k, &|id| child_map.get(&id).copied().unwrap_or(id));
    let nid = ast.add(new_kind);
    map.insert(root, nid);
    let node = ast.node_mut(nid);
    node.span = span;
    node.paren = paren;
    node.scope = scope;
    node.id = bid;
    node.is_const = is_const;
    node.fn_block = fn_block;
    nid
}

/// Collect all node ids in the subtree (including root) matching `pred`.
fn find_in_subtree<F: Fn(&Ast, NodeId, &Kind) -> bool>(
    ast: &Ast,
    root: NodeId,
    pred: &F,
) -> Vec<NodeId> {
    let mut out = Vec::new();
    let mut stack = vec![root];
    while let Some(id) = stack.pop() {
        if (id as usize) >= ast.nodes.len() {
            continue;
        }
        let k = kind(ast, id);
        if pred(ast, id, k) {
            out.push(id);
        }
        let mut ch = Vec::new();
        for_each_child(k, &mut |c| ch.push(c));
        stack.extend(ch);
    }
    out
}

fn contains_number(ast: &Ast, root: NodeId, want: f64) -> bool {
    !find_in_subtree(ast, root, &|a, id, _| num_f(a, id) == Some(want)).is_empty()
}

// ---------------------------------------------------------------------------
// table graph (records)

#[derive(Clone, Debug)]
enum Val {
    Num(f64),
    Str(Vec<u8>),
    Bool(bool),
    Nil,
    Ref(i64),
}

struct Graph {
    tables: HashMap<i64, BTreeMap<i64, Val>>,
}

impl Graph {
    fn get<'a>(&'a self, tid: i64, key: i64) -> Option<&'a Val> {
        self.tables.get(&tid)?.get(&key)
    }
    fn num(&self, tid: i64, key: i64) -> Option<i64> {
        match self.get(tid, key)? {
            Val::Num(v) if v.fract() == 0.0 && v.abs() <= 9.0e15 => Some(*v as i64),
            _ => None,
        }
    }
    fn ref_of(&self, tid: i64, key: i64) -> Option<i64> {
        match self.get(tid, key)? {
            Val::Ref(r) => Some(*r),
            _ => None,
        }
    }
    /// dense 1..=n array of Num entries
    fn num_array(&self, tid: i64) -> Option<Vec<i64>> {
        let t = self.tables.get(&tid)?;
        let mut out = Vec::new();
        for (i, v) in t.iter() {
            if *i != out.len() as i64 + 1 {
                return None;
            }
            match v {
                Val::Num(x) if x.fract() == 0.0 && x.abs() <= 9.0e15 => out.push(*x as i64),
                _ => return None,
            }
        }
        Some(out)
    }
    /// dense 1..=n array of Ref entries
    fn ref_array(&self, tid: i64) -> Option<Vec<i64>> {
        let t = self.tables.get(&tid)?;
        let mut out = Vec::new();
        for (i, v) in t.iter() {
            if *i != out.len() as i64 + 1 {
                return None;
            }
            match v {
                Val::Ref(r) => out.push(*r),
                _ => return None,
            }
        }
        Some(out)
    }
    /// sparse numeric map (line table)
    fn sparse_nums(&self, tid: i64) -> Option<BTreeMap<i64, i64>> {
        let t = self.tables.get(&tid)?;
        let mut out = BTreeMap::new();
        for (k, v) in t {
            match v {
                Val::Num(x) if x.fract() == 0.0 => {
                    out.insert(*k, *x as i64);
                }
                _ => return None,
            }
        }
        Some(out)
    }
}

// ---------------------------------------------------------------------------
// decode simulation (measure / derive / unseal)

#[derive(Clone, Debug)]
enum ArgVal {
    Num(i64),
    List(Vec<i64>),
}

struct Decoded {
    opc: Vec<i64>,
    cols: [Vec<Option<ArgVal>>; 4],
}

struct Meta {
    n: usize,
    radices: Vec<i64>,
    biases: [i64; 4],
    ranges: [i64; 4],
    lists: Vec<Vec<i64>>,
    lines: BTreeMap<i64, i64>,
    groups: Vec<[i64; 5]>, // first,last,lanes,rest_bits,rest_digits (1-based fields)
}

const STATE: u64 = 4294967296;

fn mix32(s: &mut u64) {
    *s = (*s * 1664525 + 1013904223) % STATE;
}

fn derive_key(len: i64, ins: i64, noise: i64, alpha_sum: i64) -> [u64; 7] {
    let mut s = ((alpha_sum as u64 * 2654435761) % STATE
        + (len as u64) * 40503
        + (ins as u64) * 97
        + noise as u64)
        % STATE;
    let mut k = [0u64; 7];
    for slot in k.iter_mut() {
        mix32(&mut s);
        *slot = s;
    }
    [
        (k[0] % 262144) * 2 + 1,
        k[1] % 262144,
        k[2] % 65536,
        (k[3] % 262144) * 2 + 1,
        k[4] % 1024,
        k[5],
        k[6],
    ]
}

struct Keys {
    meta: i64,
    code: i64,
    children: i64,
    line_base: i64,
}

fn get_meta(g: &Graph, tid: i64, keys: &Keys) -> Option<Meta> {
    let m = g.ref_of(tid, keys.meta)?;
    let n = g.num(m, 1)? as usize;
    let radices = g.num_array(g.ref_of(m, 3)?)?;
    if radices.len() != 7 || radices.iter().any(|r| *r <= 0) {
        return None;
    }
    let biases_v = g.num_array(g.ref_of(m, 4)?)?;
    let ranges_v = g.num_array(g.ref_of(m, 5)?)?;
    if biases_v.len() != 4 || ranges_v.len() != 4 {
        return None;
    }
    let mut biases = [0i64; 4];
    let mut ranges = [0i64; 4];
    biases.copy_from_slice(&biases_v);
    ranges.copy_from_slice(&ranges_v);
    let list_refs = g.ref_array(g.ref_of(m, 6)?)?;
    let mut lists = Vec::new();
    for lr in list_refs {
        lists.push(g.num_array(lr)?);
    }
    let lines = g.sparse_nums(g.ref_of(m, 7)?)?;
    let group_refs = g.ref_array(g.ref_of(m, 8)?)?;
    let mut groups = Vec::new();
    for gr in group_refs {
        let mut a = [0i64; 5];
        for i in 0..5 {
            a[i] = g.num(gr, i as i64 + 1)?;
        }
        groups.push(a);
    }
    Some(Meta {
        n,
        radices,
        biases,
        ranges,
        lists,
        lines,
        groups,
    })
}

fn children_of(g: &Graph, tid: i64, keys: &Keys) -> Option<Vec<i64>> {
    match g.get(tid, keys.children) {
        None => Some(Vec::new()),
        Some(Val::Ref(r)) => g.ref_array(*r),
        _ => None,
    }
}

fn measure(g: &Graph, tid: i64, keys: &Keys, seen: &mut HashSet<i64>) -> Option<(i64, i64)> {
    if !seen.insert(tid) {
        return None;
    }
    let text = match g.get(tid, keys.code)? {
        Val::Str(s) => s.len() as i64,
        _ => return None,
    };
    let meta = get_meta(g, tid, keys)?;
    let mut totals = (text, meta.n as i64);
    for ch in children_of(g, tid, keys)? {
        let (c, i) = measure(g, ch, keys, seen)?;
        totals.0 += c;
        totals.1 += i;
    }
    Some(totals)
}

fn unseal(
    g: &Graph,
    tid: i64,
    idx: i64,
    key: &[u64; 7],
    byt: &[i64; 256],
    keys: &Keys,
    out: &mut HashMap<i64, Decoded>,
    order: &mut Vec<i64>,
) -> Option<i64> {
    let meta = get_meta(g, tid, keys)?;
    let text = match g.get(tid, keys.code)? {
        Val::Str(s) => s.clone(),
        _ => return None,
    };
    let (ka, kb, kc, kd, ke) = (key[0], key[1], key[2], key[3], key[4]);
    let mut a = (key[5] + idx as u64 * 7919) % STATE;
    let mut b = (key[6] + idx as u64 * 104729) % STATE;
    let mut pos = 0usize;
    let mut opc = vec![0i64; meta.n];
    let mut cols: [Vec<Option<ArgVal>>; 4] = [
        vec![None; meta.n],
        vec![None; meta.n],
        vec![None; meta.n],
        vec![None; meta.n],
    ];
    for pc in 1..=(meta.n as i64) {
        let mut f = [0i64; 7];
        let mut l: i64 = 0;
        for grp in &meta.groups {
            let (first, _last, lanes, rest_bits, rest_digits) =
                (grp[0], grp[1], grp[2], grp[3], grp[4]);
            let mut v: i64 = 0;
            let mut scale: i64 = 1;
            for li in 1..=lanes {
                l += 1;
                let (bits, digits) = if li == lanes {
                    (rest_bits, rest_digits)
                } else {
                    (24, 4)
                };
                if !(1..=24).contains(&bits) || digits < 1 || digits > 8 {
                    return None;
                }
                let modulus: i64 = 1i64 << bits;
                let mut e: i64 = 0;
                for _ in 0..digits {
                    let byte = *text.get(pos)? as usize;
                    pos += 1;
                    let d = byt[byte];
                    if d < 0 {
                        return None;
                    }
                    e = e * 64 + d;
                }
                let t = (a * ka + b * kb + pc as u64 * kc + l as u64 * ke) % STATE;
                let lo = t % 67108864;
                let sq = (lo * lo) % STATE;
                a = (sq + b + pc as u64) % STATE;
                b = (t + a + l as u64) % STATE;
                let mask = ((a * kd + b) % modulus as u64) as i64;
                let add = (e - mask).rem_euclid(modulus);
                v += add * scale;
                scale *= 16777216;
            }
            let mut vv = v;
            for fi in first..=grp[1] {
                if !(1..=7).contains(&fi) {
                    return None;
                }
                let r = meta.radices[(fi - 1) as usize];
                let dv = vv % r;
                vv = (vv - dv) / r;
                f[(fi - 1) as usize] = dv;
            }
        }
        let id = f[0] + 1;
        opc[(pc - 1) as usize] = match meta.lines.get(&pc) {
            Some(ln) => -(ln * keys.line_base + id),
            None => id,
        };
        let na = f[1];
        let mask = f[2];
        if !(0..=4).contains(&na) {
            return None;
        }
        for k in 0..na {
            let dv = f[(3 + k) as usize];
            let val = if (mask >> k) & 1 == 1 {
                let li = dv - meta.ranges[k as usize];
                if li < 0 || li as usize >= meta.lists.len() {
                    return None;
                }
                ArgVal::List(meta.lists[li as usize].clone())
            } else {
                ArgVal::Num(dv + meta.biases[k as usize])
            };
            cols[k as usize][(pc - 1) as usize] = Some(val);
        }
    }
    if pos != text.len() {
        return None;
    }
    out.insert(
        tid,
        Decoded { opc, cols },
    );
    order.push(tid);
    let mut next = idx;
    for ch in children_of(g, tid, keys)? {
        next = unseal(g, ch, next + 1, key, byt, keys, out, order)?;
    }
    Some(next)
}

// ---------------------------------------------------------------------------
// recognition

struct Located {
    block: NodeId,
    return_idx: usize,
    vm_func: NodeId,
    vm_body: NodeId,
    call_node: NodeId,
    rebuild_sym: SymId,
    shards: NodeId,
    count: i64,
    root_id: i64,
}

fn locate(ast: &Ast) -> Option<Located> {
    // rebuild calls: Call{ base: Var, args: [Table, Number, Number] }
    let mut rebuild_calls: Vec<(NodeId, SymId, NodeId, i64, i64)> = Vec::new();
    for (i, node) in ast.nodes.iter().enumerate() {
        if let Kind::Call { base, args } = &node.kind {
            if args.len() != 3 {
                continue;
            }
            let Some(rs) = var_sym(ast, *base) else {
                continue;
            };
            if !matches!(kind(ast, args[0]), Kind::Table { .. }) {
                continue;
            }
            let (Some(c), Some(r)) = (int_f(ast, args[1]), int_f(ast, args[2])) else {
                continue;
            };
            rebuild_calls.push((i as NodeId, rs, args[0], c, r));
        }
    }
    if rebuild_calls.len() != 1 {
        bail!("rebuild call count != 1");
    }
    let (rebuild_node, rebuild_sym, shards, count, root_id) = rebuild_calls[0];
    // VM call: Call whose args contain the rebuild call, base is FuncLit
    let mut vm_calls = Vec::new();
    for (i, node) in ast.nodes.iter().enumerate() {
        if let Kind::Call { base, args } = &node.kind {
            if args.contains(&rebuild_node) && matches!(kind(ast, *base), Kind::FuncLit { .. }) {
                vm_calls.push(i as NodeId);
            }
        }
    }
    if vm_calls.len() != 1 {
        bail!("vm call count != 1");
    }
    let call_node = vm_calls[0];
    let (vm_func, vm_body) = match kind(ast, call_node) {
        Kind::Call { base, .. } => match kind(ast, *base) {
            Kind::FuncLit { body, .. } => (*base, *body),
            _ => bail!("vm base not funclit"),
        },
        _ => bail!("vm call shape"),
    };
    // chunk block: Block containing Return{args:[call_node]}
    let mut blocks = Vec::new();
    for (i, node) in ast.nodes.iter().enumerate() {
        if let Kind::Block { stmts } = &node.kind {
            for (idx, s) in stmts.iter().enumerate() {
                if let Kind::Return { args } = kind(ast, *s) {
                    if args.len() == 1 && args[0] == call_node {
                        blocks.push((i as NodeId, idx));
                    }
                }
            }
        }
    }
    if blocks.len() != 1 {
        bail!("chunk block count != 1");
    }
    let (block, return_idx) = blocks[0];
    Some(Located {
        block,
        return_idx,
        vm_func,
        vm_body,
        call_node,
        rebuild_sym,
        shards,
        count,
        root_id,
    })
}

struct Helpers {
    alpha: Vec<u8>,
    opcol_key: i64,
    cols: [i64; 4],
    meta_key: i64,
    code_key: i64,
    children_key: i64,
    line_base: i64,
}

fn func_body(ast: &Ast, stmt: NodeId) -> Option<NodeId> {
    match kind(ast, stmt) {
        Kind::LocalFuncDecl { body, .. } => Some(*body),
        _ => None,
    }
}

fn classify_helpers(ast: &Ast, loc: &Located) -> Option<Helpers> {
    let stmts = block_stmts(ast, loc.block)?;
    let helper_stmts = stmts[..loc.return_idx].to_vec();
    let mut alpha: Option<Vec<u8>> = None;
    let mut num_locals: HashMap<SymId, i64> = HashMap::new();
    let mut cols_by_sym: HashMap<SymId, [i64; 4]> = HashMap::new();
    let mut funcs: HashMap<SymId, NodeId> = HashMap::new();
    let mut empty_tables = 0usize;
    let mut for_count = 0usize;
    for &stmt in &helper_stmts {
        match kind(ast, stmt) {
            Kind::LocalDecl { syms, exprs, .. } => {
                if syms.len() != 1 || exprs.len() != 1 {
                    bail!("helper local shape");
                }
                match kind(ast, exprs[0]).clone() {
                    Kind::Str { value } => {
                        if value.len() != 64 || value.iter().collect::<HashSet<_>>().len() != 64 {
                            bail!("alpha shape");
                        }
                        if alpha.is_some() {
                            bail!("alpha dup");
                        }
                        alpha = Some(value);
                    }
                    Kind::Number { .. } => {
                        let v = int_f(ast, exprs[0])?;
                        num_locals.insert(syms[0], v);
                    }
                    Kind::Table { entries } => {
                        if entries.is_empty() {
                            empty_tables += 1;
                        } else if entries.len() == 4 {
                            let mut vals = [0i64; 4];
                            for (j, e) in entries.iter().enumerate() {
                                match kind(ast, *e) {
                                    Kind::TableEntry { value } => {
                                        vals[j] = int_f(ast, *value)?;
                                    }
                                    _ => bail!("cols entry shape"),
                                }
                            }
                            cols_by_sym.insert(syms[0], vals);
                        } else {
                            bail!("helper table shape");
                        }
                    }
                    _ => bail!("helper local expr kind"),
                }
            }
            Kind::LocalFuncDecl { sym, .. } => {
                funcs.insert(*sym, stmt);
            }
            Kind::For { .. } => {
                for_count += 1;
            }
            _ => bail!("helper stmt kind"),
        }
    }
    let alpha = alpha?;
    if funcs.len() != 5 || !funcs.contains_key(&loc.rebuild_sym) {
        bail!("helper func count");
    }
    if empty_tables != 1 || for_count != 1 || num_locals.is_empty() {
        bail!("helper decls incomplete");
    }
    // measure: first Index-local = meta, Len-index assign = code, later Index-local = children
    let mut measure: Option<(SymId, i64, i64, i64)> = None; // sym, meta, code, children
    for (&sym, &stmt) in &funcs {
        if sym == loc.rebuild_sym {
            continue;
        }
        let Some(body) = func_body(ast, stmt) else {
            continue;
        };
        let Some(stmts) = block_stmts(ast, body) else {
            continue;
        };
        let (mut meta_k, mut code_k, mut children_k, mut p_sym) =
            (None, None, None, None);
        for s in &stmts {
            match kind(ast, *s) {
                Kind::LocalDecl { syms, exprs, .. } if syms.len() == 1 && exprs.len() == 1 => {
                    if let Kind::Index { base, index, .. } = kind(ast, exprs[0]) {
                        if let (Some(bs), Some(k)) = (var_sym(ast, *base), int_f(ast, *index)) {
                            match (p_sym, meta_k) {
                                (None, None) => {
                                    p_sym = Some(bs);
                                    meta_k = Some(k);
                                }
                                (Some(ps), Some(_)) if ps == bs && children_k.is_none() && k != meta_k.unwrap() => {
                                    children_k = Some(k);
                                }
                                _ => {}
                            }
                        }
                    }
                }
                Kind::Assign { lhs, rhs } if lhs.len() == 1 && rhs.len() == 1 => {
                    if let Kind::Add { lhs: l1, rhs: r1 } = kind(ast, rhs[0]) {
                        if let (
                            Kind::Len { rhs: len_rhs },
                            Some(ps),
                        ) = (kind(ast, *r1), p_sym)
                        {
                            if let Kind::Index { base, index, .. } = kind(ast, *len_rhs) {
                                if var_sym(ast, *base) == Some(ps) {
                                    if let Some(k) = int_f(ast, *index) {
                                        code_k = Some(k);
                                        let _ = l1;
                                    }
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        let (Some(mk), Some(ck), Some(chk)) = (meta_k, code_k, children_k) else {
            continue;
        };
        if mk == ck || mk == chk || ck == chk {
            continue;
        }
        if measure.replace((sym, mk, ck, chk)).is_some() {
            bail!("measure ambiguous");
        }
    }
    let (measure_sym, meta_key, code_key, children_key) = measure?;
    // unseal: contains P[meta] = nil
    let mut unseal_sym: Option<SymId> = None;
    for (&sym, &stmt) in &funcs {
        if sym == loc.rebuild_sym || sym == measure_sym {
            continue;
        }
        let Some(body) = func_body(ast, stmt) else {
            continue;
        };
        let hits = find_in_subtree(ast, body, &|a, _id, k| {
            matches!(k, Kind::Assign{lhs, rhs}
                if lhs.len() == 1 && rhs.len() == 1
                && matches!(index_parts(a, lhs[0]), Some((_, index)) if int_f(a, index) == Some(meta_key))
                && matches!(a.kind(rhs[0]), Kind::Nil))
        });
        if !hits.is_empty() {
            if unseal_sym.replace(sym).is_some() {
                bail!("unseal ambiguous");
            }
        }
    }
    let unseal_sym = unseal_sym?;
    let unseal_body = func_body(ast, funcs[&unseal_sym])?;
    // opcol + code local sym from unseal: code[X] = opc (X numeric local)
    let mut opcol_key: Option<i64> = None;
    let mut code_sym: Option<SymId> = None;
    for &id in &find_in_subtree(ast, unseal_body, &|a, _id, k| {
        matches!(k, Kind::Assign{lhs, rhs} if lhs.len()==1 && rhs.len()==1
            && matches!(index_parts(a, lhs[0]), Some((_, index))
                if var_sym(a, index).is_some()
                && num_locals.contains_key(&var_sym(a, index).unwrap())))
    }) {
        if let Kind::Assign { lhs, .. } = kind(ast, id) {
            if let Some((base, index)) = index_parts(ast, lhs[0]) {
                let x = var_sym(ast, index)?;
                let v = num_locals[&x];
                if opcol_key.replace(v).is_some() && opcol_key != Some(v) {
                    bail!("opcol ambiguous");
                }
                code_sym = var_sym(ast, base);
            }
        }
    }
    let opcol_key = opcol_key?;
    let code_sym = code_sym?;
    // cols: code[COLS[k]] pattern
    let mut cols_sym: Option<SymId> = None;
    for &id in &find_in_subtree(ast, unseal_body, &|a, _id, k| {
        matches!(index_parts(a, _id), Some((base, index))
            if var_sym(a, base) == Some(code_sym)
            && matches!(a.kind(index), Kind::Index{..}))
        && matches!(k, Kind::Index{..} | Kind::AssignIndex{..})
    }) {
        if let Some((_, index)) = index_parts(ast, id) {
            if let Kind::Index { base, .. } = kind(ast, index) {
                if let Some(cs) = var_sym(ast, *base) {
                    if cols_sym.replace(cs).is_some() && cols_sym != Some(cs) {
                        bail!("cols ambiguous");
                    }
                }
            }
        }
    }
    let cols = cols_by_sym.get(&cols_sym?)?;
    let cols = *cols;
    // line_base: -(ln * LB + f[1] + 1) in unseal
    let mut line_bases: HashSet<i64> = HashSet::new();
    for &id in &find_in_subtree(ast, unseal_body, &|_a, _id, k| {
        matches!(k, Kind::Negate{..})
    }) {
        if let Kind::Negate { rhs } = kind(ast, id) {
            if let Kind::Add { lhs: l1, .. } = kind(ast, *rhs) {
                if let Kind::Add { lhs: l2, .. } = kind(ast, *l1) {
                    if let Kind::Mul { rhs: r2, .. } = kind(ast, *l2) {
                        if let Some(lb) = int_f(ast, *r2) {
                            line_bases.insert(lb);
                        }
                    }
                }
            }
        }
    }
    if line_bases.len() != 1 {
        bail!("line_base ambiguous");
    }
    let line_base = *line_bases.iter().next().unwrap();
    if !(2..=10000).contains(&line_base) {
        bail!("line_base range");
    }
    // meta read + code write presence in unseal
    let has_meta_read = !find_in_subtree(ast, unseal_body, &|a, _id, k| {
        matches!(k, Kind::Index{index, ..} if int_f(a, *index) == Some(meta_key))
    })
    .is_empty();
    let has_code_write = !find_in_subtree(ast, unseal_body, &|a, _id, k| {
        matches!(k, Kind::Assign{lhs, rhs} if lhs.len()==1 && rhs.len()==1
            && matches!(index_parts(a, lhs[0]), Some((_, index)) if int_f(a, index) == Some(code_key)))
    })
    .is_empty();
    if !has_meta_read || !has_code_write {
        bail!("unseal key validation");
    }
    // derive + mix32 validation among remaining funcs
    let rest: Vec<SymId> = funcs
        .keys()
        .copied()
        .filter(|s| *s != loc.rebuild_sym && *s != measure_sym && *s != unseal_sym)
        .collect();
    if rest.len() != 2 {
        bail!("derive/mix32 count");
    }
    let mut have_derive = false;
    let mut have_mix = false;
    for s in &rest {
        let body = func_body(ast, funcs[s])?;
        if contains_number(ast, body, 262144.0)
            && contains_number(ast, body, 65536.0)
            && contains_number(ast, body, 1024.0)
        {
            have_derive = true;
        }
        if contains_number(ast, body, 1664525.0)
            && contains_number(ast, body, 1013904223.0)
            && contains_number(ast, body, 4294967296.0)
        {
            have_mix = true;
        }
    }
    if !have_derive || !have_mix {
        bail!("derive/mix32 validation");
    }
    Some(Helpers {
        alpha,
        opcol_key,
        cols,
        meta_key,
        code_key,
        children_key,
        line_base,
    })
}

// ---------------------------------------------------------------------------
// shards -> graph

fn parse_shards(ast: &Ast, shards: NodeId) -> Option<Graph> {
    let Kind::Table { entries } = kind(ast, shards) else {
        bail!("shards not table");
    };
    let mut tables: HashMap<i64, BTreeMap<i64, Val>> = HashMap::new();
    for shard_entry in entries {
        let Kind::TableEntry { value: shard_tbl } = kind(ast, *shard_entry) else {
            bail!("shard entry kind");
        };
        let Kind::Table { entries: records } = kind(ast, *shard_tbl) else {
            bail!("shard not table");
        };
        for rec in records {
            let Kind::TableEntry { value: rec_tbl } = kind(ast, *rec) else {
                bail!("record entry kind");
            };
            let Kind::Table { entries: fields } = kind(ast, *rec_tbl) else {
                bail!("record not table");
            };
            if fields.len() != 3 && fields.len() != 4 {
                bail!("record arity");
            }
            let mut vals: Vec<NodeId> = Vec::new();
            for f in fields {
                let Kind::TableEntry { value } = kind(ast, *f) else {
                    bail!("record field kind");
                };
                vals.push(*value);
            }
            let id = int_f(ast, vals[0])?;
            let key = int_f(ast, vals[1])?;
            let val = match kind(ast, vals[2]).clone() {
                Kind::Number { value: Num::F(v) } => Val::Num(v),
                Kind::Str { value } => Val::Str(value),
                Kind::Bool { value } => Val::Bool(value),
                Kind::Nil => Val::Nil,
                _ => bail!("record value kind"),
            };
            let val = if vals.len() == 4 {
                if int_f(ast, vals[3]) != Some(1) {
                    bail!("record ref mark");
                }
                match val {
                    Val::Num(v) if v.fract() == 0.0 => Val::Ref(v as i64),
                    _ => bail!("record ref value"),
                }
            } else {
                val
            };
            let entry = tables.entry(id).or_default();
            if entry.insert(key, val).is_some() {
                bail!("record dup key");
            }
        }
    }
    // tables with zero entries emit no records (rebuild creates them
    // empty); materialize any referenced id that has no records.
    let mut needed: HashSet<i64> = tables.keys().copied().collect();
    for t in tables.values() {
        for v in t.values() {
            if let Val::Ref(r) = v {
                needed.insert(*r);
            }
        }
    }
    for id in needed {
        tables.entry(id).or_default();
    }
    Some(Graph { tables })
}

// ---------------------------------------------------------------------------
// Rf dispatch extraction

struct RfInfo {
    while_body: NodeId,
    dispatch_stmt: NodeId,
    p_sym: SymId,
    p_template: NodeId,
    ipc_sym: SymId,
    ipc_template: NodeId,
    badop_stmt_template: NodeId,
    leaves: HashMap<i64, NodeId>,
}

fn walk_tree(
    ast: &Ast,
    node: NodeId,
    op_sym: &mut Option<SymId>,
    op_template: &mut Option<NodeId>,
    badop: &mut Option<SymId>,
    leaves: &mut HashMap<i64, NodeId>,
) -> bool {
    let Kind::If {
        cond,
        body,
        elseifs,
        elsebody,
    } = kind(ast, node)
    else {
        return false;
    };
    if !elseifs.is_empty() {
        return false;
    }
    let Some(elsebody) = elsebody else {
        return false;
    };
    match kind(ast, *cond).clone() {
        Kind::Le { lhs, rhs } => {
            let Some(vs) = var_sym(ast, lhs) else {
                return false;
            };
            let Some(n) = int_f(ast, rhs) else {
                return false;
            };
            let _ = n;
            match op_sym {
                None => {
                    *op_sym = Some(vs);
                    *op_template = Some(lhs);
                }
                Some(s) if *s == vs => {}
                _ => return false,
            }
            let (Some(b1), Some(b2)) = (block_stmts(ast, *body), block_stmts(ast, *elsebody))
            else {
                return false;
            };
            if b1.len() != 1 || b2.len() != 1 {
                return false;
            }
            walk_tree(ast, b1[0], op_sym, op_template, badop, leaves)
                && walk_tree(ast, b2[0], op_sym, op_template, badop, leaves)
        }
        Kind::Eq { lhs, rhs } => {
            let Some(vs) = var_sym(ast, lhs) else {
                return false;
            };
            let Some(n) = int_f(ast, rhs) else {
                return false;
            };
            match op_sym {
                None => {
                    *op_sym = Some(vs);
                    *op_template = Some(lhs);
                }
                Some(s) if *s == vs => {}
                _ => return false,
            }
            let Some(eb) = block_stmts(ast, *elsebody) else {
                return false;
            };
            if eb.len() != 1 {
                return false;
            }
            let Kind::CallStmt { base, args } = kind(ast, eb[0]) else {
                return false;
            };
            let Some(bs) = var_sym(ast, *base) else {
                return false;
            };
            if args.len() != 1 || var_sym(ast, args[0]) != Some(vs) {
                return false;
            }
            match badop {
                None => *badop = Some(bs),
                Some(s) if *s == bs => {}
                _ => return false,
            }
            leaves.insert(n, *body).is_none()
        }
        _ => false,
    }
}

fn find_rf(ast: &Ast, vm_body: NodeId, h: &Helpers) -> Option<RfInfo> {
    let stmts = block_stmts(ast, vm_body)?;
    let mut found: Option<RfInfo> = None;
    for stmt in &stmts {
        // candidate function bodies: LocalFuncDecl or LocalDecl = function
        let (params, body) = match kind(ast, *stmt) {
            Kind::LocalFuncDecl { args, body, .. } => (args.clone(), *body),
            Kind::LocalDecl { exprs, .. } if exprs.len() == 1 => {
                match kind(ast, exprs[0]) {
                    Kind::FuncLit { args, body } => (args.clone(), *body),
                    _ => continue,
                }
            }
            _ => continue,
        };
        let Some(body_stmts) = block_stmts(ast, body) else {
            continue;
        };
        // While(true) direct stmt
        let mut whiles = Vec::new();
        for s in &body_stmts {
            if let Kind::While { body: wb, cond } = kind(ast, *s) {
                if matches!(kind(ast, *cond), Kind::Bool { value: true }) {
                    whiles.push((*s, *wb));
                }
            }
        }
        if whiles.len() != 1 {
            continue;
        }
        let (_, while_body) = whiles[0];
        let Some(wstmts) = block_stmts(ast, while_body) else {
            continue;
        };
        // ipc: first stmt LocalDecl{syms:[ipc], exprs:[Var]}
        let (ipc_sym, _ipc_template) = match wstmts.first().and_then(|s| match kind(ast, *s) {
            Kind::LocalDecl { syms, exprs, .. } if syms.len() == 1 && exprs.len() == 1 => {
                let t = exprs[0];
                if var_sym(ast, t).is_some() {
                    Some((syms[0], t))
                } else {
                    None
                }
            }
            _ => None,
        }) {
            Some(x) => x,
            None => continue,
        };
        // ipc Var template: some Index with index Var(ipc) in loop body
        let ipc_templates = find_in_subtree(ast, while_body, &|a, _id, k| {
            matches!(k, Kind::Index{index, ..} if var_sym(a, *index) == Some(ipc_sym))
        });
        let ipc_template = match ipc_templates.first() {
            Some(&t) => {
                if let Kind::Index { index, .. } = kind(ast, t) {
                    *index
                } else {
                    t
                }
            }
            None => continue,
        };
        // dispatch tree: If stmt that walks successfully
        let mut tree_hits = Vec::new();
        for s in &wstmts {
            if !matches!(kind(ast, *s), Kind::If { .. }) {
                continue;
            }
            let (mut op_sym, mut op_tmpl, mut badop) = (None, None, None);
            let mut leaves: HashMap<i64, NodeId> = HashMap::new();
            if walk_tree(ast, *s, &mut op_sym, &mut op_tmpl, &mut badop, &mut leaves)
                && !leaves.is_empty()
            {
                tree_hits.push((*s, op_sym?, op_tmpl?, badop?, leaves));
            }
        }
        if tree_hits.len() != 1 {
            continue;
        }
        let (dispatch_stmt, _opcode_sym, _opcode_template, badop_sym, leaves) = tree_hits.into_iter().next().unwrap();
        // badop stmt template: any leaf else stmt
        let badop_stmt_template = {
            let any_leaf = *leaves.values().next()?;
            // find the sibling if node containing this leaf is complex; instead
            // locate a CallStmt with base Var(badop_sym) inside body subtree
            let hits = find_in_subtree(ast, body, &|a, _id, k| {
                matches!(k, Kind::CallStmt{base, ..} if var_sym(a, *base) == Some(badop_sym))
            });
            let _ = any_leaf;
            *hits.first()?
        };
        // P sym from params
        let Some(&p_node) = params.first() else {
            continue;
        };
        let Some(p_sym) = var_sym(ast, p_node) else {
            continue;
        };
        // prologue cross-checks: opc column + cols from code[...]
        let mut opc_ok = false;
        let mut cols_ok = false;
        for s in &body_stmts {
            if let Kind::LocalDecl { exprs, .. } = kind(ast, *s) {
                for e in exprs {
                    if let Kind::Index { index, .. } = kind(ast, *e) {
                        if int_f(ast, *index) == Some(h.opcol_key) {
                            opc_ok = true;
                        }
                    }
                }
                if exprs.len() == 4 {
                    let mut vals = [0i64; 4];
                    let mut good = true;
                    for (j, e) in exprs.iter().enumerate() {
                        match kind(ast, *e) {
                            Kind::Index { index, .. } => match int_f(ast, *index) {
                                Some(v) => vals[j] = v,
                                None => good = false,
                            },
                            _ => good = false,
                        }
                    }
                    if good && vals == h.cols {
                        cols_ok = true;
                    }
                }
            }
        }
        if !opc_ok || !cols_ok {
            bail!("rf prologue columns mismatch");
        }
        let info = RfInfo {
            while_body,
            dispatch_stmt,
            p_sym,
            p_template: p_node,
            ipc_sym,
            ipc_template,
            badop_stmt_template,
            leaves,
        };
        if found.replace(info).is_some() {
            bail!("rf ambiguous");
        }
    }
    found
}

// ---------------------------------------------------------------------------
// synthesis helpers

fn num_node(ast: &mut Ast, v: f64) -> NodeId {
    ast.add(Kind::Number {
        value: Num::F(v),
    })
}

fn int_node(ast: &mut Ast, v: i64) -> NodeId {
    num_node(ast, v as f64)
}

fn mk_var(ast: &mut Ast, sym: SymId, template: NodeId) -> NodeId {
    let nid = ast.add(Kind::Var { sym });
    let (scope, bid, paren) = {
        let t = &ast.nodes[template as usize];
        (t.scope, t.id, t.paren)
    };
    let n = ast.node_mut(nid);
    n.scope = scope;
    n.id = bid;
    n.paren = paren;
    nid
}

fn keyed(ast: &mut Ast, key: NodeId, value: NodeId) -> NodeId {
    ast.add(Kind::KeyedEntry { key, value })
}

fn positional(ast: &mut Ast, value: NodeId) -> NodeId {
    ast.add(Kind::TableEntry { value })
}

fn table_of(ast: &mut Ast, entries: Vec<NodeId>) -> NodeId {
    ast.add(Kind::Table { entries })
}

fn block_of(ast: &mut Ast, stmts: Vec<NodeId>) -> NodeId {
    ast.add(Kind::Block { stmts })
}

fn eq_num(ast: &mut Ast, lhs: NodeId, v: i64) -> NodeId {
    let r = int_node(ast, v);
    ast.add(Kind::Eq { lhs, rhs: r })
}

fn eq_var_num(ast: &mut Ast, sym: SymId, tmpl: NodeId, v: i64) -> NodeId {
    let l = mk_var(ast, sym, tmpl);
    eq_num(ast, l, v)
}

fn or_chain(ast: &mut Ast, mut acc: NodeId, sym: SymId, tmpl: NodeId, vals: &[i64]) -> NodeId {
    for &v in vals {
        let r = eq_var_num(ast, sym, tmpl, v);
        acc = ast.add(Kind::Or { lhs: acc, rhs: r });
    }
    acc
}

fn build_array(
    ast: &mut Ast,
    items: &[Option<ArgVal>],
    keyed_sparse: bool,
) -> NodeId {
    let mut entries = Vec::new();
    for (i, item) in items.iter().enumerate() {
        if let Some(av) = item {
            let vnode = match av {
                ArgVal::Num(n) => int_node(ast, *n),
                ArgVal::List(regs) => {
                    let mut es: Vec<NodeId> = Vec::new();
                    for r in regs {
                        let n = int_node(ast, *r);
                        es.push(positional(ast, n));
                    }
                    table_of(ast, es)
                }
            };
            if keyed_sparse {
                let k = int_node(ast, i as i64 + 1);
                entries.push(keyed(ast, k, vnode));
            } else {
                entries.push(positional(ast, vnode));
            }
        }
    }
    table_of(ast, entries)
}

fn build_columns(
    ast: &mut Ast,
    dec: &Decoded,
    h: &Helpers,
) -> NodeId {
    let mut entries = Vec::new();
    // opcode column: dense (every pc present)
    let opc_items: Vec<Option<ArgVal>> =
        dec.opc.iter().map(|v| Some(ArgVal::Num(*v))).collect();
    let opc_node = build_array(ast, &opc_items, false);
    let k = int_node(ast, h.opcol_key);
    entries.push(keyed(ast, k, opc_node));
    for (ci, colkey) in h.cols.iter().enumerate() {
        let node = build_array(ast, &dec.cols[ci], true);
        let k = int_node(ast, *colkey);
        entries.push(keyed(ast, k, node));
    }
    table_of(ast, entries)
}

fn build_instance(
    ast: &mut Ast,
    g: &Graph,
    tid: i64,
    h: &Helpers,
    decoded: &HashMap<i64, Decoded>,
    base_of: &HashMap<i64, i64>,
    base_key: i64,
    stack: &mut HashSet<i64>,
) -> Option<NodeId> {
    if !stack.insert(tid) {
        return None;
    }
    let table = g.tables.get(&tid)?.clone();
    let is_proto = decoded.contains_key(&tid);
    let mut entries = Vec::new();
    for (key, val) in &table {
        if is_proto && *key == h.meta_key {
            continue;
        }
        let vnode = if is_proto && *key == h.code_key {
            build_columns(ast, decoded.get(&tid)?, h)
        } else {
            match val {
                Val::Num(v) => num_node(ast, *v),
                Val::Str(s) => ast.add(Kind::Str {
                    value: s.clone(),
                }),
                Val::Bool(b) => ast.add(Kind::Bool { value: *b }),
                Val::Nil => ast.add(Kind::Nil),
                Val::Ref(r) => build_instance(ast, g, *r, h, decoded, base_of, base_key, stack)?,
            }
        };
        let k = int_node(ast, *key);
        entries.push(keyed(ast, k, vnode));
    }
    if is_proto {
        let k = int_node(ast, base_key);
        let v = int_node(ast, base_of[&tid]);
        entries.push(keyed(ast, k, v));
    }
    stack.remove(&tid);
    Some(table_of(ast, entries))
}

// ---------------------------------------------------------------------------

/// Attempt Vmify fusion. Returns true when the chunk was rewritten.
/// On any mismatch the AST is left semantically untouched (orphan nodes
/// appended during the attempt are unreachable from the root).
pub fn try_fuse(ast: &mut Ast, root: NodeId) -> bool {
    if std::env::var_os("PROM_UVM_NO_FUSION").is_some() {
        return false;
    }
    match try_fuse_inner(ast, root) {
        Some(()) => true,
        None => false,
    }
}

fn try_fuse_inner(ast: &mut Ast, root: NodeId) -> Option<()> {
    let _ = root;
    let loc = locate(ast)?;
    let helpers = classify_helpers(ast, &loc)?;
    let keys = Keys {
        meta: helpers.meta_key,
        code: helpers.code_key,
        children: helpers.children_key,
        line_base: helpers.line_base,
    };
    // top-param R[2] must be unused inside the VM body (noise field is dropped)
    let vm_top_sym = {
        let vmf = kind(ast, loc.vm_func).clone();
        match vmf {
            Kind::FuncLit { args, .. } => {
                let s = var_sym(ast, *args.first()?)?;
                s
            }
            _ => bail!("vm func shape"),
        }
    };
    if !find_in_subtree(ast, loc.vm_body, &|a, _id, k| {
        matches!(k, Kind::Index{base, index, dot: false}
            if var_sym(a, *base) == Some(vm_top_sym) && int_f(a, *index) == Some(2))
    })
    .is_empty()
    {
        bail!("top[2] referenced in vm body");
    }
    // graph
    let g = parse_shards(ast, loc.shards)?;
    if g.tables.len() as i64 != loc.count {
        bail!("table count mismatch");
    }
    let top_id = loc.root_id;
    let root_proto = g.ref_of(top_id, 1)?;
    let noise = g.num(top_id, 2)?;
    // alphabet byte map
    let mut byt = [-1i64; 256];
    for (i, b) in helpers.alpha.iter().enumerate() {
        byt[*b as usize] = i as i64;
    }
    let alpha_sum: i64 = helpers.alpha.iter().map(|b| *b as i64).sum();
    let mut seen = HashSet::new();
    let (chars, ins) = measure(&g, root_proto, &keys, &mut seen)?;
    let key = derive_key(chars, ins, noise, alpha_sum);
    let mut decoded: HashMap<i64, Decoded> = HashMap::new();
    let mut order: Vec<i64> = Vec::new();
    unseal(&g, root_proto, 1, &key, &byt, &keys, &mut decoded, &mut order)?;
    // every decoded opcode must have a leaf
    let rf = find_rf(ast, loc.vm_body, &helpers)?;
    for tid in &order {
        for opv in &decoded[tid].opc {
            let id = if *opv < 0 {
                (-opv) % helpers.line_base
            } else {
                *opv
            };
            if id < 1 || !rf.leaves.contains_key(&id) {
                bail!("opcode without leaf");
            }
        }
    }
    // fresh base key
    let mut used_keys: HashSet<i64> = HashSet::new();
    for t in g.tables.values() {
        for k in t.keys() {
            used_keys.insert(*k);
        }
    }
    used_keys.insert(helpers.opcol_key);
    for c in helpers.cols {
        used_keys.insert(c);
    }
    let mut base_key = 16777215i64;
    while used_keys.contains(&base_key) {
        base_key -= 1;
        if base_key < 0 {
            bail!("no base key");
        }
    }
    let base_of: HashMap<i64, i64> = order
        .iter()
        .enumerate()
        .map(|(i, t)| (*t, i as i64))
        .collect();
    // ---- build phase (appends nodes only; no structural edits yet) ----
    let mut clone_map: HashMap<NodeId, NodeId> = HashMap::new();
    // per-proto inner ifchain
    let mut proto_branches: Vec<(i64, NodeId)> = Vec::new(); // base idx, inner if node
    for tid in &order {
        let dec = decoded.get(tid)?;
        let mut by_op: BTreeMap<i64, Vec<i64>> = BTreeMap::new();
        for (pc0, opv) in dec.opc.iter().enumerate() {
            let id = if *opv < 0 {
                (-opv) % helpers.line_base
            } else {
                *opv
            };
            by_op.entry(id).or_default().push(pc0 as i64 + 1);
        }
        let inner_node = if by_op.is_empty() {
            let nop = ast.add(Kind::Nop);
            block_of(ast, vec![nop])
        } else {
            let mut groups: Vec<(Vec<i64>, NodeId)> = Vec::new();
            for (opid, pcs) in &by_op {
                let leaf = rf.leaves[opid];
                let cloned = clone_subtree(ast, leaf, &mut clone_map);
                groups.push((pcs.clone(), cloned));
            }
            let (first_pcs, first_body) = groups.remove(0);
            let first_cond = {
                let f0 = eq_var_num(ast, rf.ipc_sym, rf.ipc_template, first_pcs[0]);
                or_chain(ast, f0, rf.ipc_sym, rf.ipc_template, &first_pcs[1..])
            };
            let mut elseifs = Vec::new();
            for (pcs, body) in &groups {
                let c0 = eq_var_num(ast, rf.ipc_sym, rf.ipc_template, pcs[0]);
                let cond = or_chain(ast, c0, rf.ipc_sym, rf.ipc_template, &pcs[1..]);
                elseifs.push(ElseIfStmt { cond, body: *body });
            }
            let badop_stmt = clone_subtree(ast, rf.badop_stmt_template, &mut clone_map);
            let elsebody = block_of(ast, vec![badop_stmt]);
            ast.add(Kind::If {
                cond: first_cond,
                body: first_body,
                elseifs,
                elsebody: Some(elsebody),
            })
        };
        proto_branches.push((base_of[tid], inner_node));
    }
    // outer if: R[base_key] == base
    let (first_base, first_inner) = proto_branches.remove(0);
    let mk_base_cond = |ast: &mut Ast, base: i64| -> NodeId {
        let r = mk_var(ast, rf.p_sym, rf.p_template);
        let k = int_node(ast, base_key);
        let idx = ast.add(Kind::Index {
            base: r,
            index: k,
            dot: false,
        });
        eq_num(ast, idx, base)
    };
    let first_cond = mk_base_cond(ast, first_base);
    let mut elseifs = Vec::new();
    for (b, inner) in &proto_branches {
        let cond = mk_base_cond(ast, *b);
        let body = block_of(ast, vec![*inner]);
        elseifs.push(ElseIfStmt { cond, body });
    }
    let badop_stmt = clone_subtree(ast, rf.badop_stmt_template, &mut clone_map);
    let outer_body = block_of(ast, vec![first_inner]);
    let outer_else = block_of(ast, vec![badop_stmt]);
    let outer = ast.add(Kind::If {
        cond: first_cond,
        body: outer_body,
        elseifs,
        elsebody: Some(outer_else),
    });
    // root instance literal
    let mut stack = HashSet::new();
    let root_instance = build_instance(
        ast,
        &g,
        root_proto,
        &helpers,
        &decoded,
        &base_of,
        base_key,
        &mut stack,
    )?;
    let root_entry = positional(ast, root_instance);
    let root_arg = table_of(ast, vec![root_entry]);
    // ---- commit phase (infallible structural edits) ----
    // 1. chunk block: drop helper statements (keep Return onward)
    match kind(ast, loc.block).clone() {
        Kind::Block { mut stmts } => {
            stmts.drain(..loc.return_idx);
            *ast.kind_mut(loc.block) = Kind::Block { stmts };
        }
        _ => unreachable!(),
    }
    // 2. VM call args[0] := root_arg
    match kind(ast, loc.call_node).clone() {
        Kind::Call { base, mut args } => {
            args[0] = root_arg;
            *ast.kind_mut(loc.call_node) = Kind::Call { base, args };
        }
        _ => unreachable!(),
    }
    // 3. Rf loop body: replace dispatch stmt with outer ifchain
    match kind(ast, rf.while_body).clone() {
        Kind::Block { mut stmts } => {
            for s in stmts.iter_mut() {
                if *s == rf.dispatch_stmt {
                    *s = outer;
                }
            }
            *ast.kind_mut(rf.while_body) = Kind::Block { stmts };
        }
        _ => unreachable!(),
    }
    if dbg_on() {
        eprintln!(
            "fusion ok: {} protos fused, base_key={}",
            order.len(),
            base_key
        );
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use prom_core::ast::Ast;
    use prom_core::bind;
    use prom_core::lex::LuaVersion;
    use prom_core::parse::Parser;

    fn parse(src: &[u8]) -> (Ast, NodeId) {
        let mut ast = Ast::new();
        let sid = ast.source("fusion-test.lua", Some(src.to_vec()), false);
        let root = Parser::parse_top_with(
            &mut ast,
            src,
            sid,
            LuaVersion::LuaU,
            false,
            false,
            false,
        )
        .unwrap();
        ast.root = root;
        bind::analyze(&mut ast).unwrap();
        (ast, root)
    }

    #[test]
    fn plain_source_not_fused() {
        let (mut ast, root) = parse(b"local s = 0\nwhile s < 3 do s = s + 1 end\nreturn s\n");
        assert!(!try_fuse(&mut ast, root));
    }

    #[test]
    fn vmify_stage1_fuses_and_compiles() {
        let src = include_bytes!("../tests/fixtures/fusion_stage1.lua");
        let (mut ast, root) = parse(src);
        assert!(try_fuse(&mut ast, root), "fixture must fuse");
        let proto = crate::compiler::compile(&ast, root).expect("fused compiles");
        assert!(!proto.code.is_empty());
    }
}
