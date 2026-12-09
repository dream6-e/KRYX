# envlog —— 通用 Lua/Luau 环境记录器

动态记录混淆脚本运行期间的「环境行为」：它读了哪些全局、调用了哪些外部对象、边界上的副作用、
回调注册与触发、错误传播链。用于反调试/反篡改样本的动态剖析，**不依赖任何特定混淆器**。

## 设计边界

- C++ 宿主层插桩（不是 Lua 层 hook，后者可被 `debug.sethook` 清掉且不通用）。
- 脚本的全局环境被替换为「环境代理表」：读 → `__index` 记录并返回包装器/代理/原始值；
  写 → `__newindex` 记录。原始全局表只读保留，语义与 stock 一致。
- 外部世界（Roblox 的 `game`、executor 的 `hookfunction` 等）实体化为**代理对象**；
  代理的索引/调用都会被记录。
- 真实副作用不会发生：网络、`Kick`、`Shutdown` 等都落到代理上，无任何真实效果。
- **代理驻留（interning）**：同一路径的代理永远返回同一 userdata（如 `game.workspace == game.workspace`
  为真），对应真实宿主对象的身份语义。
- **代理 operator 为真值 userdata 语义**：`==` 为引用相等，算术/取负/拼接/比较/迭代/取长一律
  报错（真实 userdata 无这些元方法）——避免样本用「假环境才会有的行为」识破记录器。
- **`getfenv()`/`getgenv()`/`getrenv()` 返回「快照」普通表**：包含全部原始全局
  （包装器值与 `_ENV` 读取结果一致、引用共享）+ Roblox 生态根对象 + mock，
  支持 `pairs`/`next` 原始迭代（stock 语义，反调试样本常用迭代环境表做校验和）；
  `_G`/`_ENV` 自引用。快照键集合是**构建时**的静态副本；脚本运行期新定义的全局
  （mock 的 `BrickColor=`/`game=`/… 或样本自己 `X=`）不在键集里，但其**读**经由
  元表 `__index` 回退到活体环境完整读路径（与直接读全局同一身份、同 mock/vivify、
  同 `GET_GLOBAL` 记录）——`getfenv(0).BrickColor` 可用（2026-12-09 修复，见下）。
  注意：`rawget(快照, key)` 仍按静态键集返回 nil；迭代（pairs/next）只看到构建时键集。

## 构建与运行

```sh
make            # 输出 ./envlog，需要 Environment/vendor/luau-0.735 完整源码
./envlog [选项] <样本.lua>
```

### 画像（persona）

| 画像 | 含义 |
|---|---|
| （默认）stock | 与 stock `luau` CLI 逐字节一致：未知全局一律 nil，executor API 不存在 |
| `--roblox` | Roblox 画像：`game`/`workspace`/`Instance`/`task`/`hookfunction`/… 实体化为代理；`getgenv()` 返回可迭代快照 |
| `--autovivify` | 所有未知全局都实体化为代理（捕获最多，可能触发蜜罐） |

### Mock 画像（用户显式指定，全程记录）

`--mock 名字=值`（可多次），优先级最高（仅次于脚本自己写入环境的键；覆盖预置画像）：

```
--mock game=false          假值
--mock Enum=nil            nil（同 stock）
--mock name=num:1.5        数值 1.5
--mock name=str:文本        字符串
--mock name=fn:false       可调用 mock，永远返回 false
--mock name=fn:num:2.5     可调用 mock，永远返回 2.5
--mock name=obj            真值+可索引+可 __namecall，但**不可裸调用**的对象代理（auto-vivify：任意键都造出真值子代理——**非真实 Roblox 语义，仅用于对照实验**）
--mock name=obj:成员1,成员2,fn:方法1,…
                           严格对象（nil 模式）：白名单成员返回子代理；
                           白名单外成员返回 nil（记录 GET_PROP … => <nil member>）
                           成员名前缀 `fn:` 表示该成员是**函数**（与真实 Roblox 一致：`type(game.GetService)=="function"`；本样本不强制依赖该类型）
--mock name=objx:成员1,成员2,fn:方法1,…
                           严格对象（error 模式）：白名单外成员**报错**
                           "X is not a valid member of <self>"（真实 Roblox Instance 的行为）
```

