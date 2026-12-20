local function mem()
    collectgarbage("collect"); collectgarbage("collect")
    return collectgarbage("count")
end

local base = mem()

local FLAT = {}
for i = 0, 15 do for j = 0, 15 do for m = 0, 15 do
    local r, bit, x, y, z = 0, 1, i, j, m
    for k = 1, 4 do
        local bx, by, bz = x % 2, y % 2, z % 2
        if bx + by + bz == 2 then r = r + bit end
        x = (x - bx) / 2; y = (y - by) / 2; z = (z - bz) / 2; bit = bit * 2
    end
    FLAT[i * 256 + j * 16 + m] = r
end end end
local after_flat = mem()

local NEST = {}
for i = 0, 15 do NEST[i] = {} for j = 0, 15 do NEST[i][j] = {} for m = 0, 15 do
    local r, bit, x, y, z = 0, 1, i, j, m
    for k = 1, 4 do
        local bx, by, bz = x % 2, y % 2, z % 2
        if bx + by + bz == 2 then r = r + bit end
        x = (x - bx) / 2; y = (y - by) / 2; z = (z - bz) / 2; bit = bit * 2
    end
    NEST[i][j][m] = r
end end end
local after_nest = mem()

print(string.format('flat table : %7.1f KB  (1 table, 4096 slots)', after_flat - base))
print(string.format('nested     : %7.1f KB  (257 tables, 4096 slots)', after_nest - after_flat))
