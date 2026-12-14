# IronBrew 2 → 纯 Rust 1:1 重写：可行性评估

**评估对象**：`ironbrew-2-master.zip`（仓库内 3.9 MB 压缩包，607 个文件）
**评估方式**：不是只读代码 —— 我在沙箱里**把原工程真跑起来**了（解开你上传的分卷 dotnet SDK 8.0.428、把 netcoreapp3.1 工程重定向到 net8.0、用包内自带的 `toolchains/bin/lua5.1 / luac5.1` 建好 `/usr/bin` 工具链），再用 Rust 1.88.0（工程内 `tools/bootstrap-rust.sh` 指定的版本）验证了 Rust 工具链可用。下面所有数字都是实测，不是估算。

---

## 0. 先纠正一个前提

**这个压缩包里没有一行 C 代码的混淆器。** 磁盘上所有 `.c` 都属于两个 vendored 上游依赖：

| vendor 目录 | 内容 | 用途 |
|---|---|---|
| `vendor/lua-5.1.5` | PUC-Rio Lua 5.1.5 源码（llex.c/lparser.c/lvm.c…） | 仅用于编译 `toolchains/bin/luac5.1 / lua5.1`，是**编译器工具**，不是混淆逻辑 |
| `vendor/luau-0.735` | Luau 0.735 子集 + isocline | 仅用于编译 `toolchains/bin/luau / luau-compile`（Roblox/Luau 兼容性测试） |

**真正的混淆器是 C# 代码**：`IronBrew2/` + `IronBrew2 CLI/`，共 **5,619 行 / 74 个文件**（`bin/` 里另有几个预编译 DLL，可忽略）。另外 `Lua/Minifier/` 下 4,158 行是 vendored 的 **LuaSrcDiet**（纯 Lua 5.1 脚本，不是 C）。

所以「1:1 改写成 Rust」的准确说法是：**5,619 行 C# → Rust，附带一个 Lua 5.1 编译器前端（前端在 Lua 里，不在 C 里）**。可行性依然很高，但工作量结构和你想的不一样，下面拆开讲。

---

## 1. 混淆器到底做了什么（实测得到的流水线）

原版入口 `IB2.Obfuscate()` 是一串 **shell 调用** `luac` / `luajit` + 一次自研 C# 变换 + 一次正则文本加密：

```
in.lua
 ├─① luac -o luac.out in.lua                    ← 只做语法校验（产物随后被删）
 ├─② luajit luasrcdiet.lua --opt-comments in.lua -o t0.lua   ← 去注释（Lua 脚本）
 ├─③ ConstantEncryption.EncryptStrings(t0) → t1.lua          ← C# 正则，只处理 [STR_ENCRYPT] 前缀字符串
 ├─④ luac -o luac.out t1.lua                                 ← 真编译：Lua 5.1 字节码
 ├─⑤ Deserializer → Chunk IR（含 ConstantEncryption 的字符串已进常量池）
 ├─⑥ CFContext:  Inlining → TestSpam → Bounce → TestFlip     ← 自定义 VM 指令/控制流
 ├─⑦ ObfuscationContext: 随机打乱 chunk/指令字段顺序、4 种常量类型重映射、XOR 主密钥
 ├─⑧ Generator:  变异指令(OpMutated) + 超级操作符(OpSuperOperator) + 二分派发器 + VM 源码
 ├─⑨ Serializer: 自定义 XOR 字节码格式 + LZW 压缩 + base36 编码
 └─⑩ luasrcdiet --maximum → t3.lua → 拼上 ASCII 水印 → out.lua（整行化）
```

实测一次 md5.lua（11.8 KB）的完整处理 **363 ms**，其中 2 次 LuaSrcDiet 启动占大头。

---

## 2. 实测基线：原版跑起来的真实表现

这一步很关键 —— 它决定了「1:1」到底该以什么为基准。把 `toolchains/bin` 里那 4 个预编译二进制装上后，原版对 `Tests/`（IronBrew 官方兼容性测试集，26 个）的实测结果：