**嵌套 / 类型化 mock（2026-12-05 新增）**：成员的值可以是任意值规格（递归，深度 ≤16）。
两种等价写法：

```
--mock 'game=objx(Workspace,fn:GetService=>obj)'   括号式：成员列表内联
--mock 'game=objx:fn:GetService,Workspace'         冒号式（与旧写法一致）
--mock 'game=objx:fn:GetService=>obj,fn:HttpGet'   fn 成员可带固定返回值：
                           fn:名字=>值规格（值规格 = num:/str:/bool:/fn:/obj/objx…，可再嵌套）
--mock 'game=objx:fn:GetService=>match(Players=>objx(LocalPlayer=>objx(UserId=>num:1234567)),*=>obj)'
                           match：按**调用参数**分派返回对象（fn 成员独有）
                           规则 `参数模式=>值规格`，`*` 为兜底；均不匹配且无 `*` → nil
```

- `obj`/`objx` 的值可以带括号内联成员表（`objx(成员1,fn:f=>str:s,…)`），也可以不带（`objx` 裸写 = 无成员）。
- **成员名**不能含空白与 `,()=>`；`str:` 值不能含 `,()`（需要时用多次 `--mock` 或拆分）。
- `fn:名字=>值规格`：该成员是函数，调用时**忽略参数**，固定返回值规格对应的对象。
- `match(…)`（仅作 `fn:` 成员的返回值）：调用时按实参渲染串匹配规则——
  规则左侧（参数模式）按去掉引号后的字面量，在实参的渲染串中以 `"模式"`（带引号、大小写敏感）子串查找；
  命中即返回该规则的值规格对应的对象；`*` 规则为兜底；都不命中 → 返回 nil。
  match 返回对象按命中规则 `子路径[模式]` 驻留（同名服务多次 GetService 返回同一身份）。
- **驻留**：同一路径的 obj 代理全局驻留（`game.GetService(game,"Players") == game.GetService(game,"Players")`）；
  match 分支按规则区分驻留键。
- **严格 `objx` 下每个被访问成员必须逐级列出**（未列 → 报错/nil）：
  例如 `game=objx:fn:GetService=>match(Players=>objx(LocalPlayer=>objx(UserId=>num:1234567)))` 之后
  `game.GetService(game,"Players").LocalPlayer.UserId` 才能得到 `1234567`，
  而 `game.Workspace.Name` 会因白名单外成员报错。

常用完整画像（探针闭环 + 回调链路，用于 1.lua 实战）：

```sh
./envlog --roblox --http-response /tmp/fake_payload.lua \
  --mock 'game=objx:fn:GetService=>match(Players=>objx(LocalPlayer=>objx(UserId=>num:1234567,Name=>str:LocalPlayer,DisplayName=>str:LocalPlayer,AccountAge=>num:1)),UserInputService=>obj,RunService=>obj,Workspace=>objx(Name=>str:Workspace),*=>obj),fn:HttpGet,HttpGet,Workspace' \
  --mock 'Enum=objx:Material,Font,Tokens,FontStyle' \
  out-1.lua
```
（`UserInputService`/`RunService` 用 `obj`：payload 会 `game:GetService("UserInputService").JumpRequest:Connect(fn)` /
`…RunService.Heartbeat:Connect(fn)`，`obj` 的 auto-vivify 让 `JumpRequest`/`Heartbeat` 都是可 Connect 的子代理。）

**关键事实（1.lua 实战得出）**：真实 Roblox 中，读取 Instance 的**不存在成员会直接报错**
（如 `game.Foo` → `Foo is not a valid member of DataModel`），而不是返回 nil 或一个假对象。
反调试样本会专门写「伪造属性名」探针（如 `Enum.tLKlFfCtZKgYF`）：
- 返回真值（auto-vivify）→ 判定环境为假 → 自毁（`table overflow`）；
- 返回 nil（`obj:`）→ `pcall` 成功返回 `true` → 同样判定为假 → 自毁；
- **报错**（`objx:`）→ `pcall` 返回 `false` → 与真实 Roblox 一致 → 通过。

命中时记录 `MOCK` 事件；函数型 mock 每次调用记录 `MOCK name(args) => v`。

### 其他选项 / 环境变量

