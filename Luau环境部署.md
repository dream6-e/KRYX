# Luau 环境部署记录

> 依据 `环境部署.md`（原 `KRYX.zip` 内文档）第 3 节「参考运行时」执行并实测。
> 实测机器：Debian 12 / x86_64 / 2 核 / gcc 12.2.0 / g++ 12.2.0 / make / python3。
> 结论：**Luau 0.735 运行时与编译器已可用，并已从 `vendor/` 源码完整重编验证过一次。**

---

## 1. 一条命令

```bash
bash tools/setup-luau-env.sh            # 幂等部署 + 自检（就绪时只自检，约 0.4 s）
bash tools/setup-luau-env.sh --check    # 只自检，不构建、不改文件
bash tools/setup-luau-env.sh --rebuild  # 强制从 vendor/ 源码重编（2 核实测 97 s）
```

脚本做三件事，与 `环境部署.md` §3 一一对应：

1. **补可执行位**：zip 打包丢 0755，解包后四个 ELF 都是 `-rw-r--r--`；
2. **按需重建**：`luau --obf-runtime-version` / `lua5.1 -v` / `luau-compile --null` 任一不通，
   就用 `tools/build-reference-tools.sh` 从 `vendor/luau-0.735` + `vendor/lua-5.1.5` 重编；
3. **验收自检**：语法面 / 编译面 / 执行面三层，任一不过即非零退出。

---

## 2. 部署结果

| 文件 | 大小 | 自报版本 | 说明 |
|---|---|---|---|
| `toolchains/bin/luau` | 2.17 MB | `Luau 0.735 (OBF CLI-compatible runner)` | `tools/luau_runner_main.cpp` + Luau CLI（`Repl.cpp` 提供 `loadstring`/`require`/沙箱） |
| `toolchains/bin/luau-compile` | 1.79 MB | Luau 0.735 | 编译模式 `null / text / binary / remarks / codegen*` |
| `toolchains/bin/lua5.1` | 191 KB | `Lua 5.1.5` | 差分对照侧 |
| `toolchains/bin/luac5.1` | 127 KB | Lua 5.1.5 | `-p` 语法检查、`-o` 出字节码 |

源码树（用于重编，不入 git 的只有中间产物）：`vendor/luau-0.735`（351 个文件，tag `0.735`）、
`vendor/lua-5.1.5`（63 个文件）。

---

## 3. 验收输出（本次实测）

```
[luau-env] luau        : Luau 0.735 (OBF CLI-compatible runner)
[luau-env] luau-compile: Compiled 0 KLOC into 0 KB bytecode (read 0.00s, parse 0.00s, compile 0.00s)
[luau-env] lua5.1      : Lua 5.1.5  Copyright (C) 1994-2012 Lua.org, PUC-Rio
[luau-env] Luau 语法面 OK（类型标注 / continue / 字符串插值 / vector）
[luau-env] 编译面 OK（29 个 .lua 全部通过 luau-compile --null）
[luau-env] 执行面 OK（18 个语料 luau 输出 == lua5.1 输出）
```

三层判据的含义：

- **语法面**：`local x: number`、`continue`、`` `n={n}` ``、`vector.create` 必须被 Luau 接受，
  同时 `lua5.1` 对同一文件必须报 `unexpected symbol near ':'` —— 证明跑的是 Luau 而不是 Lua。
- **编译面**：`test/`、`process/`、`AI必读/` 下全部 `.lua`（29 个）过 `luau-compile --null`。
- **执行面**：`test/print.lua`、`test/Comptesting.lua`、`test/Prometheus/*.lua` 共 18 个纯计算语料，
  `luau` 与 `lua5.1` 的 stdout **逐字节相同**（`cmp`）。
  `test/hash.lua`、`test/benchmark.lua` 内含 CPU 计时输出，天然不可比，故不计入。

源码重编是否可信：同一脚本用 `--rebuild` 重编后，四个二进制的行为与 zip 内预编译版本一致
（Lua 5.1 两枚 md5 与预编译版完全相同：`a673c421…` / `bedddf74…`；Luau 两枚因构建时间戳
不同 md5 有差异，但自检三层全过）。

---

## 4. 用法

```bash
toolchains/bin/luau test/print.lua                  # 跑源码
toolchains/bin/luau-compile --null  some.lua        # 只做编译校验（CI 用）
toolchains/bin/luau-compile --text  some.lua        # 反汇编（看常量/指令）
toolchains/bin/luau-compile --binary some.lua > x.bin   # 二进制字节码，供 inspect-bytecode 使用
toolchains/bin/lua5.1 some.lua                      # 差分对照
```

`luau` 不加载二进制字节码（`luau x.bin` 会当源码解析并报 `Expected identifier…`），
这与 `tools/test-matrix.sh` 的用法一致：`luau` 只跑源码，字节码交给 `luau-compile` / 混淆器的 `inspect-bytecode`。

---

## 5. 本次遇到的两个坑

1. **locale 丢中文文件名**：沙箱 `LC_ALL=POSIX`，`unzip KRYX.zip` 会把 `环境部署.md`、`AI必读/`
   解成 `#U73af#U5883#U90e8#U7f72.md`、`AI#U5fc5#U8bfb/`（Info-ZIP 对非 ASCII 名字的转义显示，
   直接写进了磁盘）。正确做法：

   ```bash
   LANG=C.utf8 LC_ALL=C.utf8 unzip -q KRYX.zip -d <目标目录>
   ```

2. **`test/Katchi.lua` 不能跑**：它依赖 Roblox 的 `game:GetService`，`luau` 下报
   `attempt to index nil with 'GetService'`。这是脚本本身的环境假设，不是部署问题，
   因此自检只对它做编译校验。

---

## 6. 与 `环境部署.md` 的差异（尚未覆盖的部分）

- 文档 §0 提到的 `tools/setup-env.sh`、§4 的 `tools/offline-crates/*.py` **不在 zip 内**，
  所以 Rust 工具链（1.88.0）、crates 离线源这两层本次没有部署，Luau 运行时也不依赖它们。
- `tools/test-matrix.sh` 引用 `tests/fixtures/*.lua` 与 `target/debug/obf`，
  而当前 `Cargo.toml` 产出的可执行文件是 `kryvex-simple`、语料目录是 `test/`，
  完整矩阵需要先对齐这两处；本记录只覆盖「参考运行时」这一层。
- 仓库根目录的 `dotnet-sdk-8.0.428-linux-x64.1..9.tar.gz` 与 Luau 运行时无关，本次未使用。
