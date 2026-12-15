//! Static name binding for Lua 5.1: who declares what, and where is it read.
//!
//! Renaming a variable is only safe if the *binding* is known, and being able
//! to say "this local is never read" is what makes dead-code removal possible
//! at all. Both come out of one pass, so the two features cannot disagree.
//!
//! The one irregularity in Lua 5.1's scoping rules is the initialiser of a
//! `local` statement: the names become visible inside initialisers that are
//! plain `function` bodies, and only there (`local f = function() ... f() ...
//! end` recurses; `local f = (function() ... f() ... end)()` captures the
//! *outer* `f`). Everything else is textbook block scoping.
//!
//! Globals are not renamed: a global can be reached through `_G`, `getfenv`,
//! `loadstring`, or another chunk, so renaming one is a semantic change.

use std::collections::{HashMap, HashSet};

use super::lexer::{Kind, Token};

/// One declaration of a local. Identifier ids (from the lexer) are shared by
/// every spelling of a name; a *binding* is unique per declaration, which is
/// what renaming and the "is it ever read" question need.
#[derive(Clone, Debug)]
pub struct Binding {
    /// Identifier id (`Binder::sym` index) this binding was declared under.
    pub name: u32,
    pub used: bool,
    /// May this binding be renamed? `false` for a method's implicit `self`:
    /// it has no token in the source (the `:` puts it in the parameter list),
    /// so renaming its uses would leave them pointing at nothing.
    pub rename: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ScopeKind {
    Block,
    Function,
    /// `repeat`'s body: the scope stays open through the `until` condition.
    Repeat,
    /// `for` control variables.
    For,
}

/// One name of a `local` declaration: the token that spells it and its symbol.
#[derive(Clone, Debug)]
pub struct NameSlot {
    pub tok: usize,
    pub sym: u32,
}

/// One initialiser expression.
#[derive(Clone, Debug)]
pub struct Part {
    pub start: usize,
    pub end: usize,
    /// `nil`, a literal, a name, a table of pure things, a `function` body —
    /// something whose evaluation cannot call out or raise.
    pub pure: bool,
    /// Exactly a function-call expression, so it may stand alone as a
    /// statement if the binding it fed disappears.
    pub is_call: bool,
}

#[derive(Clone, Debug)]
pub struct LocalDecl {
    /// Index of the `local` token.
    pub start: usize,
    /// One past the last token of the statement (a trailing `;` included).
    pub end: usize,
    pub names: Vec<NameSlot>,
    pub parts: Vec<Part>,
}

/// A global function definition: `function name(...) ... end`.
#[derive(Clone, Debug)]
pub struct GlobalDef {
    pub start: usize,
    pub end: usize,
    pub sym: u32,
}

pub struct Binder {
    /// Every distinct identifier of the file, from the lexer.
    pub sym: Vec<String>,
    /// Every local declaration, in scope order.
    pub bindings: Vec<Binding>,
    /// Identifier id for every `Name` token; `None` elsewhere.
    pub token_sym: Vec<Option<u32>>,
    /// Binding id for every `Name` token that refers to a local.
    pub token_binding: Vec<Option<u32>>,
    /// Identifier ids read somewhere without a local binding.
    pub used_global: HashSet<u32>,
    /// Identifier id -> number of global reads.
    pub global_reads: HashMap<u32, u32>,
    /// Binding id -> number of reads.
    pub reads: HashMap<u32, u32>,
    /// Binding id -> assignments after the declaration.
    pub writes_after_decl: HashMap<u32, u32>,
    pub decls: Vec<LocalDecl>,
    pub global_defs: Vec<GlobalDef>,
    pub toks: Vec<Token>,
    scopes: Vec<Vec<u32>>,
    /// Parallel to `scopes`: does popping this scope also pop a `...` level?
    func_depth: Vec<bool>,
    vararg: Vec<bool>,
    /// Set while `primaryexp` consumes a call suffix.
    call_seen: bool,
    /// Nesting depth of `primaryexp`, so only the outermost call-chain end is
    /// recorded in `chain_end`.
    depth: usize,
    /// End of the last top-level call chain parsed, or `usize::MAX`.
    chain_end: usize,
}

impl Binder {
    pub fn new(toks: Vec<Token>, names: Vec<String>) -> Self {
        Binder {
            sym: names,
            bindings: Vec::new(),
            token_sym: Vec::new(),
            token_binding: Vec::new(),
            used_global: HashSet::new(),
            global_reads: HashMap::new(),
            reads: HashMap::new(),
            writes_after_decl: HashMap::new(),
            decls: Vec::new(),
            global_defs: Vec::new(),
            toks,
            scopes: vec![Vec::new()],
            func_depth: vec![true],
            vararg: vec![true],
            call_seen: false,
            depth: 0,
            chain_end: usize::MAX,
        }
    }

