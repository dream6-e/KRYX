# Luraph v15.2 样本（payload 已删）分片结构笔记

- 输入：本分支 `Luraph15.2.lua`，101,328 B。第 1 行是注释，第 3 行是 101,251 字符的单行 Luau 代码（payload 已被你删掉）。
- 切分：第 3 行按**长度约 5,062 字符**切成 20 份，切点落在 `end,` 这种语法边界上（所以有几份偏大/偏小）。
- 落地：`docs/luraph-split/part01.lua … part20.lua`（拼起来 == 原第 3 行，逐字节一致）。

全局只有一个表达式：

```lua
return setmetatable({
    [87] = function(j,o,w,E,Z,h,h,Y,U,e,f,O,T,T,n,s,s,s) … end,  -- 主 VM 工厂
    [54]/[79]/[85]/[88]/[89]/[98]/[100]/[115]/[29] = function(…) … end, -- 闭包工厂
    [1]…[127] = buffer./bit32./table./string./coroutine. 的成员,
    pv = {}, Hv = {}, uv = buffer.create(16), Tv = <payload>, vv = {…},
    yv = function(j, ...) … end,   -- 反序列化总调度
    kv = …, wv = …,                -- 另外两个调度器
    …约 120 个单字母函数…
}, {}):yv()(...)
```

---

## 一、20 份的分布（自动统计）

| 份 | 字节 | `function(` | `elseif` | `j:` 调用 | `j[N]` 调用 | 本段主要定义 |
|---|---|---|---|---|---|---|
| 01 | 5,062 | 3 | 5 | 0 | 0 | `[87]` 头部：三层闭包 + API 别名 + 首个 `Y==217` 变体 |
| 02 | 5,063 | 0 | 4 | 0 | 0 | `[87]` 内：`Y==70` 变体、块解密、SMC |
| 03 | 5,062 | 0 | 0 | 0 | 0 | `[87]` 内：10 个 opcode 变体（81/56/53/62/59/1/4/6/11/14） |
| 04 | 5,063 | 0 | 3 | 0 | 0 | `[87]` 内：算术/比较/位运算指令（35/27/30/22/7/…） |
| 05 | 5,062 | 0 | 7 | 0 | 0 | `[87]` 内：调用族、`select`、变参（54/45/65/84/87/…） |
| 06 | 5,063 | 0 | 2 | 0 | 0 | `[87]` 内：上值/循环指令（103/128/125/122/…） |
| 07 | 8,028 | 0 | 4 | 0 | 0 | `[87]` 收尾（153/150/144/133/142/139），`}` 结束主表 |
| 08 | 3,009 | 5 | 17 | 2 | 23 | `[54]` 闭包工厂（反序列化分片状态机）+ `b3`/`s3` |
| 09 | 3,979 | 12 | 13 | 0 | 29 | 12 个状态分片：`p y3 j3 Mv _3 rv Y d bv Yv ov z3` |
| 10 | 5,406 | 16 | 21 | 12 | 32 | 16 个分片：含 `__index` 元方法、`iv`（720 B / 5 elseif） |
| 11 | 4,855 | 16 | 17 | 0 | 20 | 14 个分片 + 闭包工厂 `[79]` |
| 12 | 5,173 | 9 | 28 | 43 | 21 | **二级调度器 `kv`**（2,471 B / 20 elseif / 43 次 `j:`） |
| 13 | 4,849 | 19 | 15 | 14 | 26 | **总入口 `yv`** + 闭包工厂 `[115]` `[100]` `[48]` |
| 14 | 3,635 | 13 | 12 | 0 | 24 | 分片 `h3 J3 Wv S3 F a3 P3 t3 u3` + `[85]` + 一行 helper `j` |
| 15 | 6,916 | 10 | 14 | 0 | 20 | **次级 VM `[88]`**（`pcall` 包裹 + `M==29` / `M==156` 两套） |
| 16 | 4,913 | 12 | 20 | 0 | 55 | 分片 + `[29]` 闭包工厂（洗牌 / LCG 状态机） |
| 17 | 4,957 | 14 | 17 | 1 | 35 | 分片 + `_v`（错误包装器）+ `Qv`（密钥表构造） |
| 18 | 4,985 | 19 | 15 | 0 | 32 | 17 个分片 + `[89]` 闭包工厂 + `Ev`/`o` 初始化 stub |
| 19 | 6,232 | 9 | 40 | 61 | 14 | **三级调度器 `wv`**（3,462 B / 31 elseif / 61 次 `j:`） |
| 20 | 3,939 | 14 | 13 | 0 | 21 | 分片 + `[98]` 闭包工厂（纯 LCG 链） |

