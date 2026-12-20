-- End-to-end mini VM: identical semantics, different instruction layouts / dispatch.
-- program: sum of squares + table writes, ~5 instructions per iteration.
local OPS = { LOADK = 1, MOVE = 2, ADD = 3, MUL = 4, LTJ = 5, JMP = 6, SETT = 7, RET = 8 }

-- build a program: r1 = i, r2 = acc, r3 = 1, r4 = n, r5 = i*i, r6 = table
local function program(n)
    local p = {}
    local function e(op, a, b, c) p[#p + 1] = { op, a or -1, b or -1, c or -1 } end
    e(OPS.LOADK, 3, 1)          -- r3 = 1
    e(OPS.LOADK, 4, 2)          -- r4 = n
    e(OPS.LOADK, 1, 3)          -- r1 = 0
    e(OPS.LOADK, 2, 3)          -- r2 = 0
    local top = #p + 1
    e(OPS.LTJ, 1, 4, 0)         -- if r1 < r4 continue else jump to end
    local body = #p + 1
    e(OPS.MUL, 5, 1, 1)         -- r5 = r1 * r1
    e(OPS.ADD, 2, 2, 5)         -- r2 = r2 + r5
    e(OPS.ADD, 1, 1, 3)         -- r1 = r1 + 1
    e(OPS.JMP, 0, 0, top)
    p[top][4] = #p + 1
    e(OPS.RET, 2)
    return p
end

local function clock_ms() return os.clock() * 1000 end

-- ---- layouts ----
local function lay_aos(p)
    local code = {}
    for i = 1, #p do
        local f = p[i]
        code[i] = { f[1], f[2], f[3], f[4] }
    end
    return code
end

local function lay_soa(p)
    local op, a, b, c = {}, {}, {}, {}
    for i = 1, #p do
        local f = p[i]
        op[i] = f[1]; a[i] = f[2]; b[i] = f[3]; c[i] = f[4]
    end
    return { op, a, b, c }
end

local R = 4096
local function lay_packed(p)
    local lo, hi = {}, {}
    for i = 1, #p do
        local f = p[i]
        lo[i] = ((f[1] * R) + f[2] + 1) * R + f[3] + 1
        hi[i] = f[4] + 1
    end
    return { lo, hi }
end

-- ---- interpreters ----
local function interp_aos(code, K, regs)
    local pc, acc = 1, 0
    local Rt = {}
    while true do
        local I = code[pc]
        pc = pc + 1
        local op = I[1]
        if op == 1 then regs[I[2]] = K[I[3]]
        elseif op == 2 then regs[I[2]] = regs[I[3]]
        elseif op == 3 then regs[I[2]] = regs[I[3]] + regs[I[4]]
        elseif op == 4 then regs[I[2]] = regs[I[3]] * regs[I[4]]
        elseif op == 5 then
            if regs[I[2]] < regs[I[3]] then else pc = I[4] end
        elseif op == 6 then pc = I[4]
        elseif op == 7 then Rt[regs[I[2]]] = regs[I[3]]
        else return regs[I[2]] + acc end
    end
end

local function interp_soa(t, K, regs)
    local op, A, B, C = t[1], t[2], t[3], t[4]
    local pc, acc = 1, 0
    local Rt = {}
    while true do
        local ip = pc
        local o = op[ip]
        pc = pc + 1
        if o == 1 then regs[A[ip]] = K[B[ip]]
        elseif o == 2 then regs[A[ip]] = regs[B[ip]]
        elseif o == 3 then regs[A[ip]] = regs[B[ip]] + regs[C[ip]]
        elseif o == 4 then regs[A[ip]] = regs[B[ip]] * regs[C[ip]]
        elseif o == 5 then
            if regs[A[ip]] < regs[B[ip]] then else pc = C[ip] end
        elseif o == 6 then pc = C[ip]
        elseif o == 7 then Rt[regs[A[ip]]] = regs[B[ip]]
        else return regs[A[ip]] + acc end
    end
end

local function interp_packed(t, K, regs)
    local lo, hi = t[1], t[2]
    local pc = 1
    local Rt = {}
    while true do
        local v = lo[pc]
        local b = v % R
        local w = (v - b) / R
        local a = w % R
        local o = (w - a) / R
        local d = hi[pc] - 1
        pc = pc + 1
        a, b, d = a - 1, b - 1, d
        if o == 1 then regs[a] = K[b]
        elseif o == 2 then regs[a] = regs[b]
        elseif o == 3 then regs[a] = regs[b] + regs[d]
        elseif o == 4 then regs[a] = regs[b] * regs[d]
        elseif o == 5 then
            if regs[a] < regs[b] then else pc = d end
        elseif o == 6 then pc = d
        elseif o == 7 then Rt[regs[a]] = regs[b]
        else return regs[a] end
        if o == 8 then return regs[a] end
    end
end

-- closure table dispatch (direct threading)
local function interp_closures(p, K, regs)
    local fns = {}
    local Rt = {}
    local function nextpc() return fns_pc end
    local disp = {}
    local fns_pc = 1
    local handlers = {
        function(I) regs[I[2]] = K[I[3]]; fns_pc = fns_pc + 1 end,
        function(I) regs[I[2]] = regs[I[3]]; fns_pc = fns_pc + 1 end,
        function(I) regs[I[2]] = regs[I[3]] + regs[I[4]]; fns_pc = fns_pc + 1 end,
        function(I) regs[I[2]] = regs[I[3]] * regs[I[4]]; fns_pc = fns_pc + 1 end,
        function(I) if regs[I[2]] < regs[I[3]] then fns_pc = fns_pc + 1 else fns_pc = I[4] end end,
        function(I) fns_pc = I[4] end,
        function(I) Rt[regs[I[2]]] = regs[I[3]]; fns_pc = fns_pc + 1 end,
        function(I) fns_pc = -1 end,
    }
    for i = 1, #p do fns[i] = handlers[p[i][1]] end
    local out
    fns_pc = 1
    while fns_pc > 0 do
        local i = fns_pc
        fns[i](p[i])
    end
    return regs[p[#p][2]]
end


-- dispatch shape study (same AoS layout, only the comparison structure differs)
local function interp_chain_sorted(code, K, regs)
    local pc = 1
    local Rt = {}
    while true do
        local I = code[pc]
        pc = pc + 1
        local op = I[1]
        if op == 1 then regs[I[2]] = K[I[3]]
        elseif op == 3 then regs[I[2]] = regs[I[3]] + regs[I[4]]
        elseif op == 4 then regs[I[2]] = regs[I[3]] * regs[I[4]]
        elseif op == 5 then if regs[I[2]] < regs[I[3]] then else pc = I[4] end
        elseif op == 6 then pc = I[4]
        elseif op == 2 then regs[I[2]] = regs[I[3]]
        elseif op == 7 then Rt[regs[I[2]]] = regs[I[3]]
        else return regs[I[2]] end
    end
end

local function interp_tree(code, K, regs)
    local pc = 1
    local Rt = {}
    while true do
        local I = code[pc]
        pc = pc + 1
        local op = I[1]
        if op < 5 then
            if op < 3 then
                if op == 1 then regs[I[2]] = K[I[3]] else regs[I[2]] = regs[I[3]] end
            else
                if op == 3 then regs[I[2]] = regs[I[3]] + regs[I[4]]
                else regs[I[2]] = regs[I[3]] * regs[I[4]] end
            end
        else
            if op < 7 then
                if op == 5 then if regs[I[2]] < regs[I[3]] then else pc = I[4] end
                else pc = I[4] end
            else
                if op == 7 then Rt[regs[I[2]]] = regs[I[3]]
                else return regs[I[2]] end
            end
        end
    end
end

local function run(name, layout, interp, n, reps)
    local p = program(n)
    local code = layout(p)
    local K = { [1] = 1, [2] = n, [3] = 0 }
    local best = 1e9
    for _ = 1, reps do
        local regs = {}
        local t = clock_ms()
        local r = interp(code, K, regs)
        local d = clock_ms() - t
        if d < best then best = d end
        assert(r >= 0, "bad result")
    end
    -- dynamic instruction count: 5 per iteration + 6 prologue
    local dyn = n * 5 + 6
    print(string.format("%-16s %8.2f ms  %6.1f ns/instr  (result %s)", name, best, best / dyn * 1e6, tostring(n)))
    return best
end

local N = 200000
print(string.format("mini VM: %d dynamic instructions", N * 5 + 6))
local a = run("aos-tables", lay_aos, interp_aos, N, 5)
local s = run("soa-arrays", lay_soa, interp_soa, N, 5)
local pk = run("packed", lay_packed, interp_packed, N, 5)
local cl = run("closure-table", lay_aos, interp_closures, N, 5)
local cs = run("chain-sorted", lay_aos, interp_chain_sorted, N, 5)
local tr = run("tree-balanced", lay_aos, interp_tree, N, 5)
print(string.format("soa/aos = %.3f  packed/aos = %.3f  closure/aos = %.3f  sorted-chain/aos = %.3f  tree/aos = %.3f",
    s / a, pk / a, cl / a, cs / a, tr / a))
