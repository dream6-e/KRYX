# KRYX 混淆例子（print.lua）

本分支是一个**空分支**：只放例子文件，不含 `main` 里的工具链大包（dotnet-sdk 分卷、环境.zip 等）。

## 文件

| 文件 | 说明 | 体积 |
|---|---|---|
| `print.lua` | 混淆前的明文输入 | 557 B |
| `print.obfuscated.lua` | **default 模式**混淆产物 | 89,066 B（160×） |
| `print.obfuscated.MB.lua` | **MB 模式**混淆产物 | 51,576 B（93×） |
| `README.md` | 本说明 | — |

## 生成方式

```bash
kryvex-simple print.lua          # → obfuscated.lua（default 模式）
kryvex-simple print.lua MB       # → obfuscated.lua（MB 模式）
```

构建：`KRYX version2`，`cargo build --release`。

## 本版包含的改动

1. **等价性能优化**（不改变判定结果）：`map_string` 反向计数索引、`dump.rs` 常量池下标索引、两处正则改 `LazyLock`。
2. **文件拆分**：`Generator.rs` 拆出 `Generator/chacha_layer.rs`，`Generator/impl_generator.rs` 拆出 `Generator/impl_generator/build_internal.rs`，并做了纯空白断行（原先 2.6 万 / 3.4 万字符的单行已消除）。
3. **壳启动段改为普通调用**：原先用环境表字符串索引取库函数

   ```lua
   local Hi = nw["select"] or r
   local SI = nw["setfenv"]
   local SM = nw["getfenv"]
   ```

   现在直接引用：

   ```lua
   local Hi = select
   local SI = setfenv
   local SM = getfenv
   ```

   保留不变的是把 shim **写入 VM 虚拟全局表**这两句（`Qs["setfenv"] = zU` / `Qs["getfenv"] = zR`）——
   那不是调用，而是键为字符串的表写入，VM 代码取全局时走 `{VENV}[k]`，改成普通赋值会让 shim 失效。

## 已验证

- 用 Luau 分别执行明文与两份产物，**stdout / stderr / 退出码逐字节一致**。
- `cargo test --release`：102 passed / 0 failed。
- `test/` 全量回归：18 PASS / 2 DIFF / 0 FAIL（2 个 DIFF 是 benchmark 自计时输出）。
- 同一输入每次生成的产物**不完全相同**（壳内随机名与随机布局，当前版本没有 `--seed`），
  所以上面这两份是某一次运行的快照。
