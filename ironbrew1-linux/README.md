# IronBrew 1 — reproducible Linux runner

`Ironbrew 1.zip` is source + build output for a .NET 8 Lua/Luau obfuscator. It does not run
as shipped (see *Why it breaks* below). This directory makes it **one command from a clean
sandbox**, with every third-party input pinned.

```bash
bash ironbrew1-linux/run.sh                 # sample input -> out/out*.lua   (~8 s cold)
bash ironbrew1-linux/run.sh my_script.lua   # your input
```

Requires only what a stock sandbox already has: `git`, `unzip`, `gcc`, `node`, `curl`.
Everything lands in `/tmp` (runtime, node_modules, staging); the repo stays small.

## What is pinned

| input | pin | where |
|---|---|---|
| .NET 8 runtime | commit `3a23181bf600e9aec4b8ed9010fc0126ef331b2b` of `kus/cs2-modded-server`, 3 paths sparse-checked out | `fetch-dotnet.sh` |
| darklua shim | `darklua-wasm@0.1.0` tarball, sha256 `5cc7383e…` | `vendor/` + `vendor/CHECKSUMS.sha256` |
| Lua source | `lua-5.1.1.tar.gz`, sha256 `df4fedfa…` | `patches/` + `CHECKSUMS.sha256` |
| IronBrew binary | shipped inside `Ironbrew 1.zip`, used untouched | repo root |
| dotnet.com / nuget.org / apt / GitHub release assets / docker | **unreachable from the sandbox** | — |

`run.sh` verifies the checksums first and aborts on mismatch. `fetch-dotnet.sh` re-runs are a
no-op (`already present`). `LuaCompiler-O.so` is committed and byte-identical when rebuilt
(sha256 `ea7e00ec…`), so a cold build and a warm one agree.

## Layout

```
ironbrew1-linux/
├── run.sh              fetch runtime -> build -> obfuscate   (entry point)
├── fetch-dotnet.sh     pinned .NET 8 from GitHub            -> /tmp/ironbrew1-dotnet
├── build.sh            LuaCompiler-O.so + stage CLI + obfuscate
├── darklua.js          darklua CLI shim over darklua-wasm
├── extract-test.sh     pull sample/test.lua out of the zip
├── vendor/             darklua-wasm-0.1.0.tgz + CHECKSUMS.sha256
├── patches/            lopcodes.{h,c}, lvm.c (opcode patch) + lua-5.1.1.tar.gz
├── sample/test.lua     the Roblox demo from the zip
├── out/                LuaCompiler-O.so + out.lua / out_comp.lua / out_dyncomp.lua
└── README.md
```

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
