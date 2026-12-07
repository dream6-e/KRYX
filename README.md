# KRX

仓库里目前以压缩包形式存放两个项目：

| 文件 | 内容 |
|---|---|
| `IKRX.zip` | IronBrew2 2.7.0（C# / .NET 的 Lua 5.1 混淆器）+ darklua + vendored Lua 5.1.5 / Luau 0.735 |
| `KRYX.zip` | KRYX（Rust 版混淆器，环境说明见包内 `环境部署.md`） |

## 在 .NET 8 上运行 IKRX

```bash
bash scripts/setup-dotnet8.sh    # 用仓库里分卷的 SDK tarball 装 .NET 8.0.428 到 ~/.dotnet
bash scripts/build-ikrx.sh       # 解包 IKRX.zip -> 迁到 net8.0 -> dotnet build -c Release
bash scripts/run-ikrx.sh IKRX/Tests/print.lua   # 混淆单个文件，产出 print.obf.lua
bash scripts/verify-ikrx.sh      # 22 个测试用例全量回归（源文件输出 vs 混淆产物输出）
bash scripts/build-darklua.sh    # 可选：离线重建 darklua（默认用 IKRX/darklua-bin/darklua）
```

`IKRX/` 已解包入库，可以直接浏览；混淆示例见 **[`sample/`](sample/)**（`demo.lua` → `demo.obf.lua`）。

详细说明、改动点与验收结果见 **[DEPLOY.md](DEPLOY.md)**。
