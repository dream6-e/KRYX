# ib2-rust

一个纯 Rust 的 IronBrew2 移植：把 Lua 5.1 字节码重新编码成自定义字节流，并生成一个在标准 Lua 5.1 上自解压、自解释的 VM。

- 不依赖 .NET / LuaJIT / luasrcdiet
- 字节码压缩是**内嵌在混淆器里的 Rust 模块**（`src/compress.rs`），不再是原来那套 Lua 侧 LZW
- 按你的要求，**XOR 与 LZW 两条路径都没有移植**

```bash
cargo build --release

# 编译 + 混淆（编译这一步调用系统 luac5.1，和上游一致）
target/release/ib2 obfuscate input.lua output.lua --seed 7 --verbose

# 压缩源码（变量名 1-2 字母、输出一行）
target/release/ib2 minify input.lua output.lua --verbose

# 直接吃 luac 产物
target/release/ib2 chunk input.luac output.lua

# 自检
target/release/ib2 roundtrip input.luac      # 与 luac 逐字节一致
target/release/ib2 disasm    input.luac      # Lua 5.1 反汇编
target/release/ib2 map       input.lua       # vindex 映射 + 变异后的指令
tools/compare-tests.sh /tmp/ib2-ref/Tests    # 原程序 vs 混淆后程序的输出对比
tools/minify-tests.sh  /tmp/ib2-ref/Tests    # 原程序 vs 压缩后程序的输出对比
```

## 流水线

```
source.lua ──luac5.1──▶ Lua 5.1 chunk ──▶ Proto ──▶ 控制流 (TestFlip/Bounce/TestSpam)
        ──▶ 虚拟 opcode 规划 (IsUsed → 变异 → 洗牌 → VIndex)
        ──▶ 操作数改写 (Mutate) ──▶ IronBrew 字节流 ──▶ pack7+字母表压缩
        ──▶ 生成 Lua：VMP1 + 反序列化器 + 二分派发树 + VMP2/VMP3
        ──▶ minify（最后一步：死代码/1-2 字母改名/单行）
```

上游 `Generator.GenerateVM` 的顺序被逐条保留（`src/vmgen.rs` 顶部有注释）。

## 模块

| 文件 | 对应上游 | 说明 |
|---|---|---|
| `src/chunk.rs` | `Deserializer.cs` | Lua 5.1 chunk 读写，26/26 逐字节往返（含 `SETLIST C==0` 续接字） |
| `src/ir.rs` | `Chunk.cs` | 扁平指令 arena，跳转用 label 而非 sBx |
| `src/opcodes.rs` | `Enums.cs` / `lopcodes.h` | 42 个 opcode（38 个官方 + 4 个 IronBrew 自定义） |
| `src/generated.rs` | `Opcodes/*.cs` | 114 个 `VOpcode` 的谓词 / `Mutate` / Lua 片段，由 `tools/gen_ops.py` 生成 |
| `src/cflow.rs` | `Control Flow/` | TestFlip、Bounce、TestSpam、标记消除 |
| `src/context.rs` | `ObfuscationContext.cs` | 打乱的 chunk/instruction 步骤、常量类型置换 |
| `src/rng.rs` | `System.Random` | .NET 兼容随机数（含 knockout 向量测试） |
| `src/serializer.rs` | `Bytecode Library/Bytecode/Serializer.cs` | IronBrew 字节流，去掉了 XOR |
| `src/compress.rs` | （替换 LZW） | Rust 侧 7-bit 打包 + 126 符号字母表，附带 Lua 解压器 |
| `src/vmgen.rs` | `Generator.cs` | 虚拟 opcode 规划 + VM 文本生成 |
| `src/vmstrings.rs` | `VMStrings.cs` | Lua 侧 VM 模板 |
| `src/minify/` | `luasrcdiet --maximum` | 流水线最后一步：死代码、1-2 字母改名、单行（见下） |
| `src/obfuscator.rs` | `IB2.cs` | 整条流水线 |

## 源码压缩器（`minify`，混淆的最后一步）

`obfuscate` / `chunk` 生成的 Lua **一定**会走一遍它（对应上游流水线最后的 `luasrcdiet --maximum`，这里是进程内的 Rust 实现）：

```
19760 -> 14855 bytes after minify      # demo.lua，--seed 7
```

`--no-minify` 是唯一的关闭开关，只为调试方便（也会保留 watermark 注释 —— 水印是 Lua 注释，正常路径下会被这条流水线去掉）。

它本身是独立的纯 Rust 模块 `src/minify/`（不依赖 luac、不调用任何外部程序），也能单独用：

```bash
target/release/ib2 minify input.lua output.lua --verbose
```