    /// Identifier id of token `i` (`None` if it is not a name).
    fn name_id(&self, i: usize) -> Option<u32> {
        self.toks.get(i).and_then(|t| t.name)
    }

    pub fn sym_name(&self, sym: u32) -> &str {
        &self.sym[sym as usize]
    }

    fn lookup(&self, name: u32) -> Option<u32> {
        for sc in self.scopes.iter().rev() {
            for b in sc.iter().rev() {
                if self.bindings[*b as usize].name == name {
                    return Some(*b);
                }
            }
        }
        None
    }

    fn declare_id(&mut self, name: u32) -> u32 {
        let id = self.bindings.len() as u32;
        self.bindings.push(Binding {
            name,
            used: false,
            rename: true,
        });
        self.scopes.last_mut().unwrap().push(id);
        id
    }

    /// Bind a token that spells a new local.
    fn declare_token(&mut self, i: usize) -> Option<u32> {
        let id = self.name_id(i)?;
        self.token_sym[i] = Some(id);
        let b = self.declare_id(id);
        self.token_binding[i] = Some(b);
        Some(b)
    }

    fn exit(&mut self) {
        self.scopes.pop().expect("scope underflow");
        if self.func_depth.pop().unwrap_or(false) {
            self.vararg.pop();
        }
    }

    fn push(&mut self, kind: ScopeKind) {
        self.scopes.push(Vec::new());
        self.func_depth.push(kind == ScopeKind::Function);
    }

    pub fn run(&mut self) {
        self.token_sym = vec![None; self.toks.len()];
        self.token_binding = vec![None; self.toks.len()];
        self.block(0);
    }

    /// The token list, after `run` has annotated it.
    pub fn tokens(&self) -> &[Token] {
        &self.toks
    }

    pub fn tokens_mut(&mut self) -> &mut Vec<Token> {
        &mut self.toks
    }

    /// Every identifier that is read but never bound locally is a global.
    pub fn globals(&self) -> Vec<String> {
        self.used_global
            .iter()
            .map(|s| self.sym_name(*s).to_string())
            .collect()
    }

    /// Kind of token `i`; past the end reads as `Eof`, which terminates every
    /// loop in this file.
    pub fn kind(&self, i: usize) -> Kind {
        self.toks.get(i).map(|t| t.kind).unwrap_or(Kind::Eof)
    }

    /// Keyword/operator text of token `i`. `Token::sym` is `&'static str`, so
    /// this never borrows `self` — that is what lets the binder own its
    /// tokens and stay `&mut self` without aliasing.
    pub fn sym_at(&self, i: usize) -> &'static str {
        self.toks.get(i).map(|t| t.sym).unwrap_or("eof")
    }

    /// Does this operator carry letters (`..`, comparisons)? Such an operator
    /// can start an expression, so it also decides where one ends.
    pub fn wordy_at(&self, i: usize) -> bool {
        self.toks.get(i).map(|t| t.wordy).unwrap_or(false)
    }

    fn is_kw(&self, i: usize, kw: &str) -> bool {
        self.kind(i) == Kind::Kw && self.sym_at(i) == kw
    }

    fn is_op(&self, i: usize, op: &str) -> bool {
        self.kind(i) == Kind::Op && self.sym_at(i) == op
    }

