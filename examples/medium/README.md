# Medium 预设混淆示例

用本仓库编译出的 **Prom-Rust**（`leakD-rs`，Rust 版 Prometheus）对一个 Lua 脚本做
`Medium` 预设混淆，两个目标的产物都在这个目录里，可以直接跑。

| 文件 | 说明 | 大小 |
|---|---|---|
| `input.lua` | 原始脚本（来自上游 `Prometheus-Rust/out/script.lua`） | 246 B |
| `script.medium.lua` | `--preset Medium --seed 42 --Lua51` 产物 | 79,012 B（32,120% 源体积） |
| `script.medium.luau` | `--preset Medium --seed 42 --LuaU ` 产物 | 79,550 B |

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
e6c26e977d3ec5ac1b8cf6b1e24bb795dc4345ff360ab7bcfc833102f12f2368  script.medium.lua
e8cf9a5ec56b42d9956cee8fff1c76cdf5c0a72ed7a22c323198019e683a7a3e  script.medium.luau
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
local v local function I(I)local P=2736638961%(141001+12298267)while true do if P==275956598%16232741 then
return v[I-247750942%15483917]end if P==0 then break end end end local P,Y local S local function C(v,I,P)
...
```

预设梯度（强度递增）：`Minify` → `Weak` → `Cff` → `Vmify` → **`Medium`** → `Strong`。
体积不一定单调（`Cff` / `Vmify` 只做平坦化或虚拟化，`Medium` / `Strong` 才是全套叠加）：

| 预设 | `input.lua` 产物（Lua51） | 说明 |
|---|---:|---|
| `Minify` | 321 B | 只压行/改名 |
| `Cff` / `Vmify` | 18,363 B | 控制流平坦化 / 虚拟机化 |
| `Weak` | 32,090 B | 基础混淆 |
| **`Medium`** | **79,012 B** | 上面这份，全套叠加（不含 Strong 的极限参数） |
| `Strong` | 99,641 B | 最强 |
