# vm.lua 逆向研究报告 —— Luraph v14.7 canonical VM（blob1）全拆解

- **样本**：`vm.lua`，48,084 字节，**单行（0 个换行）Luau 源码**，md5 `4efc7691522ae317cfd9b40a0079f7eb`
- **平台**：Luau（`buffer` / `bit32` / `+=` / `continue` / 数字尾随 `.0` 字面量），`luau-compile` 直接编译通过（产物 65,729 B 字节码）
- **配套拆分产物**：[`vm.lua_拆分/`](vm.lua_拆分/)（165 个字段单文件、7,324 行格式化全览、inventory.tsv、动态验证记录）
- **分析手段**：自写 Luau 子集递归下降解析器（165/165 字段 100% 解析）+ 运行时全量插桩 + **9 个真实容器端到端执行**

---

## 一、样本身份：它是谁

### 1.1 出处确认（字节级）

`LJ.zip → luraph_replica/assets/vm.lua` 与本文件 **MD5 完全一致**。按该复刻项目 README 的定义：

> `assets/vm.lua` —— **canonical VM source (blob1 payload)**
> 复刻对象：Luraph v14.7 对 canonical 样本 `0e656c334afb45a2.lua` 的保护管线

即：**vm.lua 不是某个普通脚本的混淆产物，而是 Luraph v14.7 保护体系里被嵌入每个产物的虚拟机本体**（"blob1" = 每个 protected 文件里 LZ+base85 打包的 VM 源码块）。解码 blob1 后得到的就是这份文件。

### 1.2 三处「铁证」常量

vm.lua 里恰好各出现 **1 次** 的三个数字，与复刻项目 `luraph/container.lua` 的 canonical 魔数逐字对应：

| vm.lua 代码（解码后） | 常量 | container.lua `CANON_MAGIC` 含义 |
|---|---:|---|
| `T = c[46]() - 51309`（`oD`） | 51309 | `const`：常量段计数编码偏移 |
| `S = H[46]() - 1746`（`XD`） | 1746 | `proto`：proto 段偏移 |
| `l = z[46]() - 7821`（`_T`） | 7821 | `instr`：指令段计数编码偏移 |

README 也明文列出这三个 offset（"offset counts (`-51309`, `-1746`, `-7821`)"）。此外容器格式、指令编码、字符串加密的交叉验证见第六节。

### 1.3 与加载器外壳的衔接

`assets/template.lua`（原始加载器外壳样本）的收尾逻辑：

```lua
local U = c(f)                    -- blob1: LZ+base85 → VM 源码
f    = c(I)                       -- blob2: LZ+base85 → 容器字节
f    = buffer.fromstring(f)       -- 容器转 buffer
local D, x = load(U, "Luraph   ") -- 编译 VM 源码
return x(f)                       -- ★ chunk(buffer) → 得到程序闭包
end)()(...)                       -- ★ 再以脚本 vararg 调用程序闭包
```

vm.lua 本体：

```lua
local R=...; return ({ ...165 个字段... }):F();
-- R = 容器 buffer；F 执行初始化 + 容器解码，末尾 return unpack(T) 返回程序闭包
```

**语义定论：`chunk(buffer) -> programClosure`，外壳随后以 `(...)`（原脚本参数）调用该闭包。** 端到端实验（第六节）证实了这一点：`F` 返回 `function`，调用它才产生输出。

### 1.4 单文件产物形态：LZ + base85 打包管线

真实交付物**永远是单文件**（`xxx.protected.lua`）——vm.lua 与容器都以字符串字面量嵌在同一文件里。实测 `examples/demo.protected.lua`：**52,422 B，仅 3 行**（水印 / 空行 / 全部代码），直接 `luau` 运行即输出原程序结果：

```
protected.lua
 ├─ 行1: "-- This file was protected using Luraph Obfuscator v14.7 …"
 └─ 行3: return(function()
      ├─ c₁ = base85 解码器（文件首部定义）
      ├─ local f,I = c₁([=[LPH> blob1 = base85(LZ(vm.lua)) ]=]),     -- 48,084 B 源码
      │              c₁([=[LPH> blob2 = base85(LZ(容器))   ]=])      -- 37,456 B 字节
      ├─ c  = LZ range 解码器（重定义；12 态算术解码 + 概率表）
      ├─ U = c(f)                    -- → vm.lua 源码
      │   f = c(I)                   -- → 容器字节
      ├─ f = buffer.fromstring(f)
      ├─ load(U, "Luraph   ") → x
      └─ return x(f)                 -- chunk(buffer) → 程序闭包（1.3 的收尾）
      end)(...)                      -- 再以原脚本 vararg 调用闭包
```

