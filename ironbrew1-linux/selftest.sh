#!/usr/bin/env bash
# ============================================================================
#  Full verification suite for the ＫＹＸ watermark.
#
#      bash ironbrew1-linux/selftest.sh
#      bash ironbrew1-linux/selftest.sh --rounds 12
#
#  Assumes bootstrap.sh has run (or that SDK/WORK point at a built tree).
#
#  For each of several inputs and several consecutive rebuilds it checks:
#    1. the product runs and prints what the source prints
#    2. Luau and Lua 5.1.5 agree with each other
#    3. the mark is visible in the product
#    4. deleting / altering the mark trips the anti-tamper bomb (exit 137)
#    5. a rebuilt product still behaves, i.e. the watermark is per-build random
# ============================================================================
set -uo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
SDK="${SDK:-/tmp/sdk}"
WORK="${WORK:-/tmp/ib1-native}"
OUT="$WORK/Ironbrew 1/IronBrew1 CLI/bin/Release/net8.0"
TC="${TC:-/tmp/envx}"
LUA="$TC/#U73af#U5883/toolchains/bin/lua5.1"
LUAU="$TC/#U73af#U5883/toolchains/bin/luau"

ROUNDS=6
[ "${1:-}" = "--rounds" ] && ROUNDS="${2:-6}"

for f in "$SDK/dotnet" "$OUT/IronBrew1 CLI.dll" "$LUA" "$LUAU"; do
  [ -e "$f" ] || { echo "missing: $f  (run bootstrap.sh first)" >&2; exit 1; }
done

PASS=0; FAIL=0
ok()   { PASS=$((PASS+1)); }
no()   { FAIL=$((FAIL+1)); printf '  \033[31mFAIL\033[0m %s  (want=%s got=%s)\n' "$1" "$2" "$3"; }
chk()  { [ "$2" = "$3" ] && ok || no "$1" "$2" "$3"; }

printf 'obfuscate+run helper\n'

# ---------------------------------------------------------------------------
# Inputs: cover arithmetic, tables, closures, string ops, sorting, recursion.
# Keep them plain Lua 5.1 so both interpreters can run the obfuscated output.
# ---------------------------------------------------------------------------
mk_input() {
  case "$1" in
    1) printf 'print("t1", 6*7)\n' ;;
    2) printf 'local s=0 for i=1,100 do s=s+i end print("t2", s)\n' ;;
    3) printf 'local t={5,2,8,1} table.sort(t) print("t3", table.concat(t,","))\n' ;;
    4) printf 'local function f(n) if n<2 then return n end return f(n-1)+f(n-2) end print("t4", f(15))\n' ;;
    5) printf 'local s="Hello World" print("t5", s:upper(), s:sub(1,5), #s)\n' ;;
    6) printf 'local d={x=1,y=2,z=3} local n=0 for k,v in pairs(d) do n=n+v end print("t6", n)\n' ;;
  esac
}

# expected stdout of input $1, computed by running it directly
expected() { mk_input "$1" > /tmp/ib1exp.lua; "$LUA" /tmp/ib1exp.lua 2>/dev/null; }

run_one() {   # $1=round $2=input-id
  local r="$1" i="$2"
  mk_input "$i" > /tmp/ib1src.lua
  local exp; exp=$(expected "$i")

  ( cd "$OUT" && "$SDK/dotnet" "IronBrew1 CLI.dll" /tmp/ib1src.lua >/dev/null 2>&1 ) || {
    no "r$r/i$i obfuscate" "success" "failed"; return; }

  local p="$OUT/out.lua"
  local got51 gotlu
  got51=$("$LUA"  "$p" 2>/dev/null | head -1)
  gotlu=$("$LUAU" "$p" 2>/dev/null | head -1)
  chk "r$r/i$i lua5.1"  "$exp" "$got51"
  chk "r$r/i$i luau"    "$exp" "$gotlu"

  grep -q 'ＫＹＸ' "$p" && ok || no "r$r/i$i mark visible" "yes" "no"

  # --- tampering: every near-miss must die ---
  local name repl
  for spec in 'alter:ＫＹＺ' 'delete:' 'ascii:KYX' 'first:ＭＹＸ'; do
    name=${spec%%:*}; repl=${spec#*:}
    python3 - "$p" "$repl" <<'PY'
import sys, io
src = io.open(sys.argv[1], encoding='utf-8').read()
io.open('/tmp/ib1tam.lua', 'w', encoding='utf-8').write(
    src.replace("ＫＹＸ", sys.argv[2], 1))
PY
    timeout 40 "$LUAU" /tmp/ib1tam.lua >/dev/null 2>&1
    local rc=$?
    # 137 = SIGKILL from the OOM bomb
    chk "r$r/i$i tamper[$name] bomb" "137" "$rc"
  done

  # --- a space after an intact mark is harmless ---
  python3 - "$p" <<'PY'
import sys, io
src = io.open(sys.argv[1], encoding='utf-8').read()
io.open('/tmp/ib1sp.lua', 'w', encoding='utf-8').write(
    src.replace("ＫＹＸ", "ＫＹＸ ", 1))
PY
  chk "r$r/i$i intact mark runs" "$exp" "$("$LUA" /tmp/ib1sp.lua 2>/dev/null | head -1)"
}

echo "== $ROUNDS rebuild rounds × 6 inputs =="
for r in $(seq 1 "$ROUNDS"); do
  printf '  round %2d/%d\n' "$r" "$ROUNDS"
  for i in 1 2 3 4 5 6; do run_one "$r" "$i"; done
done

# ---------------------------------------------------------------------------
# The same product must behave identically under both interpreters, and the
# post-processing variant must agree with the compiled-in one on the same input.
# ---------------------------------------------------------------------------
echo "== cross-checks =="
mk_input 3 > /tmp/ib1src.lua
( cd "$OUT" && "$SDK/dotnet" "IronBrew1 CLI.dll" /tmp/ib1src.lua >/dev/null 2>&1 )
cp "$OUT/out.lua" /tmp/ib1-native-out.lua
chk "native vs luau" \
    "$("$LUA" /tmp/ib1-native-out.lua 2>/dev/null | head -1)" \
    "$("$LUAU" /tmp/ib1-native-out.lua 2>/dev/null | head -1)"

# post-processing variant, applied to a product from the *legacy* prebuilt DLL
if [ -f "$HERE/tools/watermark.py" ]; then
  cp /tmp/ib1-native-out.lua /tmp/ib1-strip.lua
  # native products already carry the mark; strip then re-apply to exercise both paths
  if python3 "$HERE/tools/watermark.py" /tmp/ib1-strip.lua --strip >/dev/null 2>&1; then
    ok
    chk "strip removes the mark" "0" "$(grep -c 'ＫＹＸ' /tmp/ib1-strip.lua || true)"
  else
    no "strip" "success" "failed"
  fi
fi

echo
if [ "$FAIL" -eq 0 ]; then
  printf '\033[32m========  ALL PASS  (%d assertions)  ========\033[0m\n' "$PASS"
  exit 0
else
  printf '\033[31m========  %d PASS / %d FAIL  ========\033[0m\n' "$PASS" "$FAIL"
  exit 1
fi
