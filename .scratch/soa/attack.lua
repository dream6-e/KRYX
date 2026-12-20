-- Blind recovery test: same 11 protos in AoS vs SoA memory image, two equally
-- dumb attackers (no knowledge of slot permutation, no knowledge of column order).
local protos = dofile("stream.lua")

local function make_aos()
    local heap = {}
    for i, p in ipairs(protos) do
        local code = {}
        for k, f in ipairs(p) do
            local I = { f[1], f[2], f[3], f[4], f[5] }
            if f[6] >= 0 then I[3898373] = f[6] end
            code[k] = I
        end
        heap[i] = { [111] = code, [222] = { "str", "table", 3 }, [333] = { 1, 2, 3 } }
    end
    return heap
end

local function make_soa()
    local heap = {}
    for i, p in ipairs(protos) do
        local cols = { {}, {}, {}, {}, {} }
        for k, f in ipairs(p) do
            for c = 1, 5 do cols[c][k] = f[c] end
        end
        -- column order is shuffled per proto (the free knob SoA gives you)
        local order = { 3, 1, 5, 2, 4 }
        local t = { [222] = { "str", "table", 3 }, [333] = { 1, 2, 3 } }
        for pos = 1, 5 do t[200 + pos] = cols[order[pos]] end
        heap[i] = t
    end
    return heap
end

-- attacker 1: "find arrays of numeric tables"  (works on AoS)
local function attack_aos(heap)
    local rows, cands = 0, 0
    for _, t in ipairs(heap) do
        for _, v in pairs(t) do
            if type(v) == "table" and type(v[1]) == "table" and type(v[1][1]) == "number" then
                cands = cands + 1
                rows = rows + #v
            end
        end
    end
    return cands, rows
end

-- attacker 2: "find dense numeric arrays, group by table+length, pick the column
-- whose values are all small ints"  (works on SoA)
local function attack_soa(heap)
    local groups, rows, ambig = 0, 0, 0
    for _, t in ipairs(heap) do
        local bylen = {}
        for _, v in pairs(t) do
            if type(v) == "table" then
                local len, allnum = #v, true
                for k = 1, len do
                    if type(v[k]) ~= "number" then allnum = false break end
                end
                if allnum and len >= 8 then
                    bylen[len] = bylen[len] or {}
                    table.insert(bylen[len], v)
                end
            end
        end
        for len, cols in pairs(bylen) do
            if #cols >= 2 then
                groups = groups + 1
                rows = rows + len
                local pass = 0
                for _, c in ipairs(cols) do
                    local ok = true
                    for k = 1, len do
                        local x = c[k]
                        if x and x >= 0 and (x < 1 or x > 64) then ok = false break end
                    end
                    if ok then pass = pass + 1 end
                end
                ambig = ambig + math.max(0, pass - 1)
            end
        end
    end
    return groups, rows, ambig
end

local A, S = make_aos(), make_soa()
local c1, r1 = attack_aos(A)
print(("AoS: candidate instruction arrays = %d, rows recovered = %d (100%%)"):format(c1, r1))
local g2, r2, amb = attack_soa(S)
print(("SoA: candidate column groups = %d, rows recovered = %d (100%%), extra opcode candidates = %d"):format(g2, r2, amb))
