# Luraph Obfuscator v15.2 样本深度逆向分析与复刻指南

**分析对象**：`Luraph15.2.lua`（287,279 字节，主体为第 3 行 287,202 字符单行 Luau 代码）  
**目标平台**：Roblox / Luau（大量依赖 `buffer`、`bit32`、`table.create`、`Vector2/3`、`UDim/2`、`Color3`、`Rect` 及 Luau 内联 `if-then-else`、复合赋值 `+=`、整除 `//`）

---

## 一、 总体架构与外层封装

### 1.1 入口结构
整个文件是一个单行匿名表构造与链式调用表达式：
```lua
return setmetatable({
    [87] = function(j,o,w,E,Z,h,h,Y,U,e,f,O,T,T,n,s,s,s) ... end, -- 主 VM 解释器工厂 (38,651 字符)
    [88] = function(j,o,w,E,Z,h,h,Y,U,e,f,O,O,O,T,n,s,s) ... end, -- 次级 VM 解释器工厂 (3,755 字符)
    [71] = string.gmatch,
    [70] = xpcall,
    ...
    Tv   = [==[LPH)dJ5Ss...]==], -- 185,973 字符的加密字节码与常量池
    Nv   = "[ -'}~]",            -- gsub 字符替换正则
    vv   = {["%"]="aK^lq", ...}, -- 特殊字符 1->5 映射表
    uv   = buffer.create(16),    -- 16 字节临时转换/解密缓冲区
    pv   = {},                   -- 256 项 32-bit 滚动密钥表
    Hv   = {},                   -- 256 项 8-bit 滚动密钥表
    yv   = function(j,...) ... end, -- 反序列化主状态机入口
    _v   = function(j,o,w,E) ... end, -- 运行时错误包装器 (LPH:<line>: <msg>)
    ...                          -- 约 100+ 个扁平化状态机子函数 (s3, iv, Mv, Qv, ...)
}, {}):yv()(...)
```

### 1.2 全局 API 数字键映射表（环境去特征化）
外层表 `j` 将所有全局函数/库函数映射为数字索引 `j[1]` ~ `j[127]`，在 VM 内部通过 `local s,X,d,... = j[66],j[58],j[83],...` 缓存为局部变量，彻底消除明文 API 调用特征：
- **`buffer` 库**：`[1]=buffer.writeu8`, `[10]=buffer.readu8`, `[14]=buffer.readf32`, `[18]=buffer.readstring`, `[20]=buffer.readi8`, `[21]=buffer.create`, `[28]=buffer.readbits`, `[39]=buffer.writeu32`, `[41]=buffer.fill`, `[42]=buffer.writei8`, `[44]=buffer.writei32`, `[55]=buffer.readf64`, `[59]=buffer.readi32`, `[65]=buffer.writeu16`, `[73]=buffer.writestring`, `[75]=buffer.writebits`, `[76]=buffer.readu16`, `[90]=buffer.writef32`, `[93]=buffer.fromstring`, `[97]=buffer.readi16`, `[99]=buffer.readu32`, `[106]=buffer.writei16`, `[113]=buffer.writef64`, `[114]=buffer.len`, `[116]=buffer.copy`, `[118]=buffer.tostring`
- **`bit32` 库**：`[15]=bit32.bnot`, `[22]=bit32.lrotate`, `[43]=bit32.rrotate`, `[56]=bit32.countrz`, `[58]=bit32.band`, `[68]=bit32.bor`, `[81]=bit32.lshift`, `[83]=bit32.bxor`, `[124]=bit32.rshift`, `[125]=bit32.countlz`
- **基础与表/协程/字符串库**：`[7]=coroutine.wrap`, `[8]=next`, `[9]=type`, `[16]=table.pack`, `[17]=string.match`, `[23]=tostring`, `[25]=string.rep`, `[31]=assert`, `[32]=string.pack`, `[34]=string.sub`, `[35]=coroutine.create`, `[36]=string.char`, `[37]=rawset`, `[38]=coroutine.status`, `[46]=coroutine.isyieldable`, `[47]=table.clear`, `[51]=typeof`, `[53]=coroutine.running`, `[57]=table.move`, `[60]=select`, `[62]=pcall`, `[63]=string.gsub`, `[64]=rawget`, `[66]=table.create`, `[67]=unpack`, `[69]=string.find`, `[70]=xpcall`, `[71]=string.gmatch`, `[72]=coroutine.resume`, `[77]=coroutine.close`, `[78]=ipairs`, `[82]=table.insert`, `[84]=string.unpack`, `[91]=coroutine.yield`, `[96]=string.byte`, `[107]=pairs`, `[109]=error`, `[112]=setmetatable`, `[119]=getmetatable`, `[122]=string.format`, `[126]=tonumber`, `[127]=table.concat`
- **Roblox 数据类型**：`[5]=Rect.new`, `[13]=UDim.new`, `[27]=vector.create`, `[33]=Vector2.new`, `[74]=Vector3.new`, `[94]=Color3.new`, `[102]=UDim2.new`