打包方向有仓库源码实锤（`luraph/pack.lua`）：

```lua
-- Lua port of the verified Luraph v14.7 pack pipeline:
--   lzenc (12-state range coder, literals + new matches) -> base85 -> blob body.
function M.make_blob(data)
  return "LPH>" .. M.a85_encode(M.lz_encode(data))
end
```

两层编码规格：

| 层 | 算法 | 规格 |
|---|---|---|
| 内层 `lz_encode` | 自研 LZ + **12 态 range coder**（算术编码；动作 = literal / match） | 非 zlib/deflate；解码器即外壳里带概率表（`o(0x300,8)` 等）的 range 解码循环，状态表 `Gt={0,0,0,0,1,2,3,4,5,6,4,5}` 与 pack.lua 逐字一致 |
| 外层 `a85_encode` | 自定义 base85 | 5 字符（ASCII 33..117）→ 4 字节；解码式 `t=(c₀-33)+(c₁-33)·85+(c₂-33)·7225+(c₃-33)·614125+(c₄-33)·52200625`，用 `string.gsub(".....", 查表)` 实现；`z` 是零字组快捷方式（`gsub("z","!!!!!")` → 解出 4 个零字节，同 Adobe Ascii85 惯例） |
| 嵌入 | `[=[ … ]=]` 长字符串字面量 | 括号级按内容选择、防中途 `]=]` 碰撞（pack.lua 注释）；前缀标记 `LPH>`，外壳 `split_template` 用它定位 blob1（模板中 blob2 位为 `LPH?` 变体，实测产物两处均为 `LPH>`） |

运行时严格反序：

```
编码:  payload ──lz_encode──► LZ流 ──a85_encode──► "LPH>"+ASCII文本 ──► [=[...]=]
解码:  [=[...]=] ─► sub 剥 "LPH>" ─► base85 查表 ─► LZ range 解码 ─► payload
```

**压缩账**：48,084 + 37,456 = 85,540 B 载荷 → 整个单文件 52,422 B（含外壳与其混淆），净缩约 39%。压缩**只发生在这层打包**；容器内部（varint/位流/XOR 字符串）不再压缩。外壳本身还会过一遍 shell transform（语句洗牌、别名重命名，`shell.lua`）。

> 单文件运行演示：从 LJ.zip 解出 `demo.protected.lua` 直接 `luau` 执行 → fib/元方法/协程/浮点输出全对（见 6.2）。

---

## 二、总体架构

```
                    ┌──────────── vm.lua（单行 48KB）────────────┐
chunk(buffer R) ──► │ F(): 14 步初始化链                          │
                    │   ├─ 装读取器（buffer.readu8/16/32 + varint）│
                    │   ├─ 装运行时别名表（type/select/unpack/…）  │
                    │   ├─ sD: 建 T[50..54] 主解释器（81.5KB！）   │
                    │   └─ QD: 解码容器（常量/字符串/proto/指令）   │
                    │        └─ RD → T[53](根proto, 代码表)        │
                    │             └─ 返回程序闭包                   │
                    │ return unpack({programClosure})              │
                    └────────────────────────────────────────────┘
                                     │
                                     ▼
              外壳: programClosure(脚本参数...) → 执行原程序 → 输出
```

文件顶层就是**一张 165 个键的平铺表** + 一次方法调用：`({...}):F()`。所有内部调用形如 `c:XX(...)`（自引用本表），字段间通过 `c["别名"]` 取库函数。

---

## 三、拆分结果：165 个字段的构成

完整清单见 [`vm.lua_拆分/00_索引.md`](vm.lua_拆分/00_索引.md) 与 `inventory.tsv`。骨架：

