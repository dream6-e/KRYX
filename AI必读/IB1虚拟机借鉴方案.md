# IB1 虚拟机借鉴方案

> 来源：`arena/a7d2e26b-kryx` 分支上的 `Ironbrew 1.zip`（2283135 B，576 个条目，130 个 `.cs`），
> 以及同分支 `ironbrew1-linux/out/out.lua`（IB1 对 12.8 KB Roblox demo 的产物，215546 B）。
>
> 本文只讨论**虚拟机部分**，不涉及 IB1 的控制流平坦化、字符串加密、CLI 打包等其它模块。
>
> **核实状态**：每一条都对照过 KRYX 当前源码（`dba77a9`），标注了「已有 / 缺失」。
> 初稿里我曾误判两条（列式存储、二分分派树），复核后确认 KRYX **已经实现**，已在下文更正。

---

## 0. 先更正两个误判

在写这份文档前，我按「IB1 有 → KRYX 大概没有」的假设列了初稿，对照源码后发现有两条是错的。这里先讲清楚，避免后续基于错误前提做改动。

### 误判一：以为 KRYX 指令是定长 4 元组

`impl_generator.rs:312-325` 里确实有一段

```rust
format!("{}[{}][1]", var_insts, var_pc)  →  format!("{}[{}]", var_opcodes, var_pc)
format!("{}[{}][2]", var_insts, var_pc)  →  format!("{}[{}]", var_a_arr, var_pc)
```

但这是**从**定长形态**改写成**列式形态，方向和我理解的相反。产物实测确认是 4 个平行列：

```lua
local S=X[L]local Y=e[L]local w=u[L]local o=y[L]L=L+0X01_
```

`X`/`e`/`u`/`y` 就是 `Col_Enum`/`Col_A`/`Col_B`/`Col_C` 四个列，`L` 是 PC。**KRYX 已经是列式存储。**

### 误判二：以为 KRYX 分派是线性 `elseif op==N` 链

`Opcodes/mod.rs:127` 里确实有

```rust
let conditions: Vec<String> = self.opcodes.iter().map(|op| format!("op == {}", op)).collect();
let condition = conditions.join(" or ");
```

但 `impl_generator.rs:364` 后来会调用 `build_opcode_tree` 把这串 `or` 链**重排成二分树**：

```rust
fn build_opcode_tree(handlers: &[(u32, String)], min_idx: usize, max_idx: usize, ...) -> String {
    let mid = (min_idx + max_idx) / 2;
    let cond = ControlFlowBuilder::generate_opaque_predicate(handlers[mid].0 as i64, var_op, "<=", keys, rng);
    format!("if {} then {} else {} end ", cond, left, right)
}
```

产物实测是 354 层 `[ae](S<=S and S or D,ac)>0x...` 形式的比较树，且**比较方向每层随机翻转**（`direction = rng.range(0, 2) == 0`）。

---

## 0.5 第一轮实施记录（2026-11-18）

本轮已落地三条，全部通过 `cargo test --lib 105/105` 与
`test-obfuscation.sh --rounds 3` 的 `PASS=21 FAIL=0`。

### 已做 §3 功能性水印

`WORDS` 由 9 个词扩展到 10 个，第 10 个是 `KRYX`：

```rust
const WORDS: [&str; 10] = [
    "type", "function", "pcall", "debug", "info",
    "[C]", "s", "loadstring", "load", "KRYX",
];
```

它参与 B 方案的明文带构造，因此：

- 产物里**搜不到** `"KRYX"` 这个字面量（只剩 decoder 的 chunkname 那一处）
- 它的首字符 `K` 自动成为搜索时的候选首字节之一（明文首字节必来自词首字符集合）
- 成本：明文 44 → 48 字节，搜索空间不变（首字符候选从 8 个变 9 个）

**按用户要求，不做任何完整性校验** —— 水印只是求解流程的一部分，
不参与失败判定。

### 已做 §4 幽灵 opcode

`impl_generator.rs` 在 `handlers_list` 排序之后、构建分派树之前追加：

```rust
let ghost_n = rng.range(real_n / 6, real_n / 3 + 1).max(2);
let cand = rng.range(60000, 80000) as u32;   // 真实编号是 80000..99999
let body = handlers_list[rng.range(0, real_n)].1.clone();  // 复制真实 handler
handlers_list.push((gid, body));
```

**关键**是复制真实 handler 而非手写 —— 手写的假 handler 在变量命名、
语句顺序、空格上必然与真的不同，反而成为识别特征。

实测：`if` 分支数 884 → 1036（+152），产物 112 KB → 121 KB。

### 已做 §2 —— 但不是「动态基址」，是「索引混淆」

**这里要说明一处方案修正**：IB1 的「常量池动态基址」在 KRYX 架构里
**做不了**。

