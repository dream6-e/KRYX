-- 演示用小程序：涵盖闭包、变长参数、泛型 for、方法调用、多返回值
local function counter(start)
    local n = start
    return function(step)
        n = n + (step or 1)
        return n
    end
end

local function sum(...)
    local total, count = 0, select('#', ...)
    for i = 1, count do
        total = total + (select(i, ...) or 0)
    end
    return total, count
end

local obj = {name = "ib2", hits = 0}
function obj:hit(times)
    self.hits = self.hits + times
    return self
end

local tick = counter(10)
print("counter:", tick(), tick(5), tick())

print("sum:", sum(1, 2, 3, nil, 5))

print("obj:", obj:hit(3):hit(4).hits, obj.name)

local t = {1, nil, 3, 4, nil, 6}
print("holes:", #t, t[1], t[3], t[6])