---

## 二、逐份读了之后的结构特点

### part01 — 三层闭包 + API 别名 + 第一棵二分派发树

```lua
return setmetatable({[87]=function(j,o,w,E,Z,h,h,Y,U,e,f,O,T,T,n,s,s,s)
  local s,X,d,L,M,G,z,W,v,F,C,D,I,g,_,r,m,K = j[66],j[58],j[83],…,j.qv;
  return function(P,p,S,R,R,R)
    local R,q,t,i,Q,V,b,J,k,l,u,A,x,c,H,B,a,y = s,X,d,…;
    return function(...)
      local r=R(U); …
      if Y==217 then U,m,K,N=h,p,S,Y;
        while true do local jI=E[U];
          if jI>=39 then if jI>=58 then if jI<68 then if jI<63 then if jI<60 then
            if jI==59 then r[e[U]]=m; else r[n[U]]=q(r[o[U]],r[e[U]]); end;
```

- **API 表 `j[1..127]` 一次性取成局部变量**（`j[66]`=table.create、`j[58]`=band、`j[83]`=bxor…），后面全是 `s(...)`/`X(...)` 这种短名调用；
- **三层闭包**：外层绑 API，中层绑数组与状态，内层才是解释器主循环；
- **形参重名**：`h,h`、`T,T`、`s,s,s`（后声明覆盖前者，读的人会以为参数没用）；
- 主循环里 `jI=E[U]` → **平衡二分树**（`>=39`、`>=58`、`<68`、`<63`、`<60`…），叶子是一条 opcode 语义；
- 同一段里已经出现 **SMC 覆写**：`n[U]=249; e[U]=214; o[U]=193; E[U]=40;`。

### part02 — 块解密 + 第二套变体

- `Y==70` 变体另开一套 opcode 编号；
- `j[10]`(readu8)/`j[58]`(band)/`j[83]`(bxor) 密集出现，是 4 字节对齐的**块异或解密**；
- 解密完立刻 `e[U]=55; n[U]=193;` 之类的改写（解密一次后把操作码换成"已解密"标记）；
- 本段 `mod` 常量（`268435456`/`536870911`/`2097152`）出现 16 次 —— 位宽裁剪。

### part03 — 指令语义最集中的一段

- `Y==81/56/53/62/59/1/4/6/11/14` 十套变体挤在一起；
- 覆盖：条件跳转（`U=…`）、数值循环步进、**upvalue 关闭**（`S[4]=S; S[5]=r[p]; S[6]=5`）、
  **29-bit xorshift**（`q(k(L,14),127)`、`k(L,21)` 分别取不同位段）；
- 段内 `elseif` 统计为 0，但 `if` 有 73 个 —— 说明这里的分支是**串联的平铺派发**，不是单一长链。

### part04 — 算术 / 比较 / 位运算指令区

- `Y==35/27/30/22/7/4/1/18/15/37/40/29/32/26`；
- 典型形态：`r[e[U]]=t(r[o[U]],r[n[U]])`、`r[o[U]]=r[e[U]][E[U]]`（表下标）、
  `U = 条件 and n[U] or o[U]`（跳转）；
- 仍不断出现 opcode 自改写（`e[U]=229;n[U]=217`）。

### part05 — 调用族与变参

- `Y==54/45/65/84/87/67/73/95/98`；
- `j[16]`(table.pack)、`j[67]`(unpack)、`j[57]`(table.move)、`j[60]`(select) 集中；
- 形态：`local … = j[60]('#', …)` 取变参个数、`table.move` 搬运寄存器、`unpack` 展开调用。

### part06 — 上值 / 循环 / 返回族

