//! Lua 5.1 lexer, byte-exact with the reference `llex.c`.
//!
//! Differences from `minify/lexer.rs` (which only needs spans to rewrite source):
//! here every token carries a decoded value — string literals unescaped,
//! numbers parsed — because the code generator emits them into the constant
//! pool. Escape handling, numeral scanning, long brackets and line counting all
//! follow `llex.c` so error messages and edge cases agree with `luac5.1`.

use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    // keywords
    And,
    Break,
    Do,
    Else,
    Elseif,
    End,
    False,
    For,
    Function,
    If,
    In,
    Local,
    Nil,
    Not,
    Or,
    Repeat,
    Return,
    Then,
    True,
    Until,
    While,
    // symbols
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Caret,
    Hash,
    Eq,      // ==
    Ne,      // ~=
    Le,      // <=
    Ge,      // >=
    Lt,
    Gt,
    Assign,  // =
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Semi,
    Colon,
    Comma,
    Dot,
    Concat,  // ..
    Ellipsis, // ...
    // literals / names
    Name(String),
    Str(Vec<u8>),
    Num(f64),
    Eof,
}

impl Tok {
    /// How the token is named in syntax error messages (`luaX_token2str`).
    pub fn describe(&self) -> String {
        let kw = |s: &str| format!("'{s}'");
        match self {
            Tok::And => kw("and"),
            Tok::Break => kw("break"),
            Tok::Do => kw("do"),
            Tok::Else => kw("else"),
            Tok::Elseif => kw("elseif"),
            Tok::End => kw("end"),
            Tok::False => kw("false"),
            Tok::For => kw("for"),
            Tok::Function => kw("function"),
            Tok::If => kw("if"),
            Tok::In => kw("in"),
            Tok::Local => kw("local"),
            Tok::Nil => kw("nil"),
            Tok::Not => kw("not"),
            Tok::Or => kw("or"),
            Tok::Repeat => kw("repeat"),
            Tok::Return => kw("return"),
            Tok::Then => kw("then"),
            Tok::True => kw("true"),
            Tok::Until => kw("until"),
            Tok::While => kw("while"),
            Tok::Plus => kw("+"),
            Tok::Minus => kw("-"),
            Tok::Star => kw("*"),
            Tok::Slash => kw("/"),
            Tok::Percent => kw("%"),
            Tok::Caret => kw("^"),
            Tok::Hash => kw("#"),
            Tok::Eq => kw("=="),
            Tok::Ne => kw("~="),
            Tok::Le => kw("<="),
            Tok::Ge => kw(">="),
            Tok::Lt => kw("<"),
            Tok::Gt => kw(">"),
            Tok::Assign => kw("="),
            Tok::LParen => kw("("),
            Tok::RParen => kw(")"),
            Tok::LBrace => kw("{"),
            Tok::RBrace => kw("}"),
            Tok::LBracket => kw("["),
            Tok::RBracket => kw("]"),
            Tok::Semi => kw(";"),
            Tok::Colon => kw(":"),
            Tok::Comma => kw(","),
            Tok::Dot => kw("."),
            Tok::Concat => kw(".."),
            Tok::Ellipsis => kw("..."),
            Tok::Name(_) => "<name>".to_string(),
            Tok::Str(_) => "<string>".to_string(),
            Tok::Num(_) => "<number>".to_string(),
            Tok::Eof => "<eof>".to_string(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Token {
    pub tok: Tok,
    pub line: u32,
    /// byte offset of the first character
    pub start: usize,
}

#[derive(Debug, Clone)]
pub struct LexError {
    pub line: u32,
    pub msg: String,
}

impl fmt::Display for LexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}: {}", "input", self.line, self.msg)
    }
}

pub struct Lexer<'a> {
    b: &'a [u8],
    pos: usize,
    line: u32,
}

