#!/usr/bin/env bash
# IKRX 的 IronBrew2.Program.cs 在真实路径上硬编码了 /usr/bin/luac 和 /usr/bin/darklua
# （Windows 上则是 PATH 里的 luac.exe / darklua.exe）。
# 仓库自带 Lua 5.1 参考运行时与编好的 darklua，这里把它们接到 /usr/bin，不改混淆器源码。
set -euo pipefail

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
SRC="${IKRX_DIR:-$ROOT/IKRX}"
BIN="$SRC/toolchains/bin"

[ -d "$BIN" ] || { echo "[lua] 缺少 $BIN，请先运行 scripts/build-ikrx.sh" >&2; exit 1; }
chmod +x "$BIN"/*

# darklua：优先用包内预编译二进制，其次用本地源码构建（scripts/build-darklua.sh）
DARKLUA=""
for cand in "$SRC/darklua-bin/darklua" "$SRC/darklua-main/target/release/darklua"; do
    if [ -x "$cand" ]; then DARKLUA="$cand"; break; fi
done
[ -n "$DARKLUA" ] || {
    echo "[lua] 找不到 darklua 二进制；请运行 bash scripts/build-darklua.sh 或确认 IKRX/darklua-bin/darklua 存在" >&2
    exit 1
}

link() {
    local name="$1" target="$2"
    if [ -x "/usr/bin/$name" ] && [ "$(readlink -f "/usr/bin/$name")" = "$(readlink -f "$target")" ]; then
        echo "[lua] /usr/bin/$name 已就绪"
        return 0
    fi
    if ln -sfn "$target" "/usr/bin/$name" 2>/dev/null; then
        echo "[lua] /usr/bin/$name -> $target"
    elif sudo -n ln -sfn "$target" "/usr/bin/$name"; then
        echo "[lua] /usr/bin/$name -> $target (sudo)"
    else
        echo "[lua] !! 无法写入 /usr/bin/$name；请手动执行: sudo ln -sf $target /usr/bin/$name" >&2
        return 1
    fi
}

link luac   "$BIN/luac5.1"
link darklua "$DARKLUA"
/usr/bin/luac -v
/usr/bin/darklua --version
