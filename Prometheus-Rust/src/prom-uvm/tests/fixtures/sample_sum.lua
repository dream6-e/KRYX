-- prom-uvm phase-1 slice sample (PLAN §15): locals, while, arithmetic,
-- global write/read, single return. Direct run prints nothing (the value
-- is the chunk return); the generated bench prints RESULT/COUNT lines.
local s = 0
local i = 1
while i <= 10 do
  s = s + i
  i = i + 1
end
answer = s * 2
return answer