    // ---- statements -------------------------------------------------------

    fn block(&mut self, mut i: usize) -> usize {
        let n = self.toks.len();
        while i < n {
            let (kind, sym) = (self.kind(i), self.sym_at(i));
            if kind == Kind::Eof {
                return i;
            }
            if kind == Kind::Kw {
                match sym {
                    "end" | "until" => return i,
                    "do" => {
                        self.push(ScopeKind::Block);
                        i = self.block(i + 1);
                        self.exit();
                        i += 1;
                        continue;
                    }
                    "while" => {
                        i = self.expr(i + 1);
                        if self.is_kw(i, "do") {
                            i += 1;
                        }
                        self.push(ScopeKind::Block);
                        i = self.block(i);
                        self.exit();
                        i += 1;
                        continue;
                    }
                    "repeat" => {
                        self.push(ScopeKind::Repeat);
                        i = self.block(i + 1);
                        self.expr(i + 1);
                        self.exit();
                        i += 1;
                        continue;
                    }
                    "if" => {
                        i = self.if_stmt(i);
                        continue;
                    }
                    "for" => {
                        i = self.for_stmt(i + 1);
                        continue;
                    }
                    "function" => {
                        i = self.function_def(i);
                        continue;
                    }
                    "local" => {
                        i = self.local_stmt(i + 1);
                        continue;
                    }
                    "return" | "break" => {
                        i = self.exprlist(i + 1);
                        continue;
                    }
                    _ => {}
                }
            }
            // A plain assignment to a local counts as a write, which makes the
            // declaration non-removable (its value is used after all).
            if kind == Kind::Name && self.is_op(i + 1, "=") {
                if let Some(id) = self.name_id(i) {
                    if let Some(b) = self.lookup(id) {
                        *self.writes_after_decl.entry(b).or_insert(0) += 1;
                        self.token_binding[i] = Some(b);
                        self.bindings[b as usize].used = true;
                    }
                }
            }
            let before = i;
            i = self.expr(i);
            if i == before {
                i += 1; // never spin on a token we cannot parse
            }
        }
        i
    }

    fn if_stmt(&mut self, mut i: usize) -> usize {
        loop {
            i = self.expr(i + 1); // condition, up to `then`
            if self.is_kw(i, "then") {
                i += 1;
            }
            self.push(ScopeKind::Block);
            i = self.block(i);
            self.exit();
            if self.is_kw(i, "elseif") {
                continue;
            }
            if self.is_kw(i, "else") {
                self.push(ScopeKind::Block);
                i = self.block(i + 1);
                self.exit();
            }
            return i + 1; // skip `end`
        }
    }

    fn for_stmt(&mut self, mut i: usize) -> usize {
        let mut names = Vec::new();
        while self.kind(i) == Kind::Name {
            if let Some(id) = self.name_id(i) {
                self.token_sym[i] = Some(id);
                names.push((i, id));
            }
            i += 1;
            if i < self.toks.len() && self.is_op(i, ",") {
                i += 1;
                continue;
            }
            break;
        }
        // `=` (numeric) or `in` (generic); the bounds are evaluated outside the
        // control-variable scope.
        if self.is_op(i, "=") || self.is_kw(i, "in") {
            i += 1;
        }
        i = self.exprlist(i);
        self.push(ScopeKind::For);
        for (tok, id) in &names {
            let b = self.declare_id(*id);
            self.token_binding[*tok] = Some(b);
        }
        if self.is_kw(i, "do") {
            i += 1;
        }
        i = self.block(i);
        self.exit();
        i + 1
    }

