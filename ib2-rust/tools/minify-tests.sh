#!/bin/bash
# Differential test for `ib2 minify`: run every Lua file in a directory, minify
# it, run the minified file, and compare what both printed.
#
#   tools/minify-tests.sh <dir> [--keep]
#
# Normalised away: object addresses, timings, and the file/line prefix of an
# error message (a one-line program cannot keep the original line numbers).
set -u
DIR=${1:?usage: minify-tests.sh <dir>}
IB2=${IB2:-$(dirname "$0")/../target/release/ib2}
KEEP=${2:-}

norm() {
  sed -E "s#0x[0-9a-f]+#0xADDR#g; s#[A-Za-z0-9_./-]*\.lua:?[0-9]*: ?##g; s/[0-9]+\.[0-9]+s//g; s/(CPU seconds[^:]*:)[[:space:]]*[0-9.]+/\1<N>/g"
}

pass=0; fail=0; failed=""
skip=0
for t in "$DIR"/*.lua; do
  n=$(basename "$t")
  (cd "$DIR" && timeout 20 lua "$n" > /tmp/minify-test-$$.ref 2>&1)
  rc=$?
  # a program that does not finish cannot be compared: no output is not
  # evidence either way
  if [ $rc -eq 124 ]; then skip=$((skip+1)); rm -f /tmp/minify-test-$$.ref; continue; fi
  ref=$(norm < /tmp/minify-test-$$.ref)
  out=/tmp/minify-test-$$-$n
  if ! "$IB2" minify "$t" "$out" 2>/tmp/minify-test-$$.err; then
    fail=$((fail+1)); failed="$failed $n(gen)"; continue
  fi
  got=$(cd /tmp && timeout 20 lua "$out" 2>&1 | norm)
  if [ "$ref" == "$got" ]; then
    pass=$((pass+1))
  else
    fail=$((fail+1)); failed="$failed $n"
  fi
  [ -n "$KEEP" ] || rm -f "$out"
done
echo "minify: PASS=$pass FAIL=$fail SKIP=$skip${failed:+:$failed}"
[ "$fail" -eq 0 ]
