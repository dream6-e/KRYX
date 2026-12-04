#!/usr/bin/env python3
# urldrain — 混淆 Lua 网址提取器（envlog 专用模块）
#
# 只做一件事：运行混淆样本，拦截 loadstring/load 与 game:HttpGet 的数据源，
# 提取其中的网址并打印。**绝不发起任何网络请求**（不访问、不下载、不校验目标）。
#
# 提取来源：
#   [http-call]        环境日志里的 game:HttpGet(...) 等调用参数（明文 URL）
#   [loadstring-body]  loadstring/load 收到的源码正文（ENVLOG_DUMP 落盘）——
#                      第二阶段 payload 内嵌的 URL 也能被捞到
#   [output]           样本直接 print 出来的 URL 字符串
#
# 默认 roblox 画像；stock 用 --stock。额外参数原样透传给 envlog（如 --mock … / --http-response … / --no-exec）。
import argparse, os, re, subprocess, sys, tempfile

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
ENVLOG = os.path.join(SCRIPT_DIR, "envlog")

URL_RE = re.compile(r"https?://[A-Za-z0-9\-._~:/?#\[\]@!$&()*+,;=%]+")
STRIP_TAIL = "\",;:.)]}>'）】」』\"'" 

def defang(u):
    u = u.replace("http://", "hxxp://").replace("https://", "hxxps://")
    u = u.replace(".", "[.]").replace("[[.]]", "[.]")   # 已是 defang 的 [.] 不重复扩展
    u = u.replace("@", "[at]").replace("[[at]]", "[at]")
    return u

def clean(url):
    return url.rstrip(STRIP_TAIL)

def scan_text(text, tag, urls):
    for m in URL_RE.finditer(text):
        u = clean(m.group(0))
        if u:
            urls.add((tag, u))

def main():
    # 手工切分：第一个 -- 之前是 urldrain 自身参数，之后逐字透传给 envlog
    raw_argv = sys.argv[1:]
    try:
        split_at = raw_argv.index("--")
    except ValueError:
        split_at = len(raw_argv)
    own_argv, extra = raw_argv[:split_at], raw_argv[split_at + (1 if split_at < len(raw_argv) else 0):]

    ap = argparse.ArgumentParser(description="混淆 Lua 网址提取器（只拦截、只打印，不下载）",
                                 epilog="示例：urldrain.py 样本.lua -- --roblox --mock 'game=objx:…' --no-exec")
    ap.add_argument("sample", help="混淆样本文件（.lua/.txt 均可）")
    ap.add_argument("--stock", action="store_true", help="stock 画像（默认 --roblox）")
    ap.add_argument("--raw", action="store_true", help="原样打印网址（默认 defang 显示）")
    ap.add_argument("--envlog", default=ENVLOG, help="envlog 二进制路径")
    args = ap.parse_args(own_argv)

    if not os.path.isfile(args.sample):
        print(f"urldrain: 样本不存在: {args.sample}", file=sys.stderr); return 2
    envlog = args.envlog
    if not os.path.isfile(envlog):
        print(f"urldrain: 找不到 envlog: {envlog}（先在 recorder/ 下 make）", file=sys.stderr); return 2

    with tempfile.TemporaryDirectory(prefix="urldrain-") as td:
        dump_path = os.path.join(td, "loadstring-body.bin")
        env = dict(os.environ)
        env["ENVLOG_DUMP"] = dump_path          # loadstring/load 收到的正文落盘
        cmd = [envlog]
        if not args.stock and "--roblox" not in extra and "--autovivify" not in extra:
            cmd.append("--roblox")
        cmd += extra
        cmd.append(args.sample)

        # 解析器不联网；envlog 本身也从不发起网络请求（mock 假响应除外，假响应也不访问网络）
        proc = subprocess.run(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                              env=env, timeout=120, cwd=SCRIPT_DIR)
        out = proc.stdout.decode("utf-8", "replace")
        err = proc.stderr.decode("utf-8", "replace")
        # 透传路径出错时 envlog 会把原因打到 stderr——显式转出来，避免静默失败
        if proc.returncode not in (0, 1) and err.strip():
            print(err.strip(), file=sys.stderr)

        loadstring_seen = "LOADSTRING" in out or re.search(r"\bLOAD\b", out) is not None

        # 按事件归属打标签，整数优先级用于去重（高者先）
        PRIORITY = {"http-call": 3, "loadstring-body": 2, "output": 1, "trace": 0}
        best = {}   # url -> (priority, tag)
        def put(tag, u):
            p = PRIORITY.get(tag, 0)
            cur = best.get(u)
            if cur is None or p > cur[0]:
                best[u] = (p, tag)

        for line in out.splitlines():
            if "HTTP_GET" in line or "HttpGet" in line or "NOEXEC" in line:
                tag = "http-call"
            elif "LOADSTRING" in line or re.search(r"\bLOAD\b", line):
                tag = "loadstring-body"
            elif "PRINT" in line:
                tag = "output"
            else:
                tag = "trace"
            for m in URL_RE.finditer(line):
                u = clean(m.group(0))
                if u:
                    put(tag, u)
        # loadstring/load 正文（ENVLOG_DUMP 落盘，完整内容）
        if os.path.isfile(dump_path):
            try:
                body = open(dump_path, "rb").read()
                if os.path.getsize(dump_path) == 0:
                    print("urldrain: loadstring 收到空正文", file=sys.stderr)
                else:
                    for m in URL_RE.finditer(body.decode("utf-8", "replace")):
                        u = clean(m.group(0))
                        if u:
                            put("loadstring-body", u)
            except OSError as e:
                print(f"urldrain: 无法读取 loadstring 正文: {e}", file=sys.stderr)

        def fmt(u):
            return u if args.raw else defang(u)

        ordered = sorted(((tag, u) for u, (p, tag) in best.items()),
                         key=lambda kv: (-PRIORITY.get(kv[0], 0), kv[1]))

        for tag, u in ordered:
            print(f"[{tag}] {fmt(u)}")
        if not ordered:
            print("urldrain: 未提取到网址（样本未到达 URL 出现的阶段，或正文无 URL）")

        print(f"— urldrain: loadstring={'是' if loadstring_seen else '否'}，"
              f"网址 {len(ordered)} 条，envlog 退出码 {proc.returncode}", file=sys.stderr)
        return 0 if ordered else 1

if __name__ == "__main__":
    sys.exit(main())
