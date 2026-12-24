//! prom-uvm CLI, stage-1 slice form (PLAN §11.1/§15 phase 1).
//!
//! ```text
//! prom-uvm --from-luau --seed 7 --out-bench bench.lua stage1.luau.lua
//! ```
//!
//! Emits the manual-assembly bench file (and optionally the raw container
//! and VM-body sources for inspection), or the final single-file
//! double-payload artifact (`--pack-out`, PLAN §4.4, phase 3). There is no
//! `--target` flag: the final layer is Luau-only (§3), and `--from-luau` is
//! the explicit confirmation required by the §3.2 rejection rule.

use std::process::exit;

const USAGE: &str = "usage: prom-uvm --from-luau [--seed N] --out-bench FILE \
                     [--out-container FILE] [--out-runtime FILE] [--pack-out FILE] [--dump] <stage1.lua>";

fn fail(msg: &str, code: i32) -> ! {
    eprintln!("{msg}");
    exit(code);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut seed: u64 = 1;
    let mut from_luau = false;
    let mut out_bench: Option<String> = None;
    let mut out_container: Option<String> = None;
    let mut out_runtime: Option<String> = None;
    let mut out_pack: Option<String> = None;
    let mut dump = false;
    let mut input: Option<String> = None;

    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        let value = |i: &mut usize| -> String {
            *i += 1;
            match args.get(*i) {
                Some(v) => v.clone(),
                None => fail(USAGE, 2),
            }
        };
        match a {
            "--from-luau" => from_luau = true,
            "--seed" => {
                let v = value(&mut i);
                seed = v.parse().unwrap_or_else(|_| fail("prom-uvm: --seed needs a u64", 2));
            }
            "--out-bench" => out_bench = Some(value(&mut i)),
            "--out-container" => out_container = Some(value(&mut i)),
            "--out-runtime" => out_runtime = Some(value(&mut i)),
            "--pack-out" => out_pack = Some(value(&mut i)),
            "--dump" => dump = true,
            "-h" | "--help" => fail(USAGE, 0),
            _ if a.starts_with('-') => fail(&format!("prom-uvm: unknown flag {a}\n{USAGE}"), 2),
            _ => {
                if input.is_some() {
                    fail(USAGE, 2);
                }
                input = Some(a.to_string());
            }
        }
        i += 1;
    }

    let input = match input {
        Some(p) => p,
        None => fail(USAGE, 2),
    };
    if !dump
        && out_bench.is_none()
        && out_container.is_none()
        && out_runtime.is_none()
        && out_pack.is_none()
    {
        fail(
            &format!("prom-uvm: nothing to write (stage-1 slice writes bench/container/runtime)\n{USAGE}"),
            2,
        );
    }

    let src = std::fs::read(&input)
        .unwrap_or_else(|e| fail(&format!("prom-uvm: cannot read {input}: {e}"), 1));
    let built = prom_uvm::build_from_source(&src, &input, seed, from_luau)
        .unwrap_or_else(|e| fail(&e, 1));

    if dump {
        let layout = prom_uvm::layout::Layout::from_seed(seed);
        let proto = prom_uvm::encoder::decode(&built.container, &layout)
            .unwrap_or_else(|e| fail(&e, 1));
        let mut out = String::new();
        let mut idx = 0usize;
        dump_proto(&proto, &mut idx, &mut out);
        print!("{out}");
        write_pack(&built, &out_pack, seed);
        return;
    }

    if let Some(path) = &out_bench {
        std::fs::write(path, built.bench_source())
            .unwrap_or_else(|e| fail(&format!("prom-uvm: cannot write {path}: {e}"), 1));
        println!("wrote {path}");
    }
    if let Some(path) = &out_container {
        std::fs::write(path, &built.container)
            .unwrap_or_else(|e| fail(&format!("prom-uvm: cannot write {path}: {e}"), 1));
        println!("wrote {path} ({} bytes)", built.container.len());
    }
    if let Some(path) = &out_runtime {
        let rt = renamed_runtime(&built, seed);
        std::fs::write(path, &rt)
            .unwrap_or_else(|e| fail(&format!("prom-uvm: cannot write {path}: {e}"), 1));
        println!("wrote {path} ({} bytes)", rt.len());
    }
    write_pack(&built, &out_pack, seed);
}

/// Original-route variable renaming for the final artifact: parse the
/// rendered shell and run it through prom-core's pipeline with no
/// steps -- bind + NameGen rename + compact unparse strips every
/// unnecessary character (whitespace, comments) and renames locals
/// before emission. The single-payload Packed path is untouched.
fn rename_route(src: &str, seed: u64) -> Result<String, String> {
    let mut cfg = prom_core::Config::default();
    cfg.seed = seed as i64;
    cfg.literal_parens = 0.0;
    cfg.steps = Vec::new();
    // Collect (and discard) the source map instead of letting the
    // pipeline append a `--!prom-line-map` trailer to the artifact.
    cfg.source_map = true;
    let mut pipe =
        prom_core::Pipeline::new(cfg).map_err(|e| format!("shell rename route: {e}"))?;
    let (out, _) = pipe
        .apply(src.as_bytes(), "shell.lua")
        .map_err(|e| format!("shell rename route: {e}"))?;
    String::from_utf8(out).map_err(|e| e.to_string())
}

