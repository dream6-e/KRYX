-- KRYX test sample: no Roblox API, runs under plain Lua 5.1 / Luau
local t = {5, 2, 8, 1, 9, 3}
table.sort(t)
print("sorted", table.concat(t, ","))

local function fib(n)
  if n < 2 then return n end
  return fib(n - 1) + fib(n - 2)
end
print("fib(20)", fib(20))

local s = "Hello World"
print(s:upper(), s:sub(1, 5), #s)

local sum = 0
for k = 1, 100 do sum = sum + k end
print("sum", sum)

local ok, err = pcall(function() error("boom") end)
print("pcall", ok, (tostring(err):gsub("^.-:%d+: ", "")))
