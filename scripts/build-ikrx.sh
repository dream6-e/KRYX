#!/usr/bin/env bash
# 解包 IKRX.zip -> 迁移到 net8.0 -> dotnet build -c Release
set -euo pipefail

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
SRC="${IKRX_DIR:-$ROOT/IKRX}"
DOTNET="${DOTNET:-$HOME/.dotnet/dotnet}"

export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1

if [ ! -x "$DOTNET" ]; then
    echo "[build] 找不到 .NET 8 SDK: $DOTNET ；先运行 bash scripts/setup-dotnet8.sh" >&2
    exit 1
fi

if [ ! -d "$SRC/IronBrew2" ]; then
    echo "[build] 解包 IKRX.zip -> $ROOT"
    unzip -q -o "$ROOT/IKRX.zip" -d "$ROOT"
fi

chmod +x "$SRC"/toolchains/bin/*
python3 "$ROOT/scripts/patch_ikrx_net8.py" "$SRC"
bash "$ROOT/scripts/ensure-lua-tools.sh"

"$DOTNET" build "$SRC/IronBrew2 CLI/IronBrew2 CLI.csproj" -c Release
echo "[build] 产物: $SRC/IronBrew2 CLI/bin/Release/net8.0/IronBrew2 CLI.dll"
