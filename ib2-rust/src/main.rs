//! `ib2` — command line front-end.
//!
//! ```text
//! ib2 obfuscate <in.lua> <out.lua> [options]   compile + obfuscate
//! ib2 chunk <in.luac> <out.lua> [options]     obfuscate a precompiled chunk
//! ib2 roundtrip <in.luac> [out.luac]          decode + re-encode (byte exact)
//! ib2 disasm <in.luac>                        Lua 5.1 listing
//! ib2 info <in.lua>                           chunk statistics
//! ```
//!
//! `obfuscate` shells out to `luac5.1`/`luac` for the compile step (the one
//! external dependency, exactly like upstream). `--no-compile` takes a chunk.

use ib2::chunk;
use ib2::cflow;
use ib2::ir;
use ib2::obfuscator::Obfuscator;
use ib2::settings::ObfuscationSettings;

fn usage() -> ! {
    eprintln!(
        "usage:
  ib2 obfuscate <in.lua> <out.lua> [options]   compile with luac5.1, then obfuscate
  ib2 chunk <in.luac> <out.lua> [options]     obfuscate an existing chunk
  ib2 roundtrip <in.luac> [out.luac]          decode + re-encode (byte exact)
  ib2 disasm <in.luac>                        Lua 5.1 listing
  ib2 info <in.luac>                          chunk statistics
  ib2 map <in.lua>                            vindex map + mutated instructions

options:
  --seed <i32>          dotnet-Random seed (default 0)
  --no-cflow            disable control flow
  --no-compress         embed the bytecode stream verbatim (no inflater)
  --no-mutate           disable OpMutated
  --no-spam             disable the TestSpam pass
  --no-bounce           disable the Bounce pass
  --no-flip             disable the TestFlip pass
  --mutations <n>       MaxMutations (default 200)
  --lines               PreserveLineInfo (rejected together with --compress)
  --superoperators      accepted for compatibility; rejected with a note
  --verbose             per-stage statistics"
    );
    std::process::exit(2)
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

    let mut i = 2;
    while i < args.len() {
        let a = args[i].as_str();
        match a {
            "--seed" => {
                i += 1;
                opts.seed = args.get(i).and_then(|s| s.parse().ok()).unwrap_or(0);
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
            other if other.starts_with("--") => {
                eprintln!("unknown option {other}");
                usage();
            }
            other => positional.push(other.to_string()),
        }
        i += 1;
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
            let src = std::fs::read_to_string(&in_path).expect("read input");
            let proto = compile_with_luac(&src).unwrap_or_else(|e| {
                eprintln!("luac failed: {e}");
                std::process::exit(1);
            });
            let mut protos = vec![proto];
            let mut rng = ib2::rng::DotNetRandom::new(opts.seed);
            ib2::cflow::run(&mut protos, &mut rng, &opts.cflow);
            let mut module = ir::Module::from_proto(&protos[0]);
            let plan = ib2::vmgen::plan(&module, &opts.settings, &mut rng);
            for (i, v) in plan.virtuals.iter().enumerate() {
                println!("{i}\t{}", v.def().name);
            }
            ib2::vmgen::mutate_all(&mut module, &plan);
            println!("--- mutated ---");
            for pid in 0..module.protos.len() {
                println!("proto {pid}:");
                for pc in 0..module.protos[pid].code.len() {
                    let iid = module.protos[pid].code[pc];
                    let ins = &module.instrs[iid];
                    let vi = plan.vindex.get(&(pid, pc)).copied().unwrap_or(-1);
                    let name = if vi >= 0 {
                        plan.virtuals[vi as usize].def().name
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
        "obfuscate" | "chunk" => {
            let in_path = positional.first().unwrap_or_else(|| usage()).clone();
            let out_path = positional.get(1).unwrap_or_else(|| usage()).clone();
            let proto = if cmd == "chunk" {
                parse(&std::fs::read(&in_path).expect("read input"))
            } else {
                let src = std::fs::read_to_string(&in_path).expect("read input");
                compile_with_luac(&src).unwrap_or_else(|e| {
                    eprintln!("luac failed: {e}");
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
                    "protos={} instrs={} virtuals={} (mutations={}) raw={} packed={} compressed={}",
                    s.protos,
                    s.instructions,
                    s.virtual_opcodes,
                    s.mutations_used,
                    s.raw_bytes,
                    s.packed_bytes,
                    s.compressed
                );
                eprintln!(
                    "cflow: flipped={} bounced={} spammed={} chunks={}",
                    s.cflow.flipped, s.cflow.bounced, s.cflow.spammed, s.cflow.chunks_with_cflow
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

/// Upstream compiled with `luac`; the port keeps that one step external so the
/// chunk is produced by the same compiler users have.
fn compile_with_luac(source: &str) -> Result<chunk::Proto, String> {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let tmp = std::env::temp_dir().join(format!("ib2-{}.lua", std::process::id()));
    std::fs::write(&tmp, source).map_err(|e| e.to_string())?;
    let outp = tmp.with_extension("luac");

    let mut last = String::new();
    for bin in ["luac5.1", "luac"] {
        let r = Command::new(bin)
            .arg("-o")
            .arg(&outp)
            .arg(&tmp)
            .stdin(Stdio::null())
            .output();
        match r {
            Ok(o) if o.status.success() => {
                let data = std::fs::read(&outp).map_err(|e| e.to_string())?;
                let _ = std::fs::remove_file(&tmp);
                let _ = std::fs::remove_file(&outp);
                return chunk::read_chunk(&data).map_err(|e| e.to_string());
            }
            Ok(o) => {
                last = String::from_utf8_lossy(&o.stderr).into_owned();
                let mut err = std::io::stderr();
                let _ = err.flush();
            }
            Err(_) => continue,
        }
    }
    Err(if last.is_empty() {
        "no luac5.1/luac on PATH".to_string()
    } else {
        last
    })
}

/// Unused-import guard for `cflow`/`settings` re-exports used by tests.
#[allow(dead_code)]
fn _typing(_: cflow::Opts, _: ObfuscationSettings) {}
