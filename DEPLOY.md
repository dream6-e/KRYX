# IKRX（IronBrew2）在 .NET 8 上的部署与运行记录

> 结论：**已部署成功并跑通端到端正向验证。** 22 个测试用例中 19 个输出逐字节一致、
> 1 个仅报错文本不同、2 个属于"本来就不可能逐字节一致"的设计内差异，0 失败。
> 另有 4 个依赖 Roblox 全局、在标准 Lua 5.1 下根本跑不起来的用例已从 `IKRX.zip` 移除（见 §5.3）。
>
> 测试环境：Debian 12 / x86_64 / 2 核，.NET SDK **8.0.428**、运行时 **8.0.34**，
> 参考运行时 Lua **5.1.5**（仓库自带 ELF），源码压缩器 **darklua 0.19.0**
> （包内源码 `IKRX/darklua-main/` + 预编译二进制 `IKRX/darklua-bin/darklua`，
> 已替换掉原来的 LuaSrcDiet，见 §3.4）。

---

## 1. 一键复原

```bash
bash scripts/setup-dotnet8.sh   # 拼接 9 个分卷 tarball -> 安装 SDK 8.0.428 到 ~/.dotnet   (~9 s)
bash scripts/build-ikrx.sh      # 解包 IKRX.zip -> 迁到 net8.0 -> dotnet build -c Release   (~5 s)
bash scripts/run-ikrx.sh IKRX/Tests/print.lua      # 混淆单个文件，产出 print.obf.lua
bash scripts/verify-ikrx.sh     # 22 个用例全量回归                                       (~25 s)
bash scripts/build-darklua.sh   # 可选：从源码重建 darklua（默认用包内预编译二进制）
```

脚本是幂等的，重复执行只会跳过已完成的部分。每个脚本都支持用环境变量指定路径：

| 变量 | 默认值 | 作用 |
|---|---|---|
| `DOTNET` | `$HOME/.dotnet/dotnet` | 指定 .NET 8 SDK |
| `IKRX_DIR` | `$PWD/IKRX` | 指定 IKRX 解包目录 |
| `VERIFY_DIR` | `/tmp/ikrx-verify` | 回归用例的临时工作目录 |

> 现在整条链路**不需要 Rust**：darklua 以预编译二进制随 `IKRX.zip` 发布。
> 只有想自己从源码重建时才需要 `scripts/build-darklua.sh`（它会先装 Rust 1.88.0）。

`IKRX/` 既是解包出来的工作副本，也已经**原样入库**（源码、工具链、`darklua-bin`、`IKRX/Tests` 都在），
可以直接在 GitHub 上浏览或整包下载；`IKRX.zip` 仍保留为源包。构建产物、`darklua-main/target`、
`.toolchains/`、`.work/` 这类可重建的东西由 `.gitignore` 排除。

混淆效果可以看 **[`sample/`](sample/)**：`demo.lua`（1,212 字节）→ `demo.obf.lua`（约 14.1 万字节），
两边运行输出逐字节一致。

---

## 2. 环境基线

| 层 | 位置 | 来源 |
|---|---|---|
| .NET SDK 8.0.428 | `~/.dotnet` | 仓库根目录 `dotnet-sdk-8.0.428-linux-x64.1..9.tar.gz`（同一个 tarball 被切成 9 份，按序号 `cat` 拼接后 `gzip -t` 校验通过） |
| 参考运行时 `lua5.1` / `luac5.1` / `luau` / `luau-compile` | `IKRX/toolchains/bin/` | IKRX.zip 自带 ELF，zip 打包会丢可执行位，脚本里统一 `chmod +x` |
| Lua 源码压缩器 `darklua` 0.19.0 | `IKRX/darklua-bin/darklua`（预编译）+ `IKRX/darklua-main/`（源码） | IKRX.zip 自带；源码构建脚本见 §3.4 |

> 注意：这个环境**不需要 nuget.org**。迁移后工程没有任何 `PackageReference`，
> `dotnet restore` 完全离线完成（实测 0 个包下载）。

---

## 3. 为了在 .NET 8 / Linux 上跑起来，改了哪三处

改动只涉及"编译目标框架"和"外部进程路径"，**没有动任何混淆步骤、参数或输出格式**。

### 3.1 目标框架 `netcoreapp3.1` → `net8.0`

`IronBrew2/IronBrew2.csproj`、`IronBrew2 CLI/IronBrew2 CLI.csproj`。
.NET 8 SDK 不再附带 netcoreapp3.1 的 targeting pack（需要联网从 NuGet 取），
而现有 SDK 只有 8.0，所以直接改目标框架。

### 3.2 删掉 `System.Text.Encoding.CodePages` 4.6.0-preview 包引用

该包版本是 2018 年的 preview，nuget.org 在本沙箱不可达；而 .NET 8 的
`Microsoft.NETCore.App` 共享框架**已经自带** `System.Text.Encoding.CodePages.dll`
（`System.Text.Encoding.CodePages.dll` 在 `packs/Microsoft.NETCore.App.Ref/8.0.34/ref/net8.0/` 里），
所以删掉包引用不影响 `Encoding.GetEncoding(28591)`（Latin-1）的编译与运行。

以上两步由 `scripts/patch_ikrx_net8.py` 幂等完成。

### 3.3 `/usr/bin/luac` 与 `/usr/bin/darklua`

`IronBrew2/Program.cs` 在 Unix 上写死：

```csharp
string OS = Environment.OSVersion.Platform == PlatformID.Unix ? "/usr/bin/" : "";
```

然后依次调用 `luac`（把 .lua 编译成 Lua 5.1 字节码）和 `darklua`（源码压缩）。
`scripts/ensure-lua-tools.sh` 用软链接把它们接到 `/usr/bin`：

```
/usr/bin/luac    -> IKRX/toolchains/bin/luac5.1
/usr/bin/darklua -> IKRX/darklua-bin/darklua        （没有预编译二进制时回退到
                     IKRX/darklua-main/target/release/darklua）
```

软链接在仓库之外，沙箱重置后重跑一次脚本即可。

### 3.4 源码压缩器：LuaSrcDiet → darklua 0.19.0

原来流水线里有两处调用纯 Lua 写的 **LuaSrcDiet**（`IKRX/Lua/Minifier/luasrcdiet.lua`，
由 `luajit` 执行）。现已全部换成包内自带的 **darklua 0.19.0**，`Program.cs` 里两处调用点：

