#!/usr/bin/env bash
# KRYX 一键混淆与 Luau 输出对比脚本（带 timeout 保护）。
# 用法：
#   bash test.sh                       # 默认递归测试 test/，排除 hash.lua、Comptesting.lua
#   bash test.sh test/print.lua ...     # 只测试指定文件或目录
#   SKIP_BUILD=1 bash test.sh          # 跳过 cargo build
#   TIMEOUT_SEC=90 EXCLUDE_NAMES="" bash test.sh
# 环境变量：
#   KRYX_BIN       混淆器路径（默认 target/release/kryvex-simple，或 $CARGO_TARGET_DIR/release/...）
#   LUAU_BIN       luau 解释器路径（默认从 PATH 查找，找不到再尝试 /tmp/luau-bin/luau）
#   TIMEOUT_SEC    每次混淆／运行各自的超时秒数（默认 60）
#   EXCLUDE_NAMES  排除的文件名列表，空格分隔（默认 "hash.lua Comptesting.lua"）
#   RESULTS_DIR    结果输出目录（默认 ./test-results）
#   SKIP_BUILD     设为 1 时不执行 cargo build --release

set -uo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$ROOT_DIR"

TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT_DIR/target}"
KRYX_BIN="${KRYX_BIN:-$TARGET_DIR/release/kryvex-simple}"
if [[ -z "${LUAU_BIN:-}" ]]; then
    LUAU_BIN="$(command -v luau 2>/dev/null || true)"
    [[ -n "$LUAU_BIN" ]] || LUAU_BIN="/tmp/luau-bin/luau"
fi
TIMEOUT_SEC="${TIMEOUT_SEC:-60}"
EXCLUDE_NAMES="${EXCLUDE_NAMES:-hash.lua Comptesting.lua}"
RESULTS_DIR="${RESULTS_DIR:-$ROOT_DIR/test-results}"

if ! [[ "$TIMEOUT_SEC" =~ ^[1-9][0-9]*$ ]]; then
    echo "错误：TIMEOUT_SEC 必须是正整数，当前为 $TIMEOUT_SEC" >&2
    exit 2
fi
if ! command -v timeout >/dev/null 2>&1; then
    echo "错误：缺少 timeout 命令（coreutils）" >&2
    exit 2
fi

if [[ "${SKIP_BUILD:-0}" != "1" ]]; then
    if ! command -v cargo >/dev/null 2>&1; then
        echo "错误：找不到 cargo；请加载 Rust 环境或设 SKIP_BUILD=1" >&2
        exit 2
    fi
    echo "[1/3] cargo build --release ..."
    if ! cargo build --release; then
        echo "错误：Rust 编译失败" >&2
        exit 1
    fi
fi

KRYX_BIN="$(realpath -m "$KRYX_BIN")"
LUAU_BIN="$(realpath -m "$LUAU_BIN")"
if [[ ! -x "$KRYX_BIN" ]]; then
    echo "错误：混淆器不可执行或不存在：$KRYX_BIN" >&2
    exit 2
fi
if [[ ! -x "$LUAU_BIN" ]]; then
    echo "错误：Luau 不可执行或不存在：$LUAU_BIN" >&2
    exit 2
fi