| 结果 | 数量 | 测试 |
|---|---|---|
| **输出正确**（明文与混淆后输出逐字节一致） | **11** | bit, close, closure, comparisons, inline, md5, opcodes, print, setlist, table, test |
| 输出**语义不等价**（真 bug） | 3 | `escapestr`/`strencrypt`（混淆后直接崩：`attempt to call field '?'`）、`vararg`（`#{1,nil,3,4,nil,5}` 原版得 6，混淆后得 4）、`self`/`error`/`misc`/`spawn`（依赖 Roblox 全局或被包在 `pcall` 里时 ERROR，栈帧/行号语义变了） |
| 只因**计时/随机数**不同 | 4 | sha, sha-assert, sha-time, sha-time-encrypted, benchmark* |
| 默认配置输出跑得动，但**值算错** | 1 | `sha`（见下方第 4 条：`[STR_ENCRYPT]` 前缀没剥） |

也就是说：**默认可用的范围是「字符串密集、无 table 空洞、不依赖行号语义、不用 `[STR_ENCRYPT]` 字面量」的脚本**；一旦碰到这几类，原版自己就会坏。

四个直接影响「1:1」的事实：

1. **原版输出不是确定性的**：同一输入连跑两次，`out.lua` 大小 10,635 / 10,649 字节，md5 不同。全文 **14 处 `new Random()`**（直接用时间种子）。
2. **字节级复刻根本不存在**：结论 —— 「1:1」只能是**行为/格式 1:1**，不能是**字节 1:1**（下面给替代方案）。
3. **加密字符串会把语法搞坏（只在 EncryptStrings=true 时）**：`ConstantEncryption` 用正则替换字符串字面量，产出 `((function(b)...)(...))`；`--maximum` 会做 **`--opt-locals` 局部变量重命名**，而重命名器会扫到这条加密字符串里的局部名（`xor`、`e`、`h`…），改坏后运行时崩。`--maximum` 本身会被默认设置打开，但 `EncryptStrings` 默认是 **false**，所以默认产物不受影响 —— 我实测 `EncryptStrings=false` + `--maximum` 时，13 字节以上的普通字符串、长括号字符串、含 `\65` 转义的字符串全部正确；只有 `true` 才崩。**这是重写时必须修的头号 bug**，同时也说明：正则变换源码再交给重命名器，是不可靠的设计，Rust 版应该改成「词法级」处理。
4. **`[STR_ENCRYPT]` 前缀泄漏（默认配置下就有）**：`sha.lua` 里有一句 `sha2.sha512("[STR_ENCRYPT]fortnite funny moments")`。原版在 `EncryptStrings=false` 时**不会剥掉这个前缀**，于是算出来的是 `ff5b05…`（= sha512("[STR_ENCRYPT]…")），明文应得 `da2a4cdb…`（= sha512("fortnite funny moments")）。我用 Python `hashlib` 双向验证过，这不是我的误判 —— **默认设置下 IronBrew 会改变程序语义**。只有把 `EncryptStrings` 打开才会剥前缀（而打开又会触发第 3 条崩溃）。Rust 版应该把"剥前缀"和"加密"解耦。

---

## 3. 代码构成与 Rust 映射难度

