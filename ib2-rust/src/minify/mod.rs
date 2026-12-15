//! Source compression ("minification") for Lua 5.1, in pure Rust.
//!
//! Three things shrink a file, and they are applied in this order:
//!
//! 1. **dead code** — a `local` whose name is never read, and a global
//!    `function foo()` that the file never calls, are deleted together with
//!    their initialiser. The initialiser has to be provably side-effect free
//!    (a literal, a table of literals, a function body) or it is kept.
//! 2. **renaming** — every name that binds to a local gets a 1–2 character
//!    alphabetic name, so a file made of `counter`/`accumulator`/`value`
//!    becomes `a`/`b`/`c`. Globals keep their names (see `scope.rs`), and
//!    renaming happens after deletion, so short names go to survivors.
//! 3. **layout** — comments vanish, every optional space and the statement
//!    separator `;` (optional in Lua 5.1) are dropped, and the result is a
//!    single line.
//!
//! The one place where layout is *not* free is the seam where a deleted
//! statement used to sit: `f()` followed by `(g)()` is two statements, but
//! `f()(g)()` is one call chain. A `;` is inserted there (`barrier`), which is
//! exactly what the separator is for.
//!
//! ## The register-file problem
//!
//! Deleting `local unused = 1` from the text is not enough to delete its
//! register: Lua 5.1 allocates one slot per declared local, so every later
//! local shifts down and every surviving `A` operand changes. `Minifier::chunk`
//! handles that by recompiling the edited source and grafting the original
//! `max_stack` back on before dropping the dead stores (`dead.rs`), so the
//! instructions that survive are bit-identical to the original ones.

pub mod dead;
pub mod lexer;
pub mod printer;
pub mod scope;

use std::collections::{HashMap, HashSet};

use crate::chunk::{self, Proto};
use crate::minify::lexer::{lex, Kind, Token};
use crate::minify::scope::{name_pool, shuffled_name_pool as name_pool_shuffled, Binder};

#[derive(Debug, Clone)]
pub struct Options {
    /// Start the pool at `A` instead of `a`.
    pub upper: bool,
    /// Add `;` between every statement (Lua 5.1 does not need it).
    pub semicolons: bool,
    /// Remove unused locals and uncalled global functions.
    pub dead_code: bool,
    /// Rename locals to 1–2 character names.
    pub rename: bool,
    /// Draw the new names from a *shuffled* pool instead of `a, b, c …`.
    ///
    /// Sequential names are the loudest generated-code tell there is: the VM
    /// dispatcher ends up as `ea eb ec ed ek ej eg …`, so neighbouring
    /// identifiers differ by one letter and the whole file reads like a
    /// counter. With this on, name 1 is `zs`, name 2 is `q`, name 3 is `bw` —
    /// no order, no arithmetic on characters, nothing to cluster.
    ///
    /// Off in `minify`'s own default so its output stays byte-stable; the
    /// obfuscator turns it on and seeds it from `--seed`.
    pub shuffle_names: bool,
    /// Seed for [`Options::shuffle_names`]. Only read when that is on.
    pub name_seed: i32,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            upper: false,
            semicolons: false,
            dead_code: true,
            rename: true,
            shuffle_names: false,
            name_seed: 0,
        }
    }
}

impl Options {
    pub fn all() -> Self {
        Options {
            semicolons: true,
            ..Options::default()
        }
    }