- `Y==103/128/125/122/120/155/176/173/170`；
- 大量 `r[e[U]]` / `r[n[U]]` 交替，说明是「A/B 字段交换」类指令；
- 循环计数 `for … do` 出现 6 次，配合 `while true` 的再入。

### part07 — 主 VM 收尾

- `Y==153/150/144/133/142/139`，最后 `return r[o[U]]` 之类的返回；
- 8,028 字符（比别的大 60%），因为 `[87]` 的 `end` 收束、`}` 闭合主表都挤在这段；
- 收尾处直接开始下一个成员定义（`[54]` 实际落在 part08 开头）。

### part08 — `[54]`：闭包工厂式的分片状态机

```lua
[54]=function(j,o,o,o,o,o,o)return function(o,w)local w=o[1];local E=o[2];
  return function(o,Z,h)local Y,U=6;
    while true do o=nil; if Y<=14 then if Y<=6 then if Y<=2 then if Y<=0 then
      h=j[10](L,O+2); Y,d = h<128 and 26 or 15, h;
```

- **状态号存在局部变量 `Y` 里**，`while true` 每次只做一小步；
- 状态转移写成 `Y,d = <新状态>, <新值>`（多重赋值）；
- `Y<=14 / Y<=6 / Y<=2 / Y<=0` 是**二分**，不是线性 `if Y==1 elseif Y==2`；
- 这段是 varint 解码（`(X-128)*128 + (d-128) + (M-128)*2097152 + …`），和报告 §2.3 对得上。

### part09 — 一批"状态分片"小函数

- 12 个函数，长度 194–442，形参固定 `(j,o,w,E,Z,h,Y,U,e,f,…)`；
- 每个都 `return <下一状态>, <若干变量>` —— **CFF 的原子块**；
- `Yv` 是 varint 解码、`Mv`/`bv` 是字符串/常量读取的前半段。

### part10 — 分片 + 元方法

- 16 个函数，含 `__index`（`__index=function(U,e) …`）；
- `iv`（720 B、5 elseif、含 `while`）是其中唯一"重"的；
- `k3` / `i3` 与密钥表 `j.pv`/`j.Hv` 直接打交道。

### part11 — 分片 + 一个闭包工厂

- 14 个定义，`[79]=function(j,j,j,j,j,j,j,j) … while true …` 是闭包工厂；
- 其余是 `p3 N g Av K d3 W e3 T Jv J I3 s` 这类单字母分片，返回元组。

### part12 — 二级调度器 `kv`

```lua
kv=function(j,o,w)local E,…,I=j:K();
 local g,_,r,m,…=Z,h,w,o,Y,U,…;
 while E do
   if g<=80 then if g<=39 then if g<=19 then if g<=9 then if g<=4 then
     g,m,K,P,p,t,J,H = j:s(J,t,k,g,r,S,K,H,p,P,m);
   else g,_,p,Q,A,c = j:D(A,x,r,g,c,H,_,B,Q,p); end;
```

- **2,471 字符、20 个 elseif、43 次 `j:Method(...)`**；
- 典型的"状态号 → 方法"**二级派发器**：自身不干活，只把状态和一堆变量转交给 `j:s` / `j:D` / `j:U`；
- 每步都把 8~11 个变量原样传回去（元组接力），保证状态机可中断。

### part13 — 总入口 `yv` + 三个闭包工厂

```lua
yv=function(j,...)local o,w,E,…,s = j:Ev();
  local X,d,L,M,… = w,E,Z,h,…;
  while o do
    if X<=20 then if X<=9 then if X<=4 then if X<=1 then
      X,z,F,C,D,I = j:Yv(I,z,F,v,W,C,D,X,M);
```

- `yv` 是整条反序列化链的入口（852 B、7 elseif、14 次 `j:`）；
- 本段还有 `[115]` `[100]` `[48]` 三个闭包工厂，形态都是
  `function(j,j,j,…) return function(...) local … while true do … end end end`。

### part14 — 分片 + 一行 helper

- 13 个定义：
  - `j=function(j,...)(...)[...]=nil;end` —— 一行，靠 `(…)[…]` 直接下标，把第一个可变参数当表用；
  - `[85]` 闭包工厂；
  - `h3 J3 Wv S3 F a3 P3 t3 u3` 状态分片。
