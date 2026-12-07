#!/usr/bin/env bash
# 从 IKRX/darklua-main 源码重建 darklua 0.19.0（离线、无 crates.io）。
# 产物: IKRX/darklua-main/target/release/darklua
# 包内已经附带预编译的 IKRX/darklua-bin/darklua，一般不需要跑这个脚本；
# 只有换机器/换架构、或想确认二进制与源码一致时才用。
#
# 用法: bash scripts/build-darklua.sh [--max-rounds N]
set -euo pipefail

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
SRC="${IKRX_DIR:-$ROOT/IKRX}"
DL="$SRC/darklua-main"

[ -d "$DL" ] || { echo "[darklua] 缺少 $DL，请先运行 scripts/build-ikrx.sh" >&2; exit 1; }

RUST_BIN="$SRC/.toolchains/rust-1.88.0/bin"
if [ ! -x "$RUST_BIN/cargo" ]; then
    echo "[darklua] 安装 Rust 1.88.0 工具链"
    bash "$ROOT/tools/bootstrap-rust.sh"
fi
export PATH="$RUST_BIN:$PATH"
export CARGO_NET_OFFLINE=true

echo "[darklua] cargo: $("$RUST_BIN/cargo" --version)"
python3 "$ROOT/scripts/build-darklua-offline.py" "$@"

BIN="$DL/target/release/darklua"
[ -x "$BIN" ] || { echo "[darklua] 构建失败，没有生成 $BIN" >&2; exit 1; }

mkdir -p "$SRC/darklua-bin"
cp "$BIN" "$SRC/darklua-bin/darklua"
strip "$SRC/darklua-bin/darklua" 2>/dev/null || true
echo "[darklua] 已更新 $SRC/darklua-bin/darklua ($(stat -c%s "$SRC/darklua-bin/darklua") 字节)"
bash "$ROOT/scripts/ensure-lua-tools.sh"