```
--fuel SEC      看门狗时限（默认 15）；超时抛 `envlog: execution budget exceeded`
                （疑似死循环反调试），每个自动触发的回调独立计时
--http-response FILE
                伪造 HTTP(S) 响应：`game:HttpGet` / `HttpPost` 等（以线程路径 `.httpget/.httppost` 结尾判定）
                返回该文件内容而不是代理——样本随后把“远程脚本”交给 loadstring/load，
                记录器完整记录 LOADSTRING 并可用 ENVLOG_DUMP=path 落盘完整“源码”。
                注意：落盘的是**注入的假内容**，真实远端载荷离线无法获得（也不应执行）。
                命中时记录 HTTP_GET 事件；配合 --verbose 可看完整 URL
--verbose       记录属性读取/算术等高噪音事件；表参数浅展开（≤6 键，如 SendNotification 的配置表）
--jsonl PATH    JSONL 事件日志（默认 ./envlog.jsonl；--no-jsonl 关闭）
--no-callbacks  不自动触发作为参数传入的闭包（Connect/spawn 风格回调）
--no-wrap       禁用所有边界包装器（裸奔模式，仅用于排查）
--debug-hooks   合成 debug.sethook/gethook（record-only，永不触发 hook；默认缺省，见“debug / os 库”章节）
ENVLOG_DEBUG=1  出错时向 stderr 转储调用栈+局部变量+upvalue+表内容（Roblox 反调试定位利器）
ENVLOG_DUMP_LOCALS=1  额外把 >400B 的局部字符串落盘到 /tmp/local-*-*.bin
ENVLOG_DUMP=路径 把传给 loadstring/load 的完整源码落盘
ENVLOG_NOWRAP=1 同 --no-wrap
```

## debug / os 库（2026-12-05 完善）

股票 Luau 的 `debug` 只有 `info`/`traceback`、`os` 只有 `clock/date/difftime/time`。
记录器现在补齐 **Lua 5.1 / 执行器生态常见表面**，全部可记录、无真实副作用：

### debug（缺失成员由记录器直接实现）

| 成员 | 语义 |
|---|---|
| `getinfo([thread,] f\|level [, what])` | **真实 VM 栈帧信息**（`lua_getinfo`），默认 `what="flnSu"`；表字段 `source/short_src/linedefined/lastlinedefined/what/currentline/nups/name/namewhat/func`；越界 level 返回 nil（5.1 同为 nil） |
| `getlocal([thread,] level, n)` | 真实局部变量（`lua_getlocal`），返回 `name, value`；越界 level 按 5.1 抛错（pcall 可捕获） |
| `setlocal([thread,] level, n, value)` | 真实写局部，返回变量名；越界 level 抛错 |
| `getupvalue(f, n)` / `setupvalue(f, n, v)` | 真实 upvalue（`lua_getupvalue/lua_setupvalue`）；**C 函数的 upvalue 不可见**，与 5.1 一致返回 0 个值 |
| `getregistry()` | 返回**空哑表**（真实 registry 含记录器内部状态，不外泄），记录 DEBUG_GETREGISTRY |
| `getmetatable` / `setmetatable` | **无视 `__metatable`**（5.1 语义），记录 DEBUG_GETMETATABLE / DEBUG_SETMETATABLE |
| `debug.debug()` | no-op（未进入交互控制台、不阻塞），记录 DEBUG_DEBUG |
| `traceback` / `info` | 保留原始实现 + 包装记录（DEBUG_TRACEBACK / DEBUG_INFO） |
| `sethook` / `gethook` | **默认缺省（nil）**，与股票 Luau / 执行器一致；仅 `--debug-hooks` 时合成，记录 DEBUG_SETHOOK / DEBUG_GETHOOK，**永不派发 hook**（Luau VM 无 hook 回调链）——对含 sethook 完整性自检的反调试样本会改变其分支选择（实测 print.obfuscated.lua 自旋死循环），故默认关闭 |

- `getinfo/getlocal/setlocal` 的 level 语义与 5.1 对齐（level 0 = 调用 `debug.*` 的 C 帧本身，1 = 调用者）；
  `what` 不支持 `L`（activelines，Luau 无概念），`S` 被翻译为 Luau 的 `s`；
  `lastlinedefined` Luau 不提供，近似为 `linedefined`；`namewhat` Luau 不区分，固定 `""`。

### os（缺失成员合成）

