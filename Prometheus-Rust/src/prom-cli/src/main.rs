// leakD-rs cli. mirrors src/cli.lua

use std::io::{Read, Write};
use std::path::Path;
use std::process::exit;

use prom_core::pipeline::{Config, Level, Pipeline};
use prom_core::Error;

const INSTALL_URL: &str =
    "https://raw.githubusercontent.com/prometheus-lua/Prometheus/master/install.sh";
const NAME: &str = "PROMETHEUS0X5B";

struct Colors {
    enabled: bool,
}

impl Colors {
    fn paint(&self, s: &str, code: &str) -> String {
        if self.enabled {
            format!("\x1b[0m\x1b[{}m{}\x1b[0m", code, s)
        } else {
            s.to_string()
        }
    }
}

fn log_info(c: &Colors, msg: &str) {
    println!("{}{}", c.paint(&format!("{}: ", NAME), "35"), msg);
}

fn log_warn(c: &Colors, msg: &str) {
    println!("{}{}", c.paint(&format!("{}: ", NAME), "33"), msg);
}

fn die(c: &Colors, msg: &str) -> ! {
    eprintln!("{}", c.paint(&format!("{}: {}", NAME, msg), "31"));
    exit(1);
}

fn help() {
    println!("Prometheus0x5b CLI");
    println!("Usage: Prometheus0x5b [command] [options] <input.lua>");
    println!();
    println!("Commands:");
    println!("  update                 Install latest release via installer script");
    println!("  trace                  Rewrite a traceback using a source map");
    println!("  --version, -v          Print CLI version");
    println!();
    println!("Obfuscation options:");
    println!("  --preset, --p <name>   Use preset (e.g. Minify, Medium, High)");
    println!("  --config, --c <file>   Use custom config Lua file");
    println!("  --out, --o <file>      Set output path");
    println!("  --source-map <file>   Write a source map for generated output");
    println!("  --source-map-no-sources Omit embedded source text from the map");
    println!("  --Lua51                Force Lua 5.1 target");
    println!("  --LuaU                 Force LuaU target");
    println!("  --classes              Enable experimental class/open class syntax");
    println!("  --declarations         Accept definition-file declare statements");
    println!("  --pretty               Pretty print output");
    println!("  --nocolors             Disable colored logs");
    println!("  --saveerrors           Persist parser errors to file");
}

fn version() -> String {
    std::env::var("PROMETHEUS0X5B_LUA_VERSION")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "dev".into())
}

fn run_update() {
    println!("Updating Prometheus0x5b using official installer");
    let cmd = format!("curl -fsSL '{}' | sh", INSTALL_URL);
    // on windows the installer is still a shell script; use git bash when present
    let (prog, flag) = if cfg!(windows) {
        ("bash", "-lc")
    } else {
        ("sh", "-c")
    };
    let ok = std::process::Command::new(prog)
        .arg(flag)
        .arg(&cmd)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !ok {
        eprintln!("Update failed");
        exit(1);
    }
    println!("Update completed");
}

fn read_file(p: &str) -> Option<Vec<u8>> {
    std::fs::read(p).ok()
}

fn write_file(p: &str, data: &[u8]) -> Result<(), String> {
    std::fs::write(p, data).map_err(|e| e.to_string())
}

fn path_basename(p: &str) -> String {
    p.replace('\\', "/")
        .split('/')
        .next_back()
        .unwrap_or(p)
        .to_string()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut colors = Colors { enabled: true };
    if args.first().map(|s| s.as_str()) == Some("update") {
        run_update();
        exit(0);
    }
    if args.first().map(|s| s.as_str()) == Some("--version")
        || args.first().map(|s| s.as_str()) == Some("-v")
    {
        println!("{}", version());
        exit(0);
    }
    if args.first().map(|s| s.as_str()) == Some("help")
        || args.first().map(|s| s.as_str()) == Some("--help")
        || args.first().map(|s| s.as_str()) == Some("-h")
    {
        help();
        exit(0);
    }
    if args.first().map(|s| s.as_str()) == Some("trace") {
        if let Err(e) = trace_cmd(&args[1..], &colors) {
            die(&colors, &e.to_string());
        }
        exit(0);
    }
    if let Err(e) = run(&args, &mut colors) {
        die(&colors, &e.to_string());
    }
}

