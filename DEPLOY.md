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
| 压缩（`t3.lua`） | 生成 VM 之后，最终产物压缩 | `darklua process temp/t2.lua temp/t3.lua --config darklua-minify.json` | `remove_comments` + `remove_spaces` + `generator{dense, column_span:1000000}`（变量改名交给 `Obfuscator/Rename.cs`） |
| 排版（`out.lua`） | 语句一律用 `;` 隔开、只留必需空格（照 15.2 的 dense 格式） | 进程内 `Obfuscator/Minify.cs` | 小型 Lua 5.1 递归下降解析器定语句边界；解析不动就退回「换行换空格」 |

> **两个必须写在配置里的参数**（踩过的坑）：
> 1. `generator.column_span` —— 命令行 `--format dense` 会把 column_span 重置回默认的 **80**，
>    产物被折成上百行，看起来"没压干净"。写进配置后 `t3.lua` 是**单行**（除必要空格外无冗余空白）。
> 2. 变量改名**不用** `rename_variables` —— 它的字母表是 `a..z A..Z _ 0-9`，作用域里局部量
>    一多就会生成 `a0`、`B3` 这种带数字的名字。现在改由 `Obfuscator/Rename.cs` 做（纯字母，
>    见 §3.6 第 4 条），VM 模板里的 `local function Wrap / Deserialize / gBits32` 同样会被改成短名，
>    产物里只剩 `string`/`table`/`bit`/`getfenv`/`_ENV` 这类**必须按名调用**的标准库符号和关键字。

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

### 3.5 payload 编码：LZW → 逐字节仿射掩码 → 自定义字母表 base85 + 固定魔数头 `IKRX` + `??????` 水印

VM 生成的产物里，序列化后的字节码先被 LZW 压缩，再过一层**逐字节仿射掩码 XOR**，
最后编码成一串可打印字符塞进 `decompress([=[ ... ]=])`。原版是 base36 变长文本，
现在换成真正的 base85 分组编码：

| | 原版 | 现在 |
|---|---|---|
| 基数 | 36（`0-9A-Z`） | **85** |
| 分组 | 每个整数 = `位数` + N 个数字 | **每 4 字节 → 5 个字符**（标准 base85） |
| 字节流 | 无（直接编码整数） | LZW 码 → `1 字节有效长度 + 有效字节`；头部 2~4 字节放的是**码数**（不是字节数） |
| 字母表 | 固定 base36 | **每次运行随机打乱**：从可打印 ASCII 里排掉 `' " \ ? [ ]` 和空白，洗牌后取 85 个 |
| 偏移 | 无 | **+1**：数值 `v` 写成 `alphabet[(v+1) % 85]` |
| 水印 | 无 | 随机位置插入 `ɯ`（U+026F，UTF-8 `C9 AF`），写盘时显示为 `??????` |
| 加密 | 无 | **链式流密码**：`密 = (((明 − K1) mod 256) ^ K2)`，`K1/K2` 由状态派生，状态吃明文回灌，每 `NR` 字节重播种 |
| 包裹 | 引号字符串 | `[=[ ... ]=]` 长括号，等号层数 1~5 每轮随机（字母表里没有 `[`/`]`，永不提前闭合） |

- 排除 `'` `"` `\` 和空白 → payload 放进 Lua 字符串**零转义**；排除 `?` → `??????` 只可能是水印；
  排除 `[` `]` → payload 用长括号（等号层数每轮随机）包裹时永远不会被提前闭合。
- 编码前后分布对比：改之前 payload 里 `'3'` 一个字符占 41.8%（因为每个整数都带一个「位数」前缀），
  现在是均匀 base85：2300 多字符里用满 85 个不同符号。
- **payload 开场魔数头**：编码时 `return "IKRX" + base85串`，头 4 个字符就是**固定**魔数头；
  解码端 `local S=Sub(b,1,4) b=Sub(b,5)` 把整段切下来当种子。
- **字母表本身不出现在产物里**：两边用同一套 Park–Miller 形态的 LCG（Schrage 拆分保证 double 精确）
  做 Fisher–Yates，种子哈希 `w=(w*M+Byte(S,k))%Q`；产物里只有 ASCII 码范围、排除码位和洗牌逻辑。
- **③ 递推常数每轮随机**：模数 `Q`（1e9~2.147e9 的素数）、乘数 `A`、增量 `C` 与种子哈希乘数 `M`（17~96 的奇数）
  每次构建现挑，编解码两端内联同一组；`Q` 故意贴着 2^31 取，数值仍在 double 精确整数范围内。
  另一路旁挂的 `LcgCell` 烟幕（见下）用的是**另一组**独立随机常数。
- 种子长度固定 4（`SeedLength == #"IKRX"`）：种子（魔数头）本身没动，但字母表还要过一遍随机递推，
  **所以即使魔数头相同，两次构建的 base85 字符表也不同**。
- `s==0` 在两侧都兜底成 1，避免退化成恒定序列。
- 解码端先用同一张表反查（`V[Sub(A,x+1,x+1)]=h`）把字符串还原成字节串，按头部长度字段切掉补位，
  再按 `1 字节长度 + 有效字节` 读回每个 LZW 码；水印在这之前就被换回并按 `#W` 摘掉。
- **⑤ 容器格式每轮随机**：长度头宽度 2~4 字节（按原始长度自动放大到够用）、长度头字节序随机、
  LZW 码的有效字节序随机、尾部补位字节是 0~255 的随机值（解码端按长度截掉，不依赖补的是 0）、
  payload 长括号层数 1~5 随机。四处都不影响兼容性，但让任意两份产物在字节布局上对不上。
- **解码器每轮现拼、控制流每次都不一样**：状态号从随机起点按随机步长递增（不连续、不按顺序），
  0~2 对相邻线性步骤会被随机合并，base85 主循环有 50% 概率拆成「算一块 5 字符」+「吐 4 字节」两态，
  于是 handler 数量、每组分支数（2~3）、二分树的切点与左右顺序、条件写法（`s<=x` 或 `s>x`）都在变。
- **解码器本身照 15.2 拆成“handler 表 + 状态机”**：不再是一个大函数，而是
  `local PayFn={}` 里 6~9 个数字键 handler（`PayFn[17]/[29]/[41]/[53]/[66]/[78]` 这一组键号每轮都不同），
  每个 handler 自己带两个分支（靠传入的状态号 `s` 选：`if s<=17 then … return 18 else … return 29 end`），
  只负责一件事（切种子 / 建池+哈希 / 洗牌+建表 / 水印+base85 / 取长度+字典初始化 / 读码+主循环 / 收尾），
  状态号随手挑、不连续；线程变量全塞在一个结构体 `PaySt` 里（共 17 个逻辑槽），
  **④ 槽位下标每轮洗牌**：17 个槽从 `1..26` 里不重复地随机挑，这次构建里密文可能是 `T[2]`、结果在 `T[19]`，
  下次就全变了（`PayRun` 自己是 `PaySt[n]`，handler 里统一走 `T[n]`），
  循环靠“返回自己那个状态号”实现。驱动是 `PayRun` 里的一棵**二分派发树**：
  `if s<=30 then if s<=18 then s=PayFn[17](…) else s=PayFn[29](…) end else if s<=54 then …`，
  叶子只调一个 handler，跟 15.2 的 `while … if X<=20 then … j:Yv(…)` 同形。
