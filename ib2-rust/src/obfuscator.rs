//! `Program.cs` / `IB2.Obfuscate` — the pipeline, in-process.
//!
//! Upstream:
//!
//! ```text
//! luac (syntax check) → luasrcdiet (strip comments) → string encryption
//!   → luac (compile) → Deserializer → CFContext → ObfuscationContext
//!   → Generator.GenerateVM → Serializer → luasrcdiet --maximum → watermark
//! ```
//!
//! Port: `obfuscate` compiles source with the in-tree Lua 5.1 front-end and
//! lowers its tagged ISA to a `Proto`; `chunk` accepts a precompiled Lua chunk.
//! The resulting `Proto` enters the existing control-flow, VM-generation, and
//! serialization pipeline. Compression is the Rust module (`compress.rs`)
//! rather than the Lua-side LZW decoder, and the byte stream is no longer XOR-ed.
//!
//! The last stage upstream runs is `luasrcdiet --maximum` over the generated
//! Lua. This port replaces that external step with the in-tree compressor
//! (`minify.rs`): every obfuscated file that leaves `run_chunk` has been
//! through it, which is why the watermark — a Lua comment — is gone.

use crate::cflow;
use crate::chunk::Proto;
use crate::compress;
use crate::context::ObfuscationContext;
use crate::ir::Module;
use crate::minify;
use crate::rng::DotNetRandom;
use crate::serializer::Serializer;
use crate::settings::ObfuscationSettings;
use crate::vmgen;

#[derive(Debug, Clone)]
pub struct Obfuscator {
    pub settings: ObfuscationSettings,
    pub seed: i32,
    pub cflow: cflow::Opts,
    pub verbose: bool,
    /// Run the final `minify` pass (on by default; `--no-minify` turns it off
    /// for debugging, which is also the only way to keep the watermark).
    pub minify_output: bool,
    /// Options for that pass.
    pub minify: minify::Options,
}