fn trace_cmd(args: &[String], _colors: &Colors) -> Result<(), Error> {
    if args.first().map(|s| s.as_str()) == Some("--help")
        || args.first().map(|s| s.as_str()) == Some("-h")
    {
        println!("Usage: Prometheus0x5b trace --map <file.map> <traceback.txt|->");
        println!("Read a traceback from a file or standard input and rewrite generated locations.");
        return Ok(());
    }
    let mut map_path: Option<String> = None;
    let mut tb_path: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        let cur = &args[i];
        if cur == "--map" {
            i += 1;
            if i >= args.len() {
                return Err(Error::General("Option \"--map\" requires a path".into()));
            }
            map_path = Some(args[i].clone());
        } else if cur.starts_with('-') && cur != "-" {
            return Err(Error::General(format!("Unknown trace option \"{}\"", cur)));
        } else if tb_path.is_some() {
            return Err(Error::General(format!("Unexpected argument \"{}\"", cur)));
        } else {
            tb_path = Some(cur.clone());
        }
        i += 1;
    }
    let map_path =
        map_path.ok_or_else(|| Error::General("Trace requires \"--map <file.map>\"".into()))?;
    let tb_path = tb_path.ok_or_else(|| {
        Error::General("Trace requires a traceback file or '-' for standard input".into())
    })?;
    let map_json = read_file(&map_path)
        .ok_or_else(|| Error::General(format!("Could not read source map \"{}\"", map_path)))?;
    let map = prom_core::sourcemap::SourceMap::decode(&map_json)
        .map_err(|e| Error::General(format!("Invalid source map \"{}\": {}", map_path, e)))?;
    let tb = if tb_path == "-" {
        let mut s = Vec::new();
        std::io::stdin()
            .read_to_end(&mut s)
            .map_err(|e| Error::General(e.to_string()))?;
        s
    } else {
        read_file(&tb_path)
            .ok_or_else(|| Error::General(format!("Could not read traceback \"{}\"", tb_path)))?
    };
    let out = prom_core::trace::format(&tb, &map, &map_path)
        .map_err(|e| Error::General(format!("Could not format traceback: {}", e)))?;
    // lua writes trace output through io.stdout, which is text mode on windows
    #[cfg(windows)]
    let out = {
        let mut t = Vec::with_capacity(out.len() + out.len() / 16);
        let mut prev = 0u8;
        for b in out {
            if b == 10 && prev != 13 {
                t.push(13);
            }
            t.push(b);
            prev = b;
        }
        t
    };
    let mut so = std::io::stdout();
    so.write_all(&out)
        .map_err(|e| Error::General(e.to_string()))?;
    Ok(())
}

fn preset_config(name: &str) -> Option<Config> {
    prom_core::presets::get(name)
}