- **payload 层的链式流密码（照 15.2 的形态）**：加在字节层、base85 之前——输出的仍是可打印字符，
  但已经是真正的密文。解码端在 base85 还原出 4 字节的那一刻就地逐字节解：
  `t[n]=Char((Xor8(C,K2)+K1)%256)`，解出来立刻拿**明文**回灌状态。
  **高熵**：同一字节换个位置、换个前缀，密文就完全不同；`K1/K2` 由状态派生（两字节），
  状态回灌 `S=(S·Mul + 明·MB + CK + n·CP)%Mod`、`A=(A·AB + 明)%Mod`，每 `NR` 字节 `S=(S·RA + A + n)%Mod` 重播种。
  纯 Lua 5.1 没有 `bit32`，所以 `Xor8` 用**查表**实现，不依赖任何位运算库；
  **⑥ 表的几何每轮随机**：把 8 位拆成「低 p 位 / 高 8−p 位」（p 取 2~4），于是低半/高半各用一张
  `2^p × 2^p` 表（高半用 `2^(8−p) × 2^(8−p)`），运行时双层循环现拼；
  p=4 时退化成原来的 16×16 形态，p=2 就是 4×4 配 64×64。
  `Mod/SM/Mul/MB/CK/CP/NR/RA/AB/D2` 又是**独立的一套随机常数**（和常量池、指令块都不共用）。
- **2^28 的 LCG 烟幕**：旁挂一个 `local LcgCell={seed};local LcgStep=function(t)t[1]=(a*t[1]+c)%268435456;return t[1] end`，
  常数每轮随机、**从不调用**——只为在产物里留下 15.2 那种 `%2^28` 的递推痕迹。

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
| 密钥来源 | —— | **payload 魔数头 `IKRX`**，`s=(s*SM+c)%Mod` 哈希后作为初态（`SM/Mod` 每轮随机） |
| 流算法 | —— | 两个密钥字节 `K1=⌊CSt/D1⌋%256`、`K2=⌊CSt/D2⌋%256`，每字节推进一次 |
| 合成方式 | —— | `密文 = (((明 − K1) mod 256) ^ K2) ^ XOR_KEY`，解码端 `明 = ((密 ^ XOR_KEY ^ K2) + K1) mod 256` |
| 回灌 | —— | `CSt = (CSt·Mul + 明·MB + CK + n·CP) % Mod`（`n` = 已读常量字节数） |
| 重播种 | —— | 每 `NR` 个字节 `CSt = (CSt·RA + CAcc + n) % Mod`，`CAcc = (CAcc·AB + 明) % Mod` |

- 纯算术实现（没有位运算），Lua 5.1 不用 `bit` 库也能跑。
- **参数每轮随机**：`Mod`（10 亿~21 亿的素数）、`SM/Mul/MB/CK/CP/NR/RA/AB/D2` 全在 `GenerateVM` 里现挑，
  写端 `Serializer` 和读端 VM 模板内联同一组；`D1 = Mod / 256` 跟着 `Mod` 走。
  所有乘积都压在 `2^53` 以下，保证两端 double 精确一致。
- **密钥流依赖明文**：回灌里带着刚解出来的字节，每 `NR` 个字节还要拿「明文累加器」重新播种 ——
  第 n 个字节的密钥取决于前 n-1 个字节解出来的内容，所以单字节不能独立爆破、字节也不能重排。
  另外 `n`（已读常量字节数）也参与回灌，等于把运行时的读取进度绑进了密钥。
- 初始状态由**本轮随机种子**派生 → 同一份源码每次混淆，同一段字节的密文都不同；
  种子本身就在 payload 头部，解码器（`decompress` 的第二个返回值 `PaySeed`）拿到它才算得出密钥。
- 加解密状态在整条流上**连续推进**（跨 chunk 不重置），所以常量字节的位置和前后文相关。
- 实测：解出 base85 + LZW 之后，序列化流里搜不到 `KRYX Sample` / `alpha` 等字符串；
  改了任意一个参数（或把 `K1/K2` 的还原顺序弄反）产物立刻报 `attempt to compare number with nil` —— 说明这条流真的在起作用。

### 3.5.2a 「不完全消费」+ 无自校验 + 诱饵

破解者最爱的东西是**正确性预言机**：只要解码器里有一处「校验通过才继续」，就能拿它当黑盒 oracle 暴力试参数。
所以这一层刻意做成「怎么读都读不完、读错了也不会当场报」：

| 手法 | 具体做法 |
|---|---|
| 尾巴不消费 | 加密流末尾额外写 1~8 个**随机字节**；LZW 循环按「已读码数 < 头部记的码数」停，这些字节永远读不到 |
| 头部语义错位 | 头部存的是**码数**而不是字节数，`HdrBytes` 宽度、字节序每轮随机；找不到「长度 = 剩余字节数」这种不变量 |
| 诱饵字段 | 头后面跟 1 个随机字节，解码端读进来做一次 `CH=(CH*7+n)%251` 的**假运算**然后丢掉 —— 看起来像校验位，其实没有校验 |
| 不做长度核对 | 解码端从不检查「是不是正好读完」「`#q` 是否等于某个值」；多余的字节既不报错也不影响结果 |
| 状态错位 | 链式状态、tick、尾巴长度都不出现在任何固定偏移上，改一个字节只会在下游产生垃圾，不会立即抛错 |

- 结果：拿「产物能不能跑」当 oracle 的价值大幅下降 —— 错误会以「数据看着像但结果不对」的形式出现，而不是「解析失败」。
- 同样适用于常量池和指令块：这两条流的长度都由语义（常量个数、指令条数）决定，尾部同样留了不消费的字节。

### 3.5.2b 指令块独立流密码 + 逐指令 tick（密钥跟运行时走）

常量池那套只管常量；**指令块（`Instructions` 段）另有一条自己的流密码**，两套状态、两套常数、两个初态盐，互不相干：

| | 含义 |
|---|---|
| 初态 | `IZ = 0; for Idx=1,#PaySeed do IZ=(IZ*SM + Byte(PaySeed,Idx)*3 + 1) % IQ end` —— 和常量池那条**刻意错开一个 `*3+1`** |
| 每字节 | `K1=⌊IZ/ID1⌋%256`、`K2=⌊IZ/ID2⌋%256`，`密 = (((明−K1) mod 256) ^ K2) ^ XOR_KEY` |
| 回灌 | `IZ=(IZ·IMul + 明·IMB + ICK + n·ICP) % IQ`，`IW=(IW·IAB + 明) % IQ`，每 `INR` 字节 `IZ=(IZ·IRA + IW + n) % IQ` |
| 逐指令 tick | 每条指令读/写完，`IZ=(IZ·ITA + opcode号·ITB + 指令序号·ITC) % IQ`，`IW=(IW+opcode号) % IQ` |

- **指令条数本身也在里面**（`for Idx=1,Ix32()`）：连「这个 chunk 有多少条指令」都读不出来。
- `opcode 号` 用的是**读端还原后**的那个值（写端先减掉位置噪声再 tick），融合组里的 decoy 成员写的是随机状态号，tick 也跟着那个随机值走 —— 所以同一条指令在不同位置、不同编号下的密文完全不同。
- 子 chunk 不重复叠 `XOR_KEY`：内层 `IB` 只出流密码密文，外层 `Write` 统一叠一次，读端仍然解一次。
- **参数同样每轮随机**：`IQ`（10~21 亿素数）、`ISM/IMul/IMB/ICK/ICP/INR/IRA/IAB/ID2/ITA/ITB/ITC`，
  与常量池那组完全独立 —— 两条流各有一套数字，静态上看不出它们之间有任何共同的递推痕迹。
