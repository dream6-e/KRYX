// flatten a generated interpreter without virtualizing its large data initializer.

use std::collections::{HashMap, HashSet};

use crate::ast::{Ast, Kind, NodeId, ScopeId, SymId};
use crate::bind;
use crate::cff;
use crate::visit::{self, Act, VData, Visitor};
use crate::Error;

struct OwnedBlocks {
    owned: HashSet<ScopeId>,
}

impl Visitor for OwnedBlocks {
    fn pre(&mut self, ast: &mut Ast, id: NodeId, _d: &mut VData) -> Act {
        if matches!(ast.node(id).kind, Kind::Block { .. }) {
            if let Some(scope) = ast.node(id).scope {
                self.owned.insert(scope);
            }
        }
        Act::Continue
    }
}

struct Externals {
    owned: HashSet<ScopeId>,
    seen: HashSet<(ScopeId, u32)>,
    variables: Vec<SymId>,
    writes: bool,
}

impl Externals {
    fn external(&self, ast: &Ast, sym: SymId) -> bool {
        match ast.syms[sym as usize].scope {
            Some(scope) => !ast.scopes[scope as usize].is_global && !self.owned.contains(&scope),
            None => false,
        }
    }

    fn add(&mut self, ast: &Ast, sym: SymId) {
        let Some(scope) = ast.syms[sym as usize].scope else {
            return;
        };
        if ast.scopes[scope as usize].is_global || self.owned.contains(&scope) {
            return;
        }
        let id = ast.syms[sym as usize].id;
        if self.seen.insert((scope, id)) {
            self.variables.push(sym);
        }
    }
}

impl Visitor for Externals {
    fn pre(&mut self, ast: &mut Ast, id: NodeId, _d: &mut VData) -> Act {
        match ast.node(id).kind.clone() {
            Kind::Var { sym } => self.add(ast, sym),
            Kind::AssignVar { sym } => {
                if self.external(ast, sym) {
                    self.writes = true;
                }
                self.add(ast, sym);
            }
            Kind::FuncDecl {
                sym: Some(sym),
                indices,
                ..
            } if self.external(ast, sym) => {
                if indices.is_empty() {
                    self.writes = true;
                }
                self.add(ast, sym);
            }
            _ => {}
        }
        Act::Continue
    }
}

// rewrites in place so replacements survive statement-level expression lists
struct Replace {
    map: HashMap<SymId, SymId>,
}

impl Visitor for Replace {
    fn pre(&mut self, ast: &mut Ast, id: NodeId, _d: &mut VData) -> Act {
        match ast.node(id).kind.clone() {
            Kind::Var { sym } => {
                if let Some(parameter) = self.map.get(&sym).copied() {
                    let node = ast.node_mut(id);
                    node.kind = Kind::Var { sym: parameter };
                    node.is_const = false;
                }
            }
            Kind::FuncDecl { sym: Some(sym), .. } => {
                if let Some(parameter) = self.map.get(&sym).copied() {
                    if let Kind::FuncDecl { sym, .. } = &mut ast.node_mut(id).kind {
                        *sym = Some(parameter);
                    }
                }
            }
            _ => {}
        }
        Act::Continue
    }
}

pub fn run(ast: &mut Ast, rng: &mut crate::rng::Rng) -> Result<bool, Error> {
    bind::analyze(ast)?;
    let Some(runtime) = ast.vm_runtime else {
        return Ok(false);
    };
    let saved = ast.root;
    let ret = ast.add(Kind::Return {
        args: vec![runtime],
    });
    let body = ast.block(vec![ret]);
    let wrapper = ast.add(Kind::Top { body });
    ast.root = wrapper;

    let mut owned = OwnedBlocks {
        owned: HashSet::new(),
    };
    visit::walk(ast, &mut owned);
    let mut externals = Externals {
        owned: owned.owned,
        seen: HashSet::new(),
        variables: Vec::new(),
        writes: false,
    };
    visit::walk(ast, &mut externals);
    let variables = externals.variables;
    let writes = externals.writes;
    ast.root = saved;
    if writes {
        return Ok(false);
    }
    // fresh parameter bindings for standalone captures; forwarding reads below
    // still point to the actual outer symbols without textual rebinding
    let mut parameters: Vec<SymId> = Vec::new();
    let mut map: HashMap<SymId, SymId> = HashMap::new();
    let mut forwarded: Vec<NodeId> = Vec::new();
    for (i, symbol) in variables.iter().enumerate() {
        let parameter = ast.sym(format!("runtime_capture_{}", i + 1));
        parameters.push(parameter);
        map.insert(*symbol, parameter);
        forwarded.push(ast.var(*symbol));
    }
    forwarded.push(ast.vararg());

    ast.root = wrapper;
    let mut replace = Replace { map };
    visit::walk(ast, &mut replace);
    ast.root = saved;

    let mut statements: Vec<NodeId> = Vec::new();
    let mut arguments = vec![ast.vararg()];
    if !parameters.is_empty() {
        let count = parameters.len();
        let values = ast.vararg();
        statements.push(ast.add(Kind::LocalDecl {
            syms: parameters,
            exprs: vec![values],
            ids: Vec::new(),
        }));
        let select = ast.global("select");
        let first = ast.num(count as f64 + 1.0);
        let values = ast.vararg();
        arguments = vec![ast.add(Kind::Call {
            base: select,
            args: vec![first, values],
        })];
    }
    let invocation = ast.add(Kind::Call {
        base: runtime,
        args: arguments,
    });
    statements.push(ast.add(Kind::Return {
        args: vec![invocation],
    }));
    let body = ast.block(statements);
    let standalone = ast.add(Kind::Top { body });
    let flattened = cff::compile(ast, standalone, &cff::Opts::default(), rng)?;
    let flat_body = match &ast.node(flattened).kind {
        Kind::Top { body } => *body,
        _ => return Err(Error::General("vm: cff did not return a top node".into())),
    };
    let inner_varg = ast.vararg();
    let inner_fn = ast.add(Kind::FuncLit {
        args: vec![inner_varg],
        body: flat_body,
    });
    let inner_call = ast.add(Kind::Call {
        base: inner_fn,
        args: forwarded,
    });
    let ret = ast.add(Kind::Return {
        args: vec![inner_call],
    });
    let body = ast.block(vec![ret]);
    let outer_varg = ast.vararg();
    let replacement = ast.add(Kind::FuncLit {
        args: vec![outer_varg],
        body,
    });
    let kind = ast.node(replacement).kind.clone();
    ast.node_mut(runtime).kind = kind;
    ast.vm_runtime = Some(runtime);
    ast.root = saved;
    bind::analyze(ast)?;
    Ok(true)
}
