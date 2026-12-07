#!/usr/bin/env bash
# 用 IronBrew2 CLI 混淆单个 Lua 5.1 文件。
# 用法: bash scripts/run-ikrx.sh <input.lua> [output.lua]
#   默认输出 <input>.obf.lua（同目录）。
#
# 为什么要有这个包装：Program.cs 把所有中间文件写在 cwd 下，
# 用独立目录跑可以避免污染项目目录，也方便对比产物。
set -euo pipefail

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
SRC="${IKRX_DIR:-$ROOT/IKRX}"
DOTNET="${DOTNET:-$HOME/.dotnet/dotnet}"
DLL="$SRC/IronBrew2 CLI/bin/Release/net8.0/IronBrew2 CLI.dll"

[ $# -ge 1 ] || { echo "用法: bash scripts/run-ikrx.sh <input.lua> [output.lua]" >&2; exit 2; }
INPUT=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
[ -f "$INPUT" ] || { echo "[run] 输入文件不存在: $INPUT" >&2; exit 2; }
if [ $# -ge 2 ]; then
    OUT="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
else
    OUT="${INPUT%.*}.obf.lua"
fi
STEM=$(basename "${INPUT%.*}")

[ -x "$DOTNET" ] || { echo "[run] 找不到 .NET 8: $DOTNET（先跑 scripts/setup-dotnet8.sh）" >&2; exit 1; }
[ -f "$DLL" ]    || { echo "[run] 找不到构建产物（先跑 scripts/build-ikrx.sh）" >&2; exit 1; }

WORK="$SRC/.work/$STEM"
rm -rf "$WORK"
mkdir -p "$WORK/run"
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