- 读端写法照 15.2：`IxK / IxM / Ix8 / Ix16 / Ix32 / IxT` 一串短名小函数，`math.floor` + 纯算术，靠 `Ix8` 逐字节读、`Ix16/Ix32` 拼小端。
- 实测：`sha` 用例 3.59 s → **4.46 s**（+24%，序列化/反序列化每字节多几次浮点运算；VM 执行本身不受影响）；
  把 `ITB` 改一个数、或把 tick 的 `opcode 号` 换成常量，产物立刻崩 —— 说明 tick 真的参与了解密。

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

### 3.5.4 分派树：随机切分点 + 阈值来自 payload

分派是「按状态号排序后二分」：`if Enum <= T then 左半 else 右半 end`。这里早期堆过很多东西
（25 种怪条件、`and/or` 取值、`math.max/min`、`select` 外壳、36 个和真 handler 长得一模一样的死叶子），
现在**全部删掉**，只留两条还站得住的：

| | 早期 | 现在 |
|---|---|---|
| 切分点 | 死板的 `Count/2` | 中点 ±20% 随机，树形每次不同 |
| 条件 | 25 种怪写法 / 乱码外壳 | 一句朴素比较 `Enum<=T` / `Enum>T` / `Enum==T`，正反两种写法随机 |
| 阈值 `T` | 字面量 | 从阈值表取，值由 payload 字节现算（见 3.5.7 ②） |
| 死叶子 | 掺与真 handler 完全一样的假分支 | 已删 |

为什么删：怪条件只在「静态折叠器」面前有用，而产物本身已经短到能一眼看完；它只会让体积和常量池
一起膨胀，还要额外维护「恒假守卫不能写成会执行的 else」这类陷阱。

历史（留个记号，别重做）：死叶子用过 `(Enum<A) and (A<Enum)`、`math.max(Enum,A)<math.min(Enum,A)`、
`((Enum<=A)==((Enum>A) and h or l))` 这类恒假外形（A 取 0…65535）；踩过的坑是
`if 恒假 then H1 else H2 end` 的 **else 会真的执行**（指令流直接错位），以及把常量写成 `0x3EF9-0x669`
插进比较式后被 `+`/`-` 左结合拆开、守卫失效。

验证：`sample/demo.obf.lua` 约 3.9 万字节（每构建浮动），输出与源码逐字节一致；22 用例 `FAIL=0`。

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
不是「映射不可读」；真正让静态分析变麻烦的是 3.5.7~3.5.9 那几层（阈值表、指令描述符、微码表）。

验证：22 用例 `PASS=19 / PASS*=1 / KNOWN=2 / FAIL=0`；12 条微测试全过；`sample/demo.obf.lua` 输出与源码逐字节一致；
`IKRX.zip` 干净解包重建后同样一致。

### 3.5.6 已移除：控制流平坦化与「表达式乱码」条件

这一节原来记录的是两件事，现在**两项都整段删掉了**（代码、调用点、文档一起），留个记号免得后来人再翻旧账：

- `IKRX/IronBrew2/Obfuscator/Control Flow/Flattener.cs`（约 1,200 行，自带 Lua 5.1 词法/语法分析）：
  把壳里的 VM 源码切成碎片、用 `while` + 二分派发状态机串起来；
- 「表达式乱码」条件：把每个控制流比较包成 `((core and A or B)-B+零)==D`、
  零乱码里带函数表调用的一坨表达式（VM 分派树和 Flattener 两处都用）。

**为什么删**：收益与代价不成比例。

| 指标 | 有平坦化 + 乱码 | 删掉之后 |
|---|---|---|
| `sample/demo.obf.lua` | 156,367 B | 33,804 B |
| `sha-time` CPU（`lua5.1`） | 133.4 s | 63.7 s（墙钟 66.7 s） |
| `sha-time` 产物 | 363,246 B | 139,425 B |
| `bit.obf.lua` | 303,579 B | 103,720 B |
| `demo` 连跑 20 次 | 0.251 s | 0.112 s |
| 可读性收益 | 只是在「已经拆碎的 handler + 洗号指令流」外面再套一层噪声 | 无 |

也就是说，3.5.7 / 3.5.8 / 3.5.9 已经把 handler 形状、指令流、常量都打散了，
再叠一层源码级状态机只是把体积翻三倍、CPU 拖慢十倍，读代码的人并不会因此多绕一步。

**删除时暴露的一个真问题**：生成器是**按片段首尾相接**拼 Lua 代码的，handler 体自己可能以 `;`
收尾，后面又紧跟取指片段 `InstrPoint=InstrPoint+1;Inst=Instr[InstrPoint];`，于是产物里有 `;;`。
Lua 5.1 的 `chunk ::= {stat [';']}` 不允许空语句，`luac` 直接报 `unexpected symbol near ';'`。
以前是 Flattener 自带的手写解析器把这个非法输入「吃」下去了（它重排时顺手把空语句丢了），
删掉之后必须自己处理：新增 `IKRX/IronBrew2/Obfuscator/LuaText.cs`，
在写 `temp/t2.lua` 之前把相邻空语句折叠掉（`LuaText.CollapseEmptyStatements`，
会跳过短字符串 / 长括号 / 注释，字符串里的 `;` 不会被误伤）。

### 3.5.7 指令流与常量池：把红队报告里能静态读出来的东西全抹掉

上一版做完之后，按「红队弱点报告」逐条核了一遍，能静态读到的东西还有六处，这一轮全改了。
六条对应报告里的 ②~⑦，①「没有平坦化」是这类方案的天花板，不在改动范围。

**② 不透明谓词可静态折叠 → 阈值变成数据**
以前分派树里的比较是 `Enum <= 0x1E7` 这种「单变量对字面量」，符号化一折叠，整棵树就还原了。
现在每个阈值都从**解码后的 payload 字节**里现算：

```lua
local vo={(((((Byte(ByteString,0x26A)*0x100)+Byte(ByteString,0x26B))+0xBDE7))%0x10000), ...};
-- 树里只剩
if Enum<=vo[7] then ...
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

**⑦ dead code 明显 → 直接的结论：把死叶子删了**
早期靠「掺与真 handler 一样的假分支」来掩护树形；现在死叶子和它的怪守卫全部移除，
树形由随机切分点 + 阈值表（②）来隐藏。少一层噪声，体积少四分之一。

**代价**：删掉死叶子与怪条件之后 `sample/demo.obf.lua` 反而从 92,315 降到 3.9 万字节左右；
`sha-time` 用例 CPU 44.3s / 墙钟 67.5s 的老数据已过时，见 5.2。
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
3. **塑形只产出直线语句**：分支用 `(cond and X or X)` 这种表达式形态表达。
   这条现在是风格约束（形状里不露出块结构），不再是硬约束 —— 3.5.6 的平坦化已经删了。

**③ 体积与 Lua 5.1 的长度上限**

拆语句会让状态机变长，而 Lua 5.1 对**单个函数**的控制结构跳转距离有上限
（`control structure too long near 'end'`）。实测红线在 47 万 ~ 53 万字节之间：
历史上「三步拆分 + 死叶子 36」曾把 `md5` 顶到 78.9 万字节直接编译失败，调到
「每语句两步 + 死叶子预算 36→16 + 垃圾写 1/3 概率」后才压回线内（死叶子现在已整块删除）。
**再往 handler 里加中转语句前先看这条线。**

**代价**：塑形只增加表读写，不增加真实分支，热路径几乎无感；当年这一步让 `demo.obf.lua`
从 136,177 涨到约 141,000~143,000 字节（+4~5%，随垃圾写随机浮动），现在的基线见 5.2。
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

- 一个 handler 现在就是 `<Y>(<C>[k])` —— 只剩一个函数调用和一个下标；
  早期版本外面还包一层 `do … end`（占语句位、隔离作用域），后来发现 block 对单条语句没有语义作用，
  改成让 `Minify.cs` 在排版时统一拆掉：现在产物里的 `do` 只剩 `while … do`、`for … do`
  和个别「`return` 后面还有死代码」的 `do return … end`；
- 微指令集 41 条：压栈取值（寄存器/常量/上值/环境/字面量）、四则与幂取模、字符串连接、
  比较（`==` `~=` `<` `<=`）、条件跳与无条件跳、取表存表、一元（`not` `#` `-`）、
  `newtable`、写 Top/Env、取指（`NEXT`/`FETCH0`/`FETCH1`）、返回族（`RET0/1/2/N/TT`、尾调用）、
  以及调用结构体闭包的 `Z`；
