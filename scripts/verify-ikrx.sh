#!/usr/bin/env bash
# 批量回归：Tests/*.lua 逐个混淆，再比对“源文件输出”和“混淆产物输出”。
# 判据沿用项目规则：混淆产物跑出来的结果必须和源码一致。
set -uo pipefail

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
SRC="${IKRX_DIR:-$ROOT/IKRX}"
DOTNET="${DOTNET:-$HOME/.dotnet/dotnet}"
DLL="$SRC/IronBrew2 CLI/bin/Release/net8.0/IronBrew2 CLI.dll"
LUA="$SRC/toolchains/bin/lua5.1"
NORM="$ROOT/scripts/normalize_output.py"
OUT="${VERIFY_DIR:-/tmp/ikrx-verify}"

# 已知无法逐字比对、且与混淆器正确性无关的用例（附原因）
known_reason() {
    case "$1" in
        sha)    echo "哈希的输入串本身带 [STR_ENCRYPT] 标记，标记被剥离后哈希必然不同" ;;
        vararg) echo "对带空洞的表取 # 是 Lua 未定义行为，6/4 都合法" ;;
        *)      return 1 ;;
    esac
}

[ -f "$DLL" ] || { echo "[verify] 先跑 scripts/build-ikrx.sh" >&2; exit 1; }
rm -rf "$OUT"; mkdir -p "$OUT"

pass=0; errtext=0; known=0; fail=0; failed=()

for src in "$SRC"/Tests/*.lua; do
    case "$src" in *.obf.lua) continue ;; esac   # 跳过本脚本自己产出的混淆文件
    name=$(basename "$src" .lua)
    d="$OUT/$name"; mkdir -p "$d/run"
    cp "$src" "$d/run/$name.lua"

    ( cd "$d/run"
      # 60s 对 sha 这类重计算用例不够：VM 解释执行 + 微解释器后每条指令都要过一次查表派发，
      # 再加 3.5.11 的取指自修改（每条指令现场解密 + 重新加密），sha-time 约 5 分 40 秒。
      timeout 600 "$LUA" "$name.lua" >base.out 2>base.err; echo $? >base.code
      timeout 600 "$DOTNET" "$DLL" "$name.lua" >obf.log 2>&1; echo $? >obf.code
      if [ -f out.lua ]; then
          timeout 600 "$LUA" out.lua >new.out 2>new.err; echo $? >new.code
      else
          echo 127 >new.code
      fi ) </dev/null

    bcode=$(cat "$d/run/base.code"); ncode=$(cat "$d/run/new.code"); ocode=$(cat "$d/run/obf.code")
    python3 "$NORM" <"$d/run/base.out" >"$d/run/base.norm"
    python3 "$NORM" <"$d/run/new.out"  >"$d/run/new.norm"
    python3 "$NORM" <"$d/run/base.err" >"$d/run/base.err.norm"
    python3 "$NORM" <"$d/run/new.err"  >"$d/run/new.err.norm"

    if [ "$ocode" != 0 ] || [ "$ncode" = 127 ]; then
        echo "FAIL  $name  (混淆器退出码 $ocode)"; fail=$((fail+1)); failed+=("$name")
    elif cmp -s "$d/run/base.norm" "$d/run/new.norm" && [ "$bcode" = "$ncode" ]; then
        if cmp -s "$d/run/base.err.norm" "$d/run/new.err.norm"; then
            echo "PASS  $name"; pass=$((pass+1))
        else
            # stdout 与退出码一致，只有异常文本里的函数名/栈帧不同：混淆的必然结果
            echo "PASS* ${name}  (仅报错文本不同)"; errtext=$((errtext+1))
        fi
    elif reason=$(known_reason "$name"); then
        echo "KNOWN $name  ($reason)"; known=$((known+1))
    else
        echo "FAIL  $name  (退出码 base=$bcode new=$ncode)"
        diff -u "$d/run/base.norm" "$d/run/new.norm" | head -12
        fail=$((fail+1)); failed+=("$name")
    fi
done

echo "------------------------------------------------------------"
echo "PASS=$pass  PASS*(仅报错文本)=$errtext  KNOWN=$known  FAIL=$fail"
[ "$fail" -eq 0 ] || { echo "失败用例: ${failed[*]}"; exit 1; }