    fn function_def(&mut self, start: usize) -> usize {
        // `function` name `.` name [`:` name] body
        //
        // The *first* name is a plain variable: a local (assignment) or a
        // global (definition). Everything after a `.` is a field — a table key
        // — so `function mt:__index()` must keep `__index` and gets `mt` from
        // whatever binding `mt` already has.
        let mut i = start + 1;
        let mut simple = None;
        if self.kind(i) == Kind::Name {
            let id = self.name_id(i);
            simple = id;
            if let Some(id) = id {
                self.token_sym[i] = Some(id);
                match self.lookup(id) {
                    Some(b) => {
                        // `local f; function f() end`: an assignment plus the
                        // first read of the name.
                        self.mark_used(b);
                        *self.reads.entry(b).or_insert(0) += 1;
                        *self.writes_after_decl.entry(b).or_insert(0) += 1;
                        self.token_binding[i] = Some(b);
                    }
                    None => {
                        self.used_global.insert(id);
                    }
                }
            }
            i += 1;
        }
        let mut dotted = false;
        while self.is_op(i, ".") {
            dotted = true;
            i += 2;
        }
        let method = self.is_op(i, ":");
        if method {
            i += 2; // `:name`, the method name (not a variable)
        }
        let end_tok = self.funcbody(i, method);
        // `function a.b.c()` writes a field: not a definition of `a` (nor a
        // read of the global `a`, which the caller has to have created).
        if !dotted {
            if let Some(id) = simple {
                if self.lookup(id).is_none() {
                    self.global_defs.push(GlobalDef {
                        start,
                        end: end_tok,
                        sym: id,
                    });
                }
            }
        } else if let Some(id) = simple {
            if self.lookup(id).is_none() {
                *self.global_reads.entry(id).or_insert(0) += 1;
            }
        }
        end_tok
    }

    fn local_stmt(&mut self, start: usize) -> usize {
        // `local function f(...) ... end`: the name is in scope for the body,
        // and the whole statement is one name plus one `function` expression.
        if self.is_kw(start, "function") {
            let name_tok = start + 1;
            let sym = self.declare_token(name_tok).unwrap_or(0);
            let body_start = start; // the `function` token
            let end = self.funcbody(start + 2, false);
            let stmt_end = self.eat_semi(end);
            self.decls.push(LocalDecl {
                start: start - 1,
                end: stmt_end,
                names: vec![NameSlot {
                    tok: name_tok,
                    sym,
                }],
                parts: vec![Part {
                    start: body_start,
                    end,
                    pure: true,
                    is_call: false,
                }],
            });
            return stmt_end;
        }

        let mut names: Vec<(usize, u32)> = Vec::new();
        let mut i = start;
        while self.kind(i) == Kind::Name {
            if let Some(id) = self.name_id(i) {
                names.push((i, id));
            }
            i += 1;
            if i < self.toks.len() && self.is_op(i, ",") {
                i += 1;
                continue;
            }
            break;
        }
        // Scratch (Lua 5.1's `localstat`): the initialisers are parsed *before*
        // the names are declared (`adjustlocalvars(L, nvars)` runs after
        // `explist`). So a function body inside the initialiser sees whatever
        // `f` meant *before* this statement:
        //
        //   local f = 1
        //   local f = function() return f end   --> the body sees the 1
        //
        // `local function g()` is the recursive form and is special-cased
        // above. Getting this backwards silently rewrites the program.
        let has_init = self.is_op(i, "=");
        let mut parts = Vec::new();
        if has_init {
            let mut j = i + 1;
            loop {
                let e_start = j;
                self.chain_end = usize::MAX;
                let e_end = self.expr(j);
                let pure = self.pure_span(e_start, e_end);
                let chain = self.chain_end == e_end;
                parts.push(Part {
                    start: e_start,
                    end: e_end,
                    pure,
                    is_call: chain,
                });
                j = e_end;
                if self.is_op(j, ",") {
                    j += 1;
                    continue;
                }
                break;
            }
            // `local x = f()  (g)()`: the initialiser is `f()`, the `(g)()` is
            // the next statement, and only the missing separator keeps them
            // apart in the source.
            i = j;
        }
        let mut slots = Vec::new();
        for (tok, id) in &names {
            let sym = self.declare_id(*id);
            self.token_sym[*tok] = Some(*id);
            self.token_binding[*tok] = Some(sym);
            slots.push(NameSlot { tok: *tok, sym });
        }
        let stmt_end = self.eat_semi(i);
        self.decls.push(LocalDecl {
            start: start - 1,
            end: stmt_end,
            names: slots,
            parts,
        });
        stmt_end
    }

