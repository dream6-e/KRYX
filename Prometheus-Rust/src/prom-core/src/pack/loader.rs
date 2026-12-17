//! The Lua side of the packer: Ascii85 + raw LZMA1 decoder + `load`.

const TEMPLATE: &str = include_str!("template.lua");

/// Fill the payload into the loader template.
///
/// The payload is base85, i.e. bytes 33..=117: it can contain quotes and
/// backslashes, so it is emitted as a long bracket string.  The level is picked
/// so the payload can never terminate it early.
pub fn render(payload: &str) -> String {
    let mut level = 0usize;
    loop {
        let close = format!("]{}]", "=".repeat(level));
        if !payload.contains(&close) {
            break;
        }
        level += 1;
    }
    let open = format!("[{}[", "=".repeat(level));
    let close = format!("]{}]", "=".repeat(level));
    TEMPLATE
        .replace("__PAYLOAD__", &format!("{}{}{}", open, payload, close))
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
            .args(["-d", "-c", "--format=raw", "--lzma1=lc=3,lp=0,pb=2"])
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

    #[test]
    fn payload_never_terminates_the_string() {
        for payload in ["abc", "x]=]y", "a]==]b", "]=]\"]=]"] {
            let out = render(payload);
            let start = out.find("local A=").unwrap();
            let line = out[start..].lines().next().unwrap();
            assert!(line.starts_with("local A=["), "bad open: {}", line);
            // the payload text must be recoverable verbatim
            let open = line.find('[').unwrap();
            let body = &line[open..];
            let level = body.chars().skip(1).take_while(|c| *c == '=').count();
            let opener = format!("[{}[", "=".repeat(level));
            let closer = format!("]{}]", "=".repeat(level));
            let inner = &body[opener.len()..body.len() - closer.len()];
            assert_eq!(inner, payload);
        }
    }

    #[test]
    fn loader_is_filled_in() {
        let out = render("abcde");
        assert!(out.contains("local A=[[abcde]]"));
        assert!(!out.contains("__PAYLOAD__"));
        let _ = base85::encode(b"x");
    }
}
