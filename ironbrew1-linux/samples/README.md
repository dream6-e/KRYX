# 混淆样本

| 文件 | 说明 |
|---|---|
| `hello.lua` / `hello.obf.lua` | 最小用例：一行 print + 一个循环 |
| `fib.lua` / `fib.obf.lua` | 递归 |
| `demo.lua` / `demo.obf.lua` | 排序、递归、字符串、循环、pcall 五类 |

`*.obf.lua` 由带 ＫＹＸ 水印的混淆器生成（`bootstrap.sh` 构建的那个），
每份都含水印，且水印被改动后会 OOM 炸弹（exit 137）。

## 复验

```bash
bash ironbrew1-linux/samples/check.sh
```

逐份比对「原文件输出」与「混淆后输出」（Lua 5.1 和 Luau 两个解释器都要一致），
同时确认水印存在。需要先跑过 `bootstrap.sh`。

## 注意

产物约 180 KB，因为混淆器把整个 VM 运行时内联进去了 —— 这是 IronBrew 的正常形态，
不是样本本身大。

`.obf.lua` 每次重新生成都会不同（种子随机、变量名随机），所以这些是**快照**，
不是可以复现的构建产物。要重新生成：

```bash
cd '/tmp/ib1-native/Ironbrew 1/IronBrew1 CLI/bin/Release/net8.0'
/tmp/sdk/dotnet 'IronBrew1 CLI.dll' /path/to/ironbrew1-linux/samples/demo.lua
cp out.lua /path/to/ironbrew1-linux/samples/demo.obf.lua
```