| 成员 | 语义 |
|---|---|
| `getenv(name)` | 恒返回 **nil**（绝不泄露宿主机环境变量），记录 OS 事件 |
| `exit([code [, close]])` | **blocked**：记录 OS `os.exit(...)`，不终止进程、不退出解释器 |
| `setlocale(...)` | 恒返回 `"C"`，记录 OS |
| `tmpname()` | 返回固定假路径 `/tmp/envlog-fake-tmpname`（不触碰文件系统），记录 OS |
| `tmpfile()` | 返回 nil + `"operation blocked by envlog"`，记录 OS |
| `remove(path)` / `rename(a, b)` | 返回 false + `"operation blocked by envlog"`（不删除/重命名文件），记录 OS |
| `time` / `clock` / `date` / `difftime` | 原始实现 + 包装记录（OS 事件） |

### `_ENV` 与 `getfenv()` 快照身份一致（修复）

此前 `_ENV.debug` / `_ENV.os` 返回**原始**库表（无包装、无记录），而 `getfenv()` 快照返回包装表，
`_ENV.debug == getfenv().debug` 为 false，且样本经由 `_ENV` 调用的 debug/os 流量全部不被记录。
现已统一：`_ENV.debug`/`_ENV.os` 与快照返回**同一包装表**（内含全部合成成员）。

**与 stock luau 的口径差异（有意为之）**：stock 画像的 `debug` 现在比真实 stock luau 多出上述成员
（样本用 `debug.getinfo ~= nil` 探测会得到 true）。已验证 `print.obfuscated.lua` stdout 与
vendored stock luau **逐字节一致**、`lph-hi.lua`（Luraph）与 Voltils 样本行为不变、
`out-1.lua` 仍在 `game:HttpGet(...)` 明文 URL 处正常截获。

### `getfenv()` 快照读取脚本态全局（2026-12-09 修复）

此前快照是构建时一次性打包的普通表，**脚本运行期新定义的全局**（mock 的
`BrickColor=`/`game=`/`task=`… 或样本自己 `X=`）不在键集里，`getfenv(0).BrickColor` 读到
nil——导致含 `getfenv(0)` 环境探测的样本（cen26.3.lua）在 `nil.palette` 处被 pcall 截获并
改写为 `CTN:unknown:` 错误。

现改为：快照缺失键（rawget 未命中）经元表 `__index` **回退到活体环境完整读路径**
（环境代理 → 原始全局包装器 → mock / 合成 debug/os/require / vivify），读取结果与直接读该
全局**身份一致**（同一对象、同 `GET_GLOBAL` 记录），`getfenv(0).BrickColor` 现在可用。
迭代（pairs/next/rawget）仍只看到构建时键集（有意保留，stock live env 的键集差异为可接受
偏差）。`ENVLOG_E_MISS=1` 仍可切回「只记录 + 返回 nil」的旧诊断行为。驱动验证：cen26.3
样本越过 `nil.palette` 后进入无网络/无 URL/无 loadstring 的 CPU 自旋段（fuel 60/150 均在
108,832 事件处零增长耗尽），修复未引入任何新外部行为。

## 事件类型（» 行 / JSONL kind）

`GET_GLOBAL / SET_GLOBAL / CALL / PROXYCALL / NAMECALL / CALLBACK_FIRE / CALLBACK_ERROR /
PCALL / XPALL / PRINT / WARN / ERROR / RET / MOCK / LOADSTRING / LOAD / REQUIRE / GETFENV /
SETFENV / GETMETATABLE / SETMETATABLE / RAWOP / OS / COLLECTGARBAGE / FUEL_EXCEEDED / DONE /
ASSIGN / GLB_GET / HTTP_GET /
DEBUG_INFO / DEBUG_GETINFO / DEBUG_GETLOCAL / DEBUG_SETLOCAL / DEBUG_GETUPVALUE /
DEBUG_SETUPVALUE / DEBUG_GETREGISTRY / DEBUG_GETMETATABLE / DEBUG_SETMETATABLE /
DEBUG_DEBUG（--debug-hooks 时另有 DEBUG_SETHOOK / DEBUG_GETHOOK）`
（仅 `--verbose`：`GET_PROP / LEN / ARITH / ARITH_ERR / CONCAT / CONCAT_ERR / EQ / TOSTRING /
ITERATE / ITERATE_ERR`）

## 已知限制（重要）

