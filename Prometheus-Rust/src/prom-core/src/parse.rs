// recursive descent parser, ported from src/leakD/parser.lua

use std::collections::{HashMap, HashSet};

use crate::ast::*;
use crate::lex::{self, position_table, LuaVersion, TokKind, Token};
use crate::lua::{self, Val};
use crate::Error;

// transient name environments used while parsing, never stored in the ast
struct PBind {
    parent: Option<usize>,
    names: HashMap<String, SymId>,
}

pub struct Parser<'a> {
    pub ast: &'a mut Ast,
    tokens: Vec<Token>,
    index: usize,
    version: LuaVersion,
    src: SourceId,
    binds: Vec<PBind>,
    pos: Vec<(u32, u32)>,
    len: usize,
    depth: usize,
    type_attrs: bool,
    vararg: bool,
    allow_declarations: bool,
    allow_classes: bool,
    const_syms: HashSet<SymId>,
    export_syms: Vec<(String, SymId)>,
    block_depth: usize,
}

type FuncName = (Option<SymId>, Option<String>, Vec<String>, bool, Token);

enum IfExprArm {
    Local {
        sym: SymId,
        expr: NodeId,
        value: NodeId,
    },
    Normal {
        cond: NodeId,
        value: NodeId,
    },
}

enum IfArm {
    Local {
        sym: SymId,
        expr: NodeId,
        body: NodeId,
    },
    Normal {
        cond: NodeId,
        body: NodeId,
    },
}

pub fn kind_name(k: TokKind) -> &'static str {
    match k {
        TokKind::Eof => "Eof",
        TokKind::Keyword => "Keyword",
        TokKind::Symbol => "Symbol",
        TokKind::Ident => "Identifier",
        TokKind::Number => "Number",
        TokKind::Str => "String",
        TokKind::InterpBegin | TokKind::InterpMid | TokKind::InterpEnd | TokKind::InterpSimple => {
            "InterpolatedString"
        }
    }
}

