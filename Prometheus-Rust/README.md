<div align="center">

<img src="assets/logo.png" alt="Prom-Rust logo" width="220" />

<h1>Prom-Rust</h1>

<p>
  <strong>Rust port of the Prometheus Lua obfuscator</strong><br>
  Lua 5.1 &bull; Luau &bull; Register VM &bull; Control Flow Flattening &bull; String Encryption
</p>

</div>

---

**Prom-Rust** is a Lua obfuscator written in Rust. It is a fork of
[Prometheus](https://github.com/prometheus-lua/Prometheus), the original
pure-Lua obfuscator by Elias Oelschner, converted to Rust by **LeakD**.

Site: [leakd.fr](https://leakd.fr)

The obfuscation pipeline follows Prometheus: AST transformations, register VM
virtualization, control-flow flattening, constant encryption and the rest of
the Lua-specific passes. The output format and step semantics match the Lua
reference.

> Based on Prometheus by Elias Oelschner, https://github.com/prometheus-lua/Prometheus

Supported targets:

- **Lua 5.1**
- **Luau**

---

## Quick Start

The folder contains a prebuilt release binary and the source of the obfuscator.

```bash
# Obfuscate a script with the Strong preset
leakD-rs.exe --preset Strong --seed 42 --out out.lua input.lua

# Medium preset
leakD-rs.exe --preset Medium --out out.lua input.lua
```

Run the output with `lua51` or `luau`:

```bash
lua51 out.lua
luau out.lua
```

### Build from source

```bash
cd src
cargo build --release
# binary: src/target/release/leakD-rs.exe
```

`src/` holds the obfuscator only: `prom-core` (library) and `prom-cli`
(`leakD-rs` binary). It contains no tests or benches.

---

## Folder layout

```
obfuscateur/
├── leakD-rs.exe          prebuilt release binary
├── README.md
├── assets/
│   ├── logo.png
│   ├── bench-obfuscation.png
│   └── bench-obfuscation.json
├── out/
│   ├── script.lua          original test script
│   └── script.strong.luau  same script, Strong preset, seed 42
└── src/                    obfuscator source
    ├── Cargo.toml
    ├── prom-core/
    └── prom-cli/
```

---

## Options

Options match the Prometheus CLI:

| Option | Description |
|---|---|
| `--preset, --p <name>` | Minify, Weak, Cff, Vmify, Medium, Strong |
| `--config, --c <file>` | Custom config (Lua table or JSON) |
| `--out, --o <file>` | Output path |
| `--source-map <file>` | Write a source map |
| `--source-map-no-sources` | Omit embedded source text |
| `--Lua51` / `--LuaU` | Force the target runtime |
| `--pretty` | Pretty print output |
| `--nocolors` | Disable colored logs |
| `--seed <n>` | Reproducible output (Rust addition) |
| `--version, -v` | Print version |
| `--help, -h` | Show help |

Presets: **Minify, Weak, Cff, Vmify, Medium, Strong**.

---

## Example

### Input

```lua
-- out/script.lua
local eggs = {
  "mini-egg 1/3: you found the string table",
  "mini-egg 2/3: the VM dispatch is just a switch",
  "mini-egg 3/3: flag{deobf_baby_ez}",
}
print("deobf baby ez ")
```

### Obfuscated output

`out/script.strong.luau` is the same script obfuscated with `--preset Strong --seed 42`
(99,706 bytes, 30,666% of the source). It runs on Lua 5.1, LuaJIT and Luau and
prints `deobf baby ez `.

---

## Benchmark

Obfuscation time, Rust (`leakD-rs.exe`) against the Lua reference
(`Prometheus/cli.lua`), measured on the `Medium` and `Strong` presets only.
Median wall clock over 5 runs per file and preset.

![Obfuscation time: Rust vs Lua](assets/bench-obfuscation.png)

| preset | file | Rust | Lua | speedup |
|---|---|---:|---:|---:|
| Medium | script.lua | 0.13 s | 1.59 s | 12.4x |
| Medium | primes.lua | 0.14 s | 1.76 s | 12.7x |
| Medium | matrix.lua | 0.21 s | 1.53 s | 7.3x |
| Medium | state-machine.lua | 0.10 s | 1.29 s | 13.5x |
| Medium | closures.lua | 0.09 s | 1.01 s | 11.1x |
| Strong | script.lua | 0.08 s | 1.36 s | 16.1x |
| Strong | primes.lua | 0.08 s | 1.29 s | 16.5x |
| Strong | matrix.lua | 0.12 s | 1.67 s | 14.4x |
| Strong | state-machine.lua | 0.10 s | 1.53 s | 16.1x |
| Strong | closures.lua | 0.17 s | 2.38 s | 14.3x |

Raw numbers: `assets/bench-obfuscation.json`. The Rust binary finishes in
0.08–0.21 s where the Lua reference takes 1.0–2.4 s, a speedup of 7.3x to
16.5x on these files. The full four-preset comparison is in the repository under
`reports/bench.md` (8.69x Minify, 2.05x Weak, 13.45x Medium, 17.00x Strong on
the corpus totals).

---

## License and attribution

Prom-Rust is based on Prometheus by Elias Oelschner,
https://github.com/prometheus-lua/Prometheus, and is distributed under the
Prometheus License (see `src/LICENSE`).

Any product or service that uses or integrates this software must include the
attribution:

```text
Based on Prometheus by Elias Oelschner, https://github.com/prometheus-lua/Prometheus
```

Obfuscated output files produced by the tool do not need to carry this notice.
