-- state_machine.lua -- repeat/while/goto-free control flow plus string ops.
local transitions = {
    start = { tick = "running" },
    running = { tick = "running", halt = "done" },
    done = {},
}

local state = "start"
local steps, log = 0, {}

while state ~= "done" and steps < 8 do
    steps = steps + 1
    log[#log + 1] = state
    local nxt
    if steps == 4 then
        nxt = transitions[state].halt
    else
        nxt = transitions[state].tick
    end
    state = nxt or "done"
end

print("state=" .. state .. " steps=" .. steps)
print("path=" .. table.concat(log, ">"))

local s = "the quick brown fox"
local rev = s:reverse()
print("rev=" .. rev)
print("sub=" .. s:sub(5, 9) .. " len=" .. #s)

local n = 0
repeat
    n = n + 3
until n >= 15
print("repeat=" .. n)
