// name generators and per-scope renaming, ported from names.lua and namegenerators/*

use std::collections::HashSet;

use crate::ast::*;
use crate::rng::Rng;
use crate::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GenKind {
    Mangled,
    MangledShuffled,
    Number,
    Il,
    Confuse,
    /// one or two random letters, mixed case, never digits (the default).
    Letters,
}

impl GenKind {
    pub fn parse(s: &str) -> Option<GenKind> {
        match s {
            "Mangled" => Some(GenKind::Mangled),
            "MangledShuffled" => Some(GenKind::MangledShuffled),
            "Number" => Some(GenKind::Number),
            "Il" => Some(GenKind::Il),
            "Confuse" => Some(GenKind::Confuse),
            "Letters" | "letters" => Some(GenKind::Letters),
            _ => None,
        }
    }
}

const WORDS: &[&str] = &[
    "index",
    "iterator",
    "length",
    "size",
    "key",
    "value",
    "data",
    "count",
    "increment",
    "include",
    "string",
    "number",
    "type",
    "void",
    "int",
    "float",
    "bool",
    "char",
    "double",
    "long",
    "short",
    "unsigned",
    "signed",
    "program",
    "factory",
    "Factory",
    "new",
    "delete",
    "table",
    "array",
    "object",
    "class",
    "arr",
    "obj",
    "cls",
    "dir",
    "directory",
    "isWindows",
    "isLinux",
    "game",
    "roblox",
    "gmod",
    "gsub",
    "gmatch",
    "gfind",
    "onload",
    "load",
    "loadstring",
    "loadfile",
    "dofile",
    "require",
    "parse",
    "byte",
    "code",
    "bytecode",
    "idx",
    "const",
    "loader",
    "loaders",
    "module",
    "export",
    "exports",
    "import",
    "imports",
    "package",
    "packages",
    "_G",
    "math",
    "os",
    "io",
    "write",
    "print",
    "read",
    "readline",
    "readlines",
    "close",
    "flush",
    "open",
    "popen",
    "tmpfile",
    "tmpname",
    "rename",
    "remove",
    "seek",
    "setvbuf",
    "lines",
    "call",
    "apply",
    "raise",
    "pcall",
    "xpcall",
    "coroutine",
    "create",
    "resume",
    "status",
    "wrap",
    "yield",
    "debug",
    "traceback",
    "getinfo",
    "getlocal",
    "setlocal",
    "getupvalue",
    "setupvalue",
    "getuservalue",
    "setuservalue",
    "upvalueid",
    "upvaluejoin",
    "sethook",
    "gethook",
    "hookfunction",
    "hooks",
    "error",
    "setmetatable",
    "getmetatable",
    "rand",
    "randomseed",
    "next",
    "ipairs",
    "hasnext",
    "loadlib",
    "searchpath",
    "oldpath",
    "newpath",
    "path",
    "rawequal",
    "rawset",
    "rawget",
    "rawnew",
    "rawlen",
    "select",
    "tonumber",
    "tostring",
    "assert",
    "collectgarbage",
    "a",
    "b",
    "c",
    "i",
    "j",
    "m",
];

pub struct NameGen {
    kind: GenKind,
    digits: Vec<u8>,
    starts: Vec<u8>,
    offset: i64,
    words: Vec<&'static str>,
}

impl NameGen {
    pub fn new(kind: GenKind) -> NameGen {
        NameGen {
            kind,
            digits: b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_".to_vec(),
            starts: b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ".to_vec(),
            offset: 0,
            words: WORDS.to_vec(),
        }
    }

    pub fn prepare(&mut self, rng: &mut Rng) {
        match self.kind {
            GenKind::MangledShuffled => {
                rng.shuffle(&mut self.digits);
                rng.shuffle(&mut self.starts);
            }
            GenKind::Letters => {
                // only the (mixed case) letter alphabet is used, so a shuffle is
                // all the randomness the generator needs
                rng.shuffle(&mut self.starts);
            }
            GenKind::Il => {
                rng.shuffle(&mut self.digits[..3]);
                rng.shuffle(&mut self.starts);
                self.offset = rng.range(243, 59049);
            }
            GenKind::Confuse => {
                rng.shuffle(&mut self.words);
            }
            _ => {}
        }
    }

