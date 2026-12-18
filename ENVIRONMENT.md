# 环境部署说明（Prom-Rust / Lua 5.1 / Luau / Rust）

本仓库里已经完成两件事：

1. 把 <https://github.com/prostone4/Prometheus-Rust> 的**全部内容**复制进 `Prometheus-Rust/`
   （源码 `src/`、示例 `out/`、素材 `assets/`、预编译 Windows 程序 `leakD-rs.exe`、README）。
2. 用仓库自带 `环境.zip` 里的 Lua 5.1 / Luau 运行时 + 通过 npm 安装的 Rust 1.88.0，
   把这份 Rust 源码**在本沙箱里编译成功并跑通**（6 个预设 × 2 个目标 × 4 个测试脚本，48/48 通过）。

---

## 1. 目录结构

```
KRYX/
├── 环境/                                  # 由 环境.zip 解压（脚本 + 运行时 + 源码）
│   ├── toolchains/bin/
│   │   ├── lua5.1        Lua 5.1.5        (204KB, 可执行)
│   │   ├── luac5.1       Lua 5.1.5 编译器
│   │   ├── luau          Luau 0.735 运行器（带 --obf-runtime-version）
│   │   └── luau-compile  Luau 0.735 编译器
│   ├── tools/
│   │   ├── bootstrap-rust.sh            # 用 npm 装固定版 Rust 1.88.0
│   │   ├── build-reference-tools.sh     # 从 vendor 源码重编 lua5.1 / luau
│   │   └── luau_runner_main.cpp
│   ├── vendor/{lua-5.1.5, luau-0.735}   # 上面两个运行时对应的源码
│   └── .toolchains/rust-1.88.0/         # ← 部署时生成的 Rust 工具链（已 gitignore）
├── Prometheus-Rust/                       # 复制进来的 Prom-Rust 项目
│   ├── src/                               # cargo workspace: prom-core + prom-cli
│   │   ├── Cargo.toml                     # 仅在文件末尾追加了 [patch.crates-io]
│   │   ├── Cargo.lock / Cargo.lock.upstream
│   │   └── target/release/leakD-rs        # ← 编译产物（已 gitignore）
│   ├── vendor/                            # 离线依赖（见 vendor/README.md）
│   ├── tests/fixtures/                    # primes / closures / matrix / state_machine
│   ├── scripts/env.sh                     # source 它即可拿到工具链
│   └── scripts/verify.sh                  # 一键：编译 + 48 项对比测试
└── ENVIRONMENT.md                         # 本文件
```

> 说明：`leakD-rs.exe` 是 Windows PE 程序（`MZ` 开头），在 Linux 沙箱里无法直接运行，
> 所以这里是从源码重新编译出 Linux 版 `src/target/release/leakD-rs`。

---

## 2. 怎么用

```bash
source Prometheus-Rust/scripts/env.sh      # 把 rustc/cargo/lua5.1/luau 加进 PATH

# 混淆（和上游 CLI 完全一致）
Prometheus-Rust/src/target/release/leakD-rs \
    --preset Strong --seed 42 --Lua51 \
    --out out.lua input.lua

# 运行结果
lua5.1 out.lua        # Lua 5.1 目标
luau   out.luau       # Luau 目标（--LuaU）
```

`--preset` 可选：`Minify` `Weak` `Cff` `Vmify` `Medium` `Strong`。
CLI 其它参数：`--Lua51/--LuaU`、`--pretty`、`--source-map`、`--nocolors`、`--seed`、
`--config`、`--version`、`--help`。

---

## 3. 环境版本（已验证）

| 组件 | 版本 | 来源 |
|---|---|---|
| rustc / cargo | 1.88.0 (6b00bc388 / 873a06493) | npm `@rustbin/{rustc,rust-std,cargo,rustfmt}-1.88.0-x86_64-unknown-linux-gnu` |
| Lua | 5.1.5（PUC-Rio） | `环境/toolchains/bin/lua5.1`（`环境/vendor/lua-5.1.5`） |
| Luau | 0.735 | `环境/toolchains/bin/luau`、`luau-compile` |
| 系统 | Debian 12, x86_64, gcc 12.2, glibc 2.36 | 沙箱自带 |

---

## 4. 部署步骤（可复现）

```bash
# 1) 解压环境包（zip 里文件名是 UTF-8，用 python 解压可避免乱码/丢失权限位）
python3 - <<'EOF'
import zipfile, os
z = zipfile.ZipFile('环境.zip')
for i in z.infolist():
    n = i.filename
    if not i.flag_bits & 0x800:
        n = n.encode('cp437').decode('utf-8')
    p = os.path.join('.', n)
    if n.endswith('/'):
        os.makedirs(p, exist_ok=True); continue
    os.makedirs(os.path.dirname(p), exist_ok=True)
    open(p, 'wb').write(z.read(i))
    os.chmod(p, (i.external_attr >> 16) & 0o777 or 0o644)
EOF
chmod +x 环境/toolchains/bin/*        # zip 没存权限位，需要补

# 2) 安装固定版 Rust 1.88.0（走 npm，不需要 crates.io / static.rust-lang.org）
bash 环境/tools/bootstrap-rust.sh     # 默认装到 环境/.toolchains/rust-1.88.0

# 3) 编译 Prom-Rust（离线）
source Prometheus-Rust/scripts/env.sh
cd Prometheus-Rust/src && cargo build --release --offline
```

第 3 步之所以能离线成功，是因为 `Prometheus-Rust/vendor/` 里放了 `rand` /
`rand_core` / `rand_chacha` / `ppv-lite86` 的上游源码和一个 std 版 `stacker` 替代，
并在 `src/Cargo.toml` 末尾用 `[patch.crates-io]` 接上。详见
`Prometheus-Rust/vendor/README.md`。

> 本沙箱的出网白名单只有 github / npm / pypi，`crates.io` 与 `static.crates.io` 不可达
> （`curl https://static.crates.io/...` 直接 TLS 断连），所以不能走常规 `cargo build`。
> 被替换的只有 `stacker`（原版依赖 `psm` 的汇编 + `cc` 构建链，离线拿不到）；
> 它只是"用更大的栈执行闭包"，替代实现用 `std::thread::scope` + `stack_size` 完成同样的事。
> RNG 部分用的是**原封不动的上游源码**，所以同一个 `--seed` 结果完全可复现（已逐字节验证）。

---

## 5. 验证结果

```bash
$ bash Prometheus-Rust/scripts/verify.sh
fixture          preset   target    result detail
---------------------------------------------------------------
closures         Strong   Lua51     ok    212753 bytes
closures         Strong   LuaU      ok    219804 bytes
matrix           Strong   Lua51     ok    237618 bytes
primes           Strong   LuaU      ok    178588 bytes
state_machine    Medium   Lua51     ok    143692 bytes
...
---------------------------------------------------------------
passed=48 failed=0
```

即：4 个测试脚本（筛法+递归、闭包/上值/可变参数、矩阵、状态机）× 6 个预设
（Minify / Weak / Cff / Vmify / Medium / Strong）× 2 个目标（Lua51 / LuaU）
= 48 组，全部"混淆后的输出与原始脚本输出一致"，并在对应运行时上无报错跑完。

额外检查：

* `--seed 42` 连跑两次输出逐字节相同（可复现）。
* 上游示例 `out/script.lua` 用 `--preset Strong --seed 42` 混淆后，
  `lua5.1` 与 `luau` 都输出 `deobf baby ez `（与上游 README 一致）。
* 与上游仓库对比：`src/` 里的 `.rs` 源码、`out/`、`assets/`、README 均**未改动**，
  唯一改动是 `src/Cargo.toml` 末尾新增的 `[patch.crates-io]` 段（外加新增的
  `vendor/`、`tests/`、`scripts/`）。

