// WrapInFunction step
//
// Wraps the whole chunk into an anonymous function that is stored in a table
// under a fresh `newproxy()` userdata key, then invoked through that key:
//
//     local <key> = newproxy()
//     return ({[<key>] = function(...) <chunk> end})[<key>](...)
//
// Semantically identical to the classic Prometheus `return (function(...)
// <chunk> end)(...)` wrapper, but the function is no longer an inline callee:
// it lives in a one-entry table whose key is an opaque userdata, so a
// deobfuscator has to resolve the table lookup before it can see the entry
// point. `<key>` is a generated local and gets renamed with everything else.

use crate::ast::*;
use crate::pipeline::StepSpec;
use crate::steps::{Setting, Settings, Step, StepCtx};
use crate::Error;

pub struct WrapInFunction {
    iterations: i64,
}

impl WrapInFunction {
    pub fn new(spec: &StepSpec) -> Result<WrapInFunction, Error> {
        let d = [Setting::num("Iterations", 1.0).min(1.0)];
        let s = Settings::parse(spec, "Wrap in Function", &d)?;
        Ok(WrapInFunction {
            iterations: s.num("Iterations") as i64,
        })
    }
}

impl Step for WrapInFunction {
    fn name(&self) -> &'static str {
        "Wrap in Function"
    }

    fn apply(&mut self, ast: &mut Ast, _ctx: &mut StepCtx) -> Result<Option<Ast>, Error> {
        // Scripts that inspect or replace function environments keep their
        // original structure, but only while the tree is still the user's own
        // code: after Vmify/Cff the pcall/coroutine references we see belong to
        // the generated runtime, so wrapping there is safe and wanted.
        let already_compiled = ast.vm_runtime.is_some() || ast.dispatched;
        if !already_compiled
            && crate::steps::wrap_sensitive(ast)
            && crate::steps::ast_uses(ast, &[b"coroutine"])
        {
            if !ast.dispatched {
                crate::steps::flatten_dispatch(ast);
            }
            return Ok(None);
        }

        let span = ast.generated_span("WrapInFunction");
        for _ in 0..self.iterations {
            let body = match ast.node(ast.root).kind {
                Kind::Top { body } => body,
                _ => continue,
            };

            // local <key> = newproxy()
            let key = ast.fresh_sym();
            let ctor = ast.global("newproxy");
            let newproxy = ast.call(ctor, Vec::new());
            let decl = ast.add(Kind::LocalDecl {
                syms: vec![key],
                exprs: vec![newproxy],
                ids: Vec::new(),
            });

            // function(...) <body> end
            let va = ast.vararg();
            let lit = ast.add(Kind::FuncLit { args: vec![va], body });

            // {[<key>] = <function>}
            let entry_key = ast.var(key);
            let entry = ast.add(Kind::KeyedEntry {
                key: entry_key,
                value: lit,
            });
            let table = ast.add(Kind::Table {
                entries: vec![entry],
            });

            // ({[<key>] = ...})[<key>](...)
            let lookup_key = ast.var(key);
            let lookup = ast.index_bracket(table, lookup_key);
            let args = ast.vararg();
            let call = ast.call(lookup, vec![args]);

            // return ...
            let ret = ast.add(Kind::Return { args: vec![call] });

            let block = ast.block(vec![decl, ret]);
            ast.fill(block, Some(span));
            if let Kind::Top { body } = &mut ast.node_mut(ast.root).kind {
                *body = block;
            }
        }
        Ok(None)
    }
}
