// share repeated string literals through a top level pool table

use std::collections::HashMap;

use crate::ast::{Ast, Kind, NodeId};
use crate::rng::Rng;
use crate::visit::{walk, Act, VData, Visitor};
use crate::Error;

struct Count {
    counts: HashMap<Vec<u8>, u32>,
    strings: Vec<Vec<u8>>,
}

impl Visitor for Count {
    fn pre(&mut self, ast: &mut Ast, id: NodeId, _d: &mut VData) -> Act {
        if let Kind::Str { value } = ast.kind(id) {
            let c = self.counts.entry(value.clone()).or_insert(0);
            *c += 1;
            if *c == 2 {
                self.strings.push(value.clone());
            }
        }
        Act::Continue
    }
}

struct Replace {
    indices: HashMap<Vec<u8>, usize>,
    pool: u32,
}

impl Visitor for Replace {
    fn post(&mut self, ast: &mut Ast, id: NodeId, _d: &mut VData) -> Option<Vec<NodeId>> {
        if let Kind::Str { value } = ast.kind(id) {
            if let Some(ix) = self.indices.get(value) {
                let base = ast.var(self.pool);
                let k = ast.int(*ix as i64);
                let idx = ast.index(base, k);
                let sp = ast.span(id);
                ast.node_mut(idx).span = sp;
                return Some(vec![idx]);
            }
        }
        None
    }
}

pub fn run(ast: &mut Ast, rng: &mut Rng) -> Result<(), Error> {
    let mut c = Count {
        counts: HashMap::new(),
        strings: Vec::new(),
    };
    walk(ast, &mut c);
    if c.strings.is_empty() {
        return Ok(());
    }
    let mut strings = c.strings;
    rng.shuffle(&mut strings);

    let pool = ast.fresh_sym();
    let span = ast.generated_span("Cff.StringPool");
    let mut indices = HashMap::new();
    let mut entries = Vec::new();
    for (i, value) in strings.iter().enumerate() {
        indices.insert(value.clone(), i + 1);
        let s = ast.string(value.clone());
        let e = ast.add(Kind::TableEntry { value: s });
        entries.push(e);
    }
    let mut rep = Replace { indices, pool };
    walk(ast, &mut rep);

    let tbl = ast.add(Kind::Table { entries });
    let decl = ast.add(Kind::LocalDecl {
        syms: vec![pool],
        exprs: vec![tbl],
        ids: Vec::new(),
    });
    ast.fill(decl, Some(span));
    let body = match ast.node(ast.root).kind {
        Kind::Top { body } => body,
        _ => return Err(Error::General("expected a top node".into())),
    };
    if let Kind::Block { stmts } = &mut ast.node_mut(body).kind {
        stmts.insert(0, decl);
    }
    Ok(())
}
