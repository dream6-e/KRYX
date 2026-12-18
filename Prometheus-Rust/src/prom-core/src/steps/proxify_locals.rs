// Proxify Locals step

use std::collections::{HashMap, HashSet};

use crate::ast::*;
use crate::names::NameGen;
use crate::pipeline::StepSpec;
use crate::random;
use crate::rng::Rng;
use crate::steps::{Setting, Settings, Step, StepCtx};
use crate::visit::{walk, Act, VData, Visitor};
use crate::Error;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Op {
    Add,
    Sub,
    Index,
    Mul,
    Div,
    Pow,
    Concat,
}

impl Op {
    fn key(self) -> &'static str {
        match self {
            Op::Add => "__add",
            Op::Sub => "__sub",
            Op::Index => "__index",
            Op::Mul => "__mul",
            Op::Div => "__div",
            Op::Pow => "__pow",
            Op::Concat => "__concat",
        }
    }
}

const OPS: [Op; 7] = [
    Op::Add,
    Op::Sub,
    Op::Index,
    Op::Mul,
    Op::Div,
    Op::Pow,
    Op::Concat,
];

fn op_expr(ast: &mut Ast, op: Op, a: NodeId, b: NodeId) -> NodeId {
    match op {
        Op::Add => ast.add(Kind::Add { lhs: a, rhs: b }),
        Op::Sub => ast.add(Kind::Sub { lhs: a, rhs: b }),
        Op::Index => ast.add(Kind::Index {
            base: a,
            index: b,
            dot: true,
        }),
        Op::Mul => ast.add(Kind::Mul { lhs: a, rhs: b }),
        Op::Div => ast.add(Kind::Div { lhs: a, rhs: b }),
        Op::Pow => ast.add(Kind::Pow { lhs: a, rhs: b }),
        Op::Concat => ast.add(Kind::Concat { lhs: a, rhs: b }),
    }
}

#[derive(Clone)]
struct Info {
    set: Op,
    get: Op,
    value: String,
}

pub struct ProxifyLocals {
    literal_type: String,
}

impl ProxifyLocals {
    pub fn new(spec: &StepSpec) -> Result<ProxifyLocals, Error> {
        let d = [Setting::enumeration(
            "LiteralType",
            "string",
            &["dictionary", "number", "string", "any"],
        )];
        let s = Settings::parse(spec, "Proxify Locals", &d)?;
        Ok(ProxifyLocals {
            literal_type: s.string("LiteralType").to_string(),
        })
    }
}

struct Fix<'a> {
    infos: HashMap<SymId, Option<Info>>,
    skipped: HashSet<NodeId>,
    ignored: HashSet<NodeId>,
    set_mt: SymId,
    empty_fn: SymId,
    span: Span,
    rng: &'a mut Rng,
    gen: &'a NameGen,
    literal_type: &'a str,
}

fn pick_ops(rng: &mut Rng) -> (Op, Op) {
    // `Index` reads through __index and cannot store, so a write rewritten as
    // an index expression would be dropped.
    let mut setters: Vec<Op> = OPS.iter().copied().filter(|o| *o != Op::Index).collect();
    let set = setters.remove(rng.below(setters.len()));
    let mut pool: Vec<Op> = OPS.iter().copied().filter(|o| *o != set).collect();
    let get = pool.remove(rng.below(pool.len()));
    (set, get)
}

