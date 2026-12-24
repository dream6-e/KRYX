//! VM-body rendering (PLAN §4.1/§9): substitutes this build's `Layout`
//! bundle into `runtime_template.lua` and produces the manual-assembly
//! bench file used until the Pack double-payload shell lands (phase 4).
//!
//! The template is a real `.lua` file in-tree (`include_str!`) so it can be
//! syntax-checked and run directly with the repo Luau binary during
//! development — the substitution tokens are plain `%%NAME%%` markers.

use crate::encoder::{MAGIC, VERSION};
use crate::layout::Layout;
use crate::opcode::{name, ALL};

const TEMPLATE: &str = include_str!("runtime_template.lua");

/// Render the VM-body chunk source for one build (one `Layout`).
pub fn render(layout: &Layout) -> String {
    let mut out = String::with_capacity(TEMPLATE.len() + 1024);
    out.push_str(TEMPLATE);
    let sub = |out: &mut String, token: &str, value: &str| {
        let n = out.matches(token).count();
        debug_assert!(n >= 1, "template token {token} missing");
        *out = out.replace(token, value);
    };
    sub(&mut out, "%%MAGIC%%", &MAGIC.to_string());
    sub(&mut out, "%%VERSION%%", &VERSION.to_string());
    sub(&mut out, "%%OFF_CHILD%%", &layout.off_child.to_string());
    sub(&mut out, "%%OFF_CONST%%", &layout.off_const.to_string());
    sub(&mut out, "%%OFF_INSTR%%", &layout.off_instr.to_string());
    sub(&mut out, "%%COL_OP%%", &layout.col_op.to_string());
    sub(&mut out, "%%COL_A%%", &layout.col_a.to_string());
    sub(&mut out, "%%COL_B%%", &layout.col_b.to_string());
    sub(&mut out, "%%COL_C%%", &layout.col_c.to_string());
    sub(&mut out, "%%COL_CONSTS%%", &layout.col_consts.to_string());
    sub(&mut out, "%%COL_CHILDREN%%", &layout.col_children.to_string());
    sub(&mut out, "%%COL_META%%", &layout.col_meta.to_string());
    sub(&mut out, "%%MASK_SEED%%", &layout.mask_seed.to_string());
    sub(&mut out, "%%STR_SEED%%", &layout.str_seed.to_string());
    sub(&mut out, "%%JUMP_SEED%%", &layout.jump_seed.to_string());
    sub(&mut out, "%%NUM_SEED%%", &layout.num_seed.to_string());
    for op in ALL {
        let token = format!("%%WIRE_{}%%", name(op));
        sub(&mut out, &token, &layout.wire_id(op).to_string());
    }
    sub_field_tokens(&mut out, layout.mask_seed);
    debug_assert!(
        !out.contains("%%"),
        "unsubstituted token left in rendered runtime"
    );
    minify(&out)
}

/// Substitute per-build field-name tokens (`%%F_<name>%%`) with distinct
/// two-letter identifiers derived from the layout seed -- the vm.lua
/// field-naming idiom. Generated names skip Lua keywords and repeats.
fn sub_field_tokens(out: &mut String, seed: u32) {
    let bytes = out.as_bytes();
    let mut tokens: Vec<String> = Vec::new();
    let mut i = 0;
    while i + 4 < bytes.len() {
        if bytes[i] == b'%'
            && bytes[i + 1] == b'%'
            && bytes[i + 2] == b'F'
            && bytes[i + 3] == b'_'
        {
            let mut j = i + 4;
            while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_') {
                j += 1;
            }
            if j > i + 4
                && j + 1 < bytes.len()
                && bytes[j] == b'%'
                && bytes[j + 1] == b'%'
            {
                let tok = out[i..j + 2].to_string();
                if !tokens.contains(&tok) {
                    tokens.push(tok);
                }
                i = j + 2;
                continue;
            }
        }
        i += 1;
    }
    const ALPHA: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let mut state = seed;
    let mut used: Vec<String> = Vec::new();
    for tok in &tokens {
        let name = loop {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            let c1 = ALPHA[(state % 52) as usize];
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            let c2 = ALPHA[(state % 52) as usize];
            let cand = String::from_utf8(vec![c1, c2]).expect("alpha is ascii");
            if matches!(cand.as_str(), "do" | "if" | "in" | "or") || used.contains(&cand) {
                continue;
            }
            break cand;
        };
        used.push(name.clone());
        *out = out.replace(tok, &name);
    }
}

