-- 供 bash 循环调用：打印一次 gatherEntropy 的所有字（16 进制）
local core = require("./stream_cipher_core")
local I = core.internals
local t = {}
for i, w in ipairs(I.gatherEntropy()) do t[i] = string.format("%08x", w) end
print(table.concat(t, " "))
