// lua/ luau tokenizer, ported from src/leakD/tokenizer.lua

use crate::num;
use crate::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LuaVersion {
    Lua51,
    LuaU,
}

impl LuaVersion {
    pub fn parse(s: &str) -> Option<LuaVersion> {
        match s {
            "Lua51" => Some(LuaVersion::Lua51),
            "LuaU" => Some(LuaVersion::LuaU),
            _ => None,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            LuaVersion::Lua51 => "Lua51",
            LuaVersion::LuaU => "LuaU",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokKind {
    Eof,
    Keyword,
    Symbol,
    Ident,
    Number,
    Str,
    InterpBegin,
    InterpMid,
    InterpEnd,
    InterpSimple,
}

#[derive(Clone, Debug)]
pub enum TokVal {
    None,
    Name(String),
    Bytes(Vec<u8>),
    Num(f64),
}

#[derive(Clone, Debug)]
pub struct Token {
    pub kind: TokKind,
    pub val: TokVal,
    pub text: String,
    pub start: usize,
    pub end: usize,
    pub line: u32,
    pub col: u32,
    pub end_line: u32,
    pub end_col: u32,
}

impl Token {
    pub fn name(&self) -> &str {
        match &self.val {
            TokVal::Name(s) => s,
            _ => "",
        }
    }
    pub fn bytes(&self) -> &[u8] {
        match &self.val {
            TokVal::Bytes(b) => b,
            _ => b"",
        }
    }
    pub fn num(&self) -> f64 {
        match self.val {
            TokVal::Num(n) => n,
            _ => 0.0,
        }
    }
}

pub struct Conventions {
    pub keywords: &'static [&'static str],
    pub symbols: &'static [&'static str],
    pub max_symbol_len: usize,
    pub decimal_separators: bool,
}

pub const KEYWORDS_51: &[&str] = &[
    "and", "break", "do", "else", "elseif", "end", "false", "for", "function", "if", "in", "local",
    "nil", "not", "or", "repeat", "return", "then", "true", "until", "while",
];

pub const KEYWORDS_U: &[&str] = &[
    "and", "break", "do", "else", "elseif", "end", "false", "for", "function", "if", "in", "local",
    "nil", "not", "or", "repeat", "return", "then", "true", "until", "while",
];

pub const SYMBOLS_51: &[&str] = &[
    "+", "-", "*", "/", "%", "^", "#", "==", "~=", "<=", ">=", "<", ">", "=", "(", ")", "{", "}",
    "[", "]", ";", ":", ",", ".", "..", "...",
];

pub const SYMBOLS_U: &[&str] = &[
    "+", "-", "*", "/", "%", "^", "#", "==", "~=", "<=", ">=", "<", ">", "=", "+=", "-=", "/=",
    "%=", "^=", "..=", "*=", "(", ")", "{", "}", "[", "]", ";", ":", ",", ".", "..", "...", "::",
    "->", "?", "|", "&", "//", "//=", "@",
];

pub fn conventions(v: LuaVersion) -> Conventions {
    match v {
        LuaVersion::Lua51 => Conventions {
            keywords: KEYWORDS_51,
            symbols: SYMBOLS_51,
            max_symbol_len: 3,
            decimal_separators: false,
        },
        LuaVersion::LuaU => Conventions {
            keywords: KEYWORDS_U,
            symbols: SYMBOLS_U,
            max_symbol_len: 3,
            decimal_separators: true,
        },
    }
}

fn is_ident(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

fn is_digit(c: u8) -> bool {
    c.is_ascii_digit()
}

fn is_hex(c: u8) -> bool {
    c.is_ascii_hexdigit()
}

fn is_ws(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r')
}

fn is_annotation_char(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'-' || c == b'_'
}

pub struct Lexer {
    pub src: Vec<u8>,
    pub idx: usize,
    len: usize,
    version: LuaVersion,
    pub allow_internal: bool,
    positions: Vec<(u32, u32)>,
    pub warnings: Vec<String>,
    // 0 normal brace, 1 brace opening an interpolated string expression
    brace_stack: Vec<u8>,
}

impl Lexer {
    pub fn new(src: &[u8], version: LuaVersion) -> Lexer {
        let mut l = Lexer {
            src: src.to_vec(),
            idx: 0,
            len: src.len(),
            version,
            allow_internal: false,
            positions: Vec::new(),
            warnings: Vec::new(),
            brace_stack: Vec::new(),
        };
        l.prepare_positions();
        l
    }

    fn prepare_positions(&mut self) {
        self.positions = position_table(&self.src);
    }
}

pub fn position_table(src: &[u8]) -> Vec<(u32, u32)> {
    let len = src.len();
    let mut pos = Vec::with_capacity(len + 1);
    pos.push((1u32, 1u32));
    let mut line = 1u32;
    let mut col = 1u32;
    let mut prev: Option<u8> = None;
    for &c in src {
        let paired = match prev {
            Some(p) => (p == b'\r' && c == b'\n') || (p == b'\n' && c == b'\r'),
            None => false,
        };
        if c == b'\r' || c == b'\n' {
            if !paired {
                line += 1;
            }
            col = 1;
            prev = if !paired { Some(c) } else { None };
        } else {
            col += 1;
            prev = None;
        }
        pos.push((line, col));
    }
    pos
}

impl Lexer {
    pub fn position(&self, i: usize) -> (u32, u32) {
        let i = if i > self.len { self.len } else { i };
        self.positions[i]
    }

    fn _unused_eof(&self) -> bool {
        self.idx >= self.len
    }

    fn peek(&self, n: usize) -> u8 {
        let i = self.idx + n;
        if i >= self.len {
            0
        } else {
            self.src[i]
        }
    }

    fn peek_eof(&self, n: usize) -> bool {
        self.idx + n >= self.len
    }

    fn get(&mut self) -> Result<u8, Error> {
        if self.idx >= self.len {
            return Err(self.err("Unexpected end of Input"));
        }
        let c = self.src[self.idx];
        self.idx += 1;
        Ok(c)
    }

    fn err(&self, msg: &str) -> Error {
        let (l, c) = self.position(self.idx);
        Error::Lex(format!("Lexing Error at Position {}:{}, {}", l, c, msg))
    }

    fn expect(&mut self, c: u8) -> Result<u8, Error> {
        if self.peek(0) != c || self.peek_eof(0) {
            return Err(self.err(&format!(
                "Unexpected char \"{}\"! Expected one of \"{}\"",
                escape(&[self.peek(0)]),
                c as char
            )));
        }
        self.idx += 1;
        Ok(c)
    }

    fn token(&mut self, start: usize, kind: TokKind, val: TokVal) -> Token {
        let (line, col) = self.position(start);
        let (end_line, end_col) = self.position(self.idx);
        let raw = &self.src[start..self.idx];
        Token {
            kind,
            val,
            text: String::from_utf8_lossy(raw).into_owned(),
            start,
            end: self.idx,
            line,
            col,
            end_line,
            end_col,
        }
    }

    fn annotation(&mut self) -> Result<Option<u8>, Error> {
        let c = self.peek(0);
        if !self.peek_eof(0) && (c == b'!' || c == b'@') {
            self.idx += 1;
            while !self.peek_eof(0) && is_annotation_char(self.peek(0)) {
                self.idx += 1;
            }
            return Ok(None);
        }
        Ok(Some(self.get()?))
    }

    fn skip_comment(&mut self) -> Result<bool, Error> {
        if self.peek(0) == b'-' && self.peek(1) == b'-' && !self.peek_eof(1) {
            self.idx += 2;
            if self.peek(0) == b'[' && !self.peek_eof(0) {
                self.idx += 1;
                let mut eq = 0;
                while self.peek(0) == b'=' && !self.peek_eof(0) {
                    self.idx += 1;
                    eq += 1;
                }
                if self.peek(0) == b'[' && !self.peek_eof(0) {
                    // long comment. annotations inside are skipped by the char scanner
                    loop {
                        let c = self.annotation()?;
                        if c == Some(b']') {
                            let mut eq2 = 0;
                            while self.peek(0) == b'=' && !self.peek_eof(0) {
                                self.idx += 1;
                                eq2 += 1;
                            }
                            if self.peek(0) == b']' && !self.peek_eof(0) && eq2 == eq {
                                self.idx += 1;
                                return Ok(true);
                            }
                        }
                    }
                }
                // not a long comment after all: continue as a line comment
            }
            while self.idx < self.len {
                if self.annotation()? == Some(b'\n') {
                    break;
                }
            }
            return Ok(true);
        }
        Ok(false)
    }

    fn skip_ws_comments(&mut self) -> Result<(), Error> {
        while self.skip_comment()? {}
        while !self.peek_eof(0) && is_ws(self.peek(0)) {
            self.idx += 1;
            while self.skip_comment()? {}
        }
        Ok(())
    }

    fn int(&mut self, hex: bool) -> String {
        let mut s = Vec::new();
        loop {
            let c = self.peek(0);
            if self.peek_eof(0) {
                break;
            }
            if if hex { is_hex(c) } else { is_digit(c) } {
                s.push(c);
                self.idx += 1;
            } else if self.version == LuaVersion::LuaU && c == b'_' {
                self.idx += 1;
            } else {
                break;
            }
        }
        String::from_utf8_lossy(&s).into_owned()
    }

    fn number(&mut self) -> Result<Token, Error> {
        let start = self.idx;
        let first = self.get()?;
        let mut source = vec![first];
        if first == b'0' && !self.peek_eof(0) && (self.peek(0) | 32) == b'b' {
            self.idx += 1;
            let s = self.int(false);
            let v = num::tonumber_base(s.as_bytes(), 2)
                .ok_or_else(|| self.err("invalid binary number"))?;
            return Ok(self.token(start, TokKind::Number, TokVal::Num(v)));
        }
        if first == b'0' && !self.peek_eof(0) && (self.peek(0) | 32) == b'x' {
            self.idx += 1;
            let s = self.int(true);
            let v = num::tonumber_base(s.as_bytes(), 16)
                .ok_or_else(|| self.err("invalid hexadecimal number"))?;
            return Ok(self.token(start, TokKind::Number, TokVal::Num(v)));
        }
        source.extend_from_slice(self.int(false).as_bytes());
        if self.peek(0) == b'.' && !self.peek_eof(0) {
            source.push(self.get()?);
            source.extend_from_slice(self.int(false).as_bytes());
        }
        if !self.peek_eof(0) && (self.peek(0) | 32) == b'e' {
            source.push(self.get()?);
            let c = self.peek(0);
            if !self.peek_eof(0) && (c == b'+' || c == b'-') {
                source.push(self.get()?);
            }
            let v = self.int(false);
            if v.is_empty() {
                return Err(self.err("Expected a Valid Exponent!"));
            }
            source.extend_from_slice(v.as_bytes());
        }
        let v = num::tonumber(&source).ok_or_else(|| self.err("invalid number"))?;
        Ok(self.token(start, TokKind::Number, TokVal::Num(v)))
    }

    fn ident(&mut self) -> Result<Token, Error> {
        let start = self.idx;
        let mut s = Vec::new();
        if !is_ident(self.peek(0)) || self.peek_eof(0) {
            return Err(self.err("expected an identifier"));
        }
        while !self.peek_eof(0) && is_ident(self.peek(0)) {
            s.push(self.peek(0));
            self.idx += 1;
        }
        let name = String::from_utf8_lossy(&s).into_owned();
        let kw = conventions(self.version).keywords.contains(&name.as_str());
        let tok = self.token(
            start,
            if kw { TokKind::Keyword } else { TokKind::Ident },
            TokVal::Name(name.clone()),
        );
        if !kw && !self.allow_internal && name.starts_with("__Prometheus0x5b_") {
            self.warnings.push(format!(
                "Warning at Position {}:{}, identifiers should not start with \"__Prometheus0x5b_\" as this may break the program",
                tok.line, tok.col
            ));
        }
        Ok(tok)
    }

    fn single_string(&mut self) -> Result<Token, Error> {
        let start = self.idx;
        let quote = self.get()?;
        let mut buf = Vec::new();
        loop {
            if self.peek_eof(0) {
                return Err(self.err("Unterminated String"));
            }
            let mut c = self.get()?;
            if c == quote {
                break;
            }
            if c == b'\n' || c == b'\r' {
                self.idx -= 1;
                return Err(self.err("Unterminated String"));
            }
            if c == b'\\' {
                c = self.get()?;
                match c {
                    b'a' => c = 7,
                    b'b' => c = 8,
                    b'f' => c = 12,
                    b'n' => c = 10,
                    b'r' => c = 13,
                    b't' => c = 9,
                    b'v' => c = 11,
                    b'\\' => c = b'\\',
                    b'"' => c = b'"',
                    b'\'' => c = b'\'',
                    _ if is_digit(c) => {
                        let mut s = vec![c];
                        if !self.peek_eof(0) && is_digit(self.peek(0)) {
                            s.push(self.get()?);
                        }
                        if !self.peek_eof(0) && is_digit(self.peek(0)) {
                            s.push(self.get()?);
                        }
                        let n: u32 = String::from_utf8_lossy(&s).parse().unwrap_or(0);
                        if n > 255 {
                            return Err(self.err("escape sequence too large"));
                        }
                        c = n as u8;
                    }
                    b'u' => {
                        self.expect(b'{')?;
                        let mut s = Vec::new();
                        while !self.peek_eof(0) && is_hex(self.peek(0)) {
                            s.push(self.get()?);
                        }
                        self.expect(b'}')?;
                        if s.is_empty() || s.len() > 16 {
                            return Err(self.err("invalid unicode escape"));
                        }
                        let cp = u32::from_str_radix(&String::from_utf8_lossy(&s), 16)
                            .map_err(|_| self.err("invalid unicode escape"))?;
                        if cp > 0x10FFFF {
                            return Err(self.err("invalid unicode escape"));
                        }
                        buf.extend_from_slice(&utf8_char(cp));
                        continue;
                    }
                    b'x' => {
                        let h = vec![self.get()?, self.get()?];
                        let n = u32::from_str_radix(&String::from_utf8_lossy(&h), 16)
                            .map_err(|_| self.err("invalid hex escape"))?;
                        c = n as u8;
                    }
                    b'z' => {
                        while !self.peek_eof(0) && is_ws(self.peek(0)) {
                            self.idx += 1;
                        }
                        continue;
                    }
                    _ => {}
                }
            }
            buf.push(c);
        }
        Ok(self.token(start, TokKind::Str, TokVal::Bytes(buf)))
    }

    fn interp_section(&mut self, start: usize, first: bool) -> Result<Token, Error> {
        if first {
            self.idx += 1;
        }
        let mut buf = Vec::new();
        loop {
            if self.peek_eof(0) {
                return Err(self.err("Unterminated String"));
            }
            let c = self.peek(0);
            match c {
                b'`' => {
                    self.idx += 1;
                    let kind = if first {
                        TokKind::InterpSimple
                    } else {
                        TokKind::InterpEnd
                    };
                    return Ok(self.token(start, kind, TokVal::Bytes(buf)));
                }
                b'{' => {
                    if !self.peek_eof(1) && self.peek(1) == b'{' {
                        return Err(self.err(
                            "Double braces are not permitted within interpolated strings; did you mean '\\{'?",
                        ));
                    }
                    self.idx += 1;
                    self.brace_stack.push(1);
                    let kind = if first {
                        TokKind::InterpBegin
                    } else {
                        TokKind::InterpMid
                    };
                    return Ok(self.token(start, kind, TokVal::Bytes(buf)));
                }
                b'\n' | b'\r' => return Err(self.err("Unterminated String")),
                b'\\' => {
                    self.idx += 1;
                    let e = self.get()?;
                    match e {
                        b'a' => buf.push(7),
                        b'b' => buf.push(8),
                        b'f' => buf.push(12),
                        b'n' => buf.push(10),
                        b'r' => buf.push(13),
                        b't' => buf.push(9),
                        b'v' => buf.push(11),
                        b'\\' => buf.push(b'\\'),
                        b'"' => buf.push(b'"'),
                        b'\'' => buf.push(b'\''),
                        b'`' => buf.push(b'`'),
                        b'{' => buf.push(b'{'),
                        b'\n' => buf.push(b'\n'),
                        b'\r' => {
                            if !self.peek_eof(0) && self.peek(0) == b'\n' {
                                self.idx += 1;
                            }
                            buf.push(b'\n')
                        }
                        _ if is_digit(e) => {
                            let mut ds = vec![e];
                            if !self.peek_eof(0) && is_digit(self.peek(0)) {
                                ds.push(self.get()?);
                            }
                            if !self.peek_eof(0) && is_digit(self.peek(0)) {
                                ds.push(self.get()?);
                            }
                            let n: u32 = String::from_utf8_lossy(&ds).parse().unwrap_or(0);
                            if n > 255 {
                                return Err(self.err("escape sequence too large"));
                            }
                            buf.push(n as u8)
                        }
                        b'u' => {
                            self.expect(b'{')?;
                            let mut hs = Vec::new();
                            while !self.peek_eof(0) && is_hex(self.peek(0)) {
                                hs.push(self.get()?);
                            }
                            self.expect(b'}')?;
                            if hs.is_empty() || hs.len() > 16 {
                                return Err(self.err("invalid unicode escape"));
                            }
                            let cp = u32::from_str_radix(&String::from_utf8_lossy(&hs), 16)
                                .map_err(|_| self.err("invalid unicode escape"))?;
                            if cp > 0x10FFFF {
                                return Err(self.err("invalid unicode escape"));
                            }
                            buf.extend_from_slice(&utf8_char(cp));
                        }
                        b'x' => {
                            let h = vec![self.get()?, self.get()?];
                            let n = u32::from_str_radix(&String::from_utf8_lossy(&h), 16)
                                .map_err(|_| self.err("invalid hex escape"))?;
                            buf.push(n as u8);
                        }
                        b'z' => {
                            while !self.peek_eof(0) && is_ws(self.peek(0)) {
                                self.idx += 1;
                            }
                        }
                        _ => buf.push(e),
                    }
                }
                _ => {
                    self.idx += 1;
                    buf.push(c);
                }
            }
        }
    }

    // returns None if this is not a long string
    fn long_string(&mut self) -> Result<Option<Token>, Error> {
        let start = self.idx;
        if self.peek_eof(0) || self.peek(0) != b'[' {
            return Ok(None);
        }
        self.idx += 1;
        let mut eq = 0;
        while !self.peek_eof(0) && self.peek(0) == b'=' {
            self.idx += 1;
            eq += 1;
        }
        if self.peek_eof(0) || self.peek(0) != b'[' {
            self.idx = start;
            return Ok(None);
        }
        self.idx += 1;
        // skip one leading newline (cr, lf, crlf, lfcr)
        if !self.peek_eof(0) && (self.peek(0) == b'\n' || self.peek(0) == b'\r') {
            let c = self.get()?;
            let n = self.peek(0);
            if !self.peek_eof(0) && ((c == b'\r' && n == b'\n') || (c == b'\n' && n == b'\r')) {
                self.idx += 1;
            }
        }
        let mut val = Vec::new();
        loop {
            let mut c = self.get()?;
            if c == b'\n' || c == b'\r' {
                let n = self.peek(0);
                if !self.peek_eof(0) && ((c == b'\r' && n == b'\n') || (c == b'\n' && n == b'\r')) {
                    self.idx += 1;
                }
                c = b'\n';
            }
            if c == b']' {
                let mut got = 0;
                let mut eqs = Vec::new();
                while !self.peek_eof(0) && self.peek(0) == b'=' {
                    eqs.push(b'=');
                    self.idx += 1;
                    got += 1;
                }
                if !self.peek_eof(0) && self.peek(0) == b']' && got == eq {
                    self.idx += 1;
                    return Ok(Some(self.token(start, TokKind::Str, TokVal::Bytes(val))));
                }
                val.push(c);
                val.extend_from_slice(&eqs);
                continue;
            }
            val.push(c);
        }
    }

    fn symbol(&mut self) -> Result<Token, Error> {
        let start = self.idx;
        let conv = conventions(self.version);
        let max = conv.max_symbol_len.min(self.len - self.idx);
        for n in (1..=max).rev() {
            let s = &self.src[self.idx..self.idx + n];
            if let Ok(t) = std::str::from_utf8(s) {
                if conv.symbols.contains(&t) {
                    self.idx += n;
                    return Ok(self.token(start, TokKind::Symbol, TokVal::Name(t.to_string())));
                }
            }
        }
        Err(self.err("Unknown Symbol"))
    }

    pub fn next_token(&mut self) -> Result<Token, Error> {
        self.skip_ws_comments()?;
        let start = self.idx;
        if start >= self.len {
            return Ok(self.token(start, TokKind::Eof, TokVal::None));
        }
        // skip a shebang line at the very start
        if start == 0 && self.peek(0) == b'#' && self.peek(1) == b'!' {
            while !self.peek_eof(0) && self.peek(0) != b'\n' {
                self.idx += 1;
            }
            return self.next_token();
        }
        let c = self.peek(0);
        if is_digit(c) {
            return self.number();
        }
        if is_ident(c) {
            return self.ident();
        }
        if c == b'"' || c == b'\'' {
            return self.single_string();
        }
        if c == b'[' {
            if let Some(t) = self.long_string()? {
                return Ok(t);
            }
        }
        if c == b'.' && self.peek(1).is_ascii_digit() && !self.peek_eof(1) {
            return self.number();
        }
        if c == b'`' {
            if self.version != LuaVersion::LuaU {
                return Err(self.err(&format!("Unexpected char \"{}\"!", c as char)));
            }
            return self.interp_section(start, true);
        }
        if c == b'{' {
            let t = self.symbol()?;
            if !self.brace_stack.is_empty() {
                self.brace_stack.push(0);
            }
            return Ok(t);
        }
        if c == b'}' {
            if let Some(top) = self.brace_stack.pop() {
                if top == 1 {
                    self.idx += 1;
                    return self.interp_section(start, false);
                }
                self.idx += 1;
                return Ok(self.token(start, TokKind::Symbol, TokVal::Name("}".into())));
            }
        }
        let conv = conventions(self.version);
        if let Ok(s) = std::str::from_utf8(&self.src[self.idx..self.idx + 1]) {
            if "(){}[];:,.+-*/%^#=~<>|&?@".contains(s) {
                let _ = conv;
                return self.symbol();
            }
        }
        Err(self.err(&format!("Unexpected char \"{}\"!", escape(&[c]))))
    }

    pub fn scan_all(&mut self) -> Result<Vec<Token>, Error> {
        let mut out = Vec::new();
        loop {
            let t = self.next_token()?;
            let done = t.kind == TokKind::Eof;
            out.push(t);
            if done {
                break;
            }
        }
        Ok(out)
    }
}

pub fn escape(b: &[u8]) -> String {
    let mut s = String::new();
    for &c in b {
        if (32..=126).contains(&c) && c != b'\\' && c != b'"' && c != b'\'' {
            s.push(c as char);
        } else if c == b'\\' {
            s.push_str("\\\\");
        } else if c == b'\n' {
            s.push_str("\\n");
        } else if c == b'\r' {
            s.push_str("\\r");
        } else if c == b'"' {
            s.push_str("\\\"");
        } else if c == b'\'' {
            s.push_str("\\'");
        } else {
            s.push_str(&format!("\\{:03}", c));
        }
    }
    s
}

pub fn utf8_char(cp: u32) -> Vec<u8> {
    if cp < 128 {
        return vec![cp as u8];
    }
    let mut out = Vec::new();
    if cp < 0x800 {
        out.push(0xC0 | (cp >> 6) as u8);
        out.push(0x80 | (cp & 0x3F) as u8);
    } else if cp < 0x10000 {
        out.push(0xE0 | (cp >> 12) as u8);
        out.push(0x80 | ((cp >> 6) & 0x3F) as u8);
        out.push(0x80 | (cp & 0x3F) as u8);
    } else {
        out.push(0xF0 | (cp >> 18) as u8);
        out.push(0x80 | ((cp >> 12) & 0x3F) as u8);
        out.push(0x80 | ((cp >> 6) & 0x3F) as u8);
        out.push(0x80 | (cp & 0x3F) as u8);
    }
    out
}