---

## 二、 加密与编码算法（五层嵌套）

### 2.1 第一层：字符替换压缩（`gsub` + `vv`）
在 `Mv` 函数中，跳过 `Tv` 前 4 字节魔数头 `LPH)` 后，使用 `string.gsub(string.sub(j.Tv, 5), j.Nv, j.vv)` 将特定单字符替换为 5 字符序列，再通过 `buffer.fromstring` 转为缓冲区：
- `Nv = "[ -'}~]"`
- `vv` 映射表：`["%"]="aK^lq"`, `["}"]="6B])m"`, `["&"]="HBRZM"`, `["#"]="G+GCc"`, `["\""]="TA8-Y"`, `["$"]="|MHRH"`, `["~"]="Ki]W?"`, `[" "]="]M]H4"`, `["!"]="EfXIc"`, `["'"]="G=xpW"`。
- 作用：将原本 5 字节的 Base85 编码高频序列压缩为单个特殊字符，减小体积并破坏标准 Base85 特征。

### 2.2 第二层：自定义 Base85（ASCII85）解码
在 `Yv` 函数中实现，基数为 `85`，字符偏移量为 `40`（ASCII `(`）：
```lua
local U, f, O, T = (o - 40) * 614125, (w - 40) * 1, 52200625 * (h - 40), 85 * (Z - 40)
local Z = Y + (U + O + f) + T
e[E] = Z
```
其中 $85^1=85, 85^2=7225, 85^3=614125, 85^4=52200625$，每 5 个字符解码为一个 32 位整数。

### 2.3 第三层：自定义 Varint（1~4 字节变长整数）
字节流中的长度、偏移、操作数均采用最高位 `128`（`0x80`）作为延续标志的 Varint 编码：
```lua
if EI < 128 then
    ZI, hI = EI, J + 1
else
    local YI = l(wI, J + 1)
    if YI < 128 then
        ZI, hI = (EI - 128) * 128 + YI, J + 2
    else
        local UI = l(wI, J + 2)
        if UI < 128 then
            ZI, hI = (EI - 128) * 16384 + (YI - 128) + UI * 128, J + 3
        else
            local eI = l(wI, J + 3)
            ZI, hI = (EI - 128) * 128 + (YI - 128) + (UI - 128) * 2097152
                   + eI % 128 * 16384 + (eI - eI % 128) * 2097152, J + 4
        end
    end
end
```

### 2.4 第四层：滚动密钥表 + 4 字节对齐 XOR 解密 + 指令自修改（SMC）
1. **密钥表初始化（`Qv`）**：
   ```lua
   local U = (w * o + h) % 256
   local e = (U * w + h) % 256
   local f = (h + w * e) % 256
   local O = (w * f + h) % 256
   j.pv[o] = U + (f * 65536 + (16777216 * O + e * 256)) -- 32-bit 密钥
   j.Hv[o] = O                                          -- 8-bit 密钥
   ```