impl<'a> Parser<'a> {
    fn new(
        ast: &'a mut Ast,
        tokens: Vec<Token>,
        version: LuaVersion,
        src: SourceId,
        code: &[u8],
    ) -> Parser<'a> {
        Parser {
            ast,
            tokens,
            index: 0,
            version,
            src,
            binds: Vec::new(),
            pos: position_table(code),
            len: code.len(),
            depth: 0,
            type_attrs: false,
            vararg: true,
            allow_declarations: false,
            allow_classes: false,
            const_syms: HashSet::new(),
            export_syms: Vec::new(),
            block_depth: 0,
        }
    }

    fn bump(&mut self) -> Result<(), Error> {
        self.depth += 1;
        if self.depth > 1500 {
            return Err(self.err("chunk has too many syntax levels"));
        }
        Ok(())
    }

    fn drop_depth(&mut self) {
        self.depth -= 1;
    }

    fn tok_at(&self, i: usize) -> Option<&Token> {
        if i < self.tokens.len() {
            Some(&self.tokens[i])
        } else {
            None
        }
    }

    fn peek(&self, n: isize) -> Option<&Token> {
        let i = self.index as isize + n;
        if i < 0 {
            None
        } else {
            self.tok_at(i as usize)
        }
    }

    fn last(&self) -> Option<&Token> {
        if self.index == 0 {
            None
        } else {
            self.tok_at(self.index - 1)
        }
    }

    fn is(&self, kind: TokKind, text: &str, n: isize) -> bool {
        match self.peek(n) {
            Some(t) => t.kind == kind && (text.is_empty() || t.text == text),
            None => kind == TokKind::Eof && text.is_empty(),
        }
    }

    fn is_kind(&self, kind: TokKind, n: isize) -> bool {
        match self.peek(n) {
            Some(t) => t.kind == kind,
            None => kind == TokKind::Eof,
        }
    }

    fn get(&mut self) -> Result<Token, Error> {
        if self.index >= self.tokens.len() {
            return Err(self.err("Unexpected end of Input"));
        }
        let t = self.tokens[self.index].clone();
        self.index += 1;
        Ok(t)
    }

    fn consume(&mut self, kind: TokKind, text: &str) -> bool {
        if self.is(kind, text, 0) {
            self.index += 1;
            true
        } else {
            false
        }
    }

    fn expect(&mut self, kind: TokKind, text: &str) -> Result<Token, Error> {
        if self.is(kind, text, 0) {
            return self.get();
        }
        let t = self.peek(0);
        let (tk, ts) = match t {
            Some(t) => (t.kind, t.text.clone()),
            None => (TokKind::Eof, "<EOF>".to_string()),
        };
        let msg = if !text.is_empty() {
            format!(
                "unexpected token <{}> \"{}\", expected <{}> \"{}\"",
                kind_name(tk),
                ts,
                kind_name(kind),
                text
            )
        } else {
            format!(
                "unexpected token <{}> \"{}\", expected <{}>",
                kind_name(tk),
                ts,
                kind_name(kind)
            )
        };
        Err(self.err(&msg))
    }

    fn err(&self, msg: &str) -> Error {
        let t = if self.index >= self.tokens.len() {
            self.tokens.last()
        } else {
            self.tokens.get(self.index)
        };
        match t {
            Some(t) => Error::Parse(format!(
                "Parsing Error at Position {}:{}, {}",
                t.line, t.col, msg
            )),
            None => Error::Parse(format!("Parsing Error at Position 0:0, {}", msg)),
        }
    }

    fn warn_at(&mut self, line: u32, col: u32, msg: String) {
        self.ast
            .warnings
            .push(format!("Warning at Position {}:{}, {}", line, col, msg));
    }

    fn pos_at(&self, off: usize) -> (u32, u32) {
        let off = if off > self.len { self.len } else { off };
        self.pos[off]
    }

    fn span_off(&self, a: usize, b: usize) -> Span {
        let (sl, sc) = self.pos_at(a);
        let (el, ec) = self.pos_at(b);
        Span {
            source: self.src,
            start_line: sl,
            start_col: sc,
            end_line: el,
            end_col: ec,
            start_off: a,
            end_off: b,
        }
    }

    fn span_tok(&self, t: &Token) -> Span {
        self.span_off(t.start, t.end)
    }

    fn span_range(&self, first: usize, last: isize) -> Span {
        let start = self.tok_at(first).map(|t| t.start).unwrap_or(self.len);
        let mut end = if last >= first as isize {
            self.tok_at(last as usize).map(|t| t.end).unwrap_or(start)
        } else {
            start
        };
        if last < first as isize {
            end = start;
        }
        self.span_off(start, end)
    }

    fn finish(&mut self, id: NodeId, first: usize) {
        if self.ast.node(id).span.is_none() {
            let last = self.index as isize - 1;
            let s = self.span_range(first, last);
            self.ast.node_mut(id).span = Some(s);
        }
    }

    fn finish_opt(&mut self, id: Option<NodeId>, first: usize) {
        if let Some(id) = id {
            self.finish(id, first);
        }
    }

    fn combined(&self, a: Option<NodeId>, b: Option<NodeId>) -> Option<Span> {
        let x = a.and_then(|i| self.ast.node(i).span);
        let y = b.and_then(|i| self.ast.node(i).span);
        match (x, y) {
            (Some(x), Some(y)) => {
                Some(self.span_off(x.start_off.min(y.start_off), x.end_off.max(y.end_off)))
            }
            (Some(x), None) => Some(x),
            (None, Some(y)) => Some(y),
            _ => None,
        }
    }

    fn mark_combined(&mut self, id: NodeId, l: NodeId, r: NodeId) -> NodeId {
        let s = self.combined(Some(l), Some(r));
        self.ast.node_mut(id).span = s;
        id
    }

    fn mark_through(&mut self, id: NodeId, base: NodeId, last: Option<Token>) {
        let start = match self.ast.node(base).span {
            Some(s) => s.start_off,
            None => last.as_ref().map(|t| t.start).unwrap_or(0),
        };
        let end = last.as_ref().map(|t| t.end).unwrap_or(start);
        let s = self.span_off(start, end);
        self.ast.node_mut(id).span = Some(s);
    }

    // -- transient bindings

    fn push_bind(&mut self, parent: Option<usize>) -> usize {
        self.binds.push(PBind {
            parent,
            names: HashMap::new(),
        });
        self.binds.len() - 1
    }

    fn create_sym(&mut self, bi: usize, name: &str, tok: &Token) -> SymId {
        if self.binds[bi].names.contains_key(name) {
            let (l, c) = (tok.line, tok.col);
            self.warn_at(
                l,
                c,
                format!("the variable \"{}\" is already defined in that scope", name),
            );
        }
        let s = self.ast.sym(name.to_string());
        let sp = self.span_tok(tok);
        self.ast.syms[s as usize].name_span = Some(sp);
        s
    }

    fn enable(&mut self, bi: usize, sym: SymId) {
        let name = self.ast.sym_name(sym).to_string();
        self.binds[bi].names.insert(name, sym);
    }

    fn declare(&mut self, bi: usize, name: &str, tok: &Token) -> SymId {
        let s = self.create_sym(bi, name, tok);
        self.enable(bi, s);
        s
    }

    fn resolve(&mut self, bi: usize, name: &str) -> NodeId {
        let mut cur = Some(bi);
        while let Some(b) = cur {
            if let Some(s) = self.binds[b].names.get(name).copied() {
                return self.ast.var(s);
            }
            cur = self.binds[b].parent;
        }
        self.ast.global(name)
    }

    // -- folding

    fn cv(&self, id: NodeId) -> Option<Val> {
        let n = self.ast.node(id);
        if !n.is_const {
            return None;
        }
        match &n.kind {
            Kind::Nil => Some(Val::Nil),
            Kind::Bool { value } => Some(Val::Bool(*value)),
            Kind::Number { value: Num::F(v) } => Some(Val::Num(*v)),
            Kind::Str { value } => Some(Val::Str(value.clone())),
            _ => None,
        }
    }

    fn const_node(&mut self, v: Val) -> NodeId {
        match v {
            Val::Nil => self.ast.nil(),
            Val::Bool(b) => self.ast.boolean(b),
            Val::Num(n) => self.ast.num(n),
            Val::Str(s) => self.ast.string(s),
        }
    }

    fn bin(
        &mut self,
        mk: fn(NodeId, NodeId) -> Kind,
        fold: fn(&Val, &Val) -> Option<Val>,
        lhs: NodeId,
        rhs: NodeId,
    ) -> NodeId {
        if let (Some(a), Some(b)) = (self.cv(lhs), self.cv(rhs)) {
            if let Some(v) = fold(&a, &b) {
                return self.const_node(v);
            }
        }
        self.ast.add(mk(lhs, rhs))
    }

    fn mk_or(&mut self, l: NodeId, r: NodeId) -> NodeId {
        if let (Some(a), Some(b)) = (self.cv(l), self.cv(r)) {
            let v = if a.truthy() { a } else { b };
            return self.const_node(v);
        }
        self.ast.add(Kind::Or { lhs: l, rhs: r })
    }

    fn mk_and(&mut self, l: NodeId, r: NodeId) -> NodeId {
        if let (Some(a), Some(b)) = (self.cv(l), self.cv(r)) {
            let v = if !a.truthy() { a } else { b };
            return self.const_node(v);
        }
        self.ast.add(Kind::And { lhs: l, rhs: r })
    }

    fn mk_not(&mut self, r: NodeId) -> NodeId {
        if let Some(a) = self.cv(r) {
            return self.const_node(Val::Bool(!a.truthy()));
        }
        self.ast.add(Kind::Not { rhs: r })
    }

    fn mk_neg(&mut self, r: NodeId) -> NodeId {
        if let Some(a) = self.cv(r) {
            if let Some(v) = lua::negate(&a) {
                return self.const_node(v);
            }
        }
        self.ast.add(Kind::Negate { rhs: r })
    }

    fn mk_len(&mut self, r: NodeId) -> NodeId {
        if let Some(a) = self.cv(r) {
            if let Some(v) = lua::len(&a) {
                return self.const_node(v);
            }
        }
        self.ast.add(Kind::Len { rhs: r })
    }

    fn mk_div(&mut self, l: NodeId, r: NodeId) -> NodeId {
        if let (Some(a), Some(b)) = (self.cv(l), self.cv(r)) {
            if !matches!(b, Val::Num(x) if x == 0.0) {
                if let Some(v) = lua::arith(lua::Arith::Div, &a, &b) {
                    return self.const_node(v);
                }
            }
        }
        self.ast.add(Kind::Div { lhs: l, rhs: r })
    }

    fn mk_idiv(&mut self, l: NodeId, r: NodeId) -> NodeId {
        if let (Some(a), Some(b)) = (self.cv(l), self.cv(r)) {
            if !matches!(b, Val::Num(x) if x == 0.0) {
                if let Some(Val::Num(v)) = lua::arith(lua::Arith::Div, &a, &b) {
                    return self.const_node(Val::Num(v.floor()));
                }
            }
        }
        self.ast.add(Kind::IDiv { lhs: l, rhs: r })
    }

    fn add_export(&mut self, name: String, sym: SymId) -> Result<(), Error> {
        if self.export_syms.iter().any(|(n, _)| *n == name) {
            return Err(self.err(&format!("Duplicate exported identifier '{}'", name)));
        }
        self.export_syms.push((name, sym));
        Ok(())
    }

    fn finish_exports(&mut self, body: NodeId) -> Result<(), Error> {
        if self.export_syms.is_empty() {
            return Ok(());
        }
        let stmts = match self.ast.kind(body).clone() {
            Kind::Block { stmts } => stmts,
            _ => return Ok(()),
        };
        if stmts
            .iter()
            .any(|s| matches!(self.ast.kind(*s), Kind::Return { .. }))
        {
            return Err(self.err(
                "Exporting values is not compatible with top-level return (export/return conflict)",
            ));
        }
        let ex = self.ast.fresh_sym();
        let table = self.ast.add(Kind::Table {
            entries: Vec::new(),
        });
        let ld = self.ast.add(Kind::LocalDecl {
            syms: vec![ex],
            exprs: vec![table],
            ids: Vec::new(),
        });
        let mut out = Vec::with_capacity(stmts.len() + self.export_syms.len() + 2);
        out.push(ld);
        out.extend(stmts);
        for (name, sym) in self.export_syms.clone() {
            let base = self.ast.var(ex);
            let key = self.ast.str_expr(&name);
            let lhs = self.ast.add(Kind::AssignIndex {
                base,
                index: key,
                dot: true,
            });
            let rhs = self.ast.var(sym);
            let a = self.ast.add(Kind::Assign {
                lhs: vec![lhs],
                rhs: vec![rhs],
            });
            out.push(a);
        }
        let exv = self.ast.var(ex);
        let ret = self.ast.add(Kind::Return { args: vec![exv] });
        out.push(ret);
        if let Kind::Block { stmts } = &mut self.ast.node_mut(body).kind {
            *stmts = out;
        }
        Ok(())
    }

    // -- entry points

    pub fn parse_top(
        ast: &mut Ast,
        code: &[u8],
        src: SourceId,
        version: LuaVersion,
        allow_internal: bool,
    ) -> Result<NodeId, Error> {
        Self::parse_top_with(ast, code, src, version, allow_internal, false, false)
    }

    pub fn parse_top_with(
        ast: &mut Ast,
        code: &[u8],
        src: SourceId,
        version: LuaVersion,
        allow_internal: bool,
        allow_declarations: bool,
        allow_classes: bool,
    ) -> Result<NodeId, Error> {
        let mut lx = lex::Lexer::new(code, version);
        lx.allow_internal = allow_internal;
        let tokens = lx.scan_all()?;
        ast.warnings.extend(lx.warnings.iter().cloned());
        stacker::grow(32 * 1024 * 1024, || {
            let mut p = Parser::new(ast, tokens, version, src, code);
            p.allow_declarations = allow_declarations;
            p.allow_classes = allow_classes;
            let g = p.push_bind(None);
            let body = p.block(Some(g), None, None)?;
            p.finish_exports(body)?;
            let root = p.ast.top(body);
            p.expect(TokKind::Eof, "")?;
            let span = p.span_off(0, code.len());
            p.ast.fill(root, Some(span));
            crate::bind::analyze(p.ast)?;
            Ok(root)
        })
    }

    pub fn parse_fragment(
        ast: &mut Ast,
        code: &[u8],
        src: SourceId,
        version: LuaVersion,
    ) -> Result<NodeId, Error> {
        let mut lx = lex::Lexer::new(code, version);
        lx.allow_internal = true;
        let tokens = lx.scan_all()?;
        stacker::grow(32 * 1024 * 1024, || {
            let mut p = Parser::new(ast, tokens, version, src, code);
            let g = p.push_bind(None);
            let body = p.block(Some(g), None, None)?;
            let root = p.ast.top(body);
            p.expect(TokKind::Eof, "")?;
            let span = p.span_off(0, code.len());
            p.ast.fill(root, Some(span));
            Ok(root)
        })
    }

    fn block(
        &mut self,
        parent: Option<usize>,
        loop_: Option<NodeId>,
        scope: Option<usize>,
    ) -> Result<NodeId, Error> {
        self.bump()?;
        self.block_depth += 1;
        let r = self.block_inner(parent, loop_, scope);
        self.block_depth -= 1;
        self.drop_depth();
        r
    }

    fn block_inner(
        &mut self,
        parent: Option<usize>,
        loop_: Option<NodeId>,
        scope: Option<usize>,
    ) -> Result<NodeId, Error> {
        let first = self.index;
        let bi = match scope {
            Some(s) => s,
            None => self.push_bind(parent),
        };
        let mut stmts = Vec::new();
        while let Some((s, term)) = self.statement(bi, loop_)? {
            stmts.push(s);
            if term {
                break;
            }
        }
        self.consume(TokKind::Symbol, ";");
        let id = self.ast.block(stmts);
        self.finish(id, first);
        Ok(id)
    }

    fn statement(
        &mut self,
        scope: usize,
        loop_: Option<NodeId>,
    ) -> Result<Option<(NodeId, bool)>, Error> {
        self.bump()?;
        let r = self.statement_inner(scope, loop_);
        self.drop_depth();
        r
    }

    fn continue_is_expression(&self) -> bool {
        let next = match self.peek(1) {
            Some(t) => t,
            None => return false,
        };
        if next.kind == TokKind::Str {
            return true;
        }
        if next.kind != TokKind::Symbol {
            return false;
        }
        if next.text == "<" {
            return self.is(TokKind::Symbol, "<", 2);
        }
        matches!(
            next.text.as_str(),
            "." | "["
                | ":"
                | "("
                | "{"
                | "="
                | ","
                | "+="
                | "-="
                | "*="
                | "/="
                | "//="
                | "%="
                | "^="
                | "..="
        )
    }

    fn statement_inner(
        &mut self,
        scope: usize,
        loop_: Option<NodeId>,
    ) -> Result<Option<(NodeId, bool)>, Error> {
        let mut first = self.index;
        while self.is(TokKind::Symbol, ";", 0) {
            self.index += 1;
            first = self.index;
        }

        if self.version == LuaVersion::LuaU && self.is(TokKind::Symbol, "@", 0) {
            self.skip_attributes()?;
            if self.consume(TokKind::Keyword, "function") {
                let id = self.function_decl(scope, first)?;
                return Ok(Some((id, false)));
            }
            if self.consume(TokKind::Keyword, "local") {
                let id = self.local_stmt(scope, first, false)?;
                return Ok(Some((id, false)));
            }
            if self.consume(TokKind::Ident, "const") {
                let id = self.local_stmt(scope, first, true)?;
                return Ok(Some((id, false)));
            }
            if self.consume(TokKind::Ident, "declare") {
                let id = self.declare_stmt(scope, first)?;
                return Ok(Some((id, false)));
            }
            if self.consume(TokKind::Ident, "export") {
                let id = self.export_stmt(scope, first)?;
                return Ok(Some((id, false)));
            }
            return Err(self.err("Expected a function declaration after attribute"));
        }
        if self.version == LuaVersion::LuaU && self.allow_classes && self.is_class_start() {
            self.ast.class_syntax = true;
            let id = self.class_stmt(scope, first)?;
            return Ok(Some((id, false)));
        }
        if self.version == LuaVersion::LuaU
            && self.is(TokKind::Ident, "const", 0)
            && (self.is_kind(TokKind::Ident, 1) || self.is(TokKind::Keyword, "function", 1))
        {
            self.index += 1;
            let id = self.local_stmt(scope, first, true)?;
            return Ok(Some((id, false)));
        }
        if self.version == LuaVersion::LuaU
            && self.is(TokKind::Ident, "type", 0)
            && (self.is_kind(TokKind::Ident, 1) || self.is(TokKind::Keyword, "function", 1))
        {
            self.index += 1;
            let id = self.type_alias_stmt(scope, first)?;
            return Ok(Some((id, false)));
        }
        if self.version == LuaVersion::LuaU
            && self.is(TokKind::Ident, "export", 0)
            && (self.is_kind(TokKind::Ident, 1)
                || self.is(TokKind::Keyword, "function", 1)
                || self.is(TokKind::Keyword, "local", 1))
        {
            self.index += 1;
            let id = self.export_stmt(scope, first)?;
            return Ok(Some((id, false)));
        }
        if self.version == LuaVersion::LuaU
            && self.allow_declarations
            && self.is(TokKind::Ident, "declare", 0)
            && (self.is_kind(TokKind::Ident, 1) || self.is(TokKind::Keyword, "function", 1))
        {
            self.index += 1;
            let id = self.declare_stmt(scope, first)?;
            return Ok(Some((id, false)));
        }

        if self.consume(TokKind::Keyword, "break") {
            if loop_.is_none() {
                return Err(self.err("the break Statement is only valid inside of loops"));
            }
            let id = self.ast.add(Kind::Break { loop_ });
            self.finish(id, first);
            return Ok(Some((id, true)));
        }

        if self.version == LuaVersion::LuaU
            && self.is(TokKind::Ident, "continue", 0)
            && !self.continue_is_expression()
        {
            if loop_.is_none() {
                return Err(self.err("the continue Statement is only valid inside of loops"));
            }
            self.index += 1;
            let id = self.ast.add(Kind::Continue { loop_ });
            self.finish(id, first);
            return Ok(Some((id, true)));
        }

        if self.consume(TokKind::Keyword, "do") {
            let body = self.block(Some(scope), loop_, None)?;
            self.expect(TokKind::Keyword, "end")?;
            let id = self.ast.add(Kind::Do { body });
            self.finish(id, first);
            return Ok(Some((id, false)));
        }

        if self.consume(TokKind::Keyword, "while") {
            if self.version == LuaVersion::LuaU
                && ((self.is(TokKind::Keyword, "local", 0)) || self.is(TokKind::Ident, "const", 0))
                && self.is_kind(TokKind::Ident, 1)
            {
                let id = self.parse_while_local(scope, first)?;
                return Ok(Some((id, false)));
            }
            let cond = self.expression(scope)?;
            self.expect(TokKind::Keyword, "do")?;
            let id = self.ast.add(Kind::While { body: 0, cond });
            let body = self.block(Some(scope), Some(id), None)?;
            if let Kind::While { body: b, .. } = &mut self.ast.node_mut(id).kind {
                *b = body;
            }
            self.expect(TokKind::Keyword, "end")?;
            self.finish(id, first);
            return Ok(Some((id, false)));
        }

        if self.consume(TokKind::Keyword, "repeat") {
            let rs = self.push_bind(Some(scope));
            let id = self.ast.add(Kind::Repeat { cond: 0, body: 0 });
            let body = self.block(None, Some(id), Some(rs))?;
            self.expect(TokKind::Keyword, "until")?;
            let cond = self.expression(rs)?;
            if let Kind::Repeat { cond: c, body: b } = &mut self.ast.node_mut(id).kind {
                *c = cond;
                *b = body;
            }
            self.finish(id, first);
            return Ok(Some((id, false)));
        }

        if self.consume(TokKind::Keyword, "return") {
            let mut args = Vec::new();
            if !self.is(TokKind::Keyword, "end", 0)
                && !self.is(TokKind::Keyword, "elseif", 0)
                && !self.is(TokKind::Keyword, "else", 0)
                && !self.is(TokKind::Symbol, ";", 0)
                && !self.is_kind(TokKind::Eof, 0)
            {
                args = self.expr_list(scope)?;
            }
            let id = self.ast.add(Kind::Return { args });
            self.finish(id, first);
            return Ok(Some((id, true)));
        }

        if self.consume(TokKind::Keyword, "if") {
            if self.version == LuaVersion::LuaU
                && ((self.is(TokKind::Keyword, "local", 0)) || self.is(TokKind::Ident, "const", 0))
                && self.is_kind(TokKind::Ident, 1)
            {
                let id = self.parse_if_local(scope, loop_, first)?;
                return Ok(Some((id, false)));
            }
            let cond = self.expression(scope)?;
            self.expect(TokKind::Keyword, "then")?;
            let body = self.block(Some(scope), loop_, None)?;
            let mut elseifs = Vec::new();
            while self.consume(TokKind::Keyword, "elseif") {
                let c = self.expression(scope)?;
                self.expect(TokKind::Keyword, "then")?;
                let b = self.block(Some(scope), loop_, None)?;
                elseifs.push(ElseIfStmt { cond: c, body: b });
            }
            let elsebody = if self.consume(TokKind::Keyword, "else") {
                Some(self.block(Some(scope), loop_, None)?)
            } else {
                None
            };
            self.expect(TokKind::Keyword, "end")?;
            let id = self.ast.add(Kind::If {
                cond,
                body,
                elseifs,
                elsebody,
            });
            self.finish(id, first);
            return Ok(Some((id, false)));
        }

        if self.consume(TokKind::Keyword, "function") {
            let id = self.function_decl(scope, first)?;
            return Ok(Some((id, false)));
        }

        if self.consume(TokKind::Keyword, "local") {
            let id = self.local_stmt(scope, first, false)?;
            return Ok(Some((id, false)));
        }

        if self.consume(TokKind::Keyword, "for") {
            let for_tok = self.last().cloned();
            let fs = self.push_bind(Some(scope));
            let ident = self.expect(TokKind::Ident, "")?;
            let name = ident.name().to_string();
            let sym = self.create_sym(fs, &name, &ident);
            self.skip_type_annotation(fs)?;
            if self.consume(TokKind::Symbol, "=") {
                let init = self.expression(scope)?;
                self.expect(TokKind::Symbol, ",")?;
                let fin = self.expression(scope)?;
                let mut inc = self.ast.num(1.0);
                if let Some(t) = &for_tok {
                    let sp = self.span_tok(t);
                    self.ast.node_mut(inc).span = Some(sp);
                }
                if self.consume(TokKind::Symbol, ",") {
                    inc = self.expression(scope)?;
                }
                let id = self.ast.add(Kind::For {
                    sym,
                    init,
                    fin,
                    inc,
                    body: 0,
                    id: 0,
                });
                self.enable(fs, sym);
                self.expect(TokKind::Keyword, "do")?;
                let body = self.block(None, Some(id), Some(fs))?;
                if let Kind::For { body: b, .. } = &mut self.ast.node_mut(id).kind {
                    *b = body;
                }
                self.expect(TokKind::Keyword, "end")?;
                self.finish(id, first);
                return Ok(Some((id, false)));
            }
            let mut syms = vec![sym];
            while self.consume(TokKind::Symbol, ",") {
                let ident = self.expect(TokKind::Ident, "")?;
                let name = ident.name().to_string();
                let s = self.create_sym(fs, &name, &ident);
                syms.push(s);
                self.skip_type_annotation(fs)?;
            }
            self.expect(TokKind::Keyword, "in")?;
            let exprs = self.expr_list(scope)?;
            for s in &syms {
                self.enable(fs, *s);
            }
            self.expect(TokKind::Keyword, "do")?;
            let id = self.ast.add(Kind::ForIn {
                syms,
                exprs,
                body: 0,
                ids: Vec::new(),
            });
            let body = self.block(None, Some(id), Some(fs))?;
            if let Kind::ForIn { body: b, .. } = &mut self.ast.node_mut(id).kind {
                *b = body;
            }
            self.expect(TokKind::Keyword, "end")?;
            let sp = self.span_range(first, self.index as isize - 1);
            self.desugar_for_in(id, sp);
            self.finish(id, first);
            return Ok(Some((id, false)));
        }

        let first_idx = first;
        if let Some(expr) = self.primary_expression(scope)? {
            match self.ast.node(expr).kind.clone() {
                Kind::Call { base, args } => {
                    let id = self.ast.add(Kind::CallStmt { base, args });
                    self.finish(id, first_idx);
                    return Ok(Some((id, false)));
                }
                Kind::PassSelfCall { base, name, args } => {
                    let id = self.ast.add(Kind::PassSelfCallStmt { base, name, args });
                    self.finish(id, first_idx);
                    return Ok(Some((id, false)));
                }
                Kind::Index { .. } | Kind::Var { .. } | Kind::Global { .. } => {
                    self.make_assign_target(expr);
                    self.check_const_target(expr)?;
                    if self.version == LuaVersion::LuaU {
                        let ops = [
                            ("+=", CompoundOp::Add),
                            ("-=", CompoundOp::Sub),
                            ("*=", CompoundOp::Mul),
                            ("/=", CompoundOp::Div),
                            ("//=", CompoundOp::IDiv),
                            ("%=", CompoundOp::Mod),
                            ("^=", CompoundOp::Pow),
                            ("..=", CompoundOp::Concat),
                        ];
                        for (txt, op) in ops {
                            if self.consume(TokKind::Symbol, txt) {
                                let rhs = self.expression(scope)?;
                                let id = self.ast.add(Kind::Compound { op, lhs: expr, rhs });
                                self.finish(id, first_idx);
                                return Ok(Some((id, false)));
                            }
                        }
                    }
                    let mut lhs = vec![expr];
                    while self.consume(TokKind::Symbol, ",") {
                        let e = self.primary_expression(scope)?.ok_or_else(|| {
                            self.err("expected a valid assignment statement lhs part but got nil")
                        })?;
                        if !self.make_assign_target_checked(e)? {
                            let k = kind_label(self.ast.kind(e));
                            return Err(self.err(&format!(
                                "expected a valid assignment statement lhs part but got <{}>",
                                k
                            )));
                        }
                        self.check_const_target(e)?;
                        lhs.push(e);
                    }
                    self.expect(TokKind::Symbol, "=")?;
                    let rhs = self.expr_list(scope)?;
                    let id = self.ast.add(Kind::Assign { lhs, rhs });
                    self.finish(id, first_idx);
                    return Ok(Some((id, false)));
                }
                _ => return Err(self.err("expressions are not valid statements!")),
            }
        }
        Ok(None)
    }

    fn check_const_target(&self, id: NodeId) -> Result<(), Error> {
        if let Kind::AssignVar { sym } = self.ast.node(id).kind {
            if self.const_syms.contains(&sym) {
                let name = self.ast.sym_name(sym);
                return Err(self.err(&format!(
                    "Variable '{}' is constant and may not be reassigned",
                    name
                )));
            }
        }
        Ok(())
    }

    fn make_assign_target(&mut self, id: NodeId) {
        let k = self.ast.node(id).kind.clone();
        let new = match k {
            Kind::Index { base, index, dot } => Some(Kind::AssignIndex { base, index, dot }),
            Kind::Var { sym } => Some(Kind::AssignVar { sym }),
            Kind::Global { name } => Some(Kind::AssignGlobal { name }),
            _ => None,
        };
        if let Some(k) = new {
            self.ast.node_mut(id).kind = k;
        }
    }

    fn make_assign_target_checked(&mut self, id: NodeId) -> Result<bool, Error> {
        let ok = matches!(
            self.ast.node(id).kind,
            Kind::Index { .. } | Kind::Var { .. } | Kind::Global { .. }
        );
        if ok {
            self.make_assign_target(id);
        }
        Ok(ok)
    }

    fn parse_binding_cond(&mut self, scope: usize) -> Result<(String, Token, NodeId, bool), Error> {
        let kw = self.get()?;
        let is_const = kw.kind == TokKind::Ident && kw.text == "const";
        let ident = self.expect(TokKind::Ident, "")?;
        let name = ident.name().to_string();
        self.skip_type_annotation(scope)?;
        self.expect(TokKind::Symbol, "=")?;
        let expr = self.expression(scope)?;
        Ok((name, ident, expr, is_const))
    }

    fn build_if_chain(&mut self, arms: Vec<IfArm>, elsebody: Option<NodeId>, sp: Span) -> NodeId {
        let mut rest_block = elsebody;
        let mut top = None;
        for arm in arms.into_iter().rev() {
            match arm {
                IfArm::Local { sym, expr, body } => {
                    let var = self.ast.var(sym);
                    self.ast.node_mut(var).span = Some(sp);
                    let ifn = self.ast.add(Kind::If {
                        cond: var,
                        body,
                        elseifs: Vec::new(),
                        elsebody: rest_block,
                    });
                    self.ast.node_mut(ifn).span = Some(sp);
                    let ld = self.ast.add(Kind::LocalDecl {
                        syms: vec![sym],
                        exprs: vec![expr],
                        ids: Vec::new(),
                    });
                    self.ast.node_mut(ld).span = Some(sp);
                    let blk = self.ast.block(vec![ld, ifn]);
                    self.ast.node_mut(blk).span = Some(sp);
                    let dn = self.ast.add(Kind::Do { body: blk });
                    self.ast.node_mut(dn).span = Some(sp);
                    rest_block = Some(self.ast.block(vec![dn]));
                    top = Some(dn);
                }
                IfArm::Normal { cond, body } => {
                    let ifn = self.ast.add(Kind::If {
                        cond,
                        body,
                        elseifs: Vec::new(),
                        elsebody: rest_block,
                    });
                    self.ast.node_mut(ifn).span = Some(sp);
                    rest_block = Some(self.ast.block(vec![ifn]));
                    top = Some(ifn);
                }
            }
        }
        top.unwrap_or_else(|| self.ast.block(Vec::new()))
    }

    fn parse_if_local(
        &mut self,
        scope: usize,
        loop_: Option<NodeId>,
        first: usize,
    ) -> Result<NodeId, Error> {
        let mut arms = Vec::new();
        let (name, tok, expr, is_const) = self.parse_binding_cond(scope)?;
        self.expect(TokKind::Keyword, "then")?;
        let bs = self.push_bind(Some(scope));
        let sym = self.declare(bs, &name, &tok);
        if is_const {
            self.const_syms.insert(sym);
        }
        let body = self.block(Some(scope), loop_, Some(bs))?;
        arms.push(IfArm::Local { sym, expr, body });
        loop {
            if !self.consume(TokKind::Keyword, "elseif") {
                break;
            }
            if ((self.is(TokKind::Keyword, "local", 0)) || self.is(TokKind::Ident, "const", 0))
                && self.is_kind(TokKind::Ident, 1)
            {
                let (n, t, e, c) = self.parse_binding_cond(scope)?;
                self.expect(TokKind::Keyword, "then")?;
                let bs = self.push_bind(Some(scope));
                let s = self.declare(bs, &n, &t);
                if c {
                    self.const_syms.insert(s);
                }
                let b = self.block(Some(scope), loop_, Some(bs))?;
                arms.push(IfArm::Local {
                    sym: s,
                    expr: e,
                    body: b,
                });
            } else {
                let cond = self.expression(scope)?;
                self.expect(TokKind::Keyword, "then")?;
                let body = self.block(Some(scope), loop_, None)?;
                arms.push(IfArm::Normal { cond, body });
            }
        }
        let elsebody = if self.consume(TokKind::Keyword, "else") {
            Some(self.block(Some(scope), loop_, None)?)
        } else {
            None
        };
        self.expect(TokKind::Keyword, "end")?;
        let sp = self.span_range(first, self.index as isize - 1);
        Ok(self.build_if_chain(arms, elsebody, sp))
    }

    fn parse_while_local(&mut self, scope: usize, first: usize) -> Result<NodeId, Error> {
        let (name, tok, expr, is_const) = self.parse_binding_cond(scope)?;
        self.expect(TokKind::Keyword, "do")?;
        let id = self.ast.add(Kind::While { cond: 0, body: 0 });
        let bs = self.push_bind(Some(scope));
        let sym = self.declare(bs, &name, &tok);
        if is_const {
            self.const_syms.insert(sym);
        }
        let body = self.block(None, Some(id), Some(bs))?;
        self.expect(TokKind::Keyword, "end")?;
        let sp = self.span_range(first, self.index as isize - 1);
        let t = self.ast.boolean(true);
        self.ast.node_mut(t).span = Some(sp);
        let var = self.ast.var(sym);
        self.ast.node_mut(var).span = Some(self.span_tok(&tok));
        let notx = self.ast.add(Kind::Not { rhs: var });
        self.ast.node_mut(notx).span = Some(sp);
        let brk = self.ast.add(Kind::Break { loop_: Some(id) });
        self.ast.node_mut(brk).span = Some(sp);
        let brk_block = self.ast.block(vec![brk]);
        self.ast.node_mut(brk_block).span = Some(sp);
        let check = self.ast.add(Kind::If {
            cond: notx,
            body: brk_block,
            elseifs: Vec::new(),
            elsebody: None,
        });
        self.ast.node_mut(check).span = Some(sp);
        let ld = self.ast.add(Kind::LocalDecl {
            syms: vec![sym],
            exprs: vec![expr],
            ids: Vec::new(),
        });
        self.ast.node_mut(ld).span = Some(sp);
        let mut stmts = vec![ld, check];
        if let Kind::Block { stmts: b } = &mut self.ast.node_mut(body).kind {
            stmts.append(b);
            *b = stmts;
        }
        if let Kind::While { cond: c, body: b } = &mut self.ast.node_mut(id).kind {
            *c = t;
            *b = body;
        }
        self.ast.node_mut(id).span = Some(sp);
        Ok(id)
    }

    fn parse_if_local_expr(&mut self, scope: usize, start_off: usize) -> Result<NodeId, Error> {
        let mut arms = Vec::new();
        let (name, tok, expr, is_const) = self.parse_binding_cond(scope)?;
        self.expect(TokKind::Keyword, "then")?;
        let bs = self.push_bind(Some(scope));
        let sym = self.declare(bs, &name, &tok);
        if is_const {
            self.const_syms.insert(sym);
        }
        let value = self.expression(bs)?;
        arms.push(IfExprArm::Local { sym, expr, value });
        loop {
            if !self.consume(TokKind::Keyword, "elseif") {
                break;
            }
            if ((self.is(TokKind::Keyword, "local", 0)) || self.is(TokKind::Ident, "const", 0))
                && self.is_kind(TokKind::Ident, 1)
            {
                let (n, t, e, c) = self.parse_binding_cond(scope)?;
                self.expect(TokKind::Keyword, "then")?;
                let bs = self.push_bind(Some(scope));
                let s = self.declare(bs, &n, &t);
                if c {
                    self.const_syms.insert(s);
                }
                let v = self.expression(bs)?;
                arms.push(IfExprArm::Local {
                    sym: s,
                    expr: e,
                    value: v,
                });
            } else {
                let cond = self.expression(scope)?;
                self.expect(TokKind::Keyword, "then")?;
                let value = self.expression(scope)?;
                arms.push(IfExprArm::Normal { cond, value });
            }
        }
        self.expect(TokKind::Keyword, "else")?;
        let else_v = self.expression(scope)?;
        let end_off = self.last().map(|t| t.end).unwrap_or(start_off);
        let sp = self.span_off(start_off, end_off);
        Ok(self.build_if_expr(arms, else_v, sp))
    }

    fn build_if_expr(&mut self, arms: Vec<IfExprArm>, else_v: NodeId, sp: Span) -> NodeId {
        let ret_else = self.ast.add(Kind::Return { args: vec![else_v] });
        self.ast.node_mut(ret_else).span = Some(sp);
        let mut rest = self.ast.block(vec![ret_else]);
        self.ast.node_mut(rest).span = Some(sp);
        let mut body = rest;
        for arm in arms.into_iter().rev() {
            match arm {
                IfExprArm::Local { sym, expr, value } => {
                    let var = self.ast.var(sym);
                    self.ast.node_mut(var).span = Some(sp);
                    let ret = self.ast.add(Kind::Return { args: vec![value] });
                    self.ast.node_mut(ret).span = Some(sp);
                    let tb = self.ast.block(vec![ret]);
                    self.ast.node_mut(tb).span = Some(sp);
                    let ifn = self.ast.add(Kind::If {
                        cond: var,
                        body: tb,
                        elseifs: Vec::new(),
                        elsebody: Some(rest),
                    });
                    self.ast.node_mut(ifn).span = Some(sp);
                    let ld = self.ast.add(Kind::LocalDecl {
                        syms: vec![sym],
                        exprs: vec![expr],
                        ids: Vec::new(),
                    });
                    self.ast.node_mut(ld).span = Some(sp);
                    let blk = self.ast.block(vec![ld, ifn]);
                    self.ast.node_mut(blk).span = Some(sp);
                    rest = blk;
                    body = blk;
                }
                IfExprArm::Normal { cond, value } => {
                    let ret = self.ast.add(Kind::Return { args: vec![value] });
                    self.ast.node_mut(ret).span = Some(sp);
                    let tb = self.ast.block(vec![ret]);
                    self.ast.node_mut(tb).span = Some(sp);
                    let ifn = self.ast.add(Kind::If {
                        cond,
                        body: tb,
                        elseifs: Vec::new(),
                        elsebody: Some(rest),
                    });
                    self.ast.node_mut(ifn).span = Some(sp);
                    let blk = self.ast.block(vec![ifn]);
                    self.ast.node_mut(blk).span = Some(sp);
                    rest = blk;
                    body = blk;
                }
            }
        }
        let (fargs, cargs) = if self.vararg {
            let a = self.ast.vararg();
            self.set_span(a, sp);
            let b = self.ast.vararg();
            self.set_span(b, sp);
            (vec![a], vec![b])
        } else {
            (Vec::new(), Vec::new())
        };
        let f = self.ast.add(Kind::FuncLit { args: fargs, body });
        self.ast.node_mut(f).span = Some(sp);
        let call = self.ast.add(Kind::Call {
            base: f,
            args: cargs,
        });
        self.ast.node_mut(call).span = Some(sp);
        self.ast.node_mut(call).paren = true;
        call
    }

    fn is_class_start(&self) -> bool {
        let is = |n: isize, t: &str| self.is(TokKind::Ident, t, n);
        let id = |n: isize| self.is_kind(TokKind::Ident, n);
        (is(0, "class") && id(1))
            || (is(0, "open") && is(1, "class") && id(2))
            || (self.is(TokKind::Keyword, "local", 0) && is(1, "class") && id(2))
            || (self.is(TokKind::Keyword, "local", 0) && is(1, "open") && is(2, "class") && id(3))
            || (is(0, "const") && is(1, "class") && id(2))
            || (is(0, "const") && is(1, "open") && is(2, "class") && id(3))
            || (is(0, "export") && is(1, "class") && id(2))
            || (is(0, "export") && is(1, "open") && is(2, "class") && id(3))
    }

    fn class_ref_expr(&mut self, scope: usize) -> Result<NodeId, Error> {
        let first = self.index;
        let ident = self.expect(TokKind::Ident, "")?;
        let mut node = self.resolve(scope, ident.name());
        self.ast.node_mut(node).span = Some(self.span_tok(&ident));
        if self.consume(TokKind::Symbol, ".") {
            let name = self.expect(TokKind::Ident, "")?.name().to_string();
            let idx = self.ast.index_str(node, &name);
            self.finish(idx, first);
            node = idx;
        } else if self.consume(TokKind::Symbol, "[") {
            let key = self.expression(scope)?;
            self.expect(TokKind::Symbol, "]")?;
            let idx = self.ast.index_bracket(node, key);
            self.finish(idx, first);
            node = idx;
        }
        Ok(node)
    }

    fn class_stmt(&mut self, scope: usize, first: usize) -> Result<NodeId, Error> {
        let mut modifier = ClassModifier::None;
        if self.consume(TokKind::Keyword, "local") {
            modifier = ClassModifier::Local;
        } else if self.consume(TokKind::Ident, "const") {
            modifier = ClassModifier::Const;
        } else if self.consume(TokKind::Ident, "export") {
            modifier = ClassModifier::Export;
        }
        let mut open = false;
        if self.is(TokKind::Ident, "open", 0) && self.is(TokKind::Ident, "class", 1) {
            self.index += 1;
            open = true;
        }
        self.expect(TokKind::Ident, "class")?;
        let name_tok = self.expect(TokKind::Ident, "")?;
        let name = name_tok.name().to_string();
        let super_ = if self.is(TokKind::Ident, "extends", 0) {
            self.index += 1;
            Some(self.class_ref_expr(scope)?)
        } else {
            None
        };
        let (sym, target) = match modifier {
            ClassModifier::None => {
                let t = self.resolve(scope, &name);
                self.ast.node_mut(t).span = Some(self.span_tok(&name_tok));
                (None, Some(t))
            }
            _ => {
                if modifier == ClassModifier::Export && self.block_depth != 1 {
                    return Err(self.err("'export' may only be applied to top-level statements"));
                }
                let s = self.create_sym(scope, &name, &name_tok);
                self.enable(scope, s);
                (Some(s), None)
            }
        };
        let mut members = Vec::new();
        while !self.is(TokKind::Keyword, "end", 0) && !self.is(TokKind::Eof, "", 0) {
            let mfirst = self.index;
            let mut access = None;
            if self.is(TokKind::Ident, "public", 0) {
                access = Some(ClassAccess::Public);
                self.index += 1;
            } else if self.is(TokKind::Ident, "private", 0) {
                access = Some(ClassAccess::Private);
                self.index += 1;
            }
            if self.consume(TokKind::Keyword, "function") {
                let mname = self.expect(TokKind::Ident, "")?.name().to_string();
                let fs = self.push_bind(Some(scope));
                self.skip_generic_type_list(fs, false)?;
                self.expect(TokKind::Symbol, "(")?;
                let args = self.function_arg_list(fs)?;
                self.expect(TokKind::Symbol, ")")?;
                self.skip_optional_return(fs)?;
                let old_vararg = self.vararg;
                self.vararg = args
                    .iter()
                    .any(|a| matches!(self.ast.node(*a).kind, Kind::Vararg));
                let body = self.block(None, None, Some(fs))?;
                self.expect(TokKind::Keyword, "end")?;
                self.vararg = old_vararg;
                let m = self.ast.add(Kind::ClassMethod {
                    access: access.unwrap_or(ClassAccess::Public),
                    name: mname,
                    args,
                    body,
                });
                self.finish(m, mfirst);
                members.push(m);
            } else if let Some(acc) = access {
                let prop = self.expect(TokKind::Ident, "")?;
                if self.consume(TokKind::Symbol, ":") {
                    self.skip_type(scope)?;
                }
                let p = self.ast.add(Kind::ClassProperty {
                    access: acc,
                    name: prop.name().to_string(),
                });
                self.finish(p, mfirst);
                members.push(p);
            } else {
                return Err(
                    self.err("Only class properties and functions can be declared within a class")
                );
            }
        }
        self.expect(TokKind::Keyword, "end")?;
        if let (ClassModifier::Export, Some(s)) = (modifier, sym) {
            self.add_export(name.clone(), s)?;
        }
        let id = self.ast.add(Kind::Class {
            modifier,
            open,
            name,
            target,
            sym,
            super_,
            members,
        });
        self.finish(id, first);
        Ok(id)
    }

    fn function_decl(&mut self, scope: usize, first: usize) -> Result<NodeId, Error> {
        let (sym, name, indices, pass_self, tok) = self.func_name(scope)?;
        let fs = self.push_bind(Some(scope));
        self.skip_generic_type_list(fs, false)?;
        self.expect(TokKind::Symbol, "(")?;
        let mut args = self.function_arg_list(fs)?;
        self.expect(TokKind::Symbol, ")")?;
        self.skip_optional_return(fs)?;
        let old_vararg = self.vararg;
        self.vararg = args
            .iter()
            .any(|a| matches!(self.ast.node(*a).kind, Kind::Vararg));
        if pass_self {
            let s = self.declare(fs, "self", &tok);
            let v = self.ast.var(s);
            let sp = self.span_tok(&tok);
            self.ast.node_mut(v).span = Some(sp);
            args.insert(0, v);
        }
        let body = self.block(None, None, Some(fs))?;
        self.expect(TokKind::Keyword, "end")?;
        self.vararg = old_vararg;
        let id = self.ast.add(Kind::FuncDecl {
            sym,
            name,
            indices,
            args,
            body,
        });
        self.finish(id, first);
        Ok(id)
    }

    fn local_stmt(&mut self, scope: usize, first: usize, is_const: bool) -> Result<NodeId, Error> {
        if self.consume(TokKind::Keyword, "function") {
            let ident = self.expect(TokKind::Ident, "")?;
            let name = ident.name().to_string();
            let sym = self.declare(scope, &name, &ident);
            if is_const {
                self.const_syms.insert(sym);
            }
            let fs = self.push_bind(Some(scope));
            self.skip_generic_type_list(fs, false)?;
            self.expect(TokKind::Symbol, "(")?;
            let args = self.function_arg_list(fs)?;
            self.expect(TokKind::Symbol, ")")?;
            self.skip_optional_return(fs)?;
            let old_vararg = self.vararg;
            self.vararg = args
                .iter()
                .any(|a| matches!(self.ast.node(*a).kind, Kind::Vararg));
            let body = self.block(None, None, Some(fs))?;
            self.expect(TokKind::Keyword, "end")?;
            self.vararg = old_vararg;
            let id = self.ast.add(Kind::LocalFuncDecl { sym, args, body });
            self.finish(id, first);
            return Ok(id);
        }
        let syms = self.name_list(scope)?;
        let mut exprs = Vec::new();
        if self.consume(TokKind::Symbol, "=") {
            exprs = self.expr_list(scope)?;
        }
        if is_const {
            let enough = !exprs.is_empty()
                && (exprs.len() >= syms.len()
                    || matches!(
                        self.ast.node(*exprs.last().unwrap()).kind,
                        Kind::Call { .. } | Kind::PassSelfCall { .. } | Kind::Vararg
                    ));
            if !enough {
                return Err(self.err("Missing initializer in const declaration"));
            }
            for s in &syms {
                self.const_syms.insert(*s);
            }
        }
        for s in &syms {
            self.enable(scope, *s);
        }
        let ns = syms.len();
        let ne = exprs.len();
        if ne > ns {
            let (l, c) = self.last().map(|t| (t.line, t.col)).unwrap_or((0, 0));
            self.warn_at(
                l,
                c,
                format!(
                    "assigning {} values to {} variable{}",
                    ne,
                    ns,
                    if ns > 1 { "s" } else { "" }
                ),
            );
        } else if ns > ne && ne > 0 {
            let last_kind_is_open = exprs
                .last()
                .map(|e| {
                    matches!(
                        self.ast.node(*e).kind,
                        Kind::Nil | Kind::Call { .. } | Kind::PassSelfCall { .. } | Kind::Vararg
                    )
                })
                .unwrap_or(false);
            if !last_kind_is_open {
                let (l, c) = self.last().map(|t| (t.line, t.col)).unwrap_or((0, 0));
                self.warn_at(
                    l,
                    c,
                    format!(
                        "assigning {} value{} to {} variables initializes extra variables with nil, add a nil value to silence",
                        ne,
                        if ne > 1 { "s" } else { "" },
                        ns
                    ),
                );
            }
        }
        let id = self.ast.add(Kind::LocalDecl {
            syms,
            exprs,
            ids: Vec::new(),
        });
        self.finish(id, first);
        Ok(id)
    }

    fn type_alias_stmt(&mut self, scope: usize, first: usize) -> Result<NodeId, Error> {
        if self.is(TokKind::Keyword, "function", 0) {
            return self.type_function_stmt(scope, first);
        }
        self.expect(TokKind::Ident, "")?;
        self.skip_generic_type_list(scope, true)?;
        self.expect(TokKind::Symbol, "=")?;
        self.skip_type(scope)?;
        Ok(self.nop(first))
    }

    fn type_function_stmt(&mut self, scope: usize, first: usize) -> Result<NodeId, Error> {
        self.expect(TokKind::Keyword, "function")?;
        self.expect(TokKind::Ident, "")?;
        let fs = self.push_bind(Some(scope));
        self.skip_generic_type_list(fs, false)?;
        self.expect(TokKind::Symbol, "(")?;
        if !self.is(TokKind::Symbol, ")", 0) {
            self.function_arg_list(fs)?;
        }
        self.expect(TokKind::Symbol, ")")?;
        self.skip_optional_return(fs)?;
        let old_vararg = self.vararg;
        self.vararg = false;
        self.block(None, None, Some(fs))?;
        self.expect(TokKind::Keyword, "end")?;
        self.vararg = old_vararg;
        Ok(self.nop(first))
    }

    fn export_stmt(&mut self, scope: usize, first: usize) -> Result<NodeId, Error> {
        if self.block_depth != 1 {
            return Err(self.err("'export' may only be applied to top-level statements"));
        }
        if self.consume(TokKind::Ident, "type") {
            return self.type_alias_stmt(scope, first);
        }
        let id = if self.consume(TokKind::Keyword, "local") {
            self.local_stmt(scope, first, false)?
        } else if self.consume(TokKind::Ident, "const") || self.is(TokKind::Keyword, "function", 0)
        {
            self.local_stmt(scope, first, true)?
        } else {
            return Err(self.err("Expected a declaration after 'export'"));
        };
        match self.ast.kind(id).clone() {
            Kind::LocalDecl { syms, .. } => {
                for s in syms {
                    let name = self.ast.sym_name(s).to_string();
                    self.add_export(name, s)?;
                }
            }
            Kind::LocalFuncDecl { sym, .. } => {
                let name = self.ast.sym_name(sym).to_string();
                self.add_export(name, sym)?;
            }
            _ => {}
        }
        Ok(id)
    }

    fn declare_stmt(&mut self, scope: usize, first: usize) -> Result<NodeId, Error> {
        let old_type_attrs = self.type_attrs;
        self.type_attrs = true;
        let r = self.declare_stmt_inner(scope, first);
        self.type_attrs = old_type_attrs;
        r
    }

    fn declare_stmt_inner(&mut self, scope: usize, first: usize) -> Result<NodeId, Error> {
        if self.consume(TokKind::Keyword, "function") {
            self.expect(TokKind::Ident, "")?;
            let ds = self.push_bind(Some(scope));
            self.skip_generic_type_list(ds, false)?;
            self.expect(TokKind::Symbol, "(")?;
            if !self.is(TokKind::Symbol, ")", 0) {
                self.function_arg_list(ds)?;
            }
            self.expect(TokKind::Symbol, ")")?;
            self.skip_optional_return(ds)?;
        } else if self.consume(TokKind::Ident, "extern") {
            loop {
                let t = self.get()?;
                if t.kind == TokKind::Keyword && t.text == "end" {
                    break;
                }
            }
        } else {
            self.expect(TokKind::Ident, "")?;
            self.expect(TokKind::Symbol, ":")?;
            self.skip_type(scope)?;
        }
        Ok(self.nop(first))
    }

    fn func_name(&mut self, scope: usize) -> Result<FuncName, Error> {
        let ident = self.expect(TokKind::Ident, "")?;
        let name = ident.name().to_string();
        let target = self.resolve(scope, &name);
        let sp = self.span_tok(&ident);
        self.ast.node_mut(target).span = Some(sp);
        let (sym, gname) = match self.ast.node(target).kind.clone() {
            Kind::Var { sym } => (Some(sym), None),
            Kind::Global { name } => (None, Some(name)),
            _ => (None, Some(name)),
        };
        let mut indices = Vec::new();
        let mut pass_self = false;
        while self.consume(TokKind::Symbol, ".") {
            indices.push(self.expect(TokKind::Ident, "")?.name().to_string());
        }
        if self.consume(TokKind::Symbol, ":") {
            indices.push(self.expect(TokKind::Ident, "")?.name().to_string());
            pass_self = true;
        }
        Ok((sym, gname, indices, pass_self, ident))
    }

    fn name_list(&mut self, scope: usize) -> Result<Vec<SymId>, Error> {
        let mut out = Vec::new();
        let ident = self.expect(TokKind::Ident, "")?;
        let s = self.create_sym(scope, ident.name(), &ident);
        out.push(s);
        self.skip_type_annotation(scope)?;
        while self.consume(TokKind::Symbol, ",") {
            let ident = self.expect(TokKind::Ident, "")?;
            let s = self.create_sym(scope, ident.name(), &ident);
            out.push(s);
            self.skip_type_annotation(scope)?;
        }
        Ok(out)
    }

    fn primary_expression(&mut self, scope: usize) -> Result<Option<NodeId>, Error> {
        let save = self.index;
        let first = self.index;
        match self.expression_function_call(scope, None) {
            Ok(v) => {
                self.finish_opt(v, first);
                Ok(v)
            }
            Err(_) => {
                self.index = save;
                Ok(None)
            }
        }
    }

    fn expr_list(&mut self, scope: usize) -> Result<Vec<NodeId>, Error> {
        let mut out = vec![self.expression(scope)?];
        while self.consume(TokKind::Symbol, ",") {
            out.push(self.expression(scope)?);
        }
        Ok(out)
    }

    fn expression(&mut self, scope: usize) -> Result<NodeId, Error> {
        self.bump()?;
        let first = self.index;
        let r = self.expression_or(scope);
        self.drop_depth();
        let v = r?;
        self.finish(v, first);
        Ok(v)
    }

    fn expression_or(&mut self, scope: usize) -> Result<NodeId, Error> {
        let first = self.index;
        let lhs = self.expression_and(scope)?;
        if self.consume(TokKind::Keyword, "or") {
            self.bump()?;
            let rhs = self.expression_or(scope);
            self.drop_depth();
            let rhs = rhs?;
            let id = self.mk_or(lhs, rhs);
            self.mark_combined(id, lhs, rhs);
            self.finish(id, first);
            return Ok(id);
        }
        self.finish(lhs, first);
        Ok(lhs)
    }

    fn expression_and(&mut self, scope: usize) -> Result<NodeId, Error> {
        let first = self.index;
        let lhs = self.expression_comparison(scope)?;
        if self.consume(TokKind::Keyword, "and") {
            self.bump()?;
            let rhs = self.expression_and(scope);
            self.drop_depth();
            let rhs = rhs?;
            let id = self.mk_and(lhs, rhs);
            self.mark_combined(id, lhs, rhs);
            self.finish(id, first);
            return Ok(id);
        }
        self.finish(lhs, first);
        Ok(lhs)
    }

    fn expression_comparison(&mut self, scope: usize) -> Result<NodeId, Error> {
        let first = self.index;
        let mut cur = self.expression_strcat(scope)?;
        loop {
            let mut found = false;
            if self.consume(TokKind::Symbol, "<") {
                let lhs = cur;
                let rhs = self.expression_strcat(scope)?;
                cur = self.bin(
                    |l, r| Kind::Lt { lhs: l, rhs: r },
                    |a, b| lua::compare_lt(a, b).map(Val::Bool),
                    lhs,
                    rhs,
                );
                self.mark_combined(cur, lhs, rhs);
                found = true;
            }
            if self.consume(TokKind::Symbol, ">") {
                let lhs = cur;
                let rhs = self.expression_strcat(scope)?;
                cur = self.bin(
                    |l, r| Kind::Gt { lhs: l, rhs: r },
                    |a, b| lua::compare_lt(b, a).map(Val::Bool),
                    lhs,
                    rhs,
                );
                self.mark_combined(cur, lhs, rhs);
                found = true;
            }
            if self.consume(TokKind::Symbol, "<=") {
                let lhs = cur;
                let rhs = self.expression_strcat(scope)?;
                cur = self.bin(
                    |l, r| Kind::Le { lhs: l, rhs: r },
                    |a, b| lua::compare_le(a, b).map(Val::Bool),
                    lhs,
                    rhs,
                );
                self.mark_combined(cur, lhs, rhs);
                found = true;
            }
            if self.consume(TokKind::Symbol, ">=") {
                let lhs = cur;
                let rhs = self.expression_strcat(scope)?;
                cur = self.bin(
                    |l, r| Kind::Ge { lhs: l, rhs: r },
                    |a, b| lua::compare_le(b, a).map(Val::Bool),
                    lhs,
                    rhs,
                );
                self.mark_combined(cur, lhs, rhs);
                found = true;
            }
            if self.consume(TokKind::Symbol, "~=") {
                let lhs = cur;
                let rhs = self.expression_strcat(scope)?;
                cur = self.bin(
                    |l, r| Kind::Ne { lhs: l, rhs: r },
                    |a, b| Some(Val::Bool(!lua::eq(a, b))),
                    lhs,
                    rhs,
                );
                self.mark_combined(cur, lhs, rhs);
                found = true;
            }
            if self.consume(TokKind::Symbol, "==") {
                let lhs = cur;
                let rhs = self.expression_strcat(scope)?;
                cur = self.bin(
                    |l, r| Kind::Eq { lhs: l, rhs: r },
                    |a, b| Some(Val::Bool(lua::eq(a, b))),
                    lhs,
                    rhs,
                );
                self.mark_combined(cur, lhs, rhs);
                found = true;
            }
            if !found {
                break;
            }
        }
        self.finish(cur, first);
        Ok(cur)
    }

    fn expression_strcat(&mut self, scope: usize) -> Result<NodeId, Error> {
        let first = self.index;
        let lhs = self.expression_add_sub(scope)?;
        if self.consume(TokKind::Symbol, "..") {
            self.bump()?;
            let rhs = self.expression_strcat(scope);
            self.drop_depth();
            let rhs = rhs?;
            let id = self.bin(
                |l, r| Kind::Concat { lhs: l, rhs: r },
                lua::concat,
                lhs,
                rhs,
            );
            self.mark_combined(id, lhs, rhs);
            self.finish(id, first);
            return Ok(id);
        }
        self.finish(lhs, first);
        Ok(lhs)
    }

    fn expression_add_sub(&mut self, scope: usize) -> Result<NodeId, Error> {
        let first = self.index;
        let mut cur = self.expression_mul_div_mod(scope)?;
        loop {
            let mut found = false;
            if self.consume(TokKind::Symbol, "+") {
                let rhs = self.expression_mul_div_mod(scope)?;
                let lhs = cur;
                cur = self.bin(
                    |l, r| Kind::Add { lhs: l, rhs: r },
                    |a, b| lua::arith(lua::Arith::Add, a, b),
                    lhs,
                    rhs,
                );
                self.mark_combined(cur, lhs, rhs);
                found = true;
            }
            if self.consume(TokKind::Symbol, "-") {
                let rhs = self.expression_mul_div_mod(scope)?;
                let lhs = cur;
                cur = self.bin(
                    |l, r| Kind::Sub { lhs: l, rhs: r },
                    |a, b| lua::arith(lua::Arith::Sub, a, b),
                    lhs,
                    rhs,
                );
                self.mark_combined(cur, lhs, rhs);
                found = true;
            }
            if !found {
                break;
            }
        }
        self.finish(cur, first);
        Ok(cur)
    }

    fn expression_mul_div_mod(&mut self, scope: usize) -> Result<NodeId, Error> {
        let first = self.index;
        let mut cur = self.expression_unary(scope)?;
        loop {
            let mut found = false;
            if self.consume(TokKind::Symbol, "*") {
                let rhs = self.expression_unary(scope)?;
                let lhs = cur;
                cur = self.bin(
                    |l, r| Kind::Mul { lhs: l, rhs: r },
                    |a, b| lua::arith(lua::Arith::Mul, a, b),
                    lhs,
                    rhs,
                );
                self.mark_combined(cur, lhs, rhs);
                found = true;
            }
            if self.consume(TokKind::Symbol, "/") {
                let rhs = self.expression_unary(scope)?;
                let lhs = cur;
                cur = self.mk_div(lhs, rhs);
                self.mark_combined(cur, lhs, rhs);
                found = true;
            }
            if self.consume(TokKind::Symbol, "//") {
                let rhs = self.expression_unary(scope)?;
                let lhs = cur;
                cur = self.mk_idiv(lhs, rhs);
                self.mark_combined(cur, lhs, rhs);
                found = true;
            }
            if self.consume(TokKind::Symbol, "%") {
                let rhs = self.expression_unary(scope)?;
                let lhs = cur;
                cur = self.bin(
                    |l, r| Kind::Mod { lhs: l, rhs: r },
                    |a, b| lua::arith(lua::Arith::Mod, a, b),
                    lhs,
                    rhs,
                );
                self.mark_combined(cur, lhs, rhs);
                found = true;
            }
            if !found {
                break;
            }
        }
        self.finish(cur, first);
        Ok(cur)
    }

    fn expression_unary(&mut self, scope: usize) -> Result<NodeId, Error> {
        if self.consume(TokKind::Keyword, "not") {
            self.bump()?;
            let rhs = self.expression_unary(scope);
            self.drop_depth();
            return Ok(self.mk_not(rhs?));
        }
        if self.consume(TokKind::Symbol, "#") {
            self.bump()?;
            let rhs = self.expression_unary(scope);
            self.drop_depth();
            return Ok(self.mk_len(rhs?));
        }
        if self.consume(TokKind::Symbol, "-") {
            self.bump()?;
            let rhs = self.expression_unary(scope);
            self.drop_depth();
            return Ok(self.mk_neg(rhs?));
        }
        self.expression_pow(scope)
    }

    fn expression_pow(&mut self, scope: usize) -> Result<NodeId, Error> {
        let first = self.index;
        let lhs = {
            let v = self.table_or_function_literal(scope)?;
            while self.consume(TokKind::Symbol, "::") {
                self.skip_type(scope)?;
            }
            v
        };
        if self.consume(TokKind::Symbol, "^") {
            self.bump()?;
            let rhs = self.expression_unary(scope);
            self.drop_depth();
            let rhs = rhs?;
            let id = self.bin(
                |l, r| Kind::Pow { lhs: l, rhs: r },
                |a, b| lua::arith(lua::Arith::Pow, a, b),
                lhs,
                rhs,
            );
            self.mark_combined(id, lhs, rhs);
            self.finish(id, first);
            return Ok(id);
        }
        self.finish(lhs, first);
        Ok(lhs)
    }

    fn table_or_function_literal(&mut self, scope: usize) -> Result<NodeId, Error> {
        if self.is(TokKind::Symbol, "@", 0) {
            self.skip_attributes()?;
            if self.is(TokKind::Keyword, "function", 0) {
                return self.expression_function_literal(scope);
            }
            return Err(self.err("Expected a function declaration after attribute"));
        }
        if self.is(TokKind::Symbol, "{", 0) {
            return self.table_constructor(scope);
        }
        if self.is(TokKind::Keyword, "function", 0) {
            return self.expression_function_literal(scope);
        }
        self.expression_function_call(scope, None)?
            .ok_or_else(|| self.err("Unexpected Token \"\". Expected a Expression!"))
    }

    fn expression_function_literal(&mut self, parent: usize) -> Result<NodeId, Error> {
        let first = self.index;
        let scope = self.push_bind(Some(parent));
        self.expect(TokKind::Keyword, "function")?;
        self.skip_generic_type_list(scope, false)?;
        self.expect(TokKind::Symbol, "(")?;
        let args = self.function_arg_list(scope)?;
        self.expect(TokKind::Symbol, ")")?;
        self.skip_optional_return(scope)?;
        let old_vararg = self.vararg;
        self.vararg = args
            .iter()
            .any(|a| matches!(self.ast.node(*a).kind, Kind::Vararg));
        let body = self.block(None, None, Some(scope))?;
        self.expect(TokKind::Keyword, "end")?;
        self.vararg = old_vararg;
        let id = self.ast.add(Kind::FuncLit { args, body });
        self.finish(id, first);
        Ok(id)
    }

    fn function_arg_list(&mut self, scope: usize) -> Result<Vec<NodeId>, Error> {
        let mut args = Vec::new();
        if self.consume(TokKind::Symbol, "...") {
            if self.consume(TokKind::Symbol, ":") {
                self.skip_vararg_annotation(scope)?;
            }
            let a = self.ast.vararg();
            if let Some(t) = self.last() {
                let sp = self.span_tok(t);
                self.ast.node_mut(a).span = Some(sp);
            }
            args.push(a);
            return Ok(args);
        }
        if self.is_kind(TokKind::Ident, 0) {
            let ident = self.get()?;
            let name = ident.name().to_string();
            let sym = self.declare(scope, &name, &ident);
            let a = self.ast.var(sym);
            let sp = self.span_tok(&ident);
            self.ast.node_mut(a).span = Some(sp);
            args.push(a);
            self.skip_type_annotation(scope)?;
            while self.consume(TokKind::Symbol, ",") {
                if self.consume(TokKind::Symbol, "...") {
                    if self.consume(TokKind::Symbol, ":") {
                        self.skip_vararg_annotation(scope)?;
                    }
                    let a = self.ast.vararg();
                    if let Some(t) = self.last() {
                        let sp = self.span_tok(t);
                        self.ast.node_mut(a).span = Some(sp);
                    }
                    args.push(a);
                    return Ok(args);
                }
                let ident = self.expect(TokKind::Ident, "")?;
                let name = ident.name().to_string();
                let sym = self.declare(scope, &name, &ident);
                let a = self.ast.var(sym);
                let sp = self.span_tok(&ident);
                self.ast.node_mut(a).span = Some(sp);
                args.push(a);
                self.skip_type_annotation(scope)?;
            }
        }
        Ok(args)
    }

    fn callable_prefix(&self, id: NodeId) -> bool {
        let n = self.ast.node(id);
        n.paren
            || matches!(
                n.kind,
                Kind::Var { .. }
                    | Kind::Global { .. }
                    | Kind::Index { .. }
                    | Kind::Call { .. }
                    | Kind::PassSelfCall { .. }
            )
    }

    fn expression_function_call(
        &mut self,
        scope: usize,
        base: Option<NodeId>,
    ) -> Result<Option<NodeId>, Error> {
        self.bump()?;
        let r = self.expression_function_call_inner(scope, base);
        self.drop_depth();
        r
    }

    fn expression_function_call_inner(
        &mut self,
        scope: usize,
        base: Option<NodeId>,
    ) -> Result<Option<NodeId>, Error> {
        let first = self.index;
        let base = match base {
            Some(b) => Some(b),
            None => self.expression_index(scope, None)?,
        };
        let Some(base_id) = base else {
            return Ok(None);
        };
        if self.is(TokKind::Symbol, "<", 0) && self.is(TokKind::Symbol, "<", 1) {
            self.skip_type_instantiation(scope)?;
        }
        if !self.callable_prefix(base_id) {
            return Ok(Some(base_id));
        }
        let args = if self.is_kind(TokKind::Str, 0) {
            let t = self.get()?;
            let v = vec![self.ast.string(t.bytes().to_vec())];
            let sp = self.span_tok(&t);
            self.ast.node_mut(v[0]).span = Some(sp);
            v
        } else if self.is(TokKind::Symbol, "{", 0) {
            vec![self.table_constructor(scope)?]
        } else if self.consume(TokKind::Symbol, "(") {
            let mut v = Vec::new();
            if !self.is(TokKind::Symbol, ")", 0) {
                v = self.expr_list(scope)?;
            }
            self.expect(TokKind::Symbol, ")")?;
            v
        } else {
            return Ok(Some(base_id));
        };
        let last = self.last().cloned();
        let node = self.ast.add(Kind::Call {
            base: base_id,
            args,
        });
        self.mark_through(node, base_id, last);
        self.finish(node, first);
        if self.is(TokKind::Symbol, ".", 0)
            || self.is(TokKind::Symbol, "[", 0)
            || self.is(TokKind::Symbol, ":", 0)
        {
            return self.expression_index(scope, Some(node));
        }
        if self.is(TokKind::Symbol, "(", 0)
            || self.is(TokKind::Symbol, "{", 0)
            || self.is_kind(TokKind::Str, 0)
        {
            return self.expression_function_call(scope, Some(node));
        }
        Ok(Some(node))
    }

    fn expression_index(
        &mut self,
        scope: usize,
        base: Option<NodeId>,
    ) -> Result<Option<NodeId>, Error> {
        let first = self.index;
        let mut base = match base {
            Some(b) => b,
            None => match self.expression_literal(scope)? {
                Some(b) => b,
                None => return Ok(None),
            },
        };
        while self.consume(TokKind::Symbol, "[") {
            let e = self.expression(scope)?;
            self.expect(TokKind::Symbol, "]")?;
            let last = self.last().cloned();
            let n = self.ast.index_bracket(base, e);
            self.mark_through(n, base, last);
            base = n;
        }
        while self.consume(TokKind::Symbol, ".") {
            let ident = self.expect(TokKind::Ident, "")?;
            let key = self.ast.str_expr(ident.name());
            let sp = self.span_tok(&ident);
            self.ast.node_mut(key).span = Some(sp);
            let n = self.ast.index(base, key);
            self.mark_through(n, base, Some(ident.clone()));
            base = n;
            while self.consume(TokKind::Symbol, "[") {
                let e = self.expression(scope)?;
                self.expect(TokKind::Symbol, "]")?;
                let last = self.last().cloned();
                let n = self.ast.index_bracket(base, e);
                self.mark_through(n, base, last);
                base = n;
            }
        }
        if self.consume(TokKind::Symbol, ":") {
            let name = self.expect(TokKind::Ident, "")?.name().to_string();
            if self.is(TokKind::Symbol, "<", 0) && self.is(TokKind::Symbol, "<", 1) {
                self.skip_type_instantiation(scope)?;
            }
            let args = if self.is_kind(TokKind::Str, 0) {
                let t = self.get()?;
                let v = vec![self.ast.string(t.bytes().to_vec())];
                let sp = self.span_tok(&t);
                self.ast.node_mut(v[0]).span = Some(sp);
                v
            } else if self.is(TokKind::Symbol, "{", 0) {
                vec![self.table_constructor(scope)?]
            } else {
                self.expect(TokKind::Symbol, "(")?;
                let mut v = Vec::new();
                if !self.is(TokKind::Symbol, ")", 0) {
                    v = self.expr_list(scope)?;
                }
                self.expect(TokKind::Symbol, ")")?;
                v
            };
            let last = self.last().cloned();
            let node = self.ast.add(Kind::PassSelfCall { base, name, args });
            self.mark_through(node, base, last);
            self.finish(node, first);
            if self.is(TokKind::Symbol, ".", 0)
                || self.is(TokKind::Symbol, "[", 0)
                || self.is(TokKind::Symbol, ":", 0)
            {
                return self.expression_index(scope, Some(node));
            }
            if self.is(TokKind::Symbol, "(", 0)
                || self.is(TokKind::Symbol, "{", 0)
                || self.is_kind(TokKind::Str, 0)
            {
                return self.expression_function_call(scope, Some(node));
            }
            return Ok(Some(node));
        }
        if self.is(TokKind::Symbol, "(", 0)
            || self.is(TokKind::Symbol, "{", 0)
            || self.is_kind(TokKind::Str, 0)
        {
            return self.expression_function_call(scope, Some(base));
        }
        self.finish(base, first);
        Ok(Some(base))
    }

    fn expression_literal(&mut self, scope: usize) -> Result<Option<NodeId>, Error> {
        if self.is(TokKind::Symbol, "(", 0) {
            let open = self.get()?;
            let expr = self.expression(scope)?;
            let close = self.expect(TokKind::Symbol, ")")?;
            self.ast.node_mut(expr).paren = true;
            let sp = self.span_off(open.start, close.end);
            self.ast.node_mut(expr).span = Some(sp);
            return Ok(Some(expr));
        }
        if self.is_kind(TokKind::Str, 0) {
            let t = self.get()?;
            let id = self.ast.string(t.bytes().to_vec());
            let sp = self.span_tok(&t);
            self.ast.node_mut(id).span = Some(sp);
            return Ok(Some(id));
        }
        if self.is_kind(TokKind::Number, 0) {
            let t = self.get()?;
            let id = self.ast.num(t.num());
            let sp = self.span_tok(&t);
            self.ast.node_mut(id).span = Some(sp);
            return Ok(Some(id));
        }
        if self.consume(TokKind::Keyword, "true") {
            return Ok(Some(self.ast.boolean(true)));
        }
        if self.consume(TokKind::Keyword, "false") {
            return Ok(Some(self.ast.boolean(false)));
        }
        if self.consume(TokKind::Keyword, "nil") {
            return Ok(Some(self.ast.nil()));
        }
        if self.consume(TokKind::Symbol, "...") {
            if !self.vararg {
                return Err(self.err("Cannot use '...' outside of a vararg function"));
            }
            let id = self.ast.vararg();
            if let Some(t) = self.last() {
                let sp = self.span_tok(t);
                self.ast.node_mut(id).span = Some(sp);
            }
            return Ok(Some(id));
        }
        if self.is_kind(TokKind::InterpSimple, 0) {
            let t = self.get()?;
            let id = self.ast.string(t.bytes().to_vec());
            let sp = self.span_tok(&t);
            self.ast.node_mut(id).span = Some(sp);
            return Ok(Some(id));
        }
        if self.is_kind(TokKind::InterpBegin, 0) {
            return Ok(Some(self.interp_string(scope)?));
        }
        if self.is_kind(TokKind::Ident, 0) {
            let ident = self.get()?;
            let name = ident.name().to_string();
            let id = self.resolve(scope, &name);
            let sp = self.span_tok(&ident);
            self.ast.node_mut(id).span = Some(sp);
            return Ok(Some(id));
        }
        // the reference enables this for both versions
        let if_start = self.peek(0).map(|t| t.start).unwrap_or(0);
        if self.consume(TokKind::Keyword, "if") {
            if self.version == LuaVersion::LuaU
                && ((self.is(TokKind::Keyword, "local", 0)) || self.is(TokKind::Ident, "const", 0))
                && self.is_kind(TokKind::Ident, 1)
            {
                return Ok(Some(self.parse_if_local_expr(scope, if_start)?));
            }
            let cond = self.expression(scope)?;
            self.expect(TokKind::Keyword, "then")?;
            let true_v = self.expression(scope)?;
            let mut elseifs = Vec::new();
            while self.consume(TokKind::Keyword, "elseif") {
                let c = self.expression(scope)?;
                self.expect(TokKind::Keyword, "then")?;
                let v = self.expression(scope)?;
                elseifs.push(ElseIfExpr { cond: c, value: v });
            }
            self.expect(TokKind::Keyword, "else")?;
            let false_v = self.expression(scope)?;
            let id = self.ast.add(Kind::IfElse {
                cond,
                true_v,
                elseifs,
                false_v,
            });
            return Ok(Some(id));
        }
        let t = self.peek(0).map(|t| t.text.clone()).unwrap_or_default();
        Err(self.err(&format!(
            "Unexpected Token \"{}\". Expected a Expression!",
            t
        )))
    }

    fn nop(&mut self, first: usize) -> NodeId {
        let id = self.ast.add(Kind::Nop);
        self.finish(id, first);
        id
    }

    fn skip_attr_args(&mut self) -> Result<(), Error> {
        if self.is_kind(TokKind::Str, 0) {
            self.get()?;
            return Ok(());
        }
        let (open, close) = if self.is(TokKind::Symbol, "{", 0) {
            ("{", "}")
        } else if self.is(TokKind::Symbol, "(", 0) {
            ("(", ")")
        } else {
            return Ok(());
        };
        self.get()?;
        let mut depth = 1i32;
        while depth > 0 {
            if self.consume(TokKind::Symbol, open) {
                depth += 1;
            } else if self.consume(TokKind::Symbol, close) {
                depth -= 1;
            } else {
                self.get()?;
            }
        }
        Ok(())
    }

    fn skip_attributes(&mut self) -> Result<(), Error> {
        let mut seen: Vec<String> = Vec::new();
        while self.is(TokKind::Symbol, "@", 0) {
            let at = self.get()?;
            if self.is(TokKind::Symbol, "[", 0) {
                let open = self.peek(0).cloned().unwrap();
                if open.start != at.end {
                    return Err(self.err("Attribute name is missing"));
                }
                self.index += 1;
                if self.is(TokKind::Symbol, "]", 0) {
                    return Err(self.err("Attribute name is missing"));
                }
                loop {
                    let t = self.expect(TokKind::Ident, "")?;
                    let name = t.name().to_string();
                    if !matches!(
                        name.as_str(),
                        "checked" | "native" | "deprecated" | "noinline"
                    ) {
                        return Err(self.err(&format!("Invalid attribute '@{}'", name)));
                    }
                    if seen.iter().any(|x| x == &name) {
                        return Err(self.err(&format!("Cannot duplicate attribute '@{}'", name)));
                    }
                    seen.push(name);
                    self.skip_attr_args()?;
                    if self.consume(TokKind::Symbol, ",") {
                        if self.is(TokKind::Symbol, "]", 0) {
                            return Err(self.err("Expected attribute name after ','"));
                        }
                        continue;
                    }
                    break;
                }
                self.expect(TokKind::Symbol, "]")?;
                continue;
            }
            let t = self
                .peek(0)
                .cloned()
                .ok_or_else(|| self.err("Attribute name is missing"))?;
            if t.kind != TokKind::Ident || t.start != at.end {
                return Err(self.err("Attribute name is missing"));
            }
            let name = t.name().to_string();
            if !matches!(
                name.as_str(),
                "checked" | "native" | "deprecated" | "noinline"
            ) {
                return Err(self.err(&format!("Invalid attribute '@{}'", name)));
            }
            if seen.iter().any(|x| x == &name) {
                return Err(self.err(&format!("Cannot duplicate attribute '@{}'", name)));
            }
            seen.push(name);
            self.index += 1;
        }
        Ok(())
    }

    fn skip_type_annotation(&mut self, scope: usize) -> Result<(), Error> {
        if self.version != LuaVersion::LuaU {
            return Ok(());
        }
        if self.consume(TokKind::Symbol, ":") {
            self.skip_type(scope)?;
        }
        Ok(())
    }

    fn skip_optional_return(&mut self, scope: usize) -> Result<(), Error> {
        if self.version != LuaVersion::LuaU {
            return Ok(());
        }
        if self.consume(TokKind::Symbol, ":") || self.consume(TokKind::Symbol, "->") {
            self.skip_return_type(scope)?;
        }
        Ok(())
    }

    fn skip_type(&mut self, scope: usize) -> Result<(), Error> {
        self.bump()?;
        let r = self.skip_type_inner(scope);
        self.drop_depth();
        r
    }

    fn skip_type_inner(&mut self, scope: usize) -> Result<(), Error> {
        let mut had = false;
        if !(self.is(TokKind::Symbol, "|", 0) || self.is(TokKind::Symbol, "&", 0)) {
            self.skip_type_simple(scope, false)?;
            had = true;
        }
        let mut union = false;
        let mut inter = false;
        loop {
            if self.consume(TokKind::Symbol, "|") {
                self.skip_type_simple(scope, false)?;
                union = true;
                had = true;
            } else if self.consume(TokKind::Symbol, "&") {
                self.skip_type_simple(scope, false)?;
                inter = true;
                had = true;
            } else if self.consume(TokKind::Symbol, "?") {
                union = true;
            } else {
                break;
            }
        }
        if union && inter {
            return Err(self.err("Mixing union and intersection types is not allowed"));
        }
        if !had {
            return Err(self.err("Expected type"));
        }
        Ok(())
    }

    fn skip_type_suffix(&mut self, scope: usize) -> Result<(), Error> {
        loop {
            if self.consume(TokKind::Symbol, "|") || self.consume(TokKind::Symbol, "&") {
                self.skip_type_simple(scope, false)?;
            } else if self.consume(TokKind::Symbol, "?") {
            } else {
                break;
            }
        }
        Ok(())
    }

    fn skip_type_simple(&mut self, scope: usize, allow_pack: bool) -> Result<(), Error> {
        if self.is(TokKind::Symbol, "@", 0) {
            if !self.type_attrs {
                return Err(self.err("attributes are not allowed in declaration context"));
            }
            self.skip_attributes()?;
            return self.skip_function_type(scope, allow_pack);
        }
        if self.consume(TokKind::Keyword, "nil")
            || self.consume(TokKind::Keyword, "true")
            || self.consume(TokKind::Keyword, "false")
        {
            return Ok(());
        }
        if self.is_kind(TokKind::Str, 0) {
            self.get()?;
            return Ok(());
        }
        if self.is_kind(TokKind::InterpBegin, 0) || self.is_kind(TokKind::InterpSimple, 0) {
            return Err(self.err("Interpolated string literals cannot be used as types"));
        }
        if self.consume(TokKind::Keyword, "function") {
            return Err(self.err("Using 'function' as a type annotation is not supported"));
        }
        if self.is_kind(TokKind::Ident, 0) {
            let name = self
                .peek(0)
                .map(|t| t.name().to_string())
                .unwrap_or_default();
            self.get()?;
            if name == "typeof" {
                self.expect(TokKind::Symbol, "(")?;
                self.expression(scope)?;
                self.expect(TokKind::Symbol, ")")?;
                return Ok(());
            }
            if self.consume(TokKind::Symbol, ".") {
                self.expect(TokKind::Ident, "")?;
            }
            if self.is(TokKind::Symbol, "<", 0) {
                self.skip_type_params(scope)?;
            }
            return Ok(());
        }
        if self.is(TokKind::Symbol, "{", 0) {
            return self.skip_type_table(scope);
        }
        if self.is(TokKind::Symbol, "(", 0) || self.is(TokKind::Symbol, "<", 0) {
            return self.skip_function_type(scope, allow_pack);
        }
        Err(self.err("Expected type"))
    }

    fn skip_type_table(&mut self, scope: usize) -> Result<(), Error> {
        self.bump()?;
        let r = self.skip_type_table_inner(scope);
        self.drop_depth();
        r
    }

    fn skip_type_table_inner(&mut self, scope: usize) -> Result<(), Error> {
        self.expect(TokKind::Symbol, "{")?;
        let mut any = false;
        let mut indexer = false;
        while !self.is(TokKind::Symbol, "}", 0) && !self.is_kind(TokKind::Eof, 0) {
            if self.is_kind(TokKind::Ident, 0) && !self.is(TokKind::Symbol, ":", 1) {
                let n = self
                    .peek(0)
                    .map(|t| t.name().to_string())
                    .unwrap_or_default();
                if n == "read" || n == "write" {
                    self.get()?;
                }
            }
            if self.consume(TokKind::Symbol, "[") {
                let string_key = self.is_kind(TokKind::Str, 0) && self.is(TokKind::Symbol, "]", 1);
                if string_key {
                    self.get()?;
                    self.get()?;
                } else {
                    if indexer {
                        return Err(self.err("Cannot have more than one table indexer"));
                    }
                    self.skip_type(scope)?;
                    self.expect(TokKind::Symbol, "]")?;
                }
                self.expect(TokKind::Symbol, ":")?;
                self.skip_type(scope)?;
                if !string_key {
                    indexer = true;
                }
            } else if !(any
                || indexer
                || (self.is_kind(TokKind::Ident, 0) && self.is(TokKind::Symbol, ":", 1)))
            {
                self.skip_type(scope)?;
                break;
            } else {
                self.expect(TokKind::Ident, "")?;
                self.expect(TokKind::Symbol, ":")?;
                self.skip_type(scope)?;
                any = true;
            }
            if self.consume(TokKind::Symbol, ",") || self.consume(TokKind::Symbol, ";") {
                continue;
            }
            break;
        }
        self.expect(TokKind::Symbol, "}")?;
        Ok(())
    }

    fn skip_function_type(&mut self, scope: usize, allow_pack: bool) -> Result<(), Error> {
        self.bump()?;
        let r = self.skip_function_type_inner(scope, allow_pack);
        self.drop_depth();
        r
    }

    fn skip_function_type_inner(&mut self, scope: usize, allow_pack: bool) -> Result<(), Error> {
        if self.is(TokKind::Symbol, "<", 0) {
            self.skip_generic_type_list(scope, false)?;
        }
        self.expect(TokKind::Symbol, "(")?;
        let info = if self.is(TokKind::Symbol, ")", 0) {
            (0usize, false, false)
        } else {
            self.skip_type_list(scope)?
        };
        self.expect(TokKind::Symbol, ")")?;
        let arrow = self.consume(TokKind::Symbol, "->") || self.consume(TokKind::Symbol, ":");
        if arrow {
            return self.skip_return_type(scope);
        }
        if allow_pack {
            return Ok(());
        }
        if info.0 == 1 && !info.1 && !info.2 {
            return Ok(());
        }
        Err(self.err("Expected '->' after function type parameters"))
    }

    fn skip_type_list(&mut self, scope: usize) -> Result<(usize, bool, bool), Error> {
        let mut count = 0usize;
        let mut named = false;
        let mut pack = false;
        loop {
            if self.consume(TokKind::Symbol, "...") {
                pack = true;
                self.skip_type(scope)?;
            } else if self.is_kind(TokKind::Ident, 0) && self.is(TokKind::Symbol, ":", 1) {
                named = true;
                self.get()?;
                self.get()?;
                self.skip_type(scope)?;
            } else if self.is_kind(TokKind::Ident, 0) && self.is(TokKind::Symbol, "...", 1) {
                pack = true;
                self.get()?;
                self.get()?;
            } else {
                self.skip_type(scope)?;
            }
            count += 1;
            if self.consume(TokKind::Symbol, ",") {
                continue;
            }
            break;
        }
        Ok((count, named, pack))
    }

    fn skip_return_type(&mut self, scope: usize) -> Result<(), Error> {
        if self.consume(TokKind::Symbol, "(") {
            if !self.is(TokKind::Symbol, ")", 0) {
                let _ = self.skip_type_list(scope)?;
            }
            self.expect(TokKind::Symbol, ")")?;
            if self.consume(TokKind::Symbol, "->") || self.consume(TokKind::Symbol, ":") {
                self.skip_return_type(scope)?;
            }
            return Ok(());
        }
        if self.is(TokKind::Symbol, "...", 0)
            || (self.is_kind(TokKind::Ident, 0) && self.is(TokKind::Symbol, "...", 1))
        {
            return self.skip_type_pack(scope);
        }
        self.skip_type(scope)
    }

    fn skip_type_pack(&mut self, scope: usize) -> Result<(), Error> {
        if self.consume(TokKind::Symbol, "...") {
            return self.skip_type(scope);
        }
        self.expect(TokKind::Ident, "")?;
        self.expect(TokKind::Symbol, "...")?;
        Ok(())
    }

    fn skip_type_params(&mut self, scope: usize) -> Result<(), Error> {
        self.expect(TokKind::Symbol, "<")?;
        loop {
            if self.is(TokKind::Symbol, ">", 0) {
                break;
            }
            if self.consume(TokKind::Symbol, "...") {
                self.skip_type(scope)?;
            } else if self.is_kind(TokKind::Ident, 0) && self.is(TokKind::Symbol, "...", 1) {
                self.get()?;
                self.get()?;
            } else if self.is(TokKind::Symbol, "(", 0) {
                self.skip_function_type(scope, true)?;
                self.skip_type_suffix(scope)?;
            } else {
                self.skip_type(scope)?;
            }
            if self.consume(TokKind::Symbol, ",") {
                if self.is(TokKind::Symbol, ">", 0) {
                    return Err(self.err("Expected type after ',' but got '>' instead"));
                }
                continue;
            }
            break;
        }
        self.expect(TokKind::Symbol, ">")?;
        Ok(())
    }

    fn skip_generic_type_list(&mut self, scope: usize, defaults: bool) -> Result<(), Error> {
        if self.version != LuaVersion::LuaU {
            return Ok(());
        }
        if !self.consume(TokKind::Symbol, "<") {
            return Ok(());
        }
        if self.is(TokKind::Symbol, ">", 0) {
            return Err(self.err("Expected a generic type name"));
        }
        let mut seen_pack = false;
        let mut seen_default = false;
        loop {
            if self.is(TokKind::Symbol, ">", 0) {
                break;
            }
            self.expect(TokKind::Ident, "")?;
            let is_pack = self.consume(TokKind::Symbol, "...");
            if is_pack {
                seen_pack = true;
            } else if seen_pack {
                return Err(self.err("Generic types come before generic type packs"));
            }
            if defaults && self.consume(TokKind::Symbol, "=") {
                seen_default = true;
                if is_pack {
                    self.skip_type_pack(scope)?;
                } else {
                    self.skip_type(scope)?;
                }
            } else if seen_default {
                return Err(self.err("Expected default type after type name"));
            }
            if self.consume(TokKind::Symbol, ",") {
                if self.is(TokKind::Symbol, ">", 0) {
                    return Err(self.err("Expected type after ',' but got '>' instead"));
                }
                continue;
            }
            break;
        }
        self.expect(TokKind::Symbol, ">")?;
        Ok(())
    }

    fn skip_type_instantiation(&mut self, scope: usize) -> Result<(), Error> {
        if self.version != LuaVersion::LuaU {
            return Ok(());
        }
        self.expect(TokKind::Symbol, "<")?;
        self.skip_type_params(scope)?;
        self.expect(TokKind::Symbol, ">")?;
        Ok(())
    }

    fn skip_vararg_annotation(&mut self, scope: usize) -> Result<(), Error> {
        if self.is_kind(TokKind::Ident, 0) && self.is(TokKind::Symbol, "...", 1) {
            self.get()?;
            self.get()?;
            return Ok(());
        }
        self.skip_type(scope)
    }

    fn set_span(&mut self, id: NodeId, sp: Span) {
        self.ast.node_mut(id).span = Some(sp);
    }

    fn generalized_iter(&mut self, expr: NodeId, sp: Span) -> NodeId {
        let x_sym = self.ast.sym("x");
        let mt_sym = self.ast.sym("mt");
        let it_sym = self.ast.sym("it");

        let va = self.ast.vararg();
        self.set_span(va, sp);
        let x = self.ast.var(x_sym);
        self.set_span(x, sp);
        let mt = self.ast.var(mt_sym);
        self.set_span(mt, sp);
        let it = self.ast.var(it_sym);
        self.set_span(it, sp);

        let g_type = self.ast.global("type");
        self.set_span(g_type, sp);
        let g_meta = self.ast.global("getmetatable");
        self.set_span(g_meta, sp);
        let g_next = self.ast.global("next");
        self.set_span(g_next, sp);
        let k_iter = self.ast.str_expr("__iter");
        self.set_span(k_iter, sp);
        let k_table = self.ast.str_expr("table");
        self.set_span(k_table, sp);
        let nil = self.ast.nil();
        self.set_span(nil, sp);

        let ld_x = self.ast.add(Kind::LocalDecl {
            syms: vec![x_sym],
            exprs: vec![va],
            ids: Vec::new(),
        });
        self.set_span(ld_x, sp);

        let meta = self.ast.add(Kind::Call {
            base: g_meta,
            args: vec![x],
        });
        self.set_span(meta, sp);
        let ld_mt = self.ast.add(Kind::LocalDecl {
            syms: vec![mt_sym],
            exprs: vec![meta],
            ids: Vec::new(),
        });
        self.set_span(ld_mt, sp);

        let idx = self.ast.index(mt, k_iter);
        self.set_span(idx, sp);
        let cond_it = self.ast.add(Kind::And { lhs: mt, rhs: idx });
        self.set_span(cond_it, sp);
        let ld_it = self.ast.add(Kind::LocalDecl {
            syms: vec![it_sym],
            exprs: vec![cond_it],
            ids: Vec::new(),
        });
        self.set_span(ld_it, sp);

        let ne = self.ast.add(Kind::Ne { lhs: it, rhs: nil });
        self.set_span(ne, sp);
        let call_it = self.ast.add(Kind::Call {
            base: it,
            args: vec![x],
        });
        self.set_span(call_it, sp);
        let r1 = self.ast.sym("r1");
        let r2 = self.ast.sym("r2");
        let r3 = self.ast.sym("r3");
        let ld_r = self.ast.add(Kind::LocalDecl {
            syms: vec![r1, r2, r3],
            exprs: vec![call_it],
            ids: Vec::new(),
        });
        self.set_span(ld_r, sp);
        let r1v = self.ast.var(r1);
        self.set_span(r1v, sp);
        let eq_nil = self.ast.add(Kind::Eq { lhs: r1v, rhs: nil });
        self.set_span(eq_nil, sp);
        let err_g = self.ast.global("error");
        self.set_span(err_g, sp);
        let emsg = self.ast.str_expr("attempt to call a nil value");
        self.set_span(emsg, sp);
        let ecall = self.ast.call_stmt(err_g, vec![emsg]);
        self.set_span(ecall, sp);
        let eblk = self.ast.block(vec![ecall]);
        self.set_span(eblk, sp);
        let eif = self.ast.add(Kind::If {
            cond: eq_nil,
            body: eblk,
            elseifs: Vec::new(),
            elsebody: None,
        });
        self.set_span(eif, sp);
        let r2v = self.ast.var(r2);
        self.set_span(r2v, sp);
        let r3v = self.ast.var(r3);
        self.set_span(r3v, sp);
        let ret_it = self.ast.add(Kind::Return {
            args: vec![r1v, r2v, r3v],
        });
        self.set_span(ret_it, sp);
        let blk_it = self.ast.block(vec![ld_r, eif, ret_it]);
        self.set_span(blk_it, sp);
        let if_it = self.ast.add(Kind::If {
            cond: ne,
            body: blk_it,
            elseifs: Vec::new(),
            elsebody: None,
        });
        self.set_span(if_it, sp);

        let ty = self.ast.add(Kind::Call {
            base: g_type,
            args: vec![x],
        });
        self.set_span(ty, sp);
        let eq = self.ast.add(Kind::Eq {
            lhs: ty,
            rhs: k_table,
        });
        self.set_span(eq, sp);
        let ret_next = self.ast.add(Kind::Return {
            args: vec![g_next, x, nil],
        });
        self.set_span(ret_next, sp);
        let blk_next = self.ast.block(vec![ret_next]);
        self.set_span(blk_next, sp);
        let if_next = self.ast.add(Kind::If {
            cond: eq,
            body: blk_next,
            elseifs: Vec::new(),
            elsebody: None,
        });
        self.set_span(if_next, sp);

        let va2 = self.ast.vararg();
        self.set_span(va2, sp);
        let ret_va = self.ast.add(Kind::Return { args: vec![va2] });
        self.set_span(ret_va, sp);

        let body = self
            .ast
            .block(vec![ld_x, ld_mt, ld_it, if_it, if_next, ret_va]);
        self.set_span(body, sp);
        let arg_va = self.ast.vararg();
        self.set_span(arg_va, sp);
        let func = self.ast.add(Kind::FuncLit {
            args: vec![arg_va],
            body,
        });
        self.set_span(func, sp);
        let call = self.ast.add(Kind::Call {
            base: func,
            args: vec![expr],
        });
        self.set_span(call, sp);
        call
    }

    fn desugar_for_in(&mut self, id: NodeId, sp: Span) {
        if self.version != LuaVersion::LuaU {
            return;
        }
        let expr = match &self.ast.node(id).kind {
            Kind::ForIn { exprs, .. } if exprs.len() == 1 => exprs[0],
            _ => return,
        };
        if let Kind::Call { base, .. } = self.ast.kind(expr) {
            let name = match self.ast.kind(*base) {
                Kind::Global { name } => Some(name.as_str()),
                Kind::Var { sym } => Some(self.ast.sym_name(*sym)),
                _ => None,
            };
            if matches!(name, Some("pairs") | Some("ipairs")) {
                return;
            }
        }
        let call = self.generalized_iter(expr, sp);
        if let Kind::ForIn { exprs, .. } = &mut self.ast.node_mut(id).kind {
            *exprs = vec![call];
        }
    }

    fn interp_string(&mut self, scope: usize) -> Result<NodeId, Error> {
        let first = self.get()?;
        let start_off = first.start;
        let mut parts = vec![first.bytes().to_vec()];
        let mut exprs = Vec::new();
        let end_off;
        loop {
            exprs.push(self.expression(scope)?);
            let t = self
                .peek(0)
                .cloned()
                .ok_or_else(|| self.err("Malformed interpolated string, expected '}'"))?;
            match t.kind {
                TokKind::InterpMid => {
                    self.index += 1;
                    parts.push(t.bytes().to_vec());
                }
                TokKind::InterpEnd => {
                    self.index += 1;
                    parts.push(t.bytes().to_vec());
                    end_off = t.end;
                    break;
                }
                _ => return Err(self.err("Malformed interpolated string, expected '}' or '`'")),
            }
        }
        let mut fmt = Vec::new();
        for (i, part) in parts.iter().enumerate() {
            for &b in part {
                if b == b'%' {
                    fmt.push(b'%');
                }
                fmt.push(b);
            }
            if i + 1 < parts.len() {
                fmt.extend_from_slice(b"%*");
            }
        }
        let fstr = self.ast.string(fmt);
        let call = self.ast.add(Kind::PassSelfCall {
            base: fstr,
            name: "format".to_string(),
            args: exprs,
        });
        let sp = self.span_off(start_off, end_off);
        for n in [fstr, call] {
            self.ast.node_mut(n).span = Some(sp);
        }
        Ok(call)
    }

    fn table_constructor(&mut self, scope: usize) -> Result<NodeId, Error> {
        let first = self.index;
        let mut entries = Vec::new();
        self.expect(TokKind::Symbol, "{")?;
        while !self.consume(TokKind::Symbol, "}") {
            let entry_start = self.index;
            let entry = if self.consume(TokKind::Symbol, "[") {
                let key = self.expression(scope)?;
                self.expect(TokKind::Symbol, "]")?;
                self.expect(TokKind::Symbol, "=")?;
                let value = self.expression(scope)?;
                let e = self.ast.add(Kind::KeyedEntry { key, value });
                let sp = self.span_range(entry_start, self.index as isize - 1);
                self.ast.node_mut(e).span = Some(sp);
                e
            } else if self.is_kind(TokKind::Ident, 0) && self.is(TokKind::Symbol, "=", 1) {
                let ident = self.get()?;
                let key = self.ast.str_expr(ident.name());
                let sp = self.span_tok(&ident);
                self.ast.node_mut(key).span = Some(sp);
                self.expect(TokKind::Symbol, "=")?;
                let value = self.expression(scope)?;
                let e = self.ast.add(Kind::KeyedEntry { key, value });
                let sp = self.span_range(entry_start, self.index as isize - 1);
                self.ast.node_mut(e).span = Some(sp);
                e
            } else {
                let value = self.expression(scope)?;
                let e = self.ast.add(Kind::TableEntry { value });
                let sp = self.span_range(entry_start, self.index as isize - 1);
                self.ast.node_mut(e).span = Some(sp);
                e
            };
            entries.push(entry);
            if !self.consume(TokKind::Symbol, ";")
                && !self.consume(TokKind::Symbol, ",")
                && !self.is(TokKind::Symbol, "}", 0)
            {
                return Err(self.err("expected a \";\" or a \",\""));
            }
        }
        let id = self.ast.add(Kind::Table { entries });
        self.finish(id, first);
        Ok(id)
    }
}

fn kind_label(k: &Kind) -> &'static str {
    match k {
        Kind::Nil => "NilExpression",
        Kind::Var { .. } => "VariableExpression",
        Kind::Global { .. } => "GlobalVariableExpression",
        Kind::Call { .. } => "FunctionCallExpression",
        _ => "Expression",
    }
}