IB1 能写 `l[ek[h]+m]` 是因为它的常量池是**一段连续字节流**，`m` 是流内
起始偏移，平移后仍落在流内。KRYX 的常量是**离散 Lua 表**，按下标存储，
`Consts[imm+1]` 加任何非零偏移都会读到别的常量。

所以本轮改成了**索引混淆**：让那个写死的 `+1` 变成一个恒等于 1
但形态不同的表达式。

`OpcodeConfig` 新增 `const_base` 字段，12 处 `{{CONSTS}}[{}+1]`
全部改成 `{{CONSTS}}[{}+{{CBASE}}]`，`CBASE` 随机取下面两种之一：

```lua
((6+6)/(6+6))           -- 恒为 1
((6*6+1-6*6))           -- 恒为 1
```

实测产物里出现 37 处 `+((...)` 形态。

**踩过的坑（值得记下来）**：第一次我用 `}}[{}+1]` 做批量替换，
结果误伤了 6 处**非**常量访问（`UPVALS` / `PROTOS` / `STK`），
产物报 `attempt to perform arithmetic (add) on number and nil`。
必须带 `{{CONSTS}}` 前缀精确匹配。

### 第二轮：常量描述符惰性物化（2026-11-18）

在索引混淆之上再加一层：**常量表不再在构造期一次填满**。

原来 `state == s_consts` 分支里，N 个常量的 `{kind, payload, raw_idx}`
三元组是**一次性全部建好**的：

```lua
for _=1,N do
    if t==1 then enc_c[_] = {1, read_byte()~=0}
    elseif t==2 then enc_c[_] = {2, numbers[raw+1], raw}   -- 立刻取池
    elseif t==3 then enc_c[_] = {3, strings[raw+1], raw}
    end
end
```

改成只存一个**扁平数字描述符**，把三元组推迟到首次访问：

```lua
desc[_] = kind * 2^32 + raw_idx      -- 单个数，无表、无池引用
```

`__index` 里在「查 `enc_c`」失败后插入物化分支：

```lua
if not e then
    local dv = desc[k]
    if dv then
        desc[k] = nil                       -- 就地销毁
        local dk = math_floor(dv / 2^32)
        local di = dv - dk * 2^32
        -- dk == 1/2/3 还原三元组
        enc_c[k] = e                        -- 物化结果写回，供缓存清空后复用
    end
end
```

要点与踩坑：

1. **必须写回 `enc_c[k]`**。`cache` 满 `CONST_CACHE_LIMIT`(32) 会整体清空；
   只销毁 `desc[k]` 不写回，缓存一清该常量就永久丢失。症状是
   `attempt to get length of a nil value`，且只在常量访问次数 >32 的用例上出现
   （`examples/print.lua` 访问次数少，测不出来）。
2. **打包基数只能用 `format_num`，不能用 `obfuscate_num`**。
   后者会引入 `BIG_POOL` 的模运算包装（`a % big`），而 Lua 里 `%` 对
   大于 2^53 的浮点值不精确，2^32 会被污染成非整值。
   症状是 `attempt to perform arithmetic (mod) on table and number`，
   而且**随机出现**（取决于 `BIG_POOL` 抽到哪个大数）。
3. `desc` 必须是 `mt_consts` **同一作用域**的局部变量，不能挂到表上
   （`t.desc`）。挂表会在 `__index` 里递归触发自身，直接 stack overflow。

实测：产物从 119142 B → 125646 B（描述符数组比三元组表多一层索引开销），
`examples/print.lua` 输出与源**逐字节一致**。

**收益边界（必须说清楚）**：`global_numbers` / `global_strings` 两个池
仍然在启动时全量读入（受 payload 链式加密限制，无法随机定位），
所以这层只抹掉了「槽位 → 池下标」的对应关系，抹不掉池本身。

实测更正（同日）：上面这句「启动时全量读入」说得不准。数字池存的是
**8 字节密文**（实测 `pool[1] = {20,78,226,...}`），解密发生在
`dec_num(entries[raw_idx+1], raw_idx)` 调用点。所以池里从来不是明文。

### 第三轮：删除恒等式索引混淆，改为真索引重映射 + 幽灵条目（2026-11-18）

**为什么要删**：`const_base` 只有两种形态、变量 `v∈[2,9]`，枚举空间 16，
且全篇同一个表达式、恒值为 1。攻击者看一眼就能折叠，正则失效都不算。
这是我方判定「太弱」的直接原因。

**新方案**：不再伪装 `+1`，而是让「逻辑索引」和「物理槽位」之间真正错位。

