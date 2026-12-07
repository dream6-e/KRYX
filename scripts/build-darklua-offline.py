#!/usr/bin/env python3
"""在 crates.io 不可达的沙箱里把 darklua 0.19.0 编出来。

做法（迭代收敛，不做无谓下载）：
  1. 以 Cargo.lock 为准，给每个依赖生成 `[patch.crates-io]` 条目：
     有真实源码就用真实源码，没有就先放一个空壳占位（满足依赖图解析）；
  2. `cargo build --release --offline`；
  3. 从编译/解析报错里认出“这个包需要真实源码”，去 GitHub 取；
  4. 重复 2-3，直到构建通过。

用法:
    python3 scripts/build-darklua-offline.py [--max-rounds 120]
"""
from __future__ import annotations

import importlib.util
import json
import os
import tomllib
import re
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DARKLUA = ROOT / "IKRX" / "darklua-main"
RUST_BIN = ROOT / "IKRX" / ".toolchains" / "rust-1.88.0" / "bin"

spec = importlib.util.spec_from_file_location("vendor", Path(__file__).with_name("vendor-darklua-deps.py"))
vendor = importlib.util.module_from_spec(spec)
spec.loader.exec_module(vendor)

# 这些包只在别的平台上编译，Linux 构建只需要它们“能被解析”（feature 齐全）
PLATFORM_ONLY = re.compile(
    r"^(windows[-_]|winapi|wasm-bindgen|web-sys$|js-sys$|objc2|block2$|dispatch2$|wasi|"
    r"wit-bindgen|r-efi$|fsevent-sys$|kqueue|core-foundation|security-framework)")

MISSING_PATTERNS = [
    r"depends on `([A-Za-z0-9_-]+)` with feature",
    r"failed to select a version for `([A-Za-z0-9_-]+)`",
    r"failed to select a version for the requirement `([A-Za-z0-9_-]+)",
    r"can't find crate for `([A-Za-z0-9_-]+)`",
    r"no matching package named `([A-Za-z0-9_-]+)`",
    r"failed to load manifest for dependency `([A-Za-z0-9_-]+)`",
    r"unresolved import `([A-Za-z0-9_]+)`",
]


def lock_packages() -> list[tuple[str, str]]:
    spec = DARKLUA / "Cargo.lock.spec"
    text = (spec if spec.exists() else DARKLUA / "Cargo.lock").read_text()
    return [(n, v) for n, v in re.findall(
        r'\[\[package\]\]\nname = "([^"]+)"\nversion = "([^"]+)"', text)
        if not (n == "darklua" and v == "0.19.0")]


DEV_TABLES = re.compile(r"^\[\[(bench|test|example)\]\]$")
DEV_SECTION_START = re.compile(r"^\[(dev-dependencies|dev_dependencies)\]$")


def prune_manifest(text: str) -> str:
    """去掉 dev-dependencies / bench / test / example：
    只编二进制，这些依赖不参与链接，去掉后能省掉几十个 crate 的解析。"""
    out, skip_table = [], False
    for line in text.splitlines():
        stripped = line.strip()
        if stripped.startswith("[") and stripped.endswith("]"):
            skip_table = bool(DEV_TABLES.match(stripped) or DEV_SECTION_START.match(stripped))
            if skip_table:
                continue
        if skip_table:
            continue
        out.append(line)
    return "\n".join(out) + "\n"


def path_version(path: Path) -> str | None:
    try:
        data = tomllib.loads((path / "Cargo.toml").read_text(errors="ignore"))
    except Exception:
        return None
    ver = (data.get("package") or {}).get("version")
    if isinstance(ver, dict):
        return None
    return ver


EXTRAS_FILE = vendor.SRC / "extra-stubs.json"


def load_extras() -> dict[str, str]:
    if EXTRAS_FILE.exists():
        return json.loads(EXTRAS_FILE.read_text())
    return {}


