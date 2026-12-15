//! Lua 5.1 parser: tokens → AST.
//!
//! The grammar is the reference `lparser.c` grammar, with the same
//! lookahead/statements/function-body structure.  The AST keeps enough detail
//! for the code generator to reproduce 5.1's exact behaviour (assignment
//! conflict handling, constructor evaluation order, `for` control variables,
//! upvalue capture, `...` scoping, ...).

use super::lexer::{Lexer, Tok, Token};

#[derive(Debug, Clone)]
pub struct Chunk {
    pub block: Block,
}

pub type Block = Vec<Stat>;

#[derive(Debug, Clone)]
pub enum Stat {
    /// `;`
    Empty,
    /// `local a, b = e1, e2`
    Local {
        names: Vec<String>,
        exprs: Vec<Expr>,
        line: u32,
    },
    /// `local function f(...) end`
    LocalFunc {
        name: String,
        body: FuncBody,
        line: u32,
    },
    /// `function a.b.c:d(...) end` or `a.b = f`
    FuncDef {
        name: String,
        dotted: Vec<String>,
        /// trailing `:method` — inserts an implicit `self` parameter
        method: Option<String>,
        body: FuncBody,
        line: u32,
    },
    /// `lhs1, lhs2 = e1, e2`
    Assign {
        targets: Vec<Expr>,
        exprs: Vec<Expr>,
        line: u32,
    },
    /// `f(args)` as a statement
    Call(Expr),
    Do(Block),
    While {
        cond: Expr,
        body: Block,
    },
    Repeat {
        body: Block,
        cond: Expr,
    },
    If {
        arms: Vec<(Expr, Block)>,
        else_block: Option<Block>,
    },
    ForNum {
        var: String,
        init: Expr,
        limit: Expr,
        step: Option<Expr>,
        body: Block,
        line: u32,
    },
    ForIn {
        vars: Vec<String>,
        exprs: Vec<Expr>,
        body: Block,
        line: u32,
    },
    Return(Vec<Expr>, u32),
    Break(u32),
}

#[derive(Debug, Clone)]
pub struct FuncBody {
    pub params: Vec<String>,
    pub is_vararg: bool,
    pub body: Block,
    pub line: u32,
}

#[derive(Debug, Clone)]
pub enum Expr {
    Nil,
    True,
    False,
    Num(f64),
    Str(Vec<u8>),
    Vararg,
    /// identifier (local, upvalue or global — resolved by the code generator)
    Name(String),
    /// `f(args)` or `f "str"` or `f {…}`
    Call {
        func: Box<Expr>,
        args: Vec<Expr>,
        line: u32,
    },
    /// `obj:method(args)`
    MethodCall {
        obj: Box<Expr>,
        method: String,
        args: Vec<Expr>,
        line: u32,
    },
    /// `obj.field`
    Field {
        obj: Box<Expr>,
        name: String,
        line: u32,
    },
    /// `obj[key]`
    Index {
        obj: Box<Expr>,
        key: Box<Expr>,
        line: u32,
    },
    /// `{ ... }`
    Table {
        fields: Vec<TableField>,
        /// total number of array items (counted the way 5.1 counts `na`)
        array_len: usize,
        hash_len: usize,
        line: u32,
    },
    /// `function(...) end`
    Func(FuncBody),
    Bin {
        op: BinOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
        line: u32,
    },
    Un {
        op: UnOp,
        e: Box<Expr>,
        line: u32,
    },
    Paren(Box<Expr>),
}

#[derive(Debug, Clone)]
pub enum TableField {
    /// positional `v`
    Pos(Expr),
    /// `[k] = v`
    Bracket { key: Expr, val: Expr },
    /// `name = v`
    Named { name: String, val: Expr },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Pow,
    Concat,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnOp {
    Neg,
    Not,
    Len,
}

pub struct Parser<'a> {
    lx: Lexer<'a>,
    cur: Token,
    /// one token of lookahead (only needed for `{ name = v }` vs `{ expr }`)
    ahead: Option<Token>,
    chunkname: String,
    depth: usize,
}

fn binop_priority(op: BinOp) -> (u8, u8) {
    match op {
        BinOp::Add | BinOp::Sub => (6, 6),
        BinOp::Mul | BinOp::Div | BinOp::Mod => (7, 7),
        BinOp::Pow => (10, 9),
        BinOp::Concat => (5, 4),
        BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => (3, 3),
        BinOp::And => (2, 2),
        BinOp::Or => (1, 1),
    }
}