---

## 6. 备注

* `环境/.toolchains/rust-1.88.0` 约 560 MB（`libLLVM.so` + `librustc_driver` 占大头），
  已加入 `.gitignore`，不进版本库；需要时用 `环境/tools/bootstrap-rust.sh` 一条命令重装（约 16 秒）。
* `环境/vendor/`（Lua / Luau 源码，6 MB）保留，方便用
  `环境/tools/build-reference-tools.sh` 就地重编运行时。
* Luau 的 `luau-compile --binary` 输出的是 Luau 字节码，`luau` 解释器只吃源码，
  所以验证脚本直接用 `luau file.lua`。

---

## 7. 水印 / 品牌名改写（LeakD → Prometheus0x5b）

上游 Prom-Rust 产物里带 LeakD 的品牌串，本仓库已全部改名为 **Prometheus0x5b**（只改字符串，混淆逻辑一行未动）：

| 位置 | 改前 | 改后 |
|---|---|---|
| 输出文件头（每个产物必带，`prom-cli/src/main.rs`） | `-- obfuscated by PrometheusRust leakd.fr` | `-- obfuscated by Prometheus0x5b` |
| `Watermark` 默认文案（`steps/watermark.rs`、`watermark_check.rs`） | `This Script is Part of the LeakD Obfuscator by levno-710` | `This Script is Part of the Prometheus0x5b Obfuscator` |
| 运行时符号前缀（VM / 行号 shim，`pipeline.rs`、`vm/runtime.rs`、`lex.rs`、`ast.rs`、`bind.rs`） | `__leakD_*` | `__Prometheus0x5b_*` |
| source map 虚拟源（`ast.rs`） | `leakD-internal://<标签>/<n>` | `Prometheus0x5b-internal://<标签>/<n>` |
| CLI 日志前缀 / 版本接口（`prom-cli/src/main.rs`） | `LEAKD:` / `LEAKD_LUA_VERSION` | `PROMETHEUS0X5B:` / `PROMETHEUS0X5B_LUA_VERSION` |
| CLI 标题与用法 | `LeakD Lua CLI` / `leakD-lua` | `Prometheus0x5b CLI` / `Prometheus0x5b` |

改后实测：

```console
$ leakD-rs --preset Strong --seed 42 --Lua51 --out out.lua examples/medium/input.lua
PROMETHEUS0X5B: Applying Obfuscation Pipeline to examples/medium/input.lua ...
$ head -1 out.lua
-- obfuscated by Prometheus0x5b
$ grep -o "__Prometheus0x5b_[A-Za-z_]*" out.lua | sort -u
__Prometheus0x5b_line_state
__Prometheus0x5b_map_error
$ lua5.1 out.lua
deobf baby ez
```

`Prometheus-Rust/scripts/verify.sh` 复跑仍然 **48/48 通过**；`examples/medium/` 的产物已按新名字重新生成
（体积 78,976 → 79,012 B，因为前缀变长；哈希同步更新）。

没有改动、仍然保留的东西：

* **二进制/包名**：`prom-cli` 构建出的可执行文件依旧叫 `leakD-rs`，`cargo` 包名 `prom-core` / `prom-cli` 不变
  （改了会连带影响 `scripts/*.sh` 和文档里的路径）。需要的话可以一并改名。
* **源码里的历史注释**（如 `ported from src/leakD/tokenizer.lua`）：只是出处说明，不会出现在产物里。
* **上游样例** `Prometheus-Rust/out/script.strong.luau`：那是上游仓库自带的旧产物，保留原样以便对照。

---

## 8. 最外层包装：newproxy 表键 + `setfenv` 环境注入 + 库函数短名

`WrapInFunction` 以前只会生成 `return(function(...) … end)(...)`，而且一旦树里出现
`pcall`+`coroutine`（VM 运行时必然有）就直接退化成 `flatten_dispatch`、压根不包装。
现在生成的是这种形态（真实产物，`examples/medium/`，为便于阅读加了换行）：

```lua
local p = newproxy()
return (({ [p] = function(...) <整段代码，库名已改成短名> end;
          a  = function(f)
                 return function(g)
                   setfenv(f[p], setmetatable(g, {__index = _G}))
                   return function(...) return f[p](...) end
                 end
               end
       }):a())({ L = _G, J = assert, D = coroutine, T = debug, ... })(...)
```

读法从右往左：

1. `{[p]=…, a=…}` 是状态表：整段代码存在 **userdata 键** `p`（`newproxy()`）下，
   一个 helper 存在**字符串键** `a` 下。
2. `:a()` 是方法调用，等价于 `t.a(t)` —— 把表自身作为第一个参数传进去（就是 helper 的 `f`）。
3. helper 收到 `f` 后返回一个函数；它再接收环境表 `g`（就是最后那个 `{…=…}`），
   执行 `setfenv(f[p], setmetatable(g, {__index = _G}))`，把**代码函数的运行环境**换成这张表。
4. 返回真正的调用器 `function(...) return f[p](...) end`，最后用 `(...)` 调起来。

也就是说：入口不再是顶格的函数字面量，而藏在一张表里、键还是 userdata；
代码函数跑在一张**只放了它要用的库函数**的环境表里，而且那张表用的是**短名**。

### 库函数短名（`ShortLibraryNames`，默认开）

写包装的最后一步会把「代码里只读的全局」改成随机 1–2 字母短名，并在环境表里
`短名 = 真函数`：

```lua
-- 原代码                          -- 产物
print(x)                           h(x)                          -- 环境表 h = print
string.rep("a", 3)                 W.rep("a", 3)                 -- W = string
pcall(f)                           H(f)                          -- H = pcall
```

* 短名来自 `Names` 生成器同一套 1–2 字母表（默认 `Letters`），由 seed 决定顺序。
* 短名会避开：树里所有已有标识符、所有全局名、以及 `_G["x"]` 里出现过的名字 ——
  否则新短名可能把某个全局引用**捕获**成另一个东西。
* **脚本自己赋值的全局不改名**（`counter = 0`、`function f() end`、`class X`）：
  它们保持原名、也不进环境表，所以重新赋值、按名读取、和未混淆时的行为一致。
  只读的库全局也是同理——只要脚本里出现过 `print = …`，`print` 就不会被改名。
* `--config` 里给 `WrapInFunction` 加 `{"ShortLibraryNames": false}` 可以关掉这一步。
* 环境表仍然挂 `__index = _G`：VM 运行时有一部分库名是直接在字节码数据里按字符串查的，
  不经过 AST，改不到，靠这条兜底；注入表则负责把"代码用到的库"变成短名。
* `setfenv` 的固有语义（不是这次改出来的）：脚本自己的全局现在活在这张环境表里，
  所以**宿主的 `_G` 看不到它们**；编译类预设（Cff/VM）本来就用 `rawset` 写环境表，也一样。
  另外 Luau 的 `_G` 是只读视图，所以这里没有用 `__newindex` 写穿到 `_G`（会直接报错）。

### 和你给的写法的差异（原样照抄会跑不起来）

你给的是
`local a=newproxy(); return ({[a]=function(...)代码 end; a=function(_) return function(...) setfenv(_[a],_) return _[a](...) end end}):a()({变量名=所有要用的库函数})(...)`。
三处要改：

1. **`a = function` 是字符串键**：`({…, a=…})` 里的 `a` 和 `[a]`（userdata 键）不是同一个键，
   这是对的、也正是靠它把 helper 藏起来；但 `:a()` 查找的就是字符串键 `"a"`，
   所以产物里会留下明文 `a` —— 这是这套写法的固定指纹，已在文档里说明。