- 编号 1..N 每构建重新洗牌（`_id`），所以两次构建出来的微码表对不上；
- 派发是**二分嵌套**（`if op<k then ... else ... end` 一层层对半砍，叶子只留一条单句），
  不是 `if op==1 elseif op==2 ...` 的长链；
- 叶子对不上号的那个 `else` 分支里**不再写 `return`**：每次构建从 25 条「看着像真的、其实细节全错」
  的微指令里随机挑一条填进去，例如 `bi[aa]=bi[aa]^S`（幂运算，真表里没有）、
  `S=bi[aa]bi[aa]=bi[aa]+S`（加法但忘了弹栈）、`bu=bt[bC[cI] ]+1`（跳转偏一格）、
  `bA[bC[cI+1] ]=bi[aa]aa=aa-1`（写表少一次下标）之类。它们**永远不会执行**——
  `op` 只可能是 1..N 的合法值，非法值在循环头 `if op==nil then return end` 就收摊了——
  所以错位不影响语义，纯粹是让人没法再靠 `else return end` 反推出「哪些才是真分支」。
  代价是每条假分支和真分支长得几乎一样，反编译器也没法按「空分支」把它们挑出来。

**② 三条硬约束**（都踩过，别重试）

1. **分支体里不放 `local`、不放多语句块**：中间值统一用解释器头部预声明的 `im,v,k,t`。
   这样每个分支都是一条单句，体积最小，也让二分派发保持「纯嵌套 `if`」的形态。
2. **不能把结构体 handler 内联成解释器分支**（试过 `elseif op==1000+i`）：那些体是多语句 +
   循环/分支的复合体，一旦内联，派发树会膨胀到百万字节级，直接顶穿 Lua 5.1 单函数的跳转距离上限。
   复杂体只能留在闭包表 `function() ... end` 里，由 `Z` 指令调用。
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

### 3.5.9a 微码表不再内联：整表并进同一条加密字节流

3.5.9 把 handler 换成了「数据」，但那张数据表本身还是以字面量内联在 VM 里：

```lua
local <C>={{37,12,9},{41,0},{12,33,7,0},...};   -- 条数、每条长度、编号分布全在明面上
```

这一节把整表挪进 3.5.2a 那条已经被链式流加密过的字节流，产物里不再出现任何数字矩阵。

**① 为什么必须重排时序**

微码程序是**按需生成**的：`MicroCode.Program()` 在每个 handler 编译时顺手插一条（同样的微码去重）。
原来 payload 在 handler 编译**之前**就压好写进 VM 了，那时表还没齐 —— 这是这条路前两版
（把表写进流、或塞进 `getfenv` 环境）全部跑飞的原因：表在变，流已经定稿。

现在顺序倒过来：

1. 先跑完 handler 编译，`micro` 的 `_progs` 定型；
2. 再序列化 chunk（`Serializer` 实例留着，不释放）；
3. `Serializer.AppendMicro()` 把整表按「`[条数][每条长度][32 位值高半 / 低半]`」接在同一条流后面，
   每个字节和其它普通字节一样叠 `^PrimaryXorKey`；
4. payload 里用一个**定长占位符** `\u0007PAY\u0007` 先占位，拿到最终 `bs + tail` 再 `Compress()`，
   用 `CompressedToString()` 压成等长文本回填。

因为压缩后的长度会变大，`HdrBytes`（码数头的字节数）在回填前按新长度重新校验一遍再编码 ——
写端和读端必须用同一个值，所以这一步放在 `CompressedToString()` 之前。

**② 读端怎么找到表**

chunk 主体读完时 `Pos` 并不在流尾：3.5.2a 故意留了一段「未消费尾巴」，`Pos` 停在中途。
顺着 `Pos` 往后读会读到尾巴，全错。

所以流尾固定 4 个字节写「本段长度 L」（小端、每字节叠 `^XOR_KEY`），读端直接：

```lua
local h=#ByteString
local L=0 for k=0,3 do L=L+BitXOR(Byte(ByteString,h-k),xk)*256^(3-k) end
Pos = h-3-L      -- 正好落在表的第一个字节
```

尾巴多长、表多长都不用写死 —— 尾巴爱留多长留多长。

**③ 递归守卫**

`Deserialize()` 对每个子 chunk 都递归调用一次，取表这段如果照直写，每个子 chunk 读完都会
把 `Pos` 拽到表头，后面的解析立刻错位（实测症状：`attempt to compare number with nil`，
崩点每次不同）。所以加一个深度计数：

```lua
DP = DP + 1                    -- Deserialize() 入口
...
DP = DP - 1
if DP == 0 then <取表> end     -- 只有最外一层读完才取
return Chunk
```

**④ 效果**

- VM 里原来的 `local <C>={{...},...}` 变成 `local <C>=MT;`，表在产物中**一次都不出现**；
- 表内容、条数、每条长度、编号分布都只能等载荷解完、chunk 反序列化完才拿得到；
- 强度上这是**纯静态消特征**，不是新的一层加密：在 `_y` 入口断点照样能 dump 出整张表。

验证：10/10 构建 `luac5.1 -p` 通过且输出与明文一致；`scripts/verify-ikrx.sh` →
`PASS=20 / PASS*=1 / KNOWN=2 / FAIL=0`。`sample/demo.obf.lua` 101,827 B（上一版 101,894 B，基本持平）。

### 3.5.10 去指纹：删 banner、固定魔数头、统一错误包装

三轮加固之后，产物里还留着几处「一眼就知道是谁做的」的明文，这一节清掉：

| 指纹 | 之前 | 现在 |
|---|---|---|
| 文件头 | `--[[ IronBrew:tm: obfuscation; Version 2.7.0 …（ASCII 艺术） ]]` | 直接不写 banner，产物第一行就是 `return setmetatable({…},{}):字母()(...)` |
| payload 头 | `IKRX` + 4 位随机 | 固定魔数头 `IKRX`（见 3.5），不含版本、不含随机段 |
| 运行时错误 | `ERROR IN IRONBREW SCRIPT [LINE n]: …`，且带内部行号 | `IKRX: <msg>`，消息里的 `文件:行号:` 被剥掉 |

**错误包装的实现**（`VMStrings.VMP3` / `VMP3_LI`）：

```lua
local zC = function(m)
	m = GSub(ToStr(m), '^[^:]*:%d+:%s*', '')   -- 去掉 "out.lua:12: "
	return (GSub(m, '[\r\n\t]+', ' '))
end;
local zR, zN = Rv(XPCall(function() return Wrap(Deserialize(),{},GetFEnv())() end, zC))
if not zR[1] then Error('IKRX: ' .. zR[2], 0) end
return Unpack(zR, 2, zN);
```