/// Write the phase-3 double-payload artifact (PLAN §4.4) when requested:
/// VM body source and container bytes as two independent
/// base85(LZMA) segments via prom-core's pack machinery, then the
/// original-route rename pass over the shell before writing.
/// Runtime route: the original-route rename plus the control-flow
/// flattening step (and nothing else). Applied to the generated VM
/// body only -- the pack shell keeps the plain rename route.
fn runtime_route(src: &str, seed: u64) -> Result<String, String> {
    let mut cfg = prom_core::Config::default();
    cfg.seed = seed as i64;
    cfg.literal_parens = 0.0;
    cfg.steps = vec![prom_core::StepSpec {
        name: "FlattenDispatch".to_string(),
        settings: Vec::new(),
    }];
    cfg.source_map = true;
    let mut pipe =
        prom_core::Pipeline::new(cfg).map_err(|e| format!("runtime route: {e}"))?;
    let (out, _) = pipe
        .apply(src.as_bytes(), "runtime.lua")
        .map_err(|e| format!("runtime route: {e}"))?;
    let text = String::from_utf8(out).map_err(|e| e.to_string())?;
    Ok(collapse_ws(&text))
}

/// Collapse whitespace runs outside string literals to single spaces.
/// The flattened runtime otherwise arrives multi-line: the pipeline's
/// source-map render inserts a newline at every boundary between
/// original-source spans and the flattening step's generated (internal)
/// spans. The runtime chunk is one line by design (vm.lua idiom), and
/// the emitted code contains no comments, so token-preserving
/// whitespace collapse restores the single-line form.
fn collapse_ws(src: &str) -> String {
    let b = src.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(b.len());
    let mut i = 0;
    let mut pending_space = false;
    while i < b.len() {
        let c = b[i];
        if c == b'"' || c == b'\'' {
            if pending_space && !out.is_empty() {
                out.push(b' ');
            }
            pending_space = false;
            let quote = c;
            out.push(c);
            i += 1;
            while i < b.len() {
                let d = b[i];
                out.push(d);
                i += 1;
                if d == b'\\' && i < b.len() {
                    out.push(b[i]);
                    i += 1;
                } else if d == quote {
                    break;
                }
            }
            continue;
        }
        if c == b'[' {
            // possible long-bracket string: [=*[ ... ]=*]
            let mut j = i + 1;
            while j < b.len() && b[j] == b'=' {
                j += 1;
            }
            if j < b.len() && b[j] == b'[' {
                if pending_space && !out.is_empty() {
                    out.push(b' ');
                }
                pending_space = false;
                let level = j - i - 1;
                out.extend_from_slice(&b[i..=j]);
                i = j + 1;
                while i < b.len() {
                    if b[i] == b']' {
                        let mut k = i + 1;
                        while k < b.len() && b[k] == b'=' {
                            k += 1;
                        }
                        if k - i - 1 == level && k < b.len() && b[k] == b']' {
                            out.extend_from_slice(&b[i..=k]);
                            i = k + 1;
                            break;
                        }
                    }
                    out.push(b[i]);
                    i += 1;
                }
                continue;
            }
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
    String::from_utf8(out).expect("pipeline output is utf-8")
}

/// Original-route rename + control-flow flattening for the generated
/// VM body source, applied after generation: the `--out-runtime` file
/// and the copy embedded in the double-payload artifact both carry
/// renamed locals and flattened control flow.
fn renamed_runtime(built: &prom_uvm::BuiltProgram, seed: u64) -> String {
    runtime_route(&built.runtime_src, seed).unwrap_or_else(|e| fail(&e, 1))
}

fn write_pack(built: &prom_uvm::BuiltProgram, out_pack: &Option<String>, seed: u64) {
    if let Some(path) = out_pack {
        let packed = prom_core::pack::pack_double(
            &renamed_runtime(built, seed),
            &built.container,
        );
        let packed = rename_route(&packed, seed).unwrap_or_else(|e| fail(&e, 1));
        std::fs::write(path, &packed)
            .unwrap_or_else(|e| fail(&format!("prom-uvm: cannot write {path}: {e}"), 1));
        println!("wrote {path} ({} bytes)", packed.len());
    }
}

fn dump_proto(p: &prom_uvm::compiler::Proto, idx: &mut usize, out: &mut String) {
    use prom_uvm::compiler::Const;
    let my = *idx;
    *idx += 1;
    out.push_str(&format!(
        "PROTO {my} params={} vararg={} maxregs={} consts={} instrs={} children={}\n",
        p.params,
        p.is_vararg,
        p.max_regs,
        p.consts.len(),
        p.code.len(),
        p.children.len()
    ));
    for (i, c) in p.consts.iter().enumerate() {
        let text = match c {
            Const::Nil => "nil".to_string(),
            Const::Bool(b) => format!("bool {b}"),
            Const::Int(v) => format!("int {v}"),
            Const::Float(v) => format!("float {v}"),
            Const::Str(bytes) => {
                let mut t = String::from("str \"");
                for &b in bytes.iter().take(80) {
                    if b.is_ascii_graphic() && b != b'"' && b != b'\\' {
                        t.push(b as char);
                    } else {
                        t.push_str(&format!("\\x{b:02x}"));
                    }
                }
                if bytes.len() > 80 {
                    t.push_str("...");
                }
                t.push('"');
                t
            }
        };
        out.push_str(&format!("  K{i} = {text}\n"));
    }
    for (pc, ins) in p.code.iter().enumerate() {
        out.push_str(&format!("  {}: {:?} {} {} {}\n", pc + 1, ins.op, ins.a, ins.b, ins.c));
    }
    for ch in &p.children {
        dump_proto(ch, idx, out);
    }
}