2. **环境表传错了位置**：`function(_) … setfenv(_[a], _)` 里的 `_` 是**表本身**，
   而 `({库函数})` 是传给下一层 `function(...)` 的变参，`setfenv` 拿到的环境里根本没有库函数，
   代码里的 `string`/`table`/`pcall` 全是 `nil`。必须像上面这样多套一层：
   `function(f) return function(env) setfenv(f[a], env) … end end`，把环境表收进 `env`。
3. **要补 `__index = _G`**：一旦换了环境，代码里所有全局都得在这张表里。
   AST 能列出来的已经全部注入了，但 VM 运行时的库名是从字节码数据里现查的、不经过 AST，
   所以再加 `setmetatable(env, {__index = _G})` 兜底。

另外 `setfenv`/`getfenv` 是 **Lua 5.1 专有**：本仓库的 `环境/toolchains/bin/lua5.1`（5.1.5）
和 `luau`（0.735 的 CLI，带兼容层）都有，实测两目标都通过；
但 **Roblox 的 Luau 已经删掉 `setfenv`**，要搬进 Roblox 得换成别的方案
（例如把库表作为参数显式传进被包装函数，而不是靠 `setfenv`）。

### 顺带的两处调整（否则这个包装在 Medium/Strong 里看不到）

1. **Medium 预设**里把 `WrapInFunction` 从中间挪到**最后一步**（Strong 本来就是最后），
   包装才是"最外层"；否则后面的 `Cff` 会把它编进状态机。
2. `WrapInFunction` 的"跳过包装"守卫收窄为：**只有在树还没被 Vmify/Cff 编译过**、
   且用户脚本自己用了 `pcall/xpcall` + `coroutine` 时才跳过。VM 运行时里的
   `pcall`/`coroutine` 属于生成代码，不再触发跳过。

实测（`examples/medium/input.lua`，seed 42，Lua51）：

| 预设 | newproxy 单元素表（第 9 项） | setfenv 形态 | 现在的短名形态 |
|---|---:|---:|---:|
| Weak | 22,460 B | 22,937 B | 22,902 B |
| Medium | 77,714 B | 78,191 B | 78,067 B |
| Strong | 104,686 B | 105,163 B | 105,122 B |
| Minify / Cff / Vmify | — | 不变 | 这几个预设本来就没有 `WrapInFunction` |

`Prometheus-Rust/scripts/verify.sh` 仍然 **48/48 通过**（Lua 5.1 与 Luau 都实测，
`luau` 同样有 `newproxy`/`setfenv`）；`examples/medium/` 的产物已按新包装重新生成。

另外用一个"全局变量 + 闭包 + 元表 + coroutine + pcall + 字符串格式化"的脚本做了
6 预设 × 2 目标的差分测试，输出与未混淆版本逐字节一致（`_G` 自省和 Luau 只读标准库
这两类差异在未混淆版本上同样存在）。

## 9. 变量名生成器：1–2 个随机大小写字母（默认 `Letters`）

新增 `NameGenerator = "Letters"` 并设为预设/默认值（`names.rs`、`presets.rs`、`pipeline.rs`）：

* 名字只由字母组成，**不可能出现数字**：先是 52 个单字母（`a`…`Z`，大小写混合、顺序由 seed 打乱），
  然后是 52×52 个双字母；只有在同一作用域超过 2756 个局部变量时才会退化到 3 个字母（实测远达不到）。
* `do`/`if`/`in`/`or` 这类 1–2 字母关键字会被关键词表挡掉。
* 原有的 `Mangled` / `MangledShuffled` / `Number` / `Il` / `Confuse` 仍在，可用 `--config` 的
  `"NameGenerator"` 选回。

顺带修掉两处"漏网"的带数字/长名字（都是上游就有的）：

| 位置 | 问题 | 处理 |
|---|---|---|
| `steps/anti_tamper.rs` 的反篡改模板 | `l1, l2 = l2, l1` 里的 `l1`/`l2` 从没声明，是**全局变量**，不会被重命名（所以产物里能看到 `l1`/`l2`） | 模板里补 `local l1, l2;`，现在会跟着重命名成单字母 |
| `vm/runtime.rs` | `__Prometheus0x5b_map_error` 引用了**在它后面才声明的** `local chunkSource`，所以实际引用的是全局 `nil`（错误提示里拼字符串会炸），名字也不会被重命名 | 把 `local chunkSource = …` 提到 `map_error` 之前：现在是正常的局部变量/upvalue，会被重命名成单字母，错误路径也顺带修好了 |

**全局名遮蔽保护**：短名字更容易和脚本里用到的全局变量撞名（`p`、`v`、`i` 之类），
所以重命名时会把整棵树里出现的 `Kind::Global` / `AssignGlobal` 名字收集起来当禁名表，
保证不会用同名局部变量把某个全局引用"捕获"掉。

**变量复用**：本来就是按作用域分配、每个作用域从头开始取名字，只有"被内层闭包真正捕获的外层变量"
才加入禁名表，所以兄弟/嵌套作用域会复用同一批短名。实测（`closures.lua`，Medium）：
305 处 `local`/参数只用了 45 个不同名字，复用比 **6.78×**。

实测（`examples/medium/input.lua`，seed 42，Lua51）：

| 预设 | 改前 | 改后 |
|---|---:|---:|
| Minify | 321 B | 321 B |
| Cff / Vmify | 18,363 B | 18,353 B |
| Weak | 22,469 B | 22,460 B |
| Medium | 79,069 B | 77,714 B |
| Strong | 99,698 B | 104,686 B |

产物里现在**没有任何带数字的标识符**（除了有意保留的水印名 `__Prometheus0x5b_*`），
剩下长度 >2 的标识符只有 Lua 关键字、标准库全局名和 `s:sub` / `table.concat` 这种字段名。
`Prometheus-Rust/scripts/verify.sh` 仍然 **48/48 通过**（Lua 5.1 + Luau），同 seed 仍逐字节可复现。

> 第 11 项又把最外层包装换成了 `newproxy` + `setfenv` 环境注入 + 库函数短名的形态（见第 8 节），
> 所以当时 `Weak` / `Medium` / `Strong` 是 **22,902 / 39,758 / 46,802 B**（数字见第 11 节；
> 指令流加密后又变成 24,332 / 41,799 / 48,917 B，见第 13 节）。

---

## 10. 语句分隔符：空格 → `;`

`unparse.rs` 的 `block()` 以前是这样把同一个 block 里的语句拼起来的：能省就省空白，
省不掉就补一个空格（`local a=1 local b=2`），只有下一条语句以 `(` 开头时才补一个 `;`
（否则会被读成上一条的调用）。现在改成**每条语句自己用 `;` 收尾**：

```lua
-- 之前
local E=1 local o=2 E=E+o local t={}t.x=E print(E,o)
-- 现在
local E=1;local o=2;E=E+o;local t={};t.x=E;print(E,o);
```

规则：

* 非 pretty、非行号模式：每条语句后面补 `;`，**block 里最后一条不补**（后面没有语句），
  语句之间不再产生任何空白。因为上一条已经以 `;` 结尾，`(` 开头的那条再也不会被误读成调用，
  原来那个"前置 `;`"的特判也就不需要了。
* `--pretty`：保持原来的风格（每条语句 `;` 结尾 + 语句之间换行），只是不会再多出空行。
* 行号模式（`CoordinateMode` / line script）：语句之间仍然换行，同时每条也用 `;` 收尾。
* 想回到旧格式：配置里加 `"Semicolons": false`（`Config.semicolons`，默认 `true`），
  会走原来的空白分隔逻辑（含 `(` 前置 `;` 的特判）。