1. **快路径全局流量不可见**：写入环境表的全局键、命中缓存槽位的读写走 VM 快路径，
   绕过 `__index/__newindex`，记录器看不到这部分流量（打印/去重保真受此影响；
   `print.obfuscated.lua` 输出与 stock 逐字节一致已验证）。
2. **`pairs`/`ipairs` 不可代理化**（Luau 内置硬编码 `checktype(TTABLE)`，无元方法），
   对代理调用会按 stock 语义报错——这是保真行为，不要「修」。
3. **`getfenv()` 是快照不是 live env**：对快照写入不会回流到 `_ENV` 与 `_ENV` 的全局键的值
   （stock 语义差异）。迭代与键集（含 Roblox 根对象与 mock）是保真的；**读**快照里缺失的键
   会回退到活体环境（等价于直接读该全局）——唯一例外是 `rawget`（只读静态键集）。
4. **`objx:` 成员错误的措辞是自定义的**（`X is not a valid member of Y`），真实 Roblox
   的精确措辞可能不同；样本若比对错误字符串会失效（1.lua 不比对，它只用 pcall 真假）。
5. **Roblox 专有类型名未区分**：`typeof(game)=="Instance"` 不可用（stock 无 `typeof`），
   `type(game)=="userdata"`（与 Luau 一致）。
6. **load-time import 解析**（`LOP_GETIMPORT`，在 `luau_load` 内部执行，读原始全局表）不可见。
7. 无网络：`game:HttpGet` 等需要真实响应的载荷无法跑完（也不应伪造）。
8. vendored VM 有若干 `env-gated`（仅 `ENVLOG_DEBUG=1`）stderr 诊断：
   `ltable.cpp` 溢出点打印 `setarrayvector/setnodevector/resize` 请求尺寸；
   `ldebug.cpp` 在 `luaG_runerror` 现场转储栈/局部/upvalue/表内容（调用栈层级上限 16，表项上限 24）。
9. 代理驻留缓存无上限（单次录制场景可接受）。

## 对样本的实测结论

### `print.obfuscated.lua`（KRYX 混淆器）—— 完全通过
stdout 与 stock `luau` **逐字节一致**，exit 0，3133+ 事件。

### `main 分支 1.lua`（91 Obfuscator，Roblox 脚本，含反调试）—— **已完整模拟并跑出载荷**

**样本性质**：中文「请加上前缀」水印提示脚本（StarterGui 系统通知），无网络、无外传、无 Kick/Shutdown。
嵌入完整的 SHA-256 + AES 风格解码器与自定义字节码 VM（~31 KB 载荷）。

运行命令（全部通过）：

```sh
./envlog --roblox \
  --mock 'game=objx:workspace,fn:GetService,fn:FindService,fn:FindFirstChild' \
  --mock 'Enum=objx:Material,Font' \
  /tmp/1.lua
# exit=0, status=0, 78 事件（DONE 口径；--verbose 时 100 事件）
```

实际触发的副作用（唯一）：

```
game.GetService(game, "StarterGui")
game.GetService(game, "StarterGui").SetCore(…, "SendNotification",
  {Duration=2, Text="缺少部分", Title="请加上前缀", Icon="rbxassetid://137804208686559"})
```

**仿真所需的探针答案（每个都是样本用 `pcall`/比较进行的环境校验，缺一即走自毁分支）**：

| 探针 | 真实 Roblox 答案 | 记录器如何提供 |
|---|---|---|
| `type(game)` / `type(Enum)` | `"userdata"` | 代理为 userdata ✓ |
| `pcall(game)` / `pcall(Enum)` | 失败 `attempt to call a userdata value` | `objx:` 对象无 `__call` ✓ |
| `#game` | 报错（Instance 不支持 `__len`） | `__len` 抛出同语义错误 ✓ |
| `game.workspace` | 存在（truthy） | 白名单成员 ✓ |
| `game.GetService` | 存在且 `type=="function"` | `fn:` 前缀返回真函数 ✓ |
| `Enum.Material` / `Enum.Font` | 存在（truthy） | 白名单成员 ✓ |
| `game.tLKlFfCtZKgYF` / `Enum.tLKlFfCtZKgYF`（伪造名） | **报错** `tLKlFfCtZKgYF is not a valid member of …` | `objx:` 白名单外成员报错 ✓ |
| `getfenv()` 迭代 | 完整环境（pairs 可迭代） | 快照普通表 ✓（键集=构建时；读缺失键回退活体环境） |
| `type(game.GetService)` | `"function"` | `fn:` 前缀 ✓（类型对齐，非破解关键） |

