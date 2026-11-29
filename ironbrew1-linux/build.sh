#!/usr/bin/env bash
# Build the native pieces that IronBrew 1 needs but that the zip does not ship,
# then produce obfuscated test.lua with the prebuilt CLI.
#
#   bash ironbrew1-linux/build.sh
#
# Outputs (all in ./out):
#   LuaCompiler-O.so        Lua 5.1.1 + 7 bitwise opcodes, ABI-compatible with IronBrew1.dll
#   out.lua                 obfuscated test.lua (default settings)
#   out_comp.lua            obfuscated test.lua (--compression)
#   out_dyncomp.lua         obfuscated test.lua (--dynamic-opcodes --compression)
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
REPO="$(cd "$HERE/.." && pwd)"
OUT="$HERE/out"
WORK="${WORK:-/tmp/ironbrew1-work}"
mkdir -p "$OUT" "$WORK"

# ---------------------------------------------------------------- 1. LuaCompiler-O.so
# IronBrew1.dll P/Invokes lib "LuaCompiler-O". Its Opcode enum is *not* stock Lua 5.1:
# it inserts BOR/BAND/BXOR/BLSHFT/BRSHFT/BNOT/INTDIV after POW, i.e. 45 opcodes where
# stock 5.1 has 38. A stock LuaCompiler-O decodes every instruction past POW with the
# wrong opcode, so the anti-tamper stage looks for a "JMP with B == -1" that never
# exists and dies with "Sequence contains no matching element". Hence the patched copy.
if [ ! -f "$OUT/LuaCompiler-O.so" ]; then
  echo "[1/3] building LuaCompiler-O.so (Lua 5.1.1 + IronBrew opcode table)"
  cd "$WORK"
  tar xzf "$HERE/patches/lua-5.1.1.tar.gz"
  cp "$HERE/patches/lopcodes.h" "$HERE/patches/lopcodes.c" "$HERE/patches/lvm.c" lua-5.1.1/
  cd lua-5.1.1
  gcc -O2 -fPIC -shared -DLUA_USE_LINUX -I. -o "$OUT/LuaCompiler-O.so" \
      lapi.c lcode.c ldebug.c ldo.c ldump.c lfunc.c lgc.c llex.c lmem.c lobject.c \
      lopcodes.c lparser.c lstate.c lstring.c ltable.c ltm.c lundump.c lvm.c lzio.c \
      lauxlib.c lbaselib.c ldblib.c liolib.c lmathlib.c loslib.c ltablib.c lstrlib.c \
      loadlib.c linit.c -lm
else
  echo "[1/3] LuaCompiler-O.so already built"
fi

# ---------------------------------------------------------------- 2. stage the CLI
echo "[2/3] staging prebuilt IronBrew1 CLI from the zip"
RUN="$WORK/run"
rm -rf "$RUN"; mkdir -p "$RUN"
unzip -o -j -q "$REPO/Ironbrew 1.zip" \
  "Ironbrew 1/IronBrew1 CLI/bin/Release/net8.0/*" -d "$RUN"
cp "$OUT/LuaCompiler-O.so" "$RUN/"
cp "$REPO/ironbrew1-linux/darklua.js" "$RUN/darklua"
chmod +x "$RUN/darklua"
# darklua-wasm (only the JS glue + wasm engine are needed; the zip ships darkluaconfig.json)
if [ ! -d "$RUN/node_modules/darklua-wasm" ]; then
  ( cd "$RUN" && npm install --silent --no-audit --no-fund darklua-wasm >/dev/null )
fi

# ---------------------------------------------------------------- 3. obfuscate
# The CLI must be launched with a .NET runtime. Point DOTNET at any dotnet 8+ host:
#   DOTNET=/path/to/dotnet bash build.sh
DOTNET="${DOTNET:-dotnet}"
cd "$RUN"
for variant in "out.lua:" "out_comp.lua:--compression" "out_dyncomp.lua:--dynamic-opcodes --compression"; do
  name="${variant%%:*}"; flags="${variant#*:}"
  src="src_${name%.lua}.lua"
  cp "$REPO/ironbrew1-linux/sample/test.lua" "$src"
  echo "      -> $name ${flags:-(default settings)}"
  # shellcheck disable=SC2086
  "$DOTNET" "IronBrew1 CLI.dll" "$src" $flags >/dev/null
  cp out.lua "$OUT/$name"
done

echo "[3/3] done"
ls -l "$OUT"