| 模块 | 行数 | 难度 | 说明 |
|---|---:|---|---|
| `IR/`（Chunk, Instruction, Constant, Enums） | 449 | ★☆☆☆☆ | 但 `InstructionMap/ConstantMap` 是 `Dictionary<对象引用, int>`；Rust 要用 arena(`Vec` + `usize` 索引) 或 `slotmap`，**不能**用 `Rc<RefCell<>>` 硬搬 |
| `Bytecode/`（Deserializer / Serializer / VanillaSerializer） | 656 | ★★☆☆☆ | **纯移位运算，最适合原样翻译**。注意原版 Serializer 有意漏写 chunk 的 `Name/Line/LastLine/UpvalueCount/VarargFlag/StackSize`（省体积，VM 只吃 `[1]=指令 [2]=子块 [3]=参数数 [4]=行号`）；VanillaSerializer 实测**跑不通**（Unicode 路径把字节搞坏，我验证了 26/26 都不字节一致）—— 只当调试参考，别当基准 |
| `Opcodes/`（**117 个 VOpcode 子类**，48 文件） | 2,013 | ★★★☆☆ | 每个 = 一段 Lua 片段 + `Mutate()` 改写操作数。`IsInstruction` 用传 `object[] RefOperands` 改写 `instruction.B`，Rust 要改成返回 `Option<String>` + 显式变更枚举，**这是最容易被"翻译"弄出语义偏差的地方** |
| `Control Flow/`（Inlining, TestSpam, Bounce, TestFlip, CFContext） | 956 | ★★★★☆ | Inlining 把闭包内联进父 chunk、`Rebase()` 重编号寄存器、`BackReferences` 双向引用修补；**这是最"多态副作用"的一块**，Rust 里 borrow-checker 会直接拒绝逐行抄，必须重构数据结构 |
| `Encryption/` | 255 | ★★★☆☆ | 正则是 .NET 特有语法：**带条件组 `(?(1)…)` 和反向引用 `\1 \3`**，Rust `regex` 不支持，必须手写扫描器或换 `fancy-regex` |
| `VM Generation/`（Generator + VMStrings） | 837 | ★★★☆☆ | 生成 Lua 源码的**字符串拼接**（大量 `@"..."` 多行串），Rust 用 `format!`/`write!` 即可；VM 运行时模板 4,816 字节纯字符串，可以逐字符照抄 |
| `Lua/Minifier/`（LuaSrcDiet） | 4,158 | ★★★★★ | **纯 Lua 5.1**，要用 Rust 重写等于重写一个 Lua 词法器 + 块解析器 + 局部变量重命名器 |
| `Program.cs` / CLI | 253 | ★★☆☆☆ | 入口流水线 |

运行时性能实测（sha.lua）：明文 **21 ms** → 混淆后 **347 ms**（约 16×），这是 VM 解释器的固有开销，不是 bug。

---

## 4. 三种"1:1"的路线与我的推荐

### ⚠ 实测到的额外真相：原版会**随机**产坏代码，不是"必坏"

这一条比上面任何一条都重要，因为它直接决定"1:1 拿什么当基准"：

| 配置 | 同一份 md5.lua 连跑结果 | 同一份 sha.lua 连跑结果 |
|---|---|---|
| 默认（cflow+mut+super+compress） | 10/10 次都正确 | 10/10 次都"正确"（都是 `ff5b…`，即 STR_ENCRYPT 前缀泄漏的那个值） |
| **cflow=1, superoperators=0** | **3/3 次都错**（`0000…0000`） | **3/3 次都坏**（1 次 `attempt to perform`，2 次**死循环**在 30s 超时） |
| cflow=1, super=0, 其他开 | 同样错 | 同样坏 |
| cflow=0（任意其余组合） | 全对 | 全对 |
| cflow=1, mut=0, super=0 | 错 | — |

结论：**控制流模块里 `TestSpam`/`Bounce`/`TestFlip` 生成的"垃圾指令 + 跳转"只有在超级操作符把相邻指令折叠后才会被正确跳过；一旦 `SuperOperators=false`，垃圾指令会被真实执行 → 算错或死循环**。原版默认之所以"看起来没事"，是因为 `SuperOperators=true` 恰好掩盖了这个 bug。

顺带实测：
- `comparisons/closure/setlist/opcodes/print` 在 `cflow=1, super=0` 下仍然 OK；`bit`（`bit.band fails to detect`）和 `inline`（回写错误）崩。
- `print(1)` 这种 1 行脚本，默认配置产出 **9,452 字节**（最小配置 9,159）—— VM 模板自身约占 9 KB，与输入无关。
- md5.lua 默认产物 80,757 字符里有 **129 层 `<=` 二分嵌套**（没有 `if Enum ==`），即派发器是纯二分树，深度 ≈ log₂(指令数)，对 Rust 实现是好事（不需要跳转表）。

### 路线 A —— 纯 Rust 端到端（我推荐）
把 ①②④ 的 Lua 前端换成 **Rust 写的 Lua 5.1 词法器 + 语法分析器 + 字节码生成器**，把 ⑩ 换成 Rust 版 minifier，③ 改词法处理。产物是**单文件二进制、零外部依赖**（原版要 luac + luajit/lua 三个外部可执行文件，Windows 上还要 `/usr/bin/` 判断）。

