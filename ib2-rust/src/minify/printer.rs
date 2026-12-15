//! Printing a token stream back to Lua source with the minimum number of
//! separator bytes.
//!
//! The rule is: emit a token, then emit a space **only** if `a..b` would lex as
//! something other than `a` followed by `b` (`local`+`x`, `-`+`-x`, `2`+`..`).
//! Everything else is concatenated with no whitespace at all, which is what
//! collapses a file to one line. Statement boundaries do not need a separator
//! in Lua 5.1 — the grammar is unambiguous there — unless a *deleted* statement
//! used to be the only thing keeping two of them apart, which `mod.rs` handles
//! by asking for a `;` at that one spot.

use super::lexer::{long_quote, Kind, Token};

/// Would gluing `prev` straight onto `next` change how the pair lexes?
///
/// The cases that matter, in order:
///
/// * two word-shaped tokens (`name`, keyword, numeral) always fuse;
/// * `-` followed by `-…` starts a comment, as does any `--` after a token
///   that cannot end a statement;
/// * `.`/`..` followed by `…` can swallow a digit or produce `...`;
/// * `[` followed by `[`/`=` opens a long bracket where an index was meant.
fn needs_space(prev: &Token, next: &Token, prev_text: &str, next_text: &str) -> bool {
    use Kind::*;
    let word = |t: &Token| matches!(t.kind, Name | Kw | Num);
    if word(prev) && word(next) {
        return true;
    }
    let (p, n) = (prev_text, next_text);
    // A name/number followed by a dotted numeral would fuse (`a` and `.5`).
    if (prev.kind == Kind::Name || prev.kind == Kind::Op)
        && next.kind == Kind::Num
        && n.starts_with('.')
        && p.ends_with(|c: char| c.is_ascii_alphanumeric() || c == '.' || c == '_')
    {
        return true;
    }
    if prev.kind == Op && next.kind == Op {
        if p.ends_with('-') && n.starts_with('-') {
            return true;
        }
        if p.ends_with('.') && n.starts_with('.') {
            return true;
        }
        if p == ".." && n.starts_with('=') {
            return true; // `a..=b` is not an operator
        }
    }
    // `a[ [=[x]=] ]`: an index followed by a long string.
    if prev.kind == Op && p.ends_with('[') && n.starts_with('[') {
        return true;
    }
    false
}

/// Render one token as it must appear in the output.
pub fn token_text(tok: &Token, src: &str) -> String {
    if tok.is_synthetic() {
        return tok.sym.to_string();
    }
    match tok.kind {
        Kind::Str => {
            let raw = tok.src(src);
            if raw.starts_with('[') {
                // Long bracket: re-emit at the smallest safe level so the text
                // can sit inline without a trailing newline.
                let (level, body) = long_quote(raw);
                let eq = "=".repeat(level);
                format!("[{eq}[{body}]{eq}]")
            } else {
                raw.to_string()
            }
        }
        _ => match &tok.rename {
            Some(r) => r.clone(),
            None => tok.src(src).to_string(),
        },
    }
}

pub struct Printed {
    pub text: String,
    pub tokens: usize,
    pub longest_line: usize,
    /// The output starts with `return`, which Lua 5.1 accepts at the top level
    /// but only as the *last* statement of a chunk.
    pub starts_with_return: bool,
}

/// Render tokens. A token whose `rename` is set is emitted under that name;
/// `semi` marks tokens that need a `;` in front of them (see `mod.rs`).
pub fn print(tokens: &[Token], src: &str, semi: &[bool]) -> Printed {
    let mut out = String::with_capacity(src.len());
    let mut prev: Option<&Token> = None;
    let mut prev_text = String::new();
    let mut starts_with_return = false;
    let mut longest_line = 0usize;
    let mut count = 0usize;

    for (i, t) in tokens.iter().enumerate() {
        if t.kind == Kind::Eof {
            break;
        }
        let text = token_text(t, src);
        if count == 0 {
            starts_with_return = t.kind == Kind::Kw && t.sym == "return";
        }
        if semi.get(i).copied().unwrap_or(false) && !prev_text.ends_with(';') {
            out.push(';');
        }
        if let Some(p) = prev {
            if needs_space(p, t, &prev_text, &text) {
                out.push(' ');
            }
        }
        out.push_str(&text);
        longest_line = longest_line.max(text.rfind('\n').map_or(out.len(), |k| out.len() - k - 1));
        prev = Some(t);
        prev_text = text;
        count += 1;
    }
    Printed {
        text: out,
        tokens: count,
        longest_line,
        starts_with_return,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::minify::lexer::lex;

    fn rt(src: &str) -> String {
        let toks = lex(src, &|_| true).tokens;
        print(&toks, src, &[]).text
    }

    #[test]
    fn no_space_where_lua_does_not_need_one() {
        assert_eq!(rt("local a = 1 + 2"), "local a=1+2");
        assert_eq!(rt("print( a , b )"), "print(a,b)");
        assert_eq!(rt("t . x = 1"), "t.x=1");
        assert_eq!(rt("f{ 1 , 2 }"), "f{1,2}");
        assert_eq!(rt("a = b .. c"), "a=b..c");
    }

    #[test]
    fn space_where_it_is_required() {
        assert_eq!(rt("return not x"), "return not x");
        assert_eq!(rt("local a = 1 - -2"), "local a=1- -2");
        assert_eq!(rt("x = 1 ; if a then end"), "x=1;if a then end");
        assert_eq!(rt("for i = 1 , 3 do end"), "for i=1,3 do end");
        assert_eq!(rt("while a do break end"), "while a do break end");
    }

    #[test]
    fn long_strings_stay_inside_one_line() {
        assert_eq!(rt("x = [[a\nb]]"), "x=[[a\nb]]");
        assert_eq!(rt("x = [==[a]]b]==]"), "x=[=[a]]b]=]");
    }

    #[test]
    fn a_barrier_is_printed_as_a_semicolon() {
        let src = "f() (g)()";
        let toks = lex(src, &|_| true).tokens;
        let mut semi = vec![false; toks.len()];
        semi[3] = true; // the `(` of `(g)`
        assert_eq!(print(&toks, src, &semi).text, "f();(g)()");
    }

    #[test]
    fn comments_disappear() {
        assert_eq!(rt("-- hi\nx = 1 --[[ there ]] + 2\n"), "x=1+2");
    }
}
