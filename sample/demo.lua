-- IKRX 混淆示例：覆盖字符串常量、闭包、循环、表、可变参数等常见写法。
-- 运行: lua5.1 demo.lua

local AppName = "KRYX Sample"
local Version = "1.0.0"

-- 闭包 + 计数器
local function makeCounter(start)
    local n = start or 0
    return function(step)
        n = n + (step or 1)
        return n
    end
end

-- 可变参数 + 递归
local function sum(...)
    local total = 0
    for i = 1, select("#", ...) do
        total = total + select(i, ...)
    end
    return total
end

-- 表操作
local function join(tbl, sep)
    local out = {}
    for i = 1, #tbl do
        out[i] = tostring(tbl[i])
    end
    return table.concat(out, sep)
end

local counter = makeCounter(10)

print(string.format("%s v%s", AppName, Version))
print("counter:", counter(), counter(5), counter())
print("sum:", sum(1, 2, 3, 4, 5))
print("join:", join({"alpha", "beta", "gamma"}, "-"))

local squares = {}
for i = 1, 5 do
    squares[i] = i * i
end
print("squares:", join(squares, ","))

local words = {"the", "quick", "brown", "fox"}
local sentence = ""
for _, w in ipairs(words) do
    sentence = sentence .. w .. " "
end
print("sentence:", (sentence:gsub("%s+$", "")))

print("done")
