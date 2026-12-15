-- 一个有点啰嗦的程序，用来看压缩器做了什么
local total = 0
local unused_counter = 0            -- 从没被读过
local function helper(amount)
    local doubled = amount * 2
    return doubled + total
end

local greetings = { "hello", "hi" }

for _, word in ipairs(greetings) do
    local line = word .. ", world"
    print(line, helper(#word))
end

function never_called(a, b)         -- 文件里没人调用它
    return a + b
end

local accumulator = { n = 0 }
function accumulator:add(value)
    self.n = self.n + value
    return self
end

print(accumulator:add(3):add(4).n)
print(("x"):rep(3), #{1, nil, 3})