| 类别 | 数量 | 代表 |
|---|---:|---|
| 函数 | **128** | `F`(入口)、`sD`(81.5KB 解释器安装器)、`nD`(操作数解码)、`QD`(容器解码驱动) |
| 成员别名 | 21 | `KD=bit32.rrotate`、`f=bit32.bxor`、`w=string.char` |
| 裸名别名 | 9 | `y=buffer`、`u=unpack`、`B=coroutine`、`n=getfenv` |
| 混淆字符串 | 5 | `readstring/copy/readi16/readu32/readu8`（全部转义拼出，无明文） |
| `C=nil` / `I={9常量}` | 1+1 | 不透明谓词材料 |

### 3.1 体量分布极不均匀

| 字段 | pretty 字符数 | 角色 |
|---|---:|---|
| `sD` | **81,574**（约全文件 40%） | 巨型安装器：建 `T[50..54]`、`H[30]` bit32 间接表、**`T[53]` 主循环（内含 opcode 二叉树分派）** |
| `nD` | 3,573 | 指令操作数解码（kind 分派 0/7/1/4/2） |
| `l` | 3,052 | 运行时别名 + unpacker 安装 |
| `SD` | 2,369 | 常量段解码（按 tag 字节 101/223/180 分派） |
| `CD` | 2,368 | 取步状态机 |
| `XD` | 2,005 | proto 段解码（`-1746`） |
| `c` | 1,966 | 读取器配置（绑 buffer.read*） |
| `QD` | 1,848 | 容器解码总驱动 |
| 其余 119 个函数 | 中位 ~150 | 状态机片段 / 别名安装 / **琐碎填充** |

- **46/128** 个函数源码 <120 字符；**2 个纯空函数**（`BD`、`OD`）——约三分之一是结构性填充。
- 嵌套函数 23 个（顶层 128 + 嵌套 151 = 全文件 function 总数）。

### 3.2 顶层调用结构：F 的 14 步初始化链

```
F: local H,T,l,Y,z = ({})
   S → o → X → c → l → a → T → i → U → Y → xT → HT → sD → QD
   if T then return unpack(T) end
```

各步职责（静态阅读 + 插桩确认，详见索引表）：

1. `S` 读取器引导（`rrotate(I[9])` 垃圾运算，交出 buffer 库）
2. `o` 装 `T[2]=type` 等别名槽位
3. `X` 子状态机（魔数 58836/52233），产出 `string.char`
4. `c` **读取器配置**：`buffer.readu8/i16/u16/i32/u32` + `string.match` 绑入槽位（键名靠混淆字符串 `P/x/s/J` 拼出）
5. `l` 装 `table.move`、8 参递归 unpacker（`H[24]`）、快速 unpack（`H[26]`，阈值 7997）、2^32
6. `a` 装 `T[27]=2^53`（浮点整数边界，供数值格式化）+ MBA 缓存
7. `T` 造 vararg 转发闭包（`T[31]=readstring`）
8. `i` 装 `H[33]=bit32.bxor`、`H[34]={}` 解码暂存
9. `U` 装 **`H[36]=coroutine.wrap`**（VM 跑在 coroutine 里 ⇒ 程序内 `coroutine.yield` 可用）
10. `Y` 调 `d` 装 **`H[38] = readu8(R,pos)` 字节读取闭包**（闭包直接捕获 R=buffer），`T[39]=tostring`
11. `xT` 装 `H[42]` 读取闭包（`H[40]=2^31` 有符号界限）
12. `HT` 装 **`H[46]=varint 读取器`**、**`H[47]=word 读取器`**、`H[45]=u64 读取(bT)`、`H[48]=readf32+4`
13. `sD` **建解释器**：`T[50..54]` + `H[30]`（数字键 bit32 间接表 `{[9]=bor,[10]=countlz,[11]=lrotate,[12]=bnot,[13]=rshift,[14]=bxor}`）+ `T[53]` 主循环工厂
14. `QD` **解码容器**：建读取器闭包 `z`、trampoline `S`，驱动 `MD→XD→oD→SD→fD/bD→_T→…→DD`，收尾 `RD` 调 `T[53](根proto, 代码表)` 产出程序闭包

---

## 四、混淆技法详解（实测数据）

### 4.1 名称与引用层