* `;` 只加在**语句之间**，不会出现在表达式、参数、表构造器里；`return` / `break` 作为
  最后一条语句时不带 `;`，Lua 5.1 与 Luau 都接受。

代价是体积略增（每条语句 1 字节）：`examples/medium/input.lua`、seed 42、Lua51 下
Minify 321 → 323 B、Cff/Vmify 18,353 → 18,485 B、Weak 22,733 → 22,902 B、
Medium 77,832 → 78,067 B、Strong 104,897 → 105,122 B。

`Prometheus-Rust/scripts/verify.sh` 仍然 **48/48 通过**（Lua 5.1 + Luau）；
另外用一个覆盖 `if/elseif/else`、`while`、`repeat`、`for in`、方法调用、可变参数、
`..`/一元负号/数字字面量贴邻、`(...)` 打头语句的脚本做了 5 预设 × 2 目标的差分测试，
输出与未混淆版本完全一致。

---

## 11. 数字常量：紧凑表示（hex 大小写随机 + 科学计数位移）

`NumbersToExpressions` 以前是把数字拆成算术表达式（`(a-b)+c`、`lhs%rhs`），递归 15 层。
在真实产物上量下来这笔钱花得很不值：

| 产物（`examples/medium/input.lua`，seed 42，Lua51） | 有这一步 | 去掉这一步 | 这一步的开销 |
|---|---:|---:|---:|
| Medium | 78,067 B | 38,186 B | +39,881 B（51%） |
| Strong | 105,122 B | 45,234 B | +59,888 B（57%） |

而那 2,350 个字面量只有 295 个不同值，平均长度 2.13 字符（`0` 出现 437 次、`1` 436 次），
**给"结构性小数字"付 2 倍体积换不到任何强度**——常量折叠一遍就还原。

现在默认换成 **`Mode = "compact"`（方案 A）**，规则：

* 整数且 `|v| ≤ 2^53` → **按 `HexChance`（默认 0.5）掷硬币**：命中写成 `0x…`，没命中保持十进制。
  hex 里 **`x` 与每个 A–F 字母的大小写都分别随机**（`0x2A` / `0X2a` / `0x6d7Ad`），
  负数是 `-0x…`（一元负号 + hex 字面量，Lua 5.1 与 Luau 都接受）。
  这样产物里是 `0x2A` 和 `42` 混着出现，而不是"每个数字都是 hex"那种一眼可辨的机器痕迹。
* 浮点数 → 科学计数位移：在 `e ∈ [-6,6]` 里挑能精确还原的最短写法（`3.14 → 314e-2`、`1.5 → 15e-1`、`0.1 → 1e-1`）。
* 整数没抽到 hex 时保持十进制，除非位移形式确实更短（`1000 → 1e3`）。
* 其它（`0`、NaN、inf、超范围）→ 原样。
* **每个候选都必须过 `tonumber` 往返校验**，读回来不等于原值就换下一个/退回原样。
* 全部落成 `Num::Raw`，所以产物里就是这些字面量本身，没有额外运算。

新设置（都属于 `NumbersToExpressions`）：

| 设置 | 默认 | 说明 |
|---|---|---|
| `Mode` | `compact` | `compact` = 本节的字面量替换；`expression` = 旧的算术拆解 |
| `MinDigits` | `0` | 少于这么多位十进制的数字保持原样（`3` 就只动 `≥3` 位的） |
| `HexChance` | `0.5` | 整数写成 hex 的概率；`1` = 全部 hex，`0` = 不用 hex |
| `NumberRepresentationMutation` | `false` | 打开后不是在 hex/sci 里挑最短，而是**随机挑一个**（Strong 用来增加形态多样性） |
| `AllowedNumberRepresentations` | `hex, scientific, normal` | 允许的形态 |
| `Threshold` / `InternalThreshold` | `1.0` / `0.2` | 处理概率 / 递归内部概率（后者只在 `expression` 模式有用） |

效果（同 seed 42）：

| 预设 | 数字这一步之前 | 全 hex 版 | 现在（50% hex） |
|---|---:|---:|---:|
| Minify / Cff / Vmify / Weak | 323 / 18,485 / 18,485 / 22,902 B | 不变 | 不变（没有数字混淆） |
| Medium | 78,067 B | 41,373 B | **39,758 B（−49%）** |
| Strong | 105,122 B | 55,672 B | **46,802 B（−55%）** |

实测命中率：199 个整数字面量里 96 个是 hex（48.2%），`0x` 52 次 / `0X` 44 次，
字母大小写混排（`0x5b`、`0X3f`、`0x2B`、`0x3c`）。

产物里的样子：

```lua
local function j(z)if z==0x17D5d then B=e(g[n+0XFDDa]);return nil end end
local p=97629;while p do p=j(p)end
local k=314e-2;local Q=0xfF;local N=-0x2a;local P=0xB664d3
```

### 为什么这么选（两个运行时实测）

候选写法先在 `lua5.1`（5.1.5）和 `luau`（0.735）上逐个验证，能同时用的只有：
hex 字面量（含 `-0x…`、`≤2^53`）、科学计数位移、`tonumber("…")`/`tonumber("*(")`、
`("\42"):byte()`、`#(("a"):rep(n))`。
单目标/不可用的：`bit32.bxor`、`42~0`、`42|0`、`42//1`、`0b1010`（Luau 才有）、
`0x1.5p5`（都不支持）、`0x1p1`（只有 5.1 支持）、`0x1.8`（都不支持）。

长度基准（330 个数的语料，两运行时结果完全一致）：

| 编码 | 平均字符数 | 原文还能被 grep 到 |
|---|---:|---:|
| 十进制原文 | 7.91 | 251/330 |
| `0x…` | 8.79 | **0/330** |
| 科学计数位移 | 8.92 | 118/330 |
| `(a-c)+c`（旧） | 16.7 | 9/330 |
| `lhs%rhs`（旧） | 16.6 | 66/330 |

并且把产物里抽出的 **294 个真实字面量**生成 881 条断言（hex 大写 / 小写 / 科学计数各一份），
两个运行时都是 `checked 881 failed 0`。

`Prometheus-Rust/scripts/verify.sh` 仍然 **48/48 通过**；`examples/medium/` 两个产物已重生成
（41,357 B / 41,883 B），语句分隔符与包装形态都保持不变。

---

## 12. `local x = 1` 有时写成 `local x = (1)`

`unparse.rs` 在输出 `local` 声明时，如果初始化表达式是**字面量**（数字、`nil`、`true`/`false`），
就按 20% 的概率把它括起来：

```lua
local E=1;            -->  local E=(0x1);
local o=nil;          -->  local o=(nil);
local w=true;         -->  local w=(true);
local a,b,c=1,nil,true  -->  local a,b,c=1,(nil),(true);
```

* 概率由 `Config.literal_parens` 控制，JSON 配置里是 `"LiteralParens": 0.2`（`0` 关闭，`1` 全开）。
* 每个初始化表达式**独立**掷骰子，所以多变量声明里可能只有一部分带括号。
* 只作用于字面量；`local x = f()`、`local x = {…}`、`local x = a+b` 不受影响。
* `--pretty` 模式不加，保持可读输出。
* 语义完全不变：`(expr)` 只是把多返回值截断为一个，`(1)`、`(nil)`、`(true)` 都是单值。

代价：每条被选中的声明 +2 字节（`examples/medium/input.lua`、seed 42、Lua51）：

| 预设 | 改前 | 改后 |
|---|---:|---:|
| Medium | 41,357 B | 41,373 B |
| Strong | 55,654 B | 55,672 B |
| Minify / Cff / Vmify / Weak | 不变（这几个产物里没有"字面量初始化"的 local） | — |

