# ib2-rust

一个纯 Rust 的 IronBrew2 移植：把 Lua 5.1 字节码重新编码成自定义字节流，并生成一个在标准 Lua 5.1 上自解压、自解释的 VM。

- 不依赖 .NET / LuaJIT / luasrcdiet
- 字节码压缩是**内嵌在混淆器里的 Rust 模块**（`src/compress.rs`），不再是原来那套 Lua 侧 LZW
- 压缩结果再套一层 **base86 变长编码**，输出纯可打印字符、零转义，86 个符号的字母表**每轮混淆随机生成**
- payload 先过一层**每轮随机参数的仿射白化**，标识符池**每轮洗牌** —— 消除 `ZZZZ` 重复 token 与 `a b c d` 递增命名这两处结构性痕迹
- 按你的要求，**XOR 与 LZW 两条路径都没有移植**

## 环境（一条命令）

全新沙箱里没有 Rust，也没有 `lua`/`luac`，而且 `static.rust-lang.org`、`crates.io`、`deb.debian.org`、`lua.org` 全部连不通。能用的只有 npm 和 PyPI，所以仓库自带了一套引导脚本：

```bash
tools/env/setup.sh              # 装好并打印要 export 的 PATH
. tools/env/setup.sh --export   # 或者装好并直接改当前 shell 的 PATH
```

它做的事：

| 需要的东西 | 从哪来 |
|---|---|
| `rustc` / `cargo` 1.88.0 | npm 的 `@rustbin/rustc-…` / `-cargo-…` / `-rust-std-…`（预编译，不动 `static.rust-lang.org`），装到 `.toolchains/rust/` |
| `lua` / `luac` 5.1.5 | `tools/env/vendor/lua-5.1.5/` 里的官方源码，用系统 `gcc` 跑 `make posix`（避开镜像里没有的 readline），装到 `.toolchains/bin/`；`lua` 用于回归对照，源码编译主路径不依赖 `luac` |

`.toolchains/` 已进 `.gitignore`，两个脚本和 Lua 源码（600 KB）进仓库。`tools/env/bootstrap-rust.sh` 是 IronBrew 包里的原脚本，`setup.sh` 只是给它设好 `OBF_RUST_PREFIX` 再顺手编 Lua。

装完之后：

```bash
export PATH="$PWD/.toolchains/rust/bin:$PWD/.toolchains/bin:$PATH"
cargo test --release       # 当前 75 个库测试 + 23 个端到端测试
```

```bash
cargo build --release

# 编译 + 混淆（使用仓库自带的 Rust Lua 5.1 前端，不调用 luac）
target/release/ib2 obfuscate input.lua output.lua --seed 7 --verbose

# 查看自有前端生成的带标签 ISA IR
target/release/ib2 disasm-isa input.lua

# 压缩源码（变量名 1-2 字母、输出一行）
target/release/ib2 minify input.lua output.lua --verbose

# 直接吃 luac 产物
target/release/ib2 chunk input.luac output.lua

# 自检
target/release/ib2 roundtrip input.luac      # 与 luac 逐字节一致
target/release/ib2 disasm    input.luac      # Lua 5.1 反汇编
target/release/ib2 map       input.lua       # 块级模式/vindex 映射 + 变异后的指令
tools/compare-tests.sh tests/corpus 7        # 基线：PASS=16 FAIL=4（error、sha-assert、sha-time-encrypted、sha-time）
tools/minify-tests.sh  tests/corpus          # 基线：PASS=25 FAIL=0 SKIP=1
```

## 产物形态：一张表 + 分节函数

生成的文件整体是一个表字面量，最后通过一次方法调用启动：

