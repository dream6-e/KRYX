#!/usr/bin/env bash
# Put this sandbox back into a state where `cargo test` works.
#
# The image has no Rust toolchain, no `lua`, and no `luac`, and the usual
# sources are unreachable: static.rust-lang.org, crates.io, deb.debian.org and
# lua.org all fail to connect. What *does* work is npm and pypi, so this script
# uses those two and nothing else:
#
#   Rust  — the @rustbin/* packages from npm (a prebuilt rustc + std + cargo,
#           pinned to 1.88.0). This is the same route the IronBrew package's own
#           tools/bootstrap-rust.sh uses; that script is vendored next to this
#           one and is run as-is.
#   Lua   — built from tools/env/vendor/lua-5.1.5 (the official 5.1.5 sources,
#           vendored) with the system gcc.
#
# Usage:
#   tools/env/setup.sh              # install, then print the PATH to use
#   . tools/env/setup.sh --export   # install and export PATH into this shell
#
# Afterwards:
#   cargo test --release
#   tools/compare-tests.sh /path/to/Tests
set -euo pipefail

HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
ROOT=$(cd "$HERE/../.." && pwd)          # ib2-rust/
PREFIX=${IB2_RUST_PREFIX:-"$ROOT/.toolchains/rust"}
BIN=${IB2_LOCAL_BIN:-"$ROOT/.toolchains/bin"}

say() { printf '[env] %s\n' "$*"; }

# --- Rust -------------------------------------------------------------------
# tools/bootstrap-rust.sh installs to $OBF_RUST_PREFIX (its own default is the
# directory it was unpacked from); point it at .toolchains/rust here.
if [[ -x "$PREFIX/bin/rustc" ]]; then
    say "rust already at $PREFIX ($("$PREFIX/bin/rustc" --version))"
else
    command -v npm >/dev/null || {
        echo 'error: npm is required (this image cannot reach static.rust-lang.org)' >&2
        exit 1
    }
    say "installing Rust via npm @rustbin/* -> $PREFIX"
    OBF_RUST_PREFIX="$PREFIX" "$HERE/bootstrap-rust.sh" >/dev/null
    say "rust ready: $("$PREFIX/bin/rustc" --version)"
fi

# --- Lua 5.1.5 + luac -------------------------------------------------------
mkdir -p "$BIN"
if [[ -x "$BIN/lua" && -x "$BIN/luac" ]]; then
    say "lua already at $BIN ($("$BIN/lua" -v 2>&1))"
else
    command -v gcc >/dev/null || {
        echo 'error: gcc is required to build the vendored Lua 5.1.5' >&2
        exit 1
    }
    say "building Lua 5.1.5 from tools/env/vendor -> $BIN"
    SRC="$HERE/vendor/lua-5.1.5/src"
    # `posix`, not `linux`: the latter links readline, which this image lacks.
    make -C "$SRC" clean >/dev/null 2>&1 || true
    make -C "$SRC" posix CC="${CC:-gcc}" >/dev/null 2>&1
    install -m755 "$SRC/lua"  "$BIN/lua"
    install -m755 "$SRC/luac" "$BIN/luac"
    make -C "$SRC" clean >/dev/null 2>&1 || true
    say "lua ready: $("$BIN/lua" -v 2>&1)"
fi

# --- how to use it ----------------------------------------------------------
PATHS="$PREFIX/bin:$BIN"
if [[ "${1:-}" == "--export" ]]; then
    export PATH="$PATHS:$PATH"
    say "PATH exported for this shell; cargo is $(command -v cargo)"
else
    cat <<EOF

Tools are installed. Point PATH at them:

  export PATH="$PATHS:\$PATH"

  cargo test --release
  cargo build --release
  tools/compare-tests.sh <Tests-dir>

(or run '. tools/env/setup.sh --export' instead of this script)
EOF
fi