**错误路径对照（层层剥开）**：
- stock 画像：`/tmp/1.lua:2: attempt to index nil with 'GetService'`，exit 1（与 stock 逐事件一致）。
- `--mock game=false Enum=false`：同 stock（确认探针为 `game`/`Enum` 真值分支）。
- `--mock game=obj Enum=obj`（auto-vivify）：进入正规路径并解出第一层，死在
  `attempt to index nil with 'find'`——样本用伪造属性名探测到 auto-vivify 代理的存在。
- `obj:`（白名单外返回 nil）：解到更深层（GetService 之后的阶段），仍被同一探针以
  `pcall → true+nil` 判定为假环境 → `table overflow` 自毁（**1,163,129,420**，确定性常量）。
- **`objx:`（白名单外报错）→ 全部探针通过 → 解码完整载荷并执行（exit 0）**。
- 细节：`#game` 静默返回 0 也会导致解码偏置（已修复为报错）；错误消息措辞（Instance/userdata）不影响结果；
  代理身份不驻留会让 `workspace == workspace` 为 false（已修复为驻留）。

**结论**：`1.lua` 的反调试设计为「环境指纹 → 解码密钥」：所有探针答案共同决定载荷密钥流，
任何一位答错，解密出自洽但损坏的字节流，最终在 VM 里执行到
`table.create(1163129420)` 触发 Luau `table overflow` 自毁。本记录器能
**仅凭环境仿真、不改动样本一个字节**，稳定复现并通过全部探针，拿到完整载荷。

### `out-1.lua`（MoonVeil Obfuscator v1.4.5，Roblox 下载器）—— **已解码出下载 URL**

**样本性质**：内置 SHA-256 + AES 风格解码器与第二层载荷（与 `1.lua` 同类手法、不同混淆器）。
反调试探针与 1.lua 高度一致，末尾经 `game:HttpGet(...)` 拉取远程脚本并 `loadstring` 执行——
典型 **下载执行（download-and-execute）** 模式。

运行（解码成功执行到下载点为止；**不会**发起任何网络请求）：

```sh
./envlog --roblox \
  --mock 'game=objx:fn:GetService,fn:HttpGet,HttpGet,Workspace' \
  --mock 'Enum=objx:Material,Font,Tokens,FontStyle' \
  ../out-1.lua
```

**捕获到的唯一外部调用（IoC）**：

```
CALL  game.HttpGet(game, "hxxps://raw.githubusercontent[.]com/454244513/WindUIFix/refs/heads/main/main.lua")
```

（完整 URL 以运行日志为准；该地址为第三方仓库，**本记录器不会也不应访问它**，
载荷内容未知，视为可疑。处置建议：在 GitHub 侧举报/移除该仓库或至少勿访问。）

之后样本对 `loadstring(<HttpGet 结果>)` 调用——mock 返回代理，`loadstring: string expected`，
记录在此终止。**远程脚本从未被下载或执行**。

**环境指纹探针（与真实 Roblox 的答案对照）**：

| 探针 | 真实 Roblox | mock 配置 |
|---|---|---|
| `#game` | 报错（userdata 无 `__len`） | 代理 `__len` 抛错 ✓ |
| `game.<随机伪造名>`（如 `game.dpdWLEbRT_fSlvuFCWtB`） | 报错 not a valid member | `objx:` 白名单外报错 ✓ |
| `game()` / `Enum()` | 报错（userdata 不可调用） | obj/objx 对象不可裸调用 ✓ |
| `game.GetService` | 存在且为 function | `fn:GetService` ✓（probe 必须，缺了会卡在 “GetService is not a valid member”） |
| `Enum.Material` / `Enum.Font` | 存在 | 白名单 ✓ |

任何一位答错 → 解密密钥错位 → `table overflow`（Luau MAXSIZE 保护，自毁，deterministic）。
探针全部答对 → 密钥流自洽，明文 URL 出现在 `game.HttpGet(...)` 的参数里。

