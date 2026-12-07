#!/usr/bin/env python3
"""在 crates.io 不可达的环境里，为 darklua 0.19.0 从 GitHub 取回全部依赖源码。

原理
----
1. 解析 `Cargo.lock` 得到 (crate, version) 清单；
2. 用 GitHub 搜索 API 找到候选仓库，再在仓库 tag 里找出版本对应的 ref
   （`v1.2.3` / `1.2.3` / `crate-1.2.3` / `crate-v1.2.3` ...）；
3. 经 `codeload.github.com` 下载 tarball 解包到 `~/.darklua-src/<owner>__<repo>/<ref>/`；
4. **扫描整棵源码树**里的 Cargo.toml，把 (name, version) 全部登记进索引
   —— monorepo（windows-rs、wasm-bindgen、rust-cli/anstyle …）一次下载可满足多个依赖；
5. 对索引里命中不了的 crate 再做一轮搜索，直到没有新进展；
6. 生成 `[patch.crates-io]` 段写回 darklua 的 Cargo.toml。

路径 patch 不需要 `.cargo-checksum.json`，并且保留 monorepo 内的 `path = "../x"`
依赖与 workspace 字段继承，所以比自己拼 directory source 稳。

用法:
    python3 scripts/vendor-darklua-deps.py [--lock PATH] [--jobs N] [--retry-misses]

产物:
    ~/.darklua-src/...          依赖源码树（在仓库外，不占快照）
    cargo 的 patch 段           写入 darklua-main/Cargo.toml（原文件备份为 .darklua.bak）
"""
from __future__ import annotations

import json
import os
import re
import subprocess
import sys
import tarfile
import time
import tomllib
import urllib.parse
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DARKLUA = ROOT / "IKRX" / "darklua-main"
SRC = Path(os.environ.get("DARKLUA_DEPS_SRC", Path.home() / ".darklua-src"))
CACHE = Path(os.environ.get("DARKLUA_DEPS_CACHE", Path.home() / ".cache/darklua-deps"))
STATE = SRC / "state.json"
SEARCH_INTERVAL = 2.6  # GitHub 搜索 API: 30 次/分钟

_last_search = 0.0

HINTS_FILE = Path(__file__).with_name("darklua-crate-hints.json")
HINTS: dict[str, str] = {}
if HINTS_FILE.exists():
    HINTS = {k: v for k, v in json.loads(HINTS_FILE.read_text()).items() if not k.startswith("_")}


def gh_api(path: str) -> object:
    key = CACHE / "api" / (re.sub(r"[^A-Za-z0-9_.-]+", "_", path)[:180] + ".json")
    key.parent.mkdir(parents=True, exist_ok=True)
    if key.exists():
        return json.loads(key.read_text())
    for attempt in range(3):
        proc = subprocess.run(["gh", "api", path], capture_output=True, text=True)
        if proc.returncode == 0:
            data = json.loads(proc.stdout)
            key.write_text(json.dumps(data))
            return data
        if attempt == 2:
            raise RuntimeError(f"gh api {path}: {proc.stderr.strip()[:200]}")
        time.sleep(15)
    return {}


def search_repos(name: str) -> list[str]:
    global _last_search
    wait = SEARCH_INTERVAL - (time.time() - _last_search)
    if wait > 0:
        time.sleep(wait)
    _last_search = time.time()
    data = gh_api("search/repositories?q=" + urllib.parse.quote(name) + "&sort=stars&per_page=10")
    scored = []
    for item in data.get("items", []):
        repo = item["name"].lower().replace("_", "-")
        crate = name.lower().replace("_", "-")
        like = 0 if crate in repo or repo in crate else 1
        scored.append((like, -item.get("stargazers_count", 0), item["full_name"]))
    scored.sort()
    repos = [full for _, _, full in scored]
    hint = HINTS.get(name)
    if hint:
        repos = [hint] + [r for r in repos if r != hint]
    return repos


def repo_tags(repo: str) -> list[str]:
    """用 git ls-remote 列 tag：不受 GitHub API 限流影响，且能拿到全部 tag。"""
    key = CACHE / "tags" / (repo.replace("/", "__") + ".txt")
    key.parent.mkdir(parents=True, exist_ok=True)
    if key.exists():
        return key.read_text().split()
    proc = subprocess.run(["git", "ls-remote", "--tags", "--refs", f"https://github.com/{repo}"],
                          capture_output=True, text=True, timeout=120)
    if proc.returncode != 0:
        return []
    tags = [line.split("refs/tags/")[-1] for line in proc.stdout.splitlines() if "refs/tags/" in line]
    key.write_text("\n".join(tags))
    return tags


def matching_refs(tags: list[str], crate: str, version: str, repo: str | None = None) -> list[str]:
    wanted = [f"v{version}", version, f"{crate}-v{version}", f"{crate}-{version}",
              f"{crate}_{version}", f"release-{version}"]
    ordered = [t for t in wanted if t in tags]
    ordered += [t for t in tags if version in t and t not in ordered]
    ordered = ordered[:6]
    if not ordered and repo:
        branch = default_branch(repo)          # 没有 tag 的仓库：直接取默认分支
        if branch:
            ordered = [branch]
    return ordered


