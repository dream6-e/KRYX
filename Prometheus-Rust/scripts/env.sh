#!/usr/bin/env bash
# Source this file to get the pinned toolchain on PATH:
#
#   source Prometheus-Rust/scripts/env.sh
#
# It exposes exactly the versions this repo was verified with:
#   rustc/cargo 1.88.0  (环境/.toolchains/rust-1.88.0, installed from npm @rustbin)
#   lua5.1 / luac5.1    (环境/toolchains/bin, built from 环境/vendor/lua-5.1.5)
#   luau / luau-compile (环境/toolchains/bin, built from 环境/vendor/luau-0.735)

_kryx_root=$(cd "$(dirname "${BASH_SOURCE[0]:-$0}")/../.." && pwd)

export KRYX_ROOT="$_kryx_root"
export OBF_ENV="$_kryx_root/环境"
export RUSTUP_HOME="${RUSTUP_HOME:-$OBF_ENV/.toolchains}"
export CARGO_HOME="${CARGO_HOME:-$OBF_ENV/.cargo-home}"
export CARGO_NET_OFFLINE=true   # crates.io is not reachable in this sandbox

export PATH="$OBF_ENV/.toolchains/rust-1.88.0/bin:$OBF_ENV/toolchains/bin:$PATH"

unset _kryx_root

if [ "${BASH_SOURCE[0]}" = "${0}" ]; then
    # executed, not sourced: just print what we have
    echo "KRYX_ROOT=$KRYX_ROOT"
    rustc --version || true
    cargo --version || true
    lua5.1 -v
    luau --obf-runtime-version 2>/dev/null || luau -h | head -1
fi
