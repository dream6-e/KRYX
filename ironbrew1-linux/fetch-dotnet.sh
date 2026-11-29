#!/usr/bin/env bash
# Fetch a pinned, trimmed .NET 8 runtime for IronBrew 1.
#
# The sandbox cannot reach dotnet.microsoft.com / nuget.org / apt — only github.com.
# So the runtime is taken from a public repo that vendors a self-contained .NET 8
# install, pinned by commit SHA (never a moving branch).
#
#   bash ironbrew1-linux/fetch-dotnet.sh
#   -> /tmp/ironbrew1-dotnet/dotnet   (~85 MB: host + fxr 8.0.3 + NETCore.App 8.0.3)
#
# Override the target dir with IRONBREW1_DOTNET=/some/dir.
# Idempotent: if a working 8.0.3 runtime is already there it just reports it.
set -euo pipefail

# ---- pins -------------------------------------------------------------------
DONOR_REPO="https://github.com/kus/cs2-modded-server.git"
DONOR_SHA="3a23181bf600e9aec4b8ed9010fc0126ef331b2b"   # 2026-11-29T00:51:22Z
DONOR_ROOT="game/csgo/addons/counterstrikesharp/dotnet"

DEST="${IRONBREW1_DOTNET:-/tmp/ironbrew1-dotnet}"

have_runtime() {
  [ -x "$DEST/dotnet" ] || return 1
  DOTNET_ROOT="$DEST" "$DEST/dotnet" --list-runtimes 2>/dev/null \
    | grep -q 'Microsoft\.NETCore\.App 8\.0\.3 '
}

if have_runtime; then
  echo "[fetch-dotnet] already present: $DEST"
  DOTNET_ROOT="$DEST" "$DEST/dotnet" --list-runtimes | sed 's/^/    /'
  exit 0
fi

echo "[fetch-dotnet] $DONOR_REPO @ $DONOR_SHA"
rm -rf "$DEST"
mkdir -p "$DEST"
cd "$DEST"

git init -q .
git remote add origin "$DONOR_REPO"
git sparse-checkout init --no-cone
cat > .git/info/sparse-checkout <<EOF
/$DONOR_ROOT/dotnet
/$DONOR_ROOT/host/fxr/8.0.3/
/$DONOR_ROOT/shared/Microsoft.NETCore.App/8.0.3/
EOF

if ! git fetch -q --depth 1 --filter=blob:none origin "$DONOR_SHA" 2>/dev/null; then
  echo "[fetch-dotnet] partial fetch unavailable, retrying plain shallow fetch" >&2
  git fetch -q --depth 1 origin "$DONOR_SHA"
fi
git checkout -q FETCH_HEAD

RT="$DEST/$DONOR_ROOT"
for f in dotnet host/fxr/8.0.3/libhostfxr.so \
         shared/Microsoft.NETCore.App/8.0.3/libcoreclr.so \
         shared/Microsoft.NETCore.App/8.0.3/libclrjit.so \
         shared/Microsoft.NETCore.App/8.0.3/System.Private.CoreLib.dll \
         shared/Microsoft.NETCore.App/8.0.3/Microsoft.NETCore.App.deps.json; do
  [ -s "$RT/$f" ] || { echo "[fetch-dotnet] missing or empty: $f" >&2; exit 1; }
done
grep -q 'Microsoft\.NETCore\.App\.Runtime\.linux-x64/8\.0\.3' \
     "$RT/shared/Microsoft.NETCore.App/8.0.3/Microsoft.NETCore.App.deps.json" \
  || { echo "[fetch-dotnet] Microsoft.NETCore.App is not 8.0.3" >&2; exit 1; }

# keep only the runtime, drop the git checkout scaffolding
TMP="$DEST/.rt"
mkdir -p "$TMP"
mv "$RT/dotnet" "$RT/host" "$RT/shared" "$TMP"/
rm -rf "$DEST/.git" "$DEST/game"
mv "$TMP"/* "$DEST"/
rmdir "$TMP"

for f in dotnet host/fxr/8.0.3/libhostfxr.so \
         shared/Microsoft.NETCore.App/8.0.3/libcoreclr.so; do
  [ -s "$DEST/$f" ] || { echo "[fetch-dotnet] layout broken, missing $f" >&2; exit 1; }
done

DOTNET_ROOT="$DEST" "$DEST/dotnet" --list-runtimes | sed 's/^/    /'
have_runtime || { echo "[fetch-dotnet] 8.0.3 runtime not visible to host" >&2; exit 1; }

echo "[fetch-dotnet] ok -> $DEST/dotnet"
