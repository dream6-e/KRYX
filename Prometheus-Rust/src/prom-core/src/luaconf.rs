// lua-table-subset config parser. no code execution.

use crate::pipeline::ConfVal;
use crate::Error;

const DQ: u8 = 0x22;
const SQ: u8 = 0x27;
const BS: u8 = 0x5c;

struct P<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> P<'a> {
    fn peek(&self) -> u8 {
        if self.i < self.b.len() {
            self.b[self.i]
        } else {
            0
        }
    }
    fn ws(&mut self) {
        loop {
            while self.i < self.b.len()
                && matches!(self.b[self.i], b' ' | b'\t' | b'\r' | b'\n' | 0x0b | 0x0c)
            {
                self.i += 1;
            }
            if self.b[self.i..].starts_with(b"--") {
                self.i += 2;
                if self.peek() == b'[' {
                    let save = self.i;
                    self.i += 1;
                    let mut eq = 0;
                    while self.peek() == b'=' {
                        self.i += 1;
                        eq += 1;
                    }
                    if self.peek() == b'[' {
                        self.i += 1;
                        let mut close = vec![b']'];
                        close.extend(std::iter::repeat_n(b'=', eq));
                        close.push(b']');
                        if let Some(pos) = find(&self.b[self.i..], &close) {
                            self.i += pos + close.len();
                            continue;
                        }
                        self.i = save;
                    } else {
                        self.i = save;
                    }
                }
                while self.i < self.b.len() && self.b[self.i] != b'\n' {
                    self.i += 1;
                }
                continue;
            }
            break;
        }
    }

    fn fail<T>(&self, msg: &str) -> Result<T, Error> {
        let line = self.b[..self.i].iter().filter(|c| **c == b'\n').count() + 1;
        Err(Error::General(format!("config line {}: {}", line, msg)))
    }

    fn name(&mut self) -> Option<String> {
        if !(self.peek().is_ascii_alphabetic() || self.peek() == b'_') {
            return None;
        }
        let s = self.i;
        while self.i < self.b.len()
            && (self.b[self.i].is_ascii_alphanumeric() || self.b[self.i] == b'_')
        {
            self.i += 1;
        }
        Some(String::from_utf8_lossy(&self.b[s..self.i]).into_owned())
    }

    fn string(&mut self) -> Result<String, Error> {
        let q = self.peek();
        if q != DQ && q != SQ {
            return self.fail("expected a string");
        }
        self.i += 1;
        let mut out: Vec<u8> = Vec::new();
        while self.i < self.b.len() {
            let c = self.b[self.i];
            self.i += 1;
            if c == q {
                return match String::from_utf8(out) {
                    Ok(s) => Ok(s),
                    Err(_) => self.fail("config strings must be utf-8"),
                };
            }
            if c == BS {
                if self.i >= self.b.len() {
                    return self.fail("unterminated string");
                }
                let e = self.b[self.i];
                self.i += 1;
                match e {
                    b'n' => out.push(b'\n'),
                    b'r' => out.push(b'\r'),
                    b't' => out.push(b'\t'),
                    b'a' => out.push(7),
                    b'b' => out.push(8),
                    b'f' => out.push(12),
                    b'v' => out.push(11),
                    0x5c => out.push(0x5c),
                    0x22 => out.push(0x22),
                    0x27 => out.push(0x27),
                    b'\n' => out.push(b'\n'),
                    b'0'..=b'9' => {
                        let mut n = (e - b'0') as u32;
                        let mut k = 0;
                        while k < 2 && self.peek().is_ascii_digit() {
                            n = n * 10 + (self.peek() - b'0') as u32;
                            self.i += 1;
                            k += 1;
                        }
                        out.push(n as u8);
                    }
                    b'x' => {
                        if self.i + 2 > self.b.len() {
                            return self.fail("bad hex escape");
                        }
                        let s = std::str::from_utf8(&self.b[self.i..self.i + 2]).unwrap_or("");
                        let n = match u32::from_str_radix(s, 16) {
                            Ok(n) => n,
                            Err(_) => return self.fail("bad hex escape"),
                        };
                        self.i += 2;
                        out.push(n as u8);
                    }
                    _ => return self.fail("unknown escape"),
                }
            } else {
                out.push(c);
            }
        }
        self.fail("unterminated string")
    }

    fn number(&mut self) -> Result<f64, Error> {
        let s = self.i;
        let neg = self.peek() == b'-';
        if self.peek() == b'-' || self.peek() == b'+' {
            self.i += 1;
        }
        if self.peek() == b'0' && (self.b.get(self.i + 1).copied().unwrap_or(0) | 32) == b'x' {
            self.i += 2;
            let ds = self.i;
            while self.peek().is_ascii_hexdigit() {
                self.i += 1;
            }
            let txt = std::str::from_utf8(&self.b[ds..self.i]).unwrap_or("0");
            let v = u64::from_str_radix(txt, 16)
                .map(|x| x as f64)
                .unwrap_or(0.0);
            return Ok(if neg { -v } else { v });
        }
        let mut seen = false;
        while self.peek().is_ascii_digit() {
            seen = true;
            self.i += 1;
        }
        if self.peek() == b'.' {
            self.i += 1;
            while self.peek().is_ascii_digit() {
                seen = true;
                self.i += 1;
            }
        }
        if !seen {
            return self.fail("expected a number");
        }
        if (self.peek() | 32) == b'e' {
            self.i += 1;
            if self.peek() == b'+' || self.peek() == b'-' {
                self.i += 1;
            }
            let mut any = false;
            while self.peek().is_ascii_digit() {
                any = true;
                self.i += 1;
            }
            if !any {
                return self.fail("bad exponent");
            }
        }
        let txt = std::str::from_utf8(&self.b[s..self.i]).unwrap_or("0");
        match txt.parse::<f64>() {
            Ok(v) => Ok(v),
            Err(_) => self.fail("bad number"),
        }
    }

    fn value(&mut self, depth: usize) -> Result<ConfVal, Error> {
        if depth > 100 {
            return self.fail("config nesting too deep");
        }
        self.ws();
        match self.peek() {
            b'{' => self.table(depth),
            DQ | SQ => Ok(ConfVal::Str(self.string()?)),
            b'-' | b'+' | b'0'..=b'9' => Ok(ConfVal::Num(self.number()?)),
            b't' => {
                if self.b[self.i..].starts_with(b"true") {
                    self.i += 4;
                    Ok(ConfVal::Bool(true))
                } else {
                    self.fail("unsupported code")
                }
            }
            b'f' => {
                if self.b[self.i..].starts_with(b"false") {
                    self.i += 5;
                    Ok(ConfVal::Bool(false))
                } else {
                    self.fail("unsupported code")
                }
            }
            b'n' => {
                if self.b[self.i..].starts_with(b"nil") {
                    self.i += 3;
                    Ok(ConfVal::Nil)
                } else {
                    self.fail("unsupported code")
                }
            }
            c if c.is_ascii_alphabetic() || c == b'_' => {
                let n = self.name().unwrap();
                Ok(ConfVal::Str(n))
            }
            _ => self.fail("unsupported value"),
        }
    }

    fn table(&mut self, depth: usize) -> Result<ConfVal, Error> {
        self.i += 1;
        let mut items = Vec::new();
        loop {
            self.ws();
            if self.peek() == b'}' {
                self.i += 1;
                break;
            }
            if self.i >= self.b.len() {
                return self.fail("unterminated table");
            }
            let mut key = None;
            if self.peek() == b'[' {
                self.i += 1;
                let k = self.value(depth + 1)?;
                self.ws();
                if self.peek() != b']' {
                    return self.fail("expected ]");
                }
                self.i += 1;
                self.ws();
                if self.peek() != b'=' {
                    return self.fail("expected =");
                }
                self.i += 1;
                key = Some(k);
            } else if self.peek().is_ascii_alphabetic() || self.peek() == b'_' {
                let save = self.i;
                let name = self.name().unwrap();
                self.ws();
                if self.peek() == b'=' {
                    self.i += 1;
                    key = Some(ConfVal::Str(name));
                } else {
                    self.i = save;
                }
            }
            let v = self.value(depth + 1)?;
            items.push((key, v));
            self.ws();
            if self.peek() == b',' || self.peek() == b';' {
                self.i += 1;
                continue;
            }
            if self.peek() != b'}' {
                return self.fail("expected , or }");
            }
        }
        Ok(ConfVal::Table(items))
    }
}

fn find(h: &[u8], n: &[u8]) -> Option<usize> {
    if n.is_empty() || h.len() < n.len() {
        return None;
    }
    (0..=h.len() - n.len()).find(|&i| &h[i..i + n.len()] == n)
}

pub fn parse(src: &[u8]) -> Result<ConfVal, Error> {
    let mut p = P { b: src, i: 0 };
    p.ws();
    if p.b[p.i..].starts_with(b"return") {
        p.i += 6;
    } else {
        return p.fail("config must start with return");
    }
    let v = p.value(0)?;
    p.ws();
    if p.peek() == b';' {
        p.i += 1;
        p.ws();
    }
    if p.i < p.b.len() {
        return p.fail("trailing code after config table");
    }
    Ok(v)
}