- 字段名 1~2 字符，`xxT/xxD` 成对（`bT/BT`、`fD/bD`、`RT/NT`……恰好是 trampoline/worker 状态机对）；
- 库函数一律走本表别名：`c["f"](a,b)` = `bit32.bxor(a,b)`；`Y[30][14]` = 二重间接（连别名都再过一张数字键表）；
- 形参大规模遮蔽复用（`function(c,c,H)`、`function(R,R,c)`），跨语句不可按名追踪。

### 4.2 控制流扁平化（三种形态并存，AST 实测）

| 形态 | 数量 | 例 |
|---|---:|---|
| `repeat … until false` 状态机 | 43 | `bT`: `repeat V,l,z,T,Y=c:BT(...) if l==11337 break elseif l==31167 continue … until false` |
| `while` 循环（`while true` 32） | 39 | `QD` 的 `while true do V,H=c:ED(…) …` |
| **不透明区间 for** | 45 | `for T=46,136,90 do if T==136 then <真代码> else if T~=46 then else <垃圾> end end end`（循环体只走 46→136 两步，伪装成控制流） |
| 空 `then` 分支 | 92 | `if T~=46 then else … end`（刻意避开 `not` 写法） |
| 复合赋值 | 38 | `+=`23 `-=`9 `*=`6 |
| `continue` | 104 | — |

**32 个五位魔数状态码**（1394…60759，见索引）全部成对出现在 trampoline/worker 两函数中——例如 `bT`（外层循环）↔ `BT`（状态体）共享 `11337`（完成）/`31167`（continue）。这是可静态还原的结构（与本仓库 `.scratch/sm/` 对 Prometheus 状态机的结论同型）。

### 4.3 不透明谓词与 MBA（混合布尔算术）

典型模式（缓存式）：

```lua
-- Q 字段（纯垃圾计算，唯一副作用 T[282]=…）
H = (-617704560 + c.vD(T[23013] - c.I[4] + T[25000] - T[9885]))
T[282] = H
-- 其中 vD=bit32.bnot；谓词样例：(I[5] >= I[4]) and I[2] or I[9]
-- 1353565783 >= 617704678 恒真 ⇒ 静态折叠为 I[2]，整条表达式是常量
```

- `I` 表 9 个常量是全部 MBA 的**密钥材料**；谓词 `I[5]>=I[4]`、`l[4823]==l[4823]` 等静态恒真/恒假；
- 计算结果写入**大数字哈希槽**（`T[23013]`、`Y[30692]`、`l[16896]`……）并缓存复用——同一表达式只算一次，后续读缓存；
- 插桩实测这些表达式全部退化为常量（如 `S` 中 `rrotate(I[9]+I[2],7) → 3960763937`）。
- 明文死代码：`if 97+205+125*107 then return-2,73`（恒真，13577）、`while 224-203>-152 do return-1,l`（恒真）。

### 4.4 字符串加密

5 个 API 名全部用转义拼出，且手法各异：

```lua
J = 'r\101\x61d\115t\x72ing'        -- readstring  (十进制+十六进制转义)
s = 'r\101a\z  d\117\u{0033}2'      -- readu32     (\z 吃掉空格 + \u{0033}='3')
P = '\114e\z  a\x64\z  u\56'        -- readu8
x = '\114ea\d\i16'                  -- readi16     (非法转义 \d \i 退化为字面字母)
j = 'cop\u{79}'                     -- copy
```

`grep 'readu8\|readstring'` 在原文件中命中 **0** 次。容器内字符串常量本体则是 `0xB1 0x09` 头 + 256 字节 keystream XOR（解密逻辑在 `fD/bD/GD` 状态机，keystream 与 `container.lua` 的 `KS` 表一致）。

### 4.5 其它

- 单行压缩 + 数字括号化（`local T,l,Y,z,V=(57)`）+ 尾随 `.0`（Luau 风格）；
- 表字段顺序打乱、混入无害假字段；
- `h=function(...)(...)[...]=nil` 初始化期被 pcall 故意触发一次错误（防篡改/环境探针）。

---

## 五、VM 运行机制（核心拆解）

### 5.1 读取器族（插桩最热路径）