实测比例：1000 条 `local x = <数字>` 的脚本，随机种子下命中 195 条（19.5%）；
`verify.sh` 仍然 **48/48 通过**（Lua 5.1 + Luau）。

## 13. 字节码加密：打包 + 非线性链式掩码 + 换表 base64

在此之前，`Vmify` 的字节码是**结构完整的明文**：每条指令落成一个 Lua 表字面量
`{opcodeId, 操作数…}`，`rebuild()` 只拼图不解读，产物里能直接读出整段程序。

现在（`src/prom-core/src/vm/data.rs`）指令流是**一段定宽密文 + 一张元数据表**，
启动时由 `unseal()` 解回指令数组。

### 13.1 编码

每条指令拆成 7 个字段：

| 字段 | 含义 | 基数 |
|---|---|---|
| 1 | opcode（`layout.ids` 打乱后的 id − 1） | 62 |
| 2 | 参数个数 | 5 |
| 3 | 参数类型掩码（哪几个位置是寄存器列表） | 16（该原型没有列表时为 1） |
| 4–7 | 4 个操作数 | `max − min + 1 + 列表个数` |

基数**按每个原型的实际取值范围**算，同时存 `bias`（最小值），小操作数不会被迫占满字节。
`Arg::L`（`Clear`/`ClearS` 的寄存器列表）在掩码位置标记、字段里存下标，列表本体单独存明文小表；
行号不进密文，存成稀疏表 `{pc = line}`。

### 13.2 分组与 lane

字段按顺序累积打包，**每组 ≤ 48 bit**（再高就超出 double 的 53 位整数域）。
每组再切成 **24 bit 的 lane**，尾 lane 只保留实际需要的位数（`4+3` 而不是 `4+4`）：

```
bits = 40  ->  lane1 = 24 bit (4 字符) + lane2 = 16 bit (3 字符) = 7 字符
bits = 18  ->  lane1 = 18 bit (3 字符)                            = 3 字符
```

### 13.3 掩码：64 位非线性链式状态

```
状态 (a, b) 各 32 bit；每处理一个 lane 推进一步

t   = (a·A + b·B + pc·C + lane·E) mod 2^32
lo  = t mod 2^26
sq  = (lo·lo) mod 2^32            ← 平方 = 非线性，位置外推/线性解法全部失效
a   = (sq + b + pc) mod 2^32
b   = (t + a + lane) mod 2^32

mask  = (a·D + b) mod 2^bits       ← 只暴露 64 位状态里的 bits 位
密文  = (lane值 + mask) mod 2^bits
```

* **链式**：每个 lane 的掩码依赖前一个 lane 的完整状态 → 一条已知明文只能定一条方程，无法外推；
* **状态/掩码熵比 64 : 24**：已知一个掩码后仍有 **2^40** 组可能状态（单步就不可枚举），整链初态 **2^64**；
* 所有系数 `A,B,C,D ≤ 2^19`、`E ≤ 2^10`，保证每次乘法与累加 ≤ 2^52，**Lua 5.1 / Luau 逐位一致**（实测往返 0 错）。

### 13.4 密钥不在产物里

7 个参数与初态都由**产物自身**派生，`rebuild` 里零额外开销：

```
s = (字母表字符和·2654435761 + 总密文字符数·40503 + 总指令数·97 + top[2]) mod 2^32
然后连续 7 次 LCG 步进，拆成 A/B/C/D/E/a0/b0
```

`top[2]` 是随机 24 bit 噪声，和其它记录混在一起；字母表本身也是每个产物洗牌。
所以产物里**没有任何一个密钥字面量**，改一个字节 → 密钥变化 → 指令流解不出来（顺带当完整性检查）。

### 13.5 运行期解码

`rebuild()` 先把分片拼回表图，再 `measure()` 数出总字符数/总指令数、`derive()` 出密钥，
然后按 prev-order 逐原型 `unseal()`：

```lua
local b1, b2, b3, b4 = string.byte(text, pos, pos + 3)     -- 一次取 4 个数字，无字符串分配
local e = ((BYT[b1]*64 + BYT[b2])*64 + BYT[b3])*64 + BYT[b4]
local t = (a*A + b*B + pc*C + l*E) % 2^32
local sq = ((t % 2^26) * (t % 2^26)) % 2^32
...
opc[pc] = f[1] + 1                    -- 操作码列（有行号时折成 -(line*65 + op)）
cols[k][pc] = dv + biases[k]          -- 第 k 个操作数写进自己那一列
P[meta] = nil                         -- 元数据用完即删
```

指令在运行期是 **SoA**（结构体数组 → 数组结构体）：`P[code]` 不再是 `{op,a,b,c,d}`
指令表的数组，而是 5 个列数组（操作码 + 四个操作数），列键是每个产物随机生成的 5 个大数。
行号不再单独占一列 —— 它被折进操作码列（负值），`loop()` 里原有的 `opcode < 0` 分支直接解码。
`loop()` 的取指从 `I = code[pc]` / `I[slot]` 换成 `opc[ipc]` / `cb[ipc]`，
**64 个 handler 的语义一行未改**（只用改取指那一行）。实测影响见 §16.3。

### 13.6 抗静态破解（实测对比）

| 攻击 | 旧算法（索引二次掩码） | 现算法（非线性链式） |
|---|---|---|
| 纯密文结构识别 | 掩码是 `pc` 的二次式 → 三阶差分恒为常数，一眼可辨 | 二阶差分随机变化，无多项式结构 |
| 3 条已知明文解方程 | 枚举 `A2∈1..8` 解 `A1`、`A3+seed` → **20000/20000 指令 100% 还原，耗时 0 ms** | 未知数变成 64 bit 状态，**无法闭合** |
| 单步穷举 | 4 个参数 ≈ 2^34 且可代数消元 | **2^40 组状态**（24 bit 掩码 / 64 bit 状态） |
| 整链穷举 | — | **2^64** |
| 密钥字面量 | 由字段键派生，可读源码复算 | 由产物自身派生，产物里没有字面量 |

### 13.7 实测

体积（seed 42，Lua51；输入是一个 12.6 KB 的合成脚本，40 个函数 + 循环 + 表）：

| 预设 | 无指令加密 | 上一版（线性掩码） | 现在（非线性链式） |
|---|---:|---:|---:|
| Vmify | 291,551 B | 122,680 B | **124,320 B**（比无加密 −57%） |
| Medium | 373,543 B | 174,248 B | **177,466 B**（−52%） |
| Strong | 380,387 B | 181,212 B | **184,555 B**（−51%） |

仓库里的小样例（`examples/medium/input.lua`，只有 15 条指令）因为解码器本身变大而略增：

| 预设 | 上一版 | 现在 |
|---|---:|---:|
| Minify | 323 B | 323 B（无 VM） |
| Cff / Vmify | 19,207 B | 22,275 B |
| Weak | 24,332 B | 26,946 B |
| Medium | 41,799 B | 52,433 B（Luau 53,120 B） |
| Strong | 48,917 B | 52,864 B（Luau 53,985 B） |

> 小样例这五行的「现在」列已按**合并上游 V1.1 之后**的版本重新测量（见 §16）；
> 上表 12.6 KB 大样例的数字是合并前的量级参考（样例本体不在仓库里）。

启动（12.6 KB 脚本的 Vmify 产物，Lua 5.1 整份执行）：
**22.8 ms（无加密）→ 18.7 ms（线性掩码）→ 20.6 ms（非线性链式）**，
即加密的代价约 1.9 ms，仍比“明文表记录”版本快。

