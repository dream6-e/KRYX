# KRYX 混淆例子（print.lua）

本分支是一个**空分支**：只放例子文件，不含 `main` 里的工具链大包（dotnet-sdk 分卷、环境.zip 等）。

## 文件

| 文件 | 说明 | 体积 |
|---|---|---|
| `print.lua` | 混淆前的明文输入 | 557 B |
| `print.obfuscated.lua` | **default 模式**混淆产物 | 89,438 B（161×） |
| `print.obfuscated.MB.lua` | **MB 模式**混淆产物 | 50,085 B（90×） |
| `README.md` | 本说明 | — |

## 生成方式

```bash
kryvex-simple print.lua          # → obfuscated.lua（default 模式）
kryvex-simple print.lua MB       # → obfuscated.lua（MB 模式）
```

构建：`KRYX version2`，`cargo build --release`。

## 本版包含的改动

1. **等价性能优化**（不改变判定结果）：`map_string` 反向计数索引、`dump.rs` 常量池下标索引、两处正则改 `LazyLock`。
2. **文件拆分**：`Generator.rs` 拆出 `Generator/chacha_layer.rs`，`Generator/impl_generator.rs` 拆出
   `Generator/impl_generator/build_internal.rs`，并做了纯空白断行（原先 2.6 万 / 3.4 万字符的单行已消除）。
3. **壳启动段改为普通调用**：`nw["select"]` / `nw["setfenv"]` / `nw["getfenv"]` 三处取值改为直接引用
   `select` / `setfenv` / `getfenv`。保留 `Qs["setfenv"] = zU` 这类**表键写入**——那不是调用，
   而是 VM 虚拟全局表的定义方式，改成普通赋值会让 shim 失效。
4. **payload 不再直接赋值**，改为随机下标的嵌套表 + 恒真/恒假条件写入：

   ```lua
   -- 旧
   local KT = ([=[KRYVEX…]=])

   -- 新
   local VP,VL = <随机数字1>, <随机数字2>
   local KT = {[VP]={[VL]=nil}}
   if <恒真条件> or <恒假条件> then
       KT[VP][VL] = ([=[KRYVEX…]=])
   end
   ```

   后续两处使用相应改为 `KT[VP][VL]`。随机数字本身由项目的数值混淆器生成，所以键与条件在产物里
   都表现为解码调用；`if` 的第一个分支恒真、第二个恒假，`or` 短路后必定执行赋值。
   只影响 default 模式（MB 模式的 payload 走随附二进制，文本层没有这个字面量）。

## 已验证

- 用 Luau 分别执行明文与两份产物，**stdout / stderr / 退出码逐字节一致**。
- `cargo test --release`：102 passed / 0 failed。
- `test/` 全量回归（20 用例 × default/MB）：**18 PASS / 2 DIFF / 0 FAIL**（2 个 DIFF 是 benchmark 自计时输出）。
- 压测：18 文件 × 25 轮 × 2 模式，同一二进制重复产物逐字节一致 → **default 450/450、MB 450/450**。
- 产物里 payload 表变量的所有代码引用均为 `KT[VP][VL]` 下标形式，无裸引用残留。

同一输入每次生成的产物**不完全相同**（壳内随机名与随机布局，当前版本没有 `--seed`），
所以上面这两份是某一次运行的快照。
