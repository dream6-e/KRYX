# envkit —— 为 Luraph 类样本改造过的环境模拟器

这是对 `arena/eebadb30-kryx` 里那套环境模拟（`mock_merged.lua` + `recorder/envlog.cpp`）的改造版。
**原版对 `Luraph15.2.lua` 有两个致命问题**，这里全部修掉了；另外补了一套原版完全没有的能力：**buffer 写侧插桩**。

---

## 0. 改了什么（对照原版）

| 问题（原版实测） | 原版 | 本改造 |
|---|---|---|
| 249 个顶层 `local` > Luau `kMaxLocalCount=200` → 原生**编译不过** | 无解 | 提供 `mock_globalized.lua`（169 行去 `local`，0 个顶层 local） |
| `luau-0.735` 的 `debug` 库**没有 `getupvalue`** → `capture()/inspect()` 全废 | 主流程坏 | 不依赖 upvalue，改在 C 层观测 |
| 只在 Lua 侧包 `buffer.read*` → 2.8M 次/秒级开销，且**看不到写入** | 只能读 | **C++ 原生包装读 + 写**，零 Lua 开销 |
| 无法判定"原地解密"是否收敛 | 无 | `--every N` 周期性全文哈希快照 + 收敛判定 |
| 无法抓"头字节变成合法 Luau 头"的瞬间 | 无 | `--hdrtrigger`：一旦 `v∈[3,14]∪{100} && types∈[1,3]` 立即落盘 |
| 缺 Roblox 面 → 目标在 `=Vector3.new` 处就 `index nil` 死 | 需手工 --mock | 内置 `fakeRoblox()`（47 个全局的最小实现） |

---

## 1. 构建

依赖 `arena/eebadb30-kryx` 里的 `Environment/vendor/luau-0.735`（3.6 MB 源码），把它放在本目录同级：

```
envkit/
  env2.cpp              <- 本改造主体
  mock_globalized.lua   <- 修过 200-local 上限的 mock
  runner.cpp            <- 极简宿主（跑我写的驱动脚本用）
  tools/                <- asttool / loadcheck / hdrdump / tv_check.lua / bench_pack.lua
  ../Environment/vendor/luau-0.735/
```

```sh
L=../Environment/vendor/luau-0.735
INC="-I$L/Common/include -I$L/Ast/include -I$L/Bytecode/include -I$L/Compiler/include -I$L/VM/include"
VM=$(ls $L/VM/src/*.cpp); LIB=$(ls $L/Common/src/*.cpp $L/Ast/src/*.cpp $L/Bytecode/src/*.cpp $L/Compiler/src/*.cpp)

g++ -O2 -std=c++17 -DNDEBUG env2.cpp $VM $LIB $INC -o env2      # 约 25 s
g++ -O2 -std=c++17 -DNDEBUG runner.cpp $VM $LIB $INC -o runner
```

---

## 2. `env2` 用法

```sh
./env2 [选项] <sample.lua>

  --no-call             只加载 + 执行模块体，**不调用**返回的 wrapper（默认调用）
  --dir DIR             落盘目录（默认 ./env2out）
  --minlen N            落盘阈值（默认 1024）
  --dump TAG            落盘文件名前缀
  --stats               结束时打印每个 buffer 的 读/写/最大偏移/首写头字节
  --hdrtrigger          头部成为合法 Luau 头（v∈[3,14]∪{100}, types∈[1,3]）时立刻落盘
  --every N             每 N 次写入对热点 buffer 做一次全文哈希快照（含收敛判定）
  --watch LEN           只对指定长度的 buffer 做 --every 快照
  --readbudget N        读次数上限（超出报错退出，防跑飞）
  --writebudget N       写次数上限
  --fuel SEC            仅记录（C 层无超时强制）
  --verbose             打印首写/fromstring 等事件
```

### 2.1 对 `Luraph15.2.lua` 的实测

```sh
./env2 --hdrtrigger --stats --minlen 20000 --no-call \
       --readbudget 8000000 --dir out /path/Luraph15.2.lua
```

输出（实测）：

