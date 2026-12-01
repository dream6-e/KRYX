# 副 VM 拆分方案

> 状态：**仅方案，未实施**。本文只描述要做的步骤、约束与验收，不含任何已改动的代码。
>
> 目标读者：后续执行者（人或 agent）。所有行号基于 `a0b5a6f`。

## 0. 一句话目标

把「解密 / 常量池 / 报错改写 / 填充物」这几块从主 VM 的同一个函数作用域里搬出去，放进一个独立的**副 VM** 函数里执行；副 VM 通过 **buffer 返回值**把结果交回主 VM，返回值本身再做一层独立混淆，避免明文成片出现。

---

## 1. 搬什么、不搬什么

### 1.1 搬进副 VM（8 项）

编号沿用上一轮盘点结果，`src/VM/VM_Backend/Generator/impl_generator.rs` 的 `parts` 数组是权威顺序（第 710–725 行）。

| # | 内容 | 源码位置 | 现有产物变量 |
|---|---|---|---|
| 2 | KX1 解密库 | `VM_Backend/kx1.rs:293-350`（`lua_decrypt_lib`） | `kxE`/`kxR`/`kxKW`/`kxQ`/`kxB`/`kxKS`/`dec` |
| 3 | 黑盒计数器 `E` | `VM_Backend/Lua_core.rs:3-15` | 无（内联在流解密里） |
| 4 | 流解密 `O` | `VM_Backend/Lua_core.rs:16-24` | 无（`build_vm_core` 第二段） |
| 5 | 载荷解码链 | `block_dec_helpers` + `block_dec_readers` 中的**无状态函数**；`a3`/`a5`/`block_dec_header` 因持有载荷游标而**留主 VM**（见 §8 问题 1） | `bxor`/`b_rotr`/`u32_dec`/`f64_dec`/`read_string` |
| 6 | 常量池初始化 | `block_pools_init_strings` / `block_pools_init_numbers` | `global_strings` / `global_numbers` |
| 7 | `dec_chunk` 的常量段 | `block_dec_chunk` 的 `obf_s_consts` 分支（第 575–637 行） | `chunk.<kf_consts>` 及其 `__index` 元表 |
| 8 | 报错改写 | `Generator/entry_wrap.rs:192-228`（`wrap_entry`） | `wr` 包装函数 |
| 11 | buffer 别名字段 | `Generator/data_fields.rs:103-105`（`buffer_alias_fields`） | `{buf}=buffer` 等 4 个字段 |
| 12 | `shell_pad` 填充物 | `src/VM/shell_pad.rs` 全部（4 个产出函数：`pad_function` / `iife_stmt` / `pad_stmt` / `lib_alias`） | 壳表里的 `cD=function()end` 这类字段 |

### 1.2 留在主 VM（10 项）

| 内容 | 位置 | 为什么留 |
|---|---|---|
| `block_p_def` 伪类型表 | 第 252–272 行 | `execute` 的分派直接依赖 |
| `block_vm_core` 的 `E`/`O` 之外部分 | `Lua_core.rs` 其余 | 搬走 `E`/`O` 后剩不下多少，不单独拆 |
| `block_dec_header`（含 `a3`/`a5`） | 第 467 行 | **持有载荷读游标**，跨 VM 共享必崩（§8 问题 1） |
| `block_execute_def` + `execute` | 第 300–417 行 | **主解释器本体** |
| `dec_chunk` 的 `protos` 段 | 第 638–643 行 | **递归调用自身**，见 §3.1 |
| `main_chunk` 调用点 | 第 751 行 | 主字节码入口 |
| 反篡改守卫 8 组 | `VM_Backend/AntiTamper.rs:212-401` | **用户指定保留**（上一轮编号 1，未选入） |
| 环境表 `local u={...}` | `Reshape.rs` 注入 | 主 VM 与提升方法共享 |
| 无害三分支状态机 | `Generator/entry_wrap.rs:247-275`（`StateMachine::render`） | **用户指定保留**（编号 9，未选入） |
| `bit32` 兼容垫片 | `Generator/data_fields.rs:87-101`（`bit32_shims`） | **用户指定保留**（编号 10，未选入） |

---

## 2. 目标结构

### 2.1 现在（单函数作用域，全部平铺）

```lua
local L = ...
return ({ main = function(shell, aggv, ...)
    -- ① 内建别名
    -- ② 反篡改 setup（守卫散插在后面各个 gap 里）
    -- ③ KX1 解密库      ← 要搬
    -- ④ 载荷解码器       ← 要搬
    -- ⑤ 常量池初始化     ← 要搬
    -- ⑥ dec_chunk()     ← 常量段要搬，protos 段留
    -- ⑦ execute()        ← 留
    -- ⑧ entry_wrap       ← 要搬
    -- ⑨ shell_pad 字段   ← 要搬
    -- ⑩ buffer 别名      ← 要搬
end, J = function(v) return function(...) return v:main(...) end end }):J()(...)
```

