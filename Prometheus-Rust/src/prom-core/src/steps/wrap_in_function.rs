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
//              end}):a()({p = _G[<escaped name>], ...})(...)
//
// Reading the chain right to left: the table is asked for its `a` member
// (a method call, so the table passes itself in as `<t>`), that returns a
// function which installs the `{...}` environment table as the chunk's
// environment via `setfenv` and hands back the real invoker, which is finally
// called with the chunk's own `...`.
//
// Library globals the chunk only *reads* are rewritten to short 1-2 letter
// aliases, and the environment table maps those aliases back to `_G` lookups
// whose names are encoded as decimal escapes. The alias table never spells
// library names such as `print` or `string` in plain text. Globals the chunk
// *writes* (plain assignments, `function f() end`, `class X`) keep their own
// names and are left out of the table, so they keep behaving like ordinary
// globals inside the chunk.
//
// `__index = _G` remains the safety net for globals not present in the alias
// table, including names the VM resolves straight out of bytecode data. No
// `__newindex`: the environment table is the chunk's own global table, exactly
// like any other `setfenv` sandbox -- the compiled (Cff/VM) presets already
// write into it with `rawset` and would ignore a `__newindex` anyway, and
// Luau's `_G` is read-only so pointing `__newindex` at it would blow up there.
//
// `<k>`, `<t>` and `<e>` are generated locals and get renamed like everything
// else.

use crate::ast::*;
use crate::pipeline::StepSpec;
use crate::rng::Rng;
use crate::steps::{Setting, Settings, Step, StepCtx};
use crate::Error;
use std::collections::{HashMap, HashSet};

pub struct WrapInFunction {
    iterations: i64,
    short_names: bool,
}

