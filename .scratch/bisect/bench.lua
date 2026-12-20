-- flat 4096 table vs nested 16x16x16 tables, as a 3-input bit function
local floor = math.floor
local clock = os.clock

local function build_flat()
    local T = {}
    for i = 0, 15 do
        for j = 0, 15 do
            for m = 0, 15 do
                local r, bit = 0, 1
                local x, y, z = i, j, m
                for k = 1, 4 do
                    local bx, by, bz = x % 2, y % 2, z % 2
                    if (bx + by + bz) == 2 then r = r + bit end
                    x = (x - bx) / 2
                    y = (y - by) / 2
                    z = (z - bz) / 2
                    bit = bit * 2
                end
                T[i * 256 + j * 16 + m] = r
            end
        end
    end
    return T
end

local function build_nest(use_floor)
    local T = {}
    for i = 0, 15 do
        T[i] = {}
        for j = 0, 15 do
            T[i][j] = {}
            for m = 0, 15 do
                local r, bit = 0, 1
                local x, y, z = i, j, m
                for k = 1, 4 do
                    local bx, by, bz = x % 2, y % 2, z % 2
                    if (bx + by + bz) == 2 then r = r + bit end
                    if use_floor then
                        x = floor(x / 2); y = floor(y / 2); z = floor(z / 2)
                    else
                        x = (x - bx) / 2; y = (y - by) / 2; z = (z - bz) / 2
                    end
                    bit = bit * 2
                end
                T[i][j][m] = r
            end
        end
    end
    return T
end

local t0 = clock()
local FLAT = build_flat()
local t_flat = clock() - t0
t0 = clock()
local NEST = build_nest(true)
local t_nest = clock() - t0

local function f_flat(a, b, c)          -- flat table, no floor
    local r, shift = 0, 1
    for i = 1, 8 do
        local a16 = a % 16
        local b16 = b % 16
        local c16 = c % 16
        r = r + FLAT[a16 * 256 + b16 * 16 + c16] * shift
        a = (a - a16) / 16
        b = (b - b16) / 16
        c = (c - c16) / 16
        shift = shift * 16
    end
    return r
end

local function f_flat_floor(a, b, c)     -- flat table, local floor (isolates the divide)
    local r, shift = 0, 1
    for i = 1, 8 do
        local a16 = a % 16
        local b16 = b % 16
        local c16 = c % 16
        r = r + FLAT[a16 * 256 + b16 * 16 + c16] * shift
        a = floor(a / 16)
        b = floor(b / 16)
        c = floor(c / 16)
        shift = shift * 16
    end
    return r
end

local function f_nest(a, b, c)          -- nested tables, local floor
    local r, shift = 0, 1
    for i = 1, 8 do
        r = r + NEST[a % 16][b % 16][c % 16] * shift
        a = floor(a / 16)
        b = floor(b / 16)
        c = floor(c / 16)
        shift = shift * 16
    end
    return r
end

local function f_nest_g(a, b, c)        -- nested tables, global math.floor
    local r, shift = 0, 1
    for i = 1, 8 do
        r = r + NEST[a % 16][b % 16][c % 16] * shift
        a = math.floor(a / 16)
        b = math.floor(b / 16)
        c = math.floor(c / 16)
        shift = shift * 16
    end
    return r
end

-- correctness ---------------------------------------------------------------
local bad, tested = 0, 0
local function check(a, b, c)
    tested = tested + 1
    local x, y, z = f_flat(a, b, c), f_nest(a, b, c), f_nest_g(a, b, c)
    if x ~= y or x ~= z or x ~= f_flat_floor(a, b, c) then bad = bad + 1 end
end
for a = 0, 255, 17 do for b = 0, 255, 13 do for c = 0, 255, 7 do check(a, b, c) end end end
math.randomseed(42)
for _ = 1, 300000 do check(math.random(0, 16777215), math.random(0, 16777215), math.random(0, 16777215)) end
print(string.format('correctness: %d inputs, %d mismatches', tested, bad))

-- micro benchmark -----------------------------------------------------------
local N = 200000
local function micro(f, seed)
    local s, a, b, c = 0, seed, seed + 1, seed + 2
    local t = clock()
    for i = 1, N do
        s = s + f(a, b, c)
        a = (a * 31 + 7) % 16777216
        b = (b * 17 + 3) % 16777216
        c = (c * 13 + 5) % 16777216
    end
    return clock() - t, s