/// Minify rendered runtime source to a single line (vm.lua format):
/// strip `--` comments and collapse whitespace runs to one space,
/// preserving string literals byte-for-byte. The template contains no
/// long strings/comments, so a `--` outside a string is always a line
/// comment exactly as the Lua lexer sees it.
fn minify(src: &str) -> String {
    let b = src.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(b.len());
    let mut i = 0;
    let mut pending_space = false;
    while i < b.len() {
        let c = b[i];
        if c == b'-' && i + 1 < b.len() && b[i + 1] == b'-' {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
            pending_space = true;
            continue;
        }
        if c == b'"' {
            if pending_space && !out.is_empty() {
                out.push(b' ');
            }
            pending_space = false;
            out.push(c);
            i += 1;
            while i < b.len() {
                let d = b[i];
                out.push(d);
                i += 1;
                if d == b'\\' && i < b.len() {
                    out.push(b[i]);
                    i += 1;
                } else if d == b'"' {
                    break;
                }
            }
            continue;
        }
        if c.is_ascii_whitespace() {
            pending_space = true;
            i += 1;
            continue;
        }
        if pending_space && !out.is_empty() {
            out.push(b' ');
        }
        pending_space = false;
        out.push(c);
        i += 1;
    }
    String::from_utf8(out).expect("template is utf-8")
}

/// Escape bytes as a double-quoted Lua string literal body (`\ddd` triplets).
fn lua_escape_bytes(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 4);
    for b in bytes {
        s.push_str(&format!("\\{b:03}"));
    }
    s
}

/// Escape source text as a double-quoted Lua string literal body.
fn lua_escape_text(text: &str) -> String {
    lua_escape_bytes(text.as_bytes())
}

/// Manual assembly bench (PLAN §15 phase 1 gate): loads the rendered VM
/// body, feeds it the container buffer, calls the resulting closure with
/// the bench chunk's own `...`, and prints each result as `RESULT <value>`
/// plus a final `COUNT <n>` line (trailing nils preserved via select("#")).
pub fn render_bench(runtime_src: &str, container: &[u8]) -> String {
    format!(
        "-- prom-uvm manual assembly bench (generated; PLAN §15 phase 1)\n\
         local runtimeSrc = \"{runtime}\"\n\
         local containerStr = \"{container}\"\n\
         local vmChunk = assert((load or loadstring)(runtimeSrc, \"prom-uvm runtime\"))\n\
         local closure = vmChunk(buffer.fromstring(containerStr))\n\
         local function pack(...) return {{ n = select(\"#\", ...), ... }} end\n\
         local res = pack(closure(...))\n\
         for i = 1, res.n do\n\
         \x20 print(\"RESULT \" .. tostring(res[i]))\n\
         end\n\
         print(\"COUNT \" .. tostring(res.n))\n",
        runtime = lua_escape_text(runtime_src),
        container = lua_escape_bytes(container),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::opcode::Op;

    #[test]
    fn render_substitutes_all_tokens() {
        let l = Layout::from_seed(5);
        let src = render(&l);
        assert!(!src.contains("%%"));
        assert!(src.contains(&l.col_op.to_string()));
        assert!(src.contains(&l.wire_id(Op::Return).to_string()));
        // vm.lua idiom: single chunk local, one-line minified body whose
        // only string literals are functional (no readable messages).
        assert!(src.starts_with("local R = ... return ({"));
        assert!(!src.contains('\n'));
        assert!(!src.contains("prom-uvm"));
    }

    #[test]
    fn bench_embeds_both_payloads() {
        let bench = render_bench("return function() return 1 end", &[0, 255, 65]);
        assert!(bench.contains("\\000\\255\\065"));
        assert!(bench.contains("buffer.fromstring"));
        assert!(bench.contains("COUNT"));
    }
}
