// arena based ast. every node/scope/symbol has a stable id so steps can key maps
// by identity without fighting the borrow checker.

use std::collections::{HashMap, HashSet};

pub type NodeId = u32;
pub type SymId = u32;
pub type ScopeId = u32;
pub type SourceId = u32;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub source: SourceId,
    pub start_line: u32,
    pub start_col: u32,
    pub end_line: u32,
    pub end_col: u32,
    pub start_off: usize,
    pub end_off: usize,
}

#[derive(Clone, Debug)]
pub struct SourceRec {
    pub path: String,
    pub content: Option<Vec<u8>>,
    pub internal: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Num {
    F(f64),
    // numeric literal text kept verbatim, e.g. "0xFF" from NumbersToExpressions
    Raw(Vec<u8>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompoundOp {
    Add,
    Sub,
    Mul,
    Div,
    IDiv,
    Mod,
    Pow,
    Concat,
}

impl CompoundOp {
    pub fn sym(self) -> &'static str {
        match self {
            CompoundOp::Add => "+=",
            CompoundOp::Sub => "-=",
            CompoundOp::Mul => "*=",
            CompoundOp::Div => "/=",
            CompoundOp::IDiv => "//=",
            CompoundOp::Mod => "%=",
            CompoundOp::Pow => "^=",
            CompoundOp::Concat => "..=",
        }
    }
}

#[derive(Clone, Debug)]
pub struct ElseIfStmt {
    pub cond: NodeId,
    pub body: NodeId,
}

#[derive(Clone, Debug)]
pub struct ElseIfExpr {
    pub cond: NodeId,
    pub value: NodeId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassAccess {
    Public,
    Private,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassModifier {
    None,
    Local,
    Const,
    Export,
}

#[derive(Clone, Debug)]
pub enum Kind {
    Top {
        body: NodeId,
    },
    Block {
        stmts: Vec<NodeId>,
    },

    Continue {
        loop_: Option<NodeId>,
    },
    Break {
        loop_: Option<NodeId>,
    },
    Do {
        body: NodeId,
    },
    While {
        body: NodeId,
        cond: NodeId,
    },
    Return {
        args: Vec<NodeId>,
    },
    Repeat {
        cond: NodeId,
        body: NodeId,
    },
    ForIn {
        syms: Vec<SymId>,
        exprs: Vec<NodeId>,
        body: NodeId,
        ids: Vec<u32>,
    },
    For {
        sym: SymId,
        init: NodeId,
        fin: NodeId,
        inc: NodeId,
        body: NodeId,
        id: u32,
    },
    If {
        cond: NodeId,
        body: NodeId,
        elseifs: Vec<ElseIfStmt>,
        elsebody: Option<NodeId>,
    },
    FuncDecl {
        sym: Option<SymId>,
        name: Option<String>,
        indices: Vec<String>,
        args: Vec<NodeId>,
        body: NodeId,
    },
    LocalFuncDecl {
        sym: SymId,
        args: Vec<NodeId>,
        body: NodeId,
    },
    LocalDecl {
        syms: Vec<SymId>,
        exprs: Vec<NodeId>,
        ids: Vec<u32>,
    },
    Class {
        modifier: ClassModifier,
        open: bool,
        name: String,
        target: Option<NodeId>,
        sym: Option<SymId>,
        super_: Option<NodeId>,
        members: Vec<NodeId>,
    },
    ClassProperty {
        access: ClassAccess,
        name: String,
    },
    ClassMethod {
        access: ClassAccess,
        name: String,
        args: Vec<NodeId>,
        body: NodeId,
    },
    CallStmt {
        base: NodeId,
        args: Vec<NodeId>,
    },
    PassSelfCallStmt {
        base: NodeId,
        name: String,
        args: Vec<NodeId>,
    },
    Assign {
        lhs: Vec<NodeId>,
        rhs: Vec<NodeId>,
    },
    Compound {
        op: CompoundOp,
        lhs: NodeId,
        rhs: NodeId,
    },
    AssignIndex {
        base: NodeId,
        index: NodeId,
        dot: bool,
    },
    AssignVar {
        sym: SymId,
    },
    AssignGlobal {
        name: String,
    },

    Bool {
        value: bool,
    },
    Number {
        value: Num,
    },
    Str {
        value: Vec<u8>,
    },
    Nil,
    Vararg,
    Or {
        lhs: NodeId,
        rhs: NodeId,
    },
    And {
        lhs: NodeId,
        rhs: NodeId,
    },
    Lt {
        lhs: NodeId,
        rhs: NodeId,
    },
    Gt {
        lhs: NodeId,
        rhs: NodeId,
    },
    Le {
        lhs: NodeId,
        rhs: NodeId,
    },
    Ge {
        lhs: NodeId,
        rhs: NodeId,
    },
    Ne {
        lhs: NodeId,
        rhs: NodeId,
    },
    Eq {
        lhs: NodeId,
        rhs: NodeId,
    },
    Concat {
        lhs: NodeId,
        rhs: NodeId,
    },
    Add {
        lhs: NodeId,
        rhs: NodeId,
    },
    Sub {
        lhs: NodeId,
        rhs: NodeId,
    },
    Mul {
        lhs: NodeId,
        rhs: NodeId,
    },
    Div {
        lhs: NodeId,
        rhs: NodeId,
    },
    IDiv {
        lhs: NodeId,
        rhs: NodeId,
    },
    Mod {
        lhs: NodeId,
        rhs: NodeId,
    },
    Pow {
        lhs: NodeId,
        rhs: NodeId,
    },
    Not {
        rhs: NodeId,
    },
    Negate {
        rhs: NodeId,
    },
    Len {
        rhs: NodeId,
    },
    Index {
        base: NodeId,
        index: NodeId,
        dot: bool,
    },
    Call {
        base: NodeId,
        args: Vec<NodeId>,
    },
    PassSelfCall {
        base: NodeId,
        name: String,
        args: Vec<NodeId>,
    },
    Var {
        sym: SymId,
    },
    Global {
        name: String,
    },
    FuncLit {
        args: Vec<NodeId>,
        body: NodeId,
    },
    Table {
        entries: Vec<NodeId>,
    },
    TableEntry {
        value: NodeId,
    },
    KeyedEntry {
        key: NodeId,
        value: NodeId,
    },
    Nop,
    IfElse {
        cond: NodeId,
        true_v: NodeId,
        elseifs: Vec<ElseIfExpr>,
        false_v: NodeId,
    },
}

impl Kind {
    pub fn is_expr(&self) -> bool {
        matches!(
            self,
            Kind::Bool { .. }
                | Kind::Number { .. }
                | Kind::Str { .. }
                | Kind::Nil
                | Kind::Vararg
                | Kind::Or { .. }
                | Kind::And { .. }
                | Kind::Lt { .. }
                | Kind::Gt { .. }
                | Kind::Le { .. }
                | Kind::Ge { .. }
                | Kind::Ne { .. }
                | Kind::Eq { .. }
                | Kind::Concat { .. }
                | Kind::Add { .. }
                | Kind::Sub { .. }
                | Kind::Mul { .. }
                | Kind::Div { .. }
                | Kind::IDiv { .. }
                | Kind::Mod { .. }
                | Kind::Pow { .. }
                | Kind::Not { .. }
                | Kind::Negate { .. }
                | Kind::Len { .. }
                | Kind::Index { .. }
                | Kind::AssignIndex { .. }
                | Kind::Call { .. }
                | Kind::PassSelfCall { .. }
                | Kind::Var { .. }
                | Kind::Global { .. }
                | Kind::AssignVar { .. }
                | Kind::AssignGlobal { .. }
                | Kind::FuncLit { .. }
                | Kind::Table { .. }
                | Kind::IfElse { .. }
        )
    }
}

#[derive(Clone, Debug)]
pub struct Node {
    pub kind: Kind,
    pub span: Option<Span>,
    pub paren: bool,
    // binding analysis: relevant scope (owner for blocks/decls, target for refs)
    pub scope: Option<ScopeId>,
    // binding analysis id, 0 when unused
    pub id: u32,
    pub is_const: bool,
    // set by the walker for blocks that are function bodies
    pub fn_block: bool,
    pub locked: bool,
}

#[derive(Clone, Debug)]
pub struct Sym {
    pub name: String,
    pub scope: Option<ScopeId>,
    pub id: u32,
    pub decl: Option<NodeId>,
    pub name_span: Option<Span>,
    pub keep_name: bool,
    // per-scope `local <letter> = nil` introduced by localize_nils: the name
    // must stay a single letter through renaming and sanitizing
    pub nil_local: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Scope {
    pub parent: Option<ScopeId>,
    pub level: u32,
    pub is_global: bool,
    pub children: Vec<ScopeId>,
    // 1-based binding ids
    pub variables: Vec<String>,
    pub symbols: Vec<Option<SymId>>,
    pub lookup: HashMap<String, u32>,
    pub refcounts: HashMap<u32, u32>,
    // (target scope, target id, count)
    pub higher: Vec<(ScopeId, u32, u32)>,
    pub depth: i32,
    pub owner: Option<ScopeId>,
}

#[derive(Default)]
pub struct Analysis {
    pub owners: HashMap<ScopeId, ScopeId>,
    pub captured: HashSet<SymId>,
    pub declarations: HashMap<SymId, NodeId>,
    pub references: HashMap<SymId, Vec<NodeId>>,
    pub reads: HashMap<SymId, Vec<NodeId>>,
    pub writes: HashMap<SymId, Vec<NodeId>>,
}

#[derive(Default)]
pub struct Ast {
    pub nodes: Vec<Node>,
    pub syms: Vec<Sym>,
    pub scopes: Vec<Scope>,
    pub root: NodeId,
    pub global_scope: ScopeId,
    pub sources: Vec<SourceRec>,
    pub vm_runtime: Option<NodeId>,
    pub vm_data: Option<NodeId>,
    pub dispatched: bool,
    /// set once `WrapInFunction` has installed an environment table; a second
    /// pass must not try to alias the first pass' aliases
    pub env_wrapped: bool,
    pub line_mode: bool,
    pub keep_function_names: bool,
    pub stack_test: bool,
    pub host_wrapper: bool,
    pub class_syntax: bool,
    pub analysis: Option<Analysis>,
    pub warnings: Vec<String>,
    internal_counts: HashMap<String, u32>,
}

impl Ast {
    pub fn new() -> Ast {
        Ast::default()
    }

    pub fn node(&self, id: NodeId) -> &Node {
        &self.nodes[id as usize]
    }

    pub fn node_mut(&mut self, id: NodeId) -> &mut Node {
        &mut self.nodes[id as usize]
    }

    pub fn kind(&self, id: NodeId) -> &Kind {
        &self.nodes[id as usize].kind
    }

    pub fn kind_mut(&mut self, id: NodeId) -> &mut Kind {
        &mut self.nodes[id as usize].kind
    }

    pub fn span(&self, id: NodeId) -> Option<Span> {
        self.nodes[id as usize].span
    }

    pub fn add(&mut self, kind: Kind) -> NodeId {
        let is_const = matches!(
            kind,
            Kind::Bool { .. } | Kind::Number { .. } | Kind::Str { .. } | Kind::Nil
        );
        self.nodes.push(Node {
            kind,
            span: None,
            paren: false,
            scope: None,
            id: 0,
            is_const,
            fn_block: false,
            locked: false,
        });
        (self.nodes.len() - 1) as NodeId
    }

    pub fn with_span(&mut self, kind: Kind, span: Option<Span>) -> NodeId {
        let id = self.add(kind);
        self.nodes[id as usize].span = span;
        id
    }

    pub fn sym(&mut self, name: impl Into<String>) -> SymId {
        self.syms.push(Sym {
            name: name.into(),
            scope: None,
            id: 0,
            decl: None,
            name_span: None,
            keep_name: false,
            nil_local: false,
        });
        (self.syms.len() - 1) as SymId
    }

    pub fn fresh_sym(&mut self) -> SymId {
        let name = format!("__Prometheus0x5b_local_{}", self.syms.len() + 1);
        self.sym(name)
    }

    pub fn sym_name(&self, s: SymId) -> &str {
        &self.syms[s as usize].name
    }

    pub fn set_sym_name(&mut self, s: SymId, name: String) {
        self.syms[s as usize].name = name;
    }

    pub fn num(&mut self, v: f64) -> NodeId {
        self.add(Kind::Number { value: Num::F(v) })
    }

    pub fn num_raw(&mut self, v: impl Into<Vec<u8>>) -> NodeId {
        self.add(Kind::Number {
            value: Num::Raw(v.into()),
        })
    }

    pub fn int(&mut self, v: i64) -> NodeId {
        self.num(v as f64)
    }

    pub fn string(&mut self, v: impl Into<Vec<u8>>) -> NodeId {
        self.add(Kind::Str { value: v.into() })
    }

    pub fn str_expr(&mut self, v: &str) -> NodeId {
        self.string(v.as_bytes().to_vec())
    }

    pub fn boolean(&mut self, v: bool) -> NodeId {
        self.add(Kind::Bool { value: v })
    }

    pub fn nil(&mut self) -> NodeId {
        self.add(Kind::Nil)
    }

    pub fn vararg(&mut self) -> NodeId {
        self.add(Kind::Vararg)
    }

    pub fn var(&mut self, s: SymId) -> NodeId {
        self.add(Kind::Var { sym: s })
    }

    pub fn global(&mut self, name: &str) -> NodeId {
        self.add(Kind::Global {
            name: name.to_string(),
        })
    }

    pub fn block(&mut self, stmts: Vec<NodeId>) -> NodeId {
        self.add(Kind::Block { stmts })
    }

    pub fn top(&mut self, body: NodeId) -> NodeId {
        self.root = self.add(Kind::Top { body });
        self.root
    }

    pub fn call(&mut self, base: NodeId, args: Vec<NodeId>) -> NodeId {
        self.add(Kind::Call { base, args })
    }

    pub fn call_stmt(&mut self, base: NodeId, args: Vec<NodeId>) -> NodeId {
        self.add(Kind::CallStmt { base, args })
    }

    pub fn index(&mut self, base: NodeId, key: NodeId) -> NodeId {
        self.add(Kind::Index {
            base,
            index: key,
            dot: true,
        })
    }

    pub fn index_bracket(&mut self, base: NodeId, key: NodeId) -> NodeId {
        self.add(Kind::Index {
            base,
            index: key,
            dot: false,
        })
    }

    pub fn index_str(&mut self, base: NodeId, key: &str) -> NodeId {
        let k = self.str_expr(key);
        self.index(base, k)
    }

    pub fn bin(&mut self, kind: fn(NodeId, NodeId) -> Kind, lhs: NodeId, rhs: NodeId) -> NodeId {
        self.add(kind(lhs, rhs))
    }

    pub fn source(&mut self, path: &str, content: Option<Vec<u8>>, internal: bool) -> SourceId {
        self.sources.push(SourceRec {
            path: path.to_string(),
            content,
            internal,
        });
        (self.sources.len() - 1) as SourceId
    }

    // internal:&label/n sources are distinguishable in maps like the lua impl
    pub fn source_internal(&mut self, label: &str, content: Vec<u8>) -> SourceId {
        let n = self.internal_counts.entry(label.to_string()).or_insert(0);
        *n += 1;
        let path = format!("Prometheus0x5b-internal://{}/{}", label, *n);
        self.source(&path, Some(content), true)
    }

    pub fn generated_span(&mut self, label: &str) -> Span {
        let content = format!("-- Generated {} code\n", label);
        let sid = self.source_internal(label, content.into_bytes());
        Span {
            source: sid,
            start_line: 1,
            start_col: 1,
            end_line: 1,
            end_col: 1,
            start_off: 0,
            end_off: 0,
        }
    }

    pub fn fill(&mut self, id: NodeId, span: Option<Span>) {
        let Some(span) = span else { return };
        let mut stack = vec![id];
        let mut seen = HashSet::new();
        while let Some(n) = stack.pop() {
            if !seen.insert(n) {
                continue;
            }
            if self.nodes[n as usize].span.is_none() {
                self.nodes[n as usize].span = Some(span);
            }
            self.children(n, &mut stack);
        }
    }

    pub fn inherit(&mut self, id: NodeId, orig: NodeId) -> NodeId {
        let span = self.nodes[orig as usize].span;
        self.fill(id, span);
        id
    }

    pub fn same_line(a: Option<Span>, b: Option<Span>) -> bool {
        match (a, b) {
            (Some(a), Some(b)) => a.source == b.source && a.start_line == b.start_line,
            _ => false,
        }
    }

    // syntax edges only: symbols, scopes, loop refs and analysis are not nodes
    pub fn children(&self, id: NodeId, out: &mut Vec<NodeId>) {
        match &self.nodes[id as usize].kind {
            Kind::Top { body } | Kind::Do { body } => out.push(*body),
            Kind::Block { stmts } => out.extend(stmts.iter().copied()),
            Kind::While { body, cond } => {
                out.push(*cond);
                out.push(*body);
            }
            Kind::Repeat { cond, body } => {
                out.push(*body);
                out.push(*cond);
            }
            Kind::Return { args } => out.extend(args.iter().copied()),
            Kind::ForIn { exprs, body, .. } => {
                out.extend(exprs.iter().copied());
                out.push(*body);
            }
            Kind::For {
                init,
                fin,
                inc,
                body,
                ..
            } => {
                out.push(*init);
                out.push(*fin);
                out.push(*inc);
                out.push(*body);
            }
            Kind::If {
                cond,
                body,
                elseifs,
                elsebody,
            } => {
                out.push(*cond);
                out.push(*body);
                for e in elseifs {
                    out.push(e.cond);
                    out.push(e.body);
                }
                if let Some(b) = elsebody {
                    out.push(*b);
                }
            }
            Kind::FuncDecl { args, body, .. } | Kind::FuncLit { args, body } => {
                out.extend(args.iter().copied());
                out.push(*body);
            }
            Kind::LocalFuncDecl { args, body, .. } => {
                out.extend(args.iter().copied());
                out.push(*body);
            }
            Kind::LocalDecl { exprs, .. } => out.extend(exprs.iter().copied()),
            Kind::Class {
                super_, members, ..
            } => {
                if let Some(s) = super_ {
                    out.push(*s);
                }
                out.extend(members.iter().copied());
            }
            Kind::ClassMethod { args, body, .. } => {
                out.extend(args.iter().copied());
                out.push(*body);
            }
            Kind::CallStmt { base, args }
            | Kind::Call { base, args }
            | Kind::PassSelfCall { base, args, .. }
            | Kind::PassSelfCallStmt { base, args, .. } => {
                out.push(*base);
                out.extend(args.iter().copied());
            }
            Kind::Assign { lhs, rhs } => {
                out.extend(lhs.iter().copied());
                out.extend(rhs.iter().copied());
            }
            Kind::Compound { lhs, rhs, .. } => {
                out.push(*lhs);
                out.push(*rhs);
            }
            Kind::AssignIndex { base, index, .. } | Kind::Index { base, index, .. } => {
                out.push(*base);
                out.push(*index);
            }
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
                out.push(*lhs);
                out.push(*rhs);
            }
            Kind::Not { rhs } | Kind::Negate { rhs } | Kind::Len { rhs } => out.push(*rhs),
            Kind::Table { entries } => out.extend(entries.iter().copied()),
            Kind::TableEntry { value } => out.push(*value),
            Kind::KeyedEntry { key, value } => {
                out.push(*key);
                out.push(*value);
            }
            Kind::IfElse {
                cond,
                true_v,
                elseifs,
                false_v,
            } => {
                out.push(*cond);
                out.push(*true_v);
                for e in elseifs {
                    out.push(e.cond);
                    out.push(e.value);
                }
                out.push(*false_v);
            }
            _ => {}
        }
    }

    pub fn collect(&self, id: NodeId) -> Vec<NodeId> {
        let mut out = Vec::new();
        let mut stack = vec![id];
        let mut seen = HashSet::new();
        while let Some(n) = stack.pop() {
            if !seen.insert(n) {
                continue;
            }
            out.push(n);
            self.children(n, &mut stack);
        }
        out
    }
}