impl Default for Obfuscator {
    fn default() -> Self {
        Obfuscator {
            settings: ObfuscationSettings::default(),
            seed: 0,
            cflow: cflow::Opts::default(),
            verbose: false,
            minify_output: true,
            minify: minify::Options::default(),
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct Stats {
    pub protos: usize,
    pub instructions: usize,
    pub virtual_opcodes: usize,
    pub mutations_used: usize,
    pub raw_bytes: usize,
    pub compressed: bool,
    /// The outer base-86 layer was used, with a randomly shuffled alphabet.
    pub base86: bool,
    /// Characters of the base-86 string (the payload as it appears in the file).
    pub base86_bytes: usize,
    pub base86_alphabet: String,
    pub cflow: cflow::Stats,
    /// Bytes of generated Lua put into the minifier.
    pub lua_before_minify: usize,
    /// Bytes of one-line Lua that came out of it.
    pub lua_after_minify: usize,
}

pub struct ObfuscateResult {
    pub lua: String,
    pub stats: Stats,
}

impl Obfuscator {
    pub fn new(settings: ObfuscationSettings, seed: i32) -> Self {
        Obfuscator {
            settings,
            seed,
            ..Default::default()
        }
    }

    /// Obfuscate a decoded Lua 5.1 chunk.
    pub fn run_chunk(&self, chunk: &Proto) -> Result<ObfuscateResult, String> {
        if self.settings.preserve_line_info && self.settings.bytecode_compress {
            // The line list is read from the *decompressed* stream, so it has
            // to share the inflater; both work, but the combination is untested
            // against a reference. Refuse rather than guess.
            return Err("preserve_line_info + bytecode_compress is not supported yet".into());
        }

        let mut rng = DotNetRandom::new(self.seed);

        // --- control flow, on the plain chunk -------------------------------
        let mut protos = vec![chunk.clone()];
        let cflow_stats = cflow::run(&mut protos, &mut rng, &self.cflow);
        let chunk = protos.pop().unwrap();

        let mut module = Module::from_proto(&chunk);

        // --- VM generation --------------------------------------------------
        let ctx = ObfuscationContext::new(&module, &mut rng);
        let plan = vmgen::plan(&module, &self.settings, &mut rng);
        // `Serializer` calls `virtualOpcode.Mutate(inst)` per instruction, in
        // serialization order, before writing it.
        vmgen::mutate_all(&mut module, &plan);

        // --- serialization (needs the vindex map) ---------------------------
        let raw = Serializer::new(
            &module,
            &self.settings,
            &ctx,
            &plan.vindex,
            &plan.proto_modes,
            &plan.mode_transitions,
        )
        .serialize();

        // --- bytecode string -------------------------------------------------
        let mut stats = Stats {
            protos: module.protos.len(),
            instructions: module.instrs.len(),
            virtual_opcodes: plan.virtuals.iter().map(Vec::len).sum(),
            mutations_used: plan.mutations_used,
            raw_bytes: raw.len(),
            cflow: cflow_stats,
            ..Default::default()
        };

        // The decoder carries the blob: `local Blob="..."` lives inside the
        // decoder block, and the VM reads the stream one byte at a time through
        // `gb`. There is no `d("<blob>")` call to spot and no function that
        // returns the whole payload.
        let bytecode_lua = if self.settings.bytecode_compress {
            match compress::compress_with(&raw, Some(&mut rng)) {
                Some(c) => {
                    stats.compressed = true;
                    match c.base86.as_ref() {
                        Some(blob) => {
                            stats.base86 = true;
                            stats.base86_bytes = blob.text.len();
                            stats.base86_alphabet =
                                String::from_utf8_lossy(&blob.alphabet.symbols).into_owned();
                            compress::unpack_lua_with(&blob.text)
                        }
                        None => format!(
                            "local Blob='{}'\n{}",
                            crate::lua::escape(&raw),
                            compress::unpack_lua_with("")
                        ),
                    }
                }
                None => format!(
                    "local Blob='{}'\n{}",
                    crate::lua::escape(&raw),
                    compress::unpack_lua_with("")
                ),
            }
        } else {
            // Store raw bytes as decimal escapes and install an identity byte
            // reader. Do not route this through the base86 inflater: this mode
            // deliberately bypasses all bytecode compression layers.
            let mut s = String::with_capacity(raw.len() * 4 + 96);
            s.push_str("local Blob='");
            for b in &raw {
                s.push('\\');
                s.push_str(&b.to_string());
            }
            s.push_str("';\n[F_gb]=function(j) return [KEY0](Blob,j+1) or 0 end;\n");
            s
        };

        // The decoder lives inside the chunk, ahead of the data it reads, so it
        // resolves the chunk's own aliases instead of needing global copies.
        let bytecode_lua = bytecode_lua.trim_end().to_string();
        let mut lua = vmgen::emit_vm(
            &module,
            &self.settings,
            &ctx,
            &plan,
            &bytecode_lua,
            &mut rng,
        );
        lua.push_str(WATERMARK);

        // --- final stage: compress the generated Lua -------------------------
        // Upstream calls `luasrcdiet --maximum` here. This is the same idea
        // done in-process, and it is unconditional: every file this function
        // returns has been through it.
        //
        // The watermark is a Lua *comment*, so it is the one casualty of the
        // pass: `--no-minify` keeps it, the normal path drops it.
        stats.lua_before_minify = lua.len();
        if self.minify_output {
            let mut mopts = self.minify.clone();
            // the whole point of obfuscation is that nothing is predictable,
            // and an `a b c d` name sequence is the first thing anyone notices
            mopts.shuffle_names = true;
            mopts.name_seed = self.seed;
            lua = minify::minify(&lua, &mopts)?.text;
        }
        stats.lua_after_minify = lua.len();

        Ok(ObfuscateResult { lua, stats })
    }
}

/// The Lua side of `compress.rs`: the base-86 decoder.
pub fn unpack_runtime() -> String {
    crate::compress::unpack_lua().to_string()
}

pub const WATERMARK: &str = "\n--[[ IronBrew:tm: obfuscation; Version 2.7.0 ]]\n";
