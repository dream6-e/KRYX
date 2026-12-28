#!/usr/bin/env bash
# =============================================================================
# KRYVEX 混淆器 —— 离线部署脚本
# -----------------------------------------------------------------------------
# 用途：
#   在无网络（crates.io 不可达）环境下，一键构建仓库内固定合并的
#   KRYVEX 混淆器，产物为 KRYVEX/target/release/kryvex-simple。
#   全部依赖均为本地 path 依赖（KRYVEX/vendor/），构建过程不访问网络。
#
# 前提：
#   1. 仓库根目录下已存在 KRYVEX/ 目录（含源码、离线 vendor/ 依赖与
#      regex shim），即本脚本部署的正是这份已适配好的副本。
#   2. 本机有 Rust 工具链：脚本优先使用仓库自带的
#      环境/.toolchains/*/bin/cargo（若存在），否则使用 PATH 中的 cargo。
#
# 用法：
#   ./deploy-kryvex-env.sh                  # 构建 release 二进制
#   ./deploy-kryvex-env.sh --run <input.lua>
#                                           # 构建并立刻对指定 Lua 文件运行一次混淆
#   KRYVEX_CARGO_HOME=/tmp/ch ./deploy-kryvex-env.sh
#                                           # 自定义 CARGO_HOME（默认 KRYVEX/.cargo-home）
#
# 产物：
#   KRYVEX/target/release/kryvex-simple
#   运行混淆时，输出固定写入“当前工作目录”的 obfuscated.lua，
#   并在当前目录生成 process/ 中间文件目录（混淆器自身行为）。
#
# 注意：
#   - vendor/ 里的 rand 已做本地兼容补丁（0.9 命名别名、OsRng 改读
#     /dev/urandom、error.rs cfg 修正、atfork 注册空操作），不要替换为
#     上游源码，否则离线构建会失败。
#   - regex 依赖是 vendor/regex_shim 的手写扫描实现，仅支持项目实际
#     使用的三种数字模式（\b\d+\b、池表键模式、数字 token 模式），
#     在这些模式上与真 regex 语义一致。
#   - CLI/ 子目录（crossterm TUI）已从默认 workspace 中摘除，不会被
#     构建，也无需额外下载依赖。
#   - 输出面向 Luau（数字字面量可能含下划线，如 0X_48_），PUC Lua 5.1
#     无法直接解析运行，请用 Luau 验证。
# =============================================================================

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJ="$ROOT/KRYVEX"
CARGO_HOME_DIR="${KRYVEX_CARGO_HOME:-$PROJ/.cargo-home}"

die() { echo "[deploy-kryvex] 错误: $*" >&2; exit 1; }
info() { echo "[deploy-kryvex] $*"; }

[ -f "$PROJ/Cargo.toml" ] || die "未找到 $PROJ/Cargo.toml，请确认 KRYVEX/ 已合并进仓库根目录。"

# --- 定位 cargo：优先仓库自带工具链，其次 PATH ---
CARGO=""
for cand in \
    "$ROOT"/环境/.toolchains/*/bin/cargo \
    "$ROOT"/Environment/.toolchains/*/bin/cargo \
    "$(command -v cargo || true)"; do
    if [ -n "$cand" ] && [ -x "$cand" ]; then
        CARGO="$cand"
        break
    fi
done
[ -n "$CARGO" ] || die "未找到 cargo。请安装 Rust 工具链，或把工具链放进 环境/.toolchains/ 后重试。"
export PATH="$(dirname "$CARGO"):$PATH"
info "使用 cargo: $CARGO"

mkdir -p "$CARGO_HOME_DIR"

# --- 离线构建（依赖全部为本地 path 依赖，无需网络） ---
info "离线构建 kryvex_ob (release) …"
(cd "$PROJ" && CARGO_HOME="$CARGO_HOME_DIR" "$CARGO" build --release --offline -p kryvex_ob)

BIN="$PROJ/target/release/kryvex-simple"
[ -x "$BIN" ] || die "构建结束但未找到产物: $BIN"
info "构建完成: $BIN"

# --- 可选：构建后立刻运行一次混淆 ---
if [ "${1:-}" = "--run" ]; then
    [ -n "${2:-}" ] || die "用法: $0 --run <input.lua>"
    info "运行混淆: $2（输出写入当前目录的 obfuscated.lua）"
    "$BIN" "$2"
fi

info "完成。手动运行示例: (cd KRYVEX && ./target/release/kryvex-simple <input.lua>)"