    /// Every option off: comments and whitespace only. Useful to bisect a
    /// disagreement between two `luac` builds.
    pub fn layout_only() -> Self {
        Options {
            dead_code: false,
            rename: false,
            ..Options::default()
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct Stats {
    pub bytes_in: usize,
    pub bytes_out: usize,
    pub tokens: usize,
    /// One, or zero for an empty file.
    pub lines: usize,
    /// Longest physical line, in bytes.
    pub longest_line: usize,
    pub locals: usize,
    pub dropped_locals: usize,
    pub dropped_functions: usize,
    pub dropped_stores: usize,
    pub pool_len: usize,
    /// Symbols the pool was too small for; those kept their original name.
    pub overflow: usize,
}

pub struct Output {
    pub text: String,
    pub stats: Stats,
}

pub struct Minifier<'a> {
    src: &'a str,
    opts: &'a Options,
    binder: Binder,
    drops: Vec<bool>,
    /// A statement was removed in this byte range, so statements on both sides
    /// may need an explicit `;` to stay separate.
    barrier: Vec<bool>,
    stats: Stats,
}

impl<'a> Minifier<'a> {
    pub fn new(src: &'a str, opts: &'a Options) -> Result<Self, String> {
        let lexed = lex(src, &|_| true);
        if let Some(at) = lexed.unterminated_long_bracket {
            return Err(format!("unterminated long bracket at byte {at}"));
        }
        let mut binder = Binder::new(lexed.tokens, lexed.names);
        binder.run();
        let m = Minifier {
            src,
            opts,
            binder,
            drops: vec![false; src.len()],
            barrier: vec![false; src.len()],
            stats: Stats::default(),
        };
        Ok(m)
    }

    fn drop_span(&mut self, from: usize, to: usize) {
        for b in from..to.min(self.drops.len()) {
            self.drops[b] = true;
        }
    }

    /// Statement-level deletions. Returns the number of statements removed.
    fn remove_dead_code(&mut self) {
        if !self.opts.dead_code {
            return;
        }

        let mut remove: Vec<(usize, usize)> = Vec::new();
        let mut dropped_locals = 0usize;

        for d in &self.binder.decls {
            let unused = d.names.iter().all(|n| {
                self.binder.reads.get(&n.sym).copied().unwrap_or(0) == 0
                    && self
                        .binder
                        .writes_after_decl
                        .get(&n.sym)
                        .copied()
                        .unwrap_or(0)
                        == 0
            });
            if !unused {
                continue;
            }
            // Every initialiser must be free of calls and arithmetic, or the
            // deletion could drop an effect (or change an error).
            if !d.parts.iter().all(|p| p.pure) {
                continue;
            }
            remove.push((d.start, d.end));
            dropped_locals += d.names.len();
        }

        let mut dropped_functions = 0usize;
        for g in &self.binder.global_defs {
            if self.binder.global_reads.get(&g.sym).copied().unwrap_or(0) != 0 {
                continue;
            }
            // A global function is reachable by name from outside the file;
            // only remove it when the name is not passed around dynamically.
            let name = self.binder.sym_name(g.sym).to_string();
            if self.src.contains(&format!("_G.{name}"))
                || self.src.contains(&format!("_G[\"{name}\"]"))
                || self.src.contains(&format!("_G['{name}']"))
            {
                continue;
            }
            remove.push((g.start, g.end));
            dropped_functions += 1;
        }

        for (from, to) in &remove {
            // token indices, converted here so an empty span cannot eat the
            // whole file
            let toks = self.binder.tokens();
            let (from, to) = match (toks.get(*from), toks.get(to - 1)) {
                (Some(a), Some(b)) => (a.start, b.end),
                _ => continue,
            };
            self.drop_span(from, to);
            for b in from..to {
                if b < self.barrier.len() {
                    self.barrier[b] = true;
                }
            }
        }
        self.stats.dropped_locals += dropped_locals;
        self.stats.dropped_functions += dropped_functions;
    }

    fn rename(&mut self) {
        if !self.opts.rename {
            return;
        }
        let taken: HashSet<String> = self.binder.globals().into_iter().collect();
        let pool = if self.opts.shuffle_names {
            // Same pool, different order inside each length class: shuffling is
            // a bijection, so this can never introduce a collision the ordered
            // pool did not have, and it costs no bytes.
            name_pool_shuffled(&taken, self.opts.upper, self.opts.name_seed)
        } else {
            name_pool(&taken, self.opts.upper)
        };
        self.stats.pool_len = pool.len();
        let mut assigned: HashMap<u32, usize> = HashMap::new();
        let mut next = 0usize;
        for i in 0..self.binder.tokens().len() {
            let binding = match self.binder.token_binding.get(i).copied().flatten() {
                Some(b) => b,
                None => continue,
            };
            if self.drops[self.binder.tokens()[i].start] {
                continue;
            }
            if !self.binder.bindings[binding as usize].rename {
                continue;
            }
            let slot = *assigned.entry(binding).or_insert_with(|| {
                let n = next;
                next += 1;
                n
            });
            if slot < pool.len() {
                self.binder.tokens_mut()[i].rename = Some(pool[slot].clone());
            } else {
                self.stats.overflow += 1;
            }
        }
        self.stats.locals = assigned.len();
    }

    /// Tokens still alive after the deletions, in order, plus the `;` barriers
    /// the printer has to insert.
    fn rendered_tokens(&self) -> (Vec<Token>, Vec<bool>) {
        let mut out: Vec<Token> = Vec::with_capacity(self.binder.tokens().len());
        let mut semi: Vec<bool> = Vec::with_capacity(self.binder.tokens().len());
        for t in self.binder.tokens() {
            if t.kind == Kind::Eof {
                break;
            }
            if self.drops.get(t.start).copied().unwrap_or(false) {
                continue;
            }
            let mut barrier = false;
            if let Some(prev) = out.last() {
                barrier = self.needs_barrier(prev, t)
                    || (self.opts.semicolons && ends_statement(prev) && starts_statement(t));
            }
            out.push(t.clone());
            semi.push(barrier);
        }
        (out, semi)
    }

    /// Did a deleted statement sit between `prev` and `next`, and would the two
    /// now fuse into a single expression (`f() (g)()`)?
    fn needs_barrier(&self, prev: &Token, next: &Token) -> bool {
        if next.kind != Kind::Op || next.sym != "(" {
            return false;
        }
        let from = prev.end.min(self.barrier.len());
        let to = next.start.min(self.barrier.len());
        if from >= to {
            return false;
        }
        // Does the previous token end a statement (a name, a call close, an
        // index close, a table close, a literal)?
        let ends_stmt = matches!(prev.kind, Kind::Name | Kind::Num | Kind::Str)
            || (prev.kind == Kind::Op && matches!(prev.sym, ")" | "]" | "}"));
        ends_stmt && self.barrier[from..to].iter().any(|b| *b)
    }

    pub fn run(mut self) -> Result<Output, String> {
        self.stats.bytes_in = self.src.len();
        self.remove_dead_code();
        self.rename();
        let (toks, semi) = self.rendered_tokens();
        let printed = printer::print(&toks, self.src, &semi);
        self.stats.tokens = toks.len();
        self.stats.bytes_out = printed.text.len();
        self.stats.lines = if toks.is_empty() { 0 } else { 1 };
        self.stats.longest_line = printed.longest_line;
        Ok(Output {
            text: printed.text,
            stats: self.stats,
        })
    }
}

fn starts_statement(t: &Token) -> bool {
    matches!(t.kind, Kind::Name | Kind::Kw)
        || (t.kind == Kind::Op && matches!(t.sym, "(" | "{"))
}

fn ends_statement(t: &Token) -> bool {
    matches!(t.kind, Kind::Name | Kind::Num | Kind::Str)
        || (t.kind == Kind::Kw
            && matches!(
                t.sym,
                "end" | "nil" | "true" | "false" | "break" | "return"
            ))
        || (t.kind == Kind::Op && matches!(t.sym, ")" | "]" | "}"))
}

/// Minify Lua source.
pub fn minify(src: &str, opts: &Options) -> Result<Output, String> {
    Minifier::new(src, opts)?.run()
}

/// Dead-store elimination for a precompiled chunk. Renaming is not possible
/// here without a full decompiler, so this is the bytecode-only mode: the
/// register file stays exactly as it is and only dead writes are dropped.
pub fn strip_chunk(data: &[u8]) -> Result<(Vec<u8>, dead::Stats), String> {
    let mut p = chunk::read_chunk(data).map_err(|e| e.to_string())?;
    let mut budget = usize::MAX;
    let stats = dead::strip(&mut p, &mut budget);
    Ok((chunk::write_chunk(&p), stats))
}

/// Recompile `text` and graft the original register file onto the result, then
/// drop the dead stores. `compile` is injected by the caller; the CLI supplies
/// the in-tree Lua front-end plus ISA-to-Proto lowering.
pub fn recompile_keeping_registers(
    text: &str,
    original: &Proto,
    compile: impl Fn(&str) -> Result<Proto, String>,
) -> Result<(Proto, dead::Stats), String> {
    let mut fresh = compile(text)?;
    graft_stack(&mut fresh, original);
    let mut budget = usize::MAX;
    let stats = dead::strip(&mut fresh, &mut budget);
    Ok((fresh, stats))
}

fn graft_stack(p: &mut Proto, original: &Proto) {
    // `max` and not `=`: shrinking a chunk's stack frame is never worth the
    // risk that the edited text needed one more register than the original.
    p.max_stack = p.max_stack.max(original.max_stack);
    for (child, orig) in p.protos.iter_mut().zip(original.protos.iter()) {
        graft_stack(child, orig);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(src: &str) -> Output {
        minify(src, &Options::default()).unwrap()
    }

    #[test]
    fn output_is_one_line() {
        let out = m("local a = 1\nlocal b = 2\nprint(a + b)\n");
        assert!(!out.text.contains('\n'));
        assert_eq!(out.stats.lines, 1);
    }

    #[test]
    fn locals_become_short_names() {
        let out = m("local counter = 1 local accumulator = 2 print(counter + accumulator)");
        assert_eq!(out.text, "local a=1 local b=2 print(a+b)");
        // globals are untouched
        assert!(out.text.starts_with("local a=1 local b=2 print("));
    }

    #[test]
    fn unused_locals_are_dropped() {
        let out = m("local unused = 1 local kept = 2 print(kept)");
        assert_eq!(out.text, "local a=2 print(a)");
        assert_eq!(out.stats.dropped_locals, 1);
    }

    #[test]
    fn impure_initialisers_are_kept() {
        let out = m("local unused = f() print(1)");
        assert!(out.text.contains("f()"));
        assert_eq!(out.stats.dropped_locals, 0);
    }

    #[test]
    fn uncalled_global_functions_are_dropped() {
        let out = m("function helper() return 1 end print(helper)");
        assert_eq!(out.text, "function helper()return 1 end print(helper)");
        let out = m("function helper(a) return a end print(1)");
        assert_eq!(out.text, "print(1)");
        assert_eq!(out.stats.dropped_functions, 1);
    }

    #[test]
    fn a_barrier_keeps_two_statements_apart() {
        // `local x = 1;` is dropped, and its `;` was the only thing keeping
        // `f()` and `(g)()` apart, so one has to be put back.
        let out = m("f() local x = 1; (g)()");
        assert_eq!(out.text, "f();(g)()");
    }

    #[test]
    fn scoping_survives_renaming() {
        let out = m("local x = 1 do local x = 2 print(x) end print(x)");
        assert_eq!(out.text, "local a=1 do local b=2 print(b)end print(a)");
    }
}
