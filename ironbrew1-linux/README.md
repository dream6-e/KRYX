# IronBrew 1 — reproducible Linux runner

`Ironbrew 1.zip` is source + build output for a .NET 8 Lua/Luau obfuscator. It does not run
as shipped (see *Why it breaks* below). This directory makes it **one command from a clean
sandbox**, with every third-party input pinned.

```bash
bash ironbrew1-linux/bootstrap.sh            # restore everything, then smoke-test
bash ironbrew1-linux/bootstrap.sh --verify   # check the inputs, build nothing
bash ironbrew1-linux/bootstrap.sh --test     # bootstrap + full verification suite
bash ironbrew1-linux/bootstrap.sh --legacy   # prebuilt DLL, no .NET SDK needed
```

`bootstrap.sh` is the entry point. From a clean clone it takes about 16 s cold and
10 s on a re-run, and it aborts before building anything if any pinned input's
sha256 does not match. What it does:

| # | step | result |
|---|---|---|
| 0 | verify 5 inputs + the 9 SDK parts' combined digest | refuse on any mismatch |
| 1 | join the 9 parts, unpack the .NET 8 SDK | `/tmp/sdk` |
| 2 | `build-native.sh`: patch + compile IronBrew1 with ＫＹＸ | `/tmp/ib1-native` |
| 3 | stage darklua + `LuaCompiler-O.so` beside the CLI | runnable obfuscator |
| 4 | unpack the Luau / Lua 5.1.5 toolchain | `/tmp/envx` |
| 5 | obfuscate, run, confirm the mark, confirm tampering dies | exit 0 or abort |
| 6 | `selftest.sh` (only with `--test`) | 112 assertions |

The smoke test in step 5 is not decorative: it fails the build if the watermark
is missing from the product, or if a product with an altered mark still runs.

Afterwards:

```bash
cd '/tmp/ib1-native/Ironbrew 1/IronBrew1 CLI/bin/Release/net8.0'
/tmp/sdk/dotnet 'IronBrew1 CLI.dll' yourscript.lua     # -> out.lua
```

`run.sh` remains for the older prebuilt-DLL path, and `run.sh -w` still stamps
the watermark after the fact:

```bash
bash ironbrew1-linux/run.sh                 # sample input -> out/out*.lua
bash ironbrew1-linux/run.sh my_script.lua
bash ironbrew1-linux/run.sh -w my_script.lua  # + stamp ＫＹＸ post hoc
```

Requires only what a stock sandbox already has: `unzip`, `gcc`, `node`, plus
`python3` for the post-processing tool. `--legacy` and `run.sh` may also want
`curl` for `fetch-dotnet.sh`. Everything lands in `/tmp`; the repo stays small.

## What is pinned

| input | pin | where |
|---|---|---|
| .NET 8 runtime | commit `3a23181bf600e9aec4b8ed9010fc0126ef331b2b` of `kus/cs2-modded-server`, 3 paths sparse-checked out | `fetch-dotnet.sh` |
| darklua shim | `darklua-wasm@0.1.0` tarball, sha256 `5cc7383e…` | `vendor/` + `vendor/CHECKSUMS.sha256` |
| Lua source | `lua-5.1.1.tar.gz`, sha256 `df4fedfa…` | `patches/` + `CHECKSUMS.sha256` |
| IronBrew binary | shipped inside `Ironbrew 1.zip`, used untouched | repo root |
| .NET 8 SDK | `dotnet-sdk-8.0.428-linux-x64.{1..9}.tar.gz`, 217266728 B total, combined sha256 `6f8b64ef…` | repo root (on this branch, not only `main`) |
| dotnet.com / nuget.org / apt / GitHub release assets / docker | **unreachable from the sandbox** | — |

The nine SDK parts matter: they live on this branch as well as `main`, so a
single-branch `git clone` restores a working obfuscator with no network access
at all. `verify-inputs.sh` checks the parts individually *and* the digest of
their concatenation, so a truncated or reordered part cannot slip through.

`run.sh` verifies the checksums first and aborts on mismatch. `fetch-dotnet.sh` re-runs are a
no-op (`already present`). `LuaCompiler-O.so` is committed and byte-identical when rebuilt
(sha256 `ea7e00ec…`), so a cold build and a warm one agree.

## Layout

```
ironbrew1-linux/
├── bootstrap.sh        verify -> SDK -> build -> stage -> smoke   (entry point)
├── verify-inputs.sh    sha256 gate over every pinned input
├── selftest.sh         rebuild + verify loop (112 assertions)
├── run.sh              fetch runtime -> build -> obfuscate   (prebuilt path)
├── fetch-dotnet.sh     pinned .NET 8 from GitHub            -> /tmp/ironbrew1-dotnet
├── build.sh            LuaCompiler-O.so + stage CLI + obfuscate
├── darklua.js          darklua CLI shim over darklua-wasm
├── extract-test.sh     pull sample/test.lua out of the zip
├── vendor/             darklua-wasm-0.1.0.tgz + CHECKSUMS.sha256
├── patches/            lopcodes.{h,c}, lvm.c (opcode patch) + lua-5.1.1.tar.gz
├── sample/test.lua     the Roblox demo from the zip
├── samples/            small inputs + their obfuscated output + check.sh
├── build-native.sh     rebuild IronBrew1.dll from source with ＫＹＸ compiled in
├── patches/kyx/        the 2-file source patch that adds the watermark
├── tools/watermark.py  ＫＹＸ watermark, post-processing variant
├── out/                LuaCompiler-O.so + out.lua / out_comp.lua / out_dyncomp.lua
└── README.md
```

