# Medium 预设混淆示例

用本仓库编译出的 **Prom-Rust**（`leakD-rs`，Rust 版 Prometheus）对一个 Lua 脚本做
`Medium` 预设混淆，两个目标的产物都在这个目录里，可以直接跑。

| 文件 | 说明 | 大小 |
|---|---|---|
| `input.lua` | 原始脚本（来自上游 `Prometheus-Rust/out/script.lua`） | 246 B |
| `script.medium.lua` | `--preset Medium --seed 42 --Lua51` 产物 | 51,215 B（20,819% 源体积） |
| `script.medium.luau` | `--preset Medium --seed 42 --LuaU ` 产物 | 52,179 B |
| `script.packed.lua` | `--preset Packed --seed 42 --Lua51` 产物（Medium + 整包压缩） | **25,010 B**（-51%） |
| `script.packed.luau` | `--preset Packed --seed 42 --LuaU ` 产物（同上，Luau 目标） | **25,472 B**（-51%） |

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
42cad4ae4743d9278f8abcce265ad1f8f98b319436ca5a72c481b5c0fa65df48  script.medium.lua
cf995037aa22b0cc7860238f600cb3b18965595e8b8f1522c4337049ba85d7cb  script.medium.luau
794c5488f5647e9c29e8633532e1e20c494371bc89c5b8a5626c0de022a7ea37  script.packed.lua
fc0b8db19c323e446c46f0e5c62741ea6c5034d80fffcf51be39db4b734634fc  script.packed.luau
```

> AST 生成的空表字面量会按 seed 以约 50% 概率输出为 `({})`，否则保留 `{}`；Packed 外层解码器是固定模板，不适用此变体。相同 seed 仍可逐字节复现。

> AST 状态机的决策树参数和循环状态固定使用 `_`，不会被短名重命名；Packed 会压缩整份代码，因此内部标识符不会明文显示。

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
Applying Step "Vmify"              -- 寄存器虚拟机化：AST → 加密字节码 + 调度器，并做 seed 驱动的指令布局与 VM 控制流变异
Applying Step "EncryptStrings"     -- 字符串加密（每条字符串独立密钥，运行时解密）
Applying Step "AntiTamper"         -- 反篡改/完整性检查
Applying Step "ConstantArray"      -- 常量抽取进数组并按索引取值
Applying Step "Wrap in Function"   -- 整体包进函数：newproxy 表键 + setfenv 环境注入
Applying Step "Cff"                -- 控制流平坦化：返回值携带状态 + 变量快照
Applying Step "NumbersToExpressions"-- 数字常量改写成 hex / 科学计数位移（方案 A）
Renaming Variables ...             -- 变量重命名为无意义短名
Generating Code ...
```

产物开头长这样（节选，单行压缩风格；这里为了看清结构手动加了换行）：

```lua
-- obfuscated by Prometheus0x5b
local g=newproxy();return((({[g]=function(...)local g;local function n(n)local B;
local z=LL.unpack or IP;local function e(...)return{n=L("#",...),...}end;
local function j(z)if z==0x17D5d then B=e(g[n+0XFDDa]);return nil end end;
local p=97629;while p do p=j(p)end;if B then return z(B,1,B.n)end end
...
end,a=function(f)return function(g)setfenv(f[p],setmetatable(g,{__index=_G}))
return function(...)return f[p](...)end end end}):a())({L=_G,J=assert,D=coroutine;T=debug,...}))(...)
```

> 控制流现在是**返回值式状态机**（对照样本反混淆器的版式）：原来的每条语句变成一个分支，
> 分支跑完 `return <下一状态>, <被线程化的局部量…>`，驱动器
> `local p=97629;while p do p=j(p)end` 把状态连同变量一起接回来。状态号是**随机 5 位数**、
> 分支按状态值排成二叉比较树（`if 368815e-1 > z then if z < 89415e-1 then ...`），
> 所以源码顺序和状态顺序完全对不上；函数里的 `return` 先把实参打包成
> `{n=L("#",...),...}`，整机跑完再 `unpack(t,1,t.n)` 还原。这个 vararg pack helper 在整个 dispatcher 内共享，
> 仅当至少一个被展平函数有返回路径时生成一次，同时保留尾部 `nil` 的数量。
> 只有被分支引用、且没被闭包捕获的局部量才进快照（闭包捕获的继续留在帧里共享）。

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
| 本目录样例（Lua51） | 51,215 B | **25,010 B（-51%）** |
| 本目录样例（Luau） | 52,179 B | **25,472 B（-51%）** |
| 12.6 KB 大样例 | 177,434 B | **115,955 B（-35%）** |

启动（整份执行，lua5.1，min/7 次，本次刷新后重测）：本样例 **7.5 ms（Medium）→ 37.0 ms（Packed）**；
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
| `Cff` / `Vmify` | 23,593 B | 控制流平坦化 / 虚拟机化（含指令流加密与 seed 驱动的指令变异） |
| `Weak` | 28,486 B | 基础混淆 |
| **`Medium`** | **51,215 B** | 上面这份，全套叠加（不含 Strong 的极限参数） |
| `Strong` | 51,499 B | 最强 |
| `Packed` | **25,010 B** | Medium + 整包 LZMA/Ascii85 压缩（跑起来先解压再执行） |

> VM 指令流以「打包 + 64 位非线性链式掩码 + 换表 base64」形式输出，运行时由 `unseal()` 解回指令数组；本次更新还加入 seed 驱动的指令布局变体和 VM 控制流变异。这个样例只有 15 条指令，解码器和调度器等固定开销占比偏高，高熵密文也不易被 Packed 的 LZMA 再压缩。12.6 KB 输入的历史尺寸（Medium 373,543 → 177,466 B，−52%）来自上一版测量，本次没有重新生成/测量该大样例，不代表当前版本数据。细节见 `ENVIRONMENT.md` 第 13 节。