| 层 | 字段 | 语义 | demo 热度 |
|---|---|---|---:|
| 字节 | `H[38]` 闭包（`d` 装） | `buffer.readu8(R, pos); pos+=1` | — |
| **varint** | `JT`(主) / `MT`(步) / `jT`(累加) / `WT`(收尾) | ULEB128：`repeat 读字节, 累加 byte%128*shift, shift*=128 until byte<128` | 23k/31k/31k/23k |
| word | `H[47]`（`HT` 装，`lT/TT` 封装） | 读指令 word | 5.7k |
| 位对齐 | `RT`/`NT`/`TT` | `(V-l)/8` 字节换算、`Y%8` 位余数 | 23k |
| 边界 | `sT`/`CT` | `pos >= limit → return -2`（段结束） | **45.9k（最热）** |
| u64 | `bT`/`BT` | `V*H[16]+z = V*2^32+z` 拼 64 位（i64 常量） | — |
| 配置 | `c` | 绑 `readu8/i16/u16/i32/u32/f32`（键 = 混淆字符串） | — |

### 5.2 容器解码流水线（first-use 顺序）

```
QD → MD(装 H[30] bit32 间接表) → XD(proto 段: varint-1746)
   → oD(常量计数: varint-51309) → SD(常量 tag 分派:
        101=i4 / 223=i64(走 bT 读 u64) / 180=字符串)
        └ fD/bD/GD(字符串 XOR 解密, 0xB1 0x09 + keystream)
   → qD(常量 kinds: nil/bool/num/str/import/table/vec/closure)
   → _D / mT / _T(指令段: varint-7821, 每条 = (payload<<3)|kind)
   → CD/XT/cT/xD/zT/PD(取步与多值/SETLIST 类)
   → aT/sT/lT/NT/RT/TT(取指+位对齐) → nD(操作数解码)
   → DD(完成分派) → iD(proto 链循环) → RD(运行)
```

**指令编码**（与复刻侧 `compiler.lua` 逐字一致）：

```
word = (payload << 3) | kind      kind ∈ {5=寄存器/立即数, 0=常量句柄, 1=前跳, 4=后跳, 2=proto引用}
```

`nD` 中的 `V==0/7/1/4/2` 分派即按 kind 解出操作数：`7→T[l]=A`（明值）、`1→T[l]=l+A`（前跳目标）、`4→c:QT(A,l,T)` 即 `T[l]=l-A`（后跳目标）、`0→常量表 x[5][A]`（惰性句柄）、`2→proto 引用`。

### 5.3 执行核心：`sD` 里的 `T[53]`（主解释循环工厂）

`sD`（81.5KB）先用若干小状态机把运行时全部装好，然后定义：

```lua
T[53] = function(Y, z)                    -- Y=根 proto, z=代码表(或由 Y[1..11] 的 SoA 列)
  local x, s, q, X = …                    -- x=opcode 列, s=PC/栈索引, q=返回地址栈, X=寄存器表
  Z = function(...)                       -- 程序闭包本体（被 T[29]=coroutine.wrap 包裹）
    …
    repeat
      local k = x[s]                      -- ★ 取指：SoA opcode 列按 PC 取
      if k < 76 then                      -- ★ 频率加权二叉比较树分派
        if k < 38 then
          if k < 19 then
            if k < 9 then
              if not (k < 4) then
                if not (k >= 6) then
                  if k == 5 then …        -- 叶子：opcode handler（内联）
```

- **SoA 布局**：opcode 独立成列 `x[s]`，操作数/寄存器/常量分列（`Y[1..11]`），与本仓库 `VM-SoA-实验报告.md` 描述的 Luraph §3.2 形态完全一致；
- **分派树**：按 opcode 频次加权的平衡比较树（枢轴 76/38/19/9/4/6…），demo 程序命中 **37 个叶子**，opcode id ∈ {5,8,10,15,…,144,147}——**id 稀疏且超出 Luau v14 原生 0..93 范围，说明 id 经过重排/扩域**（逐构建或逐 canonical 固定映射，本样本内一致）；
- handler 内联完成寄存器读写、`q/s` 返回栈（CALL/RETURN）、闭包创建（`op50` 类，README 已知 `DUPCLOSURE` 语义差异）、SETLIST（`PD`）、upvalue 等；
- `T[54]`（`mT→_T→CD`）是**单步执行**入口，供特殊路径复用；`T[50]`/`T[51]`/`T[52]` 为 vararg/参数转发助手（`T[52]=function(...)`、`T[4]=select`）。