impl Fix<'_> {
    fn new_info(&mut self) -> Info {
        let (set, get) = pick_ops(self.rng);
        let n = self.rng.range(1, 4096) as usize;
        Info {
            set,
            get,
            value: self.gen.generate(n),
        }
    }

    fn info(&mut self, sym: Option<SymId>) -> Option<Info> {
        let sym = sym?;
        if let Some(v) = self.infos.get(&sym) {
            return v.clone();
        }
        let info = self.new_info();
        self.infos.insert(sym, Some(info.clone()));
        Some(info)
    }

    fn disable(&mut self, sym: SymId) {
        self.infos.insert(sym, None);
    }

    fn create_assignment(&mut self, ast: &mut Ast, info: &Info, expr: NodeId) -> NodeId {
        let set_self = ast.fresh_sym();
        let set_arg = ast.fresh_sym();
        let base = ast.var(set_self);
        let key = ast.str_expr(&info.value);
        let target = ast.add(Kind::AssignIndex {
            base,
            index: key,
            dot: true,
        });
        let arg = ast.var(set_arg);
        let assign = ast.add(Kind::Assign {
            lhs: vec![target],
            rhs: vec![arg],
        });
        let set_body = ast.block(vec![assign]);
        let set_args = vec![ast.var(set_self), ast.var(set_arg)];
        let set_fn = ast.add(Kind::FuncLit {
            args: set_args,
            body: set_body,
        });

        let get_self = ast.fresh_sym();
        let get_arg = ast.fresh_sym();
        let self_var = ast.var(get_self);
        let value = if info.get == Op::Index || info.set == Op::Index {
            let rawget = ast.global("rawget");
            let k = ast.str_expr(&info.value);
            ast.call(rawget, vec![self_var, k])
        } else {
            let k = ast.str_expr(&info.value);
            ast.index(self_var, k)
        };
        let ret = ast.add(Kind::Return { args: vec![value] });
        let get_body = ast.block(vec![ret]);
        let get_args = vec![ast.var(get_self), ast.var(get_arg)];
        let get_fn = ast.add(Kind::FuncLit {
            args: get_args,
            body: get_body,
        });

        let set_key = ast.str_expr(info.set.key());
        let set_entry = ast.add(Kind::KeyedEntry {
            key: set_key,
            value: set_fn,
        });
        let get_key = ast.str_expr(info.get.key());
        let get_entry = ast.add(Kind::KeyedEntry {
            key: get_key,
            value: get_fn,
        });
        let meta = ast.add(Kind::Table {
            entries: vec![set_entry, get_entry],
        });

        let vkey = ast.str_expr(&info.value);
        let ventry = ast.add(Kind::KeyedEntry {
            key: vkey,
            value: expr,
        });
        let tb = ast.add(Kind::Table {
            entries: vec![ventry],
        });
        let base = ast.var(self.set_mt);
        let call = ast.call(base, vec![tb, meta]);
        let sp = ast.span(expr);
        ast.node_mut(call).span = sp;
        ast.fill(call, Some(self.span));
        call
    }

    fn literal(&mut self, ast: &mut Ast) -> NodeId {
        match self.literal_type {
            "dictionary" => random::random_string_node(ast, self.rng, None),
            "number" => random::random_literal_number(ast, self.rng),
            "string" => {
                let n = self.rng.range(1, 4096) as usize;
                ast.string(self.gen.generate(n).into_bytes())
            }
            _ => random::random_literal_any(ast, self.rng, self.gen),
        }
    }

    fn split_block(&mut self, ast: &mut Ast, id: NodeId) {
        let stmts = match &mut ast.node_mut(id).kind {
            Kind::Block { stmts } => std::mem::take(stmts),
            _ => return,
        };
        let mut out = Vec::with_capacity(stmts.len());
        for stmt in stmts {
            let split = match ast.node(stmt).kind.clone() {
                Kind::LocalFuncDecl { sym, args, body } => {
                    self.info(Some(sym)).map(|info| (sym, args, body, info))
                }
                _ => None,
            };
            let Some((sym, args, body, info)) = split else {
                out.push(stmt);
                continue;
            };
            let sp = ast.span(stmt);
            let decl = ast.add(Kind::LocalDecl {
                syms: vec![sym],
                exprs: Vec::new(),
                ids: Vec::new(),
            });
            ast.node_mut(decl).span = sp;
            ast.fill(decl, Some(self.span));
            self.skipped.insert(decl);

            let lit = ast.add(Kind::FuncLit { args, body });
            ast.node_mut(lit).span = sp;
            ast.fill(lit, Some(self.span));

            let target = ast.add(Kind::AssignVar { sym });
            self.ignored.insert(target);
            let expr = self.create_assignment(ast, &info, lit);
            let assign = ast.add(Kind::Assign {
                lhs: vec![target],
                rhs: vec![expr],
            });
            ast.node_mut(assign).span = sp;
            ast.fill(assign, Some(self.span));
            self.skipped.insert(assign);

            out.push(decl);
            out.push(assign);
        }
        if let Kind::Block { stmts } = &mut ast.node_mut(id).kind {
            *stmts = out;
        }
    }
}