impl WrapInFunction {
    pub fn new(spec: &StepSpec) -> Result<WrapInFunction, Error> {
        let d = [
            Setting::num("Iterations", 1.0).min(1.0),
            Setting::boolean("ShortLibraryNames", true),
        ];
        let s = Settings::parse(spec, "Wrap in Function", &d)?;
        Ok(WrapInFunction {
            iterations: s.num("Iterations") as i64,
            short_names: s.boolean("ShortLibraryNames"),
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

/// What the chunk does with its globals:
///
/// * `read`    -- globals it only reads: libraries. Candidates for aliasing.
/// * `written` -- globals it assigns (`x = 1`, `function f() end`, `class X`),
///                which must keep their name so they behave like real globals.
/// * `g_keys`  -- names it reaches the real global table with (`_G["x"]`).
struct Usage {
    read: Vec<String>,
    written: HashSet<String>,
    g_keys: HashSet<String>,
}

fn usage(ast: &Ast) -> Usage {
    let mut read: HashSet<String> = HashSet::new();
    let mut written: HashSet<String> = HashSet::new();
    let mut g_keys: HashSet<String> = HashSet::new();
    for n in ast.collect(ast.root) {
        match &ast.node(n).kind {
            Kind::Global { name } => {
                if is_identifier(name)
                    && !name.starts_with("__Prometheus0x5b")
                    && name != "_ENV"
                {
                    read.insert(name.clone());
                }
            }
            Kind::AssignGlobal { name } => {
                written.insert(name.clone());
            }
            Kind::FuncDecl {
                sym: None,
                name: Some(name),
                ..
            } => {
                written.insert(name.clone());
            }
            Kind::Class { name, .. } => {
                written.insert(name.clone());
            }
            Kind::Index { base, index, .. } => {
                if let (Kind::Global { name }, Kind::Str { value }) =
                    (&ast.node(*base).kind, &ast.node(*index).kind)
                {
                    if name == "_G" {
                        if let Ok(v) = std::str::from_utf8(value) {
                            g_keys.insert(v.to_string());
                        }
                    }
                }
            }
            _ => {}
        }
    }
    let mut read: Vec<String> = read
        .into_iter()
        .filter(|n| !written.contains(n) && !g_keys.contains(n))
        .collect();
    read.sort();
    read.truncate(128);
    Usage {
        read,
        written,
        g_keys,
    }
}

/// Every 1-2 letter name, one-letter first, in a seed-dependent order.
fn short_pool(rng: &mut Rng) -> Vec<String> {
    let mut chars: Vec<char> = ('a'..='z').chain('A'..='Z').collect();
    rng.shuffle(&mut chars);
    let mut out: Vec<String> = chars.iter().map(|c| c.to_string()).collect();
    let mut pairs: Vec<String> = Vec::new();
    for a in &chars {
        for b in &chars {
            pairs.push(format!("{}{}", a, b));
        }
    }
    rng.shuffle(&mut pairs);
    out.extend(pairs);
    out
}

/// Names that a generated alias must not take:
///
/// * any identifier already in the tree (locals are still
///   `__Prometheus0x5b_local_N` at this point, but template code does have
///   fixed names),
/// * every global the chunk reads, writes or reaches into `_G` with -- an alias
///   that shadows one of those would capture it,
/// * the wrapper's own `a` key.
fn reserved_names(ast: &Ast, u: &Usage) -> HashSet<String> {
    let mut avoid: HashSet<String> = HashSet::new();
    for s in ast.syms.iter() {
        avoid.insert(s.name.clone());
    }
    for n in ast.collect(ast.root) {
        if let Kind::Global { name } | Kind::AssignGlobal { name } = &ast.node(n).kind {
            avoid.insert(name.clone());
        }
    }
    avoid.extend(u.written.iter().cloned());
    avoid.extend(u.g_keys.iter().cloned());
    avoid.insert("a".to_string());
    avoid
}

/// Rewrites every global reference in `names` under `body` to a short alias and
/// returns `real name -> alias`.
fn shorten_globals(
    ast: &mut Ast,
    body: NodeId,
    names: &[String],
    avoid: &HashSet<String>,
    rng: &mut Rng,
) -> HashMap<String, String> {
    let mut map: HashMap<String, String> = HashMap::new();
    let pool = short_pool(rng);
    let mut next = 0usize;
    for name in names {
        let short = loop {
            match pool.get(next) {
                Some(s) => {
                    next += 1;
                    if is_identifier(s) && !avoid.contains(s) {
                        break s.clone();
                    }
                }
                None => break name.clone(),
            }
        };
        map.insert(name.clone(), short);
    }
    for n in ast.collect(body) {
        match &mut ast.node_mut(n).kind {
            Kind::Global { name } => {
                if let Some(short) = map.get(name.as_str()) {
                    *name = short.clone();
                }
            }
            _ => {}
        }
    }
    map
}

fn escaped_global_lookup(ast: &mut Ast, name: &str) -> NodeId {
    let key = ast.str_expr(name);
    ast.node_mut(key).force_decimal_escape = true;
    ast.node_mut(key).locked = true; // Keep later string transforms away from this lookup key.
    let global = ast.global("_G");
    ast.index_bracket(global, key)
}

impl Step for WrapInFunction {
    fn name(&self) -> &'static str {
        "Wrap in Function"
    }

    fn apply(&mut self, ast: &mut Ast, ctx: &mut StepCtx) -> Result<Option<Ast>, Error> {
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
                crate::steps::flatten_dispatch(ast, ctx.rng);
            }
            return Ok(None);
        }

        let span = ast.generated_span("WrapInFunction");
        let mut first = true;
        for _ in 0..self.iterations {
            let body = match ast.node(ast.root).kind {
                Kind::Top { body } => body,
                _ => continue,
            };
            let use_info = usage(ast);

            // Only the outermost wrap shortens: a second pass would find the
            // first pass' aliases and try to alias the aliases, which cannot be
            // resolved out of the real global table any more.
            let aliases = if first && self.short_names && !ast.env_wrapped {
                first = false;
                let avoid = reserved_names(ast, &use_info);
                shorten_globals(ast, body, &use_info.read, &avoid, ctx.rng)
            } else {
                first = false;
                HashMap::new()
            };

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

            // ({[<k>] = ..., a = ...}):a()({<alias> = _G[<escaped name>]})(...)
            let table = ast.add(Kind::Table {
                entries: vec![code_entry, helper_entry],
            });
            let method = ast.add(Kind::PassSelfCall {
                base: table,
                name: "a".to_string(),
                args: Vec::new(),
            });

            let mut env_entries = Vec::new();
            for name in &use_info.read {
                if let Some(alias) = aliases.get(name.as_str()) {
                    let k = ast.str_expr(alias);
                    let v = escaped_global_lookup(ast, name);
                    env_entries.push(ast.add(Kind::KeyedEntry { key: k, value: v }));
                }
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
            ast.env_wrapped = true;
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lex::LuaVersion;
    use crate::unparse::Unparser;

    #[test]
    fn library_global_lookup_emits_decimal_escaped_name() {
        let mut ast = Ast::new();
        let lookup = escaped_global_lookup(&mut ast, "print");
        let ret = ast.add(Kind::Return { args: vec![lookup] });
        let body = ast.block(vec![ret]);
        ast.top(body);

        let mut unparser = Unparser::new(LuaVersion::Lua51, false, false, false);
        let (source, _) = unparser.unparse(&mut ast, &mut Rng::new(1)).unwrap();
        assert!(source.contains("_G[\"\\112\\114\\105\\110\\116\"]"));
        assert!(!source.contains("_G[\"print\"]"));
    }

    #[test]
    fn wrapper_does_not_emit_plaintext_library_values() {
        let (mut ast, _) = crate::parse_str(b"print(\"ok\")", LuaVersion::Lua51).unwrap();
        let spec = StepSpec {
            name: "WrapInFunction".into(),
            settings: Vec::new(),
        };
        let mut step = WrapInFunction::new(&spec).unwrap();
        let cfg = crate::pipeline::Config::default();
        let mut rng = Rng::new(2);
        let mut ctx = StepCtx {
            cfg: &cfg,
            rng: &mut rng,
            added: Vec::new(),
        };
        step.apply(&mut ast, &mut ctx).unwrap();
        drop(ctx);

        let mut unparser = Unparser::new(LuaVersion::Lua51, false, false, false);
        let (source, _) = unparser.unparse(&mut ast, &mut rng).unwrap();
        assert!(source.contains("_G[\"\\112\\114\\105\\110\\116\"]"));
        assert!(!source.contains("print"));
    }
}