数字解码改用 `string.byte(text, pos, pos+3)` + 256 项字节表（不再是 `text:sub`），
每指令省下约 0.37 µs，正好抵消状态推进的开销。`verify.sh` **48/48**（Lua 5.1 + Luau）。

### 13.8 局限

* 解码器本体是明文 Lua，读它就能复算密钥 —— 这层天花板只能靠混淆解码器本身（不在本次范围）；
* 24 bit 掩码理论上可做 2^40 级逐级剪枝，只是成本远超一般逆向；
* 解码仍在**启动期**，之后指令数组是明文表，可被 `debug`/改写产物 dump；
* 常量、字符串、寄存器列表、行号仍是可读结构（字符串另有 `EncryptStrings`）。

## 14. 解码器本体混淆（产物层实验）

§13.8 里留的那条天花板——「解码器本体是明文 Lua，读它就能复算密钥」——本轮在**产物层**做了一次验证：
用 `Prometheus-Rust/scripts/decoder_obf.py` 把解码段整段换成手写的脏代码
（字母表十进制转义、垃圾复用名、`while/elseif` 状态机、全十六进制常量、死分支、栈式遍历、
所有遍历一律 `while` + 手写计数器、解码段零 `for`），
加密算法与运行期一字未动。

* 正确性：`lua5.1` / `luau` 输出一致，且**解码出的指令流逐条相同**（小样例 16 条、大样例 4,354 条记录）；
* 体积：Medium 小样例 20,033 → 20,909 B，12.6 KB 大样例 124,320 → 125,198 B（解码段 1,976 → 2,852 B）；
* 耗时：整份执行 18.40 → 19.48 ms（min/21 次，`while` 比数值 `for` 慢约 6%）；
* 静态特征：`2654435761 / 1664525 / 1013904223 / 16777216 / 4294967296 / 7919 / 104729` 命中数 7/7 → 0/7。

细节与局限见 [`Prometheus-Rust/scripts/decoder_obf.md`](Prometheus-Rust/scripts/decoder_obf.md)。
注意：脚本只在 Vmify 类预设（字母表仍是字符串字面量）下可用；`Medium` 及以上会跑 `EncryptStrings`，
字母表进常量数组，脚本会报错退出。混淆器源码本轮**未改**。

## 15. 整包压缩：`Pack`（最后一步）

前面 13、14 两节处理的都是"字节码/解码器"这一层；这一节是**文本层**的最后一步：
把整个产物（VM 字节码字符串、常量数组、扁平化控制流、加密字符串调用点……）一次性
LZMA 压缩 + Ascii85 编码，外面套一个纯 Lua loader，运行期解压后再 `load`。

### 15.1 结构

```
-- obfuscated by Prometheus0x5b
return xpcall(function(...)local U,D,y,f,a,A,E,X,x,m,Q,c,I,L=...;<单行：base85 解码器 + LZMA 解码器 + 载荷>;...;return z(...) end,function(_) return "0x5b   :"..tostring(_) end);
```

整份产物只有两行：一行品牌注释，其余全部在第二行的**单个表达式**里 —— 这是模仿
Luraph 版式做的：Ascii85 载荷不是 `local A=[[…]]` 这样的独立变量，而是直接当
`H(c([==[…]==]))` 的实参内联在解码器表达式中间；解码器里表是 0 基的、
概率表用 `{[0]=1024,...}` 初始化、语句全用 `;` 分隔、没有换行和缩进。
外层套 `xpcall`，错误处理函数把任何运行期错误前缀成 `"0x5b   :"..tostring(err)`。

> **这套外壳的两个副作用**（换形态时接受了）：
> 1. Lua 5.1 的 `xpcall(f, msgh)` **不转发实参**（Luau 会转发），所以里面的 `function(...)`
>    在 5.1 下拿到的是空 vararg —— 脚本作为文件运行时本来就拿不到参数，没影响；
>    但 `loadfile("x.lua")("a")` 这种显式传参的用法，参数在 5.1 下会丢。
> 2. `return xpcall(...)` 把错误当**返回值**，不抛出：载荷损坏或脚本自己报错时
>    进程退出码仍是 0、什么都不打印。想恢复"出错就炸"，改成
>    `local ok,r=xpcall(...); if not ok then error(r,0) end` 即可。

* 容器 = 裸 LZMA1 流（无 13 字节属性头、无长度前缀），整体再走 Ascii85；
  解码端不靠长度前缀，而是靠流尾的 LZMA 结束标记（`posSlot=63` + 26 位直接位全 1 + 4 位对齐全 1，
  合出来的距离正好是 `0xFFFFFFFF`，解码器见到它就停）知道哪里结束；
* Ascii85：5 字符 → 32 位 → 4 字节大端，字母表 `!`..`u`，连续的 0 组写成 `z`
  （与 PostScript 的 `z` 惯例一致），末尾不足 4 字节补零；
* 末尾不足 4 字节的组补零成整组（解码端多解最多 3 个字节，但结束标记已经先到，
  多出来的尾巴不会被读进解压结果）。

### 15.2 编码器（Rust，`prom-core/src/pack/lzma.rs`）

参数与解码器严格对齐的 **LZMA1**：`lc=3, lp=0, pb=0`（与 Luraph 样本一致）、12 状态、长度 2–273、
长度编码 3+3+8 三段、posSlot 6 位 + 低位反序位树 / 高位直接位 + 4 位对齐、
`rep0..rep3`、结束标记。

匹配器是"够用就好"的贪心哈希链（深度 24，窗口 1 MB）：不追求压缩率，
追求解码端成本可控（解码器逐 bit 走 Lua，编码器的优化对体积影响远小于解码速度）。

**独立验证**：产物用 `xz --format=raw --lzma1=lc=3,lp=0,pb=0 -d` 能原样解回来 ——
说明写出来的是真正的 LZMA1 流，不是"自洽但私有"的格式。
`pack::fuzz::fuzz_encoder_matches_xz` 覆盖 13 组语料（空串、单字节、随机噪声、
273 上限长游程、隔空复制的远距离引用、Lua 源码形态文本），逐字节比对 xz 输出。

### 15.3 解码器（Lua，`pack/template.lua`）

* `pb=0` 意味着位置状态恒为 0，解码器里干脆不存 posState（概率表按 0 基下标取）；
* 只做算术：`(R-R%2048)/2048` 代替 `>>11`、`%1`/整数除法代替位运算、bit tree 用前缀索引；
  最大中间值 `(R>>11)*p ≤ 2^32·2^11 = 2^43 < 2^53`，**双精度浮点下精确**，
  所以 Lua 5.1 和 Luau 解出的字节完全一致；
* 双环境兼容：`loadstring or load`、`unpack or table.unpack`、不用 `string.pack`
  也不用 `buffer`（原版 Luraph loader 依赖这两个，只跑 Luau）；
* 输出按 7997 字节分块 `string.char(unpack(...))` 拼接（Lua 5.1 的 C 栈上限）；
* 一个容易踩的坑：range coder 的 `code` 每次补字节都要 `% 2^32`（`v=(v*256+b)%4294967296`），
  否则双精度下多出来的高位会让后面所有 bit 决策错位 —— 这类错误不会报错，只会解出乱码。

### 15.4 实测（`examples/medium` 与 12.6 KB 大样例，seed 42）

| 产物 | 未压缩 | `Medium` | `Packed` |
|------|-------|---------|---------|
| examples/medium（Lua51） | 246 B | 52,433 B | **25,175 B**（-52%） |
| examples/medium（Luau） | 246 B | 53,120 B | **25,505 B**（-52%） |
| 12.6 KB 大样例 | 12,556 B | 177,434 B | **115,955 B**（-35%） |