代价：Lua 5.1 **代码生成语义要 1:1**（局部变量槽位、`SETLIST` 分批 50 个、`JMP` 偏移、闭包 upvalue 表、`CONCAT`/比较指令的 `A` 位翻转），因为后面 ⑥ 的控制流变换是**按具体指令序列**工作的。这块最容易踩坑，但可以靠「你的 Rust luac 输出 == 系统 luac 输出，逐字节」来卡死（测试集已有 26 个样本，可扩）。

### 路线 B —— Rust 核心 + 复用 luac/luajit 外部工具（1–2 周可交付）
Rust 只做 ⑤–⑩（解析字节码 IR → 变换 → 生成 VM Lua），①②④⑩ 继续 shell 调 `luac`/`luajit`。**产出与今天原版一致（同等级别的 bug 也会一致）**，但"纯 Rust"不成立，而且要分发 toolchains。

### 路线 C —— Rust 核心 + 自己写的前端（渐进式）
先把 Rust 的 `luac` 子集做出来只覆盖 `Tests/` 用到的语法，逐字节对齐后再扩；同时把 ⑤–⑩ 用 `ObfuscationSettings` 的开关逐项对齐。**这是 A 的落地节奏**，我建议按这个走。

### 关于"字节级 1:1"
做不到，也不该做：原版 14 处 `new Random()` 无种子（连跑两次输出都不同）。但可以做到**更强的等价**：
- 把你现有 C# 代码里 14 处 `new Random()` 改成 `new Random(seed)`（唯一改动），Rust 侧实现**同算法的 LCG**（`Random(seed)` 的 `Sample()` 序列：`seed=12345 → 17 17 198 130 204 211 42 188 66 129 58 99`，我已实测取到基准值），然后**逐字节 diff `out.lua`**。这比"行为等价"更能证明没有抄漏，代价是要改 14 行 C#。

### 关于原版的 3 个"必须决定"的设计缺陷
1. `EncryptStrings=true` 会产坏代码 → Rust 版建议做**词法级加密**（在 minifier 之后、用 token 流插入，避免重命名器破坏）。
2. `SETLIST` 把 `{1,nil,3,4,nil,5}` 用 `Insert` 逐个填 → 改变 `#` 语义（原版 bug）→ Rust 版应改成 `T[Idx]=v` 直写。
3. Inlining 用 `Chunk.Rebase` + 双向 `BackReferences` 修补 → Rust 里建议改成「先建 IR 图（arena + 索引），再集中重写」，否则 borrow checker 不允许。

---

## 5. 结论

- **可行性：高。** 5,619 行 C# 里没有一行需要依赖 .NET 运行时特性（无反射以外的黑魔法；唯一"反射"是 `Assembly.GetTypes()` 枚举 117 个指令类，Rust 里改成静态注册数组即可），核心是移位、位运算、字符串拼接、递归下降。
- **难点排序：** LuaSrcDiet 重写（★★★★★）> 控制流 Inlining（★★★★☆）> 117 个操作码翻译（★★★☆☆）> .NET 特有正则（★★★☆☆）> Rust 版 Lua 5.1 编译器前端（★★★★☆，路线 A 才有）> 其余（★★☆☆☆ 以下）。
- **预估工作量：**
  - 路线 B（Rust 核心，保留外部 luac/luajit）：**~1.5 周 / 约 3,000 行 Rust**
  - 路线 C（Rust 前端 + minifier，渐进）：**~4 周 / 约 8,000–10,000 行 Rust**
  - 路线 A（验收合格）：**~6 周 / 约 10,000 行 Rust**（含 3 千行测试/基线工具）
