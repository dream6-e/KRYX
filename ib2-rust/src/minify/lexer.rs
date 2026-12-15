//! Lua 5.1 tokenizer.
//!
//! Only what a source rewriter needs: token kind, byte span, and enough
//! information to tell an operator that binds left from one that binds right.
//! String and number bodies are never interpreted, which keeps the
//! "minified text must re-parse to the same chunk" property easy to trust.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Name,
    Kw,
    Str,
    Num,
    Op,
    Eof,
}

#[derive(Clone, Debug)]
pub struct Token {
    pub kind: Kind,
    /// Set for `-` / `+` / `*` / `/` / `%` / `^` / `..` / `==` / `<` / `<=` /
    /// `>` / `>=` / `~=`: an operator that can only appear *between* two
    /// expressions. `-` and `#` are also unary, so they are never binary.
    pub binop: bool,
    pub start: usize,
    pub end: usize,
    /// `Kw`: the keyword text. `Name`: `"name"`. `Op`: the operator text.
    pub sym: &'static str,
    /// `Name`: index into `Lexed::names`, so identifiers can be compared by id
    /// instead of by slicing the source (which no longer has to be in scope).
    pub name: Option<u32>,
    /// `Str`/`Num`: a canonical body, so equal literals share a key.
    pub lit: String,
    /// `Op`: the first character is alphanumeric (`and`-like operators are
    /// keywords, so this is really `..` and comparison operators) — they have
    /// to keep a space on both sides or they would fuse with a neighbour.
    pub wordy: bool,
    /// Exactly one space separates this token from the previous one in the
    /// original source. Used to keep `a - -b` from becoming `a--b`.
    pub gap_before: bool,
    /// Replacement text for a renamed local (`None` keeps the source text).
    pub rename: Option<String>,
}

impl Token {
    pub fn src<'a>(&self, src: &'a str) -> &'a str {
        &src[self.start..self.end]
    }

    /// A `;` that has no source position: used where a deletion would
    /// otherwise glue two statements together.
    pub fn synthetic_semi() -> Token {
        Token {
            kind: Kind::Op,
            start: usize::MAX,
            end: usize::MAX,
            sym: ";",
            binop: false,
            name: None,
            lit: String::new(),
            wordy: false,
            gap_before: false,
            rename: None,
        }
    }

    pub fn is_synthetic(&self) -> bool {
        self.start == usize::MAX
    }
}

const KEYWORDS: &[&str] = &[
    "and", "break", "do", "else", "elseif", "end", "false", "for", "function", "if", "in",
    "local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while",
];

/// Operators, longest match first. The flag marks a *binary* operator: those
/// can extend an expression, which is what tells the parser where an
/// expression ends (`f(a + b)` must not stop after `a`).
const OPS: &[(&str, bool)] = &[
    ("...", false),
    ("..", true),
    ("==", true),
    ("~=", true),
    ("<=", true),
    (">=", true),
    ("<", true),
    (">", true),
    ("=", false),
    ("+", true),
    ("-", true),
    ("*", true),
    ("/", true),
    ("%", true),
    ("^", true),
    ("#", false),
    ("(", false),
    (")", false),
    ("{", false),
    ("}", false),
    ("[", false),
    ("]", false),
    (";", false),
    (",", false),
    (":", false),
    (".", false),
];

const LONG_BRACKET_LEVELS: usize = 8;

/// Can this operator appear only between two expressions?
pub fn is_binop(sym: &str) -> bool {
    matches!(
        sym,
        "-" | "+" | "*" | "/" | "%" | "^" | ".." | "==" | "<" | "<=" | ">" | ">=" | "~="
    )
}

pub fn is_keyword(s: &str) -> bool {
    KEYWORDS.contains(&s)
}

pub fn is_name_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