end

local best = { flat = 1e9, flatf = 1e9, nest = 1e9, nestg = 1e9 }
local sink = 0
for round = 1, 7 do
    local d, s = micro(f_flat, round); if d < best.flat then best.flat = d end; sink = sink + s
    d, s = micro(f_flat_floor, round); if d < best.flatf then best.flatf = d end; sink = sink + s
    d, s = micro(f_nest, round);    if d < best.nest then best.nest = d end; sink = sink + s
    d, s = micro(f_nest_g, round);  if d < best.nestg then best.nestg = d end; sink = sink + s
end
local function us(d) return d / N * 1e6 end
print(string.format('micro (%d calls, min of 7 rounds):', N))
print(string.format('  flat + no floor      %8.3f us/call   %6.1f ms', us(best.flat), best.flat * 1000))
print(string.format('  flat + local floor   %8.3f us/call   %6.1f ms  (%+.1f%%)', us(best.flatf), best.flatf * 1000, (best.flatf / best.flat - 1) * 100))
print(string.format('  nested + local floor %8.3f us/call   %6.1f ms  (%+.1f%%)', us(best.nest), best.nest * 1000, (best.nest / best.flat - 1) * 100))
print(string.format('  nested + math.floor  %8.3f us/call   %6.1f ms  (%+.1f%%)', us(best.nestg), best.nestg * 1000, (best.nestg / best.flat - 1) * 100))

-- binary search: one call per probe -----------------------------------------
local SORTED = {}
for i = 1, 4096 do SORTED[i] = i * 3 end
local S = 4096
local function search(f, key, seed)
    local lo, hi, probes = 1, S, 0
    while lo <= hi do
        local mid = floor((lo + hi) / 2)
        probes = probes + 1
        local v = SORTED[mid]
        if f(lo + seed, hi, mid) % 2 == 0 then
            if v == key then return mid, probes end
            if v < key then lo = mid + 1 else hi = mid - 1 end
        else
            if v == key then return mid, probes end
            if v < key then lo = mid + 1 else hi = mid - 1 end
        end
    end
    return -1, probes
end

local SEARCHES = 60000
local function bisect(f, seed)
    local hits, t = 0, clock()
    for i = 1, SEARCHES do
        local k, p = search(f, SORTED[(i * 7 % S) + 1], seed)
        if k > 0 then hits = hits + 1 end
    end
    return clock() - t, hits
end
local bb = { flat = 1e9, flatf = 1e9, nest = 1e9, nestg = 1e9 }
local bh = 0
for round = 1, 5 do
    local d, h = bisect(f_flat, round); if d < bb.flat then bb.flat = d end; bh = bh + h
    d, h = bisect(f_flat_floor, round);  if d < bb.flatf then bb.flatf = d end; bh = bh + h
    d, h = bisect(f_nest, round);       if d < bb.nest then bb.nest = d end; bh = bh + h
    d, h = bisect(f_nest_g, round);     if d < bb.nestg then bb.nestg = d end; bh = bh + h
end
print(string.format('binary search (%d searches over 4096 keys, min of 5 rounds):', SEARCHES))
print(string.format('  flat + no floor      %6.1f ms   (%.3f us/search)', bb.flat * 1000, bb.flat / SEARCHES * 1e6))
print(string.format('  flat + local floor   %6.1f ms   (%.3f us/search)  (%+.1f%%)', bb.flatf * 1000, bb.flatf / SEARCHES * 1e6, (bb.flatf / bb.flat - 1) * 100))
print(string.format('  nested + local floor %6.1f ms   (%.3f us/search)  (%+.1f%%)', bb.nest * 1000, bb.nest / SEARCHES * 1e6, (bb.nest / bb.flat - 1) * 100))
print(string.format('  nested + math.floor  %6.1f ms   (%.3f us/search)  (%+.1f%%)', bb.nestg * 1000, bb.nestg / SEARCHES * 1e6, (bb.nestg / bb.flat - 1) * 100))

print(string.format('build: flat %.2f ms, nested %.2f ms', t_flat * 1000, t_nest * 1000))
print(string.format('sink %d, hits %d', sink % 1000, bh % 1000))