- `h3` 里能看到 `j[21]`(buffer.create) 和 `16843009*Z`（**把 8 位密钥平铺成 32 位**，报告 §2.4 的那招）。

### part15 — 次级 VM `[88]`

```lua
[88]=function(j,o,w,E,Z,h,h,Y,U,e,f,O,O,O,T,n,s,s)
  local s,X,d,… = j[66],j[62],j[81],…;
  local function m(K,K,P,P,P)
    local function s(...)
      local S,R,q,… = p(function(...)          -- p = j[62] = pcall
        local p,Q,V;
        if M==29 then while true do local b=T[L];
          if b>=5 then if b<7 then if b==6 then …
```

- 结构比 `[87]` 多一层：**`pcall` 包住解释器主循环**（错误可被外层捕获）；
- 两套变体 `M==29` 与 `M==156`，opcode 编号、数组用法都不同；
- 段内出现 29-bit xorshift：`F(v(p,(W(p,13))),536870911)`。

### part16 — `[29]`：洗牌 / PRNG 状态机

```lua
[29]=function(j,o,o,o,o)return function(o,w,w)local w=o[1];local E=o[2];local Z=o[3];
  return function()local o,h,Y,U,…=7;
    while true do
      if o<=5 then if o<=2 then if o<=0 then
        local v=j[58](f,255); local F=j[58](U+s[v],255);
        s[v],s[F]=s[F],s[v];                       -- 交换
```

- 初值 `7`，同样是状态变量 + `while true` + 二分；
- `j[58](x,255)` 取低 8 位，`s[v],s[F]=s[F],s[v]` 交换 —— **Fisher–Yates 洗牌**；
- 后段 `j[81]`(lshift)/`j[124]`(rshift)/`j[68]`(bor) 拼 32 位。

### part17 — 分片 + 错误包装 + 密钥表

- `xv` 之外最值得看的是：
  - `_v=function(j,o,w,E)` —— 446 B、含 `while`，内部用 `j[62]`(pcall) 与字符串匹配，
    对应报告 §4.7 的"错误重包装"；
  - `Qv` —— 生成 `j.pv[o]` / `j.Hv[o]`（256 组 32 位 + 8 位滚动密钥）；
  - `qv`、`q`、`Bv`、`L`、`c3` 等仍是状态分片。

### part18 — 分片 + `[89]` + 两个 stub

- 17 个定义：`[89]` 闭包工厂、`o=function(j,...)` 一行、`Ev=function(j)return true,30,nil,…` 初始化；
- `Ev` 返回 `true, 30, nil×11` —— **状态机的初始元组**，和 `yv` 的 `local … = j:Ev()` 对上。

### part19 — 三级调度器 `wv`

```lua
wv=function(j,o,w,E,Z)local h,…,M = j:V3();
  while h do
    if G<=100 then if G<=49 then if G<=24 then if G<=11 then if G<=5 then if G<=2 then
      G,v,C,D = j:K3(z,I,D,G,v,C,g);
```

- **3,462 字符、31 个 elseif、61 次 `j:` 调用**，是三条链路里最长的一条；
- 和 `kv` 结构同构（状态号 + 元组接力），但走另一套方法名（`K3/s3/D3/U3/O3/W3/E3…`）；
- 说明样本里**至少有 3 套独立的反序列化/解密状态机**。

### part20 — `[98]`：纯 LCG 链

```lua
[98]=function(j,j,j,j,j)return function(j,j,j)local o=j[1];local w=j[2];
  return function()local j,E,Z=1;
    while true do
      if j<=1 then if j<=0 then return;
      else o[4][o[6]]=(772109*o[4][o[6]]+99839573)%268435456;
           o[4][o[6]]=(943141*o[4][o[6]]+53826001)%268435456;
```

- 三条常数链（`772109/99839573`、`943141/53826001`、`28527/190023955`…），模 `2^28`；
- 状态存在 upvalue 对象的 `[4]`（表）和 `[6]`（槽位）里 —— 就是报告 §5.3 的 Upvalue 三态结构；
- 本段还有 `B R W3 r l _ E a hv jv A` 等分片。

---

