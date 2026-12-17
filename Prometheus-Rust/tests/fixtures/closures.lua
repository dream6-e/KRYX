-- closures.lua -- upvalues, closures, varargs and method calls.
local function make_counter(start)
    local n = start
    return {
        inc = function(by) n = n + (by or 1) return n end,
        get = function() return n end,
    }
end

local c = make_counter(10)
c.inc()
c.inc(5)
print("counter=" .. c.get())

local function sum(...)
    local t = { ... }
    local s = 0
    for i = 1, #t do s = s + t[i] end
    return s
end
print("sum=" .. sum(1, 2, 3, 4, 5))

local obj = { value = 0 }
function obj:add(v) self.value = self.value + v return self end
print("chain=" .. tostring(obj:add(2):add(3).value))

local words = { "alpha", "beta", "gamma" }
local out = {}
for i = #words, 1, -1 do out[#out + 1] = words[i]:upper() end
print(table.concat(out, ","))