- Lua 5.1 的 `xpcall(f, h)` **不能传参**，所以入口包一层零参闭包；
- `Rv` 是模板里已有的「打包多返回值 + 计数」helper，所以 `return Unpack(zR, 2, zN)` 能原样透传多返回值；
- `error(msg, 0)` 的第二参是 0：不要 Lua 再补一个「文件:行」；
- 前缀是固定串 `IKRX`（常量 `Generator.MagicText`），不随机；
- 保留行号模式（`PreserveLineInfo`）时，前缀变成 `IKRX:<line>: <msg>`，`line` 取自 `Chunk[7][InstrPoint]`。

实测：故意在脚本里 `print(nil.x)`，混淆产物报 `IKRX: attempt to index field '?' (a nil value)` ——
内部文件名与行号都不再出现，只剩统一前缀。回归仍是 `PASS=20 / PASS*=1 / KNOWN=2 / FAIL=0`
（`error` 用例本来就是「仅报错文本不同」那一档）。

**外壳的明文指纹也已经清掉**：旧的诱饵串 `select(2,"IKRX",(function(…))` 不再出现，外壳换成 Luraph 15.2
同形状的 `return setmetatable({…}, {}):字母()(...)`（见 3.6），里面只剩随机字母键和数字键。

### 3.5.11 取指：指令拆成 4 个平行数组，解一次写回，之后直读（SoA / SMC）

15.2 里一条指令不是对象，而是**同一个下标在 4 个数组里的 4 个格子**（`n[U]`、`e[U]`、`o[U]`、`E[U]`），
取指就是 `local Y,p=o[U]` 这样一次下标。3.5.11 把 VM 改成同一形状 —— 没有任何元表，也没有「一条指令一个表」：

```lua
local Instrs = {};                 -- opcode
local A1, A2, A3 = {}, {}, {};     -- 三个操作数字段（同一下标 = 同一条指令）

-- 反序列化：每条指令解一次，把 4 个字段分别写回 4 个数组
for Idx = 1, Ix32() do
    local I = IP(Idx, Consts);
    if I then Instrs[Idx]=I[1]; A1[Idx]=I[2]; A2[Idx]=I[3]; A3[Idx]=I[4] end;
    IxT(I and I[1] or 0, Idx);
end;

-- 取指：只记当前指令下标，opcode 直接读
IPos = InstrPoint;
Enum = Instr[IPos];

-- 字段读：常量槽位一次下标
Stk[A1[IPos]] = Stk[A2[IPos]] + Stk[A3[IPos]];
-- 微码里槽位是运行期值，走一张只有 4 项的数组表
Stk[Fld[im][IPos]] = w[n];
```

`Fld = {Instr, A1, A2, A3}`，`Fld[k][IPos]` 就是「第 k 个字段」。微码的 `PUSH/POP/STORE/JUMP`
槽位号来自解释器参数，所以只能这么取；handler 里写死的槽位（`Inst[2]`/`Inst[3]`/`Inst[4]`）
在生成阶段就被改写成 `A1[IPos]`/`A2[IPos]`/`A3[IPos]`，不经过 `Fld`。

| 时刻 | 指令区形态 |
|---|---|
| 产物文件里 | 全部密文 |
| 反序列化进行中 | 逐条解出，4 个字段分别落进 4 个数组 |
| 反序列化之后 | 4 个数组就是明文；`ID` 元数据变成死数据 |
| 执行期 | `Instr[IPos]` + `A1/A2/A3[IPos]`，纯下标，不再解密 |

**为什么不再做「逐条惰性」**：逐条惰性要回放解码流（`Pos` + `IST[1..3]` 链式状态）到某一条的起点，
取指就不能是下标，必须先过一层「解没解过」的判定——这层要么是元方法，要么散落在 4 个取指点上。
改成反序列化时一次算完后，取指收敛成单一下标，和 15.2 的 `wI[J]` 同构。

**与 15.2 的差异（明确保留的两处）**

- 15.2 执行期解码、执行后换掩码把同一槽重编码（`e[U]=t(d,11,…)` …`U=U-1`），内存长期是编码态；
  我们在反序列化时一次解完、运行期不写指令表。
- 15.2 是单层多入口状态机；我们保留「微码解释器 + 指令分派」两层。

**实测（sha-time，Lua 5.1）**

| 版本 | 形态 | 耗时 |
|---|---|---|
| 3.5.9a | 启动全解，AoS | 77 s |
| 114cd8b | 每次重解 | 5 分 43 秒 |
| a944be9 | 元表 + `rawset` 惰性缓存 | 32.1 s |
| 上一版 | 普通数组，一条指令一个表（AoS） | 31–33 s |
| 3.5.11（本节） | 4 个平行数组（SoA） | **37.0 s** |

SoA 的代价就来自微码里那层 `Fld[im][IPos]`：槽位是运行期值，取字段多一次表索引，热路径慢约 15%。
handler 里写死槽位的地方是 `A1[IPos]`，与 AoS 版同价。换来的是指令在内存里的形状与 15.2 一致。

**顺手修掉的两处**

- 错误路径的行号原本取 `Chunk[7][InstrPoint]`，而 `Chunk` 只有 5 项，VM 内部一报错就先崩在 `nil` 上；
  现在取 `Chunk[4]`（行号表）。
- `OpClosure` 的 upvalue 伪指令读取原本假设「指令是表」（`local Mvm=Instr[InstrPoint]; Mvm[OP_B]`），
  SoA 下 `Instr[...]` 只有 opcode，必须分别读 `Instr[InstrPoint]` 和 `A2[InstrPoint]`。

### 3.5.12 字母表不再存在：第一层编码改成算式，表只活在运行时

3.5 的 base85 依赖一张「由种子洗牌出来的 85 字符表」。那张表本来就不落盘，但洗牌算法是明文 Lua
（`shuf` 一眼就是 Fisher–Yates），读一遍就能复算出来。这一节把它彻底拆掉。

**第一层文本编码不再需要表**：

```
编码：c = 33 + (d + 位置 * B85K) % 85      d ∈ 0..84，位置 1 基
解码：d = (Byte(c) - 33 - 位置 * B85K) % 85
```

`B85K` 每轮随机（1..84）。文件里只有这一个数字，**没有字母表、也没有固定表**——连 15.2 那种
「15 字符基串 + 10×5 替换表」的碎片都没有。

**表不再被摆出来：仿射置换代替洗牌**

```
字符(k) = 池子[(a*k + b) mod 85]      k ∈ 0..84
```

`a` 与 85 互质（85 = 5×17，把 5 和 17 的倍数各挪一格即可），`b` 任意，两个数都从种子算出来。
所以运行时既不需要 85 字符表，也不需要反查表——任意位置的字符都能直接算：

```lua
Byte(池子[(a*((n-1)%85) + b) % 85 + 1], 1)
```

池子本身是 `for i=33,126` 现场生成的 88 个字符（跳过 `" ' ? [ \ ]`），不是常量表。
`pool / hash` 之后的两步 `ab / ab2` 看着像对某个计数做归一化，其实就是在定 `a`、`b`。

payload 链式密码的第三个参数用的就是上面那个字符值：

```lua
-- 编码（CompressedToString）
int av  = (int)alphaChars[i % 85];
int enc = ((((b - k1) - av) % 256) + 256) % 256;
enc ^= k2;

-- 解码（emitTail）
local P = (Xor8(C, K2) + K1 + Byte(AL, (n-1) % 85 + 1)) % 256
```

表错一个字符，整条 payload 就废；而这张表只在运行时由那五段步骤算出来。

**效果**：

