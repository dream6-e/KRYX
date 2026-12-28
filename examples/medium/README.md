# Medium 预设混淆示例

用本仓库编译出的 **Prom-Rust**（`leakD-rs`，Rust 版 Prometheus）对一个 Lua 脚本做
`Medium` 预设混淆，两个目标的产物都在这个目录里，可以直接跑。

| 文件 | 说明 | 大小 |
|---|---|---|
| `input.lua` | 原始脚本（来自上游 `Prometheus-Rust/out/script.lua`） | 246 B |
| `script.medium.lua` | `--preset Medium --seed 42 --Lua51` 产物 | 53,352 B（21,693% 源体积） |
| `script.medium.luau` | `--preset Medium --seed 42 --LuaU ` 产物 | 55,338 B |
| `script.packed.lua` | `--preset Packed --seed 42 --Lua51` 产物（Medium + 整包压缩） | **25,265 B**（-53%） |
| `script.packed.luau` | `--preset Packed --seed 42 --LuaU ` 产物（同上，Luau 目标） | **26,120 B**（-53%） |

## 复现命令

```bash
source Prometheus-Rust/scripts/env.sh
BIN=Prometheus-Rust/src/target/release/leakD-rs

$BIN --preset Medium --seed 42 --nocolors --Lua51 \
     --out examples/medium/script.medium.lua examples/medium/input.lua

$BIN --preset Medium --seed 42 --nocolors --LuaU \
     --out examples/medium/script.medium.luau examples/medium/input.lua

$BIN --preset Packed --seed 42 --nocolors --Lua51 \
     --out examples/medium/script.packed.lua examples/medium/input.lua

$BIN --preset Packed --seed 42 --nocolors --LuaU \
     --out examples/medium/script.packed.luau examples/medium/input.lua
```

同一条命令、同样的输入路径和 seed，输出逐字节一致：

```
6136ec987b9a40d2ecf4e29d9da3bb902887753ca4da71edc71a2c6c1c9f13d1  script.medium.lua
01cb41adb612fe095229760ae68f6cc223cc9f0269a3c747e62cc46d5ae3391f  script.medium.luau
99d8e42f2eea56a061aaf7ceec457cfdd8a65dc2c3cfcde39e083d389b5dbf80  script.packed.lua
8106d9571205ba5db4483b6b45727a99d69107c0ef31b3ec9f44665dc7d107ff  script.packed.luau
```

> AST 生成的空表字面量会按 seed 以约 50% 概率输出为 `({})`，否则保留 `{}`；Packed 外层解码器是固定模板，不适用此变体。相同 seed 仍可逐字节复现。

> AST 状态机的决策树参数和循环状态、VM 字节码调度器的 opcode 状态都固定使用 `_`，不会被短名重命名；例如 Medium 的 VM 调度阈值树里可见 `if _<=614128 then`、`if _<=348314 then` 这类判定开头。Packed 会压缩整份代码，因此内部标识符不会明文显示。

> 产物第一行是固定的品牌头 `-- obfuscated by Prometheus0x5b`（已把上游的 LeakD 水印改成 Prometheus0x5b，见 `ENVIRONMENT.md` 第 7 节）。

> 小提示：种子只固定随机流，输入**文件名/路径**也会参与生成（字符串池里带上了源文件名），
> 所以换路径或换文件名后产物会不同，但在同一路径下永远可复现。

## 运行结果

```console
$ lua5.1 examples/medium/script.medium.lua
deobf baby ez

$ luau examples/medium/script.medium.luau
deobf baby ez

$ lua5.1 examples/medium/script.packed.lua
deobf baby ez

$ luau examples/medium/script.packed.luau
deobf baby ez
```

和未混淆的 `input.lua` 输出完全一致（`print("deobf baby ez ")`）。

已用 `环境/toolchains/bin/lua5.1`（Lua 5.1.5）和 `环境/toolchains/bin/luau`（Luau 0.735）实测通过；
`Prometheus-Rust/scripts/verify.sh` 会对 `Medium` 在内的 6 个预设做同样的对照检查。

## Medium 预设做了什么

混淆器日志里这一步的流水线是：

```
Parsing ...
Applying Step "Vmify"              -- 寄存器虚拟机化：AST → 加密字节码 + 调度器，含算术链/比较跳转 super opcode 融合（K 变体带 seed 驱动的槽位轮换布局变异），并做 seed 驱动的指令布局与 VM 控制流变异
Applying Step "EncryptStrings"     -- 字符串加密（每条字符串独立密钥，运行时解密）
Applying Step "AntiTamper"         -- 反篡改/完整性检查
Applying Step "ConstantArray"      -- 常量抽取进数组并按索引取值
Applying Step "Cff"                -- 控制流平坦化：返回值携带状态 + 变量快照 + 逐机随机初始化与编码键 store
Applying Step "NumbersToExpressions"-- 数字常量改写成 hex / 科学计数位移（方案 A）
Applying Step "Wrap in Function"   -- 整体包进函数：newproxy 表键 + setfenv 环境注入
Renaming Variables ...             -- 变量重命名为无意义短名
Generating Code ...
```

