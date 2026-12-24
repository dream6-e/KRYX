//! Whole-chunk packing: LZMA1 + Ascii85 + a small Lua loader.
//!
//! The step is applied to the *text* the pipeline produced (after renaming and
//! unparsing), so everything the earlier steps built -- VM bytecode strings,
//! constant arrays, flattened control flow -- ends up inside one compressed
//! blob and never appears verbatim in the artifact.

pub mod base85;
pub mod lzma;
pub mod loader;
mod fuzz;

/// Names the loader needs before it can call `load`: they travel *inside* the
/// compressed stream, so the artifact never spells them out and no character
/// table has to be embedded in the Lua side.
pub const HEADER_NAMES: [&str; 6] = ["debug", "rawget", "getfenv", "loadstring", "dump", "getinfo"];

/// Build the compressed container: `count, name\0, name\0, ..., source`.
fn container(src: &str) -> Vec<u8> {
    let mut plain = Vec::with_capacity(src.len() + 64);
    plain.push(HEADER_NAMES.len() as u8);
    for name in HEADER_NAMES {
        plain.extend_from_slice(name.as_bytes());
        plain.push(0);
    }
    plain.extend_from_slice(src.as_bytes());
    plain
}

/// Compress `src` and wrap it into the final artifact text.
pub fn pack_source(src: &str) -> String {
    let comp = lzma::compress(&container(src));
    loader::render(&base85::encode(&comp))
}

/// Phase 3 (PLAN §4.4): pack the prom-uvm VM body and its container as two
/// independent base85(LZMA) payloads.  Unlike `pack_source` there is no
/// name header (the VM body needs no trusted `load` lookup) and the two
/// segments share nothing, so either can be swapped/rebuilt on its own.
pub fn pack_double(vm_src: &str, container: &[u8]) -> String {
    let vm_payload = base85::encode(&lzma::compress(vm_src.as_bytes()));
    let container_payload = base85::encode(&lzma::compress(container));
    loader::render_double(&vm_payload, &container_payload)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pack_double_has_no_name_header_or_hook_hunt() {
        let out = pack_double("return 1", b"\x50\x55\x56\x4d\x02\x00\x00\x00");
        assert!(!out.contains("__PAYLOAD"));
        // The single-payload container embeds the loader name table in
        // plaintext-before-compression; the double VM segment must not
        // need it (nothing readable survives compression either way, so
        // this pins the template shape: decoder head + two segments).
        assert!(out.starts_with("return(function()local a,Z,l,f,x,b,R,L,O,Y,E,m="));
        assert!(!out.contains("prom-uvm"));
    }

    #[test]
    fn container_carries_the_names() {
        let c = container("return 1");
        assert_eq!(c[0] as usize, HEADER_NAMES.len());
        let mut rest = &c[1..];
        for name in HEADER_NAMES {
            let end = rest.iter().position(|b| *b == 0).unwrap();
            assert_eq!(&rest[..end], name.as_bytes());
            rest = &rest[end + 1..];
        }
        assert_eq!(rest, b"return 1");
    }
}