| | 3.5 | 3.5.12 |
|---|---|---|
| 文件里有没有 85 字符表 | 没有（靠种子派生） | 没有，也没有洗牌代码：只剩池子生成 + 两个数 |
| 内存里有没有 85 字符表 | 有（`Concat(pool,'',1,85)` 建出来） | **没有**，字符按需从池子取 |
| 表参与什么 | base85 的字符映射 | payload 链式密码的第三项 |
| 拿到表的办法 | 读 `shuf` 复算 | 认出 `ab/ab2` 两行是在算仿射参数，再复算 |

实测：`sample/demo.obf.lua` 98,489 B，`PARSE_OK`，输出与源码一致；回归
`PASS=20 / PASS*=1 / KNOWN=2 / FAIL=0`。常量池的「启动时一次性解」在 3.5.13 里改掉。

### 3.5.13 常量池：按块独立加盐，函数第一次被调用时才解（字段存下标 + 首次写回）

3.5.2 起常量池就是流加密的，但**解的时机**一直在加载期：反序列化读到一个 chunk，就把它的常量表整段解完，
后面的指令直接在表里查（`if q > 0 then y = K[y] end`）。也就是说产物一旦跑起来，所有函数的常量在第一条
指令执行前就都是明文了 —— 一个从来没被调用过的函数，它的常量也已经解在那里。

15.2 也是「解一次」，区别是它解在**执行期**：常量流由一条 `DEC` 指令驱动，`for ZI=hI,YI-1,4 do
u(wI,ZI,t(A(wI,ZI),EI))` 这样 4 字节一批地 XOR 过去，尾巴逐字节补完，解完把这条 `DEC` 指令自己改写成
`NOP`（`n[U]=249;e[U]=214;o[U]=193;E[U]=40`）。自改写是本项目明确不做的，所以这一节只对齐「解在执行期」
这一半，改成**按块惰性 + 首次写回**。

**难点：常量内联在指令字段里**

`OpLoadK` 的 handler 是 `Stk[Inst[OP_A]] = Inst[OP_B]`，`B` 里放的不是常量下标而是常量值本身 ——
反序列化时 `IP` 已经把 `K[y]` 查好塞进去了。要「惰性」就得先让字段重新变成下标。

**做法一：字段存「下标 * 2 + 1」**

序列化侧本来就是 `v * 2 + tag`（最低位当「这是常量」的标志），只是读端一路 `q = z % 2` 把标志剥掉了。
现在不剥：

```lua
-- IP：字段原样留着，最低位 = 常量标志
if (t == 0) then for a = 1, 3 do I[Or[a]] = Ix16() end
elseif (t < 3) then ... I[s] = z ...          -- AsBx 的有符号偏置改成 -131072（写在乘 2 之后）
else for a = 1, 3 do s = Or[a] ... I[s] = z end end
```

**做法二：常量流切块，块间不串联**

原来的常量流是一条贯穿整个 chunk 的长链：第 n 个字节的密钥取决于前 n-1 个字节解出来的内容（`cMix` 拿明文
回灌）。这种链**天然不可随机访问**，惰性解码无从谈起。所以改成：

```
状态(块 b) = (种子根 * B1 + chunk 的 salt * B2 + b * B3) % Mod
```

每块从自己的状态重新起链，块内仍然逐字节回灌。于是读端可以直接跳到任意一块。chunk 的常量区布局：

```
u32 常量数      u32 salt        u8 块大小 BS
u32 块数        u32 块体总字节数
u32 相对偏移 × 块数            （相对「块体区起点」，所以嵌在父 chunk 里也对）
块体 × 块数                    （每块一条独立密钥链，位置、长度都不同）
```

加载时只读这段头部，然后 `Pos = Pos + 块体总字节数` 一步跨过 —— 一个常量都不解。

**做法三：函数第一次被调用时解析并写回**

```lua
-- Wrap 里，每个被包装的函数第一次执行时走一次
if not Wm then Wm = true; Warm(Chunk) end

-- Warm：把带标志的字段查出真值、写回数组原位
if r == 1 then A1[Idx] = KV(CD, (a - 1) / 2) else A1[Idx] = a / 2 end

-- KV：这块没解过就整块解出来（种子只由 种子根/salt/块号 决定，不碰别的块）
CSt = (CSe0 * B1 + CD[6] * B2 + b * B3) % CMod
CPos = CD[4] + CD[3][b + 1]
```

写回之后这条指令再执行就只是普通读取，**热路径上没有任何常量相关的分支或函数调用** —— 代价全在第一次。
「解析过了」的标记挂在 chunk 上（`CD[8]`），不挂在闭包上：同一个 proto 每执行一次 `CLOSURE` 就多一个闭包，
而指令表是 proto 共用的，标记放闭包上会导致同一张表被解析两遍（把已经换好的值再除一次 2）。

| 时刻 | 常量区形态 |
|---|---|
| 产物文件里 | 每块一段独立链的密文 |
| 加载 / 反序列化 | 只读头部（17 + 4×块数 字节），块体整段跳过，**明文一个都没有** |
| 函数第一次被调用 | `Warm` 遍历该 chunk 的指令表，用到哪块解哪块，解出的值写回 `A1/A2/A3` |
| 之后 | 字段就是值；常量缓存表里留着解出来的常量，没被调用的函数对应的块一次都没解 |

**惰性验证（同一份脚本两种跑法）**

脚本里有一个 30 个字符串常量（4 块）的函数 `unused`，只 `print("main only")` 不调用它：

| 跑法 | 运行期解开的块数（一次构建，`BS=8`） |
|---|---|
| 不调用 `unused` | **1**（只有顶层 chunk 自己那 1 块） |
| 调用 `unused` | **5**（顶层 1 块 + `unused` 的 30 个常量 / 8 = 4 块） |

旧版两种跑法都在加载期就把 5 块全解了。

**代价**

- 体积：每 chunk 多 17 字节头、每块多 4 字节偏移（`sample/demo.lua` 实测总共 5 个 chunk / 11 块 = **129 字节**）。
  产物大小的抖动主要来自诱饵与超指令的随机化（同一份输入连做三次：98,785 / 100,128 / 104,787 B），这一项不是瓶颈。
- 速度：`sha-time` **36.3 s**（上一版 37.0 s）。`Warm` 每个 proto 只跑一次，热路径与 3.5.11 完全一致，
  差值在构建随机性与噪声范围内。

**与 15.2 的差异**

- 15.2 是 `DEC` 指令驱动、一次解完整表、解完自毁成 `NOP`；我们按块惰性、解在「函数第一次被调用」这个点上，
  没有 opcode 自改写（本项目明确不做自改写）。
- 15.2 的常量解出来落在常量表里，指令字段仍然是「RK 标志 + 下标」，每次取值都要过 `K[y]`；
  我们把下标写回成值（首次写回），之后字段里直接是常量 —— 这一层比 15.2 少一次间接。
- 15.2 的块是「4 字节一批」的等长批处理；我们按块大小 `BS`（每 chunk 随机 4..10 个常量一块）切，
  每块一条独立密钥链。

### 3.5.14 两个「随机撞车」bug：密文被占位符改掉、形参名撞上关键字

3.5.13 之后连跑偶发失败（`comparisons` 一次、`md5` 一次 / 120~180 次），坏产物挂在解码器 `z[32]`
（base85 逐字节还原）里 `attempt to perform arithmetic on a nil value`。两个独立原因，都属于
「随机字符串撞车」，跟 VM 结构无关。

**① 密文里的 `@I5@` 被当成占位符替换掉了**

payload 原先在 `Generator.GenerateVM` 的中段就 `vm.Replace("\u0007PAY\u0007", payStr)` 塞进模板，
后面还跟着一整串作用在**整段文本**上的替换与正则：