**远端载荷现状（2026-12-05 实测）**：`raw.githubusercontent.com` 出站 TLS 被中断（000/SSL_ERROR_SYSCALL）；
`api.github.com`、`codeload.github.com`、`github.com 网页` 对 `454244513/WindUIFix` 一律 404
（仓库已不存在 / 已下架），`gh` 与 GraphQL 同样 Not Found。**真实 main.lua 当前不可获取**。

**`--http-response` 假请求实验（2026-12-04 新增能力）**：
注入自写假载荷（stub GUI library）后，完整走完下载→loadstring→执行链路：

```sh
ENVLOG_DUMP=/tmp/dump.lua \
  ./envlog --roblox --http-response /path/to/fake_payload.lua \
  --mock 'game=objx:fn:GetService,fn:HttpGet,HttpGet,Workspace' \
  --mock 'Enum=objx:Material,Font,Tokens,FontStyle' \
  out-1.lua
# HTTP_GET 事件记录明文 URL；loadstring 收到注入正文；ENVLOG_DUMP 落盘（与注入文件逐字节一致）；
# 假载荷被真实执行（PRINT/SET_GLOBAL 事件可见）
```

**捕获到的样本行为链（fake 环境下）**：`payload.CreateWindow(config{…})` →
`EditOpenButton` → `Tag` → `Section`×2 → `Section.Tab`×2 → `SelectTab(win, 1)` →
`Section.Tab.Section` → `Paragraph` → `game.GetService(game, "Players")` →
`….LocalPlayer.UserId` → 拼接 `"rbxthumb://type=AvatarHeadShot&id=<UserId>"`（本地玩家头像 URL，
疑似 GUI 中展示头像/绑定账号）。

**roblox 画像补全（2026-12-05 新增，Voltils 样本绕过实战）**：
- `typeof(x)`：代理按路径推断 Roblox 类名（`GetMouseLocation`→Vector2、`Vector3/CFrame/Ray/…`），其余 userdata→`Instance`；
- `task` 真实表：`wait(n)`（pump 帧事件后返回 n）、`spawn/defer/delay/cancel`（登记回调，收尾触发一次）；
- **帧事件泵（PUMP）**：`task.wait` 时对已 `:Connect` 的 `RenderStepped/Heartbeat/Stepped` 闭包泉涌 deltaTime=0.016
  （预算 48 次；`isFrameEvent` 按 owner 串匹配）——Voltils 用“帧是否推进”做环境判定；
- `warn`（记录 WARN 事件）、`newcclosure`（返回本体）、`isexecutorclosure/islclosure` → true、
  `iscclosure` → false、`is_synapse_function` → false、`getthreadidentity` → 2、`crypt.base64encode/decode`；
- `ENVLOG_E_MISS=1`：诊断开关，只记录 `getfenv()` 快照缺失键（`E_MISS` 事件）并返回 nil（定位外部依赖缺口用）。**默认（不设此开关）**快照缺失键回退到活体环境完整读路径（与直接读全局一致），不返回 nil。

**Voltils 样本实录（2026-12-05，用户确认源码 `print(67)`）**：stock 早退（GetService）；
`--roblox` 依次死在 `game.HttpGet`（需 function 型）→ `RenderStepped` 未泵帧 → `MouseLocation is not Vector2`
→ 三扇门逐一用上述能力+类型化 mock 推开，最终 **`PRINT print(67)`，DONE status=0，零外联/零 loadstring**，
判定样本即为 `print(67)` 的混淆壳。

**`--no-exec`（只报错不运行，2026-12-05 新增）**：`loadstring`/`load` 收到源码后只记录、
`ENVLOG_DUMP` 落盘，然后按 stock 编译失败语义返回 `nil, err`（**不编译、不执行**）。
配合 `--http-response` 即可“记录源码但绝不运行载荷”：

```sh
ENVLOG_DUMP=/tmp/dump.lua ./envlog --roblox --no-exec --http-response /path/to/payload.lua \
  --mock 'game=objx:…' --mock 'Enum=objx:Material,Font,Tokens,FontStyle' out-1.lua
# → HTTP_GET 事件记录明文 URL；ENVLOG_DUMP 文件与注入内容逐字节一致；载荷零执行（无 PRINT/GUI 事件）
```
（不带 `--no-exec` 时，`--http-response` 注入的内容会像旧流程一样被 loadstring **真实执行**。）

