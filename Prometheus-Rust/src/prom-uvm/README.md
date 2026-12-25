# prom-uvm（独立 VM · 终层，只支持 Luau，准备中）

一个**独立于现有混淆器 VM（`prom-core/src/vm/`）的单独虚拟机**，完全自定义的
SoA 式寄存器 VM，**只支持 Luau**。它位于现有步骤**之后**作为双层虚拟机的终层：
把第一层（`Medium` 等，Luau 目标）整份混淆后的代码，再用自定义 VM 编译一遍。

```
原始脚本.lua
   │  现有混淆器 leakD-rs --preset Medium --LuaU ...（第一层）
   ▼
stage1.luau.lua   ← 整份已混淆代码（Luau）
   │  prom-uvm（终层）：前端复用现有解析，VM 编译部分全写新的
   ▼
最终产物.lua      ← Pack 双 payload 外壳（单文件，Luau）
```

prom-uvm 内部沿用 Luraph canonical VM 的三分结构（`vm.lua_研究报告.md`）：

- **VM 本体**：独立的 Luau chunk，顶层 `local x = ...` 取传入的字节码容器
  ——恒为 `buffer`（外壳 `buffer.fromstring` 后传入），解码后返回程序闭包；
- **字节码容器**：独立的二进制分段字节流（编码对象是整份 stage1 代码）；
- **装配外壳 = 现有 Pack 步骤改造的双 payload**：payload1 装 VM 本体源码、
  payload2 装容器字节，两段各自 LZMA+base85；运行时解两段 → 全局 `load` VM 本体
  → 以 buffer 容器调用它拿到闭包 → 闭包(入参...)。**无防 hook 段**
  （不做现有 Pack 模板的可信 `load` 定位与毒化，定案删除）。

完整计划（层序与复用边界定案、接口契约、容器格式、Luau 语料验收矩阵）见 [`PLAN.md`](PLAN.md)。

## 当前状态

- **阶段 2 语言面已落码**（PLAN §15）：自有 42 条语义指令、容器格式 v1
  （小端分段流）、每构建参数束、Luau buffer 读取器 VM 本体模板、手动装配台 bench 生成；
  编译器覆盖算术/常量/逻辑、局部与全局变量、表构造与索引、调用与方法调用、
  尾调用（trampoline）、闭包与 cell upvalue、vararg、多赋值/多返回值、
  if/while/repeat/数值 for/泛型 for/break/continue、复合赋值、and/or 与 if 表达式——
  即面向生成代码的常用 Luau 语法全量；范围外构造（类语法）仍显式报错；
- 已加入 workspace `members` 并依赖 `prom-core` 前端（单向）；现有混淆器源码零改动
  （双 payload 外壳是阶段 3/4 的唯一触点），当前构建与产物不受影响；
- Lua 侧（容器格式 + VM 本体）已用仓库 Luau 0.735 实跑通过：
  `tests/phase1_lua_check.py`（循环求和、全局读写、闭包重入、坏容器拒绝、截断报错）；
  Rust 单元测试 13/13 通过（Rust 1.88 经 `环境/tools/bootstrap-rust.sh` 离线安装于 `环境/.toolchains/`）；
- 阶段 2 验收（2026-12-24）：差分语料 `tests/corpus_check.py`（36 例 × 种子 42/7，
  原生 Luau 与编译版输出一致，错误位置前缀归一化）；真实 Medium(Luau) 语料
  `examples/medium/script.medium.luau`（53KB）编译后运行输出 `deobf baby ez` 与原生
  一致。验收中修复的五处缺陷（调用窗口寄存器别名、CLOSURE 环境继承与 Luau
  `getfenv(0)` 怪癖、i64 负数解码、数值 for 跳转 patch、repeat 回跳条件）见 PLAN §8 补记；
- 定案的复用边界：前端复用 `prom-core` 的 lex/parse/ast/bind（固定 LuaU 解析）；
  **VM 编译部分（compiler/opcode/layout/encoder/runtime）全写新的，不复用 `vm/` 任何模块**；
  外壳直接扩展现有 `pack/` 模块做双 payload（删防 hook 段），单 payload 的 `Packed` 保持不变。

## 模块规划（全部自有，VM 生成器与容器写入器共用一份构建参数束）

