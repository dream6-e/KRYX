// small json codec matching leakD/src/leakD/json.lua

use std::collections::BTreeMap;

use crate::lex::utf8_char;
use crate::num;
use crate::Error;

#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(BTreeMap<String, Json>),
}

pub fn is_valid_utf8(v: &[u8]) -> bool {
    std::str::from_utf8(v).is_ok()
}

fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 32 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn encode(v: &Json) -> String {
    fn go(v: &Json, out: &mut String) {
        match v {
            Json::Null => out.push_str("null"),
            Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Json::Num(n) => out.push_str(&num::format_g(*n, 17)),
            Json::Str(s) => out.push_str(&quote(s)),
            Json::Arr(items) => {
                out.push('[');
                for (i, x) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    go(x, out);
                }
                out.push(']');
            }
            Json::Obj(m) => {
                out.push('{');
                for (i, (k, x)) in m.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    out.push_str(&quote(k));
                    out.push(':');
                    go(x, out);
                }
                out.push('}');
            }
        }
    }
    let mut out = String::new();
    go(v, &mut out);
    out
}

struct Dec<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> Dec<'a> {
    fn fail<T>(&self, msg: &str) -> Result<T, Error> {
        Err(Error::General(format!(
            "Invalid JSON at byte {}: {}",
            self.i, msg
        )))
    }

    fn ws(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\t' | b'\r' | b'\n') {
            self.i += 1;
        }
    }

    fn peek(&self) -> u8 {
        if self.i < self.b.len() {
            self.b[self.i]
        } else {
            0
        }
    }

    fn string(&mut self) -> Result<String, Error> {
        self.i += 1;
        let mut out: Vec<u8> = Vec::new();
        while self.i < self.b.len() {
            let c = self.b[self.i];
            self.i += 1;
            if c == b'"' {
                return String::from_utf8(out)
                    .map_err(|_| Error::General("Invalid JSON: invalid UTF-8".into()));
            }
            if c == b'\\' {
                let e = self.peek();
                self.i += 1;
                match e {
                    b'"' => out.push(b'"'),
                    b'\\' => out.push(b'\\'),
                    b'/' => out.push(b'/'),
                    b'b' => out.push(8),
                    b'f' => out.push(12),
                    b'n' => out.push(b'\n'),
                    b'r' => out.push(b'\r'),
                    b't' => out.push(b'\t'),
                    b'u' => {
                        let mut cp = self.hex4()?;
                        if (0xD800..=0xDBFF).contains(&cp) {
                            if self.peek() != b'\\' || self.b.get(self.i + 1) != Some(&b'u') {
                                return self.fail("missing low surrogate");
                            }
                            self.i += 2;
                            let low = self.hex4()?;
                            if !(0xDC00..=0xDFFF).contains(&low) {
                                return self.fail("invalid low surrogate");
                            }
                            cp = 0x10000 + (cp - 0xD800) * 1024 + low - 0xDC00;
                        } else if (0xDC00..=0xDFFF).contains(&cp) {
                            return self.fail("unexpected low surrogate");
                        }
                        out.extend_from_slice(&utf8_char(cp));
                    }
                    _ => return self.fail("invalid escape"),
                }
            } else if c < 32 {
                return self.fail("unescaped control character");
            } else {
                out.push(c);
            }
        }
        self.fail("unterminated string")
    }

    fn hex4(&mut self) -> Result<u32, Error> {
        if self.i + 4 > self.b.len() {
            return self.fail("invalid Unicode escape");
        }
        let s = std::str::from_utf8(&self.b[self.i..self.i + 4])
            .map_err(|_| Error::General("Invalid JSON: invalid UTF-8".into()))?;
        let v = u32::from_str_radix(s, 16)
            .map_err(|_| Error::General("Invalid JSON: invalid Unicode escape".into()))?;
        self.i += 4;
        Ok(v)
    }

    fn value(&mut self, depth: usize) -> Result<Json, Error> {
        if depth > 256 {
            return self.fail("nesting too deep");
        }
        self.ws();
        let c = self.peek();
        if c == b'"' {
            return Ok(Json::Str(self.string()?));
        }
        if c == b'[' {
            self.i += 1;
            let mut out = Vec::new();
            self.ws();
            if self.peek() != b']' {
                loop {
                    out.push(self.value(depth + 1)?);
                    self.ws();
                    let d = self.peek();
                    if d == b']' {
                        break;
                    }
                    if d != b',' {
                        return self.fail("expected comma or ]");
                    }
                    self.i += 1;
                    self.ws();
                }
            }
            self.i += 1;
            return Ok(Json::Arr(out));
        }
        if c == b'{' {
            self.i += 1;
            let mut out = BTreeMap::new();
            self.ws();
            if self.peek() != b'}' {
                loop {
                    self.ws();
                    if self.peek() != b'"' {
                        return self.fail("expected object key");
                    }
                    let k = self.string()?;
                    self.ws();
                    if self.peek() != b':' {
                        return self.fail("expected colon");
                    }
                    self.i += 1;
                    let v = self.value(depth + 1)?;
                    out.insert(k, v);
                    self.ws();
                    let d = self.peek();
                    if d == b'}' {
                        break;
                    }
                    if d != b',' {
                        return self.fail("expected comma or }");
                    }
                    self.i += 1;
                }
            }
            self.i += 1;
            return Ok(Json::Obj(out));
        }
        if self.b[self.i..].starts_with(b"true") {
            self.i += 4;
            return Ok(Json::Bool(true));
        }
        if self.b[self.i..].starts_with(b"false") {
            self.i += 5;
            return Ok(Json::Bool(false));
        }
        if self.b[self.i..].starts_with(b"null") {
            self.i += 4;
            return Ok(Json::Null);
        }
        let start = self.i;
        if self.peek() == b'-' {
            self.i += 1;
        }
        if self.peek() == b'0' {
            self.i += 1;
        } else {
            let mut any = false;
            while self.peek().is_ascii_digit() {
                any = true;
                self.i += 1;
            }
            if !any {
                return self.fail("expected value");
            }
        }
        if self.peek() == b'.' {
            self.i += 1;
            let mut any = false;
            while self.peek().is_ascii_digit() {
                any = true;
                self.i += 1;
            }
            if !any {
                return self.fail("expected fractional digits");
            }
        }
        if matches!(self.peek(), b'e' | b'E') {
            self.i += 1;
            if matches!(self.peek(), b'+' | b'-') {
                self.i += 1;
            }
            let mut any = false;
            while self.peek().is_ascii_digit() {
                any = true;
                self.i += 1;
            }
            if !any {
                return self.fail("expected exponent digits");
            }
        }
        let s = std::str::from_utf8(&self.b[start..self.i]).unwrap();
        match s.parse::<f64>() {
            Ok(v) if v.is_finite() => Ok(Json::Num(v)),
            _ => self.fail("invalid number"),
        }
    }
}

pub fn decode(input: &[u8]) -> Result<Json, Error> {
    if !is_valid_utf8(input) {
        return Err(Error::General("Invalid JSON: invalid UTF-8".into()));
    }
    let mut d = Dec { b: input, i: 0 };
    let v = d.value(0)?;
    d.ws();
    if d.i < d.b.len() {
        return d.fail("trailing input");
    }
    Ok(v)
}
