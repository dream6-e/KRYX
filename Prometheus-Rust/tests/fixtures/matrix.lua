-- matrix.lua -- nested tables, numeric loops, string building.
local function make(n, m)
    local a = {}
    for i = 1, n do
        a[i] = {}
        for j = 1, m do
            a[i][j] = (i * 3 + j * 7) % 11
        end
    end
    return a
end

local function mul(a, b)
    local n, m, p = #a, #b, #b[1]
    local c = {}
    for i = 1, n do
        c[i] = {}
        for j = 1, p do
            local s = 0
            for k = 1, m do s = s + a[i][k] * b[k][j] end
            c[i][j] = s
        end
    end
    return c
end

local a = make(4, 4)
local b = make(4, 4)
local c = mul(a, b)

local rows = {}
for i = 1, #c do
    local cells = {}
    for j = 1, #c[i] do cells[j] = tostring(c[i][j]) end
    rows[i] = table.concat(cells, " ")
end
print(table.concat(rows, " / "))

local total = 0
for i = 1, #c do
    for j = 1, #c[i] do total = total + c[i][j] end
end
print("trace=" .. total)
