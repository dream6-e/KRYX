#!/usr/bin/env bash
# Measure how much slower the obfuscated product is than the plain source.
#
#   bash ironbrew1-linux/bench/run.sh              # W=5, 3 runs each
#   BENCH_N=3 bash ironbrew1-linux/bench/run.sh    # smaller workload
#
# Needs the toolchain (bootstrap.sh) and a built obfuscator, because the product
# is regenerated from bench.lua first -- a stale bench.obf.lua would measure the
# wrong build.
set -uo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
SDK="${SDK:-/tmp/sdk}"
OUT="${OUT:-/tmp/ib1-native/Ironbrew 1/IronBrew1 CLI/bin/Release/net8.0}"
TC="${TC:-/tmp/envx}"
LUA="$TC/#U73af#U5883/toolchains/bin/lua5.1"
LUAU="$TC/#U73af#U5883/toolchains/bin/luau"

W="${BENCH_N:-5}"
RUNS="${RUNS:-3}"

[ -x "$LUA" ] || { echo "missing toolchain: run bootstrap.sh first" >&2; exit 1; }

# regenerate the product so the numbers describe the current build
if [ -f "$OUT/IronBrew1 CLI.dll" ]; then
  ( cd "$OUT" && "$SDK/dotnet" "IronBrew1 CLI.dll" "$HERE/bench.lua" >/dev/null 2>&1 ) \
    && cp "$OUT/out.lua" "$HERE/bench.obf.lua" \
    && echo "regenerated bench.obf.lua ($(wc -c < "$HERE/bench.obf.lua") bytes)"
else
  echo "no obfuscator at $OUT -- measuring the committed product"
fi

now_ms() { date +%s%N; }

# median of N runs, in whole milliseconds
bench() {   # $1 = interpreter, $2 = file
  local times=()
  for _ in $(seq 1 "$RUNS"); do
    local t0; t0=$(now_ms)
    BENCH_N="$W" "$1" "$2" >/dev/null 2>&1
    local t1; t1=$(now_ms)
    times+=($(( (t1 - t0) / 1000000 )))
  done
  printf '%s\n' "${times[@]}" | sort -n | awk '{a[NR]=$1} END {print a[int((NR+1)/2)]}'
}

printf '\nworkload W=%s, %s runs, median ms\n\n' "$W" "$RUNS"
printf '%-12s %-10s %10s %10s %8s\n' "interpreter" "script" "plain" "obfuscated" "slowdown"
printf '%-12s %-10s %10s %10s %8s\n' "------------" "----------" "----------" "----------" "--------"

for interp_name in "lua5.1:$LUA" "luau:$LUAU"; do
  name=${interp_name%%:*}
  bin=${interp_name#*:}
  [ -x "$bin" ] || continue

  p=$(bench "$bin" "$HERE/bench.lua")
  o=$(bench "$bin" "$HERE/bench.obf.lua")
  [ "$p" -gt 0 ] 2>/dev/null || p=1
  printf '%-12s %-10s %10s %10s %7sx\n' "$name" "bench" "$p" "$o" \
      "$(awk -v a="$o" -v b="$p" 'BEGIN{printf "%.0f", a/b}')"
done

# sanity: both must print the same checksum
echo
cs_plain=$("$LUA" "$HERE/bench.lua" 2>/dev/null)
cs_obf=$("$LUA" "$HERE/bench.obf.lua" 2>/dev/null)
if [ "$cs_plain" = "$cs_obf" ]; then
  echo "checksums agree: $cs_plain"
else
  echo "CHECKSUM MISMATCH: plain='$cs_plain' obf='$cs_obf'" >&2
  exit 1
fi
