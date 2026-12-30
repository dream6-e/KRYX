# KRYX 混淆例子（print.lua）

本分支是一个**空分支**：只放例子文件，不含 `main` 里的工具链大包（dotnet-sdk 分卷、环境.zip 等）。

## 文件

| 文件 | 说明 | 体积 |
|---|---|---|
| `print.lua` | 混淆前的明文输入 | 557 B |
| `print.obfuscated.lua` | **default 模式**混淆产物 | 88,737 B（159×） |
| `print.obfuscated.MB.lua` | **MB 模式**混淆产物 | 50,718 B（91×） |

## 生成方式

```bash
kryvex-simple print.lua          # → obfuscated.lua（default 模式）
kryvex-simple print.lua MB       # → obfuscated.lua（MB 模式）
```

构建：`KRYX version2`，`cargo build --release`（优化 + `Generator.rs` / `impl_generator.rs` 拆分后的版本）。

## 已验证

用 Luau 分别执行明文与两份产物，**stdout / stderr / 退出码逐字节一致**：

```
nil
1
2
...
12
2026,6,6 15:24
```

同一输入每次生成的产物**不完全相同**（壳内随机名/随机布局，且当前版本没有 `--seed` 参数），
所以上面这两份是某一次运行的快照，重新生成会得到等价的另一份。