2. **缓冲区快速异或解密（VM 运行时触发）**：
   - 索引去混淆：`EI = bit32.bxor(wI[J], 5159214)`。
   - 密钥扩展：`EI = oI * 16843009`（即 `oI * 0x01010101`，将 8-bit 密钥平铺为 32-bit）。
   - 4 字节对齐块解密：`for ZI = hI, YI - 1, 4 do buffer.writeu32(wI, ZI, bit32.bxor(buffer.readu32(wI, ZI), EI)) end`
   - 尾部不足 4 字节逐字节解密：`for EI = YI, J - 1, 1 do buffer.writeu8(wI, EI, bit32.bxor(buffer.readu8(wI, EI), oI)) end`
   - **自修改指令（SMC）**：解密完成后立即覆写当前指令数组：`n[U]=249; e[U]=214; o[U]=193; E[U]=40;`，防止二次执行破坏明文。

### 2.5 第五层：运行时指令流批量解密（29-bit Xorshift）与 LCG
1. **29-bit Xorshift 指令块解密**（见于 `[87]` 的 `h==43`/`53` 与 `[88]` 的 `b==6`）：
   ```lua
   L = bit32.bxor(n[U], bit32.band(bit32.bxor(m, bit32.band(bit32.rshift(m, 29), 7)), 536870911))
   d = o[U] + 1
   for Y = 1, E[U], 1 do
       L = bit32.band(bit32.bxor(L, bit32.lshift(L, 13)), 536870911)
       L = bit32.bxor(L, bit32.rshift(L, 13))
       L = bit32.band(bit32.bxor(L, bit32.lshift(L, 14)), 536870911)
       o[d] = bit32.bxor(o[d], bit32.band(bit32.rshift(L, 0), 127))
       n[d] = bit32.bxor(n[d], bit32.band(bit32.rshift(L, 7), 127))
       E[d] = bit32.bxor(E[d], bit32.band(bit32.rshift(L, 14), 127))
       e[d] = bit32.bxor(e[d], bit32.band(bit32.rshift(L, 21), 127))
       d = d + 1
   end
   e[U] = 23 -- 自修改 opcode
   ```
2. **28-bit LCG 状态更新**（见于 `[48]`, `[89]`, `[98]`）：
   模数固定为 $2^{28} = 268435456$，例如 `(772109 * x + 99839573) % 268435456`。

---

## 三、 虚拟机（VM）架构细节

### 3.1 SoA（Structure of Arrays）指令表示
Luraph v15.2 不使用 `{op, A, B, C}` 对象数组，而是将指令拆分为多个并行数组（`o, w, E, Z, h, Y, U, e, f, O, T, n, s`），以程序计数器 `U`（或 `L`）统一索引：
- `E[U]`（或 `T[L]`）：Opcode
- `o[U], e[U], n[U], T[U]`：操作数寄存器索引、常量索引或跳转目标

### 3.2 二叉树分发器（Binary Search Dispatcher）
所有 Opcode 分发均采用平衡二叉树 `if-else` 嵌套，时间复杂度 $O(\log N)$：
```lua
while true do
    local jI = E[U]
    if jI >= 39 then
        if jI >= 58 then
            if jI < 68 then ... else ... end
        else ... end
    else ... end
end
```

### 3.3 多态 VM 实例
- 样本同时包含 `[87]`（主 VM，含 `Y==217` 等多套分发分支）和 `[88]`（次级 VM，含 `M==29` 与 `M==156` 两套分支）。
- 不同闭包绑定不同的 VM 工厂，Opcode 编号与操作数数组映射关系完全打乱。