1. **预扫描** `scan_const_remap_all`：先复制一份 chunk 流走一遍，
   收集 `RK` 编码（`b>=128` / `c>=128`）引用的常量下标 —— 这些**钉住不重映射**，
   保持 identity（RK 路径改起来风险不成比例）。
   剩下的自由下标随机全排列成 `remap: orig -> phys`。
2. **指令改写**：只对 `IABx` 模式且 `b_mode()==K` 的指令把 `b` 换成 `remap[b]`。
3. **常量表重排**：写出时按 `inverse_remap` 顺序排，物理槽位 p 放的是原始索引那条。
4. **幽灵条目**：物理槽位总数比真实常量多 `2..=5` 个，全填「与本 chunk 真条目统计形状一致」
   的假数据（数字条目从本 chunk 已用数字换低位；字符串条目同位追加一个字符）。
   它们没有任何指令引用，但类型分布/池下标的形态与真条目同源，筛不掉。

**踩过的坑（这个 bug 100% 复现，不是随机误编译）**：

`rewrite_chunk` 的指令循环里会为全局槽位**追加**别名常量：

```rust
local_consts.push((2, (alias as f64).to_le_bytes().to_vec()));
```

但 `remap` 是按**追加之前**的常量数算的。原实现用

```rust
let mut inverse_remap: Vec<usize> = vec![0; local_consts.len()];
```

于是追加的那几条在 `inverse_remap` 里落到默认值 0，写出常量表时**根本没被写出**，
全局槽位取到错误的值。症状：`test/roblox.lua` 稳定 `FAIL: T8`（T8 测 `getfenv`/`setfenv`），
5/5 全失败，而基线 5/5 全通过。

修法：`inverse_remap` 用 `Option<usize>` 且初值填 identity，
只让 `remap` 覆盖它声明的那一段；追加的别名常量保持原位。

**实测效果**：

| 项 | 改前 | 改后 |
|---|---|---|
| `examples/print.obfuscated.lua` | 125646 B | **124184 B** |
| `+((6` 等恒等式形态 | 37 处 | **0 处** |
| `--rounds 3` × 4 次 | 20~21/21 | **21/21 × 4** |
| `--rounds 5` × 2 次 | 20~21/21 | **21/21 × 2** |
| `--mb` | 14~15/21 | **17/21** |
| `cargo test --lib` | 105/105 | 105/105 |

注意：删掉恒等式之后产物反而**变小**了（-1462 B），
因为不再有那些 `((6*6+1-6*6))` 的包装字符。

---

## 1. 现状核实表

| # | 技术 | KRYX 现状 | 证据 |
|---|---|---|---|
| 1 | 列式指令存储 | ✅ **已有** | 产物 `X[L]/e[L]/u[L]/y[L]`；`impl_generator.rs:311-326` |
| 2 | 二分分派树 | ✅ **已有** | `Generator.rs:729 build_opcode_tree`；产物 354 层比较 |
| 3 | 分派方向随机翻转 | ✅ **已有** | `Generator.rs:734 direction = rng.range(0,2)==0` |
| 4 | 恒真谓词混淆 | ✅ **已有** | `ControlFlowBuilder::generate_opaque_predicate` |
| 5 | opcode 洗牌 | ✅ **已有** | `Context.rs:24-29 opcode_map` 全排列 |
| 6 | 幽灵 opcode | ✅ **已做** | `handlers_list` 追加真实 handler 的副本，进分派树 |
| 7 | 多态 opcode | ❌ **缺失** | 全仓 `polymorph` 命中 0 |
| 8 | 常量索引混淆（恒等式伪装） | ❌ **已删除** | 枚举仅 16 种、恒值 1，无实质作用，见 §0.6 |
| 8b | 常量索引重映射 + 幽灵条目 | ✅ **已做** | `scan_const_remap_all` + 物理槽位打散，见 §0.6 |
| 9 | 列语义位置随机 (Perm) | ❌ **缺失** | 全仓无 `Perm`/`column_order` |
| 10 | 元表代理取指 | ❌ **缺失** | 全仓无 `getInstr`/动态合成指令 |
| 11 | 功能性水印 | ✅ **已做** | `KRYX` 作为第 10 个词进入 B 方案明文带 |
| 12 | 闭包令牌闸门 | ❌ **缺失** | `chunk.consts` 等是公开字段，随处可读 |
| 13 | 时变偏移 | ❌ **缺失** | 全仓无 `rotationOffset` |
| 14 | 静默 OOM 炸弹 | ❌ **缺失** | 建议**不要**加（见 §15） |
| 15 | 常量描述符惰性物化 | ✅ **已做** | `desc[k]` 首次访问才展开，就地销毁 |

---

## 2. 【P0】常量池动态基址

### IB1 做法

```lua
-- OpGetTable 之外的常量读取
local ei = l[ek[h] + m]      -- m 是运行期算出的偏移
```