产物中的状态机片段（取自当前 `script.medium.lua`，为便于阅读手动换行、略去无关行）：

```lua
-- 共享初始化助手：逐机模式分派（1/2 = 两种 Fisher-Yates + Lehmer LCG，3 = keyed 置换计数），
-- successor 边写到编码键 store[base+stride*(rank+1)+off]
local U={Qq=function(U,d,F,t,l,C,s,p,c,n) ... if l==0x1 then ... elseif l==2 then ... else ... end; ... end}

-- 每台状态机在文件头部留一次初始化调用，算法模式与参数逐机随机：
U:Qq(3,1295914144,0,2,0xbc8F,0X7fffFfff,0,0x4,0x1);
U:Qq(0Xc,0x72e855C3,18,1,0x41a7,2147483647,0,0x2,0X1);
U:Qq(0XC,1537260714,46,0X1,39373,0x7fFfFfff,0,0X4,1);

-- 叶子尾部：由状态参数与本机 stride/off 现场算出下一状态键，不写逐叶字面量
return k[574+4*_], ...

-- 作用域本层 nil 用量超过 3 个才在开头声明单字母 nil 变量（全产物仅 5 处），
-- 其余块保留字面量 nil——声明本身比省下的字节多
local b=nil;if Uc[D]==b and not Un[D]then(d)[5]=((d[5]or 0))+1 end
```

> 控制流使用**返回值式状态机**：语句被分成分支，分支执行后返回下一状态以及需要跨分支保留的局部量；
> 驱动循环把这些返回值接回。状态号变量在生成文件中固定为 `_`。分支顺序经过随机排列，再由阈值树选中
> （不是逐条 `if _ == number then`）；状态用小整数 rank，排布由共享初始化助手在加载时按逐机生成的参数
> （后向/前向 Fisher-Yates 配不同 Lehmer 乘数，或 keyed 置换计数）现场洗牌并写入编码键的 successor 边表，
> 因此源码里没有排好序的界表、也没有逐叶写死的下一状态常量。终止时返回 `nil` 结束循环。
> 函数里的 `return` 会先打包返回值以保留尾部 `nil`，整机结束后再 unpack 还原；
> 只有被分支引用且未被闭包捕获的局部量才在线程间传递。另外，作用域本层的 `nil` 用量超过 3 个时，才在块首声明一个单字母变量 `local <字母>=nil` 并把本层引用换成它（全产物仅 5 处）；用量不超过 3 个的块保留字面量 `nil`，因为声明的字节数超过引用省下的字节数。被多处共享的 nil 节点统一引用 chunk 头部的单字母变量。

> 变量名现在是 **1–2 个随机大小写字母**（`L`、`f`、`J`、`D`…），不会再出现 `b6`、`D6` 这种带数字的名字；
> 不同作用域之间会复用同名变量（同一份产物里 481 处 `local` 含 `local function`，声明名去重后只有 76 个）。

> 最外层包装（第 11 项）：`local <k>=newproxy() return (({[<k>]=function(...) 代码 end,
> a=function(t) return function(env) setfenv(t[<k>], setmetatable(env,{__index=_G}))
> return function(...) return t[<k>](...) end end end}):a())({短名=库函数,…})(...)`。
> 代码被存在**以 newproxy userdata 为键**的表项里、通过 `:a()`（字符串键 `a` 上的方法）
> 拿回一个调用器，并且用 `setfenv` 把代码函数的运行环境换成**只注入它要用的库函数**的环境表
> （再挂 `__index=_G` 兜底，因为 VM 里的库名不进 AST）。入口既不是顶格函数字面量、
> 也不在任何常见的 `return (function …` 形态里。
>
> 环境表里的键是**随机 1–2 字母短名**（`L=_G`、`W=string`、`h=pcall`…）：库函数在代码里被
> 全部改写成短名，产物里再也看不到 `print`/`string`/`table` 这些明文库名；
> 脚本自己**赋值**的全局（`counter = 0`、`function f() end`）保持原名、也不进表，
> 行为和未混淆时一致（可以被重新赋值、按名读取）。

> 数字常量现在 **约一半**写成 hex、**一半保持十进制**（`0x` / `0X` 与每个 A–F 字母的大小写都随机）：
> `42` → `0x2A` / `0x2a` / 仍然是 `42`；`3.14` → `314e-2`、`1.5` → `15e-1`、`1000` → `1e3`；
> 负数是 `-0x2a`。每个候选都过 `tonumber` 往返校验，体积比"全部 hex"那版更小
> （见 `ENVIRONMENT.md` 第 11 节）。该步骤生成且至少含两个十六进制位的字面量中，Luau 目标有 40% 概率随机插入 1–2 个 `_`；
> Lua 5.1 不支持数字分隔符，因此保持不插入。
>
> 对直接变量/全局名的数字下标，约 50% 会随机输出为 `(name)[digits]` 而不是 `name[digits]`；读取和赋值索引都适用。

> 语句之间现在统一用 `;` 分隔（`local a=1;local b=2;print(a,b)`），不再靠空格 / 换行区分：
> 每条语句（除块内最后一条外）都补一个 `;`，所以 `(...)` 打头的语句也不会被读成上一条的调用。
> 想回到旧格式：配置里加 `"Semicolons": false`。