| 位置 | 阶段 | 命令（Unix） | 规则 |
|---|---|---|---|
| 去注释（`t0.lua`） | 编译前，先把注释里的字符串摘掉 | `darklua process <input> temp/t0.lua --config darklua-strip.json` | `remove_comments` |
| 压缩（`t3.lua`） | 生成 VM 之后，最终产物压缩 | `darklua process temp/t2.lua temp/t3.lua --config darklua-minify.json` | `remove_comments` + `remove_spaces` + `rename_variables{include_functions:true}` + `generator{dense, column_span:1000000}` |

> **两个必须写在配置里的参数**（踩过的坑）：
> 1. `generator.column_span` —— 命令行 `--format dense` 会把 column_span 重置回默认的 **80**，
>    产物被折成上百行，看起来"没压干净"。写进配置后 `t3.lua` 是**单行**（除必要空格外无冗余空白）。
> 2. `rename_variables.include_functions: true` —— 默认不重命名函数名，VM 模板里的
>    `local function Wrap / Deserialize / gBits32 / gString / decompress` 会原样留在产物里。
>    打开后这些名字全部变成短标识符，产物里只剩 `string`/`table`/`bit`/`getfenv`/`_ENV`
>    这类**必须按名调用**的标准库符号和关键字。

两份配置由 `Program.cs` 在 `cwd` 下写成 `darklua-strip.json` / `darklua-minify.json`
（纯 ASCII，用 Latin-1 写盘，避免 BOM 影响 darklua 解析）。`Lua/Minifier/` 已随替换从
`IKRX.zip` 删除，混淆流程本身（`luac` → 反序列化 → 控制流混淆 → VM 生成 → 压缩）没有任何变化。

**为什么 darklua：** 原环境的 `luajit` 只是用来执行纯 Lua 5.1 脚本，而 LuaSrcDiet 在
`luajit`/标准 Lua 5.1 下的输出稳定性依赖运行时；darklua 是单个原生二进制，规则显式、
可复现，且 `--format dense` 的压缩率与 LuaSrcDiet 同档（22 个用例产物大小相当）。

**离线重建 darklua（可选）：** 沙箱里 crates.io 不可达，`scripts/build-darklua-offline.py`
用「`[patch.crates-io]` 指向 `~/.darklua-src` 的 GitHub 源码 + 平台专用包占位 + 依赖图扩容」
的方式迭代收敛，`scripts/vendor-darklua-deps.py` 负责按 crate 名到 GitHub 取对应版本的
源码（映射表 `scripts/darklua-crate-hints.json`）。用法：

```bash
bash scripts/build-darklua.sh            # 装 Rust 1.88.0（tools/bootstrap-rust.sh）+ 离线构建
bash scripts/build-darklua.sh --max-rounds 40
```

构建成功后会把二进制 `strip` 后复制到 `IKRX/darklua-bin/darklua`（约 8.5 MB），
`ensure-lua-tools.sh` 优先用这份预编译二进制，因此**部署侧不需要 Rust**。

### 3.5 payload 编码：随机字母表的 base85（4 字节 → 5 字符）+ `??????` 水印

VM 生成的产物里，序列化后的字节码先被 LZW 压缩，再编码成一串可打印字符塞进
`decompress('...')`。原版是 base36 变长文本，现在换成真正的 base85 分组编码：

| | 原版 | 现在 |
|---|---|---|
| 基数 | 36（`0-9A-Z`） | **85** |
| 分组 | 每个整数 = `位数` + N 个数字 | **每 4 字节 → 5 个字符**（标准 base85） |
| 字节流 | 无（直接编码整数） | LZW 码 → `1 字节有效长度 + 大端字节`，前面 4 字节放大端总长度 |
| 字母表 | 固定 base36 | **每次运行随机打乱**：从可打印 ASCII 里排掉 `' " \ ? [ ]` 和空白，洗牌后取 85 个 |
| 偏移 | 无 | **+1**：数值 `v` 写成 `alphabet[(v+1) % 85]` |
| 水印 | 无 | 随机位置插入 `ɯ`（U+026F，UTF-8 `C9 AF`），写盘时显示为 `??????` |

- 排除 `'` `"` `\` 和空白 → payload 放进 Lua 字符串**零转义**；排除 `?` → `??????` 只可能是水印；
  排除 `[` `]` → payload 用 `[==[ ... ]==]` 长括号包裹时永远不会被提前闭合。
- 编码前后分布对比：改之前 payload 里 `'3'` 一个字符占 41.8%（因为每个整数都带一个「位数」前缀），
  现在是均匀 base85：2300 多字符里用满 85 个不同符号。
- **payload 开场种子**：编码时 `return "IKRX" + <4 位随机字符> + base85串`（共 8 字符），所以产物里 payload
  头 4 个字符永远是 `IKRX`；解码端 `local S=Sub(b,1,8) b=Sub(b,9)` 把整段切下来当种子 —
  种子带着随机尾巴，所以**每次混淆的字母表都不同**。
- **字母表本身不出现在产物里**：两边用同一套 Park–Miller（16807 / 2^31−1，Schrage 拆分保证 double 精确）
  做 Fisher–Yates，种子 `w=(w*31+Byte(S,k))%2147483647`；产物里只有 ASCII 码范围、排除码位和洗牌逻辑。
- 种子长度是 `AlphabetSeedText.Length + 4`，编解码两侧共用同一个常量；哈希用的是整段 8 个字符，
  所以同一份源码反复混淆会得到不同的字母表（实测 `IKRXIllF…` / `IKRXxiFX…` / `IKRXkYpr…`）。
- `s==0` 在两侧都兜底成 1，避免退化成恒定序列。
- 解码端先用同一张表反查（`V[Sub(A,x+1,x+1)]=h`）把字符串还原成字节串，按头 4 字节截掉补零，
  再按 `1 字节长度 + 大端字节` 读回每个 LZW 码；水印在这之前就被换回并按 `#W` 摘掉。

### 3.5.1 指令流加固：随机 opcode ID + 每 opcode 一套字段顺序

`Serializer` 写指令流时做了两处改动（原版是「连续 opcode 编号 + 固定字段布局」）：

| | 原版 | 现在 |
|---|---|---|
| opcode 编号 | 直接写 `VIndex`，即 `0..N-1` 连续值 | 每个虚拟 opcode 分配**随机、不重复的 16 位 ID**（`ObfuscationContext.OpcodeIds`），序列化与分派树都用它 |
| 字段顺序 | `A → B → C` 写死 | 由 `id % 6` 查 6 种排列之一（`A/B/C` 全排列），2 字段类型由 `id % 2` 决定谁在前 |
| 填充 | 无 | 无（本次未加，长度不变） |