`m` 不是立即数，是每个 chunk 入口用 `chunk_id` 派生的：

```csharp
// ObfuscationContext 里
M = (ChunkId * 素数 + BuildSeed) % ConstCount
```

### KRYX 现状

`src/VM/Opcodes/mod.rs:106`

```rust
pub fn cnst(&self, idx: usize) -> String {
    format!("{}[{}+1]", self.cfg.consts, self.raw_inst(idx))
}
```

常量索引 = 指令立即数 + 1。**静态分析可以直接把指令里的数和常量表下标对应起来**。

### 改法

1. `OpcodeConfig` 加字段 `const_base: String`（运行期变量名）
2. `InstantiateChunk` 入口随机赋值：`const_base = (chunkId * 7919 + seed) % #Const`
3. `cnst()` 改成 `format!("{}[{}+{}]", self.cfg.consts, self.raw_inst(idx), self.cfg.const_base)`
4. `#Const` 是 2 的幂时用 `%` 会更慢，建议取质数长度的表（padding 到质数）

### 收益 / 代价

- 收益：切断「指令立即数 → 常量下标」的静态对应关系
- 代价：每条常量读取多一次加法；无体积增加
- 改动量：**极小**（一个字段 + 一处格式化字符串）

---

## 3. 【P0】功能性水印

### IB1 做法

`Ж`（U+0416，全角）散布在 51 块 base85 字符串里，**解码器校验它**：

```lua
local function decodeAscii85Noise(str)
    for i = 1, n do
        local b = Byte(str, i);
        if b >= 33 and b <= 117 then          -- base85 数字范围
            acc = acc * 85 + (b - 33);
```

`Ж` = U+0416，UTF-8 编码是 `0xD0 0x96`，**两个字节都大于 117**，所以被跳过。删掉它不影响解码——**但水印校验会失败**，然后走进 OOM 炸弹。

IB1 的工具 `tools/watermark.py` 会把水印插进码流，同时改解码器让它必须存在。

### KRYX 现状

水印是三个明文字符串：

- `decoder.rs:122 let sb_chunk = "KRYX";`（chunkname）
- `impl_generator.rs:498 "KryvexObf_"`（常量元表的 fallback 前缀）
- 产物里 2 处 `"Kryx script"`

**全部是装饰性的**：删掉、改掉，产物照常运行。

### 改法（结合 B 方案）

B 方案的核心是「明文 44 字节全为可打印 ASCII」这个结构不变量：

```lua
if RhEaqdzfuWPC<32 or RhEaqdzfuWPC>126 then bDVBeCubEwp=false break end
```

把水印嵌进这 44 字节明文里：

1. 在明文尾部追加 8 字节水印序列（例：`KRYX` 的某种派生，全在 0x20..0x7E 内）
2. 求解器不变（还是靠可打印性筛选）
3. 解密后**额外校验**这 8 字节是否等于预期值

```lua
-- 解密后
local mark = buffer.readstring(buf, 44, 8)
if mark ~= <期望值> then return nil end
```

**删掉/修改水印 → 明文不再匹配 → 求解器仍可能找到参数（如果水印字节也在可打印范围），但最终校验失败 → 返回 nil。**

### 收益 / 代价

- 收益：水印从「贴上去的装饰字符串」变成「求解流程的一环」，产物里搜不到这四个字
- 代价：明文长度 44 → 52，求解空间不变（首字符候选筛选与长度无关）
- 改动量：小（`loader.rs` 里明文构造 + 一处校验）

### 注意

**不要用全角字符**。B 方案的明文校验是 `0x20..0x7E`，全角字符（UTF-8 多字节）会导致明文不连续。用 ASCII 可打印字符。

---

## 4. 【P1】幽灵 opcode（诱饵分派分支）

### IB1 做法

`Generator.cs` 里 48 条诱饵模板：

```csharp
int targetTotalVirtuals = Math.Max(virtuals.Count + 24, 195);
while (virtuals.Count < targetTotalVirtuals)
    virtuals.Add(new OpDecoyVirtual(decoyTemplates[RandomNumberGenerator.GetInt32(...)]));
```

模板全是**看着像真 opcode 的合法 Lua**：

```lua
"Stk[Inst[OP_A]]=Stk[Inst[OP_B]]+Const[Inst[OP_C]];"                  // 像 ADD
"if Stk[Inst[OP_A]] then InstrPoint=InstrPoint+1;else InstrPoint=Inst[OP_B];end;"  // 像 TESTSET
"local UV=Upvalues[Inst[OP_B]+UvBase];Stk[Inst[OP_A]]=UV[1][UV[2]];"  // 像 GETUPVAL
"Stk[Inst[OP_A]]=BitXOR(Stk[Inst[OP_B]],Const[Inst[OP_C]]);"          // 像 BXOR
```

