//! Lua literal escaping, shared by the bytecode embedder.

/// Escape raw bytes for a single-quoted Lua 5.1 string literal.
///
/// `\\ddd` is always safe (Lua reads at most three decimal digits), which keeps
/// the output unambiguous even when a digit follows the escape.
pub fn escape(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len() * 4);
    for b in data {
        match *b {
            b'\\' => out.push_str("\\\\"),
            b'\'' => out.push_str("\\'"),
            b'\n' => out.push_str("\\n"),
            32..=126 => out.push(*b as char),
            other => {
                // always three digits, so a following digit cannot merge into
                // the escape (`\19` would be byte 19, `\0019` is 1 then '9')
                out.push('\\');
                out.push((b'0' + other / 100) as char);
                out.push((b'0' + (other / 10) % 10) as char);
                out.push((b'0' + other % 10) as char);
            }
        }
    }
    out
}

/// Escape a Lua string *value* (as opposed to verbatim bytes) for `'...'`.
pub fn escape_string(s: &str) -> String {
    escape(s.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_are_prefix_free() {
        assert_eq!(escape(b"a\nb"), "a\\nb");
        assert_eq!(escape(b"\x00\x01"), "\\000\\001");
        assert_eq!(escape(b"\\'"), "\\\\\\'");
        // a digit directly after an escape stays unambiguous
        assert_eq!(escape("\x019".as_bytes()), "\\0019");
    }
}
