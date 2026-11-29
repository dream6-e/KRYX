#!/usr/bin/env bash
# pull the sample input out of the zip once
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
mkdir -p "$HERE/sample"
[ -f "$HERE/sample/test.lua" ] || \
  unzip -o -j -q "$HERE/../Ironbrew 1.zip" "Ironbrew 1/test.lua" -d "$HERE/sample"