这些分支的 `VIndex` **不出现在任何 `Col_Enum` 里**，永远不会被执行，但占据分派树。

### KRYX 现状

`impl_generator.rs:80-117` 有 `decoy_entries`：

```rust
// Phase 3-2：假槽（decoy）——与真实条目形态完全一致的启动注册代码（垃圾名字、
let decoy_count = (real_n.max(2) + 2 + rng.range(0, 3)).max(4).min(16);
```

但这是**启动期的假槽注册**（往表里写垃圾条目），**不进入 `handlers_list`**，所以不占分派树。

### 改法

在 `generate_handlers` 返回之前，追加 N 个假 handler：

1. 从 `handlers_list` 里**随机挑真实 handler 的代码体**（保证形态完全一致，不会因为「写得太假」被识破）
2. 给它们分配新的随机 opcode 值（与现有不冲突）
3. 追加进 `handlers_list`
4. `build_opcode_tree` 会自然把它们编进树里

**关键**：假 handler 必须是**真实 handler 的复制**，不能手写。手写的假 handler 一旦与真 handler 风格不符（变量命名、语句顺序、空格），就成了识别特征。

### 收益 / 代价

- 收益：分派树分支数从 ~144 涨到 ~200，静态分析无法区分真假
- 代价：产物体积 +15~25 KB（每个 handler 约 1~2 KB）
- 改动量：小（`generate_handlers` 末尾十来行）

---

## 5. 【P1】列语义位置随机（Perm）

### IB1 做法

```csharp
var opIndices = Enumerable.Range(1, 8).ToList();
opIndices.Shuffle();
_context.PermMapping = new[] { opEnum, opA, opB, opC, opBx, opE, opF, opData };
```

8 个列在序列化时的**物理顺序**每次不同。产物里出现 `Perm={4,5,6,2,3,7,8,1}` 这种表。

### KRYX 现状

`impl_generator.rs:311-326` 里映射是**固定**的：

```
[1] → opcodes     （Enum 永远是第 1 列）
[2] → a_arr       （A 永远是第 2 列）
[3] → b_arr
[4] → c_arr
```

### 改法

1. 生成一个 4 元素随机排列 `perm = [p_op, p_a, p_b, p_c]`
2. 序列化时按 `perm` 顺序写列
3. `InstantiateChunk` 里按 `perm` 解开：`Col_Enum, Col_A, Col_B, Col_C = openUnpacked(perm)`
4. `perm` 作为 `Perm` 表注入产物

**这与 §2 的常量基址是同一类改动**（运行期解引用代替静态下标），可以一起做。

### 收益 / 代价

- 收益：即使拿到列数据，也无法说「第 1 列是 opcode」
- 代价：无（只是顺序变了）
- 改动量：中（`Serializer` 侧 4 处写列 + `InstantiateChunk` 侧 1 处解包）

---

## 6. 【P1】闭包令牌闸门

### IB1 做法

`VMTemplate.cs:sealFields`：

```lua
local function sealFields(options)
    local p = options[1];
    local seed = options[2] or p[1];
    local salt = options[3];
    local base = options[4];
    local tokenLeft = seedMix(seed, salt, p[2], p[3], p[4], p[5]);
    local tokenRight = (base + salt + seed) % MOD32;
    local token = BitXOR(tokenLeft, tokenRight) % MOD32;

    local handle = {};
    local function unpackFields(caller, presentedToken)
        if caller == handle and unpacked then
            return Unpack(cached, 1, 18);
        end
        if caller ~= handle or presentedToken ~= token then
            return options[7]();          -- 失败回调
        end
        cached = TablePack(options[8]());
        unpacked = true;
        setPath(handle, options[6], nil);  -- 用完即毁掉 token 路径
        return Unpack(cached, 1, 18);
    end

    setPath(handle, { 34, 122 }, salt);
    setPath(handle, options[5], unpackFields);
    setPath(handle, options[6], token);
    return handle;
end
```

四个要点：

1. `caller == handle` 比的是**引用相等**，伪造不了
2. `presentedToken ~= token` 双重校验，缺一不可
3. 解封成功后 `setPath(handle, options[6], nil)` **删掉 token 路径** → 不能重复解封
4. 失败走 `options[7]()` 回调，不是报错

### KRYX 现状

原型字段全是公开表字段：

```lua
local UpvalsCount, Params, VarargFlag, StackSize, Const, InstCount,
      Col_Enum, Col_A, Col_B, Col_C, ... = chunk.<字段名1>, chunk.<字段名2>, ...
```

（字段名在 `dba77a9` 已随机化，但**仍是直接字段访问**）

`chunk.<kf_consts>` / `chunk.<kf_protos>` 任何地方都能读。拿到 chunk 表就能 dump 全部常量。

