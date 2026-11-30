#!/usr/bin/env bash
# Verify every pinned input this project depends on, before anything is built.
#
#   bash ironbrew1-linux/verify-inputs.sh
#
# Exits non-zero on the first mismatch.  Read-only: nothing is written.
set -uo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
REPO="$(cd "$HERE/.." && pwd)"
cd "$HERE" || exit 1

fail=0
ok()   { printf '  \033[32mOK\033[0m   %-46s %s\n' "$1" "$2"; }
bad()  { printf '  \033[31mFAIL\033[0m %-46s %s\n' "$1" "$2"; fail=$((fail+1)); }
note() { printf '  \033[33mSKIP\033[0m %-46s %s\n' "$1" "$2"; }

check_file() {          # $1=path $2=expected sha256
  local path="$1" want="$2"
  if [ ! -f "$path" ]; then bad "$path" "missing"; return; fi
  local got
  got=$(sha256sum "$path" | cut -d' ' -f1)
  if [ "$got" = "$want" ]; then ok "$path" "${got:0:16}…"
  else bad "$path" "want ${want:0:16}… got ${got:0:16}…"; fi
}

echo "== pinned inputs =="
check_file "$HERE/vendor/darklua-wasm-0.1.0.tgz"  5cc7383e65bbce83ebb1dee53d290659c884443b735a38e3eb1326c789fd88b8
check_file "$HERE/patches/lua-5.1.1.tar.gz"       df4fedfa18332e21784b8ef197be49296a90ac17d6187cdb8fb3588c28e227ef
check_file "$REPO/Ironbrew 1.zip"                 ad45fe0df9ff13dd4bfd36b2428b73f1be64e5ce25a005d8c1f9e6b6f3fd602d
check_file "$REPO/环境.zip"                        3be8e92117a53de2484f4ad469df9c4cefe7f55867297f37d8f0f277c966084c

echo
echo "== .NET 8 SDK (nine parts, concatenated) =="
parts=( "$REPO"/dotnet-sdk-8.0.428-linux-x64.*.tar.gz )
if [ ${#parts[@]} -ne 9 ]; then
  bad "dotnet-sdk-8.0.428-linux-x64.*.tar.gz" "expected 9 parts, found ${#parts[@]}"
else
  got=$(cat "${parts[@]}" | sha256sum | cut -d' ' -f1)
  want=6f8b64ef9644b11bcab6748ebfec088d2ae4868df26204bb2354c3ada0f09cbe
  if [ "$got" = "$want" ]; then ok "sdk (9 parts combined)" "${got:0:16}…"
  else bad "sdk (9 parts combined)" "want ${want:0:16}… got ${got:0:16}…"; fi
fi

echo
echo "== built artifacts (optional) =="
if [ -f "$HERE/out/LuaCompiler-O.so" ]; then
  check_file "$HERE/out/LuaCompiler-O.so" ea7e00ec8f084e1a987007a46c069c3860bae53996dc1727b5d33494cda3af98
else
  note "out/LuaCompiler-O.so" "not built yet (build.sh or build-native.sh will make it)"
fi

echo
if [ "$fail" -eq 0 ]; then
  echo "all pinned inputs verified."
  exit 0
else
  echo "$fail input(s) failed verification — refusing to build from them."
  exit 1
fi
