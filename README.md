# KRYX 混淆例子（print.lua）

本分支只放例子文件与**混淆器源码压缩包**，不含 `main` 里的工具链大包（dotnet-sdk 分卷、环境.zip 等）。
源码以 zip 形式提供，仓库里不铺开源码文件树。

## 文件

| 文件 | 说明 | 体积 |
|---|---|---|
| `print.lua` | 混淆前的明文输入 | 557 B |
| `print.obfuscated.lua` | **default 模式**混淆产物 | 88,630 B（159×） |
| `print.obfuscated.MB.lua` | **MB 模式**混淆产物 | 51,014 B（92×） |
| `README.md` | 本说明 | — |
| `kryvex-src.zip` | 混淆器源码包：82 个 `.rs` + `Cargo.toml`/`Cargo.lock` + `EnvGateBootstrap.lua` + 包内 README | 220,247 B（解压 834,008 B / 108 项） |

## 生成方式

```bash
kryvex-simple print.lua          # → obfuscated.lua（default 模式）
kryvex-simple print.lua MB       # → obfuscated.lua（MB 模式）
```

构建：`KRYX version2`，`cargo build --release`。

## 本版包含的改动

1. **等价性能优化**（不改变判定结果）：`map_string` 反向计数索引、`dump.rs` 常量池下标索引、两处正则改 `LazyLock`。
2. **文件拆分**：`Generator.rs` 拆出 `Generator/chacha_layer.rs`，`Generator/impl_generator.rs` 拆出
   `Generator/impl_generator/build_internal.rs`，并做了纯空白断行。
3. **payload 不再直接赋值**，改为随机下标的嵌套表 + 恒真/恒假条件写入（`KT[VP][VL] = ([=[KRYVEX…]=])`），
   详见上一版说明；只影响 default 模式。

4. **cf_wrap 的直通控制流变量：只留 `_` 一种，在同一条控制流里重复使用。**

   `src/VM/cf_wrap.rs` 只暴露一个名字，压缩器按名字原样输出、不参与改名：

   ```rust
   pub const CF_KEEP: [&str; 1] = ["_"];
   ```

   - 解码器入口仍是 `local _;`（上一版临时加的 `__, ___` 已撤掉，`src/VM/packer.rs` 的三处 marker 同步回退）。
   - 每条 wrapper 前缀 `_=V;`（V 本次随机），值在生成期确定 → 真假照旧精确推算，
     "wrapper 执行 BODY 恰好一次"的铁律不变。**因为前缀与改动前同长，产物体积基本不变。**
   - 原子判断从 5 种扩到 8 种，其中 4 种**让 `_` 在同一条判断里出现两次**：
     `_ op b`、`(_±k) op b`、`_%m op r`、`(m*_) op b`、
     `(_+k) op (_-j)`、`(_*m) op (_+k)`、`_%m op _%m2`、`(_*2-_) op b`。
   - 死分支形态 `do _ = N; return _ + _ end`；数值 `for` 的循环变量回到 `__`
     （它不是直通名，会被正常改名，只要不叫 `_` 就不会遮蔽 upvalue）。
   - 原子选择权重 80% 偏向 `_`；压缩器侧沿用本版接线的 `ScopeResolver::decl_name`
     直通分支（此前这张表只写不读），`_` 同时进参数避让表与 `emitted_names` 占位表。

   本分支这份 `print.obfuscated.lua` 里的原文片段：

   ```lua
   local _;
   _=40876;repeat if(_+66)<(_-46)then return _;end V=""until not(((iy-2)<=6223 and not(ie>iq)))
   _=335;return _+_;end;end _=0X0D7_7_;if _%64~=19 then Z,Iy,Is,Iz=R.SW,R.ST,R.SQ,R.S...
   end _=57453;repeat W=V%256 until not(not((iq+58)~=ie))
   do _=7646;return _+_;end
   ```

   同一份里出现的双 `_` 判断还有 `(_*2)>=(_+67)`、`(_*0X03)<(_+14)`、`(_*6)~=(_+48)`、
   `(_+113)>(_-0b1)`（共 9 处）；`return _+_` 14 处、`not(_)` 9 处、`not _` 12 处。

   **占比实测（这份产物自身）**：代码段里 `_` 出现 **215** 次，`a/b/c/d` 出现 117 次
   （117 里还混着改名后恰好是单字母的其它变量，属保守分母）→ cf 控制流变量里 `_` 占 **64.8%**。
   多跑几次在 63%~68% 之间。生成侧单元测试
   `VM::cf_wrap::cf_keep_tests::cf_keep_share_at_least_40_percent`（4000 条 wrapper，只统计脚手架
   标识符、剔除功能语句）断言下限 40%。
   MB 模式：解码器整段进 lz4+base85，文本层只剩 24 处 `_`，占比口径对 MB 不适用。

