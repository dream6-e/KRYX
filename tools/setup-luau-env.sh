#!/usr/bin/env bash
# tools/setup-luau-env.sh
#
# 一条命令把本仓库的「Luau 参考运行时」部署到可用状态，并做验收自检。
#
#   bash tools/setup-luau-env.sh              # 幂等部署 + 自检（已就绪则只自检，约 0.5 s）
#   bash tools/setup-luau-env.sh --check      # 只自检，不构建、不改文件
#   bash tools/setup-luau-env.sh --rebuild    # 强制用 vendor/ 源码重编（2 核实测 97 s）
#
# 部署对象：
#   toolchains/bin/luau          Luau 0.735 CLI 兼容 runner（--obf-runtime-version 自报版本）
#   toolchains/bin/luau-compile  Luau 0.735 编译器（--null/--text/--binary 等模式）
#   toolchains/bin/lua5.1        Lua 5.1.5（Luau 输出的差分对照）
#   toolchains/bin/luac5.1       Lua 5.1.5 编译器
#
# 自检语料是脚本自己生成的（写进临时目录），不依赖仓库里的任何测试文件，
# 因为本分支只保留 Luau 环境与加密示例，没有混淆器的测试语料。
set -euo pipefail

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
BIN="$ROOT/toolchains/bin"
LUAU="$BIN/luau"
LUAUC="$BIN/luau-compile"
LUA="$BIN/lua5.1"
LUAC="$BIN/luac5.1"
JOBS=${JOBS:-$( (command -v nproc >/dev/null && nproc) || echo 2 )}

MODE=auto
for arg in "$@"; do
    case "$arg" in
        --check) MODE=check ;;
        --rebuild) MODE=rebuild ;;
        -h|--help)
            sed -n '2,20p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
            exit 0
            ;;
        *)
            echo "error: 未知参数 $arg（可用：--check / --rebuild / --help）" >&2
            exit 2
            ;;
    esac
done

say() { printf '[luau-env] %s\n' "$*"; }
die() { printf '[luau-env] error: %s\n' "$*" >&2; exit 1; }