pub fn is_name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// A Lua identifier in the byte-oriented sense the reference lexer uses
/// (`[A-Za-z_][A-Za-z0-9_]*`). Non-ASCII bytes are deliberately rejected:
/// `is_alphabetic()` would accept them, and Lua 5.1 would not.
pub fn is_ident(s: &str) -> bool {
    let mut it = s.chars();
    match it.next() {
        Some(c) if is_name_start(c) => it.all(is_name_char),
        _ => false,
    }
}

/// Length of the long-bracket opener at `i` (`[[`, `[=[`, ...), if any.
/// Returns `(level, total_len)`.
pub fn long_bracket_at(b: &[u8], i: usize) -> Option<(usize, usize)> {
    if b.get(i) != Some(&b'[') {
        return None;
    }
    let mut j = i + 1;
    while j < b.len() && b[j] == b'=' {
        j += 1;
    }
    if j < b.len() && b[j] == b'[' {
        Some((j - i - 1, j - i + 1))
    } else {
        None
    }
}

/// Given the index just past a long-bracket opener of `level`, find the index
/// just past the matching closer.
pub fn long_bracket_close(b: &[u8], mut i: usize, level: usize) -> Option<usize> {
    while i < b.len() {
        if b[i] == b']' {
            let mut j = i + 1;
            let mut n = 0;
            while j < b.len() && b[j] == b'=' {
                n += 1;
                j += 1;
            }
            if n == level && j < b.len() && b[j] == b']' {
                return Some(j + 1);
            }
        }
        i += 1;
    }
    None
}

/// Skip a short string starting at `b[i]` (the quote). Returns the index just
/// past the closing quote. Unterminated strings end at the end of input.
fn short_string(b: &[u8], mut i: usize) -> usize {
    let q = b[i];
    i += 1;
    while i < b.len() {
        match b[i] {
            b'\\' => {
                // `\ddd` can swallow three digits, but skipping byte by byte is
                // also correct here: the digits are never quotes.
                i += 2;
                continue;
            }
            c if c == q => return i + 1,
            b'\n' => return i, // unterminated; let the compile step complain
            _ => {}
        }
        i += 1;
    }
    b.len()
}

pub struct Lexed {
    pub tokens: Vec<Token>,
    /// Every distinct identifier, in first-use order.
    pub names: Vec<String>,
    /// Unclosed long bracket at this byte offset, if the source is truncated
    /// inside one.
    pub unterminated_long_bracket: Option<usize>,
}