## Packed 预设：在 Medium 之上再加一层整包压缩

`Packed` = `Medium` 的全部步骤 + 终结步骤 `Pack`。`Pack` 不碰 AST，而是在**重命名和反解析之后**
对最终文本整包处理：

```
最终源码 → LZMA1(lc=3,lp=0,pb=0) → 裸 LZMA1 流（无长度前缀，靠流尾结束标记）→ Ascii85（5 字符/4 字节，`z` 表示 4 个 0 组）
```

产物只有**两行**：品牌注释一行，其余全部塞进第二行的**单个表达式**
`return xpcall(function(...) … end,function(_) return "0x5b   :"..tostring(_) end)` ——
没有 `local A=[[…]]` 这种直白的载荷变量，也没有注释和缩进：
Ascii85 载荷直接作为 `H(c([==[…]==]))` 的实参内联在 3 KB 的解码器（base85 → LZMA → `loadstring`，
chunkname 是 `Prometheus0x5b`）中间，整份产物就是"一个被压缩过的表达式"。
解码器本身**双环境兼容**（不用 `string.pack`、不用 `buffer`、不用位运算，全靠双精度算术），
但载荷仍是各自语言的源码：`script.packed.lua` 跑在 Lua 5.1，`script.packed.luau` 跑在 Luau
（它内层是 Luau 语法的产物，和 `script.medium.luau` 一样不能丢给 Lua 5.1）。

体积与代价：

| 产物 | Medium | Packed |
|---|---:|---:|
| 本目录样例（Lua51） | 53,352 B | **25,265 B（-53%）** |
| 本目录样例（Luau） | 55,338 B | **26,120 B（-53%）** |
| 12.6 KB 大样例 | 177,434 B | **115,955 B（-35%）** |

启动（整份执行，lua5.1，20 次运行取中位数，本次刷新后重测）：本样例 **约 7.0 ms（Medium）→ 约 37.6 ms（Packed）**；
12.6 KB 大样例的 61.5 → 221.0 ms 是上一版测量值（样例本体不在仓库里，这一轮没重测）。
返回值式状态机每个分支多一次函数调用、还要把局部量快照当返回值传一遍，本样例比旧版式慢约 35%。
纯 Lua 解压是逐 bit 的，这部分开销和 `ENVIRONMENT.md` 第 13 节的字节码解码是两笔独立成本。

装载器还会先验一下手上的 `loadstring` 是不是原装（`debug.info`/`string.dump` 判据）：
> 发现被 hook 就塞两段必解析失败的垃圾进去（`"\27LuaQ"…` + 32 个 NUL），改走 `rawget(_G,…)` /
> `getfenv(0)` 找到的原装副本；一个可信通道都没有就直接不执行。判据要用的库名装在**压缩载荷头部**，
> 所以产物里既没有明文库名、也没有"字节表拼字符串"的痕迹。细节见 `ENVIRONMENT.md` 第 15.5 节。

> 注意：这层**不是加密**——没有密钥，任何人都能解，它只让 `strings`/`grep` 失效并减小体积。
> 压缩率也被自己限制住了：产物里的 VM 字节码是 base64/hex 密文（熵接近满），LZMA 压不动，
> 能压的只有 Lua 骨架和常量数组。编码器是自研的 LZMA1，产物可被
> `xz --format=raw --lzma1=lc=3,lp=0,pb=0 -d` 独立解码验证。细节见 `ENVIRONMENT.md` 第 15 节。

预设梯度（强度递增）：`Minify` → `Weak` → `Cff` → `Vmify` → **`Medium`** → `Strong` → `Packed`。
体积不一定单调（`Cff` / `Vmify` 只做平坦化或虚拟化，`Medium` / `Strong` 才是全套叠加）：

| 预设 | `input.lua` 产物（Lua51） | 说明 |
|---|---:|---|
| `Minify` | 323 B | 只压行/改名 |
| `Cff` / `Vmify` | 23,771 B | 控制流平坦化 / 虚拟机化（含指令流加密与 seed 驱动的指令变异） |
| `Weak` | 28,586 B | 基础混淆 |
| **`Medium`** | **53,352 B** | 上面这份，全套叠加（不含 Strong 的极限参数） |
| `Strong` | 53,548 B | 最强 |
| `Packed` | **25,265 B** | Medium + 整包 LZMA/Ascii85 压缩（跑起来先解压再执行） |

> VM 指令流以「打包 + 64 位非线性链式掩码 + 换表 base64」形式输出，运行时由 `unseal()` 解回指令数组；本次更新还加入 seed 驱动的指令布局变体和 VM 控制流变异。这个样例只有 15 条指令，解码器和调度器等固定开销占比偏高，高熵密文也不易被 Packed 的 LZMA 再压缩。12.6 KB 输入的历史尺寸（Medium 373,543 → 177,466 B，−52%）来自上一版测量，本次没有重新生成/测量该大样例，不代表当前版本数据。细节见 `ENVIRONMENT.md` 第 13 节。