```csharp
vm = vm.Replace("OP_ENUM", "1").Replace("OP_A", "2") … .Replace("STATE_PM", _context.PosMul.ToString());
vm = vm.Replace("\u0007TB\u0007", …);
vm = Regex.Replace(vm, @"\bInst\[([^\[\]]+)\]", …);
```

payload 是 base85（字符 33..117）密文，48 KB 里随机出现 `@I5@`、`OP_A`、`STATE_PM` 这种片段
完全正常 —— 一旦出现就被替换成数字，密文长度随之变化（4 字符换 1~10 位数字 = -3…+6）。

证据：

- 临时插桩跑 100 次 `md5` 构建，其中 **1 次** payload 里命中 `@I5@`（约 1%，与观测到的偶发率同量级）。
- 坏产物 `/tmp/t/fail_md5_6.lua` 的 payload 字面量 **48362 字节 ≡ 2 (mod 5)**；而写端是
  `seed(4) + base85(5k) + mask(6)`，恒 **≡ 0 (mod 5)**（连测 3 次构建 + 200 次构建的磁盘/写端比对全部一致）。
  解码器 `z[32]` 每个字节吃 5 个字符，尾巴剩 2 个字符时 `L(tI,nI)` 返回 nil —— 正好是「少了 3 个字符」的形态。

修法两处：

- `payStr` 先存局部变量，等上面所有替换和 `Inst[...]` 正则都跑完，在 `ShellTable.Build` 之前才落进去。
- 长括号层数按 payload 实算（`1 + payload 里 ']' 后面最长的 '=' 串`）。原来的模板写死 `[==[ … ]==]`，
  注释里「字母表里既没有 `[` 也没有 `]`」是错的：`33 + (…) % 85` 的取值范围是 33..117，`]`(93) 和 `=`(61)
  都在里面，密文里真的可能出现 `]==]`。

**② 表形参名撞上 Lua 关键字**

`ShellTable.RandomLetter`（表本身那个形参的名字）在退到两字母组合时没有查关键字表：45% 的构建会走两字母分支，
候选里出现 `in` / `or` / `do` / `if` 就是 **语法错误**，产物直接写着 `function(in,L,n,r,…)`，
darklua 拒解析 `t2.lua`（`unexpected token 'or'`，line 1 char 33），构建失败。同文件 `Name()` 有 `Reserved`
检查，`RandomLetter` 漏了。修法：加 64 次重试 + 关键字过滤（同时保住 55/45 的单/双字母比例）。

**③ 顺带加固**：base85 解码循环只吃完整的 5 字符组（`i+4<=#B`），尾巴不足 5 位时停下而不是拿 nil 做算术 ——
这一层不再会把「长度异常」放大成整份产物崩溃。

**验证**：26 轮 × 15 个用例 = **390 次构建 0 失败**（含此前必现的 `md5` / `test`）；
`verify-ikrx.sh` `PASS=20 PASS*=1 KNOWN=2 FAIL=0`；`sample/demo.obf.lua` 输出与明文逐字节一致。

### 3.6 外层壳：`return setmetatable({ … }, {}):字母()(...)`（对齐 Luraph 15.2）

旧壳是 `return select(2,"IKRX",(function(标准库…)\n …VM… \nend)(标准库…))`：字符串诱饵 + 一个
把标准库当形参注入的大函数。为了和 `Luraph15.2.lua` 同形，`Program.cs` 里这段已经删除，
改由 `Obfuscator/ShellTable.cs` 的 `ShellTable.Build(vm, r)` 生成整段外壳：

```lua
-- 下面这个 X 就是「整张表」的形参：每轮随机（优先单字母 j / L / P / Q / J / H …，单字母被占满时退到两字母），不再是固定的 j
return setmetatable({[87]=function(X,...)local string,table,math,bit,print,getfenv,setmetatable,
                                    select,unpack,tonumber=j[74],j[13],…;  …整段 VM…  end,
                     uV=function(X,w,r,L,M) … end,
                     [22]=loadstring,[62]=table.foreach,
                     FD=function(X,G,d,v,U) … end, … },{}):AQ()(...)
```

#### 真实样本到底是什么形状（把 `Luraph15.2.lua` 逐成员切开得到）

| | Luraph 15.2 | 我们现在 |
|---|---|---|
| 表成员总数 | 235 | 235 |
| `字母=function` | 138（34 B ~ 3,461 B，中位 345） | 138（135 B ~ 2,916 B，中位 335） |
| `[数字]=function` | 11（一个 38,381 B 的核心 + 10 个 185~3,755 B） | 11（一个 ~35 KB 的 VM + 10 个 222~1,400 B） |
| `[数字]=库成员` | 86（8 B ~ 42 B），**散落**在全体成员里，平均每 2.7 个成员出现一个 | 86（8 B ~ 23 B），同样整体洗牌，不分块 |
| 库成员有没有用 | 有用：`j[66],j[58],j[83],…` 取出来当局部变量，handler 里 `j[10](U,o)` 直接调；`j[...]` 共 432 次 / 45 个不同键，另外 41 个是 `buffer.*`/`bit32.*` 这种纯 5.1 下为 nil 的占位 | 87 个不同数字键全部被 `j[...]` 取到（443 次），另有 108 处 `j:Name(...)` 方法调用；只有 `[..]=bit` 在纯 5.1 下为 nil（Luau/LuaJIT 有） |
| 入口 | `yv=function(j,...)local o,w,E,…=j:Ev();while o do … j:Yv(…) …` 一个调度小循环，最后 `},{}):yv()(...)` | `AQ=function(j,...)local o,w,E=1,nil;while o do … return function(...)return j[87](j)end …`，最后 `},{}):AQ()(...)` |

注意：**Luraph 自己没有把 127 个库成员堆在开头**，也没有让它们闲置——数字键 1..127 只用了 97 个，
而且成员顺序是完全打散的（第一个成员就是 `[87]=function…` 那个核心）。

#### 我们怎么做的

1. **库成员真的会被用**，而且只取一层：VM 模板里对 `string.byte` / `table.concat` /
   `math.floor` / `xpcall` / `bit.bxor` … 的引用，在 `Obfuscator/LibBind.cs` 里被统一换成
   「从表里取出来的短局部变量」，也就是 Luraph 开头那一句的形状：

   ```lua
   [123]=function(j,...)local a,b,c,d,e,f,g,h,i,k,l,m,n,o,p,q,r,s,t,u=j[90],j[100],j[114],j[51],j[58],j[41],j[110],j[82],j[62],j[27],j[93],j[29],j[111],j[96],j[72],j[44],j[126],j[92],j[99],j[9]
   ```

   不再有 `local string,table,math,…=j[…]` 这种中间层，也没有 `local Byte=string.byte` 这样的二次拷贝
   （纯拷贝的别名声明会被展开合并）。剩下 `local v=g or function()return _ENV end`、
   `local w=k or l` 这种带 `or` 的兜底，形态和 Luraph 里 `j[66]` 之类取出来直接用是一样的。
   handler 里的 `j[k](...)` 轮流引用其余成员，**每个数字键至少被取用一次**。

   **只有 `select` 额外包一层**：表里同时放 `[数字]=select` 和
   `字母=function(x,...)return x[数字](...)end`，VM 里对 select 的调用改成 `j:字母(...)`——
   方法调用把表当 `x` 传进去，包裹函数再把参数原样转发给 `[数字]`：

   ```lua
   [42]=select, P=function(x,...)return x[42](...)end,
   ...  j:P('#',...)  ...
   ```

   数字键、字母键、包裹函数的形参名每次构建都随机。

   另外按概率掺一条 Luraph 那种「一行怪函数」，名字随机，二选一：

   ```lua
   L=function(j,...)return(...)[...]end
   FF=function(j,...)(...)[...]=nil end
   ```

   它把第一个可变参数当表、第二个当下标，纯死代码，只贡献外形；加了它字母键函数总数不变
   （填充函数少一个）。其余库函数保持原样：开头那一句
   `local a,b,c,…=j[…]` 取成局部变量后直接调，不再多套。包裹函数计入 138 个字母键，
   填充函数相应少一个，成员总数仍是 235。
