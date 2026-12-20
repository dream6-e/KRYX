# 顺序编号派发（`if state == 1 / 2 / 3 …`）的实测与修复方案

本轮**没有改 `Prometheus-Rust/src/**`**：只在环境里测量 + 用一个独立的原型脚本
（`.scratch/sm/fix_vm.py`）验证了修法，`lua5.1` 实跑对比。

## 1. 你说的形态在哪、有多少（实测）

| 产物 | 形态 | 实测 |
|---|---|---|
| `Prometheus-Rust/out/script.strong.luau` | `if DG==<expr> then … DG==<expr> …` | 42 个 `DG==` 常量解码后**正好是 1,2,3,…,42，按书写顺序** |
| `--preset Cff`（`/tmp/eq.Cff.lua`） | `if w == 1 … w == 64` | 64 个叶子，id 严格 `1..64`，`contiguous=True ascending=True` |
| `--preset Medium/Strong` | `if opcode == k` 二分树（同上 65 叶子） | 同样是升序连续 |
| 同上前提 | 取指 | `local Q = x; x = x + 1;` —— **1 处线性 PC**，指令数组顺序取 |

来源：`Prometheus-Rust/src/prom-core/src/vm/runtime_dispatch.rs:198 emit_tree`，
叶子是 `if opcode == {id}`，`entries` 按 id 排序后二分 ⇒ **从上到下读就是 opcode 表的自然顺序**；
`DG==1..42` 那台同样按编号顺序书写。

判定工具：`.scratch/sm/leak_check.py`（纯静态扫描，不执行产物）。

```bash
python3 .scratch/sm/leak_check.py /tmp/eq.Cff.lua Prometheus-Rust/out/script.strong.luau
#  A eq-dispatch w: 64 leaves, ids [1,2,3,...] contiguous=True ascending=True
```

## 2. 修法：派发坐标过一张置换表（已原型验证）

不要改 opcode 的字节编码，也不动体积结构，只在**派发处**换坐标：

```lua
local P = { <1..n 的随机置换> };
local K = P[opcode];          -- 一次查表
if K <= P[17] then            -- 树按 P 的像排序建立
  if K == P[1] then <op1> end
  else ...
end
```

* 树的**结构**由 `P` 的像决定，叶子测试写成 `K == P[id]`；
* 结果完全等价（每个 id 仍然只匹配自己的叶子）；
* 成本：一张 n 项常量表 + 每条指令一次查表，**不改字节码、不改编码宽度**。

原型（`fix_vm.py`，与 `emit_tree` 同样的二分算法，n = 64）：

```
before: exit=0  4,5,6,7,…            A eq-dispatch opcode: 64 leaves contiguous=True ascending=True
after : exit=0  4,5,6,7,…            （无升序字面量链）
identical results: True
```

即：**语义零变化，升序可读性消失**。同一个手法用在 `DG==1..42` 那台机器上（42 个状态过置换表）同理。

只做这一步还不够——PC 仍是 `x = x + 1`、指令数组仍是源码顺序，顺着取指照样读出程序顺序。
所以配套两条：

1. 取指不要线性递增：`x = NEXT[x]`（next-pc 表），或把指令数组整体打乱 + 显式后继表；
2. 分支回填的目标也走同一张置换表，避免"目标 id 小 ⇒ 在后面"这种统计泄漏。

## 3. 和上一轮那个"显式后继"的关系

* 本节修的是**编号顺序可读**（`state=1,2,3…`）：便宜、立即见效，但只是让"读数"失效；
* `flatten_method` 的安全问题不在编号（状态本来就是随机 5 位），而在"**每个 case 只有一个后继、
  后继写成字面量**"——那条要靠 P1（按基本块切 + 后继过表 + 保留分支）解决。

## 4. 验收指标（给改代码的人用）

1. `leak_check.py`：目标产物里不再出现 `contiguous=True ascending=True` 的派发链；
2. `fix_vm.py` 式等价性：n 个状态逐一跑，前后输出 `identical results: True`；
3. `verify.sh` 48/48 + Packed/Strong/Weak 各 8/8；`examples/medium/*` 体积/哈希回归；
4. `.scratch/sm/extract.py`：`fully linear` 应从 12/24 下降（编号修法不影响它；它测的是后继字面量）。
