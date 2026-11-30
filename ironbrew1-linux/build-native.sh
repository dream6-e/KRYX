#!/usr/bin/env bash
# Rebuild IronBrew1 from the C# sources in src/IronBrew1, with the ＫＹＸ
# watermark compiled in.
#
#   SDK=/tmp/sdk bash ironbrew1-linux/build-native.sh
#
# src/IronBrew1 is the working tree.  Edit it directly -- no patch files, no
# re-applying after an upstream refresh.  To rebase on a fresh copy of the
# upstream sources, see src/REFRESH.md.
#
# Requires:
#   - the .NET 8 SDK (dotnet-sdk-8.0.428-*.tar.gz split across the repo root;
#     build-native.sh concatenates and unpacks it into /tmp/sdk on demand)
#   - Ironbrew 1.zip in the repo root, only for the prebuilt dependency DLLs
#
# Why the dependency DLLs are borrowed from the zip:
#   the projects reference Loretta.CodeAnalysis.* / SimpleBase / Tsu from NuGet,
#   and nuget.org is unreachable from this sandbox.  The zip's own
#   bin/Release/net8.0 already contains those exact versions, so they are used
#   as <Reference> HintPaths instead.  System.Text.Encoding.CodePages is dropped
#   entirely: no source file references it, and on .NET 8 the provider ships in
#   the shared framework.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
REPO="$(cd "$HERE/.." && pwd)"
SDK="${SDK:-/tmp/sdk}"
WORK="${WORK:-/tmp/ib1-native}"

# ---------------------------------------------------------------- 1. SDK
if [ ! -x "$SDK/dotnet" ]; then
  echo "== 1. unpacking the split .NET SDK =="
  mkdir -p "$SDK"
  parts=( "$REPO"/dotnet-sdk-8.0.428-linux-x64.*.tar.gz )
  if [ ${#parts[@]} -eq 0 ] || [ ! -f "${parts[0]}" ]; then
    echo "   missing dotnet-sdk-8.0.428-linux-x64.*.tar.gz in $REPO" >&2
    exit 1
  fi
  cat "${parts[@]}" > /tmp/dotnet-sdk.tar.gz
  tar -xzf /tmp/dotnet-sdk.tar.gz -C "$SDK" --strip-components=0
  chmod +x "$SDK/dotnet"
fi
echo "== SDK: $("$SDK/dotnet" --list-sdks | head -1)"

# ---------------------------------------------------------------- 2. source
# The C# sources live in the repo at src/IronBrew1 and are edited in place.
# Older revisions rebuilt from Ironbrew 1.zip and then applied patches/kyx/*.patch;
# that made every tweak a patch-maintenance chore, so the patched tree is now
# simply the checked-in tree.  $WORK still holds the build scratch space.
echo "== 2. using the checked-in sources in src/IronBrew1 =="
rm -rf "$WORK"
mkdir -p "$WORK"
SRC="$WORK/Ironbrew 1"
mkdir -p "$SRC"
cp -a "$HERE/src/IronBrew1" "$SRC/IronBrew1"
cp -a "$HERE/src/IronBrew1.sln" "$SRC/" 2>/dev/null || true
cp -a "$HERE/src/IronBrew1 CLI" "$SRC/" 2>/dev/null || true
[ -f "$SRC/IronBrew1/IronBrew1.csproj" ] \
  || { echo "   missing src/IronBrew1/IronBrew1.csproj" >&2; exit 1; }
echo "   $(find "$SRC" -name '*.cs' | wc -l) C# files"

# ---------------------------------------------------------------- 4. deps
echo "== 3. wiring the dependency DLLs from the zip's prebuilt output =="
# nuget.org is unreachable here, so the five third-party DLLs come from the
# zip's own bin/Release/net8.0, which already has the exact versions.
PRE="$WORK/prebuilt"
if [ ! -d "$PRE" ]; then
  mkdir -p "$PRE"
  ( cd "$PRE" && unzip -q -o "$REPO/Ironbrew 1.zip" \
      "Ironbrew 1/IronBrew1 CLI/bin/Release/net8.0/*" )
  PRE="$PRE/Ironbrew 1/IronBrew1 CLI/bin/Release/net8.0"
fi
mkdir -p "$SRC/libs"
for d in Loretta.CodeAnalysis Loretta.CodeAnalysis.Lua \
         Loretta.CodeAnalysis.Lua.Experimental SimpleBase Tsu; do
  cp "$PRE/$d.dll" "$SRC/libs/"
done
for proj in "$SRC/IronBrew1/IronBrew1.csproj" "$SRC/IronBrew1 CLI/IronBrew1 CLI.csproj"; do
  [ -f "$proj" ] || continue
  python3 - "$proj" <<'PY'
import io, re, sys
p = sys.argv[1]
s = io.open(p, encoding='utf-8-sig').read()
refs = "".join(
    '    <Reference Include="%s">\n      <HintPath>%s</HintPath>\n    </Reference>\n'
    % (n, r"..\libs\%s.dll" % n)
    for n in ("Loretta.CodeAnalysis", "Loretta.CodeAnalysis.Lua",
              "Loretta.CodeAnalysis.Lua.Experimental", "SimpleBase", "Tsu"))
block = "<ItemGroup>\n%s</ItemGroup>" % refs
# drop every PackageReference ItemGroup, then insert the Reference ItemGroup
s = re.sub(r"<ItemGroup>\s*(?:<PackageReference[^>]*/>\s*)+</ItemGroup>", "", s)
s = re.sub(r"<PropertyGroup>", "<PropertyGroup>\n        <Nullable>disable</Nullable>", s, count=1)
s = re.sub(r"(\n</Project>\s*)$", lambda m: "\n" + block + m.group(1), s)
io.open(p, "w", encoding="utf-8").write(s)
PY
done

# ---------------------------------------------------------------- 5. build
echo "== 4. dotnet build =="
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
"$SDK/dotnet" build "$SRC/IronBrew1.sln" -c Release -v minimal

OUT="$SRC/IronBrew1 CLI/bin/Release/net8.0"

# ---------------------------------------------------------------- 6. runtime bits
echo "== 5. staging darklua + LuaCompiler-O =="
mkdir -p "$OUT/node_modules"
cp "$HERE/darklua.js" "$OUT/darklua"; chmod +x "$OUT/darklua"
tar xzf "$HERE/vendor/darklua-wasm-0.1.0.tgz" -C "$OUT/node_modules"
rm -rf "$OUT/node_modules/darklua-wasm"
mv "$OUT/node_modules/package" "$OUT/node_modules/darklua-wasm"
# LuaCompiler-O.so: reuse the one build.sh produces, or build it now.
if [ ! -f "$HERE/out/LuaCompiler-O.so" ]; then
  echo "   building LuaCompiler-O.so first"
  DOTNET="$SDK/dotnet" bash "$HERE/build.sh" >/dev/null
fi
cp "$HERE/out/LuaCompiler-O.so" "$OUT/"
ln -sf LuaCompiler-O.so "$OUT/libLuaCompiler-O.so"

echo
echo "== done =="
echo "   obfuscator: $OUT"
echo "   run:        cd '$OUT' && $SDK/dotnet 'IronBrew1 CLI.dll' yourscript.lua"