关键事实：③④⑤⑥⑧⑨⑩ 全都靠**闭包共享局部变量**（`math_floor`、`string_char`、`bxor_fn`、`global_strings` 等）通信。这是拆分的核心难点。

### 2.2 目标

```lua
local L = ...
return ({ main = function(shell, aggv, ...)
    -- ① 内建别名（留）
    -- ② 反篡改 setup + trigger（留，产出 key）
    -- ③ 【副 VM 调用】拿到一个 buffer，解出全部产物
    local side = SIDE_VM(shell, <key>, <payload>)
    -- ④ 从 buffer 取回常量池（局部变量，逐个惰性解）
    -- ⑤ execute()（留）
    -- ⑥ entry_wrap（留壳，实际改写函数来自副 VM）
end, SIDE = function(...) ... end, J = ... }):J()(...)
```

**副 VM 返回值统一为 buffer**，不用表。主 VM 侧只保留「怎么从 buffer 读」这几行，读出来的东西尽量晚、尽量分散。

---

## 3. 三个必须先解决的硬约束

### 3.1 `dec_chunk` 的 protos 段递归（最高风险）

`impl_generator.rs` 第 638–643 行：

```lua
elseif state == obf_s_protos then
    fn_c.protos = {}
    for _=1,a5() do
        fn_c.protos[_] = fn_dec_chunk()   -- ← 递归调用自己
    end
```

`dec_chunk` 是**递归下降解码器**，子 proto 靠再次调用自己解出来。如果整段搬进副 VM，副 VM 也必须带着这个递归。

**决策**：`dec_chunk` 整体（含 protos 段）留在主 VM，只把 `obf_s_consts` 分支里「常量怎么解」这一步改成调副 VM 的逐条解密函数。

这样做的代价：常量池的**结构**（`chunk.consts` 的元表）还在主 VM，只把「密文 → 明文」的动作外包。这是可达的，也是唯一不破坏递归的拆法。

### 3.2 副 VM 也必须是明文

副 VM 要在主 VM 之前跑，它不能自己也是加密载荷（否则谁解它）。所以副 VM 的代码本身可读。

**这决定了副 VM 只承担「增加搬运成本」，不承担「不可绕过」。** 设计文档不承诺后者。

### 3.3 buffer 返回值必须能被主 VM 读回

用户指定用 buffer 返回。Luau 的 buffer API 有 `buffer.create`/`writeu8`/`writeu32`/`writef64`/`readu8`/`readu32`/`readstring`/`writestring`。当前产物已经在用（`Generator/data_fields.rs:103`）。

**限制**：buffer 只能存字节。所以返回值必须是「先序列化成字节流」。这需要一个序列化格式，见 §4「阶段 0」。

---

## 4. 执行步骤

### 阶段 0（前置）：buffer 返回值的线格式

副 VM 交回的东西分 5 类，全部塞进**一个 buffer**，用「段表 + 段体」布局。不引入新的 buffer API，现有产物已经在用 `buffer.writeu32 / writef64 / writestring / readu32 / readf64 / readstring`（`Generator/data_fields.rs:103`、`packer/decoder.rs:591`）。

```
偏移  内容
0     u8   版本号（随机 0x10..0x7F，唯一用途是让布局不像固定魔数）
1     u8   段数 n
2     u32  × n   段表：每段 [u8 段类型 | u24 段体长度]
...   段体（按段表顺序拼接，段体之间无对齐）
```

段类型（由 `rng` 在每个产物里重排编号，不固定）：

| 类型 | 段体内容 | 对应搬运项 |
|---|---|---|
| `STR` | `u32 count`，然后每项 `u32 len + bytes`（已解密字符串池） | 6 |
| `NUM` | `u32 count`，然后每项 `f64`（8 字节小端） | 6 |
| `KX` | KX1 密钥字（`u32 × 8`），供主 VM 侧解密用 | 2 |
| `FN` | 报错格式化所需的常量（位置串、前缀串、错误标记），主 VM 侧据此拼出 `wr` | 8 |
| `PAD` | 随机字节，长度随 `rng`，主 VM 直接跳过 | 12 |

关键约束：

- **`STR` 段必须整体先加密**（§4 阶段 E1）。写入 buffer 前用 `chacha8_xor` 或 `kx1` 逐字符串加密，主 VM 侧 `__index` 时单条解密。这样即便有人 dump 到 buffer，看到的也是密文中段。
- **游标不跨 VM 共享**：`dec_chunk` 的读取器 `a3`/`a5` 留在主 VM，副 VM 只用自己内部的独立游标解自己的 buffer（写侧）。两侧各有一套游标，互不干涉。
- **不允许长度前缀校验**（用户明确否决完整性校验）：段表只用于定位，不做 CRC、不做长度比对、不做魔数验证。越界按 Lua 默认行为报错即可。

