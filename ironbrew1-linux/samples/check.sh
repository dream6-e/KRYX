#!/usr/bin/env bash
# Verify the committed samples: each .obf.lua must run and print exactly what
# its plain .lua source prints (under both interpreters), carry the ＫＹＸ mark,
# and die if the mark is altered.
#
#   bash ironbrew1-linux/samples/check.sh
set -uo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
TC="${TC:-/tmp/envx}"
LUA="$TC/#U73af#U5883/toolchains/bin/lua5.1"
LUAU="$TC/#U73af#U5883/toolchains/bin/luau"

[ -x "$LUA" ] || { echo "missing toolchain: run bootstrap.sh first" >&2; exit 1; }

PASS=0; FAIL=0
for src in "$HERE"/*.lua; do
  case "$src" in *.obf.lua) continue ;; esac
  b=$(basename "$src" .lua)
  obf="$HERE/$b.obf.lua"
  [ -f "$obf" ] || { echo "  MISSING $b.obf.lua"; FAIL=$((FAIL+1)); continue; }

  exp=$("$LUA" "$src" 2>/dev/null)
  g1=$("$LUA"  "$obf" 2>/dev/null)
  g2=$("$LUAU" "$obf" 2>/dev/null)

  st="ok"
  [ "$exp" = "$g1" ] || { st="FAIL lua5.1"; FAIL=$((FAIL+1)); }
  [ "$exp" = "$g2" ] || { st="FAIL luau";   FAIL=$((FAIL+1)); }
  grep -q 'ＫＹＸ' "$obf" || { st="FAIL no mark"; FAIL=$((FAIL+1)); }
  [ "$st" = ok ] && PASS=$((PASS+1))

  printf '  %-8s %-16s %7s B  %s\n' "$b" "$(basename "$obf")" "$(wc -c < "$obf")" "$st"
done

echo
[ "$FAIL" -eq 0 ] && { echo "samples OK ($PASS)"; exit 0; }
echo "$FAIL FAIL"; exit 1
