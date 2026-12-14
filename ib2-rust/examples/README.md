# 例子

| 文件 | 内容 |
|---|---|
| `demo.lua` | 源码：闭包计数器、变长参数、方法链、带洞的表 |
| `demo.obfuscated.lua` | 用 `ib2 obfuscate examples/demo.lua --seed 7` 生成 |
| `demo_cflow.lua` | 同上，另包在 `IB_MAX_CFLOW_START/END` 之间（触发 TestSpam + Bounce） |
| `demo_cflow.obfuscated.lua` | 用 `ib2 obfuscate examples/demo_cflow.lua --seed 7` 生成 |

复现：

```bash
cargo build --release
cd examples
../target/release/ib2 obfuscate demo.lua demo.obfuscated.lua --seed 7
../target/release/ib2 obfuscate demo_cflow.lua demo_cflow.obfuscated.lua --seed 7

lua demo.lua                    # counter:  11  16  17
lua demo.obfuscated.lua         # 同上，逐字一致
lua demo_cflow.lua              # comparisons: 2358
lua demo_cflow.obfuscated.lua   # 同上
```

`demo_cflow.lua` 里给 `IB_MAX_CFLOW_START/END` 预置了空函数，这样**未混淆时也能直接跑**；
混淆器会把这两个 `GETGLOBAL` + `CALL` 改写成 `MOVE 0 0`，标记本身不会留在产物里。

固定 `--seed` 时产物逐字节可复现；换种子会得到不同的 opcode 映射、变异选择和跳转布局，但运行结果一致。