## 三、把 20 份读完后的整体结论（7 条结构特点）

1. **一条表达式打天下**：`return setmetatable({...}, {}):yv()(...)`，没有一句顶层语句，连 `local` 都在表构造器里的函数体内。
2. **API 数字键表**：127 个 `j[N]` 全是 `buffer./bit32./table./string./coroutine.` 的成员，
   函数体里再取成 `s,X,d,L,…` 这种 1 字母局部变量，源码里看不到任何 `buffer.readu8` 之类的字符串。
3. **三层闭包工厂**：`function(API) → function(数组与状态) → function(...)` 逐层绑定，
   形参**故意重名**（`h,h`、`T,T`、`s,s,s`、`o,o,o,o,o,o`），后声明覆盖前者。
4. **CFF + 元组接力**：约 120 个单字母函数，每个都是 `while true do if state<=N then …` 的一小步，
   返回值恒为 `(下一状态, 一堆更新后的变量)`；`yv`/`kv`/`wv` 三个调度器负责把状态分给它们。
   这是全文件最主要的"代码结构"。
5. **Opcode 派发是平衡二分树**：`if jI>=39 then if jI>=58 then if jI<68 then …`，
   叶子一条指令；`[87]` 与 `[88]` 各有一套，`[87]` 内部还有 `Y==217/70/81/…` 十几个变体。
6. **SoA + 自修改**：指令拆在 `o,w,E,Z,h,Y,U,e,f,O,T,n,s` 十几条并行表里，靠 `U` 共同索引；
   解密后 `n[U]=…;e[U]=…;E[U]=…` 把操作码写掉（SMC），同一段代码二次执行就不成立了。
7. **加密层的常数指纹**：
   - 29-bit xorshift：`x ^ (x<<13)`、`x ^ (x>>13)`、`x ^ (x<<14)`，掩码 `536870911`；
   - 28-bit LCG：模 `268435456`，乘数/增量每处不同（`772109`、`943141`、`28527`、`470721`…）；
   - 8 位密钥平铺：`*16843009`（`0x01010101`）；
   - 索引去混淆：`bxor(idx, 5159214)`；
   - 密钥表：`j.pv[256]`（32 位）+ `j.Hv[256]`（8 位）。

对照我们自己的产物（`IKRX`）：已有 5（二分派发）、6（部分：状态号而非 SoA）、以及 handler 塑形/微码；
没有 4（CFF 元组接力）、2（数字键 API 表）、3（形参重名）、7（块级 xorshift 与密钥表）——
这也是 `docs/LURAPH-V15.2-GAP.md` 里 P1/P2 那几项。

---

## 四、`return setmetatable({...})` 表内的函数定义统计

| 形态 | 个数 | 说明 |
|---|---|---|
| `字母=function` | **138** | 单/双字母命名的状态分片、调度器、闭包工厂 |
| `[数字]=function` | **11** | `[29] [48] [54] [79] [85] [87] [88] [89] [98] [100] [115]` |
| 表内函数成员合计 | **149** | 占全文件 `=function(`（150）的 99%；余下 1 个在嵌套表构造里 |
| `[数字]=库函数` | 127 | `j[1..127]` 的 API 映射，不是函数定义 |
| 匿名 `function(` | 21 | 三层工厂的 `return function(...)`、`pcall(function(...)` 之类 |

按 20 份分布（表内函数定义个数）：

```
part01  1  ( [87] )        part11 14
part02  0                  part12  9   ( kv )
part03  0                  part13 13   ( yv + [115] [100] [48] )
part04  0                  part14 11
part05  0                  part15  9   ( [88] )
part06  0                  part16 10   ( [29] )
part07  0                  part17 14
part08  3  ( [54] b3 s3 )  part18 17   ( [89] )
part09 12                  part19  9   ( wv )
part10 15                  part20 12   ( [98] )
```

读法：**02–07 这六份里一个定义都没有**——它们是 `[87]` 的体内，6 万个字符全是 opcode 分支；
真正的"函数堆"集中在 08–20，平均每份 11.6 个，每个 200~600 字符，只有 `kv`(2,471)、`wv`(3,462)、
`yv`(852)、`iv`(720) 明显更大。