```lua
return({
  [17]=string.char,          -- 17 个数字键库入口散落在整张表里，每轮位置不同
  CNQ=function(s)            -- ② 反序列化器：常量池 + 递归驱动，2 个 function
      local function pool() … end
      local function Deserialize() … end
  end,
  [4]=string.byte,
  [29]=table.insert,
  [32]=ipairs,
  pU=function(s)             -- ① blob 读取器：解码 + 位读取器，内部再分 4 个 function
      s.gBit=function(Bit,Start,End) … end
      s.gb=function(j) … end          -- 5 位一组按需解码单个字节
      s.gBits8=function() … end  s.gBits16=function() … end  s.gBits32=function() … end
      s.gFloat=function() … end  s.gString=function(Len) … end
  end,
  [8]=math.ldexp,
  [6]=math.floor,
  bS=function(s)             -- ③ 解释器：参数编组 + 闭包 + 双模式分派树
      local function spread(Args,PCount,Params) … end
      local function Wrap(Chunk,Upvalues,Env) return function(...) … end end
  end,
  [33]=string.gsub,
  [25]=string.sub,
  [30]=setmetatable,
  [28]=getfenv,
  [12]=select,
  QMg=function(s)             -- ④ 入口：按顺序启动各节
      s:pU() s:CNQ() s:bS()
      local C = s.Deserialize()
      return s.Wrap(C, {}, s[28]())()
  end,
  [10]=table.concat,
  [13]=unpack,
  [14]=tonumber,
  [31]=pcall,
  [34]=error,
  [35]=bit and bit.bxor,
}):QMg();
```

（`[17]=string.char` 之类只是示意：每条的键号和它落在第几个字段，每轮都由 RNG 决定，没有任何固定位置。）

几个要点：

- **库函数全部数字化，而且散落在整张表里**：`string.byte` 这一轮是 `s[4]`、下一轮可能是 `s[19]`。17 个数字键库入口（包括可选的 `bit.bxor`）从 `[1, 3×17)` 的池里洗牌取 17 个不重复的键，所以开头**不再是一段 `[1]..[17]` 连号**。更关键的是**位置**：库条目不再堆在表头，而是和 4 个 `字母=function(s)` 节**一起洗牌，交错分布**在整个 `return({…})` 里——有的 seed 第一个字段就是节，有的 seed 最后一节后面还挂着两个库条目。攻击者既不能按编号、也不能按位置把映射表一次捞出来，得在几万字的无关代码里一个个捡。`the_result_is_one_table_with_numbered_libraries` 断言库条目分成不止一段（中间夹着节），`the_library_entries_are_not_in_a_fixed_slot_order` 断言 12 个 seed 下首个库条目落在不同的字段位。
- **节名、共享字段名每轮随机**：`pU/CNQ/bS/QMg` 是这一轮的字母，`s.gBit`、`s.Wrap`、`s.Deserialize` 同理。占位符（`[KEY<n>]`、`[F_<name>]`、`[S<n>]`）在 `emit_vm` 末尾一次性替换，模板里保持可读，产物里一个都不剩。
- **每节都拆成几个小 function**：一个节不再是"从上到下读完就懂"的胖函数，而是 2–4 个具名局部函数（`pool`/`spread`/`gBits32`…），调用关系散布在各节里。
- **节之间靠 `s.xxx` 显式传态**：分节之后没有共同的外层词法作用域，`Const`/`Wrap`/`Deserialize`/`gb` 都挂到表上。`Wrap` 需要的常量池走 `Chunk[5]`——挂在 `s` 上会被**最后一个**反序列化的嵌套函数覆盖，外层函数的常量就全读错了。
- **模块内互相调用走 `s:`**：`s:pU() s:CNQ() s:bS()`。
- **入口只有一个**，末尾的 `:QMg()` 只调一次。
- **按基本块切换两种 VM 模式**：每个 prototype 在参数数目字节后带初始模式及稀疏的“块入口 PC → 模式”映射；执行流进入不同基本块时切换分派树。两种模式各有独立的虚拟 opcode 顺序，因此 VIndex 按 `(prototype, 当前模式)` 解释。闭包及其 upvalue 捕获字保持同一模式。

代价：每个节都多了一层函数调用和 `s[...]` 索引。拆函数几乎不增体积（具名局部函数比内联的 `do … end` 只多几个字节）；当前含算术语义 tag 的 `examples/demo.lua`（747 B）→ **14,401 B**、`demo_cflow.lua`（961 B）→ **15,305 B**（均为 `--seed 7`，含基本块模式表）。

### 随机命名必须去重