fn run(args: &[String], colors: &mut Colors) -> Result<(), Error> {
    let mut config: Option<Config> = None;
    let mut source_file: Option<String> = None;
    let mut out_file: Option<String> = None;
    let mut lua_version: Option<&str> = None;
    let mut seed_override: Option<i64> = None;
    let mut pretty_flag: Option<bool> = None;
    let mut source_map_file: Option<String> = None;
    let mut omit_sources = false;
    let mut save_errors = false;
    let mut allow_classes = false;
    let mut allow_declarations = false;
    let mut nocolors = false;

    let mut i = 0;
    while i < args.len() {
        let cur = &args[i];
        if cur.starts_with("--") {
            match cur.as_str() {
                "--preset" | "--p" => {
                    if config.is_some() {
                        log_warn(colors, "The config was set multiple times");
                    }
                    i += 1;
                    let name = args.get(i).map(|s| s.as_str()).unwrap_or("");
                    config = Some(preset_config(name).ok_or_else(|| {
                        Error::General(format!(
                            "A Preset with the name \"{}\" was not found!",
                            name
                        ))
                    })?);
                }
                "--config" | "--c" => {
                    i += 1;
                    let filename = args.get(i).cloned().unwrap_or_default();
                    if !Path::new(&filename).exists() {
                        return Err(Error::General(format!(
                            "The config file \"{}\" was not found!",
                            filename
                        )));
                    }
                    let content =
                        std::fs::read(&filename).map_err(|e| Error::General(e.to_string()))?;
                    let trimmed = content
                        .iter()
                        .position(|c| !c.is_ascii_whitespace())
                        .map(|i| &content[i..])
                        .unwrap_or(&[]);
                    let v = if trimmed.first() == Some(&b'{') {
                        prom_core::json::decode(&content)
                            .map(|j| prom_core::pipeline::ConfVal::from_json(&j))
                    } else {
                        prom_core::luaconf::parse(&content)
                    }
                    .map_err(|e| {
                        Error::General(format!(
                            "Failed to parse config file \"{}\": {}",
                            filename, e
                        ))
                    })?;
                    config = Some(Config::from_conf(&v)?);
                }
                "--out" | "--o" => {
                    i += 1;
                    if out_file.is_some() {
                        log_warn(colors, "The output file was specified multiple times!");
                    }
                    out_file = args.get(i).cloned();
                }
                "--source-map" => {
                    i += 1;
                    match args.get(i) {
                        Some(p) if !p.starts_with("--") => source_map_file = Some(p.clone()),
                        _ => {
                            return Err(Error::General(
                                "Option \"--source-map\" requires a path".into(),
                            ))
                        }
                    }
                }
                "--source-map-no-sources" => omit_sources = true,
                "--nocolors" => nocolors = true,
                "--seed" => {
                    i += 1;
                    let v = args.get(i).ok_or_else(|| {
                        Error::General("Option \"--seed\" requires a number".into())
                    })?;
                    seed_override = Some(v.parse::<i64>().map_err(|_| {
                        Error::General("Option \"--seed\" requires a number".into())
                    })?);
                }
                "--Lua51" => lua_version = Some("Lua51"),
                "--LuaU" => lua_version = Some("LuaU"),
                "--classes" => allow_classes = true,
                "--declarations" => allow_declarations = true,
                "--pretty" => pretty_flag = Some(true),
                "--saveerrors" => save_errors = true,
                other => log_warn(
                    colors,
                    &format!(
                        "The option \"{}\" is not valid and therefore ignored",
                        other
                    ),
                ),
            }
        } else if source_file.is_some() {
            return Err(Error::General(format!("Unexpected argument \"{}\"", cur)));
        } else {
            source_file = Some(cur.clone());
        }
        i += 1;
    }

    colors.enabled = !nocolors;

    let source_file =
        source_file.ok_or_else(|| Error::General("No input file was specified!".into()))?;
    let mut config = match config {
        Some(c) => c,
        None => {
            log_warn(
                colors,
                "No config was specified, falling back to Minify preset",
            );
            prom_core::presets::get("Minify").unwrap()
        }
    };
    if let Some(v) = lua_version {
        config.lua_version = prom_core::lex::LuaVersion::parse(v).unwrap();
    }
    if let Some(p) = pretty_flag {
        config.pretty = p;
    }
    if let Some(s) = seed_override {
        config.seed = s;
    }
    if allow_classes {
        config.allow_classes = true;
    }
    if allow_declarations {
        config.allow_declarations = true;
    }
    if source_map_file.is_some() {
        config.source_map = true;
    }
    if omit_sources {
        config.source_map_include_sources = false;
    }
    if !Path::new(&source_file).exists() {
        return Err(Error::General(format!(
            "The File \"{}\" was not found!",
            source_file
        )));
    }
    let out_file = out_file.unwrap_or_else(|| {
        if source_file.ends_with(".lua") {
            format!("{}.obfuscated.lua", &source_file[..source_file.len() - 4])
        } else {
            format!("{}.obfuscated.lua", source_file)
        }
    });
    if source_map_file.is_none() && config.source_map {
        source_map_file = Some(format!("{}.map", out_file));
    }
    if let Some(mp) = &source_map_file {
        prom_core::paths::check_map_paths(mp, &source_file, &out_file)?;
    }

    let source = read_file(&source_file)
        .ok_or_else(|| Error::General(format!("Could not read input file \"{}\"", source_file)))?;

    let mut pipeline = Pipeline::new(config)?;
    let result = pipeline.apply(&source, &source_file);
    if let Err(e) = &result {
        if save_errors {
            let name = if source_file.ends_with(".lua") {
                format!("{}.error.txt", &source_file[..source_file.len() - 4])
            } else {
                format!("{}.error.txt", source_file)
            };
            let _ = std::fs::write(name, e.to_string());
        }
        for (lvl, msg) in &pipeline.logs {
            if *lvl == Level::Info {
                log_info(colors, msg);
            }
        }
        for w in &pipeline.warnings {
            log_warn(colors, w);
        }
        return Err(e.clone());
    }
    let (out, mut map) = result.unwrap();
    for (lvl, msg) in &pipeline.logs {
        if *lvl == Level::Info {
            log_info(colors, msg);
        }
    }
    for w in &pipeline.warnings {
        log_warn(colors, w);
    }
    let map_json = if let Some(mp) = &source_map_file {
        let m = map.as_mut().ok_or_else(|| {
            Error::General(
                "The pipeline did not return a source map; check that source map support is enabled"
                    .into(),
            )
        })?;
        m.file = Some(path_basename(&out_file));
        prom_core::paths::rebase_map_sources(m, mp)?;
        Some(m.encode())
    } else {
        None
    };
    log_info(colors, &format!("Writing output to \"{}\"", out_file));
    // Prometheus0x5b watermark on every obfuscated output
    let header = b"-- obfuscated by Prometheus0x5b\n";
    let out = if out.starts_with(header) {
        out
    } else {
        let mut with_header = header.to_vec();
        with_header.extend_from_slice(&out);
        with_header
    };
    write_file(&out_file, &out).map_err(|e| {
        Error::General(format!(
            "Could not write output file \"{}\": {}",
            out_file, e
        ))
    })?;
    if let (Some(mp), Some(json)) = (&source_map_file, &map_json) {
        write_file(mp, json.as_bytes())
            .map_err(|e| Error::General(format!("Could not write source map \"{}\": {}", mp, e)))?;
    }
    Ok(())
}
