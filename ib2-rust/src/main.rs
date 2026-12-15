//! `ib2` — command line front-end.
//!
//! ```text
//! ib2 obfuscate <in.lua> <out.lua> [options]   compile + obfuscate
//! ib2 chunk <in.luac> <out.lua> [options]     obfuscate a precompiled chunk
//! ib2 roundtrip <in.luac> [out.luac]          decode + re-encode (byte exact)
//! ib2 disasm <in.luac>                        Lua 5.1 listing
//! ib2 disasm-isa <in.lua>                     canonical tagged-ISA listing
//! ib2 info <in.luac>                          chunk statistics
//! ib2 minify <in.lua> <out.lua> [options]      compress the source, one line
//! ```
//!
//! `obfuscate` compiles source with the in-tree Lua 5.1 front-end. `chunk`
//! still accepts an existing Lua 5.1 binary chunk.

use ib2::chunk;
use ib2::cflow;
use ib2::ir;
use ib2::obfuscator::Obfuscator;
use ib2::settings::ObfuscationSettings;

fn usage() -> ! {
    eprintln!(
        "usage:
  ib2 obfuscate <in.lua> <out.lua> [options]   compile in-process, then obfuscate
  ib2 chunk <in.luac> <out.lua> [options]     obfuscate an existing chunk
  ib2 roundtrip <in.luac> [out.luac]          decode + re-encode (byte exact)
  ib2 disasm <in.luac>                        Lua 5.1 listing
  ib2 disasm-isa <in.lua>                     canonical tagged-ISA listing
  ib2 info <in.luac>                          chunk statistics
  ib2 map <in.lua>                            vindex map + mutated instructions
  ib2 minify <in.lua> <out.lua> [options]     compress source: dead code, 1-2
                                              letter locals, comments and all
                                              optional layout, one single line

options:
  --seed <i32>          dotnet-Random seed (default: a fresh random one per
                        run; pass a number for byte-identical output)
  --no-cflow            disable control flow
  --no-compress         embed the bytecode stream verbatim (no inflater)
  --no-mutate           disable OpMutated
  --no-spam             disable the TestSpam pass
  --no-bounce           disable the Bounce pass
  --no-flip             disable the TestFlip pass
  --mutations <n>       MaxMutations (default 200)
  --lines               PreserveLineInfo (rejected together with --compress)
  --superoperators      accepted for compatibility; rejected with a note
  --no-minify           skip the final source-compression pass (keeps the
                        watermark comment; only useful for debugging)
  --verbose             per-stage statistics

minify options:
  --no-dead             keep unused locals and uncalled global functions
  --no-rename           keep the original identifiers
  --upper               use A..Zaa.. instead of a..zaa..
  --shuffle-names       draw the local names from a shuffled pool (obfuscate
                        always does this; here it is opt-in so the standalone
                        `minify` output stays byte-stable)
  --semicolons          put `;` between every statement
  --chunk-out <path>    also write a luac chunk of the minified program; its
                        register file is the original one, with the dead
                        stores removed"
    );
    std::process::exit(2)
}