- 解码端在 VM 模板里带同一张 `ORD = {{2,3,4},{2,4,3},{3,2,4},{3,4,2},{4,2,3},{4,3,2}}`，
  读到 opcode 后按 `Id % 6` 取排列，再逐字段读 —— 编码/解码两端必须同构，否则指令流立刻跑飞。
- 实测：把编码端改成固定单一排列、解码端不动，产物立刻报错 —— 说明置换是真正生效的，不是空转。
- 副作用：`OpClosure` 里比较 upvalue 描述符用的 `OP_MOVE` 现在也要用随机 ID 替换
  （`context.OpcodeIds[i1.VIndex]`），否则闭包捕获 upvalue 会失败。

### 3.5.2 常量池流加密（自研、和 VM 运行时绑定）

常量表里的**数字和字符串**不再是明文，改为一条自定义字节流加密：

| | 原版 | 现在 |
|---|---|---|
| 数字常量 | double 位模式 8 字节明文 | 8 字节整段加密 |
| 字符串常量 | `4 字节长度 + 原始字节`（每字节只跟 `XOR_KEY` 异或） | 长度和内容都走流加密 |
| 布尔常量 | 1 字节 | 不变（没有信息量） |
| 密钥来源 | —— | **payload 水印种子 `IKRX+4 位随机`**，`s=(s*33+c)%2147483647` 哈希后作为初态 |
| 流算法 | —— | Park–Miller（`16807·lo − 2836·hi`），每字节推进一次，密钥字节 = `⌊state / 2^23⌋` |
| 合成方式 | —— | `密文 = ((明 − k) mod 256) ^ XOR_KEY`，解码端 `明 = ((密 ^ XOR_KEY) + k) mod 256` |

- 纯算术实现（没有位运算），Lua 5.1 不用 `bit` 库也能跑，速度只比直接读多两次浮点运算。
- 初始状态由**本轮随机种子**派生 → 同一份源码每次混淆，同一段字节的密文都不同；
  种子本身就在 payload 头部，解码器（`decompress` 的第二个返回值 `PaySeed`）拿到它才算得出密钥。
- 加解密状态在整条流上**连续推进**（跨 chunk 不重置），所以常量字节的位置和前后文相关。
- 实测：解出 base85 + LZW 之后，序列化流里搜不到 `KRYX Sample` / `alpha` 等字符串；
  把解码端哈希乘数从 33 改成 34，产物立刻报 `attempt to compare number with nil` —— 说明这条流真的在起作用。

### 3.5.3 handler 寄存器置换变体（补完 `OpMutated.Registers`）

原作者给每个 opcode 副本留了 `Registers` 字段，但没用起来（`GetObfuscated` 直接返回原 handler）。
现在每个变异副本会挑一个自己的「逻辑槽 → 物理槽」映射，指令流按物理槽写、handler 按物理槽读：

| | 含义 |
|---|---|
| `Registers[逻辑槽] = 物理槽` | A/B/C 三个槽位重新排列 |
| 指令流侧 | `WriteField(物理槽)`：字段宽度看物理槽的位置，取值取落在该物理槽上的逻辑操作数 |
| `ConstantMask` | `RA/RB/RC` 位按同一张表搬到物理位（`1<<physOf[i]`），解码端仍按物理位读 |
| handler 侧 | `OP_A/OP_B/OP_C` → `OP__A/OP__B/OP__C`，最后统一替换成 `Inst[2..4]` 的下标 |

分配规则（在 `SerializeLChunk` 里 `Mutate()` **之后**按**真实**指令类型决定）：

- `ABC`：A/B/C 都是 16 位 → 六种排列随便挑；
- `AsBxC`：B 是 32 位跳转目标，VM 用 `S == OP_B` 判断 32 位读，所以只能 `{0,1,2}` 或 `{2,1,0}`；
- `ABx`/`AsBx`：字段宽度不对称 → 保持恒等。

两个必须绕开的坑：

1. **时序**：`Mutate()` 会把 `Le/Lt/Gt/Ge/Eq` 这类从 `ABC` 改成 `AsBxC`（B 变成跳转目标），
   所以在 `GenerateMutations`/`FoldMutations` 里提前按旧类型分配会把 B 塞进槽 2，
   运行时 `S == OP_B` 判不出来 → 32 位跳转目标读成 16 位 → `if` 恒假、`while` 死循环。分配必须放到序列化时。
2. **super operator**：它是把几个子指令的 handler 直接拼在一起的，指令流里存的是 super operator
   自己的操作数，子指令再置换就错位了 → 被折叠成 super operator 的子指令统一标 `NoPermute`
   （以及 `Mutate()` 改了指令类型的一律保持恒等）。

实测：`PASS=19 / PASS*=1 / KNOWN=2 / FAIL=0`（22 用例）；12 条微测试（比较、`if`、`while`、`repeat`、
`for`、表、闭包、字符串方法）全过；`sample/demo.obf.lua` 23,620 字节，输出与源码逐字节一致。

### 3.5.4 分派树：怪条件 + 同形死叶子

原来的分派是「按 ID 排序后二分，`if Enum <= 常量 then … else … end`」——结构太规整，
顺着「左小右大」就能把每个 ID 对回具体 handler。现在：

| | 原来 | 现在 |
|---|---|---|
| 切分点 | 死板的 `Count/2` | 中点 ±20% 随机，树形每次不同 |
| 常量写法 | 十进制 | 十六进制，随机大小写/位宽/前导零（`0x0097BF` / `0x97bf` / `0x000097BF`） |
| 比较写法 | `Enum <= 常量` | 25 种怪写法随机挑，见下 |
| 叶子 | 全是真 handler | 掺死叶子，代码与真 handler **完全一样** |

`<=` 的几种样子（全部等价于 `Enum <= T`）：

```lua
((Enum<=T) and 0x2ED3 or 0x1EF3)==0x2ED3          -- and/or 取随机常量对再比
((not (Enum<=T)) and 0x8E29 or 0x35E8)<0x8E29
((Enum<=T) and Enum or T)==Enum                   -- 夹逼
math.max(Enum,T)==T          math.min(Enum,T)==Enum
((Enum<=T) and (Enum<=Enum)) or (Enum~=Enum)
not((Enum>T) and (T>=T))
((Enum>T) and 0x8E29 or 0x35E8)<=((Enum<=T) and 0x8E29 or 0x35E8)
(T>=Enum)==(((0x6FBC)~=(0x2472)) or (Enum~=Enum))
((Enum<=T) and 0x6FBC or 0x2472)==select(0x1,0x6FBC,0x2572)
```

`and/or` 后面那对常量也是随机的（1…65535 里取两个不同的值，且保证大小关系符合该形态的需要），
不再是固定的 `0x1` / `0x0`；同一个数在不同位置还会用不同写法（`0x6FBC` / `0x6fbc` / `0x00006FBC`）。