节名和 14 个共享字段名都从 1–2 字符的小字母表里抽（`ident()` 只生成 1 或 2 个字符——3 字符名在满篇 1–2 字符的产物里会突兀地跳出来），**撞名概率并不低**。两个字段落到同一个字符串时，`s.Pos` 和 `s.Const` 就是同一格，读取器会在运行到一半时悄悄改掉自己的位置指针——表现为死循环或空输出，而不是报错（产物里没有 `error()` 可以指认它）。所以 `Names::random` 用一个 `HashSet` 保证所有生成名全局唯一，`ident()` 另外排除 21 个 Lua 保留字（`do` 曾真的被抽中，产出的 `s.do()` 直接语法错）。

## 流水线

```
source.lua ──自有 Lua 5.1 前端──▶ 带标签 ISA IR ──lowering──▶ Proto
        ──▶ 控制流 (TestFlip/Bounce/TestSpam)
        ──▶ 虚拟 opcode 规划 (IsUsed → 按基本块分模式 → 分表变异/洗牌 → VIndex)
        ──▶ 操作数改写 (Mutate) ──▶ IronBrew 字节流（prototype 初始模式 + 块入口模式表）
        ──▶ base86 变长编码（字母表藏在位数字里，每轮随机）
        ──▶ 生成 Lua：VMP1 + 反序列化器 + 两棵模式分派树 + VMP2/VMP3
        ──▶ 名字解析（随机库键 / 随机字段名 / 随机节名）
        ──▶ minify（最后一步：死代码/1-2 字母改名/单行）
```

上游 `Generator.GenerateVM` 的顺序被逐条保留（`src/vmgen.rs` 顶部有注释）。

后端语义改写的第一阶段把 `Add/Sub/Mul/Div/Mod/Pow` 合并到共享的 `Arith` VM handler：每轮为六种操作随机分配互异的非零字节 tag，指令生成将 tag 放进 A 字段高字节；serializer 用描述字节的保留位标记该格式，deserializer 将 tag 和 RK 常量掩码分离到隐藏字段，再由共享 handler 还原寄存器/常量操作数。这样虚拟 opcode 的分派身份不再直接等同于具体算术操作，同时保留 Lua 的常量与算术元方法语义；端到端测试覆盖六种运算、RK 常量左右操作数和元方法。

## 模块

| 文件 | 对应上游 | 说明 |
|---|---|---|
| `src/frontend/{lexer,parser,codegen}.rs` | Lua 5.1 `llex.c` / `lparser.c` / `lcode.c` | 仓库自有的 Lua 5.1 源码前端；词法、语法分析后直接生成新 ISA IR，不调用 `luac` |
| `src/isa.rs` | （新增） | 带类型操作数与显式标签的 ISA IR，以及 `disasm-isa` listing |
| `src/ircompile.rs` | （新增） | ISA IR → 现有 Lua 5.1 `Proto` lowering bridge，处理跳转偏移、闭包绑定等细节 |
| `src/chunk.rs` | `Deserializer.cs` | Lua 5.1 chunk 读写，26/26 逐字节往返（含 `SETLIST C==0` 续接字） |
| `src/ir.rs` | `Chunk.cs` | 扁平指令 arena，跳转用 label 而非 sBx |
| `src/opcodes.rs` | `Enums.cs` / `lopcodes.h` | 42 个 opcode（38 个官方 + 4 个 IronBrew 自定义） |
| `src/generated.rs` | `Opcodes/*.cs` | 114 个 `VOpcode` 的谓词 / `Mutate` / Lua 片段，由 `tools/gen_ops.py` 生成 |
| `src/cflow.rs` | `Control Flow/` | TestFlip、Bounce、TestSpam、标记消除 |
| `src/context.rs` | `ObfuscationContext.cs` | 打乱的 chunk/instruction 步骤、常量类型置换 |
| `src/rng.rs` | `System.Random` | .NET 兼容随机数（含 knockout 向量测试） |
| `src/serializer.rs` | `Bytecode Library/Bytecode/Serializer.cs` | IronBrew 字节流；描述字节保留位标记共享算术语义，参数数目后写 prototype 初始模式与块入口模式表，去掉了 XOR |
| `src/compress.rs` | （替换 LZW） | base86 变长编码 + 自描述字母表 + 白化，附带 Lua 解码器 |
| `src/vmgen.rs` | `Generator.cs` | 按基本块分成两套虚拟 opcode 表，生成块入口模式切换、运行时算术 tag 编码与双模式分派 |
| `src/vmstrings.rs` | `VMStrings.cs` | Lua 侧 VM 模板 |
| `src/minify/` | `luasrcdiet --maximum` | 流水线最后一步：死代码、1-2 字母改名、单行（见下） |
| `src/obfuscator.rs` | `IB2.cs` | 整条流水线 |
| `tools/env/` | （新增） | 无网沙箱里重建工具链：npm 装 Rust、源码编 Lua 5.1.5 |
| `tests/corpus/` | `Tests/` | IronBrew 自带的 26 个对照用例，随仓库提供 |

