# KRYX 混淆例子（print.lua）

本分支是一个**空分支**：只放例子文件，不含 `main` 里的工具链大包（dotnet-sdk 分卷、环境.zip 等）。

## 文件

| 文件 | 说明 | 体积 |
|---|---|---|
| `print.lua` | 混淆前的明文输入 | 557 B |
| `print.obfuscated.lua` | **default 模式**混淆产物 | 88,506 B（159×） |
| `print.obfuscated.MB.lua` | **MB 模式**混淆产物 | 50,665 B（91×） |
| `README.md` | 本说明 | — |

## 生成方式

```bash
kryvex-simple print.lua          # → obfuscated.lua（default 模式）
kryvex-simple print.lua MB       # → obfuscated.lua（MB 模式）
```

构建：`KRYX version2`，`cargo build --release`。

## 本版包含的改动

1. **等价性能优化**（不改变判定结果）：`map_string` 反向计数索引、`dump.rs` 常量池下标索引、两处正则改 `LazyLock`。
2. **文件拆分**：`Generator.rs` 拆出 `Generator/chacha_layer.rs`，`Generator/impl_generator.rs` 拆出
   `Generator/impl_generator/build_internal.rs`，并做了纯空白断行（原先 2.6 万 / 3.4 万字符的单行已消除）。
3. **payload 不再直接赋值**，改为随机下标的嵌套表 + 恒真/恒假条件写入：

   ```lua
   -- 旧
   local KT = ([=[KRYVEX…]=])

   -- 新
   local VP,VL = <随机数字1>, <随机数字2>
   local KT = {[VP]={[VL]=nil}}
   if <恒真条件> or <恒假条件> then
       KT[VP][VL] = ([=[KRYVEX…]=])
   end
   ```

   后续两处使用相应改为 `KT[VP][VL]`。随机数字本身由项目的数值混淆器生成，所以键与条件在产物里
   都表现为解码调用；`if` 的第一个分支恒真、第二个恒假，`or` 短路后必定执行赋值。
   只影响 default 模式（MB 模式的 payload 走随附二进制，文本层没有这个字面量）。

4. **cf_wrap 生成不被重命名的特殊控制流变量 `_`**（本版新增）。

   `src/VM/cf_wrap.rs` 暴露一张直通名单，压缩器按名字原样输出，不参与改名：

   ```rust
   pub const CF_KEEP: [&str; 3] = ["_", "__", "___"];
   ```

   - 解码器入口由 `local _;` 扩为 `local _, __;`（`src/VM/packer.rs` 的三处 marker 同步改掉）；
     数值 `for` 的循环变量从 `__` 让位改成 `___`，避免遮蔽刮擦变量 `__`。
   - 每条 wrapper 前缀统一赋值 `_,__=<随机1>,<随机2>;`，两个值都在生成期确定，
     所以判断真假依旧精确可推算（wrapper 执行 BODY 恰好一次的铁律不变）。
   - 原子判断新增 `_`/`__` 组合形态：`(_+__)>=20`、`(_-__)<500`、`(_%13+__)>4000`、
     `(5*_-__)>8000`、`(__*3+_)<=90000`，以及 `not _` / `not(__)`；原子选择权重从
     60% 提到 80% 偏向 `_` 家族。死分支新增 `do __ = N; return __ end` 形态。
   - 压缩器侧：`ScopeResolver::decl_name` 这张只写不读的表正式启用，`live_vars` 分配短名之前
     先查 CF_KEEP 命中即直通；`_`/`__`/`___` 同时进参数避让表与 `emitted_names` 占位表。
     短名分配器只用字母，永不产出下划线名，所以不会与别的变量抢名字。

   产物里直接可见（下面 5 行都是从本分支这份 `print.obfuscated.lua` 原样截出来的）：

   ```lua
   local _,__;
   _,__=72669,50297;if not _ then return 3168 else U=R.rN-Z+1;end;
   _,__=16304,51807;repeat if not(_>=74)then do _=3774;return _;end;end Z=Z+0X_000_3 until not((wq-0B1001_10)>2720)else
   repeat if not(not((_-__)<0X_000B_bCD))then if(not(wl<=(wH+0x2D)
   for ___=1,1 do if ___==0x_001_ then R.tk=Q:UR(R)else return _;end;end
   ```

   同一份里还有 `(_%0X11_+__)~=16796`、`(_%0x37+__)>5250`、`(__>87785)` 这类组合判断，
   以及死分支形态 `do __=0x...;return __`（`return __` 出现 12 次，`__=` 赋值 80 次）。

   **占比实测（这份产物自身）**：代码段里 `_`/`__`/`___` 出现 **319** 次，
   `a`/`b`/`c`/`d` 出现 168 次 —— 而这 168 次里还混着被改名后恰好是单字母的其它变量，
   属保守分母 → cf 控制流变量里 `_` 家族占 **65.5%**（同一份代码多跑几次在 65%~78% 之间浮动）。
   生成侧另有单元测试 `VM::cf_wrap::cf_keep_tests::cf_keep_share_at_least_40_percent`，
   用 4000 条 wrapper 只统计脚手架标识符（剔除功能语句）得 **69.4%**，断言下限 40%。

   MB 模式说明：MB 的解码器整段进 lz4+base85，文本层只剩 27 处 `_` 家族，
   上面那个占比对 MB 不适用（不是没生效，是被封在 payload 里）。