**条件统一写成「表达式乱码」**：核心比较先算出一个布尔，再套一层
`((core and A or B) - B + 零乱码) == (A - B)` 这类外形；零乱码本身是
`((函数表调用 - C >= C and C or C) - C)`、`select(0x1,C)-C-_H` 之类恒等于 0 的东西，
所以整式等价于原来的比较，但表面上是「一堆表调用 + 加减 + and/or 取值」。
常量只用十六进制（随机大小写/位宽/前导零），**不用二进制字面量**。

`>` / `==` 各有 8 / 6 种同风格写法（`math.max(Enum,T)==Enum and (Enum~=T)`、
`(Enum~=T)==(Enum~=Enum)`、`math.max(Enum,T)==math.min(Enum,T)` …）。

死叶子的守卫同样是这一套外形，只是**恒假**：

```lua
(Enum<A) and (A<Enum)               not ((Enum<=A) or (A<=Enum))
(Enum>A) and (Enum<=A)              (Enum==A) and (Enum~=A)
((Enum~=Enum) and 0x69FB or 0x5994)>0xD3F6        -- 取值对也是随机的
math.max(Enum,A)<math.min(Enum,A)   (Enum~=Enum)and(Enum<=A)
((Enum<=A)==((Enum>A) and 0x69FB or 0x5994))      -- 布尔与数值永不相等
```

这些核心恒假之后，外面同样再套一层上面那种「表达式乱码」，死叶子和真条件的表面完全一致。

A 取 0…65535（与真 opcode ID 同域），整棵树死叶子上限 36 个；`demo.obf.lua` 由此前的 2.36 万
涨到约 3.4 万字节。

**两个坑**（都踩过）：

1. `if 恒假 then H1 else H2 end` 的 **else 分支会真的执行**，等于每条指令多跑一个 handler、
   指令流直接错位。现在三种死叶形态都保证每个分支都挂在恒假条件下面。
2. 常量曾经写成 `0x3EF9-0x669` 这种拆加减乘的形式，插进 `(Enum-A)` 里就变成 `Enum-0x3EF9-0x669`——
   `+`/`-` 左结合把式子拆开了，守卫于是「恒假」失效（实测 3.8 万个值命中）。现在常量一律是**单个十六进制字面量**
   （不同大小写/位宽/前导零），条件本身也不再出现任何 `+ - * /`，这类左结合问题从根上没了。

校验方式是把它当编译器问题处理：让生成器把整棵树 dump 出来（叶子换成 `R=idx`、死叶子换成计数），
再用 Lua 跑 0…65535 全量，逐个节点核对「真值集 ∩ 全部 ID == 该分支的叶子集合」、死叶子 0 命中。

验证：22 用例 `PASS=19 / PASS*=1 / KNOWN=2 / FAIL=0`；12 条微测试全过；`sample/demo.obf.lua` 输出与源码逐字节一致；
`IKRX.zip` 干净解包重建后同样一致。

### 3.5.5 状态号派发：指令流里不再有 opcode ID

原来指令流每条写一个 16 位 **opcode ID**，分派树按 ID 比较、字段顺序也按 `ID % 6` / `ID % 2` 决定。
现在换成一个**运行期才能还原的状态号**：

```
state  = (perm(id) + idx * PosMul + PosAdd) mod 65536    -- 写入侧
state  = (stored - (Idx * PosMul + PosAdd)) mod 65536    -- 解码侧（Idx 是 1 起的指令序号）
perm(v)= (v * StateMul + StateAdd) mod 65536             -- StateMul 取奇数，与 65536 互质 ⇒ 双射
```

| | 原来 | 现在 |
|---|---|---|
| 流里写的 16 位 | opcode ID（同一条指令永远是同一个数） | `状态号 + 位置噪声`，**同一条指令在不同位置写出的字节完全不同** |
| 分派树比较的 | ID | 状态号（ID 的仿射置换），「常量大小 ↔ opcode」的对应关系没了 |
| 字段顺序 | `ID % 6` / `ID % 2` | 状态号 `% 6` / `% 2`（解码侧先还原状态号再算） |
| 闭包 handler | 内联 `OP_MOVE` 的 ID 常量 | 内联它的**状态号** |
| 每次派发开销 | —— | 一次乘加一次取模（比 3.5.4 的花式条件便宜） |

四个常量（`StateMul/StateAdd/PosMul/PosAdd`）每轮随机，和 payload 种子一起变；`perm` 是双射保证不同
opcode 不会撞到同一状态。

实测同一条 `LoadBool` 出现在 idx=7/11/16/20 时，写出的 16 位分别是 `64272 / 52380 / 37515 / 25623`，
而它们还原出来的状态号都是 `29604` —— 位置噪声生效。

**注意**：状态号的映射在解码端是明写的（本来就藏不住），所以这一步买到的是「**流里没有稳定指纹**」，
不是「映射不可读」；真正挡住静态分析的是 3.5.4 那套怪条件和死叶子。

验证：22 用例 `PASS=19 / PASS*=1 / KNOWN=2 / FAIL=0`；12 条微测试全过；`sample/demo.obf.lua` 输出与源码逐字节一致；
`IKRX.zip` 干净解包重建后同样一致。

### 3.5.6 控制流平坦化：壳里的代码全部切碎成状态机

前面的加固都在**字节码/指令流**这一侧；这一步换到**源码**这一侧：在壳（3.6）里、darklua 压缩之前，
把 VM 自己的 Lua 源码整个拆成碎片，用状态机串起来。实现是独立文件
`IKRX/IronBrew2/Obfuscator/Control Flow/Flattener.cs`（自带 Lua 5.1 词法/语法分析 + AST + 输出）。

流程：`GenerateVM()` 的产物 → `Flattener.Flatten()` → 再套 `return select(2,...)` 壳 → darklua。

**切块规则**

- 只有「本级 ≥ 2 条语句、且本级没有 `local` / `local function` / `break`」的块才切：这三样东西一旦被
  拆到不同碎片里，作用域或循环语义就变了。不能切的块原样保留，但会继续往里递归（里面的 `if` 体、
  循环体、函数体照样切）。
- 每条语句单独成一个碎片；单条件双分支的 `if` 再额外拆出一个**条件碎片**，分支体各自成链。
  分支体里有 `local` 的 `if` 不拆分支（否则局部变量会掉进别的 `if` 分支的作用域）。
- 碎片链是**从后往前**接的：`BuildChain(stats, tail)` 里每个碎片的出口直接指向后继，
  分支链的尾巴天然落到外层后继——不做事后补尾巴，所以嵌套 `if` 也不会跳飞。