## 字节串的 base86 变长编码（高熵，字母表每轮随机）

序列化出来的 IronBrew 字节流在写进 Lua 之前套上一层 86 进制编码：

- 字母池 86 个符号：可打印 ASCII（`32..126`）去掉 9 个符号（空白、`"`、`\`、`'`、`` ` ``、`$`、`@`、`<`、`>`）—— 所以字符串常量里**一个转义序列都不需要**（旧写法每个二进制字节要占 4 个字符的 `\ddd`）。关键点是池**不以字面量形式出现**：Rust 侧按区间过滤，Lua 侧同样按区间过滤，两边都不写表（见下节）。
- 变长分组：4 字节 → 5 个符号，3 → 4、2 → 3、1 → 2（取满足 `86^k >= 256^n` 的最小 k）。`86^5 > 2^32`，所以每组自描述、不需要 padding，尾部短组也不会污染。
- **字母表每轮混淆重新随机**：86 个符号的位置由混淆器的 RNG 打乱，种子不同就完全不同；不解码表就还原不出 payload。字母表不以明文出现，而是作为 blob 自己的一小段位数字藏在里面（见下一节）。
- 整个 Lua 文件因此是纯 ASCII、零转义。
- 只有“包起来反而更大”的极小输入才回退到裸字节流（比较的是真实字符串字面量开销：base86 文本 + 字母表 vs 逐字节转义）。

### 为什么还要一层白化

第一版直接编码字节流，结果是**一眼就能看出结构**：`0evNI0evNr;n6]f0evsp#KeEVZZOBDS}(nrZZZZZZZZO!ZZOmEc…`。

原因很具体：Lua 字节流里 `0x00` 极多（每条 u16 参数的高字节，`demo.lua` 占到 48%）。4 字节一组转成 86 进制时，这些零组的高位数字全是 0，于是字母表的第 1 个符号吃掉了 payload 的一大块，前几个符号被反复命中，肉眼就是 `ZZZZ`、`evN` 这种重复 token。

于是编码前加一层**可逆白化**（`Whitening`）：

```
e[i] = m * (x[i] + e[i-1]) + a   (mod 256)          m 为奇数 ⇒ 可逆
x[i] = m⁻¹ * (e[i] - a) - e[i-1] (mod 256)
```

- **长度零成本**：逐字节映射，`1274` 个符号一个不多一个不少，解码端只多一次乘法、一次加法。
- `m`、`a` **每轮重新随机**（与字母表同一个 RNG），所以两轮混淆的 payload 之间没有任何共同的统计结构。
- `m` 取奇数保证模 256 可逆；Lua 侧用牛顿迭代现算 `m⁻¹`（`i=i*(2-a*i)`，3 轮精确）。
- （历史上还顺带把 126 符号字典按种子重排，避免它变成一份“字节频率排行”——那一层现在已经删了。）

量化（`demo.lua`，`--seed 7`，payload 文本 1274 字符）：

| | 香农熵 / 上限 6.43 | 最高频符号 | 最长同字符连 | 重复 6-gram |
|---|---|---|---|---|
| 白化前 | 5.44 | **25%**（`Z`） | **8** | 16 |
| 白化后 | **6.36** | 2% | 2 | **0** |

### 标识符也一起打乱

剩下 90% 的体积是 VM 分发代码，它的“整齐”来自**名字按创建顺序取**：`local a=… local b=… local c=…`，最后一路排到 `ea eb ec ed ee ef…`。相邻标识符只差一个字母，是整个文件里最刺眼的生成痕迹。

