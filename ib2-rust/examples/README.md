# 例子

| 文件 | 内容 |
|---|---|
| `demo.lua` | 源码：闭包计数器、变长参数、方法链、带洞的表 |
| `demo.obfuscated.lua` | 用 `ib2 obfuscate examples/demo.lua --seed 7` 生成（14,401 B，单行，零转义、高熵；含块级双模式分派，字母表藏在 blob 头部，没有独立的字母表字面量） |
| `demo_cflow.lua` | 同上，另包在 `IB_MAX_CFLOW_START/END` 之间（触发 TestSpam + Bounce） |
| `demo_cflow.obfuscated.lua` | 用 `ib2 obfuscate examples/demo_cflow.lua --seed 7` 生成（15,305 B，单行，零转义、高熵，含块级双模式分派） |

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

固定 `--seed` 时产物逐字节可复现；换种子会得到不同的 opcode 映射、变异选择、跳转布局，但运行结果一致。不给 `--seed` 时每次运行都会取一个新的随机种子。

每轮还会重新随机三样东西，让产物看不出结构：

- **base86 字母表** —— 86 个符号的位置重新洗牌；
- **白化参数** —— payload 编码前过 `e=m*(x+e_prev)+a (mod 256)`，`m`/`a` 每轮不同、且由字母表派生（不写进文件），把补位零摊平（熵 5.44 → 6.36 / 上限 6.43）；
- **标识符池** —— 名字在每个长度档内洗牌，所以不再是 `a b c d …`。

对照（`--seed 7`，`demo.lua`）：

```
payload 前 70 字符  白化前  0evNI0evNr;n6]f0evsp#KeEVZZOBDS}(nrZZZZZZZZO!ZZOmEc?HS,ZZZZ
                   白化后  ]<DNoKf{f)%I{|V<-4Q:B}cZvHM#Y]_T-!uJM9S:9J8.85iT%-vn7Bqa3jUQv
前 12 个 local      白化前  a b c d e f g h i j k p
                   白化后  j w r e m t g z x i c u
```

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
