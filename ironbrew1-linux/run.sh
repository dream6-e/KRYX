#!/usr/bin/env bash
# One command: fetch the pinned runtime + shim inputs, build the native lib, obfuscate.
#
#   bash ironbrew1-linux/run.sh              # sample input
#   bash ironbrew1-linux/run.sh myscript.lua # your input
#   bash ironbrew1-linux/run.sh -w myscript.lua
#       also stamp the ＫＹＸ watermark (tools/watermark.py)
#
# Requires: git, unzip, gcc, node/npm, curl (all present in a stock sandbox).
# Optional: DOTNET=/path/to/dotnet  to reuse an existing .NET 8 host instead of
#           fetching the pinned one.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
REPO="$(cd "$HERE/.." && pwd)"
WORK="${WORK:-/tmp/ironbrew1-work}"

echo "== 0. verify pinned third-party inputs =="
( cd "$HERE" && sha256sum -c --quiet vendor/CHECKSUMS.sha256 )

echo "== 1. .NET 8 runtime =="
if [ -n "${DOTNET:-}" ]; then
  echo "   using DOTNET=$DOTNET"
else
  bash "$HERE/fetch-dotnet.sh"
  DOTNET="${IRONBREW1_DOTNET:-/tmp/ironbrew1-dotnet}/dotnet"
fi

WM=0
if [ "${1:-}" = "-w" ] || [ "${1:-}" = "--watermark" ]; then
  WM=1
  shift
fi

echo "== 2. obfuscate =="
INPUT="$(realpath "${1:-$HERE/sample/test.lua}")"
DOTNET="$DOTNET" WORK="$WORK" INPUT="$INPUT" bash "$HERE/build.sh"

if [ "$WM" = 1 ]; then
  echo "== 3. watermark =="
  # 只对未压缩产物有意义（压缩版是 Base36+LZW，没有 Base85 段）
  python3 "$HERE/tools/watermark.py" "$HERE/out/out.lua"
fi
