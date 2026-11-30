#!/usr/bin/env bash
# ============================================================================
#  One command to restore this whole obfuscator project from a clean clone.
#
#      bash ironbrew1-linux/bootstrap.sh                 # build everything
#      bash ironbrew1-linux/bootstrap.sh --verify        # inputs only, no build
#      bash ironbrew1-linux/bootstrap.sh --test          # build + run the suite
#      bash ironbrew1-linux/bootstrap.sh --legacy        # prebuilt DLL, no SDK
#
#  Inputs (all pinned by sha256 in vendor/CHECKSUMS.sha256):
#      Ironbrew 1.zip                       the obfuscator's source tree
#      dotnet-sdk-8.0.428-linux-x64.*.tar.gz  nine parts, concatenated
#      环境.zip                              Luau + Lua 5.1.5, for verification
#      vendor/darklua-wasm-0.1.0.tgz        darklua, via the node shim
#      patches/lua-5.1.1.tar.gz             LuaCompiler-O.so source
#
#  Everything is unpacked under /tmp; the repo stays clean.
# ============================================================================
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
REPO="$(cd "$HERE/.." && pwd)"
SDK="${SDK:-/tmp/sdk}"
WORK="${WORK:-/tmp/ib1-native}"
OUT="$WORK/Ironbrew 1/IronBrew1 CLI/bin/Release/net8.0"

MODE=build
case "${1:-}" in
  --verify) MODE=verify ;;
  --test)   MODE=test ;;
  --legacy) MODE=legacy ;;
  --help|-h) sed -n '2,26p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
  "") ;;
  *) echo "unknown option: $1 (try --help)" >&2; exit 2 ;;
esac

hr() { printf '\n\033[1m== %s ==\033[0m\n' "$*"; }

# ----------------------------------------------------------------- 0. inputs
hr "0. verifying pinned inputs"
bash "$HERE/verify-inputs.sh" || exit 1
[ "$MODE" = verify ] && { echo; echo "inputs OK; nothing built (--verify)"; exit 0; }

# ----------------------------------------------------------------- 1. SDK
if [ "$MODE" = legacy ]; then
  hr "1. legacy mode: using the .NET runtime + prebuilt IronBrew1.dll"
  if [ -n "${DOTNET:-}" ]; then
    echo "   DOTNET=$DOTNET"
  else
    bash "$HERE/fetch-dotnet.sh"
    DOTNET="${IRONBREW1_DOTNET:-/tmp/ironbrew1-dotnet}/dotnet"
  fi
  hr "2. producing products with the prebuilt DLL"
  bash "$HERE/run.sh" "$HERE/sample/test.lua"
  hr "done (legacy)"
  echo "   products: $HERE/out/out.lua  out_comp.lua  out_dyncomp.lua"
  exit 0
fi

hr "1. .NET 8 SDK"
if [ -x "$SDK/dotnet" ] && "$SDK/dotnet" --list-sdks >/dev/null 2>&1; then
  echo "   already unpacked: $("$SDK/dotnet" --list-sdks | head -1)"
else
  echo "   concatenating nine parts -> /tmp/dotnet-sdk.tar.gz"
  cat "$REPO"/dotnet-sdk-8.0.428-linux-x64.*.tar.gz > /tmp/dotnet-sdk.tar.gz
  echo "   unpacking -> $SDK"
  mkdir -p "$SDK"
  tar -xzf /tmp/dotnet-sdk.tar.gz -C "$SDK"
  chmod +x "$SDK/dotnet"
  echo "   $("$SDK/dotnet" --list-sdks | head -1)"
fi

# ----------------------------------------------------------------- 2-3. build
hr "2. building IronBrew1 from source with the ＫＹＸ watermark compiled in"
SDK="$SDK" WORK="$WORK" bash "$HERE/build-native.sh"

# ----------------------------------------------------------------- 4. LuaCompiler-O
hr "3. LuaCompiler-O.so"
if [ -f "$HERE/out/LuaCompiler-O.so" ]; then
  echo "   present: $HERE/out/LuaCompiler-O.so"
else
  DOTNET="$SDK/dotnet" bash "$HERE/build.sh"
fi
cp "$HERE/out/LuaCompiler-O.so" "$OUT/"
ln -sf LuaCompiler-O.so "$OUT/libLuaCompiler-O.so"

# ----------------------------------------------------------------- 5. toolchain
hr "4. Luau / Lua 5.1.5 toolchain"
TC=/tmp/envx
if [ -x "$TC/#U73af#U5883/toolchains/bin/lua5.1" ]; then
  echo "   already unpacked: $TC"
else
  rm -rf "$TC"; mkdir -p "$TC"
  unzip -q -o "$REPO/环境.zip" -d "$TC"
  chmod +x "$TC"/*/toolchains/bin/* 2>/dev/null || true
  echo "   unpacked -> $TC"
fi
LUA="$TC/#U73af#U5883/toolchains/bin/lua5.1"
LUAU="$TC/#U73af#U5883/toolchains/bin/luau"

hr "5. smoke test"
SMOKE=$(mktemp /tmp/ib1-smoke-XXXX.lua)
printf 'local s=0 for i=1,20 do s=s+i end print("bootstrap", s)\n' > "$SMOKE"
( cd "$OUT" && "$SDK/dotnet" "IronBrew1 CLI.dll" "$SMOKE" >/dev/null )
got=$("$LUA" "$OUT/out.lua" 2>/dev/null | head -1)
if [ "$got" != "bootstrap	210" ]; then
  echo "   smoke test FAILED: expected 'bootstrap 210', got '$got'" >&2
  exit 1
fi
echo "   obfuscate + run: $got"

if grep -q 'ＫＹＸ' "$OUT/out.lua"; then
  echo "   watermark present in the product"
else
  echo "   watermark MISSING from the product" >&2
  exit 1
fi

sed 's/ＫＹＸ/ＫＹＺ/' "$OUT/out.lua" > /tmp/ib1-tampered.lua
set +e; "$LUAU" /tmp/ib1-tampered.lua >/dev/null 2>&1; rc=$?; set -e
if [ "$rc" -eq 137 ]; then
  echo "   tampered product dies on the bomb (exit 137), as designed"
else
  echo "   tampered product did NOT trip the bomb (exit $rc)" >&2
  exit 1
fi
rm -f "$SMOKE" /tmp/ib1-tampered.lua

# ----------------------------------------------------------------- 6. suite
if [ "$MODE" = test ]; then
  hr "6. full test suite"
  bash "$HERE/selftest.sh"
fi

hr "ready"
cat <<EOF
   obfuscator : $OUT
   usage      : cd '$OUT' && '$SDK/dotnet' 'IronBrew1 CLI.dll' yourscript.lua

   next time  : bash ironbrew1-linux/bootstrap.sh          (rebuilds, ~40 s warm)
                bash ironbrew1-linux/bootstrap.sh --test   (rebuilds + tests)
EOF