## 未包含（此前误记为已包含，这里更正）

- **`nw["select"]` / `nw["setfenv"]` / `nw["getfenv"]` 改普通调用**：这个改动在 payload 那一轮
  从 `src_before_plain` 快照回灌 `build_internal.rs` 时被连带回滚了，现在源码仍是
  `local v=boot["select"] or select;` / `local rsf=boot["setfenv"];local rgf=boot["getfenv"];`
  的字符串索引形态。本分支的 default 产物里能搜到 `["select"]` 1 处、`["setfenv"]` 2 处、
  `["getfenv"]` 2 处（MB 产物整段进 payload，文本层搜不到）。也就是说，上一版 README 里
  "已改为普通调用"那一条对已上传产物并不成立，特此更正。
  要恢复需要重改一次并重新走完整验证，等你确认再做。

## 已验证

- 用 Luau 分别执行明文与两份产物，**stdout / stderr / 退出码逐字节一致**（本目录这两份已实测）。
- `cargo test --release`：**106 passed / 0 failed**（原 102 + 本版新增 4：CF_KEEP 占比下限、
  wrapper 括号配平、压缩器直通、norename 不变）。
- `test/` 全量回归（20 用例）：**18 PASS / 2 DIFF / 0 FAIL**（2 个 DIFF 是 benchmark 自计时输出）。
- 压测：18 文件 × 25 轮 × 2 模式 → **default 450/450、MB 450/450** 逐字节一致。
- `debug` 模式产物同样通过逐字节一致校验（roblox.lua：debug 产物 `_` 家族 337 处）。
- 与改动前单独编的一份二进制做 A/B（各 2~3 次生成、产物运行取 5 次中位数）：

  | 输入 | 体积 旧 → 新 | 产物运行 旧 → 新 |
  |---|---|---|
  | print.lua | 89,072 / 89,079 → 89,555 / 88,721 B | 31.4 / 33.4 → 33.4 / 29.1 ms |
  | roblox.lua | 150,846 / 150,733 → 151,830 / 151,206 B | 51.8 / 53.9 → 53.8 / 52.9 ms |
  | benchmark.lua | 94,646 / 94,349 → 94,333 / 94,099 B | 2100.6 / 2522.9 → 2043.3 / 2385.0 ms |

  两轮结果合起来看：体积变动 −0.4% ~ +0.7%，与产物本身的运行间随机浮动（±0.5%）同量级；
  运行时间在噪声范围内，热循环（benchmark 2~2.5 s）没有回归。混淆耗时本身不变（~0.08 s）。
- `norename` 语义不变：CF_KEEP 只是"改名时跳过"，关闭改名时所有名字照旧原名直出。

同一输入每次生成的产物**不完全相同**（壳内随机名与随机布局，当前版本没有 `--seed`），
所以上面这两份是某一次运行的快照。
