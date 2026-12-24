# KRX

本仓库包含 Lua 混淆相关的工具与素材：

| 路径 | 内容 |
|---|---|
| [`Prometheus-Rust/`](Prometheus-Rust) | **Prom-Rust**（[prostone4/Prometheus-Rust](https://github.com/prostone4/Prometheus-Rust)）的完整复制：Rust 版 Prometheus Lua 混淆器，支持 Lua 5.1 与 Luau |
| [`examples/medium/`](examples/medium) | `Medium` 预设混淆示例：原始脚本 + Lua 5.1 / Luau 双目标产物 + 复现命令 + 哈希 |
| [`examples/vm/`](examples/vm) | 根目录 `vm.lua` 的 `Medium` Luau 混淆产物与复现命令 |
| [`环境/`](环境) | Lua 5.1.5、Luau 0.735 运行时（含源码）与 Rust 引导脚本 |
| [`Luraph15.2_详细逆向分析报告.md`](Luraph15.2_详细逆向分析报告.md) | Luraph 15.2 逆向分析 |
| `ironbrew-2-master.zip` | IronBrew 混淆器参考源码包 |

## 快速开始

```bash
source Prometheus-Rust/scripts/env.sh

Prometheus-Rust/src/target/release/leakD-rs \
    --preset Strong --seed 42 --Lua51 --out out.lua input.lua

lua5.1 out.lua      # 或者 luau out.luau（--LuaU 目标）
# 现成的 Medium 例子：examples/medium/{input.lua, script.medium.lua, script.medium.luau}
bash Prometheus-Rust/scripts/verify.sh   # 编译 + 48 项端到端测试
```

环境是怎么部署的（版本、离线依赖的处理方式、验证结果）见
[`ENVIRONMENT.md`](ENVIRONMENT.md)。

> Prom-Rust 基于 Elias Oelschner 的 Prometheus：<https://github.com/prometheus-lua/Prometheus>