**链路闭环（2026-12-05，match mock 之后）**：`HttpGet` → `loadstring` → `CreateWindow` → `EditOpenButton` → `Tag`
→ `Section`×2 → `Tab`×2 → `SelectTab(win, 1)` → `Paragraph` → `GetService("Players")` →
`LocalPlayer.UserId` → 拼接 `"rbxthumb://type=AvatarHeadShot&id=1234567"`。
假载荷随后连接 `UserInputService.JumpRequest:Connect(fn)` 与 `RunService.Heartbeat:Connect(fn)`
（无限跳跃 / 修改移速），Connect 调用全部成功（`--http-response` + 回调触发模式下可见
`CALLBACK_FIRE`、INVOKE 链与 `Disconnect`），最终 `DONE status=0`（exit 0，约 795 事件）。

**已知残留（pcall 吞掉、加载器自探针，与真实 Roblox 行为无关）**：
`game.dpdWLEbRT_fSlvuFCWtB` / `Enum.dpdWLEbRT_fSlvuFCWtB`（混淆器随机成员名探针，期望报错）、
`attempt to call a userdata value`、`attempt to get length of a userdata value`（加载器多密钥重试，第 3 把失败后放弃）。

**match mock 之后**：上述画像让 `game:GetService("Players")` 返回 `UserId=1234567` 的类型化子 mock，
AvatarHeadShot 头像 URL 成功拼出，回调链路（JumpRequest/Heartbeat）无 "not a valid member" 报错。

**各配置结果对照**：

| 配置 | 结果 |
|---|---|
| stock / 默认画像 | `attempt to index nil with 'HttpGet'`（与 stock luau 一致） |
| `--roblox`（无 mock） | 探针答错 → 解码出字节垃圾 → `table overflow` 自毁 |
| `--roblox --mock game=objx:fn:HttpGet` | GetService 探针缺失 → 自毁 |
| `--roblox --mock game=objx:fn:GetService,fn:HttpGet,… --mock Enum=objx:Material,Font,Tokens,FontStyle` | **全部探针通过 → 明文 URL 暴露，exit 1（loadstring 拦截处终止）** |

## 文件

### `傀儡.lua`（Roblox 外挂，反调试前奏）
stock：第 6 行 `hookfunction` 为 nil 直接死。
`--roblox`：完整记录反调试前奏（`hookfunction` ×2、`isfunctionhooked` ×2、
`restorefunction`），样本自身判定环境被篡改 → 走自毁分支
（`shit()` → `pcall(Kick)` + `pcall(game.Shutdown)`），57 事件，exit 0。

## `urldrain.py`（模块：混淆 Lua 网址提取器，2026-12-05）

**只做一件事**：运行样本 → 拦截 `loadstring`/`load` 与 `game:HttpGet` 等的数据源 → 提取网址并打印。
**绝不发起任何网络请求**（不访问/下载/校验目标）；默认 defang 输出（`hxxps://x[.]com/`），`--raw` 原样打印。

```sh
./urldrain.py ../out-1.lua -- --roblox \
  --mock 'game=objx:…' --mock 'Enum=objx:Material,Font,Tokens,FontStyle'
# → [http-call] hxxps://raw[.]githubusercontent[.]com/454244513/WindUIFix/refs/heads/main/main[.]lua
```

- 提取来源：`[http-call]`（HttpGet 等调用参数）、`[loadstring-body]`（loadstring 正文落盘，含第二阶段内嵌 URL）、`[output]`（样本 print 的 URL）、`[trace]`（其余日志行）；同一 URL 按 `http-call > loadstring-body > output > trace` 优先级去重。
- 默认 roblox 画像；`--stock` 切 stock；`--` 之后的参数**逐字透传**给 envlog（mock / --http-response / --no-exec 等）；不附加画像参数时自动加 `--roblox`。
- 退出码：0=提取到 ≥1 条；1=未找到（样本早夭/正文无 URL）；2=用法或环境错误。`ENVLOG_DUMP` 写入临时目录、结束即删。

## 文件

- `envlog.cpp` — 全部实现（单文件）
- `urldrain.py` — 网址提取器模块（调用 envlog，仅解析日志，不联网）
- `Makefile` — 构建（使用 `Environment/vendor/luau-0.735` 完整源码）
- `envlog.jsonl` — 最近一次运行的事件日志（gitignore）
