-- Layout microbenchmark: same instruction stream, different memory layouts.
-- Measures build cost, memory footprint and per-instruction fetch cost.
-- Only the layout differs; the "handler" work is identical across variants.
local protos = dofile("stream.lua")

local function flat()
    local out = {}
    for i = 1, #protos do
        local p = protos[i]
        for j = 1, #p do out[#out + 1] = p[j] end
    end
    return out
end
local STREAM = flat()
local N = #STREAM

-- how many operands each opcode really reads (bitmask over slots 2..5)
local NEED = {}
for i = 1, N do
    local f = STREAM[i]
    local m = 0
    for s = 1, 4 do
        if f[s + 1] >= 0 then m = m + 2 ^ (s - 1) end
    end
    NEED[f[1]] = m
end
for op = 1, 64 do NEED[op] = NEED[op] or 15 end

local LNKEY = 3898373

local function clock_ms() return os.clock() * 1000 end
local function mem_kb()
    collectgarbage("collect"); collectgarbage("collect")
    return collectgarbage("count")
end

-- ---------- builders ----------
local function build_aos()
    local code = {}
    for i = 1, N do
        local f = STREAM[i]
        local I = { f[1], f[2], f[3], f[4], f[5] }
        if f[6] >= 0 then I[LNKEY] = f[6] end
        code[i] = I
    end
    return code
end

local function build_soa()
    local op, o1, o2, o3, o4, ln = {}, {}, {}, {}, {}, {}
    for i = 1, N do
        local f = STREAM[i]
        op[i] = f[1]; o1[i] = f[2]; o2[i] = f[3]; o3[i] = f[4]; o4[i] = f[5]
        if f[6] >= 0 then ln[i] = f[6] end
    end
    return { op = op, o1 = o1, o2 = o2, o3 = o3, o4 = o4, ln = ln }
end

local function build_soa_dense()
    -- same as above but slot arrays are plain locals inside the interpreter frame
    return build_soa()
end

local function build_packed()
    -- opcode + 2 operands in one double (each field <= 2^17), the rest in arrays
    local lo, hi = {}, {}
    for i = 1, N do
        local f = STREAM[i]
        local a = f[2] + 1
        local b = f[3] + 1
        lo[i] = ((f[1] * 131072) + a) * 131072 + b
        hi[i] = (f[4] + 1) * 131072 + (f[5] + 1)
    end
    return { lo = lo, hi = hi }
end

local SHARDS = 4
local function build_sharded()
    local s = {}
    for k = 1, SHARDS do
        s[k] = { op = {}, o1 = {}, o2 = {}, o3 = {}, o4 = {} }
    end
    for i = 1, N do
        local f = STREAM[i]
        local k = i % SHARDS + 1
        local j = (i - i % SHARDS) / SHARDS + 1
        local t = s[k]
        t.op[j] = f[1]; t.o1[j] = f[2]; t.o2[j] = f[3]; t.o3[j] = f[4]; t.o4[j] = f[5]
    end
    return s
end

-- ---------- interpreters (fetch cost only) ----------
local function run_aos(code, reps)
    local acc = 0
    for _ = 1, reps do
        for pc = 1, N do
            local I = code[pc]
            local op = I[1]
            local m = NEED[op]
            if m % 2 == 1 then acc = acc + I[2] end
            if m % 4 >= 2 then acc = acc - I[3] end
            if m % 8 >= 4 then acc = acc + I[4] end
            if m >= 8 then acc = acc - I[5] end
            if op < 33 then acc = acc + op else acc = acc - op end
        end
    end
    return acc
end

local function run_soa(s, reps)
    local op, o1, o2, o3, o4 = s.op, s.o1, s.o2, s.o3, s.o4
    local acc = 0
    for _ = 1, reps do
        for pc = 1, N do
            local o = op[pc]
            local m = NEED[o]
            if m % 2 == 1 then acc = acc + o1[pc] end
            if m % 4 >= 2 then acc = acc - o2[pc] end
            if m % 8 >= 4 then acc = acc + o3[pc] end
            if m >= 8 then acc = acc - o4[pc] end
            if o < 33 then acc = acc + o else acc = acc - o end
        end
    end
    return acc
end

local function run_packed(s, reps)
    local lo, hi = s.lo, s.hi
    local acc = 0
    for _ = 1, reps do
        for pc = 1, N do
            local v = lo[pc]
            local b = v % 131072
            local t = (v - b) / 131072
            local a = t % 131072
            local o = (t - a) / 131072
            local m = NEED[o]
            if m % 2 == 1 then acc = acc + a - 1 end
            if m % 4 >= 2 then acc = acc - b + 1 end
            if m >= 4 then
                local w = hi[pc]
                local d = w % 131072
                local c = (w - d) / 131072
                if m % 8 >= 4 then acc = acc + c - 1 end
                if m >= 8 then acc = acc - d + 1 end
            end
            if o < 33 then acc = acc + o else acc = acc - o end
        end
    end
    return acc
end

local function run_sharded(s, reps)
    local acc = 0
    for _ = 1, reps do
        for pc = 1, N do
            local k = pc % SHARDS + 1
            local j = (pc - pc % SHARDS) / SHARDS + 1
            local t = s[k]
            local o = t.op[j]
            local m = NEED[o]
            if m % 2 == 1 then acc = acc + t.o1[j] end
            if m % 4 >= 2 then acc = acc - t.o2[j] end
            if m % 8 >= 4 then acc = acc + t.o3[j] end
            if m >= 8 then acc = acc - t.o4[j] end
            if o < 33 then acc = acc + o else acc = acc - o end
        end
    end
    return acc
end

-- ---------- driver ----------
local function bench(name, build, run, reps)
    local before = mem_kb()
    local t0 = clock_ms()
    local data = build()
    local build_ms = clock_ms() - t0
    local mem = mem_kb() - before
    run(data, 1) -- warm up
    local best = 1e9
    for _ = 1, 5 do
        local t = clock_ms()
        local r = run(data, reps)
        local d = clock_ms() - t
        if d < best then best = d end
        assert(type(r) == "number")
    end
    data = nil
    collectgarbage("collect")
    print(string.format("%-14s %8.2f ms  %8.1f KB  %8.1f ns/instr", name, build_ms, mem, best / reps / N * 1e6))
    return best
end

print(string.format("stream: %d instructions, %d opcodes", N, (function() local c = {} for i = 1, N do c[STREAM[i][1]] = true end local n = 0 for _ in pairs(c) do n = n + 1 end return n end)()))
local REPS = 400
bench("aos-tables", build_aos, run_aos, REPS)
bench("soa-arrays", build_soa, run_soa, REPS)
bench("packed-1.5", build_packed, run_packed, REPS)
bench("soa-shard4", build_sharded, run_sharded, REPS)