### 改法

```lua
local function sealFields(chunk, salt, seed)
    local token = mix(seed, salt) % 4294967296
    local cache
    local handle = {}
    local function open(caller, presented)
        if caller ~= handle or presented ~= token then return nil end
        if not cache then
            cache = { chunk.f1, chunk.f2, ..., chunk.f15 }   -- 15 个字段
            handle.token_path = nil                          -- 用完即毁
        end
        return cache
    end
    handle.open = open
    handle.token_path = token
    return handle
end
```

`InstantiateChunk` 里改成走 `open(handle, handle.token_path)`，其它地方拿不到 `chunk` 本体。

### 收益 / 代价

- 收益：即使 dump 出 chunk 表，也读不到 consts/protos，必须走一次带令牌的解封
- 代价：一次性开销（每 chunk 解封一次），可忽略
- 改动量：中（改 `InstantiateChunk` 签名 + 所有字段访问点）

### 这一条是收益最高的

现在 `chunk.consts` 是公开字段，任何静态/dump 手段都能直接读出全部常量。这是 KRYX 相比 IB1 最明显的弱点。

---

## 7. 【P2】多态 opcode

### IB1 做法

约 50% 的指令被多态化（`RandomNumberGenerator.GetInt32(0, 2) != 0` → skip）：

```csharp
var sb = new StringBuilder();
sb.Append($"Col_A[_pc]=Col_A[_pc]{(IsASubtract?"-":"+")}{OffsetA};");
sb.Append($"Col_B[_pc]=Col_B[_pc]{(IsBSubtract?"-":"+")}{OffsetB};");
sb.Append($"Col_C[_pc]=Col_C[_pc]{(IsCSubtract?"-":"+")}{OffsetC};");
sb.Append("Col_Enum[_pc]=POLY_REPLACE_ENUM;InstrPoint=InstrPoint-1;");
```

**机制**：

1. 克隆一份原 opcode 类，给它独立 `VIndex`
2. 当前指令把 A/B/C 列**原地改写**（±10~400），把 `Col_Enum[_pc]` 换成克隆体的 VIndex
3. `InstrPoint -= 1` → 下一轮重新执行**同一条指令**
4. 这次走克隆体，执行完把偏移减回去（`Mutate`）

所以**同一条指令要执行两遍**，第一遍纯粹是为了改写自己的操作数。

### KRYX 现状

无。每条指令执行一次。

### 改法

```
对每条指令（按概率 p 抽样）：
  1. 生成克隆 handler，操作数读取时加 offset
  2. 原位置替换为「改写指令」：
     Col_A[pc] = Col_A[pc] + offA
     Col_Enum[pc] = <克隆体 opcode>
     L = L - 1
  3. 克隆体执行完把 Col_A[pc] 减回来
```

### 收益 / 代价

- 收益：
  - 静态看，同一 PC 执行两次，两次操作数不同 → 追踪器崩溃
  - `Col_A[_pc]` 变成**可写**，寄存器列不再是只读数据
  - opcode 空间自然膨胀（每条多态指令占 2 个编号）
- 代价：
  - **性能约降 40%**（全量启用时）
  - 体积增大
- 改动量：**大**（需要先有列式存储——已有 ✓；还要改 `Serializer`、全部 handler）

### 建议

**不要全量启用。** 按 `p = 1/8` 抽样，性能代价降到约 5%，收益保留大部分。

只在**非热路径**指令上启用（比如不在 `for` 循环体里的指令）。

---

## 8. 【P2】opcode 编号与洗牌下标解耦

### IB1 做法

```csharp
virtuals.Shuffle();
for (int i = 0; i < virtuals.Count; i++)
    virtuals[i].VIndex = i;      // VIndex 是洗牌后的位置
```

`VIndex` **不是 opcode 枚举值**，是洗牌后的数组下标。`Opcode.Add` 和 `Col_Enum` 里的数字**毫无关系**。

### KRYX 现状

`Context.rs:24-29`：

```rust
for i in 0..90 { opcode_map[i] = i as u8; }
(&mut opcode_map[..]).shuffle(&mut rng);
```

`opcode_map[真实编号] = 洗牌后编号`。**真实编号是数组下标**——只要知道 `opcode_map` 的排列，就能反推全部映射。

更糟的是 `impl_generator.rs:23-24`：

```rust
let mut inverse_opcode_map = [0u8; 90];
for i in 0..90 { inverse_opcode_map[self.ctx.opcode_map[i] as usize] = i as u8; }
```

这个反查表的存在本身就是弱点。

### 改法

把 `opcode_map` 从「数组」改成「显式映射表」，且**产物里不出现任何按真实编号排序的痕迹**：