TARGETS=("$@")
if [[ ${#TARGETS[@]} -eq 0 ]]; then
    TARGETS=("test")
fi
for t in "${TARGETS[@]}"; do
    if [[ ! -e "$t" ]]; then
        echo "错误：测试目标不存在：$t" >&2
        exit 2
    fi
done

mkdir -p "$RESULTS_DIR"
RESULTS_DIR="$(realpath -m "$RESULTS_DIR")"
SUMMARY_TSV="$RESULTS_DIR/summary.tsv"
printf 'status\tfile\tobf_rc\tsrc_rc\tobf_run_rc\tobf_sec\tsrc_sec\tobf_run_sec\tobf_size\n' > "$SUMMARY_TSV"

is_excluded() {
    local base="$1" ex
    for ex in $EXCLUDE_NAMES; do
        [[ "$base" == "$ex" ]] && return 0
    done
    return 1
}

mapfile -d '' -t FOUND_FILES < <(find "${TARGETS[@]}" -type f -name '*.lua' -print0 | sort -z)
FILES=()
for f in "${FOUND_FILES[@]}"; do
    if ! is_excluded "$(basename "$f")"; then
        FILES+=("$f")
    fi
done

echo "[2/3] 开始测试，共 ${#FILES[@]} 个 Lua 文件（每次 timeout=${TIMEOUT_SEC}s）"
echo "结果目录：$RESULTS_DIR"
if [[ ${#FILES[@]} -eq 0 ]]; then
    echo "没有可测试的 .lua 文件"
    exit 0
fi

run_timed() {
    local out="$1" err="$2" cwd="$3"
    shift 3
    (cd "$cwd" && timeout -k 5 "$TIMEOUT_SEC" "$@") >"$out" 2>"$err"
    return $?
}

idx=0
pass=0
diff=0
fail=0

for src in "${FILES[@]}"; do
    idx=$((idx + 1))
    case_id="$(printf '%03d' "$idx")"
    safe_name="$(basename "$src" .lua | tr '/ ' '__')"
    case_dir="$RESULTS_DIR/${case_id}_${safe_name}"
    rm -rf "$case_dir"
    mkdir -p "$case_dir"
    cp "$src" "$case_dir/input.lua"

    t0=$(date +%s%N)
    run_timed "$case_dir/obfuscate.stdout" "$case_dir/obfuscate.stderr" "$case_dir" "$KRYX_BIN" input.lua
    obf_rc=$?
    t1=$(date +%s%N)
    obf_sec=$(awk -v a="$t0" -v b="$t1" 'BEGIN {printf "%.3f", (b-a)/1000000000}')

    obf_size=0
    [[ -f "$case_dir/obfuscated.lua" ]] && obf_size=$(wc -c < "$case_dir/obfuscated.lua")

    if [[ $obf_rc -ne 0 || ! -s "$case_dir/obfuscated.lua" ]]; then
        status="FAIL_OBF"
        fail=$((fail + 1))
        printf '[%2d/%d] FAIL_OBF  %-32s obf_rc=%s  %ss\n' "$idx" "${#FILES[@]}" "$src" "$obf_rc" "$obf_sec"
        printf '%s\t%s\t%s\t-\t-\t%s\t-\t-\t%s\n' "$status" "$src" "$obf_rc" "$obf_sec" "$obf_size" >> "$SUMMARY_TSV"
        continue
    fi

    t0=$(date +%s%N)
    run_timed "$case_dir/input.stdout" "$case_dir/input.stderr" "$case_dir" "$LUAU_BIN" input.lua
    src_rc=$?
    t1=$(date +%s%N)
    src_sec=$(awk -v a="$t0" -v b="$t1" 'BEGIN {printf "%.3f", (b-a)/1000000000}')

    t0=$(date +%s%N)
    run_timed "$case_dir/obfuscated.stdout" "$case_dir/obfuscated.stderr" "$case_dir" "$LUAU_BIN" obfuscated.lua
    obf_run_rc=$?
    t1=$(date +%s%N)
    obf_run_sec=$(awk -v a="$t0" -v b="$t1" 'BEGIN {printf "%.3f", (b-a)/1000000000}')

    # timeout 退出码通常为 124（-k 强杀时可能为 137）
    if [[ $src_rc -eq 124 || $src_rc -eq 137 || $obf_run_rc -eq 124 || $obf_run_rc -eq 137 ]]; then
        status="TIMEOUT"
        fail=$((fail + 1))
    elif [[ $src_rc -eq $obf_run_rc ]] && cmp -s "$case_dir/input.stdout" "$case_dir/obfuscated.stdout" && cmp -s "$case_dir/input.stderr" "$case_dir/obfuscated.stderr"; then
        status="PASS"
        pass=$((pass + 1))
    else
        status="DIFF"
        diff=$((diff + 1))
    fi

    printf '[%2d/%d] %-8s %-32s rc=%s/%s  run=%ss/%ss  out=%sB\n' \
        "$idx" "${#FILES[@]}" "$status" "$src" "$src_rc" "$obf_run_rc" "$src_sec" "$obf_run_sec" "$obf_size"
    printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' \
        "$status" "$src" "$obf_rc" "$src_rc" "$obf_run_rc" "$obf_sec" "$src_sec" "$obf_run_sec" "$obf_size" >> "$SUMMARY_TSV"
done

echo "[3/3] 汇总：PASS(逐字节一致)=$pass  DIFF(有差异，常见于 benchmark 耗时)=$diff  FAIL/TIMEOUT=$fail"
echo "详细汇总：$SUMMARY_TSV"
echo "说明：各用例子目录内保留 input.lua、obfuscated.lua、*.stdout、*.stderr 和 obfuscate.* 日志。"

if [[ $fail -gt 0 ]]; then
    exit 1
fi
exit 0
