//! Pure-Rust port of [IronBrew 2](https://github.com/DefCon42/ironbrew-2).
//!
//! Pipeline (same shape as the C# original):
//!
//! ```text
//! source.lua --(embed Lua 5.1 compiler)--> chunk --(IR)--> transforms
//!            --> custom bytecode stream --(obfuscator)--> VM Lua source
//! ```
//!
//! Deliberate deviations from IronBrew 2.7.0, all of them documented:
//!
//! * the upstream build shelled out to `luac` and `luajit`; this crate embeds
//!   a Lua 5.1 compiler and a source minifier instead (single static binary),
//! * bytecode compression is a plain Rust module instead of the Lua-side LZW
//!   decoder, and the byte stream is no longer XOR-obfuscated (both were only
//!   there to trip up static analysis of the output; the VM is unchanged).

pub mod cflow;
pub mod chunk;
pub mod compress;
pub mod context;
pub mod generated;
pub mod ir;
pub mod isa;
pub mod frontend;
pub mod ircompile;
pub mod lua;
pub mod minify;
pub mod obfuscator;
pub mod opcodes;
pub mod rng;
pub mod serializer;
pub mod settings;
pub mod vmgen;
pub mod vmstrings;
pub mod vops;