    fn eat_semi(&self, i: usize) -> usize {
        if self.is_op(i, ";") {
            i + 1
        } else {
            i
        }
    }

    fn funcbody(&mut self, mut i: usize, method: bool) -> usize {
        if self.is_op(i, "(") {
            i += 1;
        }
        self.push(ScopeKind::Function);
        self.vararg.push(false);
        if method {
            // `self` is a keyword-shaped name: give it an id of its own that no
            // token carries, so it can never be confused with a real `self`.
            let id = self.self_id();
            let b = self.declare_id(id);
            self.bindings[b as usize].rename = false;
        }
        while self.kind(i) == Kind::Name {
            if let Some(id) = self.name_id(i) {
                self.token_sym[i] = Some(id);
                let b = self.declare_id(id);
                self.token_binding[i] = Some(b);
            }
            i += 1;
            if i < self.toks.len() && self.is_op(i, ",") {
                i += 1;
                continue;
            }
            break;
        }
        while i < self.toks.len() && !self.is_op(i, ")") {
            if self.sym_at(i) == "..." {
                *self.vararg.last_mut().unwrap() = true;
            }
            i += 1;
        }
        i = self.block(i + 1);
        self.exit();
        i + 1
    }

    // ---- expressions ------------------------------------------------------

    fn exprlist(&mut self, mut i: usize) -> usize {
        loop {
            let before = i;
            i = self.expr(i);
            if self.is_op(i, ",") {
                i += 1;
                if i == before {
                    return i;
                }
                continue;
            }
            return i;
        }
    }

    fn expr(&mut self, mut i: usize) -> usize {
        loop {
            let before = i;
            i = self.simple_expr(i);
            if i == before {
                return i;
            }
            let (kind, sym) = (self.kind(i), self.sym_at(i));
            let binary = (kind == Kind::Op && self.wordy_at(i))
                || (kind == Kind::Kw && matches!(sym, "and" | "or"));
            if binary {
                i += 1;
                continue;
            }
            return i;
        }
    }

    fn simple_expr(&mut self, mut i: usize) -> usize {
        loop {
            match self.kind(i) {
                Kind::Num | Kind::Str => return i + 1,
                Kind::Name => return self.primaryexp(i),
                Kind::Op => match self.sym_at(i) {
                    "(" | "{" => return self.primaryexp(i),
                    "..." => return i + 1,
                    // unary operators: `-x` and the length operator `#x`. A
                    // missing `#` here makes `expr` stop before the operand,
                    // which desynchronises the whole block walk: the enclosing
                    // function never exits its scope, and names after it bind
                    // to the wrong local.
                    "-" | "#" => {
                        i += 1;
                        continue;
                    }
                    _ => return i,
                },
                Kind::Kw => match self.sym_at(i) {
                    "not" => {
                        i += 1;
                        continue;
                    }
                    "nil" | "true" | "false" => return i + 1,
                    "function" => return self.funcbody(i + 1, false),
                    _ => return i,
                },
                Kind::Eof => return i,
            }
        }
    }

    fn primaryexp(&mut self, mut i: usize) -> usize {
        let outermost = self.depth == 0;
        let saved_call = self.call_seen;
        self.call_seen = false;
        self.depth += 1;
        if self.kind(i) == Kind::Name {
            let id = self.name_id(i).unwrap_or(u32::MAX);
            match self.lookup(id) {
                Some(b) => {
                    self.mark_used(b);
                    *self.reads.entry(b).or_insert(0) += 1;
                    self.token_binding[i] = Some(b);
                }
                None => {
                    self.used_global.insert(id);
                    *self.global_reads.entry(id).or_insert(0) += 1;
                }
            }
            self.token_sym[i] = Some(id);
            i += 1;
        } else if self.is_op(i, "{") {
            i = self.table(i);
        } else {
            i = self.expr(i + 1); // `(expr)`
            if self.is_op(i, ")") {
                i += 1;
            }
        }
        loop {
            if self.is_op(i, ".") {
                i += 2;
                continue;
            }
            if self.is_op(i, "[") {
                i = self.expr(i + 1);
                if self.is_op(i, "]") {
                    i += 1;
                }
                continue;
            }
            if self.is_op(i, ":") {
                i += 2;
                self.call_seen = true;
                i = self.suffix_args(i);
                continue;
            }
            if self.is_op(i, "(") || self.is_op(i, "{") || self.kind(i) == Kind::Str {
                self.call_seen = true;
                i = self.suffix_args(i);
                continue;
            }
            let had_call = self.call_seen;
            self.call_seen = saved_call || had_call;
            self.depth -= 1;
            if outermost && had_call {
                self.chain_end = i;
            }
            return i;
        }
    }