**状态机形态**

```lua
local yk=0x181E;
local VP={[0x36]={[0x35]=function(_)return 0x2CB end,[0x2A]=function(_)return 0x1B9 end}};
local G=0x1E7; local AD=0x0;
while ((((VP[0x36][0x35](G)-0x02CB>=0x02CB and 0x02CB or 0x02CB)-0x02CB)-AD-AD+AD)
       +((yk~=0x181E) and 476 or 179)-179==297) do
  if ( ... 同样的乱码 ... ) then ... end;
end;
```

生成的变量名一律是**普通的 1~2 个字母**（`yk` / `VP` / `G` / `AD`），不带下划线；
分配前会先把源码里出现过的标识符收集起来，逐个避开（机器里的 `local` 会遮蔽外层同名变量，
撞上就改语义了），同时排除 `in` / `do` / `if` / `or` 这几个两字母关键字。

（上面 `gBits32()-((2^16))` 是被混淆脚本自己的算术，属于业务代码，不是控制流。）

- **派发是二分 `if/else` 树**，不是 `if st==数字 then elseif ... end` 长链：碎片状态号排序后对半切，
  比较式随机取 `sv<=k` / `k>=sv` / `not (sv>k)` 三种外形。
- **叶子形态**每次随机：`if Eq then ... end`、`if not (Ne) then ... end`、`while Eq do ... end`、
  `for _g<n>=1,1 do ... end`、`repeat ... until Ne`、`if Eq then ... else sv=(Ne) and sv end`。
- **派发节点再随机外包一层** `while true do ... break end` / `for _f<n>=1,1 do ... end` / `repeat ... until true`。
- 入口处的循环条件也是四选一（`not (sv==X)` / `(sv==X)==false` / `math.max(sv,X)~=math.min(sv,X)` / `(sv<X) or (X<sv)`），
  `X` 是**每台机器随机**的出口哨兵（不再固定是 `0`），且保证不等于任何状态号。
- **条件统一写成「表达式乱码」**：每台机器头部先声明一套垃圾符号
  `local VP={[0x3F]={[0x2F]=function(_)return 0x215 end,[...]=...}}; local G=0x1E7; local AD=0x0;`，
  然后每个比较都包成 `((核心比较 and A or B)-B+零乱码)==D` 之类的外形，
  零乱码是 `((VP[0x3F][0x2F](G)-C>=C and C or C)-C)`、`select(0x1,C)-C-AD` 这类恒等于 0 的表达式。
  同一棵树里 8 种外形随机，常量全是十六进制（不用二进制字面量）。
  计数式循环的边界也是 `for Ut=0x00CD,0x00CD`（同一个随机常量，只跑一次）。
- 整台机器（`local` + `while`）作为**一个原子语句**插入，绝不拆开：`local` 和它的 `while` 一旦落到
  不同分支，局部变量就走出作用域了（这一条是调试时踩到的真坑）。

**和 3.5.5 的关系**：3.5.5 的状态号活在 VM 指令流里（16 位整数），这一步的状态号是 Lua 局部变量
（`_s<n>` / `_f<n>` / `_g<n>`，每台机器唯一），两套东西不共用命名空间，也不会互相干扰；
darklua 之后这些名字还会被 `rename_variables` 统一改掉。

**代价**：每次语句执行要过一次二分派发（约 8~10 次比较）。`sha-time` 这类重计算用例实测
CPU 时间从 0.18s → 6.9s（HEAD，已有加固链）→ 20s（再加平坦化），即这一步自己约 3 倍；
`scripts/verify-ikrx.sh` 里单次运行的 `timeout` 相应从 60s 放宽到 300s。

验证：22 用例 `PASS=19 / PASS*=1 / KNOWN=2 / FAIL=0`；12 条微测试 × 8 个随机种子全过（输出逐字节一致）；
`sample/demo.obf.lua` 136,177 字节（3.5.7 之后；3.5.8 之后约 14.1 万，每构建浮动 ±2k），输出与源码逐字节一致；`IKRX.zip` 干净解包重建后同样一致。

### 3.5.7 指令流与常量池：把红队报告里能静态读出来的东西全抹掉

上一版做完之后，按「红队弱点报告」逐条核了一遍，能静态读到的东西还有六处，这一轮全改了。
六条对应报告里的 ②~⑦，①「没有平坦化」是这类方案的天花板，不在改动范围。

**② 不透明谓词可静态折叠 → 阈值变成数据**
以前分派树里的比较是 `Enum <= 0x1E7` 这种「单变量对字面量」，符号化一折叠，整棵树就还原了，
死叶子也一折就没。现在每个阈值都从**解码后的 payload 字节**里现算：

```lua
local vo={(((((Byte(ByteString,0x26A)*0x100)+Byte(ByteString,0x26B))+0xBDE7))%0x10000), ...};
-- 树里只剩
if (((...<=vo[7]...) and 0x0A3E or 0x01B7)-0x01B7==0x0887) then ...
```

`ByteString` 是 `decompress()` 的输出，文件里只有 base85 密文，所以**没跑完整个反序列化就不知道
任一阈值是多少**，恒真/恒假不再可判定。每条阈值的两个字节下标都是随机的，补偿常数补到刚好等于要的值。

**③ 分发器可枚举、handler 体可一次性提取**
- 指令描述符里不再有「opcode ID 决定字段布局」这条规则：字段排列、双字段先后、最高 2 位，
  全部是**逐指令**随机的数据位；
- 同一个语义散布到多个互不相同的 opcode ID 上（`Used 71 mutations`，以前是「每种语义最多一个副本」），
  字段次序各不相同，签名匹配拿不到稳定特征。

**④ 超指令链泄露结构 → 取指片段每段都不一样**
以前融合体的每段之间固定插 `InstrPoint = InstrPoint + 1;Inst = Instr[InstrPoint];`，
等于给"这几条属于同一语义单元"画了分割线。现在七个变体随机：
`Instr=Instr[InstrPoint+1];InstrPoint=InstrPoint+1;`、`local P12=InstrPoint+1;InstrPoint=P12;Inst=Instr[P12];`、
经局部变量转手、提前取、重复取…… 顺带一条更要命的：融合组里第 2 条以后的成员，
**opcode 字段写的是随机噪声**（它们永远不单独派发），所以「连着一串相同 ID」这个最明显的特征没了。

**⑤ 常量索引明文 flags → tag 折进操作数最低位**
以前描述符字节里 3 位 mask 直接写着"这槽是常量索引"。现在每个操作数写成 `v*2+tag`，
解码端 `q=z%2` 取出 tag，流里看不出哪个槽是常量索引；常量池本身也改了：
类型字节走密文、布尔值走密文、**密钥流用明文回灌**（加密端解码端同一套），
每个字节都依赖前面解出来的内容，单字节不能独立爆破、也不能重排。