```rust
// 改前：opcode_map[真实编号] = 假编号
// 改后：用 (真实编号, 假编号) 对列表，顺序随机
let opcode_map: Vec<(u8, u32)> = shuffled_pairs();
```

`rewrite_chunk` 用 `HashMap` 查，不再依赖下标位置。

### 收益 / 代价

- 收益：切断「编号顺序 = 数组下标」的静态假设
- 代价：无
- 改动量：中（改 `Context.rs` + 3 处使用点）

---

## 9. 【P3】元表代理取指

### IB1 做法

```lua
local function _getInstr(pc)
    return Setmetatable({}, {
        __index = function(_, k) local c = Code[k]; return c and c[pc]; end,
        __newindex = function(_, k, v) local c = Code[k]; if c then c[pc] = v; end; end
    });
end

local function _instrTableProxy()
    return Setmetatable({}, {
        __index = function(_, pc) return _getInstr(pc); end
    });
end
```

每次访问 `Inst[OP_A]` 都**现场合成**，指令对象从头到尾不存在于内存。

### KRYX 现状

列直接存在局部变量里（`X`/`e`/`u`/`y`），每次取值是数组索引，指令对象也确实不存在——但**列数组本身**是实在的局部变量，可被 dump。

### 改法

把列也放进 `buffer`（KRYX 已有 buffer 通道）：

```lua
local Col_Enum = function(pc) return buffer.readu8(enum_buf, pc) end
```

配 `setmetatable` 的 `__index` 做惰性读取。

### 收益 / 代价

- 收益：内存里永远没有「列数组」对象
- 代价：每次取指变成函数调用 + `buffer.readu8`，**性能显著下降**
- 改动量：中

### 建议

收益不如其他条，**优先级最低**。如果做，只对 `Col_Data`（数据列）做，不对 `Col_Enum`/`Col_A` 做（这三个是热路径）。

---

## 10. 【P3】时变偏移（rotationOffset）

### IB1 做法

```lua
local function rotationOffset(vm, value)
    local offset = vm[8][value];
    if offset == nil then
        vm[9][value] = true;
        offset = vm[8][next(vm[9], value)] or 2;
        vm[9][value] = nil;          -- 用完立刻清
    end
    vm[7] = vm[6][vm[7]];            -- 每次调用都旋转
    return (offset - 2 + vm[7] - 2) % 5 + 2;
end
```

`vm[7]` 每次调用被 `vm[6][vm[7]]` 推进一格（循环置换表 `Perm`）。**upvalue 起始偏移是时变的**。

### KRYX 现状

无。upvalue 偏移是静态计算的（`parentUvBase`）。

### 改法

在 `Closure` opcode 里加一层旋转：

```lua
uv_base = (uv_base + perm[uv_counter % #perm]) % max
uv_counter = uv_counter + 1
```

### 收益 / 代价

- 收益：同一段代码连续调用两次，偏移可能不同 → 追踪器无法通过重复执行验证行为
- 代价：每次闭包创建多一次表查
- 改动量：小

### 建议

收益偏低，且**可能影响确定性**（如果代码依赖 upvalue 顺序）。做之前要跑全量回归。

---

## 11. 不建议采用的两条

### 11.1 静默 OOM 炸弹

IB1 的失败路径：

```lua
if verifiedPayload == nil or verifiedPayload == '' then
    local bomb = { { 1 } };
    for _ = 1, 37 do
        for _ = 1, 9000000000 do
            bomb[#bomb + 1] = { bomb, bomb };
        end
    end
end
```

37 × 90 亿次，每次分配引用自身的大表。**不报错、不崩，只会被 OOM killer 杀掉（exit 137）**。

**为什么不建议**：

1. KRYX 的定位是**离线单文件产物**。如果用户集成到移动端/嵌入式，OOM 会拖垮整个宿主进程，而不是只杀掉混淆代码。
2. 没有任何诊断信息，用户遇到「程序莫名退出」无法定位。
3. 调试期极难排查（我第一次分析 IB1 产物时，就因为没有预期到 OOM，浪费了一轮）。

**替代方案**：校验失败时**静默返回空函数**：

```lua
if not valid then return function() end end
```

效果类似（产物不工作），但不会拖垮宿主。

### 11.2 栈持久化 + 防重入死锁

IB1 的 `SecurityPipeline.EnableSecurity` 里：

```lua
local PersistentStack = PersistentStacks[PROTOTYPE_ID]
if PersistentStack then
    stack = PersistentStack;
    while true do end      -- ← 第二次实例化永久挂死
end
```

`while true do end` 是**真空转**，不是 `while true do ... end` 带退出条件。

**为什么不建议**：

这是个**真实 bug**，不是设计意图。作者本意可能是「防止原型被重复实例化」，但如果 Roblox 里某个协程复用了栈，就永久挂死——且没有任何输出，用户只会看到游戏卡死。