def requirement_of(crate: str) -> str | None:
    """在所有真实 Cargo.toml 里找这个 crate 的版本要求。"""
    pat = re.compile(r'^\s*' + re.escape(crate) + r'\s*=\s*(?:"([^"]+)"|\{[^}]*version\s*=\s*"([^"]+)")', re.M)
    for d in vendor.SRC.iterdir():
        if not d.is_dir() or d.name == "_stubs":
            continue
        for m in d.rglob("Cargo.toml"):
            hit = pat.search(m.read_text(errors="ignore"))
            if hit:
                return hit.group(1) or hit.group(2)
    return None


def write_patch(index: dict) -> int:
    """写入 [patch.crates-io]；返回仍在使用占位包的个数。"""
    pkgs = lock_packages()
    by_name: dict[str, Path] = {}
    for (n, _v), p in index.items():
        by_name.setdefault(n, p)          # 精确版本缺失时的退路
    entries, used, stubbed = [], set(), 0
    used_paths: set[str] = set()
    used_identities: set[tuple[str, str]] = set()
    for name, version in pkgs:
        path = index.get((name, version)) or by_name.get(name)
        if not path:
            path = vendor.make_stub(name, version)
            stubbed += 1
        identity = (name, path_version(Path(path)) or version)
        if str(path) in used_paths or identity in used_identities:
            stubbed += 1
            continue
        used_paths.add(str(path))
        used_identities.add(identity)
        key = re.sub(r"[^A-Za-z0-9_]", "_", f"p_{name}_{version.replace('.', '_')}")
        while key in used:
            key += "_x"
        used.add(key)
        entries.append(f'{key} = {{ path = "{path}", package = "{name}" }}')
    extras = load_extras()
    for name, path in extras.items():
        key = re.sub(r"[^A-Za-z0-9_]", "_", f"x_{name}")
        if key not in used:
            used.add(key)
            entries.append(f'{key} = {{ path = "{path}", package = "{name}" }}')

    manifest = DARKLUA / "Cargo.toml"
    text = manifest.read_text()
    if "[patch.crates-io]" in text:
        text = text.split("\n[patch.crates-io]")[0].rstrip() + "\n"
    text = prune_manifest(text)
    manifest.write_text(text + "\n[patch.crates-io]\n" + "\n".join(entries) + "\n")
    return stubbed


def cargo_build() -> tuple[bool, str]:
    """允许依赖版本漂移：构建时把锁文件移开，让 cargo 只按 patch 解析。"""
    env = dict(os.environ)
    env["PATH"] = f"{RUST_BIN}:{env['PATH']}"
    lock = DARKLUA / "Cargo.lock"
    aside = DARKLUA / "Cargo.lock.build"
    if lock.exists():
        lock.rename(aside)
    try:
        proc = subprocess.run(["cargo", "build", "--release", "--offline", "--bin", "darklua"],
                              cwd=DARKLUA, capture_output=True, text=True, env=env)
        return proc.returncode == 0, proc.stderr + proc.stdout
    finally:
        if lock.exists():
            lock.unlink()
        if aside.exists():
            aside.rename(lock)


def fetch(name: str, version: str) -> Path | None:
    for repo in vendor.search_repos(name)[:6]:
        for ref in vendor.matching_refs(vendor.repo_tags(repo), name, version, repo):
            path = vendor.install(repo, ref, name, version)
            if path:
                print(f"    + {repo}@{ref} -> {path}", flush=True)
                return path
    for repo in vendor.search_repos(name)[:2]:
        path = vendor.install_from_history(repo, name, version)
        if path:
            print(f"    + {repo}@history:{version} -> {path}", flush=True)
            return path
    return None


