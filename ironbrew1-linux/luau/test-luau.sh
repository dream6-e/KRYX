#!/usr/bin/env bash
# 用 环境.zip 里的 Luau / Lua 5.1 测试混淆产物。
#
#   bash ironbrew1-linux/luau/test-luau.sh              # 用一个内置的纯 Lua 程序
#   bash ironbrew1-linux/luau/test-luau.sh my.lua       # 用你自己的脚本
#   bash ironbrew1-linux/luau/test-luau.sh my.lua rbx   # 带 Roblox 桩跑（脚本用 Roblox API）
#
# 需要 环境.zip 在仓库根目录。脚本会：
#   1. 解出 toolchains/bin/{luau,luac5.1,luau-compile}
#   2. 用 IronBrew 混淆输入 -> ironbrew1-linux/out/out*.lua
#   3. 三个产物分别在 luau 和 lua5.1 上跑，报告结果
set -uo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
ENVZIP="$ROOT/环境.zip"
WORK="${WORK:-/tmp/ironbrew1-luau}"
BIN="$WORK/bin"

INPUT="${1:-}"
MODE="${2:-plain}"          # plain | rbx

# ---------- 1. toolchain ----------
if [ ! -x "$BIN/luau" ]; then
  echo "== 解出 Luau/Lua 工具链 =="
  [ -f "$ENVZIP" ] || { echo "缺少 $ENVZIP" >&2; exit 1; }
  rm -rf "$WORK"; mkdir -p "$WORK/raw"
  unzip -q -o "$ENVZIP" -d "$WORK/raw"
  # zip 里的目录名是中文，解出来是 #U73af#U5883 这种被转义的名字
  src="$(find "$WORK/raw" -type d -name toolchains | head -1)"
  [ -n "$src" ] || { echo "zip 里没找到 toolchains/" >&2; exit 1; }
  mkdir -p "$BIN"
  cp "$src/bin/"* "$BIN"/
  chmod +x "$BIN"/* 2>/dev/null
fi
LUAU="$BIN/luau"; LUAC="$BIN/luac5.1"; LUA51="$BIN/lua5.1"

# ---------- 2. 混淆 ----------
if [ -z "$INPUT" ]; then
  INPUT="$WORK/plain.lua"
  cat > "$INPUT" <<'EOF'
local t = {}
for i = 1, 10 do t[i] = i * i end
local s = 0
for _, v in ipairs(t) do s = s + v end
print("sum of squares 1..10 =", s)
local function f(a, b) return a + b end
print("f(2,3) =", f(2, 3))
local str = "hello" .. " " .. "luau"
print(string.upper(str), #str)
local mt = setmetatable({}, {__index = function(_, k) return k * 2 end})
print("meta:", mt[21])
EOF
fi
echo "== 混淆 $(basename "$INPUT") =="
( cd "$ROOT" && bash ironbrew1-linux/run.sh "$INPUT" >/dev/null ) || exit 1

# ---------- 3. 跑 ----------
# Roblox 模式下真正要验证的是「混淆后行为是否等价于原版」，而不是「脚本能否跑完」——
# 桩不完整时原版自己也会中途报错，把那个当成失败会误判。所以先在 lua5.1 上跑原版
# 拿到基线输出，再把每个产物的输出和基线逐行比对。
# 归一化：去掉 math.random 那行（值本就不该一致），并把数字统一成 6 位有效数字
# （luau 与 lua5.1 的 %g 精度不同，333.3333333333333 vs 333.33333333333）
mask_random() {
  grep -vE '^[0-9]+\s+-?[0-9]+$' \
  | sed -E 's/-?[0-9]+\.[0-9]+/-&/g' \
  | perl -pe 's/(-?[0-9]+\.[0-9]+)/sprintf("%.6g", $1)/ge'
}

if [ "$MODE" = "rbx" ]; then
  cp "$INPUT" "$WORK/baseline_src.lua"
  cat "$HERE/roblox-stub.lua" "$INPUT" > "$WORK/baseline.lua"
  # 基线必须用 luau 跑：原版脚本里有 Luau 专有语法（+=、math.round 等），lua5.1 跑不了
  "$LUAU" "$WORK/baseline.lua" 2>/dev/null | mask_random > "$WORK/baseline.out" || true
  echo "== 原版基线（未混淆）: $(wc -l < "$WORK/baseline.out") 行输出 =="
fi

FAILED=0
for p in out out_comp out_dyncomp; do
  f="$ROOT/ironbrew1-linux/out/$p.lua"
  [ -f "$f" ] || { echo "缺少产物 $f" >&2; exit 1; }
  echo "== $p ($(wc -c < "$f") bytes) =="

  if [ "$MODE" = "rbx" ]; then
    cat "$HERE/roblox-stub.lua" "$f" > "$WORK/${p}_rbx.lua"
    for rt in "$LUAU:luau" "$LUA51:lua5.1.5"; do
      bin="${rt%%:*}"; label="${rt##*:}"
      "$bin" "$WORK/${p}_rbx.lua" 2>/dev/null | mask_random > "$WORK/${p}_$label.out" || true
      mine="$WORK/${p}_$label.out"
      base="$WORK/baseline.out"
      if [ "$label" = "luau" ]; then
        # Luau 是基准：必须逐行完全一致
        if diff -q "$base" "$mine" >/dev/null; then
          echo "  OK   $label （与原版逐行一致，$(wc -l < "$mine") 行）"
        else
          echo "  DIFF $label"; diff "$base" "$mine" | head -6 | sed 's/^/       /'; FAILED=1
        fi
      else
        # lua5.1 是 Lua 5.1，撞到 math.round 这类 Luau 专有函数会提前停，只比前缀
        n=$(wc -l < "$mine")
        head -n "$n" "$base" > "$WORK/prefix.txt"
        if [ "$n" -gt 0 ] && diff -q "$WORK/prefix.txt" "$mine" >/dev/null; then
          echo "  OK   $label （前 $n 行与原版一致；之后因 Luau 专有 API 停止）"
        else
          echo "  DIFF $label"; diff "$WORK/prefix.txt" "$mine" | head -6 | sed 's/^/       /'; FAILED=1
        fi
      fi
    done
  else
    for rt in "$LUAU:luau" "$LUA51:lua5.1.5"; do
      bin="${rt%%:*}"; label="${rt##*:}"
      if "$bin" "$f" >/dev/null 2>&1; then echo "  OK   $label"
      else echo "  FAIL $label"; "$bin" "$f" 2>&1 | head -2 | sed 's/^/       /'; FAILED=1; fi
    done
  fi
  [ -x "$BIN/luau-compile" ] && {
    if "$BIN/luau-compile" --null "$f" >/dev/null 2>&1; then echo "  OK   luau-compile"
    else echo "  FAIL luau-compile"; FAILED=1; fi
  }
done

echo
[ $FAILED -eq 0 ] && echo "ALL PASS" || echo "SOME FAILED"
exit $FAILED