### 5.4 运行时别名/槽位表（部分还原）

| 槽位 | 内容 | 装配者 |
|---|---|---|
| `T[2]` / `T[39]` | `type` / `tostring` | `o` / `Y` |
| `T[4]` | `select` | `V` |
| `T[16]` | 2^32（u32 模数） | `c` |
| `T[27]` | 2^53（浮点整数边界） | `a` |
| `T[31]` | `readstring` | `T` |
| `T[36]` | `coroutine.wrap` | `U` |
| `H[9]/H[10]` | 读取位置 / `readu8` | `c` |
| `H[11]` | 0..255 `string.char` 查表（`D`×256） | `K`/`U` |
| `H[16]/H[40]/H[37]` | 2^32 / 2^31 / 2^52 | `c`/`rT`/`d` |
| `H[24]/H[26]` | 8 参递归 unpacker / 快速 unpack | `l` |
| `H[33]/H[34]` | `bxor` / 解码暂存 | `i` |
| `H[38]/H[45]/H[46]/H[47]/H[48]` | read8闭包 / u64 / varint / word / readf32+4 | `d`/`OT`/`HT`/`HT`/`pT` |
| `H[30]` | 数字键 bit32 间接表 | `QD`/`MD` |

---

## 六、交叉验证与动态验证

### 6.1 与编码器侧（luraph_replica）的对照

| vm.lua 中观察到 | 复刻侧定义 | 结论 |
|---|---|---|
| `-51309 / -1746 / -7821` 各 1 处 | `CANON_MAGIC = {const, proto, instr}` | ✅ 一致 |
| `(payload<<3)|kind`，nD 按 kind 解码 | `compiler.lua`: `((r+1)<<3)|5` 等，kind {5,0,1,4,2} | ✅ 一致 |
| SD 按字节 101/223/180 分派 | `container.lua`: `\101`=i4, `\223`=i64, `\180`=str | ✅ 一致 |
| fD/bD 字符串解密 | `0xB1 0x09` 头 + 256B keystream XOR | ✅ 一致 |
| `x[s]` SoA opcode 列 + 加权二叉树 | README §instruction encoding / 本仓库 VM-SoA 报告 §3.2 | ✅ 一致 |
| chunk(buffer)→闭包→`(...)` 调用 | README entry-forms `return(function...)()(...)` / `return({...}):M()(...)` | ✅ 一致 |

### 6.2 端到端执行（最强证据）

9 个容器全部跑通（细节见 [`动态验证.md`](vm.lua_拆分/动态验证.md)）：

- **canonical**：`demo.bc` + 原样 vm.lua → fib/元方法/协程/gmatch/浮点格式化输出全对；
- **8 个 per-build 容器**：按 `derive_magic(seed)` 替换 vm.lua 中唯一一处三个魔数后，`02_loops_closures`、`05_pcall_coroutines`、`06_varargs_floats_binary`、`08_locals_250`、4 个 print 样本 **8/8 与 expected 逐字节一致**（覆盖循环闭包、pcall 协程、变参/浮点/二进制串/字符串插值、250 局部变量）。

插桩统计（demo）：**231,862 次方法调用、122/165 字段被执行、最大深度 15**；热点集中在 varint（`MT/jT` 31.8k）、边界检查（`sT` 45.9k）、取指对齐（`RT` 22.9k）、操作数解码（`nD` 11.5k）。

---

## 七、攻击面评估（这份 VM 有多强 / 哪里漏）

