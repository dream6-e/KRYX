#!/usr/bin/env bash
# Pull the sample input out of the zip (only if not already present).
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
[ -f "$HERE/sample/test.lua" ] && { echo "sample/test.lua present"; exit 0; }
mkdir -p "$HERE/sample"
unzip -o -j -q "$HERE/../Ironbrew 1.zip" "Ironbrew 1/test.lua" -d "$HERE/sample"
echo "extracted sample/test.lua"
