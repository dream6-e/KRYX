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
//! Port: the caller supplies a `luac` chunk (see `main.rs` for the CLI), the
//! chunk is decoded into `Proto`, control flow is applied, the VM is generated
//! and the bytecode stream is compressed and embedded. The compression is the
//! Rust module (`compress.rs`) rather than the Lua-side LZW decoder, and the
//! byte stream is no longer XOR-ed.

use crate::cflow;
use crate::chunk::Proto;
use crate::compress;
use crate::context::ObfuscationContext;
use crate::ir::Module;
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
}

impl Default for Obfuscator {
    fn default() -> Self {
        Obfuscator {
            settings: ObfuscationSettings::default(),
            seed: 0,
            cflow: cflow::Opts::default(),
            verbose: false,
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
    pub packed_bytes: usize,
    pub compressed: bool,
    pub cflow: cflow::Stats,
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
        let raw = Serializer::new(&module, &self.settings, &ctx, &plan.vindex).serialize();

        // --- bytecode string -------------------------------------------------
        let mut stats = Stats {
            protos: module.protos.len(),
            instructions: module.instrs.len(),
            virtual_opcodes: plan.virtuals.len(),
            mutations_used: plan.mutations_used,
            raw_bytes: raw.len(),
            packed_bytes: raw.len(),
            cflow: cflow_stats,
            ..Default::default()
        };

        let bytecode_lua = if self.settings.bytecode_compress {
            match compress::compress(&raw) {
                Some(c) => {
                    stats.compressed = true;
                    stats.packed_bytes = c.payload.len();
                    format!(
                        "{}\nlocal ByteString=inflate('{}',{},'{}');",
                        inflate_runtime(),
                        crate::lua::escape(&c.payload),
                        c.code_len,
                        crate::lua::escape(&c.alphabet.symbols)
                    )
                }
                None => format!("local ByteString='{}';", crate::lua::escape(&raw)),
            }
        } else {
            // upstream: every byte escaped as `\ddd`
            let mut s = String::with_capacity(raw.len() * 4 + 24);
            s.push_str("ByteString='");
            for b in &raw {
                s.push('\\');
                s.push_str(&b.to_string());
            }
            s.push_str("';\n");
            s
        };

        let mut lua = vmgen::emit_vm(
            &module,
            &self.settings,
            &ctx,
            &plan,
            bytecode_lua.trim_end(),
            &mut rng,
        );
        lua.push_str(WATERMARK);

        Ok(ObfuscateResult { lua, stats })
    }
}

/// The Lua side of `compress.rs`: 7-bit unpack + 126-symbol alphabet.
pub fn inflate_runtime() -> String {
    crate::compress::inflate_lua().to_string()
}

pub const WATERMARK: &str = "\n--[[ IronBrew:tm: obfuscation; Version 2.7.0 ]]\n";