### 3.4 典型指令语义（以 `[87]` `Y==217` 为例）
- **数据加载/移动**：`r[e[U]]=m`（加载 Upvalue/常量）、`r[e[U]]=P[n[U]]`（加载常量池）、`r[n[U]]=o[U]`（加载立即数）、`r[o[U]]=r[e[U]]`（寄存器移动）。
- **Upvalue 读写与关闭**：`d=P[n[U]]; r[e[U]]=d[4][d[6]]`（读 Upvalue）；返回前遍历 `z` 与 `v` 表，将开放 Upvalue 迁移至 `{[4]=表, [5]=值, [6]=5}`。
- **算术与位运算**：`+`, `-`, `*`, `//`（整除）, `%`（取模），以及通过 `bit32` 实现的 `band`, `bor`, `bxor`, `lshift`, `rshift`。
- **条件跳转与循环**：
  - `U = if r[o[U]] <= n[U] then U else e[U]`
  - `U = if r[e[U]] ~= o[U] then n[U] else U`
  - 数值 `for` 循环准备与步进：`_ += W; d = if W <= 0 then _ >= D else _ <= D; if d then r[e[U]] = _; U = n[U] else U = o[U] end`
- **函数调用与变参**：`V(r[d](b(r, d+1, d+L)))`（多返回值打包 `table.pack` + `unpack`）、`Q(L, 1, d-1, s, r); r[s+d-1]=V(J(d, ...))`（`select` + `table.move` 处理 `...`）。

---

## 四、 控制流混淆与代码风格（模仿规范）

要高度复刻 Luraph v15.2 的输出风格，必须在代码生成阶段严格执行以下规则：

1. **控制流扁平化（CFF）+ 多返回值状态机**：
   - 将反序列化器拆分为上百个小函数（如 `yv` 调用 `j:Yv`, `j:Iv`, `j:Xv` 等）。
   - 主循环 `while o do if X <= ... then ... end end`，每个子函数末尾返回 `(新状态码 X, 更新后的局部变量...)`。
2. **Luau 内联三元表达式**：
   - 禁止使用 `a and b or c`，全部改写为 Luau 原生 `if cond then a else b` 赋值：
     ```lua
     U = if r[o[U]] <= n[U] then U else e[U]
     U = if jI ~= 64 then if n[U] < r[e[U]] then U else o[U] else e[U]
     ```
3. **空 `then` 分支反转（`if cond then else ... end`）**：
   - 刻意避免 `if not cond then ... end`，而是保留空 `then` 块：
     ```lua
     if a then else a = {[4]=d, [6]=B}; O[B] = a; end
     ```
4. **重复形参名遮蔽（Parameter Shadowing）**：
   - 在函数声明中故意重复参数名，利用后声明覆盖前者：
     ```lua
     function(j,o,w,E,Z,h,h,Y,U,e,f,O,T,T,n,s,s,s)
     ```
5. **32 位无符号乘法防溢出拆分**：
   - 拆分为高低 16 位分别相乘再重组：
     ```lua
     local Y,f,O,T = q(Z,65535), k(Z,16), q(e,65535), k(e,16)
     w = q(Y*O + c(q(Y*T + f*O, 65535), 16), 4294967295)
     ```
6. **单行压缩与短命名**：
   - 去除所有换行与冗余空格，仅保留 `;` 分隔语句。
   - 变量名使用单字母或单字母+数字（`j, o, w, E, Z, h, Y, U, e, f, O, T, n, s, X, d, L, M, G, z, W, v, F, C, D, I, g, _`，以及 `jI, oI, wI`）。
7. **运行时错误包装（`_v`）**：
   - 使用 `xpcall` 捕获异常，通过正则 `"[%:][^%d%D]?([%d]+)[^%d%D]*[\13\10:][^%l%L]?"` 剥离真实行号，统一格式化为 `"LPH:<line>: <msg>"` 后重新抛出。

---

## 五、 工程复刻指南：正向编码器与代码生成器实现