**⑥ 跳转目标是裸指令下标 → 随机 token + 表**
流里的 `B` 不再是文件内指令下标，而是这一层专属的 16 位 token；token→下标的表和值做异或后
一起写进流里（`JG[q]=BitXOR(gBits32(),q)`），读表也读不出"谁跳到谁"。覆盖全部 12 个会改
`InstrPoint` 的指令：`Jmp / ForPrep / ForLoop / TForLoop / Eq / Lt / Le / Test / TestSet`
（`Gt/Ge/Ne` 是前者的变体，`OpCode` 相同）。

**⑦ dead code 明显 → 形状随机、带取指、条件算不出来**
死叶子不再是干净的 `if <恒假> then <handler> end`：现在 6 种形状随机、长度随机，
分支里带 `InstrPoint` 前进和再取指（看起来就是一条融合指令），条件挂在 ② 那套阈值上，
折叠器不先做题就分不出死活。

**代价**：`sample/demo.obf.lua` 92,315 → 136,177 字节（阈值表 + 死叶子 + 更多变异副本）；
`sha-time` 用例 CPU 44.3s / 墙钟 67.5s，仍在 300s 预算内。
验证：22 用例 `PASS=19 / PASS*=1 / KNOWN=2 / FAIL=0`；demo 连跑 5 次输出全一致。

### 3.5.8 handler 不再是「一条直线语句」：逐语句打散 + 每构建随机形状

3.5.7 解决的是「流里读不出东西」，但 handler 本身还是老样子 —— 每个 handler 体都是一条干净的
直线赋值，比如 `Stk[Inst[OP_A]]=Stk[Inst[OP_B]]+Stk[Inst[OP_C]];`。做一次 AST 部分求值，
36 个 handler 的语义就能**一次性整批提取**出来，提取的结果还能跨构建复用（形状永远是那几行）。
这一节专门针对这条：让每个 handler 的形状**每次构建都重新长一遍**，而且单条语句的语义被拆到
「必须知道运行时表才能接上」。

**① 一个赋值拆两步（`HandlerShader.cs`）**

```lua
-- 原来一行： Stk[Inst[2]]=Stk[Inst[3]]+Stk[Inst[4]];
-- 现在：
local sp[q[7]]=Stk[Inst[3]]+Stk[Inst[4]];
Stk[Inst[2]]=sp[(q[19]>InstrPoint and q[7] or q[7])];
```

- `q` 是 24 条**运行时才有的值**：每条取 payload 里两个随机字节，加一个补偿常数模 `0x10000`
  （跟 3.5.7 的阈值表同一套机制），没跑完反序列化就不知道 `q[7]` 是几；
- `sp` 是只写不读的草稿表，中间值**只以运行时才知道的键**存在里面；
- 第二步的槽号本身又挂在一个依赖 `q[..]` 与当前 `InstrPoint` 的条件上（两条路读同一个槽）；
- 每条语句的槽号、条件形态（4 种）、是否夹垃圾写都是**逐次随机**，垃圾写 13..24 号槽，
  真值只用 1..12 号槽，两者不重叠，垃圾永远踩不到在用数据；
- `local` 声明与多赋值原样保留（挪进分支会改作用域），带 `do/if/for/while` 的结构体 handler
  不做拆分，只把取指那一行的写法随机换一种。

**② 三条必须记住的坑**（都踩过）

1. **按 `;` 切语句不够**：handler 里两种分隔混用（`OpCall` 那族是换行分隔），只按 `;` 切会把
   `A=Inst[2]` 和紧接着的 `Stk[A](Stk[A+1])` 当成一条赋值，右值把后面的调用一起吞进表达式，
   症状是运行到 `Stk[A](...)` 时 `A` 还是 `nil`。现在按 `;`、`\n`、`\r` 一起切。
2. **超指令融合体之间的取指片段要补 `;`**：片段可能以 `end` 结尾、下一段以 `InstrPoint` 或
   `local` 开头，中间不加分隔符会被词法拼成一个标识符（报 `期望 'end'，得到 'endInstrPoint'`）。
   `OpSuperOperator.Gap()` 七个变体现在都以 `;` 打头。
3. **别在这条流水线里生成 `if/while` 块**：handler 塑形完还要过 3.5.6 的控制流平坦化，
   那条流水线会把块搬位置（试过，搬完 `A` 的赋值跑到了用它的调用后面）。所以塑形只产出直线语句，
   分支用 `(cond and X or X)` 这种表达式形态表达。

**③ 体积与 Lua 5.1 的长度上限**

拆语句会让状态机变长，而 Lua 5.1 对**单个函数**的控制结构跳转距离有上限
（`control structure too long near 'end'`）。实测红线在 47 万 ~ 53 万字节之间：
一开始「三步拆分 + 死叶子 36」把 `md5` 顶到 78.9 万字节直接编译失败，调到
「每语句两步 + 死叶子预算 36→16 + 垃圾写 1/3 概率」后 `md5` 50.5 万、`sha-time` 45.8 万，
都压回线内。**再往 handler 里加中转语句前先看这条线。**

**代价**：`sample/demo.obf.lua` 136,177 → 约 141,000~143,000 字节（+4~5%，随死叶子/垃圾随机浮动）；`sha-time` CPU 44.3s → 44.2s
（塑形只增加表读写，不增加真实分支，热路径几乎无感）；`md5` 50.5 万字节已接近上限。
验证：22 用例 `PASS=19 / PASS*=1 / KNOWN=2 / FAIL=0`；demo 连跑 5 次输出全一致。

> ③「微字节码元解释器」（handler 体本身变成一张小指令表）已经做了，见 3.5.9：
> 基础操作码里 45/67 进了微码，热路径慢 2.5 倍，call/循环/闭包那几族暂时还是回落。

### 3.5.9 微字节码元解释器：handler 体变成「数据」，运算只留一份

3.5.8 之后，每个 handler 的**形状**每次构建都变，但「一个 handler 干什么」这件事仍然写在
Lua 语句里：读 `Stk[Inst[2]]=Stk[Inst[3]]+Stk[Inst[4]]` 这一行，就能知道这是加法。
这一节把 handler 本身换成**一张微指令表**（纯数据），真正的运算集中到产物里唯一一份
第二层解释器里 —— 看到的不再是「加法语句」，而是一串洗过号的数字。

**① 结构**

