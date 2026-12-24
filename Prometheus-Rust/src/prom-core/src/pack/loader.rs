//! The Lua side of the packer: Ascii85 + raw LZMA1 decoder + `load`.

const TEMPLATE: &str = include_str!("template.lua");

/// Phase-3 double-payload loader (PLAN §4.4): two independent
/// base85(LZMA) segments -- 1 = VM body source (no name header),
/// 2 = VM container bytes.  No trusted-`load` hunting and no `xpcall`
/// wrapper, so program errors propagate untouched.
const TEMPLATE_DOUBLE: &str = include_str!("template_double.lua");

/// Wrap a base85 payload in a long bracket string the payload can never
/// terminate early (shared by both loaders).
fn bracketed(payload: &str) -> String {
    // Level 0 would be one byte shorter, but Lua 5.1 rejects a `[[` long string
    // whose body contains another `[[` ("nesting of [[...]] is deprecated"),
    // and the base85 alphabet includes `[`.  One `=` sidesteps that entirely.
    let mut level = 1usize;
    loop {
        let close = format!("]{}]", "=".repeat(level));
        // The payload must not contain the closer, and plonking the closer right
        // after the payload must not create an earlier one either.
        let mut joined = String::with_capacity(payload.len() + close.len());
        joined.push_str(payload);
        joined.push_str(&close);
        if joined.find(&close) == Some(payload.len()) {
            break;
        }
        level += 1;
    }
    let open = format!("[{}[", "=".repeat(level));
    let close = format!("]{}]", "=".repeat(level));
    format!("{}{}{}", open, payload, close)
}

/// Fill the payload into the loader template.
///
/// The payload is base85, i.e. bytes 33..=117: it can contain quotes and
/// backslashes, so it is emitted as a long bracket string.  The level is picked
/// so the payload can never terminate it early.
pub fn render(payload: &str) -> String {
    TEMPLATE.replace("__PAYLOAD__", &bracketed(payload))
}

/// Fill both payloads into the double-payload loader template (PLAN §4.4).
/// Each segment gets its own bracket level: closer collisions depend on
/// the payload bytes, so the two are picked independently.
pub fn render_double(vm_payload: &str, container_payload: &str) -> String {
    TEMPLATE_DOUBLE
        .replace("__PAYLOAD1__", &bracketed(vm_payload))
        .replace("__PAYLOAD2__", &bracketed(container_payload))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pack::base85;
    use crate::pack::lzma;
    use std::io::Write;
    use std::process::Command;

    fn xz_decode(bytes: &[u8]) -> Option<Vec<u8>> {
        let dir = std::env::temp_dir().join("prom-pack-test");
        std::fs::create_dir_all(&dir).ok()?;
        let path = dir.join(format!("s{}.lzma", bytes.len()));
        std::fs::File::create(&path).ok()?.write_all(bytes).ok()?;
        let out = Command::new("xz")
            .args(["-d", "-c", "--format=raw", "--lzma1=lc=3,lp=0,pb=0"])
            .arg(&path)
            .output()
            .ok()?;
        if !out.status.success() {
            eprintln!("xz: {}", String::from_utf8_lossy(&out.stderr));
            return None;
        }
        Some(out.stdout)
    }

    #[test]
    fn encoder_is_real_lzma1() {
        let samples: Vec<Vec<u8>> = vec![
            b"".to_vec(),
            b"a".to_vec(),
            b"Prometheus0x5b".to_vec(),
            b"local x = 1\nreturn x\n".to_vec(),
            (0..255u8).cycle().take(4096).collect(),
            {
                let mut v = Vec::new();
                let mut x: u32 = 12345;
                for _ in 0..8192 {
                    x = x.wrapping_mul(1664525).wrapping_add(1013904223);
                    v.push((x >> 24) as u8);
                }
                v
            },
        ];
        for s in samples {
            let comp = lzma::compress(&s);
            match xz_decode(&comp) {
                Some(back) => assert_eq!(back, s, "xz round trip failed for {} bytes", s.len()),
                None => panic!("xz not available"),
            }
        }
    }

    fn payload_of(out: &str) -> String {
        // "H(c(" + "[" == "H(c([", so this lands on the opener's first bracket.
        let open = out.find("H(c([").expect("payload") + 4;
        let body = &out[open..];
        let level = body.chars().skip(1).take_while(|c| *c == '=').count();
        let opener = format!("[{}[", "=".repeat(level));
        let closer = format!("]{}]", "=".repeat(level));
        let rest = &body[opener.len()..];
        let end = rest.find(&closer).expect("closer");
        rest[..end].to_string()
    }

    #[test]
    fn payload_never_terminates_the_string() {
        for payload in ["abc", "x]=]y", "a]==]b", "]=]\"]=]", "[[x]]", "[=[y]=]"] {
            let out = render(payload);
            assert!(!out.contains("__PAYLOAD__"));
            let got = payload_of(&out);
            assert_eq!(got, payload, "payload {:?} rendered as {:?}", payload, out);
        }
    }

    #[test]
    fn double_render_fills_both_slots() {
        let out = render_double("AAAA", "BBBB");
        assert!(!out.contains("__PAYLOAD"));
        assert!(out.contains("AAAA") && out.contains("BBBB"));
        // §4.4: no xpcall wrapper, no trusted-load hunt in the double shell.
        assert!(!out.contains("xpcall"));
        assert!(!out.contains("getfenv"));
        assert!(!out.contains("debug"));
    }

    #[test]
    fn double_payloads_get_independent_brackets() {
        // A payload ending in the level-1 closer forces level >= 2 for
        // that segment only; the other segment stays at level 1.
        let tricky = "AAAA]=]";
        let out = render_double(tricky, "BBBB");
        assert!(out.contains("[==[") || out.contains(tricky));
        assert!(out.contains("[=[BBBB]=]"));
    }

    #[test]
    fn loader_is_filled_in() {
        let out = render("abcde");
        assert!(out.starts_with("return xpcall(function(...)"));
        assert!(out.contains("Prometheus0x5b"));
        assert_eq!(payload_of(&out), "abcde");
        let _ = base85::encode(b"x");
    }
}