**可借鉴的部分**：栈持久化本身（减少分配、栈里残留上次数据）。但不带那个死循环。

---

## 12. 优先级与实施建议

### 按收益 / 改动量排序

| 优先级 | 条目 | 收益 | 改动量 | 风险 |
|---|---|---|---|---|
| **P0** | §2 常量池动态基址 | 中 | **极小** | 无 |
| **P0** | §3 功能性水印 | 高 | 小 | 低 |
| **P1** | §4 幽灵 opcode | 高 | 小 | 低（体积 +20 KB） |
| **P1** | §6 闭包令牌闸门 | **最高** | 中 | 中 |
| **P1** | §5 列位置随机 | 中 | 中 | 低 |
| **P2** | §8 多态 opcode | 高 | 大 | **高**（性能 -40%） |
| **P2** | §9 编号解耦 | 中 | 中 | 低 |
| **P3** | §10 元表代理 | 中 | 中 | 中（性能） |
| **P3** | §11 时变偏移 | 低 | 小 | **中**（可能破坏确定性） |
| ❌ | §12.1 OOM 炸弹 | — | — | 副作用太大 |
| ❌ | §12.2 防重入死锁 | — | — | 真实 bug |

### 建议的三轮

**第一轮（低风险、高收益）**

- §2 常量池动态基址（改一处格式化字符串）
- §3 功能性水印（`KRYX` 作为第 10 个词进入明文带）
- §4 幽灵 opcode（追加假 handler）

预计改动：`Opcodes/mod.rs`、`loader.rs`、`Opcodes/builtins.rs` 三个文件。可在一轮内完成并全量回归。

**第二轮（中风险）**

- §6 闭包令牌闸门（收益最高，但要改所有字段访问点）
- §5 列位置随机（与 §6 一起改 `Serializer`，耦合度高）

必须单独一轮，改完跑 `test-obfuscation.sh --rounds 5` + MB 模式。

**第三轮（高风险，需评估）**

- §8 多态 opcode（只做 1/8 抽样）
- §9 编号解耦

§8 会触碰全部 6 个 handler 生成器，建议先做一个 opcode 的 PoC 验证可行，再铺开。

---

## 13. 与现有规则的关系

`AI必读/修改项目规则.md`：

> 1. 不要擅自修改已有的混淆步骤或者格式，如果必须要修改先询问用户是否同意
> 2. 不要在用户提出的需求上自己添加多余步骤或新代码

**本文档只是方案，不动任何代码。** 每条改动前要先确认：

- 是否触碰已有的混淆步骤（§8、§9 会）
- 是否改变产物格式（§5、§6 会）
- 是否需要新增产物字段（§5 的 `Perm` 表）

按规则第 3、4、5 条，任何一条落地后都要：

1. 编译通过
2. 全量混淆测试无报错
3. 上传产物 + 项目文件
4. 告诉用户具体代码变化

---

## 14. 附：IB1 的关键源码位置

便于后续查阅（解包在 `/tmp/ibsrc/src/`）：

| 模块 | 文件 | 关键函数 |
|---|---|---|
| VM 模板 | `Obfuscation/VM/VMTemplate.cs` | `HeaderTemplate` / `CoreDispatcherTemplate` / `ExecutionTailTemplate` |
| VM 生成 | `Obfuscation/VM/Generator.cs` | `GenerateVM` / `BuildDispatchTree` / `OpDecoyVirtual` / `decoyTemplates` |
| 安全 | `Obfuscation/VM/SecurityPipeline.cs` | `EnableSecurity` / `ProtectRegion` / `ObfuscateControlFlow` |
| 容器 | `Obfuscation/VM/IBPContainer.cs` | `Pack` / `ApplyRollingCipher` / `EncryptConstantString` |
| 序列化 | `Bytecode/Bytecode/Serializer.cs` | `SerializeLChunk` / `EncodePreparedChunk` / `WriteColumn` |
| 常量加密 | `Obfuscation/Encryption/ConstantEncryption.cs` | `Decryptor.Encrypt` / `EncryptByteListStructured` |
| 压缩 | `Obfuscation/VM/Compression.cs` | `Compress`（LZ 变体） |
| 动态 opcode | `Obfuscation/Dynamic/DynamicOpcodeStructureGenerator.cs` | `GenerateDynamicOpcodeStructure` |
| 多态 | `Obfuscation/Opcodes/OpPolymorphic.cs` | `ObfuscatedOverride` 拼装逻辑在 `Generator.cs` |
| 变异 | `Obfuscation/Opcodes/OpMutated.cs` | `RegisterReplacements` |
| opcode 定义 | `Obfuscation/Opcodes/*.cs` | 130 个文件，199 个 opcode 类 |
