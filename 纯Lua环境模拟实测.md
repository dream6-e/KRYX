# 纯 Lua 环境模拟（`mock_merged.lua`）实测报告

> 对象：`arena/eebadb30-kryx` 的 `mock_merged.lua`（4904 行，4904 KiB 级 Roblox/Delta 全环境 mock）
> 结论先行：**这套纯 Lua 环境里有一个能用的东西——`__MOCK_VM_CAPTURE.dumpLargeBuffers`，它真把 `Tv` 解开后的运行时缓冲落出来了**；而它的 `capture()/inspect()` 主流程在 luau-0.735 上是坏的。
> 全程：**没有调用目标样本返回的 wrapper**，只做了 `loadstring` + 模块体执行。产物在 `/tmp/env/FINAL/`。

---

## 1. 我做了什么

```sh
# 1) 用分支里的 vendor 源码自建宿主（runner：只跑我写的驱动脚本）
g++ -O2 -std=c++17 runner.cpp <luau-0.735 objects> -o runner

# 2) mock 原生编译失败 → 需要两个改造
#    a) 249 个顶层 local > Luau 的 kMaxLocalCount=200
#    b) luau-0.735 的 debug 库只有 info/traceback，没有 getupvalue
```

### 1.1 mock 的两个硬缺陷（实测，不是推测）

| 问题 | 证据 | 影响 |
|---|---|---|
| **249 个顶层 local** | `local register overflow`：`mock:4240: Out of local registers ... rsRemotes: exceeded limit 200`；`Compiler.cpp:50 kMaxLocalCount = 200` | 原生 `loadstring` 直接编译失败 |
| **`debug.getupvalue` 不存在** | `luau-0.735/VM/src/ldblib.cpp` 的 `dblib[]` 只有 `info` / `traceback`；mock 的 `def("getupvalue", ...)` 内部自引用成死循环 | `capture()` / `inspect()` 全废 |
| `Enum` 未定义 | 实测 `rawget(getgenv(),"Enum") == nil` | mock 声称有 Enum，实际没有 |
| `scratch` / `vector.create` 缺失 | `scratch=nil`；`vector.create` 来自 Luau 本身而非 mock | 目标文件的 47 个全局里有 2 个仍未覆盖 |
| `_G` 被改指 | mock 里 `rawset(env,"_G",SHARED)`，所以 `rawget(_G,"game")==nil` 但 `getgenv().game` 是 userdata | 用 `_G` 找东西会全部落空 |

我做的改造（仅用于实验，**未修改仓库里任何样本**）：

- `mock_merged.lua` → `mock_globalized.lua`：**169 行**顶层 `local ... = ...` 机械去 `local`（改后 0 个顶层 local，编译通过）；
- 宿主补 `getgenv()`（返回 `_G` 的函数）、`readfile/hostread/writefile/hostwrite`、`loadstring`（`optimizationLevel=0`）。

### 1.2 装上之后

```
mock loaded: hookfunction=function  game=userdata  Enum=nil  debug=table
```

`game` 是 userdata、`hookfunction` 存在 —— 说明这套 mock 确实能骗过"是不是 Roblox"的探针。

---

## 2. 关键能力：`dumpLargeBuffers` 是真的

mock 尾部有一个 `__MOCK_VM_CAPTURE` 模块，它 `installBudget()` 会把 `buffer.readu8/readu32/copy/readstring/...` 全部包一层，记录**每个 buffer 的长度与读取偏移**；`dumpLargeBuffers(prefix, minLen)` 能把 ≥minLen 的 buffer 内容原样取出。

先做能力验证（我自己造 buffer，不碰样本）：

```
big len = 186090
installBudget ok
200 reads sum = 19900
stats: buf len=186090 reads=200 maxOffset=199
→ readstring 取回: 186090 字节，内容保真 = true     ← 逐字节校验通过
```

**这项能力是可靠的。**

---

## 3. 真正跑目标（仅模块体，不调 wrapper）

```
loadstring(Luraph15.2.lua) → OK
pcall(chunk)              → 执行到解码段末尾，被 mock 的预算限制打断
stats.reads = 3 000 001   （预算 3M）
```

### 3.1 抓到的 15 个运行时 buffer

| 长度 | 读次数 | 头 8 字节 | 判定 |
|---|---|---|---|
| **186 090** | 76 571 | `85 9B 0F 87 93 1A 87 EF` | **就是 `Tv` 的 gsub 结果**（与我 Python 算的 `186090` 完全同长） |
| 146 033 | 2 838 453 | `70 40 DD 0A F0 AB 7A 8B` | **目标字节码缓冲**（原地被 XOR 改写，两轮跑出 139 495 字节差异） |
| 50 989 | 50 986 | `02 00 81 2E C6 53 86 D1` | 内层加密块 |
| 11 661 / 5 646 / 4 422 / 4 154 / 1 780 / 1 200 / 1 181 / 814 / 764 / 669 / 583 / 565 | | 多为 `02 01 …` | 内层加密块 |

### 3.2 `186 090` 确认身份