| 文件 | 作用 |
|---|---|
| `lexer.rs` | Lua 5.1 词法：注释、短/长字符串（`[==[…]==]`）、数字规范化（`0x10`/`1.6e1`） |
| `scope.rs` | 静态作用域绑定：块、`repeat … until`、`for`、方法 `self`、以及 `local` 初始化的特殊规则 |
| `dead.rs` | 字节码级死存储消除（保留原寄存器文件） |
| `printer.rs` | 最少分隔符输出，一条语句一行、整文件一行 |

要做的三件事：

1. **死代码** —— 从不被读取的 `local`（初始化只能是字面量/表/函数体，不能有调用或运算）以及文件内从未调用的全局 `function f()`。
2. **改名** —— 每个 **局部** 变量按首次出现顺序取 `a`…`z`、`aa`…`zz`（共 702 个）。全局变量保持原名：它可能被 `_G`、`getfenv`、`loadstring` 或别的 chunk 按名字取到，改名就不再等价。
3. **排版** —— 去掉注释、所有可省的空格和语句间的 `;`，输出**一行**。

### 三个容易写错的地方

- **`local` 初始化看不到自己**。Lua 5.1 的 `localstat` 先解析初始化表达式，再 `adjustlocalvars`：`local f = 1 local f = function() return f end` 里函数体读到的是**上一个** `f`；只有 `local function f()` 才是递归形式。写反了会静默改语义。
- **方法名不是变量**。`function mt:__index()` 里 `__index` 是表键，`self` 是由 `:` 隐式声明的参数，两者都不能改名。
- **删掉一条语句可能把前后粘起来**。`print(x)` 与下一条以 `(` 开头的语句之间原本没有 `;` 也行，但如果中间那条被删了，`print(x)(g)()` 就成了另一次调用 —— 这种位置会显式补一个 `;`。

### 寄存器文件

删掉 `local unused = 1` 会让它之后的每个局部变量在 Lua 5.1 里前移一个寄存器槽，所有 `A` 操作数随之改变。所以 `--chunk-out` 走的是：改过文本 → `luac` 重新编译 → 把**原 chunk 的 `max_stack` 嫁接回去** → 再删死存储（`dead.rs`）。留下的指令与原来逐位相同，只是死写入不再发生。

## 压缩器（替换 LZW）

要求是"用 Rust 的压缩器，直接作为模块内嵌"。约束是输出必须能在**裸 Lua 5.1** 上自解压（没有 FFI、没有 `require`、没有位运算库）。

两级：

1. **字母表重映射** —— 统计字节频率，取最高频的 126 个值映射到码 `0..125`，码 `126` 是转义前缀（`126, hi, lo`）。于是所有码都 `< 128`。126 字节的字母表以一段 Lua 字符串常量下发。
2. **7-bit 打包** —— 8 个码（8×7=56 bit）打成 7 字节。

`pack7`/`unpack7`/`Alphabet` 都是普通 Rust 代码，Lua 侧只有一个固定的 20 行解压器。Lua 5.1 的 double 只有 53 位尾数，所以解压时把 56 位拆成两个 ≤28 位的字（这也是第一版 `2^28` 溢出的修正）。

## 与上游的偏差（全部有意为之）