2. **散着放**：235 个成员整体洗牌后一次性拼进表构造器，库成员与函数成员混排，
   不会再出现“开头一长串 `[n]=库函数`”这种一眼假的布局。
3. **不是一个大函数**：VM 本体一个（约 35 KB，对应 Luraph 的 `[87]` 38 KB），
   另外 10 个 `[数字]=function` 是 `function(...)…return function(...)…end end` 形态的小闭包（222 B ~ 1.4 KB），
   138 个字母键函数中位 335 B、最大 2.9 KB，里面是嵌套二分分支 + 元组返回 + `j[k](...)` 调用。
4. **形态细节**：**表本身那个形参也是每轮随机的**（`a..z` / `A..Z` 里挑，实测出现过 `j / L / P / Q / J / H / G`；52 个单字母被占满时退到两字母组合，见 3.5.11 末尾），
   后面的 4~12 个短名 —— **名字池每轮洗牌**，
   所以不会再固定成 `j,o,w,E,Z,h,…` 这一串（`j,w,r,L,M` / `j,G,d,v,U` / `j,e,e,W,o` 都可能），
   连「偶发重名遮蔽」也留着（`function(j,e,e,W,o)` 这种在真样本里有同款）；包裹函数的形参同样随机
   （以前写死 `o`，现在是 `d/z/U/W/K/G…` 任取）；键名排除 Lua 关键字；
   **撞名检查**：表形参挑好以后要扫一遍整段文本（token 级，跳过 payload 那种长字符串），
   只有当这个字母没被任何手写假 handler 的局部量占用时才采用，否则换个字母重新生成——
   否则 `X[数字](…)` 会指向那个局部量。
   成员末尾若带 `;` 会被剪掉（否则和分隔符拼成 `;,` 解析失败）；函数体末尾补空格（`end` 紧挨 `,` 会变 `endend`）。
   **变量改名自己做**（`Obfuscator/Rename.cs`）：darklua 的 `rename_variables` 字母表带 `0-9`，
   一个作用域里局部量超过 53 个就会吐出 `a0`、`B3` 这类名字，所以 minify 配置里只剩
   `remove_comments` / `remove_spaces`，改名全部自己做。名字顺序照抄真实样本，并且做了作用域分析。
   顺序直接取 Luraph 15.2 第一个函数 `[87]` 那一串 ——
   形参 `j,o,w,E,Z,h,Y,U,e,f,O,T,n,s,X,d,L,M,G,z,W,v,F`，紧接着的
   `local s,X,d,L,M,G,z,W,v,F,C,D,I,g,_,r,m,K`，再接样本里另一条大 local
   （`R,q,t,i,Q,V,b,J,k,l,u,A,x,c,H,B,a,y`），凑成 49 个的固定序列。
   实现是**区间染色**：扫一遍 token 得到每个 `local` / 形参 / 循环变量所在的作用域，
   把它们「可见的 token 区间」记下来（同名变量取并集），再按区间起点染色 ——
   **区间不重叠就复用同一个名字**，重叠的必须错开。名字池先放上面顺序里的单字母，
   再放同一个顺序加 `I` 后缀（`jI,oI,wI,EI,…`，样本里正是这么续的），最后是其它两字母组合，
   **所以产物里所有变量名最长两个字符**（`local o,w,E,Z` / `function(j,o,w,E,Z,h,Y,U)`），
   既不会出现 `z,x,c,v,b` 这种乱配，也不会冒出 `xIII`、`Qza` 这种长名。
   池子会排掉关键字、`j`（外壳的整张表）、标准库/全局名（这些名字不能被局部量遮蔽）。
   **顺序每轮洗牌**：上面那条 48 项序列每次构建先 Fisher–Yates 打乱再建池，
   所以这次构建里形参可能是 `o,c,w,G`，下次可能就是 `n,t,y,_`；**只保证形态**（单字母 → 带 `I` 后缀 → 两字母，
   最长两个字符、绝不含数字），不保证具体名字固定。
   **排版照 15.2 的 dense 格式**：语句之间一律用 `;` 隔开（`local a=function()return 1 end;local b=2;`
   `if a()then b=b+1 end;return b;`），只保留「不写就会粘成一个 token」的空格
   （`local `、`then `、`return 1`、`and b`、`a - -b`、`1 .. 2` 这类）。做这件事的是
   `Obfuscator/Minify.cs` 里一个小型 Lua 5.1 递归下降解析器：它只负责找出每条语句的结尾，
   然后在这些位置补 `;`；解析不动（遇到非 5.1 语法）就退回「只把换行换成空格」，绝不冒险改坏产物。
   同一个解析器还顺手拆死块：**只包一条语句的 `do … end` 直接拆掉**
   （`do f() end` → `f();`，`if a then do return b end else … end` → `if a then return b else … end`）。
   三条例外必须留着：体内有 `local` 的（拆了变量会漏到外层作用域）、
   以及 `return` / `break` 只有在它已经是所在块最后一句时才拆（5.1 要求这两个是块尾语句）。
   顺带的好处：外壳形参名保住了 `j,o,w,E,Z,h,Y,U`
   （以前会被 darklua 改成 `a,b,c`）；库池里的 `math.atan2` 这种带数字的标准库符号也去掉了。
5. **入口语义不变**：`:字母()` 是方法调用，第一个形参就是表；入口走一圈状态机后返回闭包，
   闭包里才 `j[数字](j)` 跑 VM，所以最外层 `(...)` 有东西可调，被混淆脚本自己的 `return` 原样透传。

实测（`sample/demo.lua`）：产物约 9 万字节（改造前旧壳 33,804 B），
`luac5.1 -p` 通过，输出与源码逐字相同；回归 `PASS=20 / PASS*=1 / KNOWN=2 / FAIL=0`；
`bit` 用例产物约 16.4 万字节、`sha` 约 20.2 万字节
（`;` 约 3,700 个、空格约 3,950 个，替换掉换行与缩进；`;;` 为 0，全文只有一行），
`sha` 墙钟约 3.6 s
—— 仍在 Lua 5.1 单函数 47–53 万字节上限之内。
（把叶子的 `else return` 换成假微指令后产物涨了约 2 KB，就是这几十条假分支的体积。）

> 偶发（与假分支无关）：约 1/25 的随机构建会在 `sha-assert` 这类大用例上**一启动就崩**
> （`attempt to perform arithmetic on field '?' (a nil value)`，0.05 s 内，抛开假分支换成 `return`
> 也一样崩）。对照 25 次构建：任务 10 之前的代码 1/25、任务 11 代码 0/25、当前代码 2/25，
> 说明这是**先于本轮改动就存在的**小概率问题（微指令流某处对不齐），不是这次改出来的。
> 重跑一次通常就绿；根治要单独排（在崩溃的那份产物里定位是哪条微指令把栈搞坏的）。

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
3.5.9 的微解释器再叠一层（每条指令多一次查表 + 二分派发）。删掉 3.5.6 的平坦化与乱码条件之后，
`sha-time` 自报 CPU 从 133.4 s 降到 **63.7 s**（墙钟 66.7 s），`demo` 连跑 20 次 0.11 s。
数值本身被归一化，只比对结构；单次运行的 `timeout` 仍是 300s。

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
