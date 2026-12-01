# Luau 环境部署

> 本分支只保留 Luau 参考运行时与加密示例，混淆器已整棵移除。
> 实测机器：Debian 12 / x86_64 / 2 核 / gcc 12.2.0 / g++ 12.2.0 / make / python3。
> 结论：Luau 0.735 运行时与编译器可用，且能从 `vendor/` 源码完整重编。

---

## 1. 一条命令

```bash
bash tools/setup-luau-env.sh            # 幂等部署 + 自检（就绪时约 0.5 s）
bash tools/setup-luau-env.sh --check    # 只自检，不构建、不改文件
bash tools/setup-luau-env.sh --rebuild  # 强制从 vendor/ 源码重编（2 核实测 97 s）
```

脚本做三件事：

1. **补可执行位**：zip 打包会丢 0755，解包后四个 ELF 都是 `-rw-r--r--`；
2. **按需重建**：`luau --obf-runtime-version` / `lua5.1 -v` / `luau-compile --null` 任一不通，
   就用 `tools/build-reference-tools.sh` 从 `vendor/luau-0.735` + `vendor/lua-5.1.5` 重编；
3. **验收自检**：语法面 / 编译面 / 执行面 / 示例 / 审计 / C 工具，任一不过即非零退出。

自检语料由脚本自己生成（写进临时目录），不依赖仓库里的测试文件。

---

## 2. 部署结果

| 文件 | 大小 | 自报版本 | 说明 |
|---|---|---|---|
| `toolchains/bin/luau` | 2.17 MB | `Luau 0.735 (OBF CLI-compatible runner)` | `tools/luau_runner_main.cpp` + Luau CLI（`Repl.cpp` 提供 `loadstring`/`require`/沙箱） |
| `toolchains/bin/luau-compile` | 1.79 MB | Luau 0.735 | 编译模式 `null / text / binary / remarks / codegen*` |
| `toolchains/bin/lua5.1` | 191 KB | `Lua 5.1.5` | 差分对照侧 |
| `toolchains/bin/luac5.1` | 127 KB | Lua 5.1.5 | `-p` 语法检查、`-o` 出字节码 |

源码树（用于重编）：`vendor/luau-0.735`（tag `0.735`）、`vendor/lua-5.1.5`。

---

## 3. 验收输出（本次实测）

```
[luau-env] luau        : Luau 0.735 (OBF CLI-compatible runner)
[luau-env] luau-compile: Compiled 0 KLOC into 0 KB bytecode (read 0.00s, parse 0.00s, compile 0.00s)
[luau-env] lua5.1      : Lua 5.1.5  Copyright (C) 1994-2012 Lua.org, PUC-Rio
[luau-env] Luau 语法面 OK（类型标注 / continue / 字符串插值 / vector，且 lua5.1 拒绝）
[luau-env] 编译面 OK（4 个 .lua 全部通过 luau-compile --null）
[luau-env] 执行面 OK（6 个语料 luau 输出 == lua5.1 输出）
[luau-env] 示例 OK（examples/stream_cipher.lua 六项断言全过）
[luau-env] 审计 OK（熵源宽度 / 熵字敏感性 / 枚举代价 四项断言全过）
[luau-env] C 工具 OK（examples/attack/keyderiv_bruteforce.c 可编译）
```

各层含义：

- **语法面**：`local x: number`、`continue`、`` `n={n}` ``、`vector.create` 必须被 Luau 接受，
  同一文件 `lua5.1` 必须拒绝 —— 证明跑的是 Luau 而不是 Lua。
- **编译面**：`examples/` 下全部 `.lua` 过 `luau-compile --null`。
- **执行面**：脚本自造 6 个 Lua 5.1 兼容语料（闭包 / 元表 / 协程 / 字符串 / 表 / 控制流），
  `luau` 与 `lua5.1` 的 stdout **逐字节相同**。
- **示例 / 审计**：`examples/stream_cipher.lua`（六项断言）与
  `examples/key_dispatch_audit.lua`（四项断言）自带 PASS/FAIL。

源码重编是否可信：用 `--rebuild` 重编后行为与 zip 内预编译版本一致
（Lua 5.1 两枚二进制 md5 与预编译版完全相同；Luau 两枚因构建时间戳不同 md5 有差异，自检全过）。

---

## 4. 用法

```bash
toolchains/bin/luau examples/stream_cipher.lua         # 加密示例（六项断言）
toolchains/bin/luau examples/key_dispatch_audit.lua    # 密钥派发审计（四项断言）
toolchains/bin/luau some.lua                           # 跑源码
toolchains/bin/luau-compile --null   some.lua          # 只做编译校验
toolchains/bin/luau-compile --text   some.lua          # 反汇编
toolchains/bin/luau-compile --binary some.lua > x.bin  # 二进制字节码
toolchains/bin/lua5.1 some.lua                         # 差分对照
```

`luau` 不加载二进制字节码（`luau x.bin` 会把它当源码解析），字节码只用于 `luau-compile` 产物检查。

---

## 5. 环境相关的两个坑

1. **locale 丢中文文件名**：`LC_ALL=POSIX` 时 `unzip` 会把 `环境部署.md`、`AI必读/`
   解成 `#U73af#U5883…`。正确做法 `LANG=C.utf8 LC_ALL=C.utf8 unzip -q x.zip -d dst`。
2. **库表在沙箱里是只读的**：`_G` 与 `bit32/buffer/os/string/table/math/coroutine` 全部冻结，
   但 `getfenv`/`setfenv` 存在（上游 `lbaselib.cpp` 无条件注册），且
   `getfenv(0)` 返回的是**线程环境表**（不是 `_G`，可写）。写解密代码时别依赖"改全局"或"换环境"，
   直接把要用的原语在加载时捕获成 local。
