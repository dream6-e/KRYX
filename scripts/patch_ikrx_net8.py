#!/usr/bin/env python3
"""把 IKRX（IronBrew2）的两个工程从 netcoreapp3.1 迁到 net8.0。

改动仅限目标框架与一个已被 .NET 8 共享框架内置的包引用：
  * IronBrew2.csproj        : netcoreapp3.1 -> net8.0
  * IronBrew2 CLI.csproj    : netcoreapp3.1 -> net8.0
  * 删除 System.Text.Encoding.CodePages 4.6.0-preview 的 PackageReference
    （net8.0 的 Microsoft.NETCore.App 已自带该程序集，删掉后无需连 nuget.org）

脚本是幂等的，重复执行不会产生额外改动。
"""
import re
import sys
from pathlib import Path


def patch(path: Path) -> bool:
    if not path.is_file():
        print(f"[patch] !! 缺少 {path}", file=sys.stderr)
        return False
    raw = path.read_text(encoding="utf-8-sig")
    new = raw.replace("<TargetFramework>netcoreapp3.1</TargetFramework>",
                      "<TargetFramework>net8.0</TargetFramework>")
    new = re.sub(r"[ \t]*<ItemGroup>\s*<PackageReference Include=\"System\.Text\.Encoding\.CodePages\""
                 r"[^>]*/>\s*</ItemGroup>\n?", "", new)
    if new != raw:
        path.write_text(new, encoding="utf-8")
        print(f"[patch] 已修改 {path.relative_to(path.parents[1])}")
    else:
        print(f"[patch] 无需修改 {path.relative_to(path.parents[1])}")
    return True


def main() -> int:
    root = Path(sys.argv[1] if len(sys.argv) > 1 else "IKRX").resolve()
    ok = patch(root / "IronBrew2" / "IronBrew2.csproj")
    ok &= patch(root / "IronBrew2 CLI" / "IronBrew2 CLI.csproj")
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