> examples/medium 两行按当前版本（已合并上游 V1.1）重新生成；「12.6 KB 大样例」两列是合并前的
> 测量值（样例本体不在仓库里），只能作为量级参考 —— 大样例的 Lua 骨架更大，Pack 的压缩率
> 通常比小样例更高。

启动耗时（min/7 次，整份执行）：

| 产物 | Medium | Packed |
|------|--------|--------|
| examples/medium（lua5.1） | 6.8 ms | 38.0 ms |
| 12.6 KB 大样例（lua5.1） | 61.5 ms | 221.0 ms |

也就是说：小产物省一半体积、多 ~30 ms；大产物省三分之一、多 ~159 ms。
（examples/medium 这行是按当前版本重测的，运行期因为平坦化改用返回值式状态机比上一版慢约 35%；
12.6 KB 大样例那一行仍是上一版测量值，样例本体不在仓库里。）
纯 Lua 解压是逐 bit 的，成本随产物线性增长 —— 这与 §13 的字节码解码（20 ms 量级）是两笔独立开销。

### 15.5 装载器加固：`loadstring` 被 hook 时喂垃圾

`Pack` 的 loader 在真正 `load` 之前会先判断"手上这个 `loadstring` 是不是原装"。判据需要的 6 个
库名（`debug` / `rawget` / `getfenv` / `loadstring` / `dump` / `getinfo`）**不在产物里**，而是
**装在压缩载荷的头部**：

```
压缩前的明文 = <名字个数><debug\0rawget\0getfenv\0loadstring\0dump\0getinfo\0><最终源码>
```

于是产物里既没有明文库名、也没有"一串数字拼字符串"那种一眼就看出在藏东西的常量表
（实测 `grep -c 'debug\|rawget\|getfenv\|getinfo'` = **0**），loader 只是多了一段很普通的
"按 NUL 切表头"的代码（约 120 字符），比原来的字节表还省 ~170 字符。`load` 派生出来的
`info`（`getinfo` 的第 4 位起）也靠 `string.sub` 现切，不额外存。

判据和处置都在一行代码里（没有注释、没有换行）：

* **判据**：`debug.info(f,"s")=="[C]"`（Luau）/ `debug.getinfo(f,"S").what=="C"`（5.1），
  外加（5.1 有 `string.dump` 时）`pcall(string.dump,f)` **必须失败** —— C 函数 dump 不了，
  被 Lua 包一层的钩子一定能 dump。
* **发现不可信**：先用 `pcall` 往它嘴里塞两段**必解析失败**的垃圾（`"\27LuaQ"…` 伪字节码
  + 32 个 NUL），再去找原装副本（`rawget(_G,…)` → `rawget(getfenv(0),…)`），每个候选都过同一套判据，
  不可信的也照样喂垃圾。
* **一个都找不到**：**直接返回、不执行**（fail closed）—— 真载荷永远不经过可疑的 `loadstring`。

实测（`lua5.1` 与 `luau` 都验过）：把 chunk 的 `setfenv` 环境换成带假 `loadstring` 的表，
钩子只记录到 11 字节伪字节码 + 32 字节 NUL，载荷仍通过 `getfenv(0)` 的原装函数正常执行；
把 `_G.loadstring` 一起换掉（仅 5.1 可复现，Luau 的 `_G` 只读）则完全不输出内容。

> 局限照旧：判据本身走 `debug`/`string.dump`，这两者被同批替换时判据只会给出"全不可信"→ fail closed；
> C 层 hook（改解释器/预加载 C 模块）判据全过，这条路检测不到。
> 另外 `loadstring or load` 这半句是 loader 本体，永远以明文出现 —— 藏得住判据细节，藏不住
> "这里有个加载器"这件事。

### 15.6 用法

```bash
leakD-rs --preset Packed --seed 42 --nocolors --Lua51 --out out.lua in.lua
```

`Pack` 是**终结阶段**：它不碰 AST，而是在 pipeline 解票（重命名 + 反解析）之后，
对最终文本整包压缩，因此它永远作用于"前面所有步骤的结果"。
自定义配置里把 `Pack` 放在任意位置都可以，实际执行时总在最后。

### 15.7 局限

* **它不是加密**：没有密钥，谁都能解。它只让 `strings`/`grep` 失效、让体积变小；
* 压缩率被自己限制住了：VM 字节码在产物里是 base64/hex 密文（熵接近满），
  LZMA 压不动，能压的只有 Lua 骨架和常量数组 —— 所以大致压到一半（本目录样例 -51%）已经是这类内容的上限；
* 想再降体积，得先把密文改成二进制存放（去掉 base64 的 33% 膨胀），那是另一件事；
* Roblox 沙箱默认禁用 `loadstring`，这层在那种环境下会失效（本项目的验证目标是 Lua 5.1 与 Luau CLI）。

## 16. 合并上游 V1.1（`prostone4/Prometheus-Rust` @ `11ed09f`）

上游在 V1.1 里重写了 VM 的解释器与优化器，这里把它的改动整体合并进来，
**本地已有的步骤和能力一个都没有删**，只在原有基础上做加法。

### 16.1 直接采用上游版本（本地原本与 V1.0 逐字节相同）

`vm/opcodes.rs`、`vm/compiler.rs`、`vm/calls.rs`、`vm/expressions.rs`、
`vm/expressions_tables.rs`、`vm/statements.rs`、`vm/runtime_calls.rs`、
`vm/runtime_dispatch.rs`、`vm/optimize.rs`、`steps/encrypt_strings.rs`。

带来的东西：

* 操作码 61 → **64**：新增 `ForNext`（数值 `for` 的步进/回跳合成一条）、
  `IterNext`（泛型 `for` 的一次迭代）、`AddSub`；
* `optimize.rs` 全量重写（可达性、副作用危险点、`Clear` 合并），指令数明显下降；
* `emit.rs` 新增 `collect_weights`：按回跳深度给每个操作码算权重，
  分派树按权重做最优二叉搜索树（热的 opcode 判断更少）；
* 栈帧从命名字段改成**下标数组** `f[1..5]`（`env / fn / proto / line / native 深度`），
  `env` 改成惰性取（`nativeGetfenv`）；
* `EncryptStrings` 新增 `HoistVmStrings`：把 VM 运行期用到的字符串常量也拉进加密池
  （`Strong` 预设已打开），解密器改用 `setmetatable` 惰性建字符表 + `table.concat`；
* `NumbersToExpressions` 的改进也一并合入：科学计数法取**能精确回读的最短精度**、
  加减/取模的随机量从 `2^20`/`2^24` 缩到 `999`、并且**跳过 VM 运行期子树**
  （原来会把运行期里的数字也改写，白涨体积还增加出错面）。

### 16.2 手工合并（两边都改过的文件）

| 文件 | 保留本地 | 采用上游 |
|---|---|---|
| `vm/layout.rs` | `meta`/`alpha` 字段、`count_key` 负值 | 新增 `line_base`（`ALL.len()+1`）与对应断言 |
| `vm/data.rs` | **V2 指令流加密**（7 字段定宽打包、`groups` 分组、`ALPHA` 换表 base64、`lines` 表） | captures/params 改扁平表（正数 = 局部、负数 = upvalue） |
| `vm/emit.rs` | `data::rebuild(&layout)` | `collect_weights` / `opcode_weights`、`runtime::build(..., &weights)` |
| `vm/runtime.rs` | `__Prometheus0x5b_line_state` / `__Prometheus0x5b_map_error` 改名、`chunkSource` 提前到模板顶部 | 数组式栈帧、惰性 `env`、按权重分派 |
| `steps/mod.rs` | `Pack` 步骤注册 | Cff 分派生成简化 |
| `presets.rs` | 全部自定义预设与参数 | `Strong` 的 `EncryptStrings` 打开 `HoistVmStrings` |