| # | 观察 | 攻击者收益 |
|---|---|---|
| 1 | 165 字段**平铺一张表**，无嵌套封装 | 结构白给，逐字段拆解零阻力（本报告即证明） |
| 2 | 30 个别名**直接可读**（`bit32.rrotate` 等），5 个字符串一次转义解码即还原 | 库语义全部公开 |
| 3 | 状态机 = **trampoline/worker 配对 + 32 个五位魔数**，单后继链为主 | 纯静态可还原语句顺序（与 `.scratch/sm/REPORT.md` 对 Prometheus 的结论同型） |
| 4 | MBA 谓词全部由 9 常量 `I` + 恒真比较构成，结果缓存在大数字槽 | **常量折叠即可全部消掉**（插桩显示运行期全退化为常量） |
| 5 | 46 个 <120B 函数 + 2 个空函数 + 恒真死分支 | 1/3 是填充，自动剪枝容易 |
| 6 | SoA opcode 列 + 按频次加权的比较树 | 运行期 dump 后按 VM-SoA §5.2 的笨启发式即可 100% 还原指令流 |
| 7 | 每产物 `--poly`（rename/shuffle/dead/renumber + magic）| 同一 VM 每次构建都不同，**canonical vm.lua 只是参考实现**；逐样本需先按 `derive_magic` 对齐三魔数 |
| 8 | 无 payload：vm.lua 只是解释器，需配套容器 buffer | 单独拿到 vm.lua 不会泄漏被保护程序；但本仓库 `LJ.zip` 内有 9 个可复现容器 |

**结论**：vm.lua 是一个**结构清晰、混淆密度高但可完全还原**的寄存器式 SoA 虚拟机。它的强度来自「每构建多态」而不是算法黑盒；对持有 canonical 源 + 容器格式定义的攻击者（本仓库现状），从零完整逆向到本报告级别的成本约是：解析器 1 个（~600 行）+ 插桩驱动 1 个（~100 行）+ 若干小时的静态阅读。

---

## 八、附录

### 8.1 复现命令

```bash
# 1) 解析拆分（Python3，解析器已随附）
python3 vm.lua_拆分/tools/luaparse.py vm.lua /tmp/out
#    → /tmp/out/{fields/×165, inventory.txt}

# 2) canonical 端到端（vm + demo 容器内嵌，直接跑）
环境/toolchains/bin/luau vm.lua_拆分/tools/e2e_demo.lua
#    预期输出：fib: 1,1,2,... / meta add: 42 / words: 9 … / co: 42 ×2 …

# 3) 全量插桩（调用计数 + 首次使用顺序 + 热点 Top45）
环境/toolchains/bin/luau vm.lua_拆分/tools/drive2.lua

# 4) per-build 容器：按 derive_magic(seed) 替换 vm.lua 中唯一一处 51309/1746/7821
#    const = 52309 + seed%30000; proto = 1946 + (seed>>3)%3000; instr = 8121 + (seed>>7)%12000
#    （8 个样本的 expected 输出见 tools/expected2_*.txt）
```

### 8.2 关键数字速查

```
文件        48,084 B / 0 换行 / md5 4efc7691522ae317cfd9b40a0079f7eb
打包        make_blob = "LPH>" .. a85_encode(lz_encode(data))；载荷 85,540 B
            (vm 48,084 + demo容器 37,456) → 单文件 protected 52,422 B
字段        165 = 128 func + 21 index + 9 name + 5 str + 1 nil + 1 table
函数        151（顶层128 + 嵌套23）；空函数 2（BD/OD）；<120B 的 46 个
CFF         for区间45 / repeat43 / while39 / if572 / 空then92 / 复合赋值38 / continue104
魔数        状态码32个（1394…60759）；容器魔数 51309/1746/7821（各出现1次）
常量        I = {47568,1797373223,2792561356,617704678,1353565783,
                 2986305573,3498639716,1306693932,2669237199}
opcode      demo 命中37个叶子，id稀疏 ∈ {5,8,…,147}（超出原生0..93 → 经重排）
动态        231,862 次调用 / 122字段 / 深度15；e2e 9/9 通过
```

### 8.3 产物清单

```
vm.lua_研究报告.md          本报告
vm.lua_拆分/00_索引.md      字段构成/别名表/初始化链/CFF统计/魔数表
vm.lua_拆分/01_全览_格式化.lua  165 字段格式化全览（7,324 行）
vm.lua_拆分/fields/         000~164 单字段文件 ×165
vm.lua_拆分/inventory.tsv   机器可读统计
vm.lua_拆分/strings_raw.txt 5 个混淆字符串原始字面量
vm.lua_拆分/动态验证.md     插桩调用图/热点/9 容器端到端结果
vm.lua_拆分/tools/          luaparse.py（解析器）、e2e_demo.lua / drive2.lua（可直接 luau 运行）、expected2_*.txt
```