const UNARY_PRIORITY: u8 = 8;
const MAX_LEVELS: usize = 200;

/// A syntax error with chunk and line, formatted like Lua's `luaX_syntaxerror`.
#[derive(Debug)]
pub struct ParseError {
    pub line: u32,
    pub msg: String,
}

impl<'a> Parser<'a> {
    fn bump(&mut self) -> Result<Token, ParseError> {
        let next = match self.ahead.take() {
            Some(t) => t,
            None => self
                .lx
                .next_token()
                .map_err(|e| ParseError {
                    line: e.line,
                    msg: e.msg,
                })?,
        };
        Ok(std::mem::replace(&mut self.cur, next))
    }

    fn peek_ahead(&mut self) -> Result<&Token, ParseError> {
        if self.ahead.is_none() {
            self.ahead = Some(self.lx.next_token().map_err(|e| ParseError {
                line: e.line,
                msg: e.msg,
            })?);
        }
        Ok(self.ahead.as_ref().unwrap())
    }

    fn err<T>(&self, msg: impl Into<String>) -> Result<T, ParseError> {
        Err(ParseError {
            line: self.cur.line,
            msg: msg.into(),
        })
    }

    fn is(&self, t: &Tok) -> bool {
        &self.cur.tok == t
    }

    fn test_next(&mut self, t: &Tok) -> Result<bool, ParseError> {
        if &self.cur.tok == t {
            self.bump()?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    fn expect(&mut self, t: &Tok) -> Result<(), ParseError> {
        if &self.cur.tok == t {
            self.bump()?;
            Ok(())
        } else {
            self.err(format!("{} expected near {}", t.describe(), self.cur.tok.describe()))
        }
    }

    /// `check_match`: better message when the opener is on an earlier line.
    fn expect_closing(&mut self, close: &Tok, open: &Tok, open_line: u32) -> Result<(), ParseError> {
        if &self.cur.tok == close {
            self.bump()?;
            return Ok(());
        }
        if self.cur.line == open_line {
            self.err(format!(
                "{} expected near {}",
                close.describe(),
                self.cur.tok.describe()
            ))
        } else {
            self.err(format!(
                "{} expected (to close {} at line {}) near {}",
                close.describe(),
                open.describe(),
                open_line,
                self.cur.tok.describe()
            ))
        }
    }

    fn name(&mut self) -> Result<String, ParseError> {
        match &self.cur.tok {
            Tok::Name(s) => {
                let s = s.clone();
                self.bump()?;
                Ok(s)
            }
            other => self.err(format!("<name> expected near {}", other.describe())),
        }
    }

    fn block_follow(&self) -> bool {
        matches!(
            self.cur.tok,
            Tok::Else | Tok::Elseif | Tok::End | Tok::Until | Tok::Eof
        )
    }

    fn enter_level(&mut self) -> Result<(), ParseError> {
        self.depth += 1;
        if self.depth > MAX_LEVELS {
            return self.err("chunk has too many syntax levels");
        }
        Ok(())
    }

    fn leave_level(&mut self) {
        self.depth = self.depth.saturating_sub(1);
    }

    fn chunk_until(&mut self, follow: impl Fn(&Tok) -> bool) -> Result<Block, ParseError> {
        let mut stats = Vec::new();
        let mut islast = false;
        let mut last_line = self.cur.line;
        while !islast && !follow(&self.cur.tok) && !matches!(self.cur.tok, Tok::Eof) {
            last_line = self.cur.line;
            let s = self.statement()?;
            match s {
                Stat::Return(..) | Stat::Break(..) => islast = true,
                _ => {}
            }
            stats.push(s);
            self.test_next(&Tok::Semi)?;
        }
        if islast {
            // Lua 5.1 allows a `;` after `return`/`break` and then requires block follow
            self.test_next(&Tok::Semi)?;
            if !follow(&self.cur.tok) && !matches!(self.cur.tok, Tok::Eof) {
                return self.err(format!("'<eof>' expected near {}", self.cur.tok.describe()));
            }
            let _ = last_line;
        }
        Ok(stats)
    }

    fn statement(&mut self) -> Result<Stat, ParseError> {
        let line = self.cur.line;
        match &self.cur.tok {
            Tok::Semi => {
                self.bump()?;
                Ok(Stat::Empty)
            }
            Tok::If => {
                self.bump()?;
                let mut arms = Vec::new();
                let cond = self.expr()?;
                self.expect(&Tok::Then)?;
                let body = self.chunk_until(|t| {
                    matches!(t, Tok::Elseif | Tok::Else | Tok::End | Tok::Eof)
                })?;
                arms.push((cond, body));
                while self.is(&Tok::Elseif) {
                    self.bump()?;
                    let cond = self.expr()?;
                    self.expect(&Tok::Then)?;
                    let body = self.chunk_until(|t| {
                        matches!(t, Tok::Elseif | Tok::Else | Tok::End | Tok::Eof)
                    })?;
                    arms.push((cond, body));
                }
                let else_block = if self.test_next(&Tok::Else)? {
                    Some(self.chunk_until(|t| matches!(t, Tok::End | Tok::Eof))?)
                } else {
                    None
                };
                self.expect_closing(&Tok::End, &Tok::If, line)?;
                Ok(Stat::If { arms, else_block })
            }
            Tok::While => {
                self.bump()?;
                let cond = self.expr()?;
                self.expect(&Tok::Do)?;
                let body = self.chunk_until(|t| matches!(t, Tok::End))?;
                self.expect_closing(&Tok::End, &Tok::While, line)?;
                Ok(Stat::While { cond, body })
            }
            Tok::Do => {
                self.bump()?;
                let body = self.block()?;
                self.expect_closing(&Tok::End, &Tok::Do, line)?;
                Ok(Stat::Do(body))
            }
            Tok::For => {
                self.bump()?;
                let name1 = self.name()?;
                match &self.cur.tok {
                    Tok::Assign => {
                        self.bump()?;
                        let init = self.expr()?;
                        self.expect(&Tok::Comma)?;
                        let limit = self.expr()?;
                        let step = if self.test_next(&Tok::Comma)? {
                            Some(self.expr()?)
                        } else {
                            None
                        };
                        self.expect(&Tok::Do)?;
                        let body = self.chunk_until(|t| matches!(t, Tok::End))?;
                        self.expect_closing(&Tok::End, &Tok::For, line)?;
                        Ok(Stat::ForNum {
                            var: name1,
                            init,
                            limit,
                            step,
                            body,
                            line,
                        })
                    }
                    Tok::Comma | Tok::In => {
                        let mut vars = vec![name1];
                        while self.test_next(&Tok::Comma)? {
                            vars.push(self.name()?);
                        }
                        self.expect(&Tok::In)?;
                        let exprs = self.expr_list()?;
                        self.expect(&Tok::Do)?;
                        let body = self.chunk_until(|t| matches!(t, Tok::End))?;
                        self.expect_closing(&Tok::End, &Tok::For, line)?;
                        Ok(Stat::ForIn {
                            vars,
                            exprs,
                            body,
                            line,
                        })
                    }
                    other => self.err(format!(
                        "'=' or 'in' expected near {}",
                        other.describe()
                    )),
                }
            }
            Tok::Repeat => {
                self.bump()?;
                // The until condition is in the scope of the body: the parser
                // keeps the block open through the condition (codegen handles it).
                let body = self.chunk_until(|t| matches!(t, Tok::Until))?;
                self.expect(&Tok::Until)?;
                let cond = self.expr()?;
                Ok(Stat::Repeat { body, cond })
            }
            Tok::Function => {
                self.bump()?;
                let base = self.name()?;
                let mut dotted = Vec::new();
                while self.is(&Tok::Dot) {
                    self.bump()?;
                    dotted.push(self.name()?);
                }
                let mut method = None;
                if self.is(&Tok::Colon) {
                    self.bump()?;
                    method = Some(self.name()?);
                }
                let body = self.func_body(method.is_some(), line)?;
                Ok(Stat::FuncDef {
                    name: base,
                    dotted,
                    method,
                    body,
                    line,
                })
            }
            Tok::Local => {
                self.bump()?;
                if self.is(&Tok::Function) {
                    self.bump()?;
                    let name = self.name()?;
                    let body = self.func_body(false, line)?;
                    Ok(Stat::LocalFunc { name, body, line })
                } else {
                    let mut names = vec![self.name()?];
                    while self.test_next(&Tok::Comma)? {
                        names.push(self.name()?);
                    }
                    let exprs = if self.test_next(&Tok::Assign)? {
                        self.expr_list()?
                    } else {
                        Vec::new()
                    };
                    Ok(Stat::Local { names, exprs, line })
                }
            }
            Tok::Return => {
                self.bump()?;
                let mut exprs = Vec::new();
                if !self.block_follow() && !self.is(&Tok::Semi) {
                    exprs = self.expr_list()?;
                }
                Ok(Stat::Return(exprs, line))
            }
            Tok::Break => {
                self.bump()?;
                Ok(Stat::Break(line))
            }
            Tok::Name(_) | Tok::LParen => {
                let e = self.primary_expr()?;
                match e {
                    Expr::Call { .. } | Expr::MethodCall { .. } => Ok(Stat::Call(e)),
                    other => {
                        let mut targets = vec![other];
                        while self.test_next(&Tok::Comma)? {
                            targets.push(self.primary_expr()?);
                        }
                        self.expect(&Tok::Assign)?;
                        let exprs = self.expr_list()?;
                        Ok(Stat::Assign {
                            targets,
                            exprs,
                            line,
                        })
                    }
                }
            }
            other => self.err(format!("unexpected symbol near {}", other.describe())),
        }
    }

    fn block(&mut self) -> Result<Block, ParseError> {
        self.chunk_until(|t| {
            matches!(t, Tok::Else | Tok::Elseif | Tok::End | Tok::Until | Tok::Eof)
        })
    }

    fn func_body(&mut self, method: bool, line: u32) -> Result<FuncBody, ParseError> {
        self.expect(&Tok::LParen)?;
        let mut params = Vec::new();
        if method {
            params.push("self".to_string());
        }
        let mut is_vararg = false;
        if !self.is(&Tok::RParen) {
            loop {
                match &self.cur.tok {
                    Tok::Name(s) => {
                        let s = s.clone();
                        params.push(s);
                        self.bump()?;
                    }
                    Tok::Ellipsis => {
                        self.bump()?;
                        is_vararg = true;
                        break;
                    }
                    other => {
                        return self.err(format!(
                            "<name> or '...' expected near {}",
                            other.describe()
                        ))
                    }
                }
                if !self.test_next(&Tok::Comma)? {
                    break;
                }
            }
        }
        self.expect(&Tok::RParen)?;
        let body = self.chunk_until(|t| matches!(t, Tok::End))?;
        self.expect_closing(&Tok::End, &Tok::Function, line)?;
        Ok(FuncBody {
            params,
            is_vararg,
            body,
            line,
        })
    }

    fn expr_list(&mut self) -> Result<Vec<Expr>, ParseError> {
        let mut out = vec![self.expr()?];
        while self.test_next(&Tok::Comma)? {
            out.push(self.expr()?);
        }
        Ok(out)
    }

    fn expr(&mut self) -> Result<Expr, ParseError> {
        self.subexpr(0)
    }

    fn subexpr(&mut self, limit: u8) -> Result<Expr, ParseError> {
        self.enter_level()?;
        let line = self.cur.line;
        let uop = match &self.cur.tok {
            Tok::Not => Some(UnOp::Not),
            Tok::Minus => Some(UnOp::Neg),
            Tok::Hash => Some(UnOp::Len),
            _ => None,
        };
        let mut v = if let Some(op) = uop {
            self.bump()?;
            let e = self.subexpr(UNARY_PRIORITY)?;
            Expr::Un {
                op,
                e: Box::new(e),
                line,
            }
        } else {
            self.simple_expr()?
        };
        while let Some(op) = binop_of(&self.cur.tok) {
            let (left, right) = binop_priority(op);
            if left <= limit {
                break;
            }
            let line = self.cur.line;
            self.bump()?;
            let rhs = self.subexpr(right)?;
            v = Expr::Bin {
                op,
                lhs: Box::new(v),
                rhs: Box::new(rhs),
                line,
            };
        }
        self.leave_level();
        Ok(v)
    }

    fn simple_expr(&mut self) -> Result<Expr, ParseError> {
        let line = self.cur.line;
        let e = match &self.cur.tok {
            Tok::Nil => {
                self.bump()?;
                Expr::Nil
            }
            Tok::True => {
                self.bump()?;
                Expr::True
            }
            Tok::False => {
                self.bump()?;
                Expr::False
            }
            Tok::Num(n) => {
                let n = *n;
                self.bump()?;
                Expr::Num(n)
            }
            Tok::Str(s) => {
                let s = s.clone();
                self.bump()?;
                Expr::Str(s)
            }
            Tok::Ellipsis => {
                self.bump()?;
                Expr::Vararg
            }
            Tok::LBrace => self.table_constructor()?,
            Tok::Function => {
                self.bump()?;
                let body = self.func_body(false, line)?;
                Expr::Func(body)
            }
            _ => self.primary_expr()?,
        };
        Ok(e)
    }

    fn primary_expr(&mut self) -> Result<Expr, ParseError> {
        let line = self.cur.line;
        let mut e = match &self.cur.tok {
            Tok::LParen => {
                self.bump()?;
                let inner = self.expr()?;
                self.expect_closing(&Tok::RParen, &Tok::LParen, line)?;
                Expr::Paren(Box::new(inner))
            }
            Tok::Name(s) => {
                let s = s.clone();
                self.bump()?;
                Expr::Name(s)
            }
            other => return self.err(format!("unexpected symbol near {}", other.describe())),
        };
        loop {
            match &self.cur.tok {
                Tok::Dot => {
                    let fline = self.cur.line;
                    self.bump()?;
                    let name = self.name()?;
                    e = Expr::Field {
                        obj: Box::new(e),
                        name,
                        line: fline,
                    };
                }
                Tok::LBracket => {
                    let fline = self.cur.line;
                    self.bump()?;
                    let key = self.expr()?;
                    self.expect(&Tok::RBracket)?;
                    e = Expr::Index {
                        obj: Box::new(e),
                        key: Box::new(key),
                        line: fline,
                    };
                }
                Tok::Colon => {
                    let cline = self.cur.line;
                    self.bump()?;
                    let method = self.name()?;
                    let (args, call_line) = self.func_args()?;
                    e = Expr::MethodCall {
                        obj: Box::new(e),
                        method,
                        args,
                        line: if call_line != 0 { cline } else { cline },
                    };
                }
                Tok::LParen | Tok::Str(_) | Tok::LBrace => {
                    let cline = self.cur.line;
                    let (args, _) = self.func_args()?;
                    e = Expr::Call {
                        func: Box::new(e),
                        args,
                        line: cline,
                    };
                }
                _ => break,
            }
        }
        Ok(e)
    }

    fn func_args(&mut self) -> Result<(Vec<Expr>, u32), ParseError> {
        let line = self.cur.line;
        let args = match &self.cur.tok {
            Tok::LParen => {
                let oline = self.cur.line;
                self.bump()?;
                let args = if self.is(&Tok::RParen) {
                    Vec::new()
                } else {
                    self.expr_list()?
                };
                self.expect_closing(&Tok::RParen, &Tok::LParen, oline)?;
                return Ok((args, line));
            }
            Tok::LBrace => vec![self.table_constructor()?],
            Tok::Str(s) => {
                let s = s.clone();
                self.bump()?;
                vec![Expr::Str(s)]
            }
            other => {
                return self.err(format!("function arguments expected near {}", other.describe()))
            }
        };
        Ok((args, line))
    }

    fn table_constructor(&mut self) -> Result<Expr, ParseError> {
        let line = self.cur.line;
        self.expect(&Tok::LBrace)?;
        let mut fields = Vec::new();
        let mut array_len = 0usize;
        let mut hash_len = 0usize;
        loop {
            if self.is(&Tok::RBrace) {
                break;
            }
            match &self.cur.tok {
                Tok::LBracket => {
                    self.bump()?;
                    let key = self.expr()?;
                    self.expect(&Tok::RBracket)?;
                    self.expect(&Tok::Assign)?;
                    let val = self.expr()?;
                    fields.push(TableField::Bracket { key, val });
                    hash_len += 1;
                }
                Tok::Name(s) => {
                    let name = s.clone();
                    let is_eq = matches!(self.peek_ahead()?.tok, Tok::Assign);
                    if is_eq {
                        self.bump()?; // name
                        self.bump()?; // =
                        let val = self.expr()?;
                        fields.push(TableField::Named { name, val });
                        hash_len += 1;
                    } else {
                        let v = self.expr()?;
                        fields.push(TableField::Pos(v));
                        array_len += 1;
                    }
                }
                _ => {
                    let v = self.expr()?;
                    fields.push(TableField::Pos(v));
                    array_len += 1;
                }
            }
            if !(self.test_next(&Tok::Comma)? || self.test_next(&Tok::Semi)?) {
                break;
            }
        }
        self.expect_closing(&Tok::RBrace, &Tok::LBrace, line)?;
        Ok(Expr::Table {
            fields,
            array_len,
            hash_len,
            line,
        })
    }
}

fn binop_of(t: &Tok) -> Option<BinOp> {
    Some(match t {
        Tok::Plus => BinOp::Add,
        Tok::Minus => BinOp::Sub,
        Tok::Star => BinOp::Mul,
        Tok::Slash => BinOp::Div,
        Tok::Percent => BinOp::Mod,
        Tok::Caret => BinOp::Pow,
        Tok::Concat => BinOp::Concat,
        Tok::Eq => BinOp::Eq,
        Tok::Ne => BinOp::Ne,
        Tok::Lt => BinOp::Lt,
        Tok::Le => BinOp::Le,
        Tok::Gt => BinOp::Gt,
        Tok::Ge => BinOp::Ge,
        Tok::And => BinOp::And,
        Tok::Or => BinOp::Or,
        _ => return None,
    })
}

/// Parse a whole chunk.
pub fn parse(source: &[u8], chunkname: &str) -> Result<Chunk, String> {
    let mut lx = Lexer::new(source);
    lx.skip_shebang();
    let cur = lx.next_token().map_err(|e| format!("{chunkname}:{}: {}", e.line, e.msg))?;
    let mut p = Parser {
        lx,
        cur,
        ahead: None,
        chunkname: chunkname.to_string(),
        depth: 0,
    };
    let block = p
        .chunk_until(|t| matches!(t, Tok::Eof))
        .map_err(|e| format!("{}:{}: {}", p.chunkname, e.line, e.msg))?;
    if !matches!(p.cur.tok, Tok::Eof) {
        return Err(format!(
            "{}:{}: '<eof>' expected near {}",
            p.chunkname,
            p.cur.line,
            p.cur.tok.describe()
        ));
    }
    Ok(Chunk { block })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(src: &str) -> Chunk {
        parse(src.as_bytes(), "=t").unwrap_or_else(|e| panic!("parse failed for {src:?}: {e}"))
    }

    #[test]
    fn parses_the_grammar() {
        ok("local a, b = 1, 2 print(a, b)");
        ok("local function f(...) return ... end");
        ok("function a.b.c:d(x) return self, x end");
        ok("for i = 1, 10, 2 do end");
        ok("for k, v in pairs(t) do end");
        ok("repeat local x = 1 until x == 1");
        ok("if a then elseif b then else end");
        ok("local t = {1, 2; x = 3, [y] = 4, f()}  ");
        ok("print'hi' print[[hi]] print{1}");
        ok("a, b.c, d[e] = 1, 2, 3");
        ok("local f = function() end; f()");
        ok("return;");
        ok("while true do break end");
    }

    #[test]
    fn syntax_errors_have_a_line() {
        let e = parse(b"local x =\n", "=t").unwrap_err();
        assert!(e.contains(":2:"), "{e}");
        let e = parse(b"if x then\n", "=t").unwrap_err();
        assert!(e.contains("'end' expected (to close 'if' at line 1)"), "{e}");
        assert!(parse(b"return 1 print(2)", "=t").is_err());
        assert!(parse(b"local f = function() return end print(f())", "=t").is_ok());
    }

    #[test]
    fn table_constructor_counts() {
        let c = ok("local t = {1, nil, 3, x = 1, [4] = 2}");
        match &c.block[0] {
            Stat::Local { exprs, .. } => match &exprs[0] {
                Expr::Table {
                    array_len,
                    hash_len,
                    ..
                } => {
                    assert_eq!(*array_len, 3);
                    assert_eq!(*hash_len, 2);
                }
                other => panic!("expected table, got {other:?}"),
            },
            other => panic!("unexpected {other:?}"),
        }
    }
}