若要从零实现一个高度模仿 Luraph v15.2 的混淆器，可按以下四个核心模块直接编写：

### 5.1 正向编码器（Python / Luau 参考实现）

1. **Varint 编码（1~4 字节）**：
   ```python
   def encode_varint(val: int) -> bytes:
       if val < 128:
           return bytes([val])
       elif val < 16384:
           return bytes([(val >> 7) + 128, val & 127])
       elif val < 2097152:
           b0 = (val >> 7) & 127 | 128
           b1 = (val & 127) | 128
           b2 = (val >> 14) & 127
           return bytes([b0, b1, b2])
       else:
           # 对应 (EI-128)*128 + (YI-128) + (UI-128)*2097152 + eI%128*16384 + (eI-eI%128)*2097152
           b0 = ((val >> 7) & 127) | 128
           b1 = (val & 127) | 128
           b2 = ((val >> 21) & 127) | 128
           b3 = (val >> 14) & 127
           return bytes([b0, b1, b2, b3])
   ```

2. **自定义 Base85 + `vv` 字符替换压缩**：
   - 每 4 字节小端/大端整数 `val` 拆分为 5 个 Base85 字符，每个值加上偏移 `40`（`chr(digit + 40)`）。
   - 拼接魔数头 `"LPH)"`，再将高频 5 字符序列替换为 `vv` 中的单字符（如 `"aK^lq"` -> `"%"`）。

3. **指令流 29-bit Xorshift 加密**：
   - 选定随机种子 `seed`（29 位），加密前将种子与状态变量 `m` 异或后存入 `n[U]`。
   - 对目标区间 `[d, d + count - 1]` 的 4 个并行数组 `o, n, E, e` 按如下步骤加密：
     ```python
     L = seed & 0x1FFFFFFF
     for idx in range(d, d + count):
         L = (L ^ (L << 13)) & 0x1FFFFFFF
         L = L ^ (L >> 13)
         L = (L ^ (L << 14)) & 0x1FFFFFFF
         o[idx] ^= (L >> 0) & 127
         n[idx] ^= (L >> 7) & 127
         E[idx] ^= (L >> 14) & 127
         e[idx] ^= (L >> 21) & 127
     ```

4. **常量缓冲区 4 字节对齐 XOR 加密**：
   - 选取 8-bit 密钥 `k`，扩展为 `k32 = k * 0x01010101`。
   - 对缓冲区 `[offset, offset + length)` 按 4 字节 `u32` 异或 `k32`，剩余字节按 `u8` 异或 `k`。
   - 将加密前该块的索引 `J` 异或 `5159214` 存入常量偏移表 `f[7]`。

### 5.2 二叉树分发器生成算法
给定打乱后的 Opcode 列表 `ops = sorted(opcodes)`，递归生成平衡二叉树 `if-else` 字符串：
```python
def gen_dispatch(ops, var="jI"):
    if len(ops) == 1:
        return emit_handler(ops[0])
    if len(ops) == 2:
        return f"if {var}=={ops[0]} then {emit_handler(ops[0])}else {emit_handler(ops[1])}end;"
    mid = len(ops) // 2
    pivot = ops[mid]
    left = gen_dispatch(ops[:mid], var)
    right = gen_dispatch(ops[mid:], var)
    return f"if {var}<{pivot} then {left}else {right}end;"
```

### 5.3 Proto 与 Upvalue 运行时数据结构
- **Upvalue 对象**：`{[4] = 寄存器表或自身, [5] = 关闭后的值, [6] = 寄存器索引或状态码(5=已关闭, 1=已迁移)}`。
- **循环状态链（`M`）**：`{[5]=I, [6]=_, [7]=外层M, [8]=W(step), [9]=D(limit)}`。
- **函数原型（`J`）**：`J[-2]` 存参数/变参信息，`J[-1]` 存 Upvalue 描述数组（每 3 项一组：`type, reg, extra`），`J[0]` 存环境表键名。