fn is_digit(c: u8) -> bool {
    c.is_ascii_digit()
}
fn is_hex(c: u8) -> bool {
    c.is_ascii_hexdigit()
}
fn is_alpha(c: u8) -> bool {
    c.is_ascii_alphabetic() || c == b'_'
}
fn is_alnum(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// `luaO_str2d`: parse a complete numeral the way 5.1.5 does.
///
/// Accepts a decimal float or a `0x` hex integer (with optional exponent in
/// the hex case — 5.1 does not actually support `p` exponents: `lua_str2number`
/// is `strtod`, which on glibc does accept them, so we follow strtod closely:
/// leading hex float forms are accepted only if fully consumed).
fn parse_number(text: &str) -> Option<f64> {
    let s = text.trim();
    if s.is_empty() {
        return None;
    }
    // hexadecimal integer (strtod also takes 0x… hex floats; accept hex digits
    // and an optional . / p exponent to match glibc strtod)
    let bytes = s.as_bytes();
    let (neg, rest) = if bytes[0] == b'-' || bytes[0] == b'+' {
        (bytes[0] == b'-', &s[1..])
    } else {
        (false, s)
    };
    if rest.len() >= 2 && rest.as_bytes()[0] == b'0' && (rest.as_bytes()[1] | 0x20) == b'x'
    {
        let body = &rest[2..];
        let mut i = 0;
        let hex_bytes = body.as_bytes();
        let mut mantissa: f64 = 0.0;
        let mut any = false;
        while i < hex_bytes.len() && is_hex(hex_bytes[i]) {
            mantissa = mantissa * 16.0 + (hex_bytes[i] as char).to_digit(16).unwrap() as f64;
            i += 1;
            any = true;
        }
        if i < hex_bytes.len() && hex_bytes[i] == b'.' {
            i += 1;
            let mut scale = 1.0 / 16.0;
            while i < hex_bytes.len() && is_hex(hex_bytes[i]) {
                mantissa += (hex_bytes[i] as char).to_digit(16).unwrap() as f64 * scale;
                scale /= 16.0;
                i += 1;
                any = true;
            }
        }
        if !any {
            return None;
        }
        if i < hex_bytes.len() && (hex_bytes[i] | 0x20) == b'p' {
            i += 1;
            let mut esign = 1.0;
            if i < hex_bytes.len() && (hex_bytes[i] == b'+' || hex_bytes[i] == b'-') {
                if hex_bytes[i] == b'-' {
                    esign = -1.0;
                }
                i += 1;
            }
            let ds = i;
            let mut exp: f64 = 0.0;
            while i < hex_bytes.len() && is_digit(hex_bytes[i]) {
                exp = exp * 10.0 + (hex_bytes[i] - b'0') as f64;
                i += 1;
            }
            if i == ds {
                return None;
            }
            mantissa *= (2.0f64).powf(esign * exp);
        }
        if i != hex_bytes.len() {
            return None;
        }
        return Some(if neg { -mantissa } else { mantissa });
    }
    // decimal: digits [. digits] [e [+-] digits]
    let mut i = 0;
    let mut digits = 0;
    while i < bytes.len() && is_digit(bytes[i]) {
        i += 1;
        digits += 1;
    }
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        while i < bytes.len() && is_digit(bytes[i]) {
            i += 1;
            digits += 1;
        }
    }
    if digits == 0 {
        return None;
    }
    if i < bytes.len() && (bytes[i] | 0x20) == b'e' {
        i += 1;
        if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
            i += 1;
        }
        let ds = i;
        while i < bytes.len() && is_digit(bytes[i]) {
            i += 1;
        }
        if i == ds {
            return None;
        }
    }
    if i != bytes.len() {
        return None;
    }
    s.parse::<f64>().ok()
}