### 阶段 A：抽出副 VM 的外壳（不改行为）

**A1.** 在 `impl_generator.rs` 新增 `build_side_vm(...) -> String`，产出一个独立函数：

```lua
local SIDE = function(shell, key, payload) ... return buf end
```

**A2.** 先把**最无害的 12 项**搬进去，验证接线正确：
- 12（`shell_pad` 填充物）—— 它本来就不产出任何值，搬进去只验证「副 VM 能跑起来」
- 11（buffer 别名）—— 只是 4 个字段赋值

**验收 A**：`print.lua` 产物仍能跑，输出 `nil / 1 / 2 / 3...`，与现状一致。

### 阶段 B：搬 KX1 与解码链（2、3、4、5）

**B1.** 副 VM 形参补上需要的壳表字段（`kbuf`、`k_bx`、`k_band`、`k_lrot`、`k_rrot`、`k_cntlz`、`k_cntrz`、`k_swap`）。

**B2.** 把 `kx1::lua_decrypt_lib` 的产出、`Lua_core::build_vm_core` 的 `E`/`O`、`block_dec_helpers`、`block_dec_readers` 依次移进副 VM 的函数体。

**B3.** 主 VM 侧删除这些定义，改为从副 VM 返回值取。

**风险点**：这些代码现在引用的是 `main` 函数里的局部变量（`math_floor` 等）。搬过去后要么改成 `shell.{字段}`，要么在副 VM 开头重新解构一次壳表。**选后者**（副 VM 自己解构，不依赖主 VM 的局部变量），保持两侧独立。

**验收 B**：全量 21 个用例 21/21。

### 阶段 C：搬常量池与逐条解密（6、7）

**C1.** 按阶段 0 的线格式，副 VM 把 `global_strings` / `global_numbers` 写成 buffer。

**C2.** 主 VM 侧 `dec_chunk` 的 `obf_s_consts` 分支改为：**不预先展开常量池**，而是在 `__index` 元表里按需调副 VM 的解密函数。

这一步是「防止明文成片」的核心。改动点在第 575–637 行的元表逻辑。

**C3.** `protos` 段保持原样（见 §3.1）。

**必须澄清的矛盾**：`dec_chunk` 的 `obf_s_consts` 段现在是「顺序读载荷 → 写进 `enc_c`/`desc` 表」，读游标由 `a3`/`a5` 的闭包状态持有。若把读取器搬进副 VM，主 VM 的 `protos` 段就没法接着读（§3.1 已决定 `dec_chunk` 留主 VM）。因此：

- **读取器 `a3`/`a5` 的实际归属 = 主 VM**（推翻 1.1 表里第 5 项的搬运范围，只搬 `bxor`/`b_rotr`/`u32_dec`/`f64_dec`/`read_string` 这些无状态的）
- 副 VM 只做「密文 → 明文」的纯运算，不碰载荷游标

这条是执行前必须先确认的**范围修正**，见 §8 问题 1。

**C2 的退路**：若逐条惰性解密导致性能不可接受，退回「常量池整体解密后放 buffer，主 VM 首次访问时才展开」，牺牲一部分防护换正确性。

**验收 C**：全量 21/21，且产物里搜不到成片的明文常量。

### 阶段 D：搬报错改写（8）

**D1.** `entry_wrap::wrap_entry` 生成的是 `local function wr(...)`，通过闭包引用 `execute`、`main_chunk`、`shell.pcall` 等。搬进副 VM 后这些引用全部失效。

**D2.** 改为：副 VM 只产出「报错格式化」这个纯函数（入参：错误值；出参：字符串），由主 VM 在 `pcall` 失败时调用。`pcall` 本身留在主 VM。

**验收 D**：故意制造一个运行时错误，确认报错文本仍是 `Kryx script: <位置>: <消息>`。

### 阶段 E：返回值独立混淆

**E1.** 副 VM 返回的 buffer 不是明文。按阶段 0 的约定，`STR` 段内的每条字符串在写入前单独加密，主 VM 侧 `__index` 时单条解回来。

**E2.** 编码方案要求：
- 复用现有 `kx1` 或 `chacha8_xor`，不新造轮子
- 密钥不来自环境检测结果（守卫保留在主 VM，副 VM 拿不到）
- 每份产物随机

**E3.** 主 VM 侧的「解码返回值」逻辑要分散到使用点，不要在开头一次性解完。

**验收 E**：产物里搜不到副 VM 返回值的明文形态。

### 阶段 F：回归与对比

