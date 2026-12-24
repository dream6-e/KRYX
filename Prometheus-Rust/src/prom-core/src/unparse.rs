// lua code generation, ported from unparser.lua. includes the source map tag pass.

use crate::ast::*;
use crate::bind;
use crate::lex::{conventions, escape, LuaVersion, TokKind, Token};
use crate::names::sanitize_rename;
use crate::num;
use crate::rng::Rng;
use crate::sourcemap::SourceMap;
use crate::Error;

fn is_ident_byte(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

pub struct Unparser {
    pub version: LuaVersion,
    pub pretty: bool,
    pub source_map: bool,
    pub include_sources: bool,
    pub line_preserve: bool,
    pub line_mode: bool,
    pub semicolons: bool,
    /// chance to write `local x = (1)` / `local x = (nil)` instead of `local x = 1`
    pub literal_parens: f64,
    line_cursor: u32,
    spans: Vec<Span>,
}

impl Unparser {
    pub fn new(
        version: LuaVersion,
        pretty: bool,
        source_map: bool,
        include_sources: bool,
    ) -> Unparser {
        Unparser {
            version,
            pretty,
            source_map,
            include_sources,
            line_preserve: false,
            line_mode: false,
            semicolons: true,
            literal_parens: 0.2,
            line_cursor: 1,
            spans: Vec::new(),
        }
    }

    pub fn is_valid_identifier(&self, s: &str) -> bool {
        let b = s.as_bytes();
        if b.is_empty() {
            return false;
        }
        if b[0].is_ascii_digit() {
            return false;
        }
        if !b.iter().all(|c| is_ident_byte(*c)) {
            return false;
        }
        !conventions(self.version).keywords.contains(&s)
    }

    fn is_ident_lookup(&self, c: u8) -> bool {
        is_ident_byte(c)
    }

    fn is_number_char(&self, c: u8) -> bool {
        c.is_ascii_digit()
    }

    // -- whitespace helpers

    fn edge(&self, text: &str, last: bool) -> u8 {
        let bytes = text.as_bytes();
        if !self.source_map {
            if bytes.is_empty() {
                return 0;
            }
            return if last {
                bytes[bytes.len() - 1]
            } else {
                bytes[0]
            };
        }
        let mut t: Vec<u8> = bytes.to_vec();
        loop {
            let mut changed = false;
            if last {
                if t.last() == Some(&0) {
                    let end = t.len() - 1;
                    if let Some(p) = t[..end].iter().rposition(|x| *x == 0) {
                        t.truncate(p);
                        changed = true;
                    }
                }
            } else if t.first() == Some(&0) {
                if let Some(end) = t[1..].iter().position(|x| *x == 0) {
                    t.drain(..end + 2);
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        if t.is_empty() {
            0
        } else if last {
            t[t.len() - 1]
        } else {
            t[0]
        }
    }

    fn ws_if(&self, following: &str, ws: Option<&str>) -> String {
        if self.pretty || self.is_ident_lookup(self.edge(following, false)) {
            ws.unwrap_or(" ").to_string()
        } else {
            String::new()
        }
    }

    fn ws_if2(&self, leading: &str, ws: Option<&str>) -> String {
        if self.pretty || self.is_ident_lookup(self.edge(leading, true)) {
            ws.unwrap_or(" ").to_string()
        } else {
            String::new()
        }
    }

    fn opt_ws(&self, ws: Option<&str>) -> String {
        if self.pretty {
            ws.unwrap_or(" ").to_string()
        } else {
            String::new()
        }
    }

    fn space(&self) -> &'static str {
        " "
    }

    // a block that closes right after another block closes (`end end end`):
    // put a `;` between the ends instead of a space, so runs of nested `end`s
    // stay separated the same way statements are
    fn end_sep(&self, out: &str, leading: &str, tabs: usize) -> String {
        let sep = self.ws_if2(leading, Some(&self.tabs(tabs, true)));
        if !self.pretty && sep == " " && out.ends_with("end") {
            ";".to_string()
        } else {
            sep
        }
    }

    fn tabs(&self, i: usize, needed: bool) -> String {
        if self.pretty {
            "\t".repeat(i)
        } else if needed {
            " ".into()
        } else {
            String::new()
        }
    }

    fn newline(&self, needed: bool) -> String {
        if self.pretty {
            "\n".into()
        } else if needed {
            " ".into()
        } else {
            String::new()
        }
    }

    fn line_pad(&mut self, ast: &Ast, node: NodeId) -> String {
        if !self.line_preserve {
            return String::new();
        }
        let Some(sp) = ast.node(node).span else {
            return String::new();
        };
        if ast.sources[sp.source as usize].internal {
            return String::new();
        }
        if sp.start_line > self.line_cursor {
            let n = (sp.start_line - self.line_cursor) as usize;
            self.line_cursor = sp.start_line;
            "
"
            .repeat(n)
        } else {
            String::new()
        }
    }

    fn tag(&mut self, text: String, node: NodeId, ast: &Ast) -> String {
        if !self.source_map {
            return text;
        }
        let span = ast.node(node).span.expect("Missing source span");
        self.spans.push(span);
        let id = self.spans.len();
        format!("\0{}\0{}\0/\0", id, text)
    }

    // -- entry

    pub fn unparse(
        &mut self,
        ast: &mut Ast,
        rng: &mut Rng,
    ) -> Result<(String, Option<SourceMap>), Error> {
        if !matches!(ast.node(ast.root).kind, Kind::Top { .. }) {
            return Err(Error::General(
                "Unparser:unparse expects a TopNode as first argument".into(),
            ));
        }
        bind::analyze(ast)?;
        sanitize_rename(ast, conventions(self.version).keywords);
        let root = ast.root;
        let body = match ast.node(root).kind {
            Kind::Top { body } => body,
            _ => unreachable!(),
        };
        if self.source_map {
            let gs = ast.generated_span("unparser");
            ast.fill(root, Some(gs));
            self.spans.clear();
            let tagged = self.block(ast, body, None, rng)?;
            let (code, map) = render(
                &tagged,
                &self.spans,
                self.version,
                self.include_sources,
                ast,
            )?;
            return Ok((code, Some(map)));
        }
        let out = self.block(ast, body, None, rng)?;
        Ok((out, None))
    }

    fn block(
        &mut self,
        ast: &mut Ast,
        id: NodeId,
        tabbing: Option<usize>,
        rng: &mut Rng,
    ) -> Result<String, Error> {
        let stmts = match ast.node(id).kind.clone() {
            Kind::Block { stmts } => stmts,
            _ => Vec::new(),
        };
        if stmts.is_empty() {
            let out = self.space().to_string();
            return Ok(self.tag(out, id, ast));
        }
        // Statements are closed with an explicit `;` instead of being kept
        // apart by whitespace: `a=1;b=2` instead of `a=1 b=2`. The last
        // statement of a block needs nothing after it, and a statement that
        // starts with `(` is then never read as a call on the one before it.
        let mut codes: Vec<(String, NodeId)> = Vec::new();
        for s in stmts.iter() {
            if matches!(ast.node(*s).kind, Kind::Nop) {
                continue;
            }
            let pad = self.line_pad(ast, *s);
            let mut code = self.statement(ast, *s, tabbing, rng)?;
            if self.line_preserve {
                self.line_cursor += code.matches('\n').count() as u32;
                code = format!("{}{}", pad, code);
            }
            codes.push((code, *s));
        }
        let count = codes.len();
        let mut out = String::new();
        let mut prev = String::new();
        for (i, (mut code, node)) in codes.into_iter().enumerate() {
            let is_last = i + 1 == count;
            if self.pretty {
                if i > 0 {
                    out.push('\n');
                }
                out.push_str(&code);
                out.push_str(&self.tag(";".into(), node, ast));
                prev = code;
                continue;
            }
            if self.semicolons {
                if i > 0 && self.line_mode {
                    out.push('\n');
                }
                out.push_str(&code);
                if !is_last {
                    out.push_str(&self.tag(";".into(), node, ast));
                }
                prev = code;
                continue;
            }
            // `Semicolons = false`: fall back to whitespace separated
            // statements, with a `;` only where the next statement starts with
            // `(` (otherwise it would read as a call on the previous one).
            if !out.is_empty() {
                if self.edge(&code, false) == b'(' {
                    code = self.tag(";".into(), node, ast) + &code;
                } else if self.line_mode {
                    out.push('\n');
                } else {
                    let inner = self.ws_if(&code, Some(&self.newline(true)));
                    out.push_str(&self.ws_if2(&prev, Some(&inner)));
                }
            }
            out.push_str(&code);
            prev = code;
        }
        Ok(self.tag(out, id, ast))
    }

    fn unparse_args(
        &mut self,
        ast: &mut Ast,
        args: &[NodeId],
        tabbing: Option<usize>,
        rng: &mut Rng,
    ) -> Result<String, Error> {
        let mut out = String::new();
        for (i, a) in args.iter().enumerate() {
            if i > 0 {
                out.push(',');
                out.push_str(&self.opt_ws(None));
            }
            out.push_str(&self.expression(ast, *a, tabbing, rng)?);
        }
        Ok(out)
    }

    fn statement(
        &mut self,
        ast: &mut Ast,
        id: NodeId,
        tabbing: Option<usize>,
        rng: &mut Rng,
    ) -> Result<String, Error> {
        let tabs = tabbing.map(|t| t + 1).unwrap_or(0);
        let kind = ast.node(id).kind.clone();
        let mut out = String::new();
        match kind {
            Kind::Continue { .. } => out.push_str("continue"),
            Kind::Break { .. } => out.push_str("break"),
            Kind::Do { body } => {
                let body_code = self.block(ast, body, Some(tabs), rng)?;
                out.push_str("do");
                out.push_str(&self.ws_if(&body_code, Some(&self.newline(true))));
                out.push_str(&body_code);
                out.push_str(&self.newline(false));
                let sep = self.end_sep(&out, &body_code, tabs);
                out.push_str(&sep);
                out.push_str("end");
            }
            Kind::While { body, cond } => {
                let expr = self.expression(ast, cond, Some(tabs), rng)?;
                let body_code = self.block(ast, body, Some(tabs), rng)?;
                out.push_str("while");
                out.push_str(&self.ws_if(&expr, None));
                out.push_str(&expr);
                out.push_str(&self.ws_if2(&expr, None));
                out.push_str("do");
                out.push_str(&self.ws_if(&body_code, Some(&self.newline(true))));
                out.push_str(&body_code);
                out.push_str(&self.newline(false));
                let sep = self.end_sep(&out, &body_code, tabs);
                out.push_str(&sep);
                out.push_str("end");
            }
            Kind::Repeat { cond, body } => {
                let expr = self.expression(ast, cond, Some(tabs), rng)?;
                let body_code = self.block(ast, body, Some(tabs), rng)?;
                out.push_str("repeat");
                out.push_str(&self.ws_if(&body_code, Some(&self.newline(true))));
                out.push_str(&body_code);
                let indent = self.newline(false) + &self.tabs(tabs, true);
                out.push_str(&self.ws_if2(&body_code, Some(&indent)));
                out.push_str("until");
                out.push_str(&self.ws_if(&expr, None));
                out.push_str(&expr);
            }
            Kind::For {
                sym,
                init,
                fin,
                inc,
                body,
                ..
            } => {
                let body_code = self.block(ast, body, Some(tabs), rng)?;
                let name = ast.sym_name(sym).to_string();
                out.push_str("for");
                out.push_str(self.space());
                out.push_str(&name);
                out.push_str(&self.opt_ws(None));
                out.push('=');
                out.push_str(&self.opt_ws(None));
                out.push_str(&self.expression(ast, init, Some(tabs), rng)?);
                out.push(',');
                out.push_str(&self.opt_ws(None));
                out.push_str(&self.expression(ast, fin, Some(tabs), rng)?);
                out.push(',');
                out.push_str(&self.opt_ws(None));
                let inc_code = self.expression(ast, inc, Some(tabs), rng)?;
                out.push_str(&inc_code);
                out.push_str(&self.ws_if2(&inc_code, None));
                out.push_str("do");
                out.push_str(&self.ws_if(&body_code, Some(&self.newline(true))));
                out.push_str(&body_code);
                out.push_str(&self.newline(false));
                let sep = self.end_sep(&out, &body_code, tabs);
                out.push_str(&sep);
                out.push_str("end");
            }
            Kind::ForIn {
                syms, exprs, body, ..
            } => {
                out.push_str("for");
                out.push_str(self.space());
                for (i, s) in syms.iter().enumerate() {
                    if i != 0 {
                        out.push(',');
                        out.push_str(&self.opt_ws(None));
                    }
                    out.push_str(ast.sym_name(*s));
                }
                out.push_str(self.space());
                out.push_str("in");
                if let Some(e) = exprs.first() {
                    let ec = self.expression(ast, *e, Some(tabs), rng)?;
                    out.push_str(&self.ws_if(&ec, None));
                    out.push_str(&ec);
                }
                for e in exprs.iter().skip(1) {
                    let ec = self.expression(ast, *e, Some(tabs), rng)?;
                    out.push(',');
                    out.push_str(&self.opt_ws(None));
                    out.push_str(&ec);
                }
                let loop_ws = self.ws_if2(&out, None);
                out.push_str(&loop_ws);
                let body_code = self.block(ast, body, Some(tabs), rng)?;
                out.push_str("do");
                out.push_str(&self.ws_if(&body_code, Some(&self.newline(true))));
                out.push_str(&body_code);
                out.push_str(&self.newline(false));
                let sep = self.end_sep(&out, &body_code, tabs);
                out.push_str(&sep);
                out.push_str("end");
            }
            Kind::If {
                cond,
                body,
                elseifs,
                elsebody,
            } => {
                let expr = self.expression(ast, cond, Some(tabs), rng)?;
                let body_code = self.block(ast, body, Some(tabs), rng)?;
                out.push_str("if");
                out.push_str(&self.ws_if(&expr, None));
                out.push_str(&expr);
                out.push_str(&self.ws_if2(&expr, None));
                out.push_str("then");
                out.push_str(&self.ws_if(&body_code, Some(&self.newline(true))));
                out.push_str(&body_code);
                let mut last_body = body_code;
                for e in &elseifs {
                    let ec = self.expression(ast, e.cond, Some(tabs), rng)?;
                    let bc = self.block(ast, e.body, Some(tabs), rng)?;
                    out.push_str(&self.newline(false));
                    out.push_str(&self.ws_if2(&last_body, Some(&self.tabs(tabs, true))));
                    out.push_str("elseif");
                    out.push_str(&self.ws_if(&ec, None));
                    out.push_str(&ec);
                    out.push_str(&self.ws_if2(&ec, None));
                    out.push_str("then");
                    out.push_str(&self.ws_if(&bc, Some(&self.newline(true))));
                    out.push_str(&bc);
                    last_body = bc;
                }
                if let Some(b) = elsebody {
                    let bc = self.block(ast, b, Some(tabs), rng)?;
                    out.push_str(&self.newline(false));
                    out.push_str(&self.ws_if2(&last_body, Some(&self.tabs(tabs, true))));
                    out.push_str("else");
                    out.push_str(&self.ws_if(&bc, Some(&self.newline(true))));
                    out.push_str(&bc);
                    last_body = bc;
                }
                out.push_str(&self.newline(false));
                let sep = self.end_sep(&out, &last_body, tabs);
                out.push_str(&sep);
                out.push_str("end");
            }
            Kind::FuncDecl {
                sym,
                name,
                indices,
                args,
                body,
            } => {
                let mut fname = match sym {
                    Some(s) => ast.sym_name(s).to_string(),
                    None => name.unwrap_or_default(),
                };
                for x in &indices {
                    fname.push('.');
                    fname.push_str(x);
                }
                out.push_str("function");
                out.push_str(self.space());
                out.push_str(&fname);
                out.push('(');
                self.write_params(ast, &args, &mut out, tabs, rng)?;
                out.push(')');
                let body_code = self.block(ast, body, Some(tabs), rng)?;
                out.push_str(&self.newline(false));
                out.push_str(&body_code);
                out.push_str(&self.newline(false));
                let sep = self.end_sep(&out, &body_code, tabs);
                out.push_str(&sep);
                out.push_str("end");
            }
            Kind::LocalFuncDecl { sym, args, body } => {
                let fname = ast.sym_name(sym).to_string();
                out.push_str("local");
                out.push_str(self.space());
                out.push_str("function");
                out.push_str(self.space());
                out.push_str(&fname);
                out.push('(');
                self.write_params(ast, &args, &mut out, tabs, rng)?;
                out.push(')');
                let body_code = self.block(ast, body, Some(tabs), rng)?;
                out.push_str(&self.newline(false));
                out.push_str(&body_code);
                out.push_str(&self.newline(false));
                let sep = self.end_sep(&out, &body_code, tabs);
                out.push_str(&sep);
                out.push_str("end");
            }
            Kind::Class {
                modifier,
                open,
                name,
                target,
                sym,
                super_,
                members,
            } => {
                if modifier != ClassModifier::None {
                    out.push_str(match modifier {
                        ClassModifier::None => "",
                        ClassModifier::Local => "local",
                        ClassModifier::Const => "const",
                        ClassModifier::Export => "export",
                    });
                    out.push_str(self.space());
                }
                if open {
                    out.push_str("open");
                    out.push_str(self.space());
                }
                out.push_str("class");
                out.push_str(self.space());
                let cname = match sym {
                    Some(s) => ast.sym_name(s).to_string(),
                    None => match target.map(|t| ast.node(t).kind.clone()) {
                        Some(Kind::Var { sym }) => ast.sym_name(sym).to_string(),
                        Some(Kind::Global { name }) => name,
                        _ => name,
                    },
                };
                out.push_str(&cname);
                if let Some(s) = super_ {
                    let sc = self.expression(ast, s, Some(tabs), rng)?;
                    out.push_str(&self.ws_if(&sc, None));
                    out.push_str("extends");
                    out.push_str(&self.ws_if(&sc, None));
                    out.push_str(&sc);
                }
                let inner = tabs + 1;
                for m in members {
                    out.push_str(&self.newline(true));
                    out.push_str(&self.tabs(inner, true));
                    let code = match ast.node(m).kind.clone() {
                        Kind::ClassProperty { access, name } => {
                            let access = match access {
                                ClassAccess::Public => "public",
                                ClassAccess::Private => "private",
                            };
                            let code = format!("{} {}", access, name);
                            self.tag(code, m, ast)
                        }
                        Kind::ClassMethod {
                            access,
                            name,
                            args,
                            body,
                        } => {
                            let access = match access {
                                ClassAccess::Public => "public",
                                ClassAccess::Private => "private",
                            };
                            let mut code = format!("{} function {}(", access, name);
                            self.write_params(ast, &args, &mut code, inner, rng)?;
                            code.push(')');
                            let body_code = self.block(ast, body, Some(inner), rng)?;
                            code.push_str(&self.newline(false));
                            code.push_str(&body_code);
                            code.push_str(&self.newline(false));
                            let sep = self.end_sep(&code, &body_code, inner);
                            code.push_str(&sep);
                            code.push_str("end");
                            self.tag(code, m, ast)
                        }
                        _ => continue,
                    };
                    out.push_str(&code);
                }
                out.push_str(&self.newline(true));
                out.push_str(&self.tabs(tabs, true));
                out.push_str("end");
            }
            Kind::LocalDecl { syms, exprs, .. } => {
                out.push_str("local");
                out.push_str(self.space());
                for (i, s) in syms.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                        out.push_str(&self.opt_ws(None));
                    }
                    out.push_str(ast.sym_name(*s));
                }
                if !exprs.is_empty() {
                    out.push_str(&self.opt_ws(None));
                    out.push('=');
                    out.push_str(&self.opt_ws(None));
                    for (i, e) in exprs.iter().enumerate() {
                        if i > 0 {
                            out.push(',');
                            out.push_str(&self.opt_ws(None));
                        }
                        let text = self.expression(ast, *e, Some(tabs + 1), rng)?;
                        // `local x = 1` sometimes becomes `local x = (1)`: same
                        // value, different shape. Only for plain literals, and
                        // only in compressed output.
                        let literal = matches!(
                            ast.node(*e).kind,
                            Kind::Number { .. } | Kind::Nil | Kind::Bool { .. }
                        );
                        if literal
                            && !self.pretty
                            && self.literal_parens > 0.0
                            && rng.f() < self.literal_parens
                        {
                            out.push('(');
                            out.push_str(&text);
                            out.push(')');
                        } else {
                            out.push_str(&text);
                        }
                    }
                }
            }
            Kind::CallStmt { base, args } => {
                self.write_call_base(ast, base, &mut out, tabs, rng)?;
                out.push('(');
                out.push_str(&self.unparse_args(ast, &args, Some(tabs), rng)?);
                out.push(')');
            }
            Kind::PassSelfCallStmt { base, name, args } => {
                self.write_call_base(ast, base, &mut out, tabs, rng)?;
                out.push(':');
                out.push_str(&name);
                out.push('(');
                out.push_str(&self.unparse_args(ast, &args, Some(tabs), rng)?);
                out.push(')');
            }
            Kind::Assign { lhs, rhs } => {
                for (i, a) in lhs.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                        out.push_str(&self.opt_ws(None));
                    }
                    out.push_str(&self.expression(ast, *a, Some(tabs), rng)?);
                }
                out.push_str(&self.opt_ws(None));
                out.push('=');
                out.push_str(&self.opt_ws(None));
                for (i, e) in rhs.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                        out.push_str(&self.opt_ws(None));
                    }
                    out.push_str(&self.expression(ast, *e, Some(tabs + 1), rng)?);
                }
            }
            Kind::Return { args } => {
                out.push_str("return");
                if let Some(first) = args.first() {
                    let ec = self.expression(ast, *first, Some(tabs), rng)?;
                    out.push_str(&self.ws_if(&ec, None));
                    out.push_str(&ec);
                    for a in args.iter().skip(1) {
                        let ec = self.expression(ast, *a, Some(tabs), rng)?;
                        out.push(',');
                        out.push_str(&self.opt_ws(None));
                        out.push_str(&ec);
                    }
                }
            }
            Kind::Compound { op, lhs, rhs } => {
                if self.version != LuaVersion::LuaU {
                    // lua51 mode silently drops compound statements, like the lua impl
                } else {
                    out.push_str(&self.expression(ast, lhs, Some(tabs), rng)?);
                    out.push_str(&self.opt_ws(None));
                    out.push_str(op.sym());
                    out.push_str(&self.opt_ws(None));
                    out.push_str(&self.expression(ast, rhs, Some(tabs), rng)?);
                }
            }
            _ => {
                return Err(Error::General(format!(
                    "\"statement\" is not a valid unparseable statement in {}!",
                    self.version.name()
                )))
            }
        }
        let out = self.tabs(tabs, false) + &out;
        Ok(self.tag(out, id, ast))
    }

    fn write_params(
        &mut self,
        ast: &mut Ast,
        args: &[NodeId],
        out: &mut String,
        _tabs: usize,
        _rng: &mut Rng,
    ) -> Result<(), Error> {
        for (i, a) in args.iter().enumerate() {
            if i > 0 {
                out.push(',');
                out.push_str(&self.opt_ws(None));
            }
            match ast.node(*a).kind.clone() {
                Kind::Vararg => out.push_str("..."),
                Kind::Var { sym } => {
                    let name = ast.sym_name(sym).to_string();
                    let t = self.tag(name, *a, ast);
                    out.push_str(&t);
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn write_call_base(
        &mut self,
        ast: &mut Ast,
        base: NodeId,
        out: &mut String,
        tabs: usize,
        rng: &mut Rng,
    ) -> Result<(), Error> {
        let simple = matches!(
            ast.node(base).kind,
            Kind::Index { .. } | Kind::Var { .. } | Kind::Global { .. }
        );
        if simple {
            out.push_str(&self.expression(ast, base, Some(tabs), rng)?);
        } else {
            out.push('(');
            out.push_str(&self.expression(ast, base, Some(tabs), rng)?);
            out.push(')');
        }
        Ok(())
    }

    fn expression(
        &mut self,
        ast: &mut Ast,
        id: NodeId,
        tabbing: Option<usize>,
        rng: &mut Rng,
    ) -> Result<String, Error> {
        if ast.node(id).paren {
            ast.node_mut(id).paren = false;
            let inner = self.expression(ast, id, tabbing, rng)?;
            ast.node_mut(id).paren = true;
            return Ok(format!("({})", inner));
        }
        let out = self.expression_inner(ast, id, tabbing, rng)?;
        Ok(self.tag(out, id, ast))
    }

    fn expression_inner(
        &mut self,
        ast: &mut Ast,
        id: NodeId,
        tabbing: Option<usize>,
        rng: &mut Rng,
    ) -> Result<String, Error> {
        let kind = ast.node(id).kind.clone();
        match kind {
            Kind::Bool { value } => Ok(if value { "true" } else { "false" }.into()),
            Kind::Number { value } => Ok(self.number(value)),
            Kind::Global { name } | Kind::AssignGlobal { name } => Ok(name),
            Kind::Var { sym } | Kind::AssignVar { sym } => Ok(ast.sym_name(sym).to_string()),
            Kind::Str { value } => {
                let encoded = if ast.node(id).force_decimal_escape {
                    let mut out = String::new();
                    for byte in &value {
                        out.push_str(&format!("\\{:03}", byte));
                    }
                    out
                } else {
                    escape(&value)
                };
                Ok(format!("\"{}\"", encoded))
            }
            Kind::Nil => Ok("nil".into()),
            Kind::Vararg => Ok("...".into()),
            Kind::Or { lhs, rhs } => {
                let l = self.expression(ast, lhs, tabbing, rng)?;
                let r = self.expression(ast, rhs, tabbing, rng)?;
                Ok(format!(
                    "{}{}or{}{}",
                    l,
                    self.ws_if2(&l, None),
                    self.ws_if(&r, None),
                    r
                ))
            }
            Kind::And { lhs, rhs } => {
                let mut l = self.expression(ast, lhs, tabbing, rng)?;
                if self.prec(ast, lhs) >= self.prec(ast, id) {
                    l = format!("({})", l);
                }
                let mut r = self.expression(ast, rhs, tabbing, rng)?;
                if self.prec(ast, rhs) >= self.prec(ast, id) {
                    r = format!("({})", r);
                }
                Ok(format!(
                    "{}{}and{}{}",
                    l,
                    self.ws_if2(&l, None),
                    self.ws_if(&r, None),
                    r
                ))
            }
            Kind::Lt { .. }
            | Kind::Gt { .. }
            | Kind::Le { .. }
            | Kind::Ge { .. }
            | Kind::Ne { .. }
            | Kind::Eq { .. } => {
                let op = match ast.node(id).kind {
                    Kind::Lt { .. } => "<",
                    Kind::Gt { .. } => ">",
                    Kind::Le { .. } => "<=",
                    Kind::Ge { .. } => ">=",
                    Kind::Ne { .. } => "~=",
                    _ => "==",
                };
                let (lhs, rhs) = match ast.node(id).kind {
                    Kind::Lt { lhs, rhs }
                    | Kind::Gt { lhs, rhs }
                    | Kind::Le { lhs, rhs }
                    | Kind::Ge { lhs, rhs }
                    | Kind::Ne { lhs, rhs }
                    | Kind::Eq { lhs, rhs } => (lhs, rhs),
                    _ => unreachable!(),
                };
                let mut l = self.expression(ast, lhs, tabbing, rng)?;
                if self.prec(ast, lhs) >= self.prec(ast, id) {
                    l = format!("({})", l);
                }
                let mut r = self.expression(ast, rhs, tabbing, rng)?;
                if self.prec(ast, rhs) >= self.prec(ast, id) {
                    r = format!("({})", r);
                }
                Ok(format!("{}{}{}{}", l, self.opt_ws(None), op, self.opt_ws(None)) + &r)
            }
            Kind::Concat { lhs, rhs } => {
                let mut l = self.expression(ast, lhs, tabbing, rng)?;
                if self.prec(ast, lhs) >= self.prec(ast, id) {
                    l = format!("({})", l);
                }
                let mut r = self.expression(ast, rhs, tabbing, rng)?;
                if self.prec(ast, rhs) >= self.prec(ast, id) {
                    r = format!("({})", r);
                }
                if self.is_number_char(self.edge(&l, true)) {
                    l.push(' ');
                }
                let dots = if self.edge(&r, false) == b'.' {
                    ".. "
                } else {
                    ".."
                };
                Ok(format!(
                    "{}{}{}{}{}",
                    l,
                    self.opt_ws(None),
                    dots,
                    self.opt_ws(None),
                    r
                ))
            }
            Kind::Add { .. }
            | Kind::Sub { .. }
            | Kind::Mul { .. }
            | Kind::Div { .. }
            | Kind::IDiv { .. }
            | Kind::Mod { .. }
            | Kind::Pow { .. } => {
                let op = match ast.node(id).kind {
                    Kind::Add { .. } => "+",
                    Kind::Sub { .. } => "-",
                    Kind::Mul { .. } => "*",
                    Kind::Div { .. } => "/",
                    Kind::IDiv { .. } => "//",
                    Kind::Mod { .. } => "%",
                    _ => "^",
                };
                let (lhs, rhs) = match ast.node(id).kind {
                    Kind::Add { lhs, rhs }
                    | Kind::Sub { lhs, rhs }
                    | Kind::Mul { lhs, rhs }
                    | Kind::Div { lhs, rhs }
                    | Kind::IDiv { lhs, rhs }
                    | Kind::Mod { lhs, rhs }
                    | Kind::Pow { lhs, rhs } => (lhs, rhs),
                    _ => unreachable!(),
                };
                let mut l = self.expression(ast, lhs, tabbing, rng)?;
                if self.prec(ast, lhs) >= self.prec(ast, id) {
                    l = format!("({})", l);
                }
                let mut r = self.expression(ast, rhs, tabbing, rng)?;
                if self.prec(ast, rhs) >= self.prec(ast, id) {
                    r = format!("({})", r);
                }
                if op == "-" && self.edge(&r, false) == b'-' {
                    r = format!("({})", r);
                }
                Ok(format!(
                    "{}{}{}{}{}",
                    l,
                    self.opt_ws(None),
                    op,
                    self.opt_ws(None),
                    r
                ))
            }
            Kind::Not { rhs } => {
                let mut r = self.expression(ast, rhs, tabbing, rng)?;
                if self.prec(ast, rhs) >= self.prec(ast, id) {
                    r = format!("({})", r);
                }
                Ok(format!("not{}{}", self.ws_if(&r, None), r))
            }
            Kind::Negate { rhs } => {
                let mut r = self.expression(ast, rhs, tabbing, rng)?;
                if self.prec(ast, rhs) >= self.prec(ast, id) {
                    r = format!("({})", r);
                }
                if self.edge(&r, false) == b'-' {
                    r = format!("({})", r);
                }
                Ok(format!("-{}", r))
            }
            Kind::Len { rhs } => {
                let mut r = self.expression(ast, rhs, tabbing, rng)?;
                if self.prec(ast, rhs) >= self.prec(ast, id) {
                    r = format!("({})", r);
                }
                Ok(format!("#{}", r))
            }
            Kind::Index { .. } | Kind::AssignIndex { .. } => {
                let (base, index, dot) = match ast.node(id).kind {
                    Kind::Index { base, index, dot } | Kind::AssignIndex { base, index, dot } => {
                        (base, index, dot)
                    }
                    _ => unreachable!(),
                };
                let mut b = self.expression(ast, base, tabbing, rng)?;
                let bk = ast.node(base).kind.clone();
                // `dot` only changes string-key output; numeric keys still use brackets.
                let maybe_parenthesize_name = !ast.node(base).paren
                    && matches!(
                        &bk,
                        Kind::Var { .. }
                            | Kind::Global { .. }
                            | Kind::AssignVar { .. }
                            | Kind::AssignGlobal { .. }
                    )
                    && matches!(ast.node(index).kind, Kind::Number { .. })
                    && rng.f() < 0.5;
                if maybe_parenthesize_name
                    || matches!(bk, Kind::Vararg)
                    || self.prec(ast, base) > self.prec(ast, id)
                    || matches!(bk, Kind::Str { .. } | Kind::Number { .. } | Kind::Nil)
                {
                    b = format!("({})", b);
                }
                if dot {
                    if let Kind::Str { value } = ast.node(index).kind.clone() {
                        if let Ok(s) = std::str::from_utf8(&value) {
                            if !self.is_valid_identifier(s) {
                                let idx = self.expression(ast, index, tabbing, rng)?;
                                return Ok(format!("{}[{}]", b, idx));
                            }
                            let t = self.tag(s.to_string(), index, ast);
                            return Ok(format!("{}.{}", b, t));
                        }
                    }
                }
                let idx = self.expression(ast, index, tabbing, rng)?;
                Ok(format!("{}[{}]", b, idx))
            }
            Kind::Call { base, args } => {
                let mut out = String::new();
                self.write_call_base(ast, base, &mut out, tabbing.unwrap_or(0), rng)?;
                out.push('(');
                out.push_str(&self.unparse_args(ast, &args, tabbing, rng)?);
                out.push(')');
                Ok(out)
            }
            Kind::PassSelfCall { base, name, args } => {
                let mut out = String::new();
                self.write_call_base(ast, base, &mut out, tabbing.unwrap_or(0), rng)?;
                out.push(':');
                out.push_str(&name);
                out.push('(');
                out.push_str(&self.unparse_args(ast, &args, tabbing, rng)?);
                out.push(')');
                Ok(out)
            }
            Kind::FuncLit { args, body } => {
                let mut out = String::from("function(");
                self.write_params(ast, &args, &mut out, tabbing.unwrap_or(0), rng)?;
                out.push(')');
                let body_code = self.block(ast, body, tabbing, rng)?;
                out.push_str(&self.newline(false));
                out.push_str(&body_code);
                out.push_str(&self.newline(false));
                let t = tabbing.unwrap_or(0);
                let sep = self.end_sep(&out, &body_code, t);
                out.push_str(&sep);
                out.push_str("end");
                Ok(out)
            }
            Kind::Table { entries } => {
                if entries.is_empty() {
                    return Ok(if rng.f() < 0.5 {
                        "({})".to_string()
                    } else {
                        "{}".to_string()
                    });
                }
                let inline = entries.len() <= 3;
                let table_tabbing = tabbing.unwrap_or(0) + 1;
                let mut out = String::from("{");
                if inline {
                    out.push_str(&self.opt_ws(None));
                } else {
                    let ws = self.newline(false) + &self.tabs(table_tabbing, false);
                    out.push_str(&self.opt_ws(Some(&ws)));
                }
                for (i, e) in entries.iter().enumerate() {
                    let sep = if !self.pretty && rng.range(1, 2) == 2 {
                        ";"
                    } else {
                        ","
                    };
                    if i > 0 && !inline {
                        out.push_str(sep);
                        let ws = self.newline(false) + &self.tabs(table_tabbing, false);
                        out.push_str(&self.opt_ws(Some(&ws)));
                    } else if i > 0 {
                        out.push_str(sep);
                        out.push_str(&self.opt_ws(None));
                    }
                    match ast.node(*e).kind.clone() {
                        Kind::KeyedEntry { key, value } => {
                            if let Kind::Str { value: kv } = ast.node(key).kind.clone() {
                                if let Ok(s) = std::str::from_utf8(&kv) {
                                    if self.is_valid_identifier(s) {
                                        let t = self.tag(s.to_string(), key, ast);
                                        out.push_str(&t);
                                    } else {
                                        out.push('[');
                                        out.push_str(&self.expression(
                                            ast,
                                            key,
                                            Some(table_tabbing),
                                            rng,
                                        )?);
                                        out.push(']');
                                    }
                                } else {
                                    out.push('[');
                                    out.push_str(&self.expression(
                                        ast,
                                        key,
                                        Some(table_tabbing),
                                        rng,
                                    )?);
                                    out.push(']');
                                }
                            } else {
                                out.push('[');
                                out.push_str(&self.expression(
                                    ast,
                                    key,
                                    Some(table_tabbing),
                                    rng,
                                )?);
                                out.push(']');
                            }
                            out.push_str(&self.opt_ws(None));
                            out.push('=');
                            out.push_str(&self.opt_ws(None));
                            out.push_str(&self.expression(ast, value, Some(table_tabbing), rng)?);
                        }
                        _ => {
                            let value = match ast.node(*e).kind {
                                Kind::TableEntry { value } => value,
                                _ => *e,
                            };
                            out.push_str(&self.expression(ast, value, Some(table_tabbing), rng)?);
                        }
                    }
                }
                if inline {
                    out.push_str(&self.opt_ws(None));
                    out.push('}');
                    return Ok(out);
                }
                let tail = ",".to_string()
                    + &self.newline(false)
                    + &self.tabs(tabbing.unwrap_or(0), false);
                out.push_str(&self.opt_ws(Some(&tail)));
                out.push('}');
                Ok(out)
            }
            Kind::IfElse {
                cond,
                true_v,
                elseifs,
                false_v,
            } => {
                if self.version != LuaVersion::LuaU {
                    return Err(Error::General(
                        "\"IfElseExpression\" is not a valid unparseable expression".into(),
                    ));
                }
                let mut out = String::from("if ");
                out.push_str(&self.expression(ast, cond, None, rng)?);
                out.push_str(" then ");
                out.push_str(&self.expression(ast, true_v, None, rng)?);
                for e in &elseifs {
                    out.push_str(" elseif ");
                    out.push_str(&self.expression(ast, e.cond, None, rng)?);
                    out.push_str(" then ");
                    out.push_str(&self.expression(ast, e.value, None, rng)?);
                }
                out.push_str(" else ");
                out.push_str(&self.expression(ast, false_v, None, rng)?);
                Ok(out)
            }
            _ => Err(Error::General(
                "\"expression\" is not a valid unparseable expression".into(),
            )),
        }
    }

    fn number(&self, value: Num) -> String {
        match value {
            Num::Raw(raw) => {
                let mut s = String::from_utf8_lossy(&raw).into_owned();
                if s.starts_with("0.") {
                    s = s[1..].to_string();
                }
                s
            }
            Num::F(v) => {
                if v.is_nan() {
                    return "(0/0)".into();
                }
                if v.is_infinite() {
                    return if v > 0.0 {
                        "2e1024".into()
                    } else {
                        "-2e1024".into()
                    };
                }
                let mut s = num::tostring_num(v);
                if num::parse_num(s.as_bytes()) != Some(v) {
                    s = num::format_g(v, 17);
                }
                if s.starts_with("0.") {
                    s = s[1..].to_string();
                }
                s
            }
        }
    }

    fn prec(&self, ast: &Ast, id: NodeId) -> u32 {
        match &ast.node(id).kind {
            Kind::Bool { .. }
            | Kind::Number { .. }
            | Kind::Str { .. }
            | Kind::Nil
            | Kind::Vararg
            | Kind::Var { .. }
            | Kind::Global { .. }
            | Kind::AssignVar { .. }
            | Kind::AssignGlobal { .. } => 0,
            Kind::Or { .. } => 12,
            Kind::And { .. } => 11,
            Kind::Lt { .. }
            | Kind::Gt { .. }
            | Kind::Le { .. }
            | Kind::Ge { .. }
            | Kind::Ne { .. }
            | Kind::Eq { .. } => 10,
            Kind::Concat { .. } => 9,
            Kind::Add { .. } | Kind::Sub { .. } => 8,
            Kind::Mul { .. } | Kind::Div { .. } | Kind::IDiv { .. } | Kind::Mod { .. } => 7,
            Kind::Not { .. } | Kind::Len { .. } | Kind::Negate { .. } => 5,
            Kind::Pow { .. } => 4,
            Kind::Index { .. } | Kind::AssignIndex { .. } => 1,
            Kind::Call { .. } | Kind::PassSelfCall { .. } => 2,
            Kind::FuncLit { .. } | Kind::Table { .. } => 3,
            _ => 100,
        }
    }
}

pub fn render(
    tagged: &str,
    spans: &[Span],
    version: LuaVersion,
    include_sources: bool,
    ast: &Ast,
) -> Result<(String, SourceMap), Error> {
    #[derive(Clone, Copy)]
    struct Run {
        finish: usize,
        span: Option<Span>,
    }
    fn append_slice(
        text: &str,
        parts: &mut Vec<String>,
        runs: &mut Vec<Run>,
        offset: &mut usize,
        span: Option<Span>,
    ) {
        if text.is_empty() {
            return;
        }
        parts.push(text.to_string());
        runs.push(Run {
            finish: *offset + text.len(),
            span,
        });
        *offset += text.len();
    }
    let mut parts: Vec<String> = Vec::new();
    let mut runs: Vec<Run> = Vec::new();
    let mut stack: Vec<Span> = Vec::new();
    let mut cursor = 0usize;
    let mut offset = 0usize;
    let bytes = tagged.as_bytes();
    loop {
        let mut first = None;
        let mut k = cursor;
        while k < bytes.len() {
            if bytes[k] == 0 {
                first = Some(k);
                break;
            }
            k += 1;
        }
        let Some(first) = first else {
            append_slice(
                &tagged[cursor..],
                &mut parts,
                &mut runs,
                &mut offset,
                stack.last().copied(),
            );
            break;
        };
        let mut last = None;
        let mut k2 = first + 1;
        while k2 < bytes.len() {
            if bytes[k2] == 0 {
                last = Some(k2);
                break;
            }
            k2 += 1;
        }
        let Some(last) = last else {
            return Err(Error::General("Unbalanced source annotations".into()));
        };
        append_slice(
            &tagged[cursor..first],
            &mut parts,
            &mut runs,
            &mut offset,
            stack.last().copied(),
        );
        let id = &tagged[first + 1..last];
        if id == "/" {
            if stack.pop().is_none() {
                return Err(Error::General("Unbalanced source annotations".into()));
            }
        } else {
            let n: usize = id
                .parse()
                .map_err(|_| Error::General("Invalid source annotation".into()))?;
            let span = *spans
                .get(n.saturating_sub(1))
                .ok_or_else(|| Error::General("Invalid source annotation".into()))?;
            stack.push(span);
        }
        cursor = last + 1;
    }
    if !stack.is_empty() {
        return Err(Error::General("Unbalanced source annotations".into()));
    }
    let text = parts.concat();

    let mut lx = crate::lex::Lexer::new(text.as_bytes(), version);
    lx.allow_internal = true;
    let tokens = lx.scan_all()?;

    let mut output: Vec<String> = Vec::new();
    let mut line = 1usize;
    let mut run_index = 0usize;
    let mut previous_end = 0usize;
    let mut previous_span: Option<Span> = None;
    let mut previous_token: Option<&Token> = None;
    let mut origins: Vec<Option<Span>> = vec![None];

    fn ensure_origins(origins: &mut Vec<Option<Span>>, line: usize) {
        while origins.len() <= line {
            origins.push(None);
        }
    }
    fn same_line(a: Option<Span>, b: Option<Span>) -> bool {
        match (a, b) {
            (Some(a), Some(b)) => a.source == b.source && a.start_line == b.start_line,
            _ => false,
        }
    }
    for token in &tokens {
        if token.kind == TokKind::Eof {
            continue;
        }
        while run_index < runs.len() && runs[run_index].finish <= token.start {
            run_index += 1;
        }
        let mut span = runs.get(run_index).and_then(|r| r.span);
        if token.text == "("
            && previous_token
                .map(|p| {
                    p.kind == TokKind::Ident
                        || p.kind == TokKind::Str
                        || p.text == ")"
                        || p.text == "]"
                        || p.text == "}"
                })
                .unwrap_or(false)
        {
            span = previous_span;
        }
        let mut gap = text[previous_end..token.start].to_string();
        if let (Some(ps), Some(s)) = (previous_span, span) {
            if !same_line(Some(ps), Some(s)) && !gap.contains('\n') {
                gap = format!(
                    "
{}",
                    gap
                );
            }
        }
        if !gap.is_empty() {
            output.push(gap.clone());
        }
        for _ in gap.matches('\n') {
            line += 1;
        }
        let frag = &text[token.start..token.end];
        if span.is_some()
            && !frag
                .chars()
                .all(|c| c == ' ' || c == '\t' || c == '\r' || c == '\n')
        {
            ensure_origins(&mut origins, line);
            if origins[line].is_none() {
                origins[line] = span;
            }
        }
        output.push(frag.to_string());
        for _ in frag.matches('\n') {
            line += 1;
            ensure_origins(&mut origins, line);
            if span.is_some() && origins[line].is_none() {
                origins[line] = span;
            }
        }
        previous_end = token.end;
        previous_span = span;
        previous_token = Some(token);
    }
    let trailing = &text[previous_end..];
    if !trailing.is_empty() {
        output.push(trailing.to_string());
        for _ in trailing.matches('\n') {
            line += 1;
        }
    }
    let code = output.concat();
    let map = SourceMap::build(ast, &origins, line, include_sources);
    Ok((code, map))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::Parser;

    #[test]
    fn parenthesizes_half_of_variable_numeric_indexes() {
        let source = "local t = {}; t[13] = 1; return t[13]";
        let mut parenthesized = 0usize;
        let mut total = 0usize;

        for seed in 1..=1024i64 {
            let mut ast = Ast::new();
            let sid = ast.source("test", Some(source.as_bytes().to_vec()), false);
            ast.root =
                Parser::parse_top(&mut ast, source.as_bytes(), sid, LuaVersion::Lua51, false)
                    .unwrap();
            if seed % 2 == 0 {
                let indexes = ast.collect(ast.root);
                for index in indexes {
                    if let Kind::Index { dot, .. } | Kind::AssignIndex { dot, .. } =
                        &mut ast.node_mut(index).kind
                    {
                        // `dot` is only a string-key formatting preference; numeric indexes
                        // are still emitted with brackets either way.
                        *dot = true;
                    }
                }
            }

            let mut unparser = Unparser::new(LuaVersion::Lua51, false, false, true);
            unparser.literal_parens = 0.0;
            let mut rng = Rng::new(seed);
            let (output, _) = unparser.unparse(&mut ast, &mut rng).unwrap();
            let count = output.matches(")[13]").count();
            assert!(count <= 2, "{}", output);
            parenthesized += count;
            total += 2;
        }

        let rate = parenthesized as f64 / total as f64;
        assert!((0.47..=0.53).contains(&rate), "parenthesized rate: {rate}");
    }

    #[test]
    fn parenthesizes_half_of_empty_tables() {
        let source = "local a = {}; local b = {}; local c = {}; local d = {}; return {}";
        let table_count = 5usize;
        let mut parenthesized = 0usize;
        let mut total = 0usize;

        for seed in 1..=1024i64 {
            let mut ast = Ast::new();
            let sid = ast.source("test", Some(source.as_bytes().to_vec()), false);
            ast.root =
                Parser::parse_top(&mut ast, source.as_bytes(), sid, LuaVersion::Lua51, false)
                    .unwrap();

            let mut unparser = Unparser::new(LuaVersion::Lua51, false, false, true);
            let mut rng = Rng::new(seed);
            let (output, _) = unparser.unparse(&mut ast, &mut rng).unwrap();
            let count = output.matches("({})").count();
            assert!(count <= table_count, "{}", output);
            parenthesized += count;
            total += table_count;
        }

        let rate = parenthesized as f64 / total as f64;
        assert!((0.47..=0.53).contains(&rate), "parenthesized rate: {rate}");
    }
}