1. **XOR 移除** —— 不实现 `PrimaryXorKey` 对字节流的异或，`XOR_KEY` 占位符替换为 `0`，Lua 模板因此保持与上游一致而该环节消失。
2. **LZW 移除** —— 换成本仓库的 `compress.rs`。
3. **SuperOperator 未实现** —— `--superoperators` 相关选项在 CLI 里直接拒绝并给出原因：上游的折叠 pass 需要完整复刻 `FoldAdditionalSuperOperators` 的 80/10 窗口回溯，半实现会产出"看起来能跑"的错误代码。它只影响体积，不影响语义。
4. **`TestSpam` 的控制流保证** —— 上游把垃圾跳转指向 `Instructions[Random.Next(0, i-2)]`，而那些跳转**是可达的**（Lua 5.1 的比较指令在条件与 `A` 不符时会跳过下一条，于是 `cmp; JMP correct; JMP junk` 里的 `JMP junk` 真会执行），这也是原版偶尔产出"靠运气才能跑"的字节码、以及 `Random.Next(0, n)` 在 `n<=0` 时直接抛异常的原因。这里保留克隆/递归增长的形状，但改为显式 `JMP true_target` / `JMP fall_through` 终止，垃圾放在终止之后，永不执行。
5. **Inlining 未实现** —— `IB_INLINING_START` 需要 `Chunk.Rebase`（按 opcode 分类重写整段寄存器），同上，宁可不做也不做错。
6. **Lua 侧 XOR 回退修正** —— 上游在缺少 `bit` 库时的 `BitXOR` 回退只处理"两个操作数都为正"的情况，`bxor(0,4)` 返回 0，导致所有 `gBits*` 读者解出垃圾。这里保留 `bit` 快速路径，回退改成完整实现。
7. **`Deserialize` 的收尾** —— 上游只在打乱后 `StringTable` 恰好排最后时才写出 `return Chunk;end;`，其余情况生成的 Lua 根本无法解析。这里无条件写出。
8. **`NEWTABLE` 预分配数组部分** —— 上游写 `{}`，`#{1,nil,3,4,nil,6}` 从 6 变成 6/4 不定的错值。这里按 `fb2int(B)` 预分配（先填非 nil 再清空，让 `sizearray` 落在正确位置）。
9. **`SETLIST` 写回顺序** —— 上游用 `table.insert` 追加，既忽略 `C` 里的块号又把空洞吞掉；这里按 Lua 语义倒序写入 `T[(C-1)*50 + i]`。
10. **`OpClosure` 伪指令** —— `CLOSURE` 后面的 upvalue 伪指令（`MOVE`/`GETUPVAL`）不参与变异，否则闭包捕获会被误判成 upvalue 读取。
11. **最后一步 `minify`** —— 上游用外部 `luasrcdiet --maximum`；这里换成进程内的 `src/minify/`，且**无条件执行**（`--no-minify` 仅用于调试）。水印 `--[[ IronBrew:tm: ... ]]` 是注释，因此正常路径下不再出现在输出里。
12. **`PreserveLineInfo`** —— 上游 `VMP2_LI`/`VMP3_LI` 读 `Chunk[7]`（表里只有 4 项）且引用未定义的 `Const`，本来就不可能工作。这里实现了自己的一版。

## 例子

`examples/` 里有两个可直接对比的例子（原程序 + 混淆结果，都用 `--seed 7` 生成）：

| 文件 | 说明 |
|---|---|
| `demo.lua` → `demo.obfuscated.lua` | 闭包计数器、变长参数、方法链、带洞的表；747 B → 14,855 B（单行） |
| `demo_cflow.lua` → `demo_cflow.obfuscated.lua` | 同一个程序包在 `IB_MAX_CFLOW_START/END` 之间，触发 TestSpam + Bounce；961 B → 15,008 B（单行） |

两个都能直接用 `lua examples/demo.obfuscated.lua` 跑，输出与未混淆版本逐字一致。

## 验证

```
cargo test --release
```

- `compress`：`pack7` 全部长度、256 值循环、高熵数据、指令流往返
- `rng`：对齐 real .NET `Random` 的 knockout 序列
- `lua`：Lua 字面量转义的前缀无关性
- `tests/end_to_end.rs`：17 组程序（闭包/多级 upvalue/变长参数/比较/带洞的表/数值 for/泛型 for/方法调用/多返回值/字符串/repeat+while）逐个编译→混淆→在 Lua 5.1 下比对 stdout；另有确定性、可解析性、控制流标记（4 个种子）、以及“混淆输出必须是单行、无注释且仍能跑”的专项回归（`obfuscated_output_is_always_minified`）
- `minify`：39 个单元测试（词法/作用域/死存储/排版）+ 5 个端到端测试（逐例比对 stdout，名字必须是 1-2 字母，压缩后的 chunk 仍可运行）

`tools/compare-tests.sh <dir>` 对整目录做同样的比对。在 IronBrew 自带的 `Tests/` 上（排除文档里说明过的 6 个非有效 oracle 用例）：

- **16/20 语义完全一致**
- 4 个差异全部是**计时输出**的 `CPU seconds:` 数值，以及 `error` 用例里错误回溯的文件名/行号（VM 是解释执行，必然和原生字节码速度不同）
- `#{1,nil,3,4,nil,6}` 这类依赖数组预分配的空洞表长度，是与上游不同的"更正确"结果（见偏差 7）

## 已知限制

- `--lines`（PreserveLineInfo）与 `--compress` 的组合会被拒绝：两处都需要从压缩流里读数据，尚未对照参考实现验证过。
- 错误回溯不再是原始行号，而是 VM 内部位置（上游也是如此）。
- `minify` 的输出只有一行，所以运行时错误的行号必然是 1（`error()` 的文本不受影响）。`--chunk-out` 出来的 chunk 里每条指令仍带原行号。
- `minify` 只压源码，不做字符串加密/常量池重排；那些是混淆器（`obfuscate`）的事。
- 逐字节对齐上游输出不可能：上游有 14 处未播种的 `new Random()`。本移植用 `--seed` 保证自身可重现。