| 本目录文件 | 职责 |
|---|---|
| `src/compiler.rs` | 新编译器：`prom-core` AST → 自有 Proto/寄存器指令 → 容器写出 |
| `src/fusion.rs` | 融合组合 C1：识别 Vmify stage1 并在编译期静态解出内层字节码、把 handler 内联为 pc-ifchain（全有全无，不匹配回退嵌套编译；见 PLAN §11.4） |
| `src/opcode.rs` | 自有指令集定义、操作码编号 |
| `src/layout.rs` | 每构建随机布局与参数束（列键、opcode 置换、段计数偏移等） |
| `src/encoder.rs` | 容器 v1 编码/纯 Rust 解码（格式定义见模块文档；掩码/字符串加密是阶段 3） |
| `src/runtime.rs` | VM 本体代码生成器（无模板文件）：逐构建分配字段名、全部库函数为返回壳表字段（bit32 经双层数字键子表字段（调用点先 `local bt = c.X` 别名子表，再 `bt[外层][内层]` 调用），其余为普通函数值字段），壳外只留 `local R = ...`、生成数字键状态表安装 + 分片入口链 + 二分分发树，输出 vm.lua 外层形态（`local x = ...` → 解码建 SoA 列 → 返回闭包） |
| `prom-core/src/pack/`（现有代码扩展） | 双 payload 外壳：`pack_two` + 双 payload 模板（容器转 buffer、无防 hook） |

前端不新建模块：prom-uvm 直接调用 `prom-core` 的 `Parser::parse_top_with`（LuaU）+ `bind::analyze`
解析 stage1（真实文件名建 source），再走自己的编译器。Lua51 的 stage1 产物不收，工具显式拒绝。

## 双层组合方式（终层在后，文件级两段，全部 Luau）

```bash
# 第一段：现有混淆器先跑既有步骤（以 Medium 为默认验收档）
leakD-rs --preset Medium --seed 42 --LuaU --out stage1.luau.lua input.lua
# 第二段：prom-uvm 把整份 stage1 代码编译进自定义 VM（固定 Luau，无 --target）
prom-uvm --seed 7 --out final.luau.lua stage1.luau.lua
```

**融合组合（C1，Vmify stage1 专用）**：第一层只跑 `Vmify` 时，终层前端会先尝试
融合（`src/fusion.rs`）：静态模拟内层解码器解出全部 proto，再把每条内层指令的
handler 体就地内联为 pc-ifchain，删掉字母表/解码器/内层运行时，最后照常编译进
v10 容器。任一形状不匹配即原样回退嵌套编译（全量 `Medium` 即属此列）；语义与
v10 加密链（执行绑定：引导互锁 + 非线性 `mix_u`，见 PLAN §17 v10 补记）不变。`PROM_UVM_NO_FUSION=1` 强制关闭，`PROM_UVM_FUSION_DEBUG=1` 看
拒绝原因（成功时 stderr 含 `fusion ok`）。同输入实测（seed 42）：融合容器
63367 B vs 嵌套 150348 B。细节与验收见 PLAN §11.4。

## 构建与手动装配台

```bash
# 构建（workspace 根在 Prometheus-Rust/src，离线 vendored 依赖）
cargo build -p prom-uvm --release --offline
cargo test  -p prom-uvm --offline

# 把一个 Luau 源编译成容器并生成手动装配台（--from-luau 是 §3.2 的显式确认，缺省拒绝）
./target/release/prom-uvm --from-luau --seed 42 \
  --out-bench bench.lua --out-container container.bin --out-runtime runtime.lua \
  tests/fixtures/sample_sum.lua
luau bench.lua        # 期望输出: RESULT 110 / COUNT 1

# 反汇编查看编译产物（按 proto 顺序打印常量与指令，定位问题用）
./target/release/prom-uvm --from-luau --seed 42 --dump stage1.luau.lua
```

Lua 侧检查（容器/布局镜像编码器 + 本二进制生成的真实 VM 本体 + Luau 实跑，需先构建二进制）：

```bash
python3 tests/phase1_lua_check.py
```

后续按 PLAN §15 阶段推进：阶段 3 容器定型并落 Pack 双 payload 外壳（无防 hook）；
阶段 4 双轨收敛出单文件最终产物（阶段 2 语言完备已完成，见「当前状态」）。
验收以 Luau 语料矩阵为准（第一层各预设的 Luau 产物喂终层），并锁单 payload `Packed` 逐字节不变。
