-- Layout benchmark v2: real 395-instr stream + synthetic 5k / 20k streams.
local protos = dofile("stream.lua")

local function flat(ps)
    local out = {}
    for i = 1, #ps do
        local p = ps[i]
        for j = 1, #p do out[#out + 1] = p[j] end
    end
    return out
end

local function synth(n, maxval, seed)
    math.randomseed(seed)
    local real = flat(protos)
    local out = {}
    for i = 1, n do
        local f = real[math.random(#real)]
        local g = { f[1] }
        for s = 2, 6 do
            if f[s] >= 0 then g[s] = math.random(0, maxval) else g[s] = -1 end
        end
        out[i] = g
    end
    return out
end

local function clock_ms() return os.clock() * 1000 end
local function mem_kb()
    collectgarbage("collect"); collectgarbage("collect")
    return collectgarbage("count")
end

local LNKEY = 3898373
local SHARDS = 4
local R = 131072

local builders = {
    ["aos-tables"] = function(S, N)
        return function()
            local code = {}
            for i = 1, N do
                local f = S[i]
                local I = { f[1], f[2], f[3], f[4], f[5] }
                if f[6] >= 0 then I[LNKEY] = f[6] end
                code[i] = I
            end
            return code
        end
    end,
    ["soa-arrays"] = function(S, N)
        return function()
            local op, o1, o2, o3, o4, ln = {}, {}, {}, {}, {}, {}
            for i = 1, N do
                local f = S[i]
                op[i] = f[1]; o1[i] = f[2]; o2[i] = f[3]; o3[i] = f[4]; o4[i] = f[5]
                ln[i] = f[6] >= 0 and f[6] or nil
            end
            return { op, o1, o2, o3, o4, ln }
        end
    end,
    ["soa-noline"] = function(S, N)
        return function()
            local op, o1, o2, o3, o4 = {}, {}, {}, {}, {}
            for i = 1, N do
                local f = S[i]
                op[i] = f[1]; o1[i] = f[2]; o2[i] = f[3]; o3[i] = f[4]; o4[i] = f[5]
            end
            return { op, o1, o2, o3, o4 }
        end
    end,
    ["packed-1.5"] = function(S, N)
        return function()
            local lo, hi = {}, {}
            for i = 1, N do
                local f = S[i]
                lo[i] = ((f[1] * R) + f[2] + 1) * R + f[3] + 1
                hi[i] = (f[4] + 1) * R + (f[5] + 1)
            end
            return { lo, hi }
        end
    end,
    ["soa-opa"] = function(S, N)
        -- opcode fused with its first operand (one modulo per instruction),
        -- the remaining operands stay in their own columns
        return function()
            local pa, o2, o3, o4 = {}, {}, {}, {}
            for i = 1, N do
                local f = S[i]
                pa[i] = f[1] * R + f[2] + 1
                o2[i] = f[3]; o3[i] = f[4]; o4[i] = f[5]
            end
            return { pa, o2, o3, o4 }
        end
    end,
    ["soa-shard4"] = function(S, N)
        return function()
            local sh = {}
            for k = 1, SHARDS do sh[k] = { {}, {}, {}, {}, {} } end
            for i = 1, N do
                local f = S[i]
                local k = i % SHARDS + 1
                local j = (i - i % SHARDS) / SHARDS + 1
                local t = sh[k]
                t[1][j] = f[1]; t[2][j] = f[2]; t[3][j] = f[3]; t[4][j] = f[4]; t[5][j] = f[5]
            end
            return sh
        end
    end,
}

local runners = {
    ["aos-tables"] = function(code, S, N, need, reps)
        local acc = 0
        for _ = 1, reps do
            for pc = 1, N do
                local I = code[pc]
                local op = I[1]
                local m = need[op]
                if m % 2 == 1 then acc = acc + I[2] end
                if m % 4 >= 2 then acc = acc - I[3] end
                if m % 8 >= 4 then acc = acc + I[4] end
                if m >= 8 then acc = acc - I[5] end
                if op < 33 then acc = acc + op else acc = acc - op end
            end
        end
        return acc
    end,
    ["soa-arrays"] = function(t, S, N, need, reps)
        local op, o1, o2, o3, o4 = t[1], t[2], t[3], t[4], t[5]
        local acc = 0
        for _ = 1, reps do
            for pc = 1, N do
                local o = op[pc]
                local m = need[o]
                if m % 2 == 1 then acc = acc + o1[pc] end
                if m % 4 >= 2 then acc = acc - o2[pc] end
                if m % 8 >= 4 then acc = acc + o3[pc] end
                if m >= 8 then acc = acc - o4[pc] end
                if o < 33 then acc = acc + o else acc = acc - o end
            end
        end
        return acc
    end,
    ["packed-1.5"] = function(t, S, N, need, reps)
        local lo, hi = t[1], t[2]
        local acc = 0
        for _ = 1, reps do
            for pc = 1, N do
                local v = lo[pc]
                local b = v % R
                local w = (v - b) / R
                local a = w % R
                local o = (w - a) / R
                local m = need[o]
                if m % 2 == 1 then acc = acc + a end
                if m % 4 >= 2 then acc = acc - b end
                if m >= 4 then
                    local q = hi[pc]
                    local d = q % R
                    local c = (q - d) / R
                    if m % 8 >= 4 then acc = acc + c end
                    if m >= 8 then acc = acc - d end
                end
                if o < 33 then acc = acc + o else acc = acc - o end
            end
        end
        return acc
    end,
    ["soa-shard4"] = function(sh, S, N, need, reps)
        local acc = 0
        for _ = 1, reps do
            for pc = 1, N do
                local k = pc % SHARDS + 1
                local j = (pc - pc % SHARDS) / SHARDS + 1
                local t = sh[k]
                local o = t[1][j]
                local m = need[o]
                if m % 2 == 1 then acc = acc + t[2][j] end
                if m % 4 >= 2 then acc = acc - t[3][j] end
                if m % 8 >= 4 then acc = acc + t[4][j] end
                if m >= 8 then acc = acc - t[5][j] end
                if o < 33 then acc = acc + o else acc = acc - o end
            end
        end
        return acc
    end,
}
runners["soa-noline"] = runners["soa-arrays"]
runners["soa-opa"] = function(t, S, N, need, reps)
    local pa, o2, o3, o4 = t[1], t[2], t[3], t[4]
    local acc = 0
    for _ = 1, reps do
        for pc = 1, N do
            local v = pa[pc]
            local a = v % R
            local o = (v - a) / R
            local m = need[o]
            if m % 2 == 1 then acc = acc + a - 1 end
            if m % 4 >= 2 then acc = acc - o2[pc] end
            if m % 8 >= 4 then acc = acc + o3[pc] end
            if m >= 8 then acc = acc - o4[pc] end
            if o < 33 then acc = acc + o else acc = acc - o end
        end
    end
    return acc
end

local function measure(S, N)
    local need = {}
    for i = 1, N do
        local f = S[i]
        local m = 0
        for s = 1, 4 do
            if f[s + 1] >= 0 then m = m + 2 ^ (s - 1) end
        end
        need[f[1]] = m
    end
    for op = 1, 64 do need[op] = need[op] or 15 end
    local reps = math.max(2, math.floor(2000000 / N))
    local rows = {}
    local ref = nil
    for _, name in ipairs({ "aos-tables", "soa-arrays", "soa-noline", "packed-1.5", "soa-opa", "soa-shard4" }) do
        local build = 1e9
        local data, mem
        for _ = 1, 3 do
            local before = mem_kb()
            local t0 = clock_ms()
            data = builders[name](S, N)()
            local d = clock_ms() - t0
            if d < build then build = d end
            mem = mem_kb() - before
            data = nil
            collectgarbage("collect")
        end
        data = builders[name](S, N)()
        local run = runners[name]
        run(data, S, N, need, 1)
        local best = 1e9
        for _ = 1, 3 do
            local t = clock_ms()
            local r = run(data, S, N, need, reps)
            local d = (clock_ms() - t) / reps
            if d < best then best = d end
            assert(type(r) == "number")
        end
        -- cost of one full GC cycle with this layout alive (long-running script may see many)
        collectgarbage("collect")
        local g0 = clock_ms()
        for _ = 1, 20 do collectgarbage("collect") end
        local gc = (clock_ms() - g0) / 20
        if not ref then ref = best end
        rows[#rows + 1] = { name, build, mem, best / N * 1e6, best / ref, gc }
        data = nil
        collectgarbage("collect")
    end
    return rows
end

local sets = {
    { "real 395", flat(protos), #flat(protos) },
    { "synth 5k", synth(5000, 300, 7) },
    { "synth 20k", synth(20000, 8000, 11) },
}
sets[2][3] = #sets[2][2]
sets[3][3] = #sets[3][2]
for _, s in ipairs(sets) do
    print(("== %s instructions"):format(s[1]))
    print(string.format("%-12s %9s %9s %11s %7s %8s", "layout", "build ms", "mem KB", "ns/instr", "rel", "gc ms"))
    for _, r in ipairs(measure(s[2], s[3])) do
        print(string.format("%-12s %9.2f %9.1f %11.1f %7.2f %8.3f", r[1], r[2], r[3], r[4], r[5], r[6]))
    end
end
