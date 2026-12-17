# Medium 预设混淆示例

用本仓库编译出的 **Prom-Rust**（`leakD-rs`，Rust 版 Prometheus）对一个 Lua 脚本做
`Medium` 预设混淆，两个目标的产物都在这个目录里，可以直接跑。

| 文件 | 说明 | 大小 |
|---|---|---|
| `input.lua` | 原始脚本（来自上游 `Prometheus-Rust/out/script.lua`） | 246 B |
| `script.medium.lua` | `--preset Medium --seed 42 --Lua51` 产物 | 77,714 B（31,591% 源体积） |
| `script.medium.luau` | `--preset Medium --seed 42 --LuaU ` 产物 | 78,833 B |

## 复现命令

```bash
source Prometheus-Rust/scripts/env.sh
BIN=Prometheus-Rust/src/target/release/leakD-rs

$BIN --preset Medium --seed 42 --nocolors --Lua51 \
     --out examples/medium/script.medium.lua examples/medium/input.lua

$BIN --preset Medium --seed 42 --nocolors --LuaU \
     --out examples/medium/script.medium.luau examples/medium/input.lua
```

同一条命令、同样的输入路径和 seed，输出逐字节一致：

```
5bd867eab878df70484b004f4aaab2a4cc4ffb32e01beba838f3c191dc6c5b12  script.medium.lua
473b4d587fe0762a526d4da1f11fc1d3852523b922fa44d87e204cc92b55fb71  script.medium.luau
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
```

和未混淆的 `input.lua` 输出完全一致（`print("deobf baby ez ")`）。

已用 `环境/toolchains/bin/lua5.1`（Lua 5.1.5）和 `环境/toolchains/bin/luau`（Luau 0.735）实测通过；
`Prometheus-Rust/scripts/verify.sh` 会对 `Medium` 在内的 6 个预设做同样的对照检查。

## Medium 预设做了什么

混淆器日志里这一步的流水线是：

```
Parsing ...
Applying Step "Vmify"              -- 寄存器虚拟机化：把 AST 编译成自定义字节码 + 调度器
Applying Step "EncryptStrings"     -- 字符串加密（每条字符串独立密钥，运行时解密）
Applying Step "AntiTamper"         -- 反篡改/完整性检查
Applying Step "ConstantArray"      -- 常量抽取进数组并按索引取值
Applying Step "Wrap in Function"   -- 整体包进函数，避免污染全局环境
Applying Step "Cff"                -- 控制流平坦化：while + 状态机分发
Applying Step "NumbersToExpressions"-- 数字常量改写成等价算术表达式
Renaming Variables ...             -- 变量重命名为无意义短名
Generating Code ...
```

产物开头长这样（节选，单行压缩风格）：

```lua
-- obfuscated by Prometheus0x5b
local L=newproxy()return({[L]=function(...)local L local function f(f)local J=(141001+47397495)%444285
while true do if J==275956598%16232741 then return L[f+248101159%15504518]end if J==0 then break end end end
...
```

> 变量名现在是 **1–2 个随机大小写字母**（`L`、`f`、`J`、`D`…），不会再出现 `b6`、`D6` 这种带数字的名字；
> 不同作用域之间会复用同名变量（同一份产物里 305 处 `local` 只用了 45 个不同名字）。

> 最外层包装是 `local <key> = newproxy() return ({[<key>] = function(...) … end})[<key>](...)`：
> 整段代码被塞进一张"以 newproxy userdata 为键"的单元素表里，再按同一个键取出来调用。
> 等价于老式 `return (function(...) … end)(...)`，但入口不再是一个顶格的函数字面量，
> 静态扫 `return\s*\(function` 找不到它。

预设梯度（强度递增）：`Minify` → `Weak` → `Cff` → `Vmify` → **`Medium`** → `Strong`。
体积不一定单调（`Cff` / `Vmify` 只做平坦化或虚拟化，`Medium` / `Strong` 才是全套叠加）：

| 预设 | `input.lua` 产物（Lua51） | 说明 |
|---|---:|---|
| `Minify` | 321 B | 只压行/改名 |
| `Cff` / `Vmify` | 18,353 B | 控制流平坦化 / 虚拟机化 |
| `Weak` | 22,460 B | 基础混淆 |
| **`Medium`** | **77,714 B** | 上面这份，全套叠加（不含 Strong 的极限参数） |
| `Strong` | 104,686 B | 最强 |
