# 性能 + 抗静态化简的派发方案（实测）

**没改混淆器**：三个同构原型都在 `/tmp/adv_*.lua`，由 `.scratch/sm/adv_dispatch.py` 生成，
`lua5.1` / `luau` 实跑，静态侧用 `.scratch/sm/attack.py` 攻击。

## 1. 三个待比较的形态（128 状态 / 2,000,000 步）

| 方案 | 派发比较 | 叶子里的后继 | 图在产物里长什么样 |
|---|---|---|---|
| `literal` 当前产物 | `S <= <5位随机数>`（字面量阈值） | `return <状态字面量>` | 状态表 + 后继全在源码里 |
| `table` 朴素隐藏 | 同上 | `return J[i]`，`J` **字面量表** | 平移一层，表读出来就能还原 |
| **`hidden` 本方案** | `S <= <小整数>`（rank，无表读） | `return J[i]`，`J` **加载期合成** | 源码里只有 20 行初始化，**图不存在** |

`hidden` 的初始化（Fisher–Yates + Park–Miller LCG，种子是算术表达式）：

```lua
local J, T = {}, {};
do
  local x = 20251217;
  for i = 0, 127 do T[i] = i; end;
  for i = 127, 1, -1 do
    x = (x * 48271) % 2147483647;      -- 精确整数，不丢精度
    local j = x % (i + 1);
    T[i], T[j] = T[j], T[i];
  end;
  for k = 0, 127 do J[T[k] + 1] = T[(k + 1) % 128] + 1; end;   -- rank -> 下一 rank
end;
```

## 2. 性能（best-of-5，ns/步，2e6 步）

| | lua5.1 | luau |
|---|---|---|
| `literal`（当前） | **96.8 – 99.6** | **60.3 – 61.6** |
| `table` | 96.3 – 99.4 | 61.5 – 62.7 |
| **`hidden`** | **95.9 – 102.1** | **62.1 – 64.7** |

三者 checksum 完全一致（`134687`），即语义相同。**本方案的运行时开销 ≈ 0–3%**
（热路径只多一次 `J[i]` 数组读取；阈值仍然是小整数常量，没有像“阈值也改成查表”那样每层比较加一次读——
那个变体实测要 +80%，已淘汰）。

## 3. 抗静态化简（`attack.py`：只做语法解析，不执行任何代码）

```
adv_literal.lua: leaves=128 successors_readable=128 (100%)
adv_table.lua  : leaves=128 successors_readable=128 (100%)   <- 一行表读就还原
adv_hidden.lua : leaves=128 successors_readable=0   (  0%)   <- 图不在产物里
```

也就是说：

* `literal` / `table`：正则级脚本就能把后继读出来（本仓库的 `extract.py` 12/24 台整链还原即是此路）；
* `hidden`：源码里**没有任何状态号、没有后继表**，`J` 是空表，映射只存在于初始化执行完之后。
  想拿回顺序，攻击者必须**写解释器把 20 行 init 跑掉**——攻击从"读表"升级为"执行"，
  这就是"防静态直接化简"的实际含义（对确定性的解释器不可能做到绝对不可还原）。

## 4. 与其它候选的取舍

| 方案 | 开销 | 抗化简 | 说明 |
|---|---|---|---|
| 阈值表也改成查表 | +80%（lua5.1 实测 180 ns/步） | 中 | 每层比较多一次数组读，淘汰 |
| 直接把状态号随机化 | ~0 | 弱 | 编号变了，字面后继仍在 |
| P 表（派发坐标置换） | ~0 | 弱 | 表就在产物里 |
| **rank + 加载期合成** | **0–3%** | **强（需执行）** | 本方案 |

再加一层几乎免费的强化：把 init 的种子换成本仓库已有的字符串解密结果（`EncryptStrings` 的产物），
静态侧就必须先解字符串才能开始还原。

## 5. 复现

```bash
source Prometheus-Rust/scripts/env.sh
python3 .scratch/sm/adv_dispatch.py          # -> /tmp/adv_{literal,table,hidden}.lua
for k in literal table hidden; do lua5.1 /tmp/adv_$k.lua; luau /tmp/adv_$k.lua; done
python3 .scratch/sm/attack.py /tmp/adv_literal.lua /tmp/adv_table.lua /tmp/adv_hidden.lua
```