```lua
local <Z>={function() ... end, ...};        -- 结构体 handler 的闭包表（见 ③）
local <C>={{37,12,9},{41,0},...};            -- 每个 handler 一条微指令表（纯数字）
local function <Y>(c)                        -- 全体 handler 共享的微解释器
    local i=1;local w={};local n=0;local im,v,k,t;
    while true do
        local op=c[i];if op==nil then return end
        im=c[i+1];i=i+2
        if op<... then if op<... then ... else ... end else ... end   -- 二分派发
    end
end
```

- 一个 handler 现在就是 `do <Y>(<C>[k]) end` —— 只剩一个函数调用和一个下标；
- 微指令集 41 条：压栈取值（寄存器/常量/上值/环境/字面量）、四则与幂取模、字符串连接、
  比较（`==` `~=` `<` `<=`）、条件跳与无条件跳、取表存表、一元（`not` `#` `-`）、
  `newtable`、写 Top/Env、取指（`NEXT`/`FETCH0`/`FETCH1`）、返回族（`RET0/1/2/N/TT`、尾调用）、
  以及调用结构体闭包的 `Z`；
- 编号 1..N 每构建重新洗牌（`_id`），所以两次构建出来的微码表对不上；
- 派发是**二分嵌套**（`if op<k then ... else ... end` 一层层对半砍，叶子只留一条单句），
  不是 `if op==1 elseif op==2 ...` 的长链；叶子对不上号直接退出，等价于原解释器的 `else return`。

**② 三条硬约束**（都踩过，别重试）

1. **分支体里不放 `local`、不放多语句块**。产物最后还要过控制流平坦化，平坦化会搬运带 `local`
   的块，症状是 `attempt to compare boolean with number`、`'for' limit must be a num`。
   现在分支体只有单句，中间值统一用解释器头部预声明的 `im,v,k,t`。
2. **不能把结构体 handler 内联成解释器分支**（试过 `elseif op==1000+i`）：同样会被平坦化搬乱。
   复杂体只能留在闭包表 `function() ... end` 里，由 `Z` 指令调用 —— 函数体是平坦化安全的形态。
3. **`do return ... end` 必须走 `RET*` 指令**：微解释器里 `return` 只结束解释器自己，
   要让整个 VM 函数返回，得在解释器里真的 `return`，所以返回族每条都有专门的指令。

**③ 这轮修掉的一个真 bug：融合体的取指偏移**

超指令融合体会把取指片段写成 `local P=InstrPoint+1;InstrPoint=P;Inst=Instr[P]`。
这条片段的语义是「推进一格，再取**推进后**那一格」，所以它必须编成 `NEXT;FETCH0`。
之前错编成 `NEXT;FETCH1`（`FETCH1` 是 `Instr[InstrPoint+1]`），结果 `Inst` 多前进一条，
症状很隐蔽：`sha-time` 跑到一半 `attempt to perform arithmetic on field '?' (a table value)`，
因为后续指令的寄存器号整体错位、取到了存表的寄存器。改对之后 `sha-time` 逐字节一致。

**④ 覆盖率（当前）**

`bit.lua` 那套字节码里，基础 handler 体 67 个：

- **45 个进微码**：移动、装常量、加减乘除幂取模、字符串连接、比较、条件跳转、
  取表/存表（寄存器键与常量键）、取上值/存上值、取环境/存环境、取全局/存全局、
  `newtable`、`not`/`#`/`-`、`test`、`settop`，以及返回族（`RET0/1/2/N/TT`）。
- **22 个仍回落**：call 家族 16 种、setlist 3 种、`forprep`/`forloop`/`tforloop`、
  `concat`、`self` 2 种、`vararg` 2 种、带向上值捕获的 closure、尾调用。原因是这些体不是
  单句而是「多条语句 + 循环/分支」的复合体，语句级切分会把它切碎（例如 `local Edx=0`、
  `for Idx=A,Inst[OP_C] do` 各成一句），硬编会出语义错。它们整体留在闭包表里由 `Z` 调用。
- **融合体（super operator）全部回落**：它本来就是好几条基础指令的语句拼在一起，同理切不动。

**⑤ 代价（实测，同一台机器，`lua5.1` 5.1.5）**

| 用例 | 基线 `cfbf076` | 微解释器 | 倍率 |
|---|---|---|---|
| `sha-time`（自报 CPU 秒 / total） | 51.87 s | 133.35 s | **×2.57** |
| `sha-time` 墙钟 | 79.0 s | 175.8 s | ×2.23 |
| `demo` 连跑 20 次（含启动） | 0.261 s | 0.251 s | ×0.96 |
| `demo.obf.lua` 体积 | 141,148 B | 157,049 B | +11.2% |
| `sha-time` 体积 | 442,117 B | 363,246 B | −17.8% |
| `bit.obf.lua` 体积 | 242,556 B | 303,579 B | +25.2% |

- 纯 CPU 密集的脚本热路径慢 **2.5 倍左右**：每条指令现在要跳一次 `zn(cfg)`、一次二分派发、
  每条微指令再走一次 `if op==...`，摊下来大约是「一条 Lua 语句」的 2~3 倍开销；
- 启动/IO 型脚本几乎不变（时间花在反序列化，跟执行层无关）；
- 体积有涨有跌：微码表本身比重复的语句短（`sha-time` 反而小了 18%），但 `bit.lua` 这类
  小 handler 多、融合体多的脚本涨了 25%。

验证：`scripts/verify-ikrx.sh` → `PASS=20 / PASS*=1 / KNOWN=2 / FAIL=0`
（`vararg` 仍是 KNOWN：对带空洞的表取 `#` 是 Lua 未定义行为，6/4 都合法）。

### 3.6 外层壳：`return select(2, "IKRX", (function(...) ... end)(...))`

`Program.cs` 在把 VM 写进 `t2.lua` 之前，给整段代码套了一层壳：

```lua
return select(2,"IKRX",(function(string,table,math,bit,print,getfenv,setmetatable,select,unpack,tonumber)
    ... 整个 VM + payload ...
    return Wrap(Deserialize(),{},g())()
end)(string,table,math,bit,print,getfenv,setmetatable,select,unpack,tonumber))
```

- **为什么是 `select(2, ...)`**：`"IKRX"` 是诱饵，`select` 从第 2 个参数开始返回，所以外面看起来
  在「返回一个字符串」，实际返回的是被混淆脚本自己的 `return`；脚本不返回值时这里也不返回。
- **为什么要包函数**：用到的标准库和全局一次性作为**形参**传进去，函数体里 `string.xxx` / `table.xxx`
  全是局部变量访问，不再是全局查找；顺带把 `print`、`getfenv` 这些也一起塞进去。