/// `System.Random()` with no seed — a per-run nonce for the seed itself.
fn fresh_seed() -> i32 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    // Mix in the address of a fresh allocation so two runs that land in the
    // same nano-tick still differ.
    let boxed = Box::new(0u8);
    let addr = &*boxed as *const u8 as u64;
    let mut x = nanos ^ addr.rotate_left(32) ^ (std::process::id() as u64).rotate_left(17);
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
    x ^= x >> 33;
    (x as u32 & 0x7fff_ffff) as i32
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        usage();
    }
    let cmd = args[1].clone();
    let mut positional: Vec<String> = Vec::new();
    let mut opts = Obfuscator::default();
    let mut verbose = false;
    let mut minify_opts = ib2::minify::Options::default();
    let mut chunk_out: Option<String> = None;
    // Upstream calls `new Random()`, so every run is different. This port
    // stays reproducible when the user names a seed, and picks a fresh one
    // when they do not — which is what makes the base86 alphabet, the name
    // pool order and the junk targets change from run to run.
    let mut seed: Option<i32> = None;

    let mut i = 2;
    while i < args.len() {
        let a = args[i].as_str();
        match a {
            "--seed" => {
                i += 1;
                seed = Some(args.get(i).and_then(|s| s.parse().ok()).unwrap_or(0));
            }
            "--mutations" => {
                i += 1;
                opts.settings.max_mutations = args.get(i).and_then(|s| s.parse().ok()).unwrap_or(200);
            }
            "--no-cflow" => opts.settings.control_flow = false,
            "--no-compress" => opts.settings.bytecode_compress = false,
            "--no-mutate" => opts.settings.mutate = false,
            "--no-spam" => opts.cflow.test_spam = false,
            "--no-bounce" => opts.cflow.bounce = false,
            "--no-flip" => opts.cflow.test_flip = false,
            "--lines" => opts.settings.preserve_line_info = true,
            "--superoperators" => {
                eprintln!(
                    "note: super operators are not implemented in this port \
                     (see ib2-rust/README.md, deviation 3); they only shrink the \
                     output and do not change semantics, so the run continues \
                     without them"
                );
                opts.settings.super_operators = false;
            }
            "--verbose" => verbose = true,
            "--no-minify" => opts.minify_output = false,
            "--no-dead" => minify_opts.dead_code = false,
            "--no-rename" => minify_opts.rename = false,
            "--shuffle-names" => minify_opts.shuffle_names = true,
            "--upper" => minify_opts.upper = true,
            "--semicolons" => minify_opts.semicolons = true,
            "--chunk-out" => {
                i += 1;
                chunk_out = args.get(i).cloned();
            }
            other if other.starts_with("--") => {
                eprintln!("unknown option {other}");
                usage();
            }
            other => positional.push(other.to_string()),
        }
        i += 1;
    }

    opts.seed = seed.unwrap_or_else(fresh_seed);
    minify_opts.name_seed = opts.seed;
    if verbose {
        eprintln!("seed: {}", opts.seed);
    }

    match cmd.as_str() {
        "roundtrip" => {
            let data = read_arg(&positional, 0);
            let proto = parse(&data);
            let out = chunk::write_chunk(&proto);
            let same = out == data;
            println!("{} bytes in, {} out, identical={}", data.len(), out.len(), same);
            if let Some(p) = positional.get(1) {
                std::fs::write(p, &out).expect("write");
            }
            if !same {
                std::process::exit(1);
            }
        }
        "disasm" => {
            let data = read_arg(&positional, 0);
            let proto = parse(&data);
            let m = ir::Module::from_proto(&proto);
            print!("{}", ir::disassemble(&m, m.root));
        }
        "disasm-isa" => {
            let in_path = positional.first().unwrap_or_else(|| usage()).clone();
            let source = std::fs::read(&in_path).expect("read input");
            let program = ib2::frontend::compile(&source, &format!("@{in_path}"))
                .unwrap_or_else(|e| {
                    eprintln!("compile error: {e}");
                    std::process::exit(1);
                });
            let mut listing = String::new();
            ib2::isa::disassemble(&program, program.root, 0, &mut listing);
            print!("{listing}");
        }
        "info" => {
            let data = read_arg(&positional, 0);
            let proto = parse(&data);
            let m = ir::Module::from_proto(&proto);
            println!("protos: {}", m.protos.len());
            println!("instructions: {}", m.instrs.len());
            println!("constants: {}", count_consts(&proto));
            println!("bytes: {}", data.len());
        }
        "map" => {
            // dev aid: vindex -> opcode class, then the mutated program
            let in_path = positional.first().unwrap_or_else(|| usage()).clone();
            let src = std::fs::read(&in_path).expect("read input");
            let proto = compile_source(&src, &format!("@{in_path}")).unwrap_or_else(|e| {
                eprintln!("compile failed: {e}");
                std::process::exit(1);
            });
            let mut protos = vec![proto];
            let mut rng = ib2::rng::DotNetRandom::new(opts.seed);
            ib2::cflow::run(&mut protos, &mut rng, &opts.cflow);
            let mut module = ir::Module::from_proto(&protos[0]);
            let plan = ib2::vmgen::plan(&module, &opts.settings, &mut rng);
            for (mode, virtuals) in plan.virtuals.iter().enumerate() {
                println!("mode {mode}:");
                for (i, v) in virtuals.iter().enumerate() {
                    println!("{i}\t{}", v.def().name);
                }
            }
            ib2::vmgen::mutate_all(&mut module, &plan);
            println!("--- mutated ---");
            for pid in 0..module.protos.len() {
                println!("proto {pid}:");
                let mut transitions = plan.mode_transitions[pid].iter().peekable();
                for pc in 0..module.protos[pid].code.len() {
                    let mode = plan.mode_at_pc[pid][pc] as usize;
                    if transitions.peek().is_some_and(|(start, _)| *start == pc) {
                        let (_, block_mode) = transitions.next().expect("peeked transition");
                        println!("  block @pc {pc} (mode {block_mode}):");
                    }
                    let iid = module.protos[pid].code[pc];
                    let ins = &module.instrs[iid];
                    let vi = plan.vindex.get(&(pid, pc)).copied().unwrap_or(-1);
                    let name = if vi >= 0 {
                        plan.virtuals[mode][vi as usize].def().name
                    } else {
                        "-"
                    };
                    println!(
                        "  [{pc:03}] {:<10} {:<14} A={:<4} B={:<6} C={:<4}",
                        format!("{:?}", ins.opcode),
                        name,
                        ins.a,
                        ins.b,
                        ins.c
                    );
                }
            }
        }
        "minify" => {
            let in_path = positional.first().unwrap_or_else(|| usage()).clone();
            let out_path = positional.get(1).unwrap_or_else(|| usage()).clone();
            let data = std::fs::read(&in_path).expect("read input");
            if data.starts_with(&[0x1B, b'L', b'u', b'a']) {
                // A precompiled chunk: no source to rewrite, so only the dead
                // stores can go.
                let (out, s) = ib2::minify::strip_chunk(&data).unwrap_or_else(|e| {
                    eprintln!("error: {e}");
                    std::process::exit(1);
                });
                std::fs::write(&out_path, &out).expect("write output");
                if verbose {
                    eprintln!("removed {} dead stores", s.removed);
                }
                return;
            }
            let src = String::from_utf8_lossy(&data).into_owned();
            let res = ib2::minify::minify(&src, &minify_opts).unwrap_or_else(|e| {
                eprintln!("error: {e}");
                std::process::exit(1);
            });
            std::fs::write(&out_path, &res.text).expect("write output");
            if let Some(p) = chunk_out.as_ref() {
                // Recompile the minified text, then graft the original
                // register file on and drop the dead stores. The instructions
                // that survive are bit-identical to the original chunk's.
                let original = compile_source(src.as_bytes(), &format!("@{in_path}"))
                    .unwrap_or_else(|e| {
                        eprintln!("compile (original) failed: {e}");
                        std::process::exit(1);
                    });
                let (proto, dstats) = ib2::minify::recompile_keeping_registers(
                    &res.text,
                    &original,
                    |text| compile_source(text.as_bytes(), "=minified"),
                )
                .unwrap_or_else(|e| {
                    eprintln!("error: {e}");
                    std::process::exit(1);
                });
                std::fs::write(p, chunk::write_chunk(&proto)).expect("write chunk");
                if verbose {
                    eprintln!("chunk: {} dead stores removed", dstats.removed);
                }
            }
            if verbose {
                let s = &res.stats;
                let pct = if s.bytes_in == 0 {
                    0.0
                } else {
                    100.0 * (s.bytes_in - s.bytes_out) as f64 / s.bytes_in as f64
                };
                eprintln!(
                    "{} -> {} bytes ({:.1}% smaller), {} lines, longest {} bytes",
                    s.bytes_in, s.bytes_out, pct, s.lines, s.longest_line
                );
                eprintln!(
                    "locals={} dropped_locals={} dropped_functions={} pool={} overflow={}",
                    s.locals, s.dropped_locals, s.dropped_functions, s.pool_len, s.overflow
                );
            }
        }
        "obfuscate" | "chunk" => {
            let in_path = positional.first().unwrap_or_else(|| usage()).clone();
            let out_path = positional.get(1).unwrap_or_else(|| usage()).clone();
            let proto = if cmd == "chunk" {
                parse(&std::fs::read(&in_path).expect("read input"))
            } else {
                let source = std::fs::read(&in_path).expect("read input");
                compile_source(&source, &format!("@{in_path}")).unwrap_or_else(|e| {
                    eprintln!("compile failed: {e}");
                    std::process::exit(1);
                })
            };
            let res = opts.run_chunk(&proto).unwrap_or_else(|e| {
                eprintln!("error: {e}");
                std::process::exit(1);
            });
            std::fs::write(&out_path, &res.lua).expect("write output");
            if verbose {
                let s = &res.stats;
                eprintln!(
                    "protos={} instrs={} virtuals={} (mutations={}) raw={} compressed={}",
                    s.protos,
                    s.instructions,
                    s.virtual_opcodes,
                    s.mutations_used,
                    s.raw_bytes,
                    s.compressed
                );
                if s.base86 {
                    eprintln!(
                        "base86: {} chars, alphabet {}",
                        s.base86_bytes, s.base86_alphabet
                    );
                }
                eprintln!(
                    "cflow: flipped={} bounced={} spammed={} chunks={}",
                    s.cflow.flipped, s.cflow.bounced, s.cflow.spammed, s.cflow.chunks_with_cflow
                );
                eprintln!(
                    "lua: {} -> {} bytes after minify",
                    s.lua_before_minify, s.lua_after_minify
                );
                eprintln!("out: {} bytes", res.lua.len());
            }
        }
        other => {
            eprintln!("unknown command {other}");
            usage();
        }
    }
}

fn read_arg(positional: &[String], n: usize) -> Vec<u8> {
    let p = positional.get(n).unwrap_or_else(|| usage());
    std::fs::read(p).expect("read input")
}

fn parse(data: &[u8]) -> chunk::Proto {
    chunk::read_chunk(data).unwrap_or_else(|e| {
        eprintln!("parse error: {e}");
        std::process::exit(1);
    })
}

fn count_consts(p: &chunk::Proto) -> usize {
    p.constants.len() + p.protos.iter().map(count_consts).sum::<usize>()
}

/// Compile Lua source with the in-tree front-end, then lower the canonical
/// tagged ISA to the legacy `Proto` consumed by the existing VM backend.
fn compile_source(source: &[u8], chunkname: &str) -> Result<chunk::Proto, String> {
    let program = ib2::frontend::compile(source, chunkname)?;
    ib2::ircompile::lower_program(&program)
}

/// Unused-import guard for `cflow`/`settings` re-exports used by tests.
#[allow(dead_code)]
fn _typing(_: cflow::Opts, _: ObfuscationSettings) {}