def download_tarball(repo: str, ref: str) -> Path | None:
    """先按 tag 下载，失败再按分支名下载（有些仓库不打 tag）。"""
    for kind in ("tags", "heads"):
        out = Path("/tmp") / f"crate-{os.getpid()}-{abs(hash((repo, ref, kind))) % 10**8}.tar.gz"
        url = f"https://codeload.github.com/{repo}/tar.gz/refs/{kind}/{ref}"
        proc = subprocess.run(["curl", "-sSL", "--max-time", "180", "-o", str(out), "-w", "%{http_code}", url],
                              capture_output=True, text=True)
        if proc.returncode == 0 and proc.stdout.strip() == "200":
            return out
        out.unlink(missing_ok=True)
    return None


def default_branch(repo: str) -> str | None:
    try:
        return gh_api(f"repos/{repo}").get("default_branch")
    except Exception:
        return None


def workspace_version(manifest_path: Path) -> str | None:
    for parent in manifest_path.parents:
        cand = parent / "Cargo.toml"
        if cand == manifest_path or not cand.exists():
            continue
        try:
            ws = tomllib.loads(cand.read_text(errors="ignore")).get("workspace", {}).get("package", {})
        except Exception:
            continue
        if isinstance(ws.get("version"), str):
            return ws["version"]
    return None


def scan_tree(root: Path) -> dict[tuple[str, str], Path]:
    found: dict[tuple[str, str], Path] = {}
    for manifest in root.rglob("Cargo.toml"):
        if any(part in {"target", ".git", "node_modules"} for part in manifest.parts):
            continue
        try:
            data = tomllib.loads(manifest.read_text(errors="ignore"))
        except Exception:
            continue
        pkg = data.get("package") or {}
        name, ver = pkg.get("name"), pkg.get("version")
        if isinstance(ver, dict) and "workspace" in ver:
            ver = workspace_version(manifest)
        if isinstance(name, str) and isinstance(ver, str):
            found.setdefault((name, ver), manifest.parent)
    return found


def install(repo: str, ref: str, crate: str, version: str) -> Path | None:
    target = SRC / repo.replace("/", "__") / ref
    if not target.exists():
        tar = download_tarball(repo, ref)
        if tar is None:
            return None
        target.mkdir(parents=True, exist_ok=True)
        try:
            with tarfile.open(tar) as tf:
                members = tf.getmembers()
                root_name = members[0].name.split("/")[0]
                if hasattr(tarfile, "data_filter"):
                    tf.extractall(target, filter="data")
                else:                       # Python < 3.11.4 没有 filter 参数
                    tf.extractall(target)
        except Exception:
            subprocess.run(["rm", "-rf", str(target)])
            tar.unlink(missing_ok=True)
            return None
        tar.unlink(missing_ok=True)
        for entry in list(target.iterdir()):
            if entry.name == root_name and entry.is_dir():
                for child in entry.iterdir():
                    child.rename(target / child.name)
                entry.rmdir()
                break
    idx = scan_tree(target)
    exact = idx.get((crate, version))
    if exact is not None:
        return exact
    # 仓库里没有这个精确版本：只要有同名 crate 就先用（cargo 会按依赖方要求校验）
    for (n, _v), p in idx.items():
        if n == crate:
            return p
    return None


def add_stub_features(name: str, version: str, features: list[str]) -> None:
    """给占位包补 feature：解析阶段只要求 feature 存在，Linux 上这些包不会被编译。"""
    d = SRC / "_stubs" / f"{name}-{version}"
    manifest = d / "Cargo.toml"
    if not manifest.exists():
        make_stub(name, version)
    text = manifest.read_text()
    have = set(re.findall(r'^([A-Za-z0-9_-]+) = \[', text, re.M))
    add = [f for f in features if f not in have]
    if not add:
        return
    if "[features]" not in text:
        text += "\n[features]\ndefault = []\n"
    text += "".join(f'{f} = []\n' for f in add)
    manifest.write_text(text)


def stub_version(name: str, version: str) -> str:
    return version


def make_stub(name: str, version: str) -> Path:
    """给取不到源码的包（平台专用 / dev-only）生成空壳，仅用于满足依赖图解析。"""
    d = SRC / "_stubs" / f"{name}-{version}"
    if not (d / "Cargo.toml").exists():
        d.mkdir(parents=True, exist_ok=True)
        (d / "Cargo.toml").write_text(
            f'[package]\nname = "{name}"\nversion = "{version}"\nedition = "2015"\n\n'
            f'[lib]\npath = "lib.rs"\n\n[features]\ndefault = []\n')
        (d / "lib.rs").write_text("")
    return d