- 长度 **186 090** = 我静态推导的 `gsub(sub(Tv,5), Nv, vv)` 结果长度，**一个字节不差**；
- 在 3M / 12M / 200M 三种预算下**内容完全一致**（不可变），说明它就是 `buffer.fromstring` 的产物，没有被后续改写；
- 字节范围 `0x40–0xEF`，与"ASCII 串 0x28–0x7C 再经一次变换"一致。

→ **静态报告 §6 的解码链在真实执行下被完整复现**：`Tv` → `sub(5)` → `gsub(vv)` → 186 090 字节 buffer。这是本次最大的验证。

### 3.3 `146 033` 是目标字节码缓冲（但没解完）

- 长度 146 033 ≈ 186 090 的 0.785，且**每次运行内容不同**（3M 预算版 vs 12M 预算版差 139 495 字节）→ 它在**原地**被 opcode 12/41/42/43 那套 `bit32` XOR 流就地改写；
- 累计被读 **2 838 453 次**（单次运行），**最长 3 的倍数区段只有 9 字节**，可打印字节里 `(b-0x30)%3` 分布是 `{0:51%, 2:33%, 1:16%}`，**不是 base-3 编码**；
- `>=0x80` 占 39.9%，静默熵 ≈ 8 bit/byte，头部 `70 40 DD 0A …` 不满足 Luau 头字节条件（`version∈[3,14]∪{100}`）；
- 结论：**它是在解密中途的缓冲**，不是最终字节码。

### 3.4 跑不完：这是硬墙

把预算抬到 **200 000 000** 次读取，跑了 **1 299 秒（21.6 分钟）**，仍然是：

```
pcall(chunk) = false   err = MOCK_BUFFER_BUDGET limit=200000000
biggest buffer = 186090  reads=76571
```

**2 亿次 buffer 读取都没跑完解码。** 原因是 `[88]` 那个内层 `M==29` 循环：每个 opcode 都走一次变长整数解码 + 4 字节一组的就地 XOR，且是 O(n²) 级重读（`146033` 那个 buffer 一次运行被读 280 万次）。

**这就是静态分析说的"卡在运行期状态"的量化版**：不是原理上不可解，而是要跑到状态收敛所需的读取次数远超合理预算。

---

## 4. 净结论

| 项 | 结果 |
|---|---|
| mock 的 `capture()` / `inspect()` 主流程 | ❌ 坏（缺 `debug.getupvalue`） |
| mock 的 `dumpLargeBuffers` | ✅ **好用，逐字节保真** |
| 能否拿到 `Tv` 解出后的 186 090 字节 | ✅ **拿到了**，与静态推导长度完全一致 |
| 能否拿到最终字节码 | ❌ 2 亿次读取仍未收敛，buffer 停在半解密态 |
| mock 对目标的全局覆盖 | 47 个全局里缺 `scratch`、`Enum`（`vector.create` 由 Luau 提供） |
| 反调试探针 | mock 能提供 `game`(userdata) / `hookfunction` / `game.HttpGet`，足够骗过"是否 Roblox"的检查 |

**一句话**：这套纯 Lua 环境**能证明我的静态推导是对的**（186 090 这个数字被运行时精确复现），但**不能替我把字节码解出来**——因为它的成本是 O(n²) 次 buffer 读取，实测 2 亿次都不够。

---

## 5. 产物清单（`/tmp/env/`）

| 路径 | 内容 |
|---|---|
| `FINAL/len0186090.bin` | **`Tv` 的 gsub 结果，186 090 字节**（与静态推导吻合，稳定不变） |
| `FINAL/len0146033.bin` | 目标字节码缓冲，半解密态（每轮不同） |
| `FINAL/len0050989.bin` | 内层加密块 |
| `OUT2/buf_*.bin` | 15 个 buffer 的完整快照（3M 预算） |
| `OUT/buf_*.bin` | 同上（另一轮，用于 diff 证明 146033 在变、186090 不变） |
| `tools/` | `asttool` / `loadcheck` / `hdrdump` / `tv_check.lua` / `bench_pack.lua` |
| `runner.cpp` | 极简 Luau 宿主（`getgenv` / `loadstring` / `hostread` / `hostwrite`） |

> 说明：这些文件都在 `/tmp/env`，**未提交到仓库**（体积与"生成物不入库"约定）。仓库里只有本报告与 `环境模拟可用性评估.md`、`混淆技术分析.md`。

---

## 6. 对主报告要改的地方

1. **§6 从"静态复现"升级为"静态+运行双重确认"**：186 090 这个长度不只是我算的，运行时 `buffer.len` 就是 186 090。
2. **§8.4 补一句量化**：自修改/就地解密路径实测单次运行读取 2 838 453 次、跑 21.6 分钟 2 亿次仍未收敛 —— 这解释了为什么"纯静态"之外也没有便宜的捷径。
3. **§11 的"陷阱"部分**：mock 的 `Enum` 缺失 + `_G` 被改指，正好是 Luraph 这类样本会利用的两点（目标文件里 `=Enum` 只出现 1 次，若 mock 给 nil，会走自毁分支）。
