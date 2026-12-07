#!/usr/bin/env bash
# IKRX 的 IronBrew2.Program.cs 在 Unix 上写死了 /usr/bin/luac 和 /usr/bin/luajit
# （Windows 上则是 bin/ 里的 luac.exe / luajit.exe）。
# 仓库自带 Lua 5.1 参考运行时，这里把它们接到 /usr/bin，不改混淆器源码。
# luajit 只被用来运行纯 Lua 的 luasrcdiet 压缩器，Lua 5.1 可以直接顶替。
set -euo pipefail

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
BIN="$ROOT/IKRX/toolchains/bin"

[ -d "$BIN" ] || { echo "[lua] 缺少 $BIN，请先运行 scripts/build-ikrx.sh" >&2; exit 1; }
chmod +x "$BIN"/*

link() {
    local name="$1" target="$2"
    if [ -x "/usr/bin/$name" ] && [ "$(readlink -f "/usr/bin/$name")" = "$(readlink -f "$BIN/$target")" ]; then
        echo "[lua] /usr/bin/$name 已就绪"
        return 0
    fi
    if ln -sfn "$BIN/$target" "/usr/bin/$name" 2>/dev/null; then
        echo "[lua] /usr/bin/$name -> $BIN/$target"
    elif sudo -n ln -sfn "$BIN/$target" "/usr/bin/$name"; then
        echo "[lua] /usr/bin/$name -> $BIN/$target (sudo)"
    else
        echo "[lua] !! 无法写入 /usr/bin/$name；请手动执行: sudo ln -sf $BIN/$target /usr/bin/$name" >&2
        return 1
    fi
}

link luac   luac5.1
link luajit lua5.1
/usr/bin/luac -v