def install_from_history(repo: str, crate: str, version: str) -> Path | None:
    """仓库没有打 tag 时：clone 下来，在 Cargo.toml 的历史里找出对应版本的提交。"""
    d = CACHE / "repos" / repo.replace("/", "__")
    if not d.exists():
        d.parent.mkdir(parents=True, exist_ok=True)
        proc = subprocess.run(["git", "clone", "--quiet", "--filter=blob:none",
                               f"https://github.com/{repo}", str(d)],
                              capture_output=True, text=True, timeout=600)
        if proc.returncode != 0:
            return None
    files = subprocess.run(["git", "-C", str(d), "ls-files", "*Cargo.toml"],
                           capture_output=True, text=True).stdout.split()
    for path in files:
        commits = subprocess.run(["git", "-C", str(d), "log", "--format=%H", "-n", "300", "--", path],
                                 capture_output=True, text=True).stdout.split()
        for sha in commits:
            txt = subprocess.run(["git", "-C", str(d), "show", f"{sha}:{path}"],
                                 capture_output=True, text=True).stdout
            name = re.search(r'^name\s*=\s*"([^"]+)"', txt, re.M)
            ver = re.search(r'^version\s*=\s*"([^"]+)"', txt, re.M)
            if name and ver and name.group(1) == crate and ver.group(1) == version:
                target = SRC / repo.replace("/", "__") / sha
                if not target.exists():
                    target.mkdir(parents=True, exist_ok=True)
                    arch = subprocess.run(["git", "-C", str(d), "archive", sha],
                                          capture_output=True)
                    subprocess.run(["tar", "-x", "-C", str(target)], input=arch.stdout)
                return target / Path(path).parent
    return None


def build_index() -> dict[tuple[str, str], Path]:
    index: dict[tuple[str, str], Path] = {}
    if not SRC.exists():
        return index
    for repo_dir in SRC.iterdir():
        if not repo_dir.is_dir() or repo_dir.name == "_stubs":
            continue
        for ref_dir in repo_dir.iterdir():
            if ref_dir.is_dir():
                for k, v in scan_tree(ref_dir).items():
                    index.setdefault(k, v)
    return index


def main() -> int:
    args = sys.argv[1:]
    lock = Path(args[args.index("--lock") + 1]) if "--lock" in args else DARKLUA / "Cargo.lock"
    manifest = DARKLUA / "Cargo.toml"
    jobs = int(args[args.index("--jobs") + 1]) if "--jobs" in args else 1

    text = lock.read_text()
    pkgs = [(n, v) for n, v in re.findall(
        r"\[\[package\]\]\nname = \"([^\"]+)\"\nversion = \"([^\"]+)\"", text)
        if not (n == "darklua" and v == "0.19.0")]
    SRC.mkdir(parents=True, exist_ok=True)
    print(f"[vendor] 依赖数 {len(pkgs)}，源码目录 {SRC}", flush=True)

    index = build_index()
    missing = [p for p in pkgs if p not in index]
    print(f"[vendor] 索引已有 {len(index)} 个包，缺 {len(missing)} 个", flush=True)

    solved: dict[tuple[str, str], str] = {}
    round_no = 0
    while missing and round_no < 3:
        round_no += 1
        still: list[tuple[str, str]] = []
        for i, (name, version) in enumerate(missing, 1):
            if (name, version) in index:
                continue
            hit = None
            for repo in search_repos(name)[:5]:
                refs = matching_refs(repo_tags(repo), name, version, repo)
                for ref in refs:
                    path = install(repo, ref, name, version)
                    new = scan_tree(SRC / repo.replace("/", "__") / ref) if path else {}
                    for k, v in new.items():
                        index.setdefault(k, v)
                    if path:
                        hit = (repo, ref, path)
                        break
                if hit:
                    break
            if hit:
                repo, ref, path = hit
                solved[(name, version)] = str(path)
                print(f"[{i}/{len(missing)}] OK   {name} {version}  <- {repo}@{ref}", flush=True)
            else:
                still.append((name, version))
                print(f"[{i}/{len(missing)}] MISS {name} {version}", flush=True)
            STATE.write_text(json.dumps({"solved": {f"{k[0]} {k[1]}": v for k, v in solved.items()},
                                         "index_size": len(index)}, indent=1))
        if len(still) == len(missing):
            break
        missing = still

    entries: list[str] = []
    used: set[str] = set()
    stubbed = 0
    for name, version in pkgs:
        path = index.get((name, version))
        if not path:
            path = make_stub(name, version)
            stubbed += 1
        key = re.sub(r"[^A-Za-z0-9_]", "_", f"p_{name}_{version.replace('.', '_')}")
        while key in used:
            key += "_x"
        used.add(key)
        entries.append(f'{key} = {{ path = "{path}", package = "{name}" }}')

    orig = manifest.read_text()
    if "[patch.crates-io]" in orig:
        orig = orig.split("\n[patch.crates-io]")[0].rstrip() + "\n"
    Path(str(manifest) + ".darklua.bak").write_text(orig)
    manifest.write_text(orig + "\n[patch.crates-io]\n" + "\n".join(entries) + "\n")
    (SRC / "patch.toml").write_text("\n[patch.crates-io]\n" + "\n".join(entries) + "\n")

    unresolved = [p for p in pkgs if p not in index]
    print(f"[vendor] patch 条目 {len(entries)}/{len(pkgs)}（其中占位 {stubbed} 个）", flush=True)
    if unresolved:
        print("[vendor] 真实源码缺失: " + ", ".join(f"{n}@{v}" for n, v in unresolved), flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