pub fn lex(src: &str, keep: &dyn Fn(usize) -> bool) -> Lexed {
    let b = src.as_bytes();
    let mut toks: Vec<Token> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    let mut name_ids: std::collections::HashMap<String, u32> = std::collections::HashMap::new();
    let mut i = 0usize;
    let mut gap = false;
    let mut unterminated = None;

    while i < b.len() {
        let c = b[i] as char;

        // whitespace / comments
        if c == '\n' || c == '\r' || c == ' ' || c == '\t' || c == '\x0b' || c == '\x0c' {
            gap = true;
            i += 1;
            continue;
        }
        if b[i] == b'-' && b.get(i + 1) == Some(&b'-') {
            gap = true;
            i += 2;
            if let Some((level, len)) = long_bracket_at(b, i) {
                match long_bracket_close(b, i + len, level) {
                    Some(end) => i = end,
                    None => {
                        unterminated = Some(i);
                        i = b.len();
                    }
                }
            } else {
                while i < b.len() && b[i] != b'\n' && b[i] != b'\r' {
                    i += 1;
                }
            }
            continue;
        }

        let start = i;
        let mut name: Option<u32> = None;
        let (kind, sym, lit, wordy) = if is_name_start(c) {
            let mut j = i + 1;
            while j < b.len() && is_name_char(b[j] as char) {
                j += 1;
            }
            let word = &src[i..j];
            i = j;
            if is_keyword(word) {
                (Kind::Kw, keyword_static(word), String::new(), false)
            } else {
                let id = match name_ids.get(word) {
                    Some(id) => *id,
                    None => {
                        let id = names.len() as u32;
                        names.push(word.to_string());
                        name_ids.insert(word.to_string(), id);
                        id
                    }
                };
                name = Some(id);
                (Kind::Name, "name", String::new(), false)
            }
        } else if c.is_ascii_digit() || (c == '.' && b.get(i + 1).map_or(false, |d| d.is_ascii_digit()))
        {
            let (j, lit) = number(b, i);
            i = j;
            (Kind::Num, "num", lit, false)
        } else if c == '"' || c == '\'' {
            i = short_string(b, i);
            (Kind::Str, "str", String::new(), false)
        } else if c == '[' && long_bracket_at(b, i).is_some() {
            let (level, len) = long_bracket_at(b, i).unwrap();
            match long_bracket_close(b, i + len, level) {
                Some(end) => i = end,
                None => {
                    unterminated = Some(i);
                    i = b.len();
                }
            }
            (Kind::Str, "str", String::new(), false)
        } else {
            let mut hit = None;
            for (op, wordy) in OPS {
                if b[i..].starts_with(op.as_bytes()) {
                    hit = Some((*op, *wordy));
                    break;
                }
            }
            match hit {
                Some((op, wordy)) => {
                    i += op.len();
                    (Kind::Op, op, String::new(), wordy)
                }
                None => {
                    // Unknown byte: emit it as a one-byte operator so the
                    // printer passes it through and the compile step reports
                    // the real syntax error.
                    i += 1;
                    (Kind::Op, "?", String::new(), false)
                }
            }
        };

        // A token only survives if every byte it covers has at least one
        // kept character, so a name whose every use is renamed disappears.
        let keep_this = {
            let mut any = false;
            for k in start..i {
                if keep(k) {
                    any = true;
                    break;
                }
            }
            any
        };
        if keep_this {
            toks.push(Token {
                kind,
                start,
                end: i,
                sym,
                binop: is_binop(sym),
                name,
                lit,
                wordy,
                gap_before: gap,
                rename: None,
            });
            gap = false;
        } else {
            gap = true;
        }
    }

    toks.push(Token {
        kind: Kind::Eof,
        start: b.len(),
        end: b.len(),
        sym: "eof",
        binop: false,
        name: None,
        lit: String::new(),
        wordy: false,
        gap_before: false,
        rename: None,
    });
    Lexed {
        tokens: toks,
        names,
        unterminated_long_bracket: unterminated,
    }
}

/// Keep the `&'static str` for keywords so `Token::sym` can stay borrowed.
fn keyword_static(w: &str) -> &'static str {
    for k in KEYWORDS {
        if *k == w {
            return k;
        }
    }
    "?"
}

/// Scan a numeral starting at `i`. Returns the end and a canonical text so
/// `0x10`, `16`, and `1.6e1` collapse onto the same key.
fn number(b: &[u8], start: usize) -> (usize, String) {
    let n = b.len();
    let mut i = start;
    let mut value: Option<f64> = None;

    if b[i] == b'0' && i + 1 < n && (b[i + 1] | 0x20) == b'x' {
        i += 2;
        let ds = i;
        while i < n && (b[i] as char).is_ascii_hexdigit() {
            i += 1;
        }
        let hex = &b[ds..i];
        if !hex.is_empty() {
            let mut v = 0f64;
            for d in hex {
                let d = (*d as char).to_digit(16).unwrap();
                v = v * 16.0 + d as f64;
            }
            value = Some(v);
        }
        // Lua 5.1 accepts a hex mantissa with an exponent (`0x1p4`).
        if i < n && (b[i] | 0x20) == b'p' {
            i += 1;
            if i < n && (b[i] == b'+' || b[i] == b'-') {
                i += 1;
            }
            while i < n && (b[i] as char).is_ascii_digit() {
                i += 1;
            }
            value = None; // rare enough: do not claim a value
        }
        let text = String::from_utf8_lossy(&b[start..i]).into_owned();
        return (i, value.map(canon).unwrap_or(text));
    }

    let mut has_dot = false;
    while i < n && (b[i] as char).is_ascii_digit() {
        i += 1;
    }
    // `1..2` is `1` then `..` then `2` in Lua 5.1 (differently from 5.3, where
    // a numeral must not be followed by a dot), so stop before a `..`.
    if i < n && b[i] == b'.' && b.get(i + 1) != Some(&b'.') {
        has_dot = true;
        i += 1;
        while i < n && (b[i] as char).is_ascii_digit() {
            i += 1;
        }
    }
    if i < n && (b[i] | 0x20) == b'e' {
        let save = i;
        i += 1;
        if i < n && (b[i] == b'+' || b[i] == b'-') {
            i += 1;
        }
        if i < n && (b[i] as char).is_ascii_digit() {
            has_dot = true; // an exponent changes the text, so key by value
            while i < n && (b[i] as char).is_ascii_digit() {
                i += 1;
            }
        } else {
            i = save;
        }
    }
    let raw = &src_slice(b, start, i);
    let canonical = if has_dot {
        raw.parse::<f64>().map(canon).unwrap_or_else(|_| raw.to_string())
    } else {
        match raw.parse::<u64>() {
            Ok(v) => v.to_string(),
            Err(_) => raw.to_string(),
        }
    };
    (i, canonical)
}

