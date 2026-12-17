#!/usr/bin/env bash
# End-to-end check: build the obfuscator, obfuscate every fixture with every
# preset for both targets, then run the output on the matching reference
# runtime and compare it with the un-obfuscated output.
#
#   Prometheus-Rust/scripts/verify.sh            # build + verify
#   Prometheus-Rust/scripts/verify.sh --no-build # verify an existing binary
set -uo pipefail

HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
PROJ=$(cd "$HERE/.." && pwd)
# shellcheck source=/dev/null
source "$HERE/env.sh"

BIN="$PROJ/src/target/release/leakD-rs"
PRESETS=${PRESETS:-"Minify Weak Cff Vmify Medium Strong"}
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT

fail=0
pass=0

if [ "${1:-}" != "--no-build" ]; then
    echo "== cargo build --release (offline) =="
    ( cd "$PROJ/src" && cargo build --release --offline ) || exit 1
fi

[ -x "$BIN" ] || { echo "missing binary: $BIN" >&2; exit 1; }

printf '\n%-16s %-8s %-9s %-5s %s\n' fixture preset target result detail
printf '%s\n' "---------------------------------------------------------------"

for fixture in "$PROJ"/tests/fixtures/*.lua; do
    name=$(basename "$fixture" .lua)
    expected=$(lua5.1 "$fixture" 2>&1)
    if [ -z "$expected" ]; then
        printf '%-16s %-8s %-9s %-5s %s\n' "$name" - - FAIL "fixture produced no output"
        fail=$((fail + 1))
    fi

    for preset in $PRESETS; do
        for target in Lua51 LuaU; do
            out="$WORK/$name.$preset.$target.lua"
            if ! "$BIN" --preset "$preset" --seed 42 --nocolors "--$target" \
                    --out "$out" "$fixture" >"$WORK/log.txt" 2>&1; then
                printf '%-16s %-8s %-9s %-5s %s\n' "$name" "$preset" "$target" FAIL "obfuscation error (see below)"
                sed 's/^/    /' "$WORK/log.txt" | tail -5
                fail=$((fail + 1))
                continue
            fi

            if [ "$target" = "Lua51" ]; then
                run=(lua5.1 "$out")
            else
                run=(luau "$out")
            fi

            actual=$("${run[@]}" 2>&1)
            if [ "$actual" = "$expected" ]; then
                printf '%-16s %-8s %-9s %-5s %s\n' "$name" "$preset" "$target" ok \
                    "$(wc -c <"$out") bytes"
                pass=$((pass + 1))
            else
                printf '%-16s %-8s %-9s %-5s %s\n' "$name" "$preset" "$target" FAIL "output mismatch"
                diff <(printf '%s\n' "$expected") <(printf '%s\n' "$actual") | head -10 | sed 's/^/    /'
                fail=$((fail + 1))
            fi
        done
    done
done

printf '%s\n' "---------------------------------------------------------------"
printf 'passed=%d failed=%d\n' "$pass" "$fail"
[ "$fail" -eq 0 ]