所以混淆器在最后一步的 minify 里打开 `shuffle_names`：名字池仍在**每个长度档内**洗牌（26 个单字母先全部用完，再用双字母），因此**体积一字节不涨**，但 `local j=string.byte;local w=string.char;local r=string.sub;…` 这样的顺序没有任何规律可循。这是 `--seed` 控制的，所以仍然可复现。

### 输出里不留“魔法数字”

第一版还在调用里带了四个数：payload 字节数、字典长度、白化的 `m` 和 `a`（`code_len` 是第五个，随字典层一起消失）。

- **字节数可以反推**：4 字节写成 5 个符号，尾部短组 2/3/4 个符号就是 1/2/3 字节，所以 `5k+尾(2..4) → 4k+尾−1`。解码器自己算。
- **白化参数可以反推**：字母表本来就在文件里，`m`、`a` 由它派生（`m = Σ字节 mod 256`，偶数则 +1 保证可逆；`a = 7Σ mod 256`），Rust 和 Lua 两侧同一套算术。原来那两个数既暴露了参数、又只是噪音。

### 字母表藏在 blob 里，不以明文出现

把「长度、表长、白化 key」这些数字都删掉之后，文件里还剩两样一眼就能认出的东西：一个**恰好 86 个互异字符**的字符串（谁看都知道是字母表），和 `unbase86('<payload>', '<字母表>')` 这种自解释的调用形态。十几行脚本就能解出来，等于没混淆。

中间版本试过「把字母表拼在 payload 前面」，那不算隐藏——**明文前缀仍然是明文**，两个 blob 开头是同一段可读串，一眼就是表头。现在改成真正的位数字流：

```
text = digits(字母表置换) || digits(whiten(payload))
```

- 头部 108 个符号（21 组 4 字节 + 2 字节尾组，5/4 分组的同一套规则）编码的是**字母表相对于固定池的置换**：`perms[i]` = `pool[i]` 在洗牌后字母表里的位置。解码方先按池序读这 108 位，反推出真字母表，再用它解后面的 payload —— 鸡生蛋的问题只靠「池序」这一个约定解决。
- 头部用**池序**写、正文用**真字母表**写。池和它的任意洗牌恰好含**同一批 86 个字符**，所以两段肉眼上是同一种字符流，整串没有可分离的「表头」。
- **blob 用长括号写**：`local a=([=[ …blob… ]=])`，不是一个转义过的引号字符串。长括号里没有 `\ddd`，读起来是一段不间断的字符流；层级不固定为 1，因为 `]` 本身在 86 个符号里，`]=]` 有概率自然出现，编码器会选第一个不会提前闭合的层级。
- **解码器不再是一个能吐出整段明文的函数**。blob 声明在解码块内部（`local a=([=[…]=])`），VM 通过 `gb(j)` 按需解出第 j 个字节：`j/4` 定位 5 位数字组、用字母表解码、按前一个密文字节推进白化链，结果按组缓存。整个文件里**没有任何函数返回完整 payload**，也没有 `d('<blob>')` 这种调用点可抓；调用方只能从头逐字节往前走，这正是反序列化器做的事。
- **解码器不报错**：原来有 3 处 `error("e")` 校验（符号不在表里、头部槽号越界）。那对破解者是个免费探针——改一个符号，看它报不报错就知道有没有改到有意义的位置。现在未知符号按 0 参与运算、越界槽号取模，结果只是错，不会中止，也不会指认位置。
- **没有 `ByteString`**：原来的 `gBits8/16/32`、`gString` 都从 `Byte(ByteString, Pos, …)` 读，现在全改成 `gb(Pos)`，`Pos` 从 1 改成 0 基。
- **连池也不落地**：早先解码器里有一行 `P="0123456789…{|}"`，那本身就是一张排好序的 86 符号表——一搜就是。现在两边都从 `32..126` 减去 9 个排除项现算池，产物里**没有任何字符集字面量**。

攻击者拿到文件后：

