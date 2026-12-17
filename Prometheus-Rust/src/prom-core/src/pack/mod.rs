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

/// Compress `src` and wrap it into the final artifact text.
pub fn pack_source(src: &str) -> String {
    let comp = lzma::compress(src.as_bytes());
    let mut payload = Vec::with_capacity(4 + comp.len());
    payload.extend_from_slice(&(src.len() as u32).to_be_bytes());
    payload.extend_from_slice(&comp);
    loader::render(&base85::encode(&payload))
}