5. **boot 启动段改回普通调用**（此前被回滚，本轮恢复）。

   `src/VM/VM_Backend/Generator/impl_generator/build_internal.rs` 里三处取值不再是环境表字符串索引：

   ```lua
   -- 旧（上一版产物里的实际形态）
   local r = boot["select"] or select;
   local SI = boot["setfenv"]; local SM = boot["getfenv"];

   -- 新
   local r = select;
   local SI = setfenv; local SM = getfenv;
   ```

   产物里对应 `local xy=setfenv;local xs=getfenv;`；`select` 则被后续层折叠成 42 个位置
   参数之一（`...,bit32.bnot,select,table.unpack,...` 传参，函数体内 `local tv=r;`），
   所以产物里 `["select"]` 出现 **0** 次。
   保留 `Qs["setfenv"]=zU` / `Qs["getfenv"]=zR` 两处**表键写入**——那不是取值，而是 VM 虚拟
   全局表的定义方式，改成普通赋值会让 shim 失效（产物里仍能搜到 `["setfenv"]`/`["getfenv"]` 各 1 处，
   就是这两次写入）。

   > 说明：这个改动此前在 `ba2ad5c` 做过，但 payload 那一轮从 `src_before_plain` 快照回灌
   > `build_internal.rs` 时把它连带覆盖掉了，所以上一版分支上的产物实际是字符串索引形态，
   > 上一版 README 的那一条对已上传产物不成立。本轮已恢复并重新验证。

## 已验证

- 用 Luau 执行明文与两份产物，**stdout / stderr / 退出码逐字节一致**（本目录这两份已实测）。
- 模式覆盖：`default` / `MB` / `debug` / `debug norename` 四种产物**全部逐字节一致**，
  且四种模式下 `["select"]` 均为 0。
- `cargo test --release`：**106 passed / 0 failed**（含 CF_KEEP 占比下限、wrapper 括号配平、
  压缩器直通、norename 不变四个测试）。
- `test/` 全量回归（20 用例）：**18 PASS / 2 DIFF / 0 FAIL**（2 个 DIFF 是 benchmark 自计时输出）。
- 压测：18 文件 × 25 轮 × 2 模式 → **default 450/450、MB 450/450** 逐字节一致。
- A/B：与"cf_wrap 改动之前"单独编的一份二进制对比（各 3 次生成、产物运行取 5 次中位数）：

  | 输入 | 体积 | 产物运行 |
  |---|---|---|
  | print.lua | 88,691 → 88,764 B（+0.08%） | 29.3 → 29.5 ms |
  | roblox.lua | 151,907 → 151,349 B（−0.37%） | 51.3 → 52.6 ms |
  | benchmark.lua | 93,347 → 93,752 B（+0.43%） | 2209.2 → 1950.2 ms |

  体积与运行都在产物本身的随机浮动范围内；热循环（benchmark 2 s 级）没有回归。混淆耗时不变（~0.08 s）。

同一输入每次生成的产物**不完全相同**（壳内随机名与随机布局，当前版本没有 `--seed`），
所以上面这两份是某一次运行的快照。

## 源码包 `kryvex-src.zip`

sha256 `ba10d3b02a55655951750fd1b637727f0ef6fe565b9c6e385598662b7adce6ad`

只含混淆器本体：`src/**`（82 个 `.rs` + `src/VM/VM_Backend/EnvGateBootstrap.lua`）、`Cargo.toml`、
`Cargo.lock`、`.gitignore`、一份构建/用法 README。不含测试用例（`test/`）、压测脚本（`test.sh`、
`kryx_fuzz.sh`）、构建产物（`target/`）与历史运行结果（`test-results/`、`fuzz-results/`）。

包内 README 已写明两条组织约束与两个不能删的文件；要点：

- 单个 `.rs` ≤ 45 KB，每个目录内 `.rs` ≤ 10 个；超限部分用 `#[path]` 挂进子目录，
  **模块路径不变**，所以引用处一行都不用改。
- `src/VM/VM_Backend/EnvGateBootstrap.lua` 被 `EnvGate.rs` 用 `include_str!` 编进二进制。
- `src/VM/VM_Backend/Generator/impl_generator/build_internal_tail.rs` 由 `build_internal.rs`
  用 `include!` 在表达式位置引回（`build_internal` 是一个整函数，按模块拆不开）。

### 从包里的源码实测（不是照抄项目目录的结果）

在 `/home/user/srcpkg/kryvex-src` 这个**解压出来的独立副本**上跑的：

| 检查 | 结果 |
|---|---|
| `cargo build --release --offline`（含依赖全量编译） | 0 error / 0 warning，1m29s |
| `cargo test --release` | **106 passed / 0 failed** |
| 用包内二进制生成 `print.lua` | default 89,918 B、MB 51,670 B |
| `luau` 运行明文 / default 产物 / MB 产物 | stdout 三者**逐字节相同**（101 字节） |

同一份源码在项目目录里另跑过：`kryx_fuzz.sh 25` → **450/450**，`kryx_fuzz.sh 25 MB` → **450/450**
（fail / opaque_err / timeout 全 0），`test.sh` → **18 PASS / 2 DIFF / 0 FAIL**（2 个 DIFF 是 benchmark 的耗时行）。

构建命令：

```bash
unzip kryvex-src.zip && cd kryvex-src
cargo build --release          # → target/release/kryvex-simple
kryvex-simple print.lua        # → obfuscated.lua（default）
kryvex-simple print.lua MB     # → obfuscated.lua（MB）
```