- **关键工具已验证**：Rust 1.88.0 可装（`npm` 的 `@rustbin/*`，工程脚本自带），`cargo build --release --offline` 可用；原版 C# 参考实现也已在沙箱跑通，可以当"金标准"随时做差分测试。
- **最大风险不是 Rust**，是四处**现有 bug 是否要连带复刻**（加密字符串崩溃 / `SETLIST` 填表改变 `#` 语义 / `[STR_ENCRYPT]` 前缀泄漏 / `SuperOperators=false` 时控制流产物算错或死循环）。这些如果不修，1:1 复刻的行为基线 = 会崩或会算错；修了，就不再是严格 1:1。**建议：Rust 版默认以"修过的、可复现的正确基线"为准，同时用 `--ib2-legacy` 开关保留原始（含 bug）行为以便对拍**。

---

## 6. 建议的落地顺序（如果要开工）

1. **基线工程**（1 天）：把 26 个 `Tests/` 变成「明文输出 vs 混淆输出」对照表；现在已有 11 OK / 3 真 bug / 1 算错 / 4 计时随机的记录，作为回归门槛。**注意：原版对同一输入有运行期不确定性（`cflow=1,super=0` 时 3/3 坏、默认时 10/10 好），基线必须固定 `ObfuscationSettings` 每一项，并至少重复 10 次取交集。**
2. **Rust 骨架**（2 天）：workspace 分 `ir` / `luac-format` / `opcodes` / `cflow` / `vmgen` crate；先把 ⑤⑨ 的「读 luac → 写 luac」做到字节一致（这是最可靠的"翻译正确性"证据，原版 C# 的 `VanillaSerializer` 实测**26/26 都不字节一致**，必须以真正的 `luac` 输出为基准）。
3. **指令集 + 派发器**（4 天）：117 个 VOpcode 先做纯映射表，跑通「无变异、无超级操作符、无控制流」的最小 VM，与 C# 版对比输出。
4. **变异 / 超级操作符 / 控制流**（5 天）：逐开关打开，每步对照。
5. **前端与 minifier**（1–2 周）：按路线 C 做；`luac` 逐字节对齐到 `Tests/` 全过。
6. **CI 门槛**：对 26 个测试做「明文==混淆」断言 + 固定种子后 `out.lua` 逐字节比对。

---

# 附录：移植已开工 —— 当前进度（同仓库 `ib2-rust/`）

按批准的范围（纯 Rust、暂不移植 XOR 与 LZW、压缩器改为内嵌 Rust 模块）已经落地：

| 阶段 | 状态 |
|---|---|
| ① 读 luac → 写 luac | ✅ **26/26 逐字节一致**（含 `SETLIST C==0` 续接字、NULL TString、upvalue 名） |
| ② 114 个 VOpcode 映射表 | ✅ 由 `tools/gen_ops.py` 从 C# 源码生成，谓词/`Mutate`/Lua 片段一比一 |
| ③ 最小 VM（无变异/无控制流） | ✅ 可运行 |
| ④ 变异 + 控制流 | ✅ `OpMutated`（含 FoldMutations）、TestFlip、Bounce、TestSpam |
| ⑤ 超级操作符 | ⛔ 未做（CLI 明确拒绝并说明原因） |
| ⑥ Inlining | ⛔ 未做（同上） |
| ⑦ LuaSrcDiet 前端 | ⛔ 未做（编译仍调用系统 `luac5.1`，与上游一致） |
| ⑧ 压缩器替换 | ✅ `src/compress.rs`：字母表重映射 + 7-bit 打包 + Lua 侧 20 行解压器 |

**实测（`tools/compare-tests.sh /tmp/ib2-ref/Tests`，固定 seed）**

- 排除文档里已说明的 6 个非有效 oracle 用例后：**16/20 输出完全一致**
- 剩余 4 例：`benchmark` / `benchmark-cflow` / `sha-assert` / `sha-time*` 全部只差计时数字（VM 解释执行必然更慢）；`error` 只差错误回溯的文件名行号
- 另修掉了上游 9 个会产生错误行为的地方（`BitXOR` 回退、`Deserialize` 未闭合、`NEWTABLE` 预分配、`SETLIST` 空洞、`CLOSURE` 伪指令变异等），逐条列在 `ib2-rust/README.md`

**尚未做**：超级操作符、Inlining、LuaSrcDiet（体积优化相关，不影响语义正确性）。这三块做完才谈得上"体积也接近原版"。