**F1.** `cargo test --all-targets` 全绿。
**F2.** `bash tools/test-obfuscation.sh --ignore-timing --rounds 5` 21/21。
**F3.** release 0 warning。
**F4.** 体积对比（当前基准：print 108,566 B / roblox 139,902 B）。
**F5.** 与上一版样本逐项对比，说明代码变化（项目规则第 ⑤ 条）。

---

## 5. 关键技术决策（已定）

| 决策 | 选择 | 理由 |
|---|---|---|
| 交接方式 | **buffer 返回值** | 用户指定 |
| 返回值是否再混淆 | **是**，复用 kx1/chacha8 | 用户指定「防止直接出现明文」 |
| `dec_chunk` 整体 | **留主 VM** | protos 段递归，搬了必崩 |
| 常量段 | **只外包解密运算**，读游标留在主 VM | 避免游标跨 VM 共享 |
| 守卫 | **留主 VM** | 用户指定 |
| 副 VM 代码形态 | 明文函数，参与 `Reshape` 槽位化 | 与现有壳表结构一致 |
| 副 VM 命名 | 由 `rng.name()` 生成，参与 `shrink` | 不引入固定名 |

---

## 6. 已知风险

| 风险 | 等级 | 缓解 |
|---|---|---|
| `dec_chunk` 递归被破坏 | **高** | §3.1 决策：整体留主 VM |
| 常量读取游标跨 VM 共享 | **高** | 阶段 C2 的退路（整体解密 + 惰性展开） |
| 副 VM 搬走后主 VM 局部变量失效 | 中 | 副 VM 自己解构壳表，不依赖主 VM 局部变量 |
| `Reshape` 把副 VM 也槽位化，导致字段膨胀 | 中 | 副 VM 作为独立函数，让它走方法提升路径 |
| 体积上升 | 中 | 副 VM 会多一层函数开销与 buffer 序列化；预估 +5%~15% |
| 性能下降 | 中 | 逐条解密常量约 +40%~60%（只在阶段 C2 选「真正惰性」时）；若选退路则基本无影响 |
| `test/Prometheus/metatables.lua` 偶发 FAIL ≈1/8 | 低 | 已知问题，与本改动无关；失败时重跑 |

---

## 7. 与项目规则的对照

| 规则 | 本方案如何处理 |
|---|---|
| ① 不擅自改已有混淆步骤/格式，必须改先问 | **本方案就是先问**。§4 每个阶段都标注了会动哪些现有生成逻辑，执行前需用户逐阶段确认 |
| ② 不在需求上自加多余步骤 | 只做用户点名的 8 项搬运 + buffer 返回 + 返回值混淆，不加校验、不加新编码算法 |
| ③ 每次改动后测试编译 + 所有混淆后 luau 运行无报错 | 每个阶段都有独立验收（§4 各阶段末尾） |
| ④ 更新后把混淆输出与改动文件上传 GitHub | 阶段 F 收尾时执行 |
| ⑤ 与上次混淆样本对比并说明变化 | 阶段 F5 |

---

## 8. 待用户确认的问题

以下 4 条在执行前必须明确，否则会走错方向：

1. **范围修正（必须先答）**：§4 阶段 C 里发现「读取器 `a3`/`a5` 搬走」与「`dec_chunk` 留主 VM」直接冲突。建议第 5 项只搬**无状态的解码函数**（`bxor`/`b_rotr`/`u32_dec`/`f64_dec`/`read_string`），`a3`/`a5` 留在主 VM。是否同意这个缩小？

2. **阶段 C2 的强度选择**：改成「真正逐条惰性解密」（防护强，性能 +40%~60%，风险高）还是「整体解密后放 buffer、首次访问才展开」（防护弱，性能基本无影响，风险低）？

3. **守卫的物理位置**：守卫要留在主 VM，但现在是**散插在 `parts` 各段之间**（`impl_generator.rs:730-733` 的 `for guard in shuffled_guards` 循环）。搬走 8 项后 `parts` 会大改，守卫的插入缝隙也随之变化——**守卫的分布形态会变**。这属于改混淆格式，按规则第 ① 条需要明确同意。

4. **副 VM 的可见性**：副 VM 是挂在 `return({...})` 表的字段上（可被 `pairs` 枚举到），还是放在函数内部的局部变量（不可枚举但也不是方法）？

---

## 9. 预估工作量

| 阶段 | 相对工作量 | 主要难点 |
|---|---|---|
| A | 0.5 | 接线、验证副 VM 能跑 |
| B | 1.5 | 8 项里最杂，依赖链最长 |
| C | 2.0 | 递归约束 + 逐条解密的正确性 |
| D | 1.0 | `entry_wrap` 闭包依赖全部失效 |
| E | 0.5 | 复用现有加密，无新算法 |
| F | 0.5 | 回归 |
| **合计** | **≈6.0**（约为「哨兵扁平化」那轮的 3 倍） | |

按项目现有节奏，这是**分多次会话的大工程**，不建议一次做完。
