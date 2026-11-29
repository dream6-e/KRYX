#!/usr/bin/env bash
# Build the native pieces IronBrew 1 needs but the zip does not ship, then run the
# prebuilt CLI on a Lua input.
#
#   DOTNET=/tmp/ironbrew1-dotnet/dotnet bash ironbrew1-linux/build.sh [input.lua]
#
# Outputs, in ironbrew1-linux/out:
#   LuaCompiler-O.so   Lua 5.1.1 + 7 IronBrew opcodes, ABI-compatible with IronBrew1.dll
#   out.lua            obfuscated input, default settings
#   out_comp.lua       --compression
#   out_dyncomp.lua    --dynamic-opcodes --compression
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
REPO="$(cd "$HERE/.." && pwd)"
OUT="$HERE/out"
WORK="${WORK:-/tmp/ironbrew1-work}"
INPUT="${1:-${INPUT:-$HERE/sample/test.lua}}"
mkdir -p "$OUT" "$WORK"

# ---------------------------------------------------------------- 1. LuaCompiler-O.so
# IronBrew1.dll P/Invokes lib "LuaCompiler-O". Its Opcode enum is *not* stock Lua 5.1:
# it inserts BOR/BAND/BXOR/BLSHFT/BRSHFT/BNOT/INTDIV after POW (45 opcodes where stock
# 5.1 has 38). With a stock build every instruction from POW up decodes one slot off, so
# the anti-tamper stage looks for a "JMP with B == -1" that never appears and dies at
# SecurityPipeline.EnableSecurity line 1339 ("Sequence contains no matching element").
if [ ! -f "$OUT/LuaCompiler-O.so" ]; then
  echo "[1/3] building LuaCompiler-O.so (Lua 5.1.1 + IronBrew opcode table)"
  mkdir -p "$WORK/lua"
  tar xzf "$HERE/patches/lua-5.1.1.tar.gz" -C "$WORK/lua"
  cp "$HERE/patches/lopcodes.h" "$HERE/patches/lopcodes.c" "$HERE/patches/lvm.c" "$WORK/lua/lua-5.1.1/"
  ( cd "$WORK/lua/lua-5.1.1" && gcc -O2 -fPIC -shared -DLUA_USE_LINUX -I. \
      -o "$OUT/LuaCompiler-O.so" \
      lapi.c lcode.c ldebug.c ldo.c ldump.c lfunc.c lgc.c llex.c lmem.c lobject.c \
      lopcodes.c lparser.c lstate.c lstring.c ltable.c ltm.c lundump.c lvm.c lzio.c \
      lauxlib.c lbaselib.c ldblib.c liolib.c lmathlib.c loslib.c ltablib.c lstrlib.c \
      loadlib.c linit.c -lm )
else
  echo "[1/3] LuaCompiler-O.so already built"
fi

# ---------------------------------------------------------------- 2. stage the CLI
echo "[2/3] staging prebuilt IronBrew1 CLI"
RUN="$WORK/run"
rm -rf "$RUN"; mkdir -p "$RUN"
unzip -o -j -q "$REPO/Ironbrew 1.zip" \
  "Ironbrew 1/IronBrew1 CLI/bin/Release/net8.0/*" -d "$RUN"
cp "$OUT/LuaCompiler-O.so" "$RUN/"
cp "$HERE/darklua.js" "$RUN/darklua"
chmod +x "$RUN/darklua"
# darklua shim inputs come from the vendored tarball (no network, no version drift)
mkdir -p "$RUN/node_modules"
tar xzf "$HERE/vendor/darklua-wasm-0.1.0.tgz" -C "$RUN/node_modules"
mv "$RUN/node_modules/package" "$RUN/node_modules/darklua-wasm"

# ---------------------------------------------------------------- 3. obfuscate
DOTNET="${DOTNET:-}"
if [ -z "$DOTNET" ]; then
  echo "[3/3] ERROR: set DOTNET=/path/to/dotnet (see run.sh / fetch-dotnet.sh)" >&2
  exit 1
fi
cd "$RUN"
name="out.lua"
cp "$INPUT" src_default.lua
echo "      -> out.lua (default)"
"$DOTNET" "IronBrew1 CLI.dll" src_default.lua >/dev/null
cp out.lua "$OUT/out.lua"

cp "$INPUT" src_comp.lua
echo "      -> out_comp.lua --compression"
"$DOTNET" "IronBrew1 CLI.dll" src_comp.lua --compression >/dev/null
cp out.lua "$OUT/out_comp.lua"

cp "$INPUT" src_dyn.lua
echo "      -> out_dyncomp.lua --dynamic-opcodes --compression"
"$DOTNET" "IronBrew1 CLI.dll" src_dyn.lua --dynamic-opcodes --compression >/dev/null
cp out.lua "$OUT/out_dyncomp.lua"

echo "[3/3] done"
ls -l "$OUT"/*.lua