    fn suffix_args(&mut self, i: usize) -> usize {
        if self.is_op(i, "(") {
            let j = self.exprlist(i + 1);
            if self.is_op(j, ")") {
                j + 1
            } else {
                j
            }
        } else if self.is_op(i, "{") {
            self.table(i)
        } else if self.kind(i) == Kind::Str {
            i + 1
        } else {
            i
        }
    }

    fn table(&mut self, mut i: usize) -> usize {
        i += 1; // `{`
        loop {
            match self.kind(i) {
                Kind::Op if self.sym_at(i) == "}" => return i + 1,
                Kind::Op if self.sym_at(i) == "[" => {
                    i = self.expr(i + 1);
                    if self.is_op(i, "]") {
                        i += 1;
                    }
                    if self.is_op(i, "=") {
                        i += 1;
                    }
                    i = self.expr(i);
                }
                Kind::Name if self.is_op(i + 1, "=") => i = self.expr(i + 2),
                Kind::Eof => return i,
                _ => i = self.expr(i),
            }
            if self.is_op(i, ",") || self.is_op(i, ";") {
                i += 1;
                continue;
            }
            if self.is_op(i, "}") {
                return i + 1;
            }
            if self.kind(i) == Kind::Eof {
                return i;
            }
            i += 1;
        }
    }

    /// Identifier id for the implicit `self` parameter: the same id the lexer
    /// gave the spelling `self`, so the body's `self` tokens bind to it.
    fn self_id(&mut self) -> u32 {
        if let Some(i) = self.sym.iter().position(|s| s == "self") {
            return i as u32;
        }
        self.sym.push("self".to_string());
        (self.sym.len() - 1) as u32
    }

    fn mark_used(&mut self, binding: u32) {
        self.bindings[binding as usize].used = true;
    }

    /// A conservative "cannot call out or raise" test, used to decide whether
    /// an unused initialiser may be deleted outright.
    ///
    /// Allowed: literals, names, `not`, table constructors of pure fields, and
    /// `function ... end` bodies (their bodies do not run). Anything with an
    /// operator, an index, or a call stays.
    pub fn pure_span(&self, start: usize, end: usize) -> bool {
        let mut i = start;
        while i < end {
            let (kind, sym) = (self.kind(i), self.sym_at(i));
            match kind {
                Kind::Name | Kind::Num | Kind::Str => i += 1,
                Kind::Op => match sym {
                    "{" | "}" | "," | ";" | "=" => i += 1,
                    _ => return false,
                },
                Kind::Kw => match sym {
                    "nil" | "true" | "false" | "not" => i += 1,
                    "function" => {
                        i = self.skip_function(i);
                    }
                    _ => return false,
                },
                Kind::Eof => return false,
            }
        }
        true
    }

    /// Skip `function ... end`, counting the block keywords that need an `end`.
    fn skip_function(&self, start: usize) -> usize {
        let mut depth = 0i32;
        let mut i = start;
        while i < self.toks.len() {
            if self.kind(i) == Kind::Kw {
                match self.sym_at(i) {
                    "function" | "if" | "do" => depth += 1,
                    "end" => {
                        depth -= 1;
                        if depth == 0 {
                            return i + 1;
                        }
                    }
                    _ => {}
                }
            }
            i += 1;
        }
        i
    }
}