| 攻击手法 | 之前 | 现在 |
|---|---|---|
| 找「86 个互异字符的串」= 字母表 | 命中 | 找到的最宽字面量是整段 blob，**头 86 字符不是字母表** |
| 抓最长串按 5 符号/4 字节硬解 | 解出 1018 字节 | 第 111 个符号起就崩（`bad symbol`），解不出任何字节 |
| 比对多个 blob 的公共前缀 | 同一段 86 字符明文 | 两个 blob 前缀完全不同 |
| grep「连续 86 个字符互不相同」 | 命中（字母表 / 解码器里的池） | **0 命中**（`demo` 产物最宽窗口 64，`demo_cflow` 63） |
| 从调用形态读出算法 | `unbase86(payload, 字母表)` | 没有调用点：blob 是解码块内部的 `local` |
| 找个函数喂 blob 换明文 | `unbase86(blob)` 一行搞定 | 只剩 `gb(j)`，按下标逐字节，倒序/随机访问不成立 |

字母表本身仍是**每轮重新洗牌**的（种子决定），两轮产物之间没有共同结构。

`--seed` 不指定时每次运行都会取一个新的随机种子（上游是 `new Random()`）；给了具体数字则逐字节可复现。体积（`--seed 7`）：`demo.lua` raw 1299 B → blob 1732 字符 → 最终 **14,401 B** 单行；`demo_cflow.lua` raw 2240 B → blob 2908 字符 → 最终 **15,305 B**。

## 源码压缩器（`minify`，混淆的最后一步）

`obfuscate` / `chunk` 生成的 Lua **一定**会走一遍它（对应上游流水线最后的 `luasrcdiet --maximum`，这里是进程内的 Rust 实现）：

