// WrapInFunction step
//
// Wraps the whole chunk into a function that is stored in a table under a
// `newproxy()` userdata key, and invokes it through a little "environment"
// gadget:
//
//     local <k> = newproxy()
//     return ({[<k>] = function(...) <chunk> end,
//              a = function(<t>)
//                  return function(<e>)
//                      setfenv(<t>[<k>], setmetatable(<e>, {__index = _G}))
//                      return function(...) return <t>[<k>](...) end
//                  end
//              end}):a()({<globals the chunk uses>})(...)
//
// Reading the chain right to left: the table is asked for its `a` member
// (a method call, so the table passes itself in as `<t>`), that returns a
// function which installs the `{...}` environment table as the chunk's
// environment via `setfenv` and hands back the real invoker, which is finally
// called with the chunk's own `...`.
//
// `<k>`, `<t>` and `<e>` are generated locals and get renamed like everything
// else. `__index = _G` keeps the environment table from breaking the code that
// reaches for globals that are only known at run time (the VM resolves library
// names out of its bytecode data, so they never show up in the AST).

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

fn is_identifier(s: &str) -> bool {
    let b = s.as_bytes();
    if b.is_empty() {
        return false;
    }
    if !(b[0].is_ascii_alphabetic() || b[0] == b'_') {
        return false;
    }
    if !b.iter().all(|c| c.is_ascii_alphanumeric() || *c == b'_') {
        return false;
    }
    !matches!(
        s,
        "and" | "break" | "do" | "else" | "elseif" | "end" | "false" | "for" | "function"
            | "if" | "in" | "local" | "nil" | "not" | "or" | "repeat" | "return" | "then"
            | "true" | "until" | "while"
    )
}

/// Globals the chunk touches, in a stable order.
fn used_globals(ast: &Ast) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for n in ast.collect(ast.root) {
        let name = match &ast.node(n).kind {
            Kind::Global { name } => name,
            Kind::AssignGlobal { name } => name,
            _ => continue,
        };
        // internal bookkeeping globals are set by the generated code itself and
        // are resolved through `__index = _G` anyway
        if !is_identifier(name) || name.starts_with("__Prometheus0x5b") || name == "_ENV" {
            continue;
        }
        if !names.iter().any(|x| x == name) {
            names.push(name.clone());
        }
    }
    names.sort();
    names.truncate(128);
    names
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
            let globals = used_globals(ast);

            // local <k> = newproxy()
            let key = ast.fresh_sym();
            let ctor = ast.global("newproxy");
            let newproxy = ast.call(ctor, Vec::new());
            let decl = ast.add(Kind::LocalDecl {
                syms: vec![key],
                exprs: vec![newproxy],
                ids: Vec::new(),
            });

            // [<k>] = function(...) <chunk> end
            let va = ast.vararg();
            let code_fn = ast.add(Kind::FuncLit { args: vec![va], body });
            let code_entry_key = ast.var(key);
            let code_entry = ast.add(Kind::KeyedEntry {
                key: code_entry_key,
                value: code_fn,
            });

            let table_sym = ast.fresh_sym();
            let env_sym = ast.fresh_sym();
            // parameters are `Var` nodes of their symbol, not raw symbol ids
            let table_param = ast.var(table_sym);
            let env_param = ast.var(env_sym);

            // setfenv(<t>[<k>], setmetatable(<e>, {__index = _G}))
            let t_base = ast.var(table_sym);
            let t_key = ast.var(key);
            let target = ast.index_bracket(t_base, t_key);
            let env_var = ast.var(env_sym);
            let index_key = ast.str_expr("__index");
            let g = ast.global("_G");
            let meta_entry = ast.add(Kind::KeyedEntry {
                key: index_key,
                value: g,
            });
            let meta = ast.add(Kind::Table {
                entries: vec![meta_entry],
            });
            let setmetatable = ast.global("setmetatable");
            let env_with_meta = ast.call(setmetatable, vec![env_var, meta]);
            let setfenv = ast.global("setfenv");
            let set_call = ast.add(Kind::CallStmt {
                base: setfenv,
                args: vec![target, env_with_meta],
            });

            // return function(...) return <t>[<k>](...) end
            let va2 = ast.vararg();
            let t_base2 = ast.var(table_sym);
            let t_key2 = ast.var(key);
            let target2 = ast.index_bracket(t_base2, t_key2);
            let call_args = ast.vararg();
            let target_call = ast.call(target2, vec![call_args]);
            let inner_ret = ast.add(Kind::Return {
                args: vec![target_call],
            });
            let inner_body = ast.block(vec![inner_ret]);
            let invoker = ast.add(Kind::FuncLit {
                args: vec![va2],
                body: inner_body,
            });
            let mid_ret = ast.add(Kind::Return {
                args: vec![invoker],
            });
            let mid_body = ast.block(vec![set_call, mid_ret]);
            let mid_fn = ast.add(Kind::FuncLit {
                args: vec![env_param],
                body: mid_body,
            });
            let outer_ret = ast.add(Kind::Return {
                args: vec![mid_fn],
            });
            let outer_body = ast.block(vec![outer_ret]);
            let helper = ast.add(Kind::FuncLit {
                args: vec![table_param],
                body: outer_body,
            });
            let helper_key = ast.str_expr("a");
            let helper_entry = ast.add(Kind::KeyedEntry {
                key: helper_key,
                value: helper,
            });

            // ({[<k>] = ..., a = ...}):a()({<globals>})(...)
            let table = ast.add(Kind::Table {
                entries: vec![code_entry, helper_entry],
            });
            let method = ast.add(Kind::PassSelfCall {
                base: table,
                name: "a".to_string(),
                args: Vec::new(),
            });

            let mut env_entries = Vec::new();
            for name in &globals {
                let k = ast.str_expr(name);
                let v = ast.global(name);
                env_entries.push(ast.add(Kind::KeyedEntry { key: k, value: v }));
            }
            let env_table = ast.add(Kind::Table {
                entries: env_entries,
            });

            let bind_env = ast.call(method, vec![env_table]);
            let invoke_args = ast.vararg();
            let invoke = ast.call(bind_env, vec![invoke_args]);
            let ret = ast.add(Kind::Return { args: vec![invoke] });

            let block = ast.block(vec![decl, ret]);
            ast.fill(block, Some(span));
            if let Kind::Top { body } = &mut ast.node_mut(ast.root).kind {
                *body = block;
            }
        }
        Ok(None)
    }
}