两处必须对齐、否则会静默出错的地方：

* **操作码基数**：V2 打包里首个字段是 `ids[op]-1`，操作码涨到 64 后基数要从 `62` 提到
  `ALL.len()+1`，否则产出的字节码就是乱码（不会报编译错，只在运行时炸）；
* **行号来源**：上游把行号折叠进第 1 个操作数的负值（`-(v + line_base*line)`），
  我们的编码把行号单独放在 `layout.fields.iline` 字段里，所以运行时在 `loop` 里
  每步读一次 `I[iline]` 刷新 `lineState`：语义与上游一致，错误行号不会退化成 1。

### 16.3 合并后的验证

* `cargo build --release --offline`：零 warning；
* `cargo test -p prom-core`：31 passed，仍只有既有的 `num::g_format_basics` 失败（与合并前一致）；
* `verify.sh`（Minify/Weak/Cff/Vmify/Medium/Strong × 4 fixtures × Lua 5.1/Luau）：**48/48**；
* `PRESETS=Packed verify.sh`：**8/8**；
* **VM 指令改成 SoA**：`P[code]` 由「一条指令一张表」变成 5 个列数组（操作码列 + 四个操作数
  列，列键每产物随机，行号折进操作码列存负值）。实测（`VM-SoA-实验报告.md`）：
  运行期常驻内存 −25~28%（2 万条指令 3.57 MB → 2.56 MB）、一次完整 GC 的标记时间 −30%、
  取指 −10%，端到端 −3%~+3%（两种解释器方向不一致，算打平）；
  产物文本 +0.5~1.1%（Medium 54,720 → 55,346 B、Packed 25,615 → 25,745 B；
  之后平坦化的派发树又把这 500 B 左右赚回来，见下一条），
  来自 `handler` 取指从 `I[3]` 变成 `cb[ipc]` 与 `unseal` 多出的建列代码；
* 控制流平坦化的版式已改成「返回值式状态机」：`local function step(o, a, b) ... return <下一状态>, a, b end`
  + `local o = <随机 5 位数>; while o do o, a, b = step(o, a, b) end`；`return` 的实参先打包成
  `{n = select("#", ...), ...}`，整机跑完后用 `unpack(t, 1, t.n)` 还原（函数正常走完不留返回值时
  不还原，保持隐式 `return`）；局部量超过 60 个（Lua 5.1 的 upvalue 上限）时回落到「原地分发」的旧版式；
* 平坦化的二分派发树改成「阈值放表里」：`local t = {<N 个状态值>}`，每个结点比较
  `if X <= t[k] then`，叶子上原来的 `if X == <状态> then ... end` 判等整段删掉 —— 二分下降
  结束时位置已经唯一，这次比较纯属多余，状态直接 `return <下一状态>`。两处都改了：
  「返回值式状态机」（`flatten_method`，主路径）和「原地分发」的回落版（`flatten_method_legacy`）。
  实测 `examples/medium`：Medium 55,346 → 51,924 B（−6.2%）、Strong 55,871 → 52,449 B、
  bench 夹具 67,218 → 63,743 B（−5.2%）。代价是运行时间 **+20%**：每层比较多一次
  「取上值 + 取表项」、每个语句多一次，在计算密集的夹具上是 66.3 → 79.3 ms；纯启动型样例
  感知不到（7.2 → 7.7 ms，其中大部分是解析）。若更看重速度，把阈值换回字面量、只保留
  「删叶子判等」即可拿回全部体积收益且不损失性能 —— 这一步是可逆的取舍，不是硬约束；
  注意 VM 自己的操作码派发（`vm/runtime_dispatch.rs::emit_tree`）还是老形状：
  它的叶子判等同时是 `badop()` 非法操作码的出口，砍掉会改变损坏字节码的行为，这一轮没动；
* 连续收尾的 `end` 也用 `;` 隔开（`end;end;end` 而不是 `end end end`），和语句之间保持一致；
  反篡改失败分支里的空转死循环 `while true do end` 换成了自递归 `local function f() pcall(f); pcall(f) end; pcall(f)`
  （每层再拉两个自己，pcall 吃掉 C 栈溢出，所以进程被占死而不是报错退出；实测 lua5.1/luau 都跑满 5 秒被杀）；
* `examples/medium`（seed 42）：Medium 52,433 B（Luau 53,120 B）、Packed 25,175 B（Luau 25,505 B），
  两个解释器输出都是 `deobf baby ez`。

体积的净效果：VM 运行期因为新指令和权重分派变大（`Cff`/`Vmify`/`Medium` 各涨约 2–3 KB）；
控制流平坦化改成**返回值式状态机**（`while o do o, a, b = step(o, a, b) end`，每个分支
`return <下一状态>, <局部量快照>`）之后，因为每个分支都要把线程化的局部量再写一遍，
`Medium` 从 44,377 B 涨到 54,720 B、`Strong` 从 44,245 B 涨到 55,353 B（约 +23%），
`Pack` 整包压缩后是 25,615 B（-53%）。这是本轮主动换版式付出的体积代价，
换来的是样本那种「状态由返回值携带」的形态：状态号是随机的 5 位数（不是顺序的 1/2/3），
分支按状态值排成二叉比较树，局部量只在分支里被引用、且不被闭包捕获时才进快照；
捕获给闭包的局部量继续留在函数帧里共享（否则闭包会看到过期的副本）。

## 17. 状态机：rank 派发 + 加载期合成的边表（本轮）

上一版把状态号做成随机 5 位数、阈值放进 `t[k]`、叶子 `return <状态字面量>`。问题是
**边本身是字面量**：每个 case 只有一个后继，后继就写在 `return` 里，所以顺着叶子读一遍
就是原始语句顺序（`.scratch/sm/extract.py` 对 `matrix.lua` 的 Medium 产物能完整串出
12/24 台机器、40 个 case；纯静态、零执行）。

这一版换成：

* 派发走 **rank 1..n**（小整数），树直接和字面量边界比较，热路径不再为每层比较读一次阈值表；
* **case 的正文按随机 rank 摆放**（`lcg_perm`：Park–Miller LCG + Fisher–Yates，编译期决定），
  所以「读树的顺序」= rank 顺序 ≠ 源码顺序；
* **边不在产物里**：每个 case 的后继写成 `store[<字面下标>]`，而 `store` 由**加载期**
  一次性算出来（同一套 LCG/FY，在文件顶部的一个 `do` 块里跑一遍，所有机器共用一个表）。
  想拿回后继就必须执行那段 init，而不是读表。

代价与收益（`lua5.1` 实测，60 条语句的函数被调用 40k 次 = 240 万次派发）：

| 版本 | 运行时间 | 体积（同一样例） |
|---|---|---|
| 旧（字面后继 + 阈值表） | 2.68 – 2.74 s | 58,851 B |
| 新（rank + 加载期边表） | **2.58 – 2.65 s** | 65,076 B（+10.6%） |

即 **运行时反而略快**（小整数比较省掉了阈值表读取），体积 +10%；`Pack` 压完只涨 1.4%
（`examples/medium`：25,175 → 25,540 B），因为 init 是高度重复的结构，LZMA 压得掉。

静态侧的对照（`.scratch/sm/attack.py` / `extract.py`）：旧产物 128/128 个后继可读，
新产物 0/128（图不存在于产物中），`extract.py` 从 24 台机器全部识别降到 0 台。

`verify.sh`：48/48 通过（6 个预设 × 2 个目标 × 4 个 fixture）；`examples/medium` 四个产物已重生成。
