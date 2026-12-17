// cache interpreter literals at startup so protected decoders stay off its hot path.

use std::collections::HashMap;

use crate::ast::{Ast, Kind, NodeId, SymId};
use crate::visit::{self, VData, Visitor};

struct Hoist {
    ids: HashMap<Vec<u8>, usize>,
    vars: Vec<SymId>,
    values: Vec<Vec<u8>>,
    data: Option<SymId>,
    cache: Option<SymId>,
}

impl Hoist {
    fn new() -> Hoist {
        Hoist {
            ids: HashMap::new(),
            vars: Vec::new(),
            values: Vec::new(),
            data: None,
            cache: None,
        }
    }
}

impl Visitor for Hoist {
    fn post(&mut self, ast: &mut Ast, id: NodeId, _d: &mut VData) -> Option<Vec<NodeId>> {
        let value = match &ast.node(id).kind {
            Kind::Str { value } => value.clone(),
            _ => return None,
        };
        if self.data.is_none() {
            self.data = Some(ast.sym("_vm_string_data"));
            self.cache = Some(ast.sym("_vm_string_cache"));
        }
        let index = match self.ids.get(&value).copied() {
            Some(i) => i,
            None => {
                let i = self.values.len() + 1;
                let sym = ast.sym(format!("_vm_string_value_{}", i));
                self.ids.insert(value.clone(), i);
                self.vars.push(sym);
                self.values.push(value);
                i
            }
        };
        let sym = self.vars[index - 1];
        let node = ast.node_mut(id);
        node.kind = Kind::Var { sym };
        node.is_const = false;
        None
    }
}

pub fn run(ast: &mut Ast) {
    let Some(runtime) = ast.vm_runtime else {
        return;
    };
    let saved = ast.root;
    let ret = ast.add(Kind::Return {
        args: vec![runtime],
    });
    let body = ast.block(vec![ret]);
    let wrapper = ast.add(Kind::Top { body });
    ast.root = wrapper;
    let mut hoist = Hoist::new();
    visit::walk(ast, &mut hoist);
    ast.root = saved;
    let (Some(data), Some(cache)) = (hoist.data, hoist.cache) else {
        return;
    };

    let mut entries = Vec::new();
    for value in &hoist.values {
        let string = ast.string(value.clone());
        entries.push(ast.add(Kind::TableEntry { value: string }));
    }
    let table = ast.add(Kind::Table { entries });
    let data_decl = ast.add(Kind::LocalDecl {
        syms: vec![data],
        exprs: vec![table],
        ids: Vec::new(),
    });

    let runtime_body = match &ast.node(runtime).kind {
        Kind::FuncLit { body, .. } => *body,
        Kind::FuncDecl { body, .. } => *body,
        Kind::LocalFuncDecl { body, .. } => *body,
        _ => return,
    };
    let data_var = ast.var(data);
    let cache_decl = ast.add(Kind::LocalDecl {
        syms: vec![cache],
        exprs: vec![data_var],
        ids: Vec::new(),
    });
    let mut values = Vec::new();
    for i in 1..=hoist.vars.len() {
        let cache_var = ast.var(cache);
        let index = ast.num(i as f64);
        values.push(ast.index(cache_var, index));
    }
    let vars_decl = ast.add(Kind::LocalDecl {
        syms: hoist.vars.clone(),
        exprs: values,
        ids: Vec::new(),
    });

    if let Kind::Block { stmts } = &mut ast.node_mut(runtime_body).kind {
        stmts.insert(0, cache_decl);
        stmts.insert(1, vars_decl);
    }
    let top_body = match &ast.node(ast.root).kind {
        Kind::Top { body } => *body,
        _ => return,
    };
    if let Kind::Block { stmts } = &mut ast.node_mut(top_body).kind {
        stmts.insert(0, data_decl);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lex::LuaVersion;
    use crate::rng::Rng;

    #[test]
    fn hoists_every_runtime_literal() {
        let (mut ast, _) =
            crate::parse_str(b"local a = 'x'\nreturn a .. 'y'", LuaVersion::Lua51).unwrap();
        let proto = crate::vm::compile(&mut ast).unwrap();
        let mut rng = Rng::new(5);
        crate::vm::emit_ast(&mut ast, proto, &mut rng, crate::lex::LuaVersion::Lua51).unwrap();
        crate::vm::hoist_strings(&mut ast);
        let runtime = ast.vm_runtime.expect("runtime");
        let nodes = ast.collect(runtime);
        let mut dot_keys = std::collections::HashSet::new();
        for node in &nodes {
            if let Kind::Index {
                index, dot: true, ..
            }
            | Kind::AssignIndex {
                index, dot: true, ..
            } = ast.node(*node).kind
            {
                dot_keys.insert(index);
            }
        }
        for node in nodes {
            assert!(
                dot_keys.contains(&node) || !matches!(ast.node(node).kind, Kind::Str { .. }),
                "runtime literal left in place"
            );
        }
        let body = match &ast.node(ast.root).kind {
            Kind::Top { body } => *body,
            _ => panic!("no top"),
        };
        let first = match &ast.node(body).kind {
            Kind::Block { stmts } => stmts[0],
            _ => panic!("no block"),
        };
        assert!(matches!(ast.node(first).kind, Kind::LocalDecl { .. }));
    }
}