## ＫＹＸ watermark

The mark is stamped into the Base85 stream **and the decoder requires it**. Delete
or alter it and the product silently OOMs on IronBrew's own anti-tamper bomb.

Two equivalent implementations:

```bash
bash ironbrew1-linux/build-native.sh          # (A) rebuild IronBrew1.dll with the mark compiled in
python3 ironbrew1-linux/tools/watermark.py out.lua   # (B) post-process an existing product
```

**(A) source-level** — `build-native.sh` unpacks the split .NET SDK from the repo
root, applies `patches/kyx/*.patch` to the C# sources, and rebuilds. The patch
touches two files:

| file | change |
|---|---|
| `Obfuscation/VM/Generator.cs` | prepend `KYX_WATERMARK` to the Base85 output; subtract `KYX_SEED_ADJUST` from the cipher seed |
| `Obfuscation/VM/VMTemplate.cs` | guard the first 9 raw bytes in `decodeAscii85Noise`; add the offset back in `decryptRollingCx` |

Verified: rebuilt DLL produces products that run identically under Luau and
Lua 5.1.5, while deleting the mark, swapping it for ASCII `KYX`, or changing any
single character all end in exit 137 (silent OOM). 8 consecutive rebuilds, 16/16.

Both reference the NuGet packages from the zip's own `bin/Release/net8.0` because
nuget.org is unreachable; `System.Text.Encoding.CodePages` is dropped since no
source file uses it and .NET 8 ships the provider in the shared framework.

**(B) post-processing** — `tools/watermark.py` rewrites an existing `.lua`.

```bash
python3 ironbrew1-linux/tools/watermark.py out.lua            # apply (backs up .orig)
python3 ironbrew1-linux/tools/watermark.py out.lua --check    # inspect
python3 ironbrew1-linux/tools/watermark.py out.lua --strip    # remove
```

Verified with the `环境.zip` toolchain — Luau and Lua 5.1.5 both produce byte-identical
output to the unmarked product, while deleting the mark, swapping it for ASCII `KYX`,
or changing any single character all end in exit 137 (silent OOM). Details and the
mechanism: [`tools/README.md`](tools/README.md).

Note: full-width `ＫＹＸ` is mandatory. ASCII `K`/`Y`/`X` are 75/89/88, all inside the
Base85 digit range 33..117, so they would be consumed as digits and break the stream.

## Result

`sample/test.lua` (12.8 KB Roblox GUI demo) → single-line VM blob:

```lua
-- this file was generated using ironbrew1
return(function(a,b,c,d,e,f,g,h,i,j,j,k,l,m,n,o,o,o,o,p,q,...)local r={70423,17554,-78386,...
```

| product | flags | size |
|---|---|---|
| `out/out.lua` | default | ~220 KB |
| `out/out_comp.lua` | `--compression` | ~155 KB |
| `out/out_dyncomp.lua` | `--dynamic-opcodes --compression` | ~155 KB |

Output is randomised per run (sizes and md5 vary); all three variants pass a Lua 5.1 syntax
check. Verified end-to-end with a `print`/loop program: all three variants execute and print
the right values, so the custom VM, constant decryption and the anti-tamper gate all work.
The Roblox demo itself cannot finish outside Roblox — it dies in the VM's environment lookup
(`attempt to index a nil value`) because `game`, `Instance`, `UDim2`, … do not exist.

## Why it breaks without this

