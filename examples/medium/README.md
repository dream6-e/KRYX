# Medium 预设混淆示例

用本仓库编译出的 **Prom-Rust**（`leakD-rs`，Rust 版 Prometheus）对一个 Lua 脚本做
`Medium` 预设混淆，两个目标的产物都在这个目录里，可以直接跑。

| 文件 | 说明 | 大小 |
|---|---|---|
| `input.lua` | 原始脚本（来自上游 `Prometheus-Rust/out/script.lua`） | 246 B |
| `script.medium.lua` | `--preset Medium --seed 42 --Lua51` 产物 | 44,377 B（18,039% 源体积） |
| `script.medium.luau` | `--preset Medium --seed 42 --LuaU ` 产物 | 44,754 B |
| `script.packed.lua` | `--preset Packed --seed 42 --Lua51` 产物（Medium + 整包压缩） | **21,800 B**（-51%） |
| `script.packed.luau` | `--preset Packed --seed 42 --LuaU ` 产物（同上，Luau 目标） | **21,995 B**（-51%） |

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
e4946c561a11314614351482f596e47c502872692080db5179061d3e4f2990f7  script.medium.lua
ae7760f94526df537d4dd8f661955ca17259191752c5032ca1a1d298ef625821  script.medium.luau
1b5c3da2fc7aac0afb8bbe2e6c94fd652ba81c9e73928238227587826d47d0cb  script.packed.lua
2e3781f4cbc91c09740c1249e5755b7bcfd79f241dd946c6d69c2df14b6424ce  script.packed.luau
```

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
Applying Step "Vmify"              -- 寄存器虚拟机化：AST → 加密字节码 + 调度器
Applying Step "EncryptStrings"     -- 字符串加密（每条字符串独立密钥，运行时解密）
Applying Step "AntiTamper"         -- 反篡改/完整性检查
Applying Step "ConstantArray"      -- 常量抽取进数组并按索引取值
Applying Step "Wrap in Function"   -- 整体包进函数：newproxy 表键 + setfenv 环境注入
Applying Step "Cff"                -- 控制流平坦化：while + 状态机分发
Applying Step "NumbersToExpressions"-- 数字常量改写成 hex / 科学计数位移（方案 A）
Renaming Variables ...             -- 变量重命名为无意义短名
Generating Code ...
```

产物开头长这样（节选，单行压缩风格；这里为了看清结构手动加了换行）：

```lua
-- obfuscated by Prometheus0x5b
local p=newproxy();return((({[p]=function(...)local p;local function f(f)local g=0x1;
while true do if g==0x1 then return p[f+0x70c7]end;if g==0 then break end end end
...
end,a=function(f)return function(g)setfenv(f[p],setmetatable(g,{__index=_G}))
return function(...)return f[p](...)end end end}):a())({L=_G,J=assert,D=coroutine;T=debug,...}))(...)
```

> 变量名现在是 **1–2 个随机大小写字母**（`L`、`f`、`J`、`D`…），不会再出现 `b6`、`D6` 这种带数字的名字；
> 不同作用域之间会复用同名变量（同一份产物里 305 处 `local` 只用了 45 个不同名字）。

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
> （见 `ENVIRONMENT.md` 第 11 节）。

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
| 本目录样例（Lua51） | 44,377 B | **21,800 B（-51%）** |
| 本目录样例（Luau） | 44,754 B | **21,995 B（-51%）** |
| 12.6 KB 大样例 | 177,434 B | **115,955 B（-35%）** |

启动（整份执行，lua5.1，min/7 次）：本样例 5.2 ms → 30.7 ms；大样例 61.5 → 221.0 ms。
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
| `Cff` / `Vmify` | 20,033 B | 控制流平坦化 / 虚拟机化（含指令流加密） |
| `Weak` | 24,495 B | 基础混淆 |
| **`Medium`** | **44,377 B** | 上面这份，全套叠加（不含 Strong 的极限参数） |
| `Strong` | 50,662 B | 最强 |
| `Packed` | **21,800 B** | Medium + 整包 LZMA/Ascii85 压缩（跑起来先解压再执行） |

> 体积比"明文表记录"那版（321 / 18,353 / 22,902 / 39,758 / 46,802 B）大 1.5–3.5 KB，全部来自
> **指令流加密**：字节码不再是一条条明文表记录，而是「打包 + 64 位非线性链式掩码 + 换表 base64」
> 的定宽字符串，启动时由 `unseal()` 解回指令数组。这个样例只有 15 条指令，所以解码器本身
> 比省下的记录更大；**真实脚本上体积是大幅下降的**（12.6 KB 输入：Medium 373,543 → 177,466 B，−52%）。
> 细节见 `ENVIRONMENT.md` 第 13 节。