/// Is `s` lexed as a keyword in this dialect? Lua 5.1 also reserves `next` in
/// the grammar (it is the very name the `local`/`for` rules list), so it can be
/// used as an identifier but not always declared — keep it out of the pool.
pub fn reserved(s: &str) -> bool {
    super::lexer::is_keyword(s) || s == "next"
}

/// [`name_pool`], but with the order shuffled *inside* each length class.
///
/// Shuffling the whole pool would waste bytes: the first slots would sometimes
/// hand out a two-letter name while single letters were still unused. Keeping
/// the classes but randomising their contents gives the same total size as the
/// ordered pool, while name 1 / name 2 / name 3 are unrelated to each other
/// instead of being `a`, `b`, `c`.
pub fn shuffled_name_pool(taken: &HashSet<String>, upper: bool, seed: i32) -> Vec<String> {
    let ordered = name_pool(taken, upper);
    let mut singles: Vec<String> = ordered.iter().filter(|s| s.len() == 1).cloned().collect();
    let mut pairs: Vec<String> = ordered.iter().filter(|s| s.len() > 1).cloned().collect();
    let mut rng = crate::rng::DotNetRandom::new(seed);
    crate::rng::shuffle(&mut rng, &mut singles);
    crate::rng::shuffle(&mut rng, &mut pairs);
    singles.extend(pairs);
    singles
}