def main() -> int:
    rounds = int(sys.argv[sys.argv.index("--max-rounds") + 1]) if "--max-rounds" in sys.argv else 120
    index = vendor.build_index()
    log: list[dict] = []

    for rnd in range(1, rounds + 1):
        stubbed = write_patch(index)
        print(f"\n=== round {rnd}: 真实源码 {len(index)} 个 / 占位 {stubbed} 个", flush=True)
        ok, out = cargo_build()
        if ok:
            print("[build] 成功", flush=True)
            return 0
        # 占位包缺 feature：补上再解析（平台专用包在 Linux 上不会被编译）
        mf = re.search(r"depends on `([A-Za-z0-9_-]+)` with feature `([^`]+)` but `[^`]+` does not have that feature", out)
        if mf and PLATFORM_ONLY.match(mf.group(1)) and not index.get(
                (mf.group(1), next((v for n, v in lock_packages() if n == mf.group(1)), ""))):
            name, feature = mf.group(1), mf.group(2)
            versions = [v for n, v in lock_packages() if n == name]
            if not versions:
                versions = [p.name[len(name) + 1:] for p in (vendor.SRC / "_stubs").glob(f"{name}-*") if p.is_dir()]
            changed = False
            for ver in versions:
                stub_dir = vendor.SRC / "_stubs" / f"{name}-{ver}"
                before = (stub_dir / "Cargo.toml").read_text() if (stub_dir / "Cargo.toml").exists() else ""
                vendor.make_stub(name, ver)
                vendor.add_stub_features(name, ver, [feature])
                after = (stub_dir / "Cargo.toml").read_text()
                changed |= before != after
            print(f"[build] 占位包补 feature: {name} += {feature}", flush=True)
            if not changed:
                print(f"[build] {name} 已有 feature {feature}，仍然解析失败，停止", flush=True)
                return 1
            continue

        # Cargo.lock 里没有、但依赖图要求的包（多半是别的平台的依赖）：造一个占位
        mx = re.search(r"no matching package named `([A-Za-z0-9_-]+)` found", out)
        if mx:
            name = mx.group(1)
            req = requirement_of(name) or "0.0.0"
            base = re.sub(r"^[\^~=<>\s]*", "", req.split(",")[0]).strip() or "0.0.0"
            parts = (base.split(".") + ["0", "0"])[:3]
            ver = ".".join(p if p.isdigit() else "0" for p in parts)
            path = vendor.make_stub(name, ver)
            extras = load_extras()
            extras[name] = str(path)
            EXTRAS_FILE.write_text(json.dumps(extras, indent=1))
            print(f"[build] 额外占位: {name} {ver} (要求 {req})", flush=True)
            continue

        target = None
        for pat in MISSING_PATTERNS:
            m = re.search(pat, out)
            if m:
                name = m.group(1)
                if name != "darklua":
                    target = name
                    break
        if not target:
            print("[build] 无法从报错中定位缺失包，最后 25 行：\n" + "\n".join(out.splitlines()[-25:]), flush=True)
            return 1
        versions = [v for n, v in lock_packages() if n == target]
        if not versions:
            print(f"[build] 报错提到的 {target} 不在 Cargo.lock 里", flush=True)
            return 1
        # 同名多版本时，挑还没取到真实源码的那个
        pending = [v for v in versions if (target, v) not in index]
        if not pending:
            print(f"[build] {target} 的所有版本都已就绪仍报错，停止", flush=True)
            return 1
        version = pending[0]
        print(f"[build] 需要真实源码: {target} {version}", flush=True)
        path = fetch(target, version)
        if path is None:
            print(f"[build] 取不到 {target} {version}，停止", flush=True)
            return 1
        index[(target, version)] = path
        # 同一次下载可能顺带满足别的包（monorepo）
        rel = path.relative_to(vendor.SRC)
        ref_dir = vendor.SRC / rel.parts[0] / rel.parts[1]
        for k, p2 in vendor.scan_tree(ref_dir).items():
            index.setdefault(k, p2)
        log.append({"crate": target, "version": version, "path": str(path)})
        Path("/tmp/darklua-build-log.json").write_text(json.dumps(log, indent=1))

    print("[build] 达到最大轮数仍未成功", flush=True)
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