```
pcall(module) = error  elapsed=32.61s
  err = sample:3: env2: read budget exceeded (8000000)
reads = 8000001  writes = 7875207  buffers = 135
  BUF len=186090 reads=76571 writes=37218   head=64 4A 35 53   <- Tv 的 gsub 结果
  BUF len=146033 reads=7838452 writes=7815727 head=70 40 DD 0A <- 目标字节码缓冲
  BUF len=50989  reads=50986 writes=12748   head=00 00 00 00
dumped = 3
```

**三条硬结论**（原版拿不到的）：

1. `186090` 那个 buffer 的写入次数 **正好 37218 = 186090/5** → 证实"每 5 字符一组"的 Base85 打包结构；
2. `146033` 的**头 21 字节 + 尾 14 字节在任何写入次数下都不变**（`70 40 DD 0A …` / `… 64 9D`），只有中间在变；
3. 每 5 万次写入它整体变化约 **81 800 字节**（稳定），差异窗口恒为 `[21, 146018]` → **整段在每一轮被重新扫过**，不是逐段推进后落定。

### 2.2 判定它是不是在收敛

```sh
./env2 --every 50000 --watch 146033 --minlen 999999 --no-call \
       --readbudget 6000000 --dir out /path/Luraph15.2.lua
```

```
[SNAP 1] writes=50000  hash=78f275fcccc9c38a head=70 40 DD 0A
[SNAP 2] writes=100000 hash=45b25e22b9c504c4 head=70 40 DD 0A
...
[SNAP N] ... 没有一对相同 -> 未收敛
```

40 个快照、200 万次写入，**没有任何一次收敛**。所以"等它稳定下来再读"这条路走不通——这正是 `纯Lua环境模拟实测.md` 里"2 亿次读取仍不收敛"的机制解释。

---

## 3. `runner` 用法（跑自己写的 Luau 驱动）

```sh
./runner driver.lua
```

提供：`getgenv()`（返回 `_G`）、`loadstring`（`optimizationLevel=0`）、`readfile/hostread`、`writefile/hostwrite`。
内置 `dofile` **没有**（luau-0.735 不提供），需要用 `loadstring(hostread(path))()`。

```lua
-- 例：只加载目标模块，不调用 wrapper，并统计它用到的全局
local src = hostread("/path/Luraph15.2.lua")
local f = loadstring(src, "=sample")
local ok, wrapper = pcall(f)
print("module:", ok, type(wrapper))
```

---

## 4. 已知限制

| 限制 | 说明 |
|---|---|
| **不是沙箱** | 目标脚本会真实执行；`env2` 只做观测与预算限制，不做副作用隔离 |
| `fakeRoblox()` 是**空壳** | `game`/`Enum`/`Instance` 都是"永远返回自己"的假值，不模拟 Roblox 语义；只够让外壳不报 `index nil` |
| `buffer` 插桩**不覆盖** Lua 侧对 `buffer` 表的直接改动 | 如果样本 `rawset(buffer, "readu8", ...)` 会绕过 |
| 读预算按**次数**不按时间 | 想限时请配合 `timeout(1)` |
| `mock_globalized.lua` 是**机械改写** | 只解决 200-local 上限；`debug.getupvalue` 缺失导致 mock 自带的 `capture/inspect` 仍然是坏的（用 `env2` 的 C 层观测替代） |
| `tools/loadcheck` 对任意垃圾会段错误 | Luau 加载器无防御；只对"已过头部门槛"的候选有意义 |

---

## 5. 和主报告的关系

- `混淆技术分析.md` §6：`186090` 与 `37218` 两个数字现在都有**运行时写侧证据**（`writes=37218` 恰好等于 `186090/5`）。
- `混淆技术分析.md` §8.4：`146033` 那个缓冲的"永不收敛"从推断变成实测（200 万次写入、40 次全文哈希，无一对重复）。
- `纯Lua环境模拟实测.md` §3.3：那里只说"2 亿次读取仍不收敛"，本文补上了**原因**（整段每轮重扫、首尾固定、中间 8.2 万字节抖动）。