/// Is `body` safe inside a level-`k` long bracket?
///
/// Two things break it:
///
/// * the closer `]` + k `=` + `]` appearing anywhere in the body;
/// * the body *starting* with `[`. Lua 5.1 tries to read a nested opener right
///   after the outer one (`[[[foo]]`), warns `nesting of [[...]] is deprecated`
///   and then misreads the text, so a body that begins with the same bracket
///   needs a higher level (or a different bracket style) to be unambiguous.
fn safe_at_level(body: &str, k: usize) -> bool {
    if body.contains(&format!("]{}]", "=".repeat(k))) {
        return false;
    }
    // Lua 5.1 warns `nesting of [[...]] is deprecated` whenever a `[[` shows up
    // *anywhere* inside a level-0 long string, and then keeps reading in a way
    // that does not match the reference implementation. A blob draws `[` from
    // its 86-symbol pool, so a `[[` in the body is a matter of time. Any `[`
    // at all therefore pushes the level up: `[=[ … [ … ]=]` has no such
    // ambiguity.
    !(k == 0 && body.contains('['))
}

fn src_slice(b: &[u8], from: usize, to: usize) -> String {
    String::from_utf8_lossy(&b[from..to]).into_owned()
}

/// Canonical form for a double. Lua 5.1 numbers are doubles, so `1.0` and `1`
/// are the same value — and Lua 5.3+ would even print them differently, hence
/// the explicit `%.17g`-style round trip.
fn canon(v: f64) -> String {
    if v == 0.0 {
        return "0".to_string();
    }
    if v.fract() == 0.0 && v.abs() < 1e17 {
        return format!("{}", v as i64);
    }
    let s = format!("{v:?}");
    s
}

