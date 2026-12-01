# KRYX · Luau 加密示例分支

本分支只保留两块内容，混淆器（Rust 工程 / CLI / 测试语料 / 样例）已整棵移除：

1. **Luau 参考运行时** —— Luau 0.735 + Lua 5.1.5，含一键部署与自检脚本；
2. **自定义流加密示例** —— 运行期派发密钥 + 分量子增量解密 + 定时清空池 + 抗同进程插桩，
   纯参考实现。

## 一键部署

```bash
bash tools/setup-luau-env.sh            # 复原 + 自检（就绪时约 0.5 s）
bash tools/setup-luau-env.sh --check    # 只自检
bash tools/setup-luau-env.sh --rebuild  # 从 vendor/ 源码重编（2 核约 97 s）
```

## 目录

```
toolchains/bin/          luau / luau-compile / lua5.1 / luac5.1（已入库，直接可用）
tools/                   setup-luau-env.sh（部署+自检）· build-reference-tools.sh（重编）
                         luau_runner_main.cpp（luau 的入口，CLI 兼容环境）
vendor/luau-0.735/       Luau 0.735 源码（只用于重编参考运行时）
vendor/lua-5.1.5/        Lua 5.1.5 源码
examples/
  stream_cipher.lua          演示入口（六项断言，失败即非零退出）
  stream_cipher_core.lua     加密内核（库形态，可 require）
  key_dispatch_audit.lua     密钥派发强度审计（熵源宽度 / 敏感性 / 枚举代价）
  entropy_probe.lua          跨进程熵采样（配合审计脚本）
  attack/instrument_probe.lua 插桩面复核（同进程 9 条攻击，应全 BLOCKED）
  attack/honeypot_demo.lua   诱饵与毒化（opt-in，6 条断言：抓消费、抓不到纯读）
  portable_check.lua         受限运行时自检（缺 bit32/table.create/buffer 也能跑，Lua 5.1 可跑）
  attack/keyderiv_bruteforce.c 审计用的 C 移植（枚举 32 位种子的历史攻击）
  流加密示例.md              设计、参数、强度、插桩面、诱饵、混淆器接入（含实测数据）
Luau环境部署.md          运行时版本、验收、踩过的坑
```

## 常用命令

```bash
toolchains/bin/luau examples/stream_cipher.lua         # 跑加密示例
toolchains/bin/luau examples/key_dispatch_audit.lua    # 审计密钥派发
toolchains/bin/luau examples/attack/instrument_probe.lua  # 插桩面复核（9 条应全 BLOCKED）
toolchains/bin/luau examples/attack/honeypot_demo.lua     # 诱饵与毒化（6 条断言）
toolchains/bin/lua5.1 examples/portable_check.lua         # 受限运行时（全垫片）自检
toolchains/bin/luau-compile --null  some.lua           # 编译校验
toolchains/bin/luau-compile --text  some.lua           # 字节码反汇编
toolchains/bin/luau-compile --binary some.lua > x.bin  # 二进制字节码
```

> 混淆器（`src/`、`CLI/`、`Cargo.*`、测试语料、样例、`KRYX.zip`、dotnet SDK 分包）已从本分支删除。
> 需要旧内容可回溯 git 历史：`git show 4458f3b:KRYX.zip`。
