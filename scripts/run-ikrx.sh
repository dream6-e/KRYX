#!/usr/bin/env bash
# 用 IronBrew2 CLI 混淆单个 Lua 5.1 文件。
# 用法: bash scripts/run-ikrx.sh <input.lua> [output.lua]
#   默认输出 <input>.obf.lua（同目录）。
#
# 为什么要有这个包装：Program.cs 会 chdir 到自己的 cwd 里执行 luac/luajit，
# 且命令行里用的是相对路径 ../Lua/Minifier/luasrcdiet.lua。
# 所以 cwd 的父目录必须有一份 Lua/（原 zip 里 bin/Debug 与 Lua 同级就是这个原因）。
set -euo pipefail

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
SRC="${IKRX_DIR:-$ROOT/IKRX}"
DOTNET="${DOTNET:-$HOME/.dotnet/dotnet}"
DLL="$SRC/IronBrew2 CLI/bin/Release/net8.0/IronBrew2 CLI.dll"

[ $# -ge 1 ] || { echo "用法: bash scripts/run-ikrx.sh <input.lua> [output.lua]" >&2; exit 2; }
INPUT=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
[ -f "$INPUT" ] || { echo "[run] 输入文件不存在: $INPUT" >&2; exit 2; }
OUT="${2:-${INPUT%.*}.obf.lua}"
STEM=$(basename "${INPUT%.*}")

[ -x "$DOTNET" ] || { echo "[run] 找不到 .NET 8: $DOTNET（先跑 scripts/setup-dotnet8.sh）" >&2; exit 1; }
[ -f "$DLL" ]    || { echo "[run] 找不到构建产物（先跑 scripts/build-ikrx.sh）" >&2; exit 1; }

WORK="$SRC/.work/$STEM"
rm -rf "$WORK"
mkdir -p "$WORK/run"
ln -s "$SRC/Lua" "$WORK/Lua"          # 让 ../Lua/Minifier/luasrcdiet.lua 可解析
cp "$INPUT" "$WORK/run/$STEM.lua"

cd "$WORK/run"
echo "[run] IronBrew2 混淆 $INPUT"
if ! "$DOTNET" "$DLL" "$STEM.lua"; then
    echo "[run] 混淆器返回失败" >&2
    exit 1
fi
[ -f out.lua ] || { echo "[run] 没有生成 out.lua" >&2; exit 1; }
cp out.lua "$OUT"
echo "[run] 产物: $OUT ($(wc -c <"$OUT") 字节)"
