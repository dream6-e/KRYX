# Luau VM 混淆示例

以仓库根目录的 `vm.lua` 为输入，使用 Prom-Rust 的 `Medium` 预设生成 Luau 目标产物：

- `vm.medium.luau`：500,676 bytes
- SHA-256：`3ded76f64ec077816a62cae3fbd78635127ed3ff3213a3938a05477f57c1badc`

复现命令（从仓库根目录执行）：

```bash
source Prometheus-Rust/scripts/env.sh
Prometheus-Rust/src/target/release/leakD-rs \
  --preset Medium --seed 42 --nocolors --LuaU \
  --out examples/vm/vm.medium.luau vm.lua
```

产物已用 `luau-compile` 做语法编译检查。
