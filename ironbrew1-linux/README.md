# IronBrew 1 — running the zip on Linux

`Ironbrew 1.zip` ships **only source + build output**: a .NET 8 C# obfuscator. Two things it
needs are missing and the sandbox is offline, so the run has to be stitched together. This
directory does that and keeps the produced artifacts.

```
ironbrew1-linux/
├── build.sh            one-shot: native lib -> stage CLI -> obfuscate test.lua
├── extract-test.sh     pulls test.lua out of the zip
├── darklua.js          darklua CLI shim (rules part of darkluaconfig.json) via darklua-wasm
├── sample/test.lua     the Roblox demo script from the zip
├── out/LuaCompiler-O.so        Lua 5.1.1 + IronBrew opcode table (patched build)
└── out/out*.lua                the obfuscated products
```

## Result

The project **does produce obfuscated output** once the missing native library is built.
`test.lua` (12.8 KB Roblox GUI demo) becomes a single-line 215 KB VM blob:

```
-- this file was generated using ironbrew1
return(function(a,b,c,d,e,f,g,h,i,j,j,k,l,m,n,o,o,o,o,p,q,...)local r={70423,17554,-78386,...
```

| product | flags | size |
|---|---|---|
| `out/out.lua` | default | 214 768 B |
| `out/out_comp.lua` | `--compression` | 152 165 B |
| `out/out_dyncomp.lua` | `--dynamic-opcodes --compression` | 146 879 B |

All three pass a Lua 5.1 syntax check. A trivial `print("hi")` input produces a 184 KB blob
that actually executes and prints `hi`, so the generated VM and constant decryption work.
The Roblox demo itself can't finish outside Roblox — it dies inside the VM's environment
lookup (`attempt to index a nil value`) because `game`, `Instance`, `UDim2`, … don't exist.
Output is intentionally randomised, so two runs of the same input give different bytes.

## Why it does not run out of the box

1. **`LuaCompiler-O` (native Lua) is not in the zip.** `LuaCompiler.cs` P/Invokes a library
   with a *non-standard* ABI: `lua_*` / `luaL_*` names, plus the C# side re-implements
   `string.dump`'s layout. A plain `liblua5.1.so` is close but not usable as-is.
2. **It is not stock Lua 5.1 either.** `IronBrew1.Bytecode.Opcode` inserts seven extra
   opcodes after `POW` (`BOR BAND BXOR BLSHFT BRSHFT BNOT INTDIV` → 45 opcodes where 5.1 has
   38). With a stock build, every instruction from `POW` up decodes as the wrong opcode, so
   `SecurityPipeline` cannot find the `JMP B == -1` marker it inserts into the anti-tamper
   prologue and the run always dies with:

   ```
   System.InvalidOperationException: Sequence contains no matching element
      at IronBrew1.Obfuscation.VM.SecurityPipeline.EnableSecurity(...) line 1339
   ```

   `patches/lopcodes.{h,c}`, `patches/lvm.c` add those opcodes (with real VM semantics), and
   `build.sh` compiles them into `out/LuaCompiler-O.so`. With that library the whole
   pipeline succeeds. (`--no-security` cannot bypass it; the anti-tamper stage is not gated.)
3. **`darklua` is missing.** `IronBrew.Obfuscate` shells out to `darklua process --config …`
   for the LUAU→Lua 5.1 transpile (`+=`, `continue`, `::type::`, …). The real binary is a
   GitHub release asset, which this sandbox cannot reach; `darklua.js` reproduces the rule
   pipeline with the `darklua-wasm` npm package (`npm install darklua-wasm`). Its rule set is
   slightly narrower than 0.19 — `convert_luau_number`, `remove_floor_division`,
   `remove_attribute`, `remove_unused_variable`, `remove_continue` are skipped.
4. **No .NET runtime, no apt, no NuGet.** A portable .NET 8 host is enough to run the
   prebuilt DLL; `build.sh` takes it via `DOTNET=/path/to/dotnet`.
5. **Source ≠ binary.** The prebuilt `IronBrew1.dll` has a stripped PDB and uses opcodes
   (`PushCodeAndPerm`, `PushVMInternal`, `PushDecryptor`, `Add NNN`, …) that don't exist in
   the included `.cs`, and looks for the template marker `JMP B == -1` that the source
   doesn't insert — i.e. the binary is built from a different, later revision than the code
   in the zip. Use the binary as shipped.

## Running it

```bash
DOTNET=/path/to/dotnet bash ironbrew1-linux/build.sh
# then for your own input
cd ironbrew1-linux/.work/run
"DOTNET" "IronBrew1 CLI.dll" your_script.lua [--compression] [--dynamic-opcodes] \
    [--no-strings] [--no-security] [--platform <name>] [--watermark <text>]
# -> out.lua
```

`LuaCompiler-O.so` is ABI-compatible with the DLL, so it can be dropped next to any copy of
the CLI. It is the only piece that had to be rebuilt; `IronBrew1.dll` is used untouched.

## Caveat for stock Lua 5.1

The generated loader unpacks its constants with `unpack(...)` in one call, which exceeds
`LUAI_MAXCSTACK` (2048) in stock Lua 5.1. LUAU (the tool's default target) has no such
limit. For local testing the limit was raised (2 147 483) with no other change.