impl<'a> Lexer<'a> {
    pub fn new(src: &'a [u8]) -> Lexer<'a> {
        Lexer {
            b: src,
            pos: 0,
            line: 1,
        }
    }

    /// Skip a UTF-8 BOM and a leading `#!` line (what `luaL_loadfile` does).
    pub fn skip_shebang(&mut self) {
        if self.b.len() >= 3 && self.b[0] == 0xEF && self.b[1] == 0xBB && self.b[2] == 0xBF {
            self.pos = 3;
        }
        if self.pos < self.b.len() && self.b[self.pos] == b'#' {
            while self.pos < self.b.len() && self.b[self.pos] != b'\n' {
                self.pos += 1;
            }
        }
    }

    fn cur(&self) -> Option<u8> {
        self.b.get(self.pos).copied()
    }

    fn err<T>(&self, msg: impl Into<String>) -> Result<T, LexError> {
        Err(LexError {
            line: self.line,
            msg: msg.into(),
        })
    }

    fn newline(&mut self) {
        // `inclinenumber`: consume one of \n / \r, and a following opposite one
        let old = self.b[self.pos];
        self.pos += 1;
        if let Some(c) = self.cur() {
            if (c == b'\n' || c == b'\r') && c != old {
                self.pos += 1;
            }
        }
        self.line += 1;
    }

    /// `skip_sep`: returns `count` for a long bracket opener/closer (`[==`),
    /// `-count-1` for a malformed one (`[==x`).
    fn skip_sep(&mut self) -> i32 {
        let s = self.b[self.pos];
        let mut count = 0i32;
        self.pos += 1;
        while self.cur() == Some(b'=') {
            self.pos += 1;
            count += 1;
        }
        if self.cur() == Some(s) {
            count
        } else {
            -count - 1
        }
    }

    /// Read a long bracket body, assuming the opener's second `[` (or `]` for a
    /// comment closer is only used for the `sep` match) is next.
    fn read_long(&mut self, sep: i32, capture: bool) -> Result<Vec<u8>, LexError> {
        let mut out = Vec::new();
        // skip the second `[`
        self.pos += 1;
        if matches!(self.cur(), Some(b'\n') | Some(b'\r')) {
            self.newline();
        }
        loop {
            match self.cur() {
                None => {
                    return self.err(if capture {
                        "unfinished long string"
                    } else {
                        "unfinished long comment"
                    })
                }
                Some(b']') => {
                    let start = self.pos;
                    if self.skip_sep() == sep {
                        self.pos += 1; // second `]`
                        return Ok(out);
                    }
                    // A closing-bracket candidate with the wrong number of
                    // `=` characters is ordinary body text. `skip_sep` scans
                    // ahead, so restore and consume only this first `]`.
                    self.pos = start + 1;
                    if capture {
                        out.push(b']');
                    }
                }
                Some(c) if c == b'\n' || c == b'\r' => {
                    if capture {
                        out.push(b'\n');
                    }
                    self.newline();
                }
                Some(c) => {
                    if capture {
                        out.push(c);
                    }
                    self.pos += 1;
                }
            }
        }
    }

    fn read_short_string(&mut self, quote: u8) -> Result<Vec<u8>, LexError> {
        self.pos += 1; // skip opening quote
        let mut out = Vec::new();
        loop {
            match self.cur() {
                None => return self.err("unfinished string"),
                Some(c) if c == quote => {
                    self.pos += 1;
                    return Ok(out);
                }
                Some(c) if c == b'\n' || c == b'\r' => return self.err("unfinished string"),
                Some(b'\\') => {
                    self.pos += 1;
                    let e = match self.cur() {
                        None => return self.err("unfinished string"),
                        Some(c) => c,
                    };
                    match e {
                        b'a' => {
                            out.push(7);
                            self.pos += 1;
                        }
                        b'b' => {
                            out.push(8);
                            self.pos += 1;
                        }
                        b'f' => {
                            out.push(12);
                            self.pos += 1;
                        }
                        b'n' => {
                            out.push(b'\n');
                            self.pos += 1;
                        }
                        b'r' => {
                            out.push(b'\r');
                            self.pos += 1;
                        }
                        b't' => {
                            out.push(b'\t');
                            self.pos += 1;
                        }
                        b'v' => {
                            out.push(11);
                            self.pos += 1;
                        }
                        b'\n' | b'\r' => {
                            out.push(b'\n');
                            self.newline();
                        }
                        c if is_digit(c) => {
                            let mut v: u32 = 0;
                            let mut n = 0;
                            while n < 3 {
                                match self.cur() {
                                    Some(d) if is_digit(d) => {
                                        v = v * 10 + (d - b'0') as u32;
                                        self.pos += 1;
                                        n += 1;
                                    }
                                    _ => break,
                                }
                            }
                            if v > 255 {
                                return self.err("escape sequence too large");
                            }
                            out.push(v as u8);
                        }
                        other => {
                            // `\x` is `x` (handles \\ \" \' \? and anything else)
                            out.push(other);
                            self.pos += 1;
                        }
                    }
                }
                Some(c) => {
                    out.push(c);
                    self.pos += 1;
                }
            }
        }
    }

    fn read_numeral(&mut self) -> Result<Tok, LexError> {
        let start = self.pos;
        // `read_numeral`: digits and dots, then optional exponent, then alnum/_
        while let Some(c) = self.cur() {
            if is_digit(c) || c == b'.' {
                self.pos += 1;
            } else {
                break;
            }
        }
        if matches!(self.cur(), Some(b'E') | Some(b'e')) {
            self.pos += 1;
            if matches!(self.cur(), Some(b'+') | Some(b'-')) {
                self.pos += 1;
            }
        }
        while let Some(c) = self.cur() {
            if is_alnum(c) {
                self.pos += 1;
            } else {
                break;
            }
        }
        let text = String::from_utf8_lossy(&self.b[start..self.pos]).into_owned();
        match parse_number(&text) {
            Some(v) => Ok(Tok::Num(v)),
            None => self.err(format!("malformed number near '{text}'")),
        }
    }

    pub fn next_token(&mut self) -> Result<Token, LexError> {
        loop {
            let start = self.pos;
            let line = self.line;
            let c = match self.cur() {
                None => {
                    return Ok(Token {
                        tok: Tok::Eof,
                        line,
                        start,
                    })
                }
                Some(c) => c,
            };
            let tok = match c {
                b'\n' | b'\r' => {
                    self.newline();
                    continue;
                }
                b' ' | b'\t' | 0x0b | 0x0c => {
                    self.pos += 1;
                    continue;
                }
                b'-' => {
                    self.pos += 1;
                    if self.cur() != Some(b'-') {
                        Tok::Minus
                    } else {
                        self.pos += 1;
                        if self.cur() == Some(b'[') {
                            let sep = self.skip_sep();
                            if sep >= 0 {
                                self.read_long(sep, false)?;
                                continue;
                            }
                            // not a long comment: the `[` is part of the text
                        }
                        while let Some(ch) = self.cur() {
                            if ch == b'\n' || ch == b'\r' {
                                break;
                            }
                            self.pos += 1;
                        }
                        continue;
                    }
                }
                b'[' => {
                    let sep = self.skip_sep();
                    if sep >= 0 {
                        let s = self.read_long(sep, true)?;
                        Tok::Str(s)
                    } else if sep == -1 {
                        Tok::LBracket
                    } else {
                        return self.err("invalid long string delimiter");
                    }
                }
                b'=' => {
                    self.pos += 1;
                    if self.cur() == Some(b'=') {
                        self.pos += 1;
                        Tok::Eq
                    } else {
                        Tok::Assign
                    }
                }
                b'<' => {
                    self.pos += 1;
                    if self.cur() == Some(b'=') {
                        self.pos += 1;
                        Tok::Le
                    } else {
                        Tok::Lt
                    }
                }
                b'>' => {
                    self.pos += 1;
                    if self.cur() == Some(b'=') {
                        self.pos += 1;
                        Tok::Ge
                    } else {
                        Tok::Gt
                    }
                }
                b'~' => {
                    self.pos += 1;
                    if self.cur() == Some(b'=') {
                        self.pos += 1;
                        Tok::Ne
                    } else {
                        return self.err(format!("unexpected symbol near '~'"));
                    }
                }
                b'"' | b'\'' => {
                    let s = self.read_short_string(c)?;
                    Tok::Str(s)
                }
                b'.' => {
                    if matches!(self.b.get(self.pos + 1), Some(d) if is_digit(*d)) {
                        self.read_numeral()?
                    } else {
                        self.pos += 1;
                        if self.cur() == Some(b'.') {
                            self.pos += 1;
                            if self.cur() == Some(b'.') {
                                self.pos += 1;
                                Tok::Ellipsis
                            } else {
                                Tok::Concat
                            }
                        } else {
                            Tok::Dot
                        }
                    }
                }
                c if is_digit(c) => self.read_numeral()?,
                c if is_alpha(c) => {
                    let s0 = self.pos;
                    while let Some(ch) = self.cur() {
                        if is_alnum(ch) {
                            self.pos += 1;
                        } else {
                            break;
                        }
                    }
                    let w = &self.b[s0..self.pos];
                    match w {
                        b"and" => Tok::And,
                        b"break" => Tok::Break,
                        b"do" => Tok::Do,
                        b"else" => Tok::Else,
                        b"elseif" => Tok::Elseif,
                        b"end" => Tok::End,
                        b"false" => Tok::False,
                        b"for" => Tok::For,
                        b"function" => Tok::Function,
                        b"if" => Tok::If,
                        b"in" => Tok::In,
                        b"local" => Tok::Local,
                        b"nil" => Tok::Nil,
                        b"not" => Tok::Not,
                        b"or" => Tok::Or,
                        b"repeat" => Tok::Repeat,
                        b"return" => Tok::Return,
                        b"then" => Tok::Then,
                        b"true" => Tok::True,
                        b"until" => Tok::Until,
                        b"while" => Tok::While,
                        other => Tok::Name(String::from_utf8_lossy(other).into_owned()),
                    }
                }
                other => {
                    self.pos += 1;
                    match other {
                        b'+' => Tok::Plus,
                        b'*' => Tok::Star,
                        b'/' => Tok::Slash,
                        b'%' => Tok::Percent,
                        b'^' => Tok::Caret,
                        b'#' => Tok::Hash,
                        b'(' => Tok::LParen,
                        b')' => Tok::RParen,
                        b'{' => Tok::LBrace,
                        b'}' => Tok::RBrace,
                        b']' => Tok::RBracket,
                        b';' => Tok::Semi,
                        b':' => Tok::Colon,
                        b',' => Tok::Comma,
                        _ => {
                            return self.err(format!(
                                "unexpected symbol near '{}'",
                                (other as char).escape_default()
                            ))
                        }
                    }
                }
            };
            return Ok(Token {
                tok,
                line,
                start,
            });
        }
    }
}

/// Tokenize the whole input. Used by the lexer tests and as a convenience; the
/// parser drives the lexer token by token through [`Parser`](super::parser::Parser).
pub fn lex_all(src: &[u8]) -> Result<Vec<Token>, LexError> {
    let mut lx = Lexer::new(src);
    lx.skip_shebang();
    let mut out = Vec::new();
    loop {
        let t = lx.next_token()?;
        let eof = t.tok == Tok::Eof;
        out.push(t);
        if eof {
            break;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(src: &str) -> Vec<Tok> {
        lex_all(src.as_bytes())
            .unwrap()
            .into_iter()
            .map(|t| t.tok)
            .collect()
    }

    #[test]
    fn numbers_follow_llex() {
        assert_eq!(
            kinds("0x10 .5 1. 1E+2 5e-1"),
            vec![
                Tok::Num(16.0),
                Tok::Num(0.5),
                Tok::Num(1.0),
                Tok::Num(100.0),
                Tok::Num(0.5),
                Tok::Eof
            ]
        );
        // `1..2` is a malformed number in 5.1.5 (read_numeral eats the dots)
        assert!(lex_all(b"1..2").is_err());
    }

    #[test]
    fn string_escapes_match_reference() {
        let t = lex_all(br#""a\nb\65\x\t\"\\""#).unwrap();
        assert_eq!(t[0].tok, Tok::Str(b"a\nbAx\t\"\\".to_vec()));
        assert!(lex_all(br#""\256""#).is_err());
    }

    #[test]
    fn long_strings_strip_first_newline() {
        let t = lex_all(b"[==[\nhi]]there]==]").unwrap();
        assert_eq!(t[0].tok, Tok::Str(b"hi]]there".to_vec()));
        let t = lex_all(b"[[\r\nab\r\ncd]]").unwrap();
        assert_eq!(t[0].tok, Tok::Str(b"ab\ncd".to_vec()));
    }

    #[test]
    fn comments_and_lines_are_counted() {
        let toks = lex_all(b"-- comment\n--[[\nlong\n]]\nlocal x").unwrap();
        assert_eq!(toks[0].tok, Tok::Local);
        assert_eq!(toks[0].line, 5);
    }
}
