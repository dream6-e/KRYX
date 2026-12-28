//! Minimal stand-in for the `regex` crate covering exactly the three
//! patterns used by kryvex_ob. Implemented by hand-scanning so the
//! project builds offline. Semantics mirror the real regex crate for
//! these patterns on ASCII-ish generated Lua code.

use std::fmt;

#[derive(Debug, Clone)]
pub struct Error(String);

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

#[derive(Debug, Clone)]
pub struct Match {
    start: usize,
    end: usize,
    text: String,
}

impl Match {
    pub fn start(&self) -> usize {
        self.start
    }
    pub fn end(&self) -> usize {
        self.end
    }
    pub fn as_str(&self) -> &str {
        &self.text
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// `\b\d+\b`
    Digits,
    /// `\[(?:0[xX][0-9A-Fa-f_]+|0[bB][01_]+|[0-9]+)\]\s*=\s*\{`
    KeyEntry,
    /// `0[xX][0-9A-Fa-f_]+|0[bB][01_]+|[0-9]+`
    Number,
}

#[derive(Debug, Clone)]
pub struct Regex {
    mode: Mode,
}

impl Regex {
    pub fn new(pattern: &str) -> Result<Self, Error> {
        let mode = if pattern.contains("\\b\\d") {
            Mode::Digits
        } else if pattern.starts_with("\\[") {
            Mode::KeyEntry
        } else {
            Mode::Number
        };
        Ok(Regex { mode })
    }

    pub fn find_iter<'a>(&self, text: &'a str) -> std::vec::IntoIter<Match> {
        let v = match self.mode {
            Mode::Digits => scan_digits(text),
            Mode::KeyEntry => scan_key_entries(text),
            Mode::Number => scan_numbers(text),
        };
        v.into_iter()
    }

    pub fn find(&self, text: &str) -> Option<Match> {
        self.find_iter(text).next()
    }

    pub fn is_match(&self, text: &str) -> bool {
        self.find(text).is_some()
    }
}

fn mk(text: &str, start: usize, end: usize) -> Match {
    Match {
        start,
        end,
        text: text[start..end].to_string(),
    }
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn scan_digits(text: &str) -> Vec<Match> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_digit() {
            let start = i;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            let prev_ok = if start == 0 {
                true
            } else {
                let p = text[..start].chars().last().unwrap();
                !is_word_char(p)
            };
            let next_ok = if i >= b.len() {
                true
            } else {
                let n = text[i..].chars().next().unwrap();
                !is_word_char(n)
            };
            if prev_ok && next_ok {
                out.push(mk(text, start, i));
            }
        } else {
            i += text[i..].chars().next().unwrap().len_utf8();
        }
    }
    out
}

/// If a number token (`0x[0-9A-Fa-f_]+` | `0b[01_]+` | `[0-9]+`) starts
/// at byte `i`, return its end offset.
fn scan_number_at(b: &[u8], i: usize) -> Option<usize> {
    if i >= b.len() || !b[i].is_ascii_digit() {
        return None;
    }
    if b[i] == b'0' && i + 1 < b.len() {
        match b[i + 1] {
            b'x' | b'X' => {
                let mut j = i + 2;
                if j < b.len() && (b[j].is_ascii_hexdigit() || b[j] == b'_') {
                    while j < b.len() && (b[j].is_ascii_hexdigit() || b[j] == b'_') {
                        j += 1;
                    }
                    return Some(j);
                }
            }
            b'b' | b'B' => {
                let mut j = i + 2;
                if j < b.len() && (b[j] == b'0' || b[j] == b'1' || b[j] == b'_') {
                    while j < b.len() && (b[j] == b'0' || b[j] == b'1' || b[j] == b'_') {
                        j += 1;
                    }
                    return Some(j);
                }
            }
            _ => {}
        }
    }
    let mut j = i;
    while j < b.len() && b[j].is_ascii_digit() {
        j += 1;
    }
    Some(j)
}

fn scan_numbers(text: &str) -> Vec<Match> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if let Some(end) = scan_number_at(b, i) {
            out.push(mk(text, i, end));
            i = end;
        } else {
            i += text[i..].chars().next().unwrap().len_utf8();
        }
    }
    out
}

fn is_regex_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | 0x0C | b'\r')
}

fn scan_key_entries(text: &str) -> Vec<Match> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'[' {
            if let Some(mut j) = scan_number_at(b, i + 1) {
                if j < b.len() && b[j] == b']' {
                    j += 1;
                    while j < b.len() && is_regex_space(b[j]) {
                        j += 1;
                    }
                    if j < b.len() && b[j] == b'=' {
                        j += 1;
                        while j < b.len() && is_regex_space(b[j]) {
                            j += 1;
                        }
                        if j < b.len() && b[j] == b'{' {
                            out.push(mk(text, i, j + 1));
                            i = j + 1;
                            continue;
                        }
                    }
                }
            }
        }
        i += text[i..].chars().next().unwrap().len_utf8();
    }
    out
}