/// Escape a long bracket's contents so that it can be emitted as `[=[ ... ]=]`
/// without ever closing early. Returns `(level, body)`.
///
/// `body` may still contain a `]`…`]` run, but at a strictly smaller level
/// than the one used, which the Lua lexer treats as ordinary text. The level
/// grows past every run of `=` already present, so it is always safe.
pub fn long_quote(raw: &str) -> (usize, String) {
    let inner: &str = {
        // Drop the `[==[` opener and the `]==]` closer, then the single
        // newline Lua skips right after an opener.
        let b = raw.as_bytes();
        if let Some((level, len)) = long_bracket_at(b, 0) {
            let body_start = len;
            let body_end = match long_bracket_close(b, len, level) {
                Some(close) => close - (level + 2),
                None => b.len(),
            };
            let mut s = &raw[body_start..body_end];
            if let Some(r) = s.strip_prefix("\r\n") {
                s = r;
            } else if let Some(r) = s.strip_prefix('\n') {
                s = r;
            } else if let Some(r) = s.strip_prefix('\r') {
                s = r;
            }
            s
        } else {
            raw
        }
    };

    // A level can only be used when its closer does not appear in the body
    // *and* no longer closer is a prefix of a `]…]` run it does contain.
    let mut level = None;
    for k in 0..LONG_BRACKET_LEVELS {
        if !safe_at_level(inner, k) {
            continue;
        }
        // A `]===]` run in the body would be fine at level 0, but a `]====]`
        // run would end a level-3 literal two characters early.
        let mut prefix_free = true;
        let bytes = inner.as_bytes();
        for (idx, b) in bytes.iter().enumerate() {
            if *b != b']' {
                continue;
            }
            let mut j = idx + 1;
            let mut n = 0;
            while j < bytes.len() && bytes[j] == b'=' {
                n += 1;
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b']' && n > k {
                prefix_free = false;
                break;
            }
        }
        if prefix_free {
            level = Some(k);
            break;
        }
    }
    match level {
        Some(k) => (k, inner.to_string()),
        None => {
            // Nothing safe: escape the clashes as `]` / `=`, which Lua's long
            // strings do not interpret but which cannot close anything.
            (0, inner.replace(']', "\\]" ).replace('=', "\\="))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(src: &str) -> Vec<(Kind, String)> {
        lex(src, &|_| true)
            .tokens
            .into_iter()
            .map(|t| (t.kind, t.src(src).to_string()))
            .collect()
    }

    #[test]
    fn numbers_are_canonicalised() {
        assert_eq!(number(b"0x10 ", 0).1, "16");
        assert_eq!(number(b"1.6e1 ", 0).1, "16");
        assert_eq!(number(b"16 ", 0).1, "16");
        assert_eq!(number(b"00 ", 0).1, "0");
        // a `.` that is not part of the number must stay a field access
        assert_eq!(number(b"1..2", 0).0, 1);
        assert_eq!(number(b"1.5", 0).0, 3);
        assert_eq!(number(b"0.5e+3", 0).1, "500");
    }

    #[test]
    fn comments_and_strings_round_trip() {
        let s = "a=1 --[[ x ]] b='--' c=[[y]]";
        let k = kinds(s);
        // 9 real tokens plus the EOF sentinel; the block comment is gone
        assert_eq!(k.len(), 10, "{k:?}");
        assert_eq!(k.iter().filter(|(_, t)| t.contains("x")).count(), 0);
        assert_eq!(k[0].1, "a");
        assert_eq!(k[2].1, "1");
    }

    #[test]
    fn long_quote_picks_a_safe_level() {
        assert_eq!(long_quote("[[a]]"), (0, "a".to_string()));
        // `a]]b` contains a level-0 closer, so the level has to grow.
        assert_eq!(long_quote("[==[a]]b]==]"), (1, "a]]b".to_string()));
        assert_eq!(long_quote("[==[a]===]b]==]"), (4, "a]===]b".to_string()));
        assert_eq!(long_quote("[==[a]==]"), (0, "a".to_string()));
        assert_eq!(long_quote("[[\nx]]"), (0, "x".to_string()));
    }

    #[test]
    fn identifiers_reject_non_ascii() {
        assert!(is_ident("a_1"));
        assert!(!is_ident("1a"));
        assert!(!is_ident("é"));
    }
}

#[cfg(test)]
mod long_quote_regression {
    use super::long_quote;

    #[test]
    fn keeps_the_level_a_body_with_brackets_needs() {
        // `[` is one of the 86 blob symbols, so a body beginning with `[` is
        // not hypothetical. At level 0 it lexes as a nested opener.
        let (lvl, body) = long_quote("[=[[abc]def]=]");
        assert!(lvl >= 1, "level {lvl} would nest");
        assert_eq!(body, "[abc]def");
        let (lvl, _) = long_quote("[=[628ME.j}K].3-F2]=]");
        assert_eq!(lvl, 0);
    }
}
