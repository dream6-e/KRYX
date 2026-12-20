-- mixed workload: numeric loops, tables, strings, closures, metatables, recursion
local function fib(n) if n < 2 then return n end return fib(n - 1) + fib(n - 2) end
local function sieve(n)
    local mark = {}
    local count = 0
    for i = 2, n do
        if not mark[i] then
            count = count + 1
            for j = i * i, n, i do mark[j] = true end
        end
    end
    return count
end
local function mat(n)
    local a, b, c = {}, {}, {}
    for i = 1, n do a[i], b[i], c[i] = {}, {}, {} end
    for i = 1, n do for j = 1, n do a[i][j] = (i * j) % 7; b[i][j] = (i + j) % 5 end end
    local s = 0
    for i = 1, n do
        for j = 1, n do
            local acc = 0
            for k = 1, n do acc = acc + a[i][k] * b[k][j] end
            c[i][j] = acc
            s = s + acc % 13
        end
    end
    return s
end
local function strings(n)
    local parts = {}
    for i = 1, n do parts[i] = string.rep(string.char(65 + i % 26), i % 7) .. tostring(i) end
    local t = table.concat(parts, ",")
    return #t, t:sub(1, 32):upper(), select("#", t:find("a", 1, true))
end
local Point = {}
Point.__index = Point
function Point.new(x, y) return setmetatable({ x = x, y = y }, Point) end
function Point:len2() return self.x * self.x + self.y * self.y end
local function objs(n)
    local acc = 0
    for i = 1, n do
        local p = Point.new(i % 17, i % 23)
        acc = acc + p:len2()
    end
    return acc
end
local function closures(n)
    local fns = {}
    for i = 1, n do fns[i] = function(x) return x + i end end
    local s = 0
    for i = 1, n do s = s + fns[i](i) end
    return s
end
local total = 0
for round = 1, 3 do
    total = total + fib(14) + sieve(600) + mat(9) + select(1, strings(120)) + objs(400) + closures(200)
end
print("bench", total)
