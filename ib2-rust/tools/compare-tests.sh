#!/bin/bash
# Compare the plain Lua program against the obfuscated one for every file in a
# directory of Lua 5.1 sources.
#
#   tools/compare-tests.sh <tests-dir> [seed]
#
# Timings, error-location prefixes and table addresses are normalised away:
# the point of this script is semantic parity, not identical stderr text.
# Exits non-zero if any case differs. Cases known to be invalid oracles
# (`self`, `escapestr`, `strencrypt`, `metatable`, `misc`, `spawn`) are skipped.
set -u
DIR=${1:?usage: compare-tests.sh <tests-dir> [seed]}
SEED=${2:-7}
IB2=${IB2:-$(dirname "$0")/../target/release/ib2}
SKIP=" self escapestr strencrypt metatable misc spawn "

norm() {
  sed -E "s#[A-Za-z0-9_./-]*\.lua:?[0-9]*: ?##g; s/[0-9]+\.[0-9]+s//g; s/0x[0-9a-f]+//g"
}

pass=0; fail=0; failed=""
for t in "$DIR"/*.lua; do
  n=$(basename "$t" .lua)
  case "$SKIP" in *" $n "*) continue;; esac
  ref=$(cd "$DIR" && timeout 60 lua "$n.lua" 2>&1 | norm)
  out=$(mktemp /tmp/ib2-XXXXXX.lua)
  "$IB2" obfuscate "$t" "$out" --seed "$SEED" >/dev/null 2>&1 || { fail=$((fail+1)); failed="$failed $n(gen)"; continue; }
  got=$(cd "$DIR" && timeout 60 lua "$out" 2>&1 | norm)
  rm -f "$out"
  if [ "$ref" == "$got" ]; then pass=$((pass+1)); else fail=$((fail+1)); failed="$failed $n"; fi
done
echo "PASS=$pass FAIL=$fail"
[ -n "$failed" ] && echo "failed:$failed"
[ "$fail" -eq 0 ]
