# 混淆示例

`demo.lua` → `demo.obf.lua`，由仓库里的 IronBrew2（.NET 8）+ darklua 生成。

```bash
bash scripts/setup-dotnet8.sh                  # 一次性：装 .NET 8.0.428
bash scripts/build-ikrx.sh                     # 解包 + 构建（内部会装好 /usr/bin/luac、/usr/bin/darklua）
bash scripts/run-ikrx.sh sample/demo.lua sample/demo.obf.lua
```

## 对比

| | 文件 | 大小 |
|---|---|---|
| 源码 | `demo.lua` | 1,212 字节 |
| 混淆产物 | `demo.obf.lua` | 约 10.1 万字节（每构建浮动 ±5k；外壳 235 个成员：138 个字母键函数 + 11 个数字键函数 + 86 个库成员）（阈值走运行时字节表、handler 逐语句打散并编译成微指令表由第二层解释器执行，每次略有浮动） |

两边的输出逐字节一致：

```console
$ IKRX/toolchains/bin/lua5.1 sample/demo.lua
KRYX Sample v1.0.0
counter:        11      16      17
sum:    15
join:   alpha-beta-gamma
squares:        1,4,9,16,25
sentence:       the quick brown fox
done

$ IKRX/toolchains/bin/lua5.1 sample/demo.obf.lua
（同上，逐字节一致）
```

`demo.lua` 特意覆盖了字符串常量、闭包、可变参数（`select`）、表拼接、数值循环、
`ipairs` 遍历、`string.format` / `gsub` 等常见写法，用来验证常量加密与 VM 生成没有破坏语义。

payload 是一串 base85 字符（自定义 85 字符表、+1 偏移），开头 4 个字符是固定魔数头 `IKRX`（同时当字母表种子），
中间嵌一个显示成 `??????` 的水印，
运行时才换回 `ɯ` 并解码；产物正文是**单行**（去掉换行与冗余空白），变量与 VM 内部函数名全部重命名；
只剩 `string`/`table`/`bit`/`getfenv`/`_ENV` 这类必须按名调用的标准库符号。

产物第一行是 Luraph 15.2 同形状的外壳：

```lua
return setmetatable({[87]=function(j,...)local string,table,…=j[74],…; …VM… end,
                     uV=function(j,o,w,E,Z,h,Y,U)…end,[22]=loadstring,…},{}):AQ()(...)
```

235 个成员和 Luraph 15.2 一样是混排的：86 个 `[数字]=库成员`（VM 与 handler 会通过 `j[k]` 取用）、
11 个 `[数字]=function`（VM 本体 + 10 个小闭包）、138 个字母键函数（入口 + 137 个 135 B~2.9 KB 的状态片段）。
细节和逐项对照见仓库根目录 `DEPLOY.md` §3.6。

> 产物体积变大是 IronBrew2 的正常代价：它把字节码重写成自己的 VM 指令，再叠一层字符串解密，
> 加上每个 handler 都要带一张微指令表和一层共享解释器，所以小文件的膨胀率偏高；文件越大，膨胀率越低。