/// Every 1–2 character alphabetic name, minus keywords and minus any name the
/// program uses as a global (a local with that spelling would shadow it).
pub fn name_pool(taken: &HashSet<String>, upper: bool) -> Vec<String> {
    let letters: Vec<char> = if upper {
        ('A'..='Z').collect()
    } else {
        ('a'..='z').collect()
    };
    let mut pool = Vec::new();
    let mut push = |s: String| {
        if !reserved(&s) && !taken.contains(&s) {
            pool.push(s);
        }
    };
    for a in &letters {
        push(a.to_string());
    }
    for a in &letters {
        for b in &letters {
            push(format!("{a}{b}"));
        }
    }
    pool
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::minify::lexer::lex;

    fn bind(src: &str) -> Binder {
        let lexed = lex(src, &|_| true);
        let mut b = Binder::new(lexed.tokens, lexed.names);
        b.run();
        b
    }

    /// Binding ids, in token order, for the tokens that have one.
    fn bids(b: &Binder) -> Vec<u32> {
        b.token_binding.iter().flatten().copied().collect()
    }

    /// Reads of the single binding declared under `name`.
    fn read_count(b: &Binder, name: &str) -> u32 {
        b.bindings
            .iter()
            .enumerate()
            .filter(|(_, bd)| b.sym_name(bd.name) == name)
            .map(|(i, _)| b.reads.get(&(i as u32)).copied().unwrap_or(0))
            .sum()
    }

    #[test]
    fn local_function_initialiser_is_recursive() {
        let b = bind("local function f() return f end");
        let ids = bids(&b);
        assert_eq!(ids[0], ids[1], "`local function` is the recursive form");
    }

    #[test]
    fn a_plain_initialiser_sees_the_previous_binding() {
        // Lua 5.1 parses initialisers before it declares the names, so this
        // body's `f` is the *previous* local, not the one being defined.
        let b = bind("local f = 1 local f = function() return f end");
        let ids = bids(&b);
        // token order is declaration, declaration, then the body's read
        assert_eq!(ids.len(), 3);
        assert_eq!(ids[0], ids[2], "the initialiser sees the first `f`");
        assert_ne!(ids[1], ids[2], "the second `f` is a new binding");
    }

    #[test]
    fn an_initialiser_cannot_see_its_own_declaration() {
        let b = bind("local g = 1 local g = (function() return g end)()");
        let ids = bids(&b);
        // token order: both declarations first, then the read inside the call
        assert_eq!(b.sym_name(b.bindings[ids[0] as usize].name), "g");
        assert_eq!(ids[0], ids[2], "the call sees the previous `g`");
        assert_ne!(ids[1], ids[2]);
    }

    #[test]
    fn repeat_condition_sees_the_body() {
        let b = bind("repeat local x = 1 until x");
        let ids = bids(&b);
        assert_eq!(ids[0], ids[1]);
        assert_eq!(read_count(&b, "x"), 1);
    }

    #[test]
    fn for_control_var_is_not_visible_in_the_bounds() {
        let b = bind("local i = 3 for i = i, 5 do print(i) end");
        let ids = bids(&b);
        // token order: outer declaration, `for` variable, the bound's read of
        // the outer local, the body's read of the `for` variable
        assert_eq!(b.sym_name(b.bindings[ids[0] as usize].name), "i");
        assert_ne!(ids[0], ids[1], "the `for` variable is its own binding");
        assert_eq!(ids[0], ids[2], "the bound sees the outer local");
        assert_eq!(ids[1], ids[3], "the body sees the `for` variable");
    }

    #[test]
    fn unused_locals_have_no_reads() {
        let b = bind("local unused = 1 local q = 2 print(q)");
        assert_eq!(read_count(&b, "unused"), 0);
        assert_eq!(read_count(&b, "q"), 1);
        assert_eq!(b.decls.len(), 2);
        assert_eq!(b.sym_name(b.bindings[b.decls[0].names[0].sym as usize].name), "unused");
    }

    #[test]
    fn pure_spans() {
        let b = bind("local a = 1 local b = {} local c = function() f() end local d = g() local e = 1+2");
        let pure: Vec<bool> = b.decls.iter().map(|d| d.parts[0].pure).collect();
        assert_eq!(pure, vec![true, true, true, false, false]);
        let calls: Vec<bool> = b.decls.iter().map(|d| d.parts[0].is_call).collect();
        assert_eq!(calls, vec![false, false, false, true, false]);
    }

    #[test]
    fn global_function_defs_are_recorded() {
        let b = bind("function foo() return 1 end local x = foo()");
        assert_eq!(b.global_defs.len(), 1);
        let g = b.global_defs[0].sym;
        assert_eq!(b.sym_name(g), "foo");
        assert_eq!(b.global_reads[&g], 1);
        assert!(b.global_defs[0].start == 0);
    }

    #[test]
    fn shuffled_pool_keeps_the_short_names_first() {
        // randomised inside each length class, so it costs no bytes: the first
        // 26 slots are all single letters, just not in alphabetical order
        let plain = name_pool(&HashSet::new(), false);
        let mixed = shuffled_name_pool(&HashSet::new(), false, 7);
        assert_eq!(plain.len(), mixed.len());
        assert_eq!(mixed[0].len(), 1);
        assert!(mixed[..26].iter().all(|s| s.len() == 1));
        assert_ne!(mixed[..26], plain[..26], "the order must be shuffled");
        // and it is a permutation of the same names: no duplicates, nothing lost
        let a: std::collections::BTreeSet<_> = plain.into_iter().collect();
        let b: std::collections::BTreeSet<_> = mixed.into_iter().collect();
        assert_eq!(a, b);
    }

    #[test]
    fn shuffled_pool_depends_on_the_seed() {
        let one = shuffled_name_pool(&HashSet::new(), false, 1);
        let two = shuffled_name_pool(&HashSet::new(), false, 2);
        let one_again = shuffled_name_pool(&HashSet::new(), false, 1);
        assert_eq!(one, one_again);
        assert_ne!(one, two);
    }

    #[test]
    fn pool_is_one_or_two_letters() {
        let mut taken = HashSet::new();
        taken.insert("ab".to_string());
        let pool = name_pool(&taken, false);
        // 702 candidates minus `do`, `if`, `in`, `or` and the taken `ab`
        assert_eq!(pool.len(), 26 + 26 * 26 - 5);
        assert!(pool.iter().all(|s| s.len() <= 2));
        assert!(!pool.contains(&"ab".to_string()));
        assert!(!pool.contains(&"do".to_string()));
        let upper = name_pool(&HashSet::new(), true);
        assert!(upper[0] == "A");
        assert!(upper.iter().all(|s| s.chars().all(|c| c.is_ascii_uppercase())));
    }
}