# ---------------------------------------------------------------- ① 可执行位
if [[ $MODE != check ]]; then
    if [[ -d $BIN ]]; then
        chmod +x "$BIN"/* 2>/dev/null || true
        say "可执行位已补齐（zip 解包会丢 0755）"
    else
        say "未发现 $BIN，将完全从 vendor/ 源码重建"
    fi
fi

# ------------------------------------------------------- ② 判断是否需要重编
probe_ok() {
    [[ -x $LUAU && -x $LUAUC && -x $LUA && -x $LUAC ]] || return 1
    "$LUAU" --obf-runtime-version >/dev/null 2>&1 || return 1
    "$LUA" -v >/dev/null 2>&1 || return 1
    "$LUAUC" --null /dev/null >/dev/null 2>&1 || return 1
    return 0
}

if [[ $MODE == rebuild ]]; then
    need_build=1
elif probe_ok; then
    need_build=0
else
    need_build=1
fi

if [[ $MODE == check && $need_build -eq 1 ]]; then
    die "参考运行时不可用；去掉 --check 重跑本脚本以从源码重建"
fi

if [[ $need_build -eq 1 ]]; then
    command -v make >/dev/null || die "缺 make：apt-get install -y build-essential"
    command -v "${CXX:-g++}" >/dev/null || die "缺 g++：apt-get install -y build-essential"
    [[ -f $ROOT/tools/build-reference-tools.sh ]] || die "缺 tools/build-reference-tools.sh"
    [[ -d $ROOT/vendor/luau-0.735 && -d $ROOT/vendor/lua-5.1.5 ]] || die "缺 vendor/ 源码树"
    say "从 vendor/ 源码重建（Luau 0.735 + Lua 5.1.5，JOBS=$JOBS，2 核约 97 s）"
    start=$(date +%s)
    JOBS=$JOBS bash "$ROOT/tools/build-reference-tools.sh"
    say "重建完成，耗时 $(( $(date +%s) - start )) s"
    chmod +x "$BIN"/* 2>/dev/null || true
else
    say "参考运行时已就绪，跳过构建"
fi

probe_ok || die "部署后自检仍失败：$LUAU --obf-runtime-version / $LUA -v 任一条不通"

# --------------------------------------------------------------- ③ 验收自检
printf '[luau-env] luau        : %s\n' "$("$LUAU" --obf-runtime-version)"
printf '[luau-env] luau-compile: %s\n' "$("$LUAUC" --null /dev/null 2>&1 | head -1)"
printf '[luau-env] lua5.1      : %s\n' "$("$LUA" -v 2>&1)"

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

# ③-1 Luau 语法面：只认 Luau 不认 Lua 5.1 的构造（类型标注 / continue / 插值 / vector）
cat >"$tmp/luau_only.lua" <<'LUA'
local n: number = 3
local s: string = `n={n}`
local function twice(x: number): number
    return x * 2
end
for i = 1, 4 do
    if i % 2 == 0 then continue end
    print(s, i)
end
print(twice(21), typeof(twice), typeof(vector.create(1, 2, 3)))
LUA
"$LUAU" "$tmp/luau_only.lua" >"$tmp/luau_only.out" || die "Luau 语法面自检失败"
grep -q '^n=3' "$tmp/luau_only.out" || die "字符串插值输出异常"
grep -q '^42' "$tmp/luau_only.out" || die "类型标注/函数返回值输出异常"
if "$LUA" "$tmp/luau_only.lua" >/dev/null 2>&1; then
    die "lua5.1 竟然接受了 Luau 专有语法（说明 lua5.1 不是 5.1）"
fi
say "Luau 语法面 OK（类型标注 / continue / 字符串插值 / vector，且 lua5.1 拒绝）"

# ③-2 编译面：仓库内全部 .lua 必须能过 luau-compile --null
compile_fail=0
compile_count=0
while IFS= read -r -d '' f; do
    compile_count=$((compile_count + 1))
    if ! "$LUAUC" --null "$f" >/dev/null 2>&1; then
        printf '[luau-env] 编译失败: %s\n' "${f#"$ROOT"/}" >&2
        compile_fail=$((compile_fail + 1))
    fi
done < <(find "$ROOT/examples" -type f -name '*.lua' -print0 2>/dev/null)
[[ $compile_fail -eq 0 ]] || die "$compile_fail/$compile_count 个 .lua 无法通过 luau-compile"
say "编译面 OK（$compile_count 个 .lua 全部通过 luau-compile --null）"

# ③-3 执行面：自造语料，Luau 与 Lua 5.1 的输出必须逐字节一致
cat >"$tmp/c1_closures.lua" <<'LUA'
local function counter(start)
    local n = start
    return function(step) n = n + step return n end
end
local c = counter(10)
print(c(1), c(2), c(3))
local acc = {}
for i = 1, 5 do acc[#acc + 1] = function() return i * i end end
local out = {}
for i = 1, #acc do out[#out + 1] = acc[i]() end
print(table.concat(out, " "))
LUA
cat >"$tmp/c2_metatables.lua" <<'LUA'
local V = {}
V.__index = V
V.__add = function(a, b) return setmetatable({ x = a.x + b.x }, V) end
V.__eq = function(a, b) return a.x == b.x end
V.__tostring = function(a) return "V(" .. a.x .. ")" end
V.__call = function(self, k) return self.x * k end
local a = setmetatable({ x = 2 }, V)
local b = setmetatable({ x = 3 }, V)
print(tostring(a + b), a(10), a == b, a == setmetatable({ x = 2 }, V))
LUA
cat >"$tmp/c3_coroutines.lua" <<'LUA'
local co = coroutine.create(function(a, b)
    local c = coroutine.yield(a + b)
    return c * 2
end)
print(coroutine.resume(co, 1, 2))
print(coroutine.resume(co, 10))
print(coroutine.status(co))
LUA
cat >"$tmp/c4_strings.lua" <<'LUA'
local s = "Luau-0.735"
print(#s, s:sub(1, 4), s:upper(), s:rep(2, "-"))
print(string.byte("A"), string.char(66), string.format("%5.2f|%d|%s", 3.14159, 42, "x"))
print((s:gsub("(%a+)", "[%1]")))
local parts = {}
for w in ("a,b,c"):gmatch("[^,]+") do parts[#parts + 1] = w end
print(table.concat(parts, "."))
print(("%d %s"):format(7, "seven"), ("%q"):format('q"t'))
LUA
cat >"$tmp/c5_tables.lua" <<'LUA'
local t = { 5, 2, 8, 1 }
table.insert(t, 3)
table.sort(t)
print(table.concat(t, ","))
table.remove(t, 2)
print(table.concat(t, ","), #t, unpack and unpack(t) or table.unpack(t))
local m = { a = 1, b = 2, c = 3 }
local keys = {}
for k in pairs(m) do keys[#keys + 1] = k end
table.sort(keys)
print(table.concat(keys, ""), m.a + m.b + m.c)
LUA
cat >"$tmp/c6_control.lua" <<'LUA'
local function fib(n)
    if n < 2 then return n end
    return fib(n - 1) + fib(n - 2)
end
print(fib(15))
local function varargs(...)
    local n = select("#", ...)
    local s = 0
    for i = 1, n do s = s + (select(i, ...)) end
    return n, s
end
print(varargs(1, 2, 3, 4))
local ok, err = pcall(function() error("boom") end)
print(ok, tostring(err):match("boom") ~= nil)
local x = 0
while x < 5 do x = x + 1 end
repeat x = x - 1 until x == 0
print(x, 7 % 3, 2 ^ 10, -0 == 0, 1 / 0 > 0)
LUA

run_fail=0
run_count=0
for f in "$tmp"/c*.lua; do
    run_count=$((run_count + 1))
    "$LUAU" "$f" >"$tmp/luau.out" 2>&1 || { echo "[luau-env] luau 执行失败: $f" >&2; run_fail=1; continue; }
    "$LUA" "$f" >"$tmp/lua.out" 2>&1 || { echo "[luau-env] lua5.1 执行失败: $f" >&2; run_fail=1; continue; }
    if ! cmp -s "$tmp/luau.out" "$tmp/lua.out"; then
        echo "[luau-env] 输出不一致: ${f#"$tmp"/}" >&2
        diff -u "$tmp/lua.out" "$tmp/luau.out" | head -10 >&2 || true
        run_fail=1
    fi
done
[[ $run_fail -eq 0 ]] || die "差分执行自检失败"
say "执行面 OK（$run_count 个语料 luau 输出 == lua5.1 输出）"

# ③-4 示例冒烟：加密示例与密钥派发审计都自带 PASS/FAIL 断言，失败时以非零码退出
if [[ -f $ROOT/examples/stream_cipher.lua ]]; then
    if (cd "$ROOT/examples" && "$LUAU" stream_cipher.lua) >"$tmp/cipher.out" 2>&1; then
        say "示例 OK（examples/stream_cipher.lua 六项断言全过）"
    else
        tail -20 "$tmp/cipher.out" >&2
        die "examples/stream_cipher.lua 自检失败"
    fi
fi
if [[ -f $ROOT/examples/key_dispatch_audit.lua ]]; then
    if (cd "$ROOT/examples" && "$LUAU" key_dispatch_audit.lua) >"$tmp/audit.out" 2>&1; then
        say "审计 OK（熵源宽度 / 熵字敏感性 / 枚举代价 四项断言全过）"
    else
        tail -20 "$tmp/audit.out" >&2
        die "examples/key_dispatch_audit.lua 自检失败"
    fi
fi

if [[ -f $ROOT/examples/attack/instrument_probe.lua ]]; then
    if (cd "$ROOT/examples/attack" && "$LUAU" instrument_probe.lua) >"$tmp/probe.out" 2>&1; then
        say "插桩面 OK（examples/attack/instrument_probe.lua 九条攻击全 BLOCKED）"
    else
        tail -20 "$tmp/probe.out" >&2
        die "examples/attack/instrument_probe.lua 自检失败（有插桩路径读到了明文）"
    fi
fi

if [[ -f $ROOT/examples/portable_check.lua ]]; then
    if (cd "$ROOT" && "$LUAU" examples/portable_check.lua) >"$tmp/portable.out" 2>&1; then
        say "可移植面 OK（Luau 原生库：examples/portable_check.lua 六条断言全过）"
    else
        tail -20 "$tmp/portable.out" >&2
        die "examples/portable_check.lua 在 Luau 下自检失败"
    fi
    if (cd "$ROOT" && "$LUA" examples/portable_check.lua) >"$tmp/portable51.out" 2>&1; then
        say "可移植面 OK（Lua 5.1 全垫片：bit32 / table.create / buffer 缺失仍跑通）"
    else
        tail -20 "$tmp/portable51.out" >&2
        die "examples/portable_check.lua 在 Lua 5.1 下自检失败"
    fi
fi

if [[ -f $ROOT/examples/attack/honeypot_demo.lua ]]; then
    if (cd "$ROOT/examples/attack" && "$LUAU" honeypot_demo.lua) >"$tmp/honeypot.out" 2>&1; then
        say "诱饵面 OK（examples/attack/honeypot_demo.lua 六条断言全过）"
    else
        tail -20 "$tmp/honeypot.out" >&2
        die "examples/attack/honeypot_demo.lua 自检失败"
    fi
fi

# ③-5 审计用 C 工具有 gcc 时最多编一下，确认还能跑（不执行枚举）
if [[ -f $ROOT/examples/attack/keyderiv_bruteforce.c ]] && command -v gcc >/dev/null; then
    if gcc -O2 -pthread -o "$tmp/attack" "$ROOT/examples/attack/keyderiv_bruteforce.c" 2>"$tmp/gcc.err"; then
        say "C 工具 OK（examples/attack/keyderiv_bruteforce.c 可编译）"
    else
        head -5 "$tmp/gcc.err" >&2
        die "examples/attack/keyderiv_bruteforce.c 编译失败"
    fi
fi

printf '\n[luau-env] 部署完成。用法示例：\n'
printf '  %s examples/stream_cipher.lua       # 跑加密示例\n' "${LUAU#"$ROOT"/}"
printf '  %s examples/key_dispatch_audit.lua  # 审计密钥派发强度\n' "${LUAU#"$ROOT"/}"
printf '  %s examples/attack/instrument_probe.lua  # 插桩面复核（九条攻击应全 BLOCKED）\n' "${LUAU#"$ROOT"/}"
printf '  %s examples/attack/honeypot_demo.lua     # 诱饵与毒化（六条断言）\n' "${LUAU#"$ROOT"/}"
printf '  %s examples/portable_check.lua            # 受限运行时自检（也可用 lua5.1 跑）\n' "${LUAU#"$ROOT"/}"
printf '  %s --null   some.lua                # 只做编译校验\n' "${LUAUC#"$ROOT"/}"
printf '  %s --text   some.lua | head         # 看字节码反汇编\n' "${LUAUC#"$ROOT"/}"
printf '  %s --binary some.lua > out.bin      # 出二进制字节码\n' "${LUAUC#"$ROOT"/}"