```
18961 -> 13365 bytes after minify      # demo.lua，--seed 7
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

删掉 `local unused = 1` 会让它之后的每个局部变量在 Lua 5.1 里前移一个寄存器槽，所有 `A` 操作数随之改变。所以 `--chunk-out` 走的是：改过文本 → 用同一套自有 Lua 前端重新编译 → 对齐原 chunk 的寄存器文件 → 再删死存储（`dead.rs`）。留下的指令与原来逐位相同，只是死写入不再发生；这条路径也不调用 `luac`。

## 编码器（替换 LZW）

要求是"用 Rust 的压缩器，直接作为模块内嵌"。约束是输出必须能在**裸 Lua 5.1** 上自解压（没有 FFI、没有 `require`、没有位运算库）。

**现在只有一层：base86 变长编码。** 序列化的字节流直接按 4 字节 → 5 个可打印符号写出（短尾组 n 字节 → n+1 个符号），字母表藏在 blob 头部（见上一节）。

### 为什么删掉了 126 符号字典这一层

上游（以及本仓库的早期版本）在 base86 之前还有两级：

1. **字母表重映射** —— 统计字节频率，取最高频的 126 个值映射到码 `0..125`，`126` 作转义前缀（`126, hi, lo`）。这张 126 字节的表必须随包下发。
2. **7-bit 打包** —— 8 个码（8×7=56 bit）打成 7 字节。

算下来是亏的，`demo.lua` 实测：

| | 码数/字节数 | 放进文件 |
|---|---|---|
| 有字典 | 1164 码 → 1019 B | 1382 字符（payload）＋ **266 字符（字典）** = 1648 |
| 无字典 | 1164 B | **1455 字符**（108 + 1347） |

原因是 7-bit 打包的收益（7/8）被字典本身的 266 字符吃掉了，而且字典还要**多占一个超长字面量**——产物里并排两个同形状的长串，谁都看得出是同类东西。删掉后 `code_len` 这个裸数字、整个 `inflate` 解码器、第二个 blob 一起消失，`demo.lua` 从 13,780 B 降到 **12,803 B**。

顺带一个反直觉的点：这里的"压缩"其实来自 Lua 的转义规则——raw 字节里一个不可打印字节要写成 `\ddd`（4 字符），所以只要非可打印字节超过 31%，base86 就是净赚。这和 7-bit 打包无关。

### 白化

base86 之前还有一步零成本的**白化**：`e[i] = m * (x[i] + e[i-1]) + a (mod 256)`，长度不变。

原因很具体：Lua 字节流里 `0x00` 极多（每条 u16 参数的高字节），直接编码会让字母表里的第一个符号吃掉 payload 的一大块，肉眼就是 `ZZZZ`、`evN` 这种重复 token。白化把它们摊平到全部 256 个值上。`m` 必须是奇数（`gcd(m,256)=1` 才可逆），`m`、`a` 由字母表派生，不额外下发。

## 与上游的偏差（全部有意为之）

1. **XOR 移除** —— 不实现 `PrimaryXorKey` 对字节流的异或，`XOR_KEY` 占位符替换为 `0`，Lua 模板因此保持与上游一致而该环节消失。
2. **LZW 移除** —— 换成本仓库的 `compress.rs`：base86 变长编码，字母表自描述且每轮随机，输出零转义。上游的 126 符号字典重映射也一并删了（见上一节的体积账）。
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
| `demo.lua` → `demo.obfuscated.lua` | 闭包计数器、变长参数、方法链、带洞的表；747 B → 14,401 B（单行、`[=[…]=]` 长括号、块级双模式分派） |
| `demo_cflow.lua` → `demo_cflow.obfuscated.lua` | 同一个程序包在 `IB_MAX_CFLOW_START/END` 之间，触发 TestSpam + Bounce；961 B → 15,305 B（单行、零转义、块级双模式分派） |

两个都能直接用 `lua examples/demo.obfuscated.lua` 跑，输出与未混淆版本逐字一致。

## 验证

```
cargo test --release   # 75 个库测试 + 23 个端到端测试
```

- `compress`：全部长度往返、256 值循环、高熵数据、指令流往返、极小输入回退；`base86` 13 个单元测试（字符集可打印且互异、0..300 字节全长度往返、字母表随种子变化、digit 计数、白化对全部 128 个奇数乘法器可逆、白化确实消灭补位零、表顺序随种子重排、密钥由字母表派生、字节数可从符号数反推）
- `rng`：对齐 real .NET `Random` 的 knockout 序列
- `lua`：Lua 字面量转义的前缀无关性
- `tests/end_to_end.rs`：17 组程序（闭包/多级 upvalue/变长参数/比较/带洞的表/数值 for/泛型 for/方法调用/多返回值/字符串/repeat+while）逐个编译→混淆→在 Lua 5.1 下比对 stdout；另有确定性、可解析性、控制流标记（4 个种子）、块级 VM 模式跨分支/循环/嵌套闭包（多 seed、压缩开关）、以及“混淆输出必须是单行、无注释且仍能跑”的专项回归（`obfuscated_output_is_always_minified`）、“输出纯 ASCII 零转义、字母表 86 个且不重复”（`bytecode_payload_is_printable_and_escape_free`）和“换种子必然换字母表”（`base86_alphabet_changes_with_the_seed`）
- `minify`：41 个单元测试（含名字池洗牌后仍是同一集合、长度档内不乱序）（词法/作用域/死存储/排版）+ 5 个端到端测试（逐例比对 stdout，名字必须是 1-2 字母，压缩后的 chunk 仍可运行）

`tools/compare-tests.sh <dir>` 对整目录做同样的比对。在 IronBrew 自带的 `Tests/` 上（排除文档里说明过的 6 个非有效 oracle 用例）：

- **16/20 语义完全一致**
- 4 个差异全部是**计时输出**的 `CPU seconds:` 数值，以及 `error` 用例里错误回溯的文件名/行号（VM 是解释执行，必然和原生字节码速度不同）
- `#{1,nil,3,4,nil,6}` 这类依赖数组预分配的空洞表长度，是与上游不同的"更正确"结果（见偏差 7）

## 已知限制

- `--lines`（PreserveLineInfo）与 `--compress` 的组合会被拒绝：两处都需要从压缩流里读数据，尚未对照参考实现验证过。
- 错误回溯不再是原始行号，而是 VM 内部位置（上游也是如此）。
- `minify` 的输出只有一行，所以运行时错误的行号必然是 1（`error()` 的文本不受影响）。`--chunk-out` 出来的 chunk 里每条指令仍带原行号。
- `minify` 只压源码，不做字符串加密/常量池重排；那些是混淆器（`obfuscate`）的事。
- 逐字节对齐上游输出不可能：上游有 14 处未播种的 `new Random()`。本移植在不给 `--seed` 时也每次取一个新种子（和上游一样每次都不同），给数字则完全可重现 —— 差分测试都带 `--seed`。