    pub fn generate(&self, id: usize) -> String {
        match self.kind {
            GenKind::Number => format!("_{}", id),
            GenKind::Confuse => {
                let n = self.words.len() as i64;
                let mut id = id as i64;
                let d = id % n;
                id = (id - d) / n;
                let mut out = String::from(self.words[d as usize]);
                while id > 0 {
                    let e = id % n;
                    id = (id - e) / n;
                    out.push('_');
                    out.push_str(self.words[e as usize]);
                }
                out
            }
            GenKind::Il => {
                let mut id = id as i64 + self.offset;
                let d = id % self.starts.len() as i64;
                id = (id - d) / self.starts.len() as i64;
                let mut out = String::new();
                out.push(self.starts[d as usize] as char);
                while id > 0 {
                    let e = id % self.digits.len() as i64;
                    id = (id - e) / self.digits.len() as i64;
                    out.push(self.digits[e as usize] as char);
                }
                out
            }
            GenKind::Letters => {
                // a, Z, q, aB, xY, ... -- letters only, never digits.
                // 52 one-letter names, then 52*52 two-letter names, and only a
                // scope with more than 2756 locals would ever reach 3 letters.
                let n = self.starts.len() as i64;
                let mut id = id as i64;
                let mut len = 1i64;
                let mut cap = n;
                while id >= cap {
                    id -= cap;
                    cap *= n;
                    len += 1;
                }
                let mut out = String::new();
                let mut div = n.pow((len - 1) as u32);
                let mut rem = id;
                while div > 0 {
                    let d = (rem / div) as usize;
                    rem %= div;
                    div /= n;
                    out.push(self.starts[d] as char);
                }
                out
            }
            GenKind::Mangled | GenKind::MangledShuffled => {
                let mut id = id as i64;
                let d = id % self.starts.len() as i64;
                id = (id - d) / self.starts.len() as i64;
                let mut out = String::new();
                out.push(self.starts[d as usize] as char);
                while id > 0 {
                    let e = id % self.digits.len() as i64;
                    id = (id - e) / self.digits.len() as i64;
                    out.push(self.digits[e as usize] as char);
                }
                out
            }
        }
    }
}

pub fn rename(ast: &mut Ast, gen: &NameGen, prefix: &str, keywords: &[&str]) -> Result<(), Error> {
    if ast.analysis.is_none() {
        return Err(Error::General(
            "Name allocation requires binding analysis".into(),
        ));
    }
    let mut protected = HashSet::new();
    if ast.keep_function_names {
        for (i, s) in ast.syms.iter().enumerate() {
            if s.keep_name
                || s.decl
                    .map(|decl| matches!(ast.kind(decl), Kind::LocalFuncDecl { .. }))
                    .unwrap_or(false)
            {
                protected.insert(i as u32);
            }
        }
    }
    for n in ast.collect(ast.root) {
        if let Kind::Class { sym, target, .. } = ast.node(n).kind {
            if let Some(s) = sym {
                protected.insert(s);
            }
            if let Some(Kind::Var { sym }) = target.map(|t| ast.node(t).kind.clone()) {
                protected.insert(sym);
            }
        }
    }
    // A renamed local must never shadow a global the chunk actually uses:
    // short generated names like `p` or `v` would otherwise capture the
    // reference and silently change behaviour.
    let mut globals: HashSet<String> = HashSet::new();
    for n in ast.collect(ast.root) {
        match &ast.node(n).kind {
            Kind::Global { name } | Kind::AssignGlobal { name } => {
                globals.insert(name.clone());
            }
            _ => {}
        }
    }

    // VM opcode-mask locals are emitted literally as `d`/`t`; keep every
    // other generated name away from them in all scopes so the mask symbols
    // can never shadow (or be shadowed by) a same-named local.
    if ast
        .syms
        .iter()
        .any(|s| s.keep_name && !s.nil_local && (s.name == "d" || s.name == "t"))
    {
        globals.insert("d".to_string());
        globals.insert("t".to_string());
    }

    let g = ast.global_scope;
    rename_scope(ast, g, gen, prefix, keywords, &protected, &globals);
    Ok(())
}

fn rename_scope(
    ast: &mut Ast,
    scope: ScopeId,
    gen: &NameGen,
    prefix: &str,
    keywords: &[&str],
    protected: &HashSet<SymId>,
    globals: &HashSet<String>,
) {
    if !ast.scopes[scope as usize].is_global {
        let mut forbidden: HashSet<String> = keywords.iter().map(|s| s.to_string()).collect();
        forbidden.extend(globals.iter().cloned());
        let higher = ast.scopes[scope as usize].higher.clone();
        for (outer, id, count) in higher {
            if count > 0 {
                let name = ast.scopes[outer as usize]
                    .variables
                    .get(id as usize - 1)
                    .cloned()
                    .unwrap_or_default();
                forbidden.insert(name);
            }
        }
        let len = ast.scopes[scope as usize].variables.len();
        // nil locals keep their single-letter name; reserve it up front so a
        // regular local earlier in this scope cannot take the letter
        for id in 1..=len {
            if let Some(s) = ast.scopes[scope as usize].symbols[id - 1] {
                if ast.syms[s as usize].nil_local {
                    forbidden.insert(ast.scopes[scope as usize].variables[id - 1].clone());
                }
            }
        }
        let mut index = 0usize;
        for id in 1..=len {
            let sym = ast.scopes[scope as usize].symbols[id - 1];
            if let Some(s) = sym {
                if protected.contains(&s) || ast.syms[s as usize].keep_name {
                    let mut name = ast.scopes[scope as usize].variables[id - 1].clone();
                    if ast.syms[s as usize].nil_local && forbidden.contains(&name) {
                        // the letter would shadow an outer/global reference:
                        // pick another single letter free in this scope
                        for cand in ('a'..='z').chain('A'..='Z') {
                            let cand = cand.to_string();
                            if !forbidden.contains(&cand) {
                                name = cand;
                                break;
                            }
                        }
                        ast.scopes[scope as usize].variables[id - 1] = name.clone();
                        ast.syms[s as usize].name = name.clone();
                    }
                    forbidden.insert(name);
                    continue;
                }
            }
            loop {
                let generated = gen.generate(index);
                index += 1;
                let name = format!("{}{}", prefix, generated);
                if !forbidden.contains(&name) {
                    forbidden.insert(name.clone());
                    ast.scopes[scope as usize].variables[id - 1] = name.clone();
                    let sym = ast.scopes[scope as usize].symbols[id - 1];
                    if let Some(s) = sym {
                        ast.syms[s as usize].name = name.clone();
                        ast.scopes[scope as usize].lookup.insert(name, id as u32);
                    } else {
                        ast.scopes[scope as usize].lookup.insert(name, id as u32);
                    }
                    break;
                }
            }
        }
        ast.scopes[scope as usize].lookup = ast.scopes[scope as usize]
            .variables
            .iter()
            .enumerate()
            .map(|(i, n)| (n.clone(), i as u32 + 1))
            .collect();
    }
    let children = ast.scopes[scope as usize].children.clone();
    for c in children {
        rename_scope(ast, c, gen, prefix, keywords, protected, globals);
    }
}

