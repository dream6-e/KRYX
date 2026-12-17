// ansi syntax highlighting of lua source, ported from highlightlua.lua

use crate::lex::{Lexer, LuaVersion, TokKind};

fn paint(s: &str, code: u8, enabled: bool) -> String {
    if !enabled {
        return s.to_string();
    }
    format!("\x1b[0m\x1b[{}m{}\x1b[0m", code, s)
}

pub fn highlight(code: &[u8], version: LuaVersion, enabled: bool) -> Vec<u8> {
    let mut lx = Lexer::new(code, version);
    lx.allow_internal = true;
    let Ok(tokens) = lx.scan_all() else {
        return code.to_vec();
    };
    let mut out = String::new();
    let mut pos = 0usize;
    for t in &tokens {
        if t.start >= pos {
            out.push_str(&String::from_utf8_lossy(&code[pos..t.start]));
        }
        let raw = &t.text;
        let painted = match t.kind {
            TokKind::Ident => {
                if matches!(raw.as_str(), "string" | "table" | "bit32" | "bit") {
                    paint(raw, 31, enabled)
                } else {
                    raw.clone()
                }
            }
            TokKind::Keyword => paint(raw, 33, enabled),
            TokKind::Symbol => {
                if matches!(
                    raw.as_str(),
                    "," | ";" | "(" | ")" | "{" | "}" | "." | ":" | "[" | "]"
                ) {
                    raw.clone()
                } else {
                    paint(raw, 33, enabled)
                }
            }
            TokKind::Str => paint(raw, 32, enabled),
            TokKind::Number => paint(raw, 31, enabled),
            _ => raw.clone(),
        };
        out.push_str(&painted);
        pos = t.end;
    }
    out.into_bytes()
}
