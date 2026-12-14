# 例子

| 文件 | 内容 |
|---|---|
| `demo.lua` | 源码：闭包计数器、变长参数、方法链、带洞的表 |
| `demo.obfuscated.lua` | 用 `ib2 obfuscate examples/demo.lua --seed 7` 生成（12,984 B，单行，已过 base86 + minify，零转义） |
| `demo_cflow.lua` | 同上，另包在 `IB_MAX_CFLOW_START/END` 之间（触发 TestSpam + Bounce） |
| `demo_cflow.obfuscated.lua` | 用 `ib2 obfuscate examples/demo_cflow.lua --seed 7` 生成（12,244 B，单行，零转义） |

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

固定 `--seed` 时产物逐字节可复现；换种子会得到不同的 opcode 映射、变异选择、跳转布局，以及**不同的 base86 字母表**（86 个符号的位置每轮重新洗牌），但运行结果一致。不给 `--seed` 时每次运行都会取一个新的随机种子。

## 源码压缩（`ib2 minify`）

| 文件 | 说明 |
|---|---|
| `minify.input.lua` | 638 B 的原始程序：注释、无用的 `local`、从没调用过的函数 |
| `minify.output.lua` | 255 B，**一行**，变量名 1-2 字母 |

```console
$ target/release/ib2 minify examples/minify.input.lua /tmp/out.lua --verbose
638 -> 255 bytes (60.0% smaller), 1 lines, longest 255 bytes
locals=10 dropped_locals=1 dropped_functions=1 pool=698 overflow=0
```

输出（换行只是为了排版，实际文件只有一行）：

```lua
local a=0 local function b(c)local d=c*2 return d+a end local e={"hello","hi"}for f,g in
ipairs(e)do local h=g..", world"print(h,b(#g))end local i={n=0}function i:add(j)self.n=self.n+j
return self end print(i:add(3):add(4).n)print(("x"):rep(3),#{1,nil,3})
```

`total`→`a`、`helper`→`b`、`amount`→`c`、`accumulator`→`i`、`value`→`j`；`unused_counter`
和 `never_called` 整条语句消失；`ipairs` 和 `self` 保持原样（前者是全局，后者是方法隐式参数）。