// unparser-side allocation: keep existing names when they are valid and unique
pub fn sanitize_rename(ast: &mut Ast, keywords: &[&str]) {
    let g = ast.global_scope;
    sanitize_scope(ast, g, keywords);
}

fn valid_ident(name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    let b = name.as_bytes();
    if b[0].is_ascii_digit() {
        return false;
    }
    b.iter().all(|c| c.is_ascii_alphanumeric() || *c == b'_')
}

fn sanitize_scope(ast: &mut Ast, scope: ScopeId, keywords: &[&str]) {
    if !ast.scopes[scope as usize].is_global {
        let mut forbidden: HashSet<String> = keywords.iter().map(|s| s.to_string()).collect();
        let higher = ast.scopes[scope as usize].higher.clone();
        for (outer, id, count) in higher {
            if count > 0 {
                let name = ast.scopes[outer as usize]
                    .variables
                    .get(id as usize - 1)
                    .cloned()
                    .unwrap_or_default();
                forbidden.insert(name);
            }
        }
        let len = ast.scopes[scope as usize].variables.len();
        for id in 1..=len {
            if let Some(s) = ast.scopes[scope as usize].symbols[id - 1] {
                if ast.syms[s as usize].nil_local {
                    forbidden.insert(ast.scopes[scope as usize].variables[id - 1].clone());
                }
            }
        }
        let mut attempts: std::collections::HashMap<String, usize> =
            std::collections::HashMap::new();
        for id in 1..=len {
            let original = ast.scopes[scope as usize].variables[id - 1].clone();
            if let Some(s) = ast.scopes[scope as usize].symbols[id - 1] {
                if ast.syms[s as usize].nil_local {
                    let mut name = original.clone();
                    if forbidden.contains(&name) {
                        for cand in ('a'..='z').chain('A'..='Z') {
                            let cand = cand.to_string();
                            if !forbidden.contains(&cand) {
                                name = cand;
                                break;
                            }
                        }
                        ast.scopes[scope as usize].variables[id - 1] = name.clone();
                        ast.syms[s as usize].name = name.clone();
                    }
                    forbidden.insert(name);
                    continue;
                }
                if ast.syms[s as usize].keep_name && !forbidden.contains(&original) {
                    forbidden.insert(original.clone());
                    continue;
                }
            }
            let mut base: String = original
                .chars()
                .map(|c| {
                    if c.is_ascii_alphanumeric() || c == '_' {
                        c
                    } else {
                        '_'
                    }
                })
                .collect();
            if base.is_empty() || base.as_bytes()[0].is_ascii_digit() {
                base = format!("_{}", base);
            }
            let mut name;
            let mut count = 0usize;
            loop {
                let c = *attempts.get(&base).unwrap_or(&0);
                attempts.insert(base.clone(), c + 1);
                name = if c == 0 {
                    base.clone()
                } else {
                    format!("{}_{}", base, c)
                };
                count += 1;
                if valid_ident(&name) && !forbidden.contains(&name) {
                    break;
                }
                if count > 10000 {
                    name = format!("_{}", id);
                    break;
                }
            }
            forbidden.insert(name.clone());
            ast.scopes[scope as usize].variables[id - 1] = name.clone();
            let sym = ast.scopes[scope as usize].symbols[id - 1];
            if let Some(s) = sym {
                ast.syms[s as usize].name = name;
            }
        }
        ast.scopes[scope as usize].lookup = ast.scopes[scope as usize]
            .variables
            .iter()
            .enumerate()
            .map(|(i, n)| (n.clone(), i as u32 + 1))
            .collect();
    }
    let children = ast.scopes[scope as usize].children.clone();
    for c in children {
        sanitize_scope(ast, c, keywords);
    }
}