1. **`LuaCompiler-O` is not in the zip.** `LuaCompiler.cs` P/Invokes a native lib with a
   non-standard ABI (`lua_*` / `luaL_*` names, C#-side reimplementation of `string.dump`).
2. **It is not stock Lua 5.1.** `IronBrew1.Bytecode.Opcode` inserts seven opcodes after `POW`
   (`BOR BAND BXOR BLSHFT BRSHFT BNOT INTDIV` → 45 where 5.1 has 38). A stock build decodes
   every instruction from `POW` up one slot off, so `SecurityPipeline` never finds the
   `JMP B == -1` marker it injects and dies with:

   ```
   System.InvalidOperationException: Sequence contains no matching element
      at IronBrew1.Obfuscation.VM.SecurityPipeline.EnableSecurity(...) line 1339
   ```

   `patches/lopcodes.{h,c}` + `patches/lvm.c` add those opcodes with real VM semantics;
   `build.sh` compiles them into `out/LuaCompiler-O.so`. `--no-security` does **not** bypass
   this stage.
3. **`darklua` is missing.** `IronBrew.Obfuscate` shells out to `darklua process --config …`
   for the LUAU→5.1 transpile (`+=`, `continue`, `::type::`, …). Its binary is a GitHub
   release asset (blocked), so `darklua.js` reproduces the rule pipeline via `darklua-wasm`.
   The wasm build is narrower than 0.19: `convert_luau_number`, `remove_floor_division`,
   `remove_attribute`, `remove_unused_variable`, `remove_continue` are skipped. Consequence:
   input still using Luau-only syntax after those rules (`continue`, `//`, typed arrays)
   will fail the Lua 5.1 parse.
4. **No .NET runtime installable.** `fetch-dotnet.sh` pulls a trimmed 8.0.3 runtime from a
   public repo that vendors it, pinned by SHA. Any existing host works too:
   `DOTNET=/path/to/dotnet bash ironbrew1-linux/run.sh`.
5. **Source ≠ binary.** The prebuilt `IronBrew1.dll` carries opcodes (`PushCodeAndPerm`,
   `PushVMInternal`, `PushDecryptor`, …) that the `.cs` in the zip does not define, and it
   looks for a template marker the source does not emit — it is built from a later revision.
   Use the binary as shipped; rebuilding from source will not reproduce it.

## Caveat when running products on stock Lua 5.1

The generated loader unpacks its constants with a single `unpack(...)`, which exceeds
`LUAI_MAXCSTACK` (2048) in stock Lua 5.1. LUAU (the tool's default target) has no such limit.
For local testing, raise that limit in `luaconf.h` (nothing else needs changing).

## Adding a new runtime donor

`fetch-dotnet.sh` only assumes a public repo that vendors `dotnet` + `host/fxr/<ver>` +
`shared/Microsoft.NETCore.App/<ver>`. To repin, change `DONOR_REPO` / `DONOR_SHA` /
`DONOR_ROOT` and the version checks; keep the SHA, never a branch.

---

## 在 Luau / Lua 5.1 上验证产物（`环境.zip`）

`环境.zip`（仓库根目录，用户上传）带两套参考运行时：

| 二进制 | 版本 | `LUAI_MAXCSTACK` |
|---|---|---|
| `toolchains/bin/luau` | Luau 0.735 | 无此限制 |
| `toolchains/bin/luau-compile` | Luau 0.735 | — |
| `toolchains/bin/lua5.1` | Lua 5.1.5 | **8000**（不是默认的 2048，所以大常量表不爆栈） |

一键验证：

```bash
bash ironbrew1-linux/luau/test-luau.sh                        # 纯 Lua 程序
bash ironbrew1-linux/luau/test-luau.sh my.lua rbx             # Roblox 脚本，带桩
```

`luau/test-luau.sh` 会解出工具链、重新混淆、然后让三个产物分别跑 `luau` 和 `lua5.1`，
最后再让 `luau-compile` 编译一遍。

## 已实测结论

纯 Lua 程序（循环 / 函数 / `ipairs` / `setmetatable` / `pcall`）：

```
out / out_comp / out_dyncomp × {luau, lua5.1.5, luau-compile}   → ALL PASS
```

Roblox 演示 `sample/test.lua` + `luau/roblox-stub.lua`：

```
== 原版基线（未混淆）: 18 行输出 ==
== out        == OK luau（与原版逐行一致，18 行）  OK lua5.1.5（前 15 行一致）  OK luau-compile
== out_comp   == OK luau（18 行）                  OK lua5.1.5（前 15 行一致）  OK luau-compile
== out_dyncomp== OK luau（18 行）                  OK lua5.1.5（前 15 行一致）  OK luau-compile
ALL PASS
```

**混淆产物在 Luau 上的输出与未混淆原版逐行完全一致**（唯一排除的一行是 `math.random`
的结果，本来就不该一致）。`lua5.1.5` 跑到第 15 行后停住，因为原版脚本本身用了 Luau 专有
的 `math.round` —— 原版在 `lua5.1` 上同样停在那里，不是混淆造成的。

## Roblox 桩要点（`luau/roblox-stub.lua`）

混淆器生成的反篡改门会**真的校验** Roblox 数学：

```lua
Vector3(-5,4,-3):Cross(Vector3(2,-6,7))      -- 必须是 (10, 29, 22)
Vector3(-5,4,-3):Dot(Vector3(7,-3,9))        -- 必须是 -74
CFrame(5,-7,11):PointToWorldSpace(Vector3(2,3,-4))  -- 必须是 (7, -4, 7)
Rect(-8,12,14,19)  -- Min.X == -8, Max.Y == 19
NumberRange(-11, 39) -- Min/Max
```

任何一项不对，`tamperBad = 1`，脚本进入 `for _=1,37 do for _=1,9000000000 do ... end end`
的炸弹循环 —— 表现为**没有任何输出、吃满内存后被 OOM 杀掉**（实测约 32 秒）。
所以桩里这些类的数值是精确实现的，其余 Roblox API 才是"万能对象"。

这也顺带证明了混淆器的**反篡改检测是真的有效**，而不是摆设。