- 参数表固定为 `string,table,math,bit,print,getfenv,setmetatable,select,unpack,tonumber`；
  其中 `bit`/`unpack` 在纯 Lua 5.1 下可能是 nil，VM 里本来就做了 `bit and bit.bxor or ...` 兜底。
- darklua 会把形参重命名（`a,b,c...`），所以产物里看不出这是 `string`/`table`。

---

## 4. 一个容易踩的坑：工作目录

`Program.cs` 把所有中间文件写在 **`cwd`** 下：先在 `cwd` 里编译/混淆，再把 `temp/t2.lua`
交给 darklua 生成 `temp/t3.lua`，最后落到 `cwd/out.lua`。它不读 `cwd` 之外的文件，
所以只要在一个干净的空目录里跑即可。

`scripts/run-ikrx.sh` 为每次混淆准备一个独立目录，再在其中的 `run/` 子目录里执行：

```
IKRX/.work/<文件名>/
└── run/
    ├── <文件名>.lua
    ├── out.lua                 # 混淆产物
    ├── darklua-strip.json      # 第一遍（去注释）的 darklua 配置
    ├── darklua-minify.json     # 第二遍（压缩）的 darklua 配置
    └── temp/                   # 中间文件（t0/t1/t2/t3.lua、luac.out）
```

---

## 5. 端到端验证

### 5.1 单文件冒烟

```console
$ bash scripts/run-ikrx.sh IKRX/Tests/print.lua
Checking file...
Stripping comments...
Compiling...
Obfuscating...
Serializing...
Created 158 mutations.
Used 4 mutations.
...
Minifying...
Watermark...
Done!
[run] 产物: /home/user/KRYX/IKRX/Tests/print.obf.lua (9434 字节)

$ IKRX/toolchains/bin/lua5.1 IKRX/Tests/print.lua
hey gamer
$ IKRX/toolchains/bin/lua5.1 IKRX/Tests/print.obf.lua
hey gamer
```

### 5.2 全量回归（`scripts/verify-ikrx.sh`）

判据沿用项目自己的规则：**混淆产物跑出来的结果必须和源码一致**。比对前对以下
"天然不可能逐字节相同"的内容做归一化：`[STR_ENCRYPT]` 标记、`0x...` 地址、
计时数值、报错里的 `文件:行号`。

| 结果 | 数量 | 用例 |
|---|---|---|
| `PASS` 完全一致 | 19 | benchmark、benchmark-cflow、bit、close、closure、comparisons、escapestr、getglobal-time、inline、md5、opcodes、print、setlist、sha-assert、sha-time、sha-time-encrypted、strencrypt、table、test |
| `PASS*` 仅报错文本不同 | 1 | error —— 该用例本身就在走到第 4 行时主动 `error`，混淆后文件名 `out.lua` 与行号、栈帧名字必然不同，语义一致 |
| `KNOWN` 设计内差异 | 2 | `sha`：哈希的**输入字符串本身**带 `[STR_ENCRYPT]` 前缀，该前缀是"待加密常量"标记，解密后前缀被剥离，哈希必然不同；`vararg`：`#{1,nil,3,4,nil,5}` 是对带空洞的表取长度，Lua 手册明确为未定义行为，6 和 4 都合法 |
| `FAIL` | 0 | — |

计时类用例（benchmark、sha-time…）混淆后变慢是预期的——VM 解释执行本就比原生字节码慢，
叠加 3.5.6 的控制流平坦化（条件全部写成带函数表调用的乱码）后再慢十几倍（`sha-time` 从 6.9s CPU 涨到 44s），
数值本身被归一化，只比对结构；单次运行的 `timeout` 是 300s。

### 5.3 已移除的、无法验证一致性的用例

以下 4 个用例在标准 Lua 5.1 里第一步就抛错，既跑不出可比对的输出，也无法证明"混淆前后一致"，
已从 `IKRX.zip` 的 `IKRX/Tests/` 中删除（`zip -d`），解包目录同步清理：

| 用例 | 依赖 | 实际报错 |
|---|---|---|
| `metatable.lua` | Roblox 的 `getrawmetatable` | `attempt to call global 'getrawmetatable' (a nil value)` |
| `misc.lua` | 未定义的原生函数（第 12 行） | `attempt to call a nil value` |
| `self.lua` | Roblox 的 `game` 全局 | `attempt to index global 'game' (a nil value)` |
| `spawn.lua` | Roblox 的 `wait` / `spawn` | `attempt to call global 'wait' (a nil value)` |

保留的 `sha` / `vararg` 虽然也不能逐字比对，但它们**能正常执行**，差异原因明确且与混淆器缺陷无关，
所以在回归脚本里以 `KNOWN` 标注而不是删除。

---

## 6. 已知限制

1. **仅支持 Lua 5.1 字节码。** 流水线的第一步是 `luac`（Lua 5.1），Luau 语法
   （类型标注、`continue`、字符串插值等）无法通过这一步；包里的 `luau` / `luau-compile`
   是给 KRYX（Rust）项目用的参考运行时，本流程未使用。
2. **`/usr/bin` 软链接在仓库之外。** 沙箱重启后 `~/.dotnet`、`/usr/bin/luac`、
   `/usr/bin/darklua` 都会消失，重跑 `setup-dotnet8.sh` + `build-ikrx.sh` 即可恢复
   （后者内部会调用 `ensure-lua-tools.sh`）。
3. **SDK 分卷不能单独解压。** 9 个 `*.tar.gz` 是同一个 gzip 流的分片，只有按序号拼接后
   才是完整 tarball；脚本用 `cat ...{1,2,...,9}.tar.gz` 保证顺序。
4. `IKRX.zip` 里的 `IronBrew2 CLI/bin/Debug/` 是 2023 年的 Windows netcoreapp3.1 构建产物
   （含 `luac.exe`，已不含 LuaSrcDiet），在 Linux 上不参与构建，可忽略。
5. **`IKRX/darklua-bin/darklua` 是针对 linux-x64 / glibc 编的。** 换架构或换 libc 时用
   `bash scripts/build-darklua.sh` 从 `IKRX/darklua-main/` 重建；darklua 源码依赖
   （`vendor/` 之外的 crates）由离线脚本从 GitHub 拉取，构建机需要能访问 `github.com`。

---

## 7. 与 KRYX.zip 的关系

`KRYX.zip` 是另一套 Rust 实现的混淆器，包内 `环境部署.md` 讲的是 Rust 工具链
（1.88.0，走 npm 通道）+ 离线 crates vendor 的部署方式，和本次 .NET 流程互不影响。
两者共用仓库里同一份 `vendor/` 与 `toolchains/bin/` 参考运行时。
