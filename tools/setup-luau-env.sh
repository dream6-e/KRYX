#!/usr/bin/env bash
# tools/setup-luau-env.sh
#
# 一条命令把本仓库的「Luau 参考运行时」部署到可用状态，并做验收自检。
#
#   bash tools/setup-luau-env.sh              # 幂等部署 + 自检（已就绪则只自检）
#   bash tools/setup-luau-env.sh --check      # 只自检，不构建、不改文件
#   bash tools/setup-luau-env.sh --rebuild    # 强制用 vendor/ 源码重编（约 10~15 min / 2 核）
#
# 部署对象（见 环境部署.md §3）：
#   toolchains/bin/luau          Luau 0.735 CLI 兼容 runner（--obf-runtime-version 自报版本）
#   toolchains/bin/luau-compile  Luau 0.735 编译器（--null/--text/--binary 等模式）
#   toolchains/bin/lua5.1        Lua 5.1.5（Luau 输出的差分对照）
#   toolchains/bin/luac5.1       Lua 5.1.5 编译器
#
# 三层依赖里本脚本只碰「仓库内二进制」这一层：
#   * zip 解包会丢可执行位 —— 第 ① 步补 chmod；
#   * 二进制不可用/架构不符 —— 第 ② 步用 vendor/luau-0.735 + vendor/lua-5.1.5 重编；
#   * Rust 工具链与 crates 离线源与 Luau 运行时无关，不在本脚本范围内。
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
    probe_ok || die "参考运行时不可用；去掉 --check 重跑本脚本以从源码重建"
fi

if [[ $need_build -eq 1 ]]; then
    command -v make >/dev/null || die "缺 make：apt-get install -y build-essential"
    command -v "${CXX:-g++}" >/dev/null || die "缺 g++：apt-get install -y build-essential"
    [[ -f $ROOT/tools/build-reference-tools.sh ]] || die "缺 tools/build-reference-tools.sh"
    [[ -d $ROOT/vendor/luau-0.735 && -d $ROOT/vendor/lua-5.1.5 ]] || die "缺 vendor/ 源码树"
    say "从 vendor/ 源码重建（Luau 0.735 + Lua 5.1.5，JOBS=$JOBS，2 核约 10~15 min）"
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

# ③-1 Luau 语法面：只认 Luau 不认 Lua 5.1 的构造（类型标注 / continue / 字符串插值 / vector）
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
say "Luau 语法面 OK（类型标注 / continue / 字符串插值 / vector）"

# ③-2 编译面：仓库内全部 .lua 必须能过 luau-compile --null
compile_fail=0
compile_count=0
while IFS= read -r -d '' f; do
    compile_count=$((compile_count + 1))
    if ! "$LUAUC" --null "$f" >/dev/null 2>&1; then
        printf '[luau-env] 编译失败: %s\n' "${f#"$ROOT"/}" >&2
        compile_fail=$((compile_fail + 1))
    fi
done < <(find "$ROOT/test" "$ROOT/process" "$ROOT/AI必读" "$ROOT/examples" -type f -name '*.lua' -print0 2>/dev/null)
[[ $compile_fail -eq 0 ]] || die "$compile_fail/$compile_count 个 .lua 无法通过 luau-compile"
say "编译面 OK（$compile_count 个 .lua 全部通过 luau-compile --null）"

# ③-3 执行面：Luau 与 Lua 5.1 的输出必须逐字节一致（差分判据）
#      只取纯计算语料；hash.lua / benchmark.lua 内含 CPU 计时，天然不可比。
diff_cases=("$ROOT/test/print.lua" "$ROOT/test/Comptesting.lua")
while IFS= read -r -d '' f; do diff_cases+=("$f"); done \
    < <(find "$ROOT/test/Prometheus" -type f -name '*.lua' -print0 2>/dev/null | sort -z)
run_fail=0
run_count=0
for f in "${diff_cases[@]}"; do
    [[ -f $f ]] || continue
    run_count=$((run_count + 1))
    "$LUAU" "$f" >"$tmp/luau.out" 2>&1 || { echo "[luau-env] luau 执行失败: ${f#"$ROOT"/}" >&2; run_fail=1; continue; }
    "$LUA" "$f" >"$tmp/lua.out" 2>&1 || { echo "[luau-env] lua5.1 执行失败: ${f#"$ROOT"/}" >&2; run_fail=1; continue; }
    if ! cmp -s "$tmp/luau.out" "$tmp/lua.out"; then
        echo "[luau-env] 输出不一致: ${f#"$ROOT"/}" >&2
        diff -u "$tmp/lua.out" "$tmp/luau.out" | head -10 >&2 || true
        run_fail=1
    fi
done
[[ $run_fail -eq 0 ]] || die "差分执行自检失败"
say "执行面 OK（$run_count 个语料 luau 输出 == lua5.1 输出）"

# ③-4 示例冒烟：示例与密钥派发审计都自带 PASS/FAIL 断言，失败时以非零码退出
if [[ -f $ROOT/examples/stream_cipher.lua ]]; then
    if "$LUAU" "$ROOT/examples/stream_cipher.lua" >"$tmp/cipher.out" 2>&1; then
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

printf '\n[luau-env] 部署完成。用法示例：\n'
printf '  %s test/print.lua                 # 直接跑源码\n' "${LUAU#"$ROOT"/}"
printf '  %s --null   some.lua              # 只做编译校验\n' "${LUAUC#"$ROOT"/}"
printf '  %s --text   some.lua | head       # 看字节码反汇编\n' "${LUAUC#"$ROOT"/}"
printf '  %s --binary some.lua > out.bin    # 出二进制字节码（供 inspect-bytecode 使用）\n' "${LUAUC#"$ROOT"/}"
