-- Benchmark: enough work to measure, plain Lua 5.1 and Luau compatible.
-- Prints only the checksum at the end so the numbers can't be optimised away.

local function fib(n)
  if n < 2 then return n end
  return fib(n - 1) + fib(n - 2)
end

local function arraysum(t)
  local s = 0
  for i = 1, #t do s = s + t[i] end
  return s
end

local function strwork(n)
  local acc = 0
  for i = 1, n do
    local s = "item" .. i
    acc = acc + #s
    if s:sub(1, 2) == "it" then acc = acc + 1 end
  end
  return acc
end

local function tabwork(n)
  local t = {}
  for i = 1, n do t[i] = i * 3 end
  table.sort(t, function(a, b) return a > b end)
  local s = 0
  for i = 1, #t do s = s + t[i] end
  return s
end

local function closurework(n)
  local total = 0
  local function add(x) total = total + x end
  for i = 1, n do add(i) end
  return total
end

-- workloads sized so the whole run lands near a few seconds
local W = tonumber(os.getenv and os.getenv("BENCH_N") or "") or 1

local checksum = 0
checksum = checksum + fib(22)
checksum = checksum + arraysum({ 1, 2, 3, 4, 5, 6, 7, 8, 9, 10 })
checksum = checksum + strwork(2000 * W)
checksum = checksum + tabwork(2000 * W)
checksum = checksum + closurework(200000 * W)

print("checksum", checksum)
