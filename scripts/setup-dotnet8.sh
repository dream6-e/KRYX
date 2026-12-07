#!/usr/bin/env bash
# 从仓库内分卷的 dotnet-sdk-8.0.428-linux-x64.*.tar.gz 复原 .NET 8 SDK。
# 用法: bash scripts/setup-dotnet8.sh [安装目录]   (默认 $HOME/.dotnet)
set -euo pipefail

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
PREFIX="${1:-${DOTNET_ROOT:-$HOME/.dotnet}}"

if ! compgen -G "$ROOT/dotnet-sdk-8.0.428-linux-x64.*.tar.gz" >/dev/null; then
    echo "[setup] 找不到 SDK 分卷: $ROOT/dotnet-sdk-8.0.428-linux-x64.*.tar.gz" >&2
    exit 1
fi

if [ -x "$PREFIX/dotnet" ] && "$PREFIX/dotnet" --list-sdks 2>/dev/null | grep -q '^8\.0\.428 '; then
    echo "[setup] $PREFIX 已有 SDK 8.0.428，跳过解包"
else
    mkdir -p "$PREFIX"
    TMP=$(mktemp)
    trap 'rm -f "$TMP"' EXIT
    echo "[setup] 拼接 9 个分卷 -> $TMP"
    # 分卷按 .1 .2 ... .9 顺序拼接，逐个用 cat 保证顺序稳定
    cat "$ROOT"/dotnet-sdk-8.0.428-linux-x64.{1,2,3,4,5,6,7,8,9}.tar.gz > "$TMP"
    echo "[setup] 校验 gzip 完整性"
    gzip -t "$TMP"
    echo "[setup] 解包到 $PREFIX"
    tar -xzf "$TMP" -C "$PREFIX"
fi

export DOTNET_ROOT="$PREFIX"
export PATH="$PREFIX:$PATH"
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1
"$PREFIX/dotnet" --info
echo "[setup] OK: $(command -v dotnet) -> $("$PREFIX/dotnet" --version)"