impl Visitor for Fix<'_> {
    fn pre(&mut self, ast: &mut Ast, id: NodeId, _d: &mut VData) -> Act {
        if let Kind::Block { .. } = ast.node(id).kind {
            self.split_block(ast, id);
        }
        match ast.node(id).kind.clone() {
            Kind::For { sym, .. } => self.disable(sym),
            Kind::ForIn { syms, .. } => {
                for s in syms {
                    self.disable(s);
                }
            }
            Kind::FuncDecl { args, .. }
            | Kind::LocalFuncDecl { args, .. }
            | Kind::FuncLit { args, .. } => {
                for a in args {
                    if let Kind::Var { sym } = ast.node(a).kind {
                        self.disable(sym);
                    }
                }
            }
            Kind::Assign { lhs, rhs } if lhs.len() == 1 => {
                let Kind::AssignVar { sym } = ast.node(lhs[0]).kind else {
                    return Act::Continue;
                };
                if self.skipped.contains(&id) {
                    return Act::Continue;
                }
                let Some(info) = self.info(Some(sym)) else {
                    return Act::Continue;
                };
                let reference = ast.var(sym);
                self.ignored.insert(reference);
                let mut args = rhs.clone();
                let first = args.first().copied().unwrap_or_else(|| ast.nil());
                let new_arg = op_expr(ast, info.set, reference, first);
                if args.is_empty() {
                    args.push(new_arg);
                } else {
                    args[0] = new_arg;
                }
                let base = ast.var(self.empty_fn);
                let call = ast.call_stmt(base, args);
                let sp = ast.span(id);
                ast.node_mut(call).span = sp;
                ast.fill(call, Some(self.span));
                return Act::Replace(call);
            }
            _ => {}
        }
        Act::Continue
    }

    fn post(&mut self, ast: &mut Ast, id: NodeId, _d: &mut VData) -> Option<Vec<NodeId>> {
        match ast.node(id).kind.clone() {
            Kind::LocalDecl { syms, exprs, ids } if !self.skipped.contains(&id) => {
                let mut new_exprs = Vec::with_capacity(syms.len());
                for (i, sym) in syms.iter().enumerate() {
                    let e = exprs.get(i).copied().unwrap_or_else(|| ast.nil());
                    if let Some(info) = self.info(Some(*sym)) {
                        new_exprs.push(self.create_assignment(ast, &info, e));
                    } else {
                        new_exprs.push(e);
                    }
                }
                ast.node_mut(id).kind = Kind::LocalDecl {
                    syms,
                    exprs: new_exprs,
                    ids,
                };
            }
            Kind::Var { sym } if !self.ignored.contains(&id) => {
                if let Some(info) = self.info(Some(sym)) {
                    let sp = ast.span(id);
                    let inner = ast.var(sym);
                    ast.node_mut(inner).span = sp;
                    let lit = self.literal(ast);
                    let new = op_expr(ast, info.get, inner, lit);
                    ast.node_mut(new).span = sp;
                    ast.fill(new, Some(self.span));
                    let kind = ast.node(new).kind.clone();
                    ast.node_mut(id).kind = kind;
                }
            }
            Kind::AssignVar { sym } if !self.ignored.contains(&id) => {
                if let Some(info) = self.info(Some(sym)) {
                    let sp = ast.span(id);
                    let inner = ast.add(Kind::AssignVar { sym });
                    ast.node_mut(inner).span = sp;
                    let key = ast.str_expr(&info.value);
                    let new = ast.add(Kind::AssignIndex {
                        base: inner,
                        index: key,
                        dot: true,
                    });
                    ast.node_mut(new).span = sp;
                    ast.fill(new, Some(self.span));
                    let kind = ast.node(new).kind.clone();
                    ast.node_mut(id).kind = kind;
                }
            }
            Kind::FuncDecl {
                sym: Some(sym),
                name,
                mut indices,
                args,
                body,
            } => {
                if let Some(info) = self.info(Some(sym)) {
                    indices.insert(0, info.value);
                    ast.node_mut(id).kind = Kind::FuncDecl {
                        sym: Some(sym),
                        name,
                        indices,
                        args,
                        body,
                    };
                }
            }
            _ => {}
        }
        None
    }
}

impl Step for ProxifyLocals {
    fn name(&self) -> &'static str {
        "ProxifyLocals"
    }

    fn apply(&mut self, ast: &mut Ast, ctx: &mut StepCtx) -> Result<Option<Ast>, Error> {
        let span = ast.generated_span("ProxifyLocals");
        let gen = NameGen::new(ctx.cfg.name_generator);
        let set_mt = ast.fresh_sym();
        let empty_fn = ast.fresh_sym();

        let empty_body = ast.block(Vec::new());
        let empty_lit = ast.add(Kind::FuncLit {
            args: Vec::new(),
            body: empty_body,
        });
        let empty_decl = ast.add(Kind::LocalDecl {
            syms: vec![empty_fn],
            exprs: vec![empty_lit],
            ids: Vec::new(),
        });
        ast.fill(empty_decl, Some(span));

        let root_body = match ast.node(ast.root).kind {
            Kind::Top { body } => body,
            _ => return Ok(None),
        };
        if let Kind::Block { stmts } = &mut ast.node_mut(root_body).kind {
            stmts.insert(0, empty_decl);
        }

        let mut infos: HashMap<SymId, Option<Info>> = HashMap::new();
        infos.insert(set_mt, None);
        infos.insert(empty_fn, None);
        let mut fix = Fix {
            infos,
            skipped: {
                let mut s = HashSet::new();
                s.insert(empty_decl);
                s
            },
            ignored: HashSet::new(),
            set_mt,
            empty_fn,
            span,
            rng: ctx.rng,
            gen: &gen,
            literal_type: &self.literal_type,
        };
        walk(ast, &mut fix);

        let base = ast.global("setmetatable");
        let decl = ast.add(Kind::LocalDecl {
            syms: vec![set_mt],
            exprs: vec![base],
            ids: Vec::new(),
        });
        ast.fill(decl, Some(span));
        let root_body = match ast.node(ast.root).kind {
            Kind::Top { body } => body,
            _ => return Ok(None),
        };
        if let Kind::Block { stmts } = &mut ast.node_mut(root_body).kind {
            stmts.insert(0, decl);
        }
        Ok(None)
    }
}
