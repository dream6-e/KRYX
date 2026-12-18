# Vendored dependencies (offline build)

`prom-core` only needs four crates from crates.io:

| crate | required by | version here |
|---|---|---|
| `rand` | `prom-core` (RNG traits) | 0.8.8 |
| `rand_chacha` | `prom-core` (`ChaCha8Rng`) | 0.3.1 |
| `rand_core` | both of the above | 0.6.4 |
| `ppv-lite86` | `rand_chacha` (SIMD chacha core) | 0.2.16 |
| `stacker` | `prom-core` (big-stack recursion) | 0.1.25 (replacement) |

The build sandbox only allows `github.com`, `api.github.com`,
`codeload.github.com`, `registry.npmjs.org`, `pypi.org` and
`files.pythonhosted.org`, so `crates.io` / `static.crates.io` are **not**
reachable and plain `cargo build` cannot fetch anything.

That is solved without touching a single line of the obfuscator's source:

* `rand`, `rand_core`, `rand_chacha` and `ppv-lite86` are exact upstream sources
  taken from GitHub tags (`rust-random/rand` tag `0.8.8`,
  `cryptocorrosion/cryptocorrosion` tag `ppv-lite86-0.2.16`). Their `Cargo.toml`
  is trimmed to the parts that matter for this build (path deps instead of
  registry deps, no `serde` / `getrandom` / `libc` optional deps, no benches or
  dev-dependencies). The RNG code itself is untouched, so `ChaCha8Rng` and
  `seed_from_u64` behave exactly like the registry crate — `--seed 42` gives a
  byte-identical result on every run.
* `stacker` is a small std-only replacement (`vendor/stacker/src/lib.rs`). The
  real crate depends on `psm`, which ships hand-written assembly plus a `cc`
  build script chain (`cc` → `shlex`, `ar_archive_writer` → `object` →
  `memchr`, `windows-sys`, …). None of that is reachable offline, so
  `stacker::grow(size, f)` now runs `f` on a scoped `std::thread` created with
  `stack_size(size)`. Same contract: "run this deeply recursive closure with a
  larger stack", which is what the parser in `prom-core/src/parse.rs` asks for.

Wiring lives at the bottom of `src/Cargo.toml` (`[patch.crates-io]`).
`src/Cargo.lock.upstream` keeps the original lockfile for reference; the
checked-in `src/Cargo.lock` is the one cargo resolved for the vendored crates.

Rebuild:

```bash
source scripts/env.sh
cd src && cargo build --release --offline
```
