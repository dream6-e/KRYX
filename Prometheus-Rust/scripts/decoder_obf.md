# 解码器本体混淆（产物层实验）

> 工具：`Prometheus-Rust/scripts/decoder_obf.py`
> 范围：**只改产物**，`vm/*`、`emit.rs`、模板一律不动（以免影响 `verify.sh` 与既有字节）。

## 1. 为什么要做这一层

`ENVIRONMENT.md` §13 的加密只保护**数据**：指令被切成 24 bit lane、按分片混进制打包，
密钥由产物自身（指令数、字符串长度、`root[2]` 噪声）经 LCG 派生，所以产物里找不到任何密钥字面量。
但天花板写在 §13.8：**解码器本体是明文 Lua**，逆向者可以照着它逐行复算，
配合已知明文（分组描述 `meta`、行号表）反推分片边界。

第 39 轮把算法做到了「改一个字节就解不出来」；
本轮验证的是另一条线：**把解码器本身写成看不懂的东西**，让静态阅读/正则匹配失效。

## 2. 做法（六类变换，语义零改动）

`decoder_obf.py` 先用 `leakD-rs --preset Vmify` 生成明文产物，
然后用正则抽出 `__ALPHA__ / meta / code / children / iline / 槽位表 / 重建入口名`，
把 `local <字母表>="…"` 到 `return((function(` 之间的**整段解码器**换成手写的脏版本：

| # | 变换 | 例子 |
|---|------|------|
| 1 | 字母表改成十进制转义 | `"Tl/Pk…"` → `"\84\108\47\80…"`，看不出是 base64 表 |
| 2 | 所有过程改成匿名/复用垃圾名 | `mix32/derive/measure/unseal/rebuild` → `g/y/m/L/F` |
| 3 | 控制流变形 | 逐指令循环 → `while true do if st==1 … elseif st==2 …` 状态机；字节表构建 → `while d<0X41` + `(function()…end)()` |
| 4 | 常量全十六进制 + 死分支 | `16777216` → `0X1000000`；插入 `if x==x then`、`if #s<0 then`、`z=(z+B*0)%7` |
| 5 | 遍历改栈式迭代 | 递归 `measure` → `while i<=#s do … s[#s+1]=r[n]` |
| 6 | **所有遍历改成 `while`（解码段零 `for`）** | `for P=1,L,1 do … end` → `do local P=1;while P<=L do …;P=P+1 end end`，`do … end` 用来复刻 `for` 的独立作用域 |

保留不动的部分（这些是强度来源，不能变）：

* 每指令 7 字段的混合进制 + 每 lane 24 bit 分位；
* 末 lane 只保留 `rest_bits` 位（`digits=ceil(rest_bits/6)`）；
* 状态链 `t=(a*A+b*B+pc*C+l*E) mod 2^32` → `(t mod 2^26)²` → `a,b` 递推；
* 掩码 `e=(lane+mask) mod 2^bits`，以及 `meta` 8 项布局；
* 运行期（`return((function(…)` 之后）一字不改。

## 3. 正确性验证

`--verify` 会做两件事：

1. **双解释器执行**：`lua5.1` 与 `luau` 分别跑明文产物与改写产物，stdout 必须逐字节相同；
2. **解码结果逐条比对**：在 `return((function(` 前插入 dump 钩子，
   导出每个原型的指令表（键排序后打印，表地址归一化），两份 dump 必须完全一致。

实测（`--seed 42 --preset Vmify`）：

```
examples/medium/input.lua        16 条记录   lua5.1 identical / luau identical / streams identical
/tmp/bc/big_input.lua (12.6 KB)  4354 条记录 lua5.1 identical / luau identical / streams identical
```

也就是说改写版解出来的指令流和原版**逐字段相同**，不是「碰巧能跑」。

## 4. 体积与耗时

| 产物 | 原解码段 | 改后解码段 | 整份体积 | 启动（整份执行，min/21 次） |
|------|---------|-----------|---------|------------------------|
| Medium 小样例 20,033 B | 1,976 B | 2,852 B | 20,909 B (+876, +4.4%) | 0.07 → 0.09 ms |
| 12.6 KB 大样例 124,320 B | 1,974 B | 2,852 B | 125,198 B (+878, +0.7%) | 18.40 → 19.48 ms |

解码段本身涨了 44.3%，整份产物涨 0.7%（大样例）；
耗时 +1.08 ms（+5.9%），全部来自 `while` + 手写计数器比 Lua 数值 `for` 慢，
不是算法变复杂 —— 指令数、位数、状态链一模一样。

## 5. 静态特征对比

对明文产物 grep 这些「一眼认出来」的量：

```
2654435761  1664525  1013904223  16777216  4294967296  7919  104729
```

明文版命中 7/7（`4294967296` 出现 9 次），改写版 **0/7**：
常量全变十六进制（`0X9E3779B1 / 0X19660D / 0X3C6EF35F / 0X1000000 / 0X100000000 / 0X1EEF / 0X19919`），
`mix32` 这种能直接搜到作者的函数体也不再有形状。

## 6. 局限

* **只支持 Vmify 类预设**。`Medium` 及以上会跑 `EncryptStrings`/`Cff`，
  字母表被搬进常量数组（`c[j(I(-0xEFF9),0x19DB7738BBD9)]`），
  解码器开头不再是字符串字面量 —— 脚本会直接报错退出，不会生成错的东西。
* 这是**外观层**：解出来的指令表仍是明文表，动态 dump 一样能看到；
  静态阅读难度上升，但算力不变（单步 2^40、整链 2^64 的下界没变）。
* 保持「定长密文 + 固定 lane 宽度」的形态，长度侧信道依旧在。

## 7. 用法

```bash
source Prometheus-Rust/scripts/env.sh
python3 Prometheus-Rust/scripts/decoder_obf.py examples/medium/input.lua \
        --out /tmp/ob.lua --verify
# 可选：--preset Vmify --seed 42
```

下一步（本轮**不做**）：把这套写法固化进 `vm/data.rs` 的 Lua 模板，
让混淆器直接输出脏解码器；届时 `verify.sh` 需要同步更新 golden 体积。
