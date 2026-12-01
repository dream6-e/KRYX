--!nocheck
--[[
================================================================================
 examples/attack/instrument_probe.lua —— 插桩面复核（同进程，纯 Luau 层）
================================================================================

对 examples/stream_cipher_core.lua 跑 9 条真实可执行的同进程插桩攻击。
**全部应当 BLOCKED**；任一条 PWNED 就 exit 1。

运行：toolchains/bin/luau examples/attack/instrument_probe.lua

攻击面（都是 Luau 层真能做出来的，不是假想）：
  1. 改模块环境表的 buffer 绑定 -> 记录型 readu8 代理
  2. setfenv 改 pump/drain 的 os.clock -> 绕限速 / 绕 TTL 自毁
  3. 改 buffer.create -> 把池句柄偷出来，自己 readu8
  4. 改 tostring -> 观测熵采样时喂进去的地址
  5. 改线程环境的 bit32 -> 观测 loadstring 生成的派发代码
  6. 4 与 os 组合 -> 11 个熵字全观测，离线重算密钥解密
  7. 改 loadstring -> 换成攻击者工厂（完全控制派发）
  8. 改 table.create -> 监视 sbox / key / 状态表的分配
  9. 元表 / 字段 / 调试钩子面（getmetatable、setmetatable、pairs、debug.sethook）

防御边界（本文件不覆盖，也防御不了）：
  * 原生调试器：gdb/lldb 在 luau_readu8 下断点、进程内存 dump、改解释器二进制、perf 采样；
  * 在 require 之前就已经完全接管进程的宿主（那时它可以直接替掉整个模块）。

结论口径：BLOCKED = 攻击没拿到明文字节，也没拿到可离线还原密钥的熵。
================================================================================
]]

local core = require("../stream_cipher_core")

local PLAIN = "TOPSECRET-PAYLOAD-2026-12-01" -- 29 B；x=8 -> 4 个量子
local X = 8
local G = getfenv(0)

local sfmt = string.format
local sbyte = string.byte
local ssub = string.sub

local function mk(interval)
    return core.Cipher.new({ x = X, ttl = 0.05, cap = 16, interval = interval or 0.0 })
end

-- 攻击者的入口：随便建一个实例，就能拿到模块环境表
local function modEnv()
    return getfenv(mk().open)
end

local function fullRun(m)
    while true do
        local ok = m:pump()
        if not ok then break end
        m:drain()
    end
end

local function bytesOf(list, from, to)
    local out = {}
    for i = from or 1, to or #list do
        out[#out + 1] = string.char(list[i])
    end
    return table.concat(out)
end

--------------------------------------------------------------------------------
-- 用例
--------------------------------------------------------------------------------
local CASES = {}

-- 1. 模块环境表的 buffer -> 记录型 readu8
CASES[#CASES + 1] = { name = "env.buffer.readu8 代理", run = function()
    local c = mk()
    local m = c:open(c:encrypt(PLAIN))
    local env = getfenv(m.drain)
    local real = env.buffer
    local cap = {}
    env.buffer = {
        create = real.create, fill = real.fill, writeu8 = real.writeu8,
        readu8 = function(b, i) local v = real.readu8(b, i); cap[#cap + 1] = v; return v end,
    }
    fullRun(m)
    env.buffer = nil
    local got = bytesOf(cap)
    return got ~= PLAIN, sfmt("捕获 %d B，明文还原=%s", #cap, tostring(got == PLAIN))
end }

-- 2. setfenv 改 os.clock：绕限速 + 绕 TTL 自毁
CASES[#CASES + 1] = { name = "setfenv 改 os.clock", run = function()
    local function runWith(doHijack)
        local c = mk(0.04)
        local m = c:open(c:encrypt(PLAIN))
        if doHijack then
            local t = 0
            setfenv(m.pump, { os = { clock = function() t = t + 0.1; return t end },
                              math = { max = math.max }, tonumber = tonumber })
            setfenv(m.drain, { os = { clock = function() return 0 end } })
        end
        local t0 = os.clock()
        fullRun(m)
        return os.clock() - t0
    end
    local legit = runWith(false)
    local hacked = runWith(true)

    -- 弃置自毁：pump 一个量子后不管它，等 120 ms（> TTL 50 ms）再碰池
    local function abandon(doHijack)
        local c = mk(0.04)
        local m = c:open(c:encrypt(PLAIN))
        if doHijack then
            setfenv(m.pump, { os = { clock = function() return 0 end }, math = { max = math.max },
                              tonumber = tonumber })
            setfenv(m.drain, { os = { clock = function() return 0 end } })
        end
        m:pump()
        core.spin(0.12)
        return m:drain(), m:stats().wiped
    end
    local stolen, wipedHacked = abandon(true)
    local _, wipedLegit = abandon(false)

    local okTime = hacked >= legit * 0.8
    local okTtl = stolen == 0 and wipedHacked >= 8
    return okTime and okTtl,
        sfmt("全解 %.3f s / 合法 %.3f s；弃置后取走 %d B（合法 0），擦除 %d（合法 %d）",
            hacked, legit, stolen, wipedHacked, wipedLegit)
end }

-- 3. 改 buffer.create：偷池句柄
CASES[#CASES + 1] = { name = "buffer.create 偷句柄", run = function()
    local env = modEnv()
    local real = env.buffer
    local created = {}
    env.a_buffer = nil
    env.buffer = {
        create = function(n) local b = real.create(n); created[#created + 1] = b; return b end,
        writeu8 = real.writeu8, readu8 = real.readu8, fill = real.fill,
    }
    local c = mk()
    local m = c:open(c:encrypt(PLAIN))
    local stolen = {}
    while true do
        local ok = m:pump()
        if not ok then break end
        for _, b in ipairs(created) do
            for i = 0, 15 do
                local v = real.readu8(b, i)
                if v ~= 0 then stolen[#stolen + 1] = v end
            end
        end
        m:drain()
    end
    env.buffer = nil
    local got = bytesOf(stolen)
    return got ~= PLAIN,
        sfmt("拿到 %d 个句柄，读出 %d B，明文还原=%s", #created, #stolen, tostring(got == PLAIN))
end }

-- 4. 改 tostring：看熵采样
CASES[#CASES + 1] = { name = "tostring 观测熵地址", run = function()
    local env = modEnv()
    local seen = {}
    env.tostring = function(v)
        local s = tostring(v)
        seen[#seen + 1] = s
        return s
    end
    mk()
    env.tostring = nil
    local addr = 0
    for _, s in ipairs(seen) do
        if string.find(s, "^function: 0x") or string.find(s, "^table: 0x") then
            addr = addr + 1
        end
    end
    return addr == 0, sfmt("观测到 %d 个地址串（共 %d 次 tostring）", addr, #seen)
end }

-- 5. 改线程环境的 bit32：看 loadstring 生成的派发代码
CASES[#CASES + 1] = { name = "bit32 观测派发", run = function()
    local real = G.bit32
    local n = 0
    local proxy = {}
    for k, v in pairs(real) do
        proxy[k] = v
    end
    proxy.bxor = function(a, b)
        n = n + 1
        return real.bxor(a, b)
    end
    G.bit32 = proxy
    mk()
    G.bit32 = real
    return n == 0, sfmt("派发期间观测到 %d 次 xor", n)
end }

-- 6. 熵字全观测 -> 离线重算密钥
CASES[#CASES + 1] = { name = "熵全观测 + 离线重算密钥", run = function()
    local env = modEnv()
    local clockStr = tostring(1.0)
    local seen = {}
    env.tostring = function(v)
        local s = tostring(v)
        seen[#seen + 1] = s
        return s
    end
    env.os = { clock = function() return 1.0 end, time = function() return 1700000000 end }
    local c = mk()
    local ct = c:encrypt(PLAIN)
    env.os = nil
    env.tostring = nil

    -- 按公开源码的顺序重建 11 个字
    local words = {}
    local function pushAddr(s)
        local h = string.match(s or "", "0x(%x+)")
        if not h then return end
        for i = 1, #h, 8 do
            words[#words + 1] = tonumber(ssub(h, i, i + 7), 16) or 0
        end
    end
    local want, ai = { "function", "table", "function" }, 0
    for _, s in ipairs(seen) do
        local t = string.match(s, "^(%a+): 0x")
        if t and ai < 3 and t == want[ai + 1] then
            ai = ai + 1
            pushAddr(s)
        end
    end
    if ai < 3 then
        return true, sfmt("熵不可观测（只对齐到 %d/3 个地址串），无法重建密钥", ai)
    end
    words[#words + 1] = math.floor(1.0 * 1e6) % 4294967296
    words[#words + 1] = math.floor((1.0 * 1e9) % 4294967296)
    words[#words + 1] = 1700000000 % 4294967296
    words[#words + 1] = #clockStr
    words[#words + 1] = 10 -- 源码里是 #w + 1，此时 w 有 9 个元素

    local I = core.internals
    local seed = I.foldWords(words, 0x2545F491)
    local module = I.buildKeyDispatch(seed, true)
    local key = I.deriveKey(module, words)
    local sbox, st = I.newSbox(key), I.newState(key)
    local out = {}
    for i = 1, math.floor(#ct / 2) do
        local b = tonumber(ssub(ct, i * 2 - 1, i * 2), 16) or 0
        out[i] = string.char(bit32.bxor(b, I.turn(st, sbox, key, X)))
    end
    local got = table.concat(out)
    return got ~= PLAIN,
        sfmt("重建 %d 字 -> 解密 %s", #words, got == PLAIN and "成功（PWNED）" or "失败")
end }

-- 7. 改 loadstring
CASES[#CASES + 1] = { name = "loadstring 被劫持", run = function()
    local env = modEnv()
    local hit = 0
    env.loadstring = function(s)
        hit = hit + 1
        return loadstring(s)
    end
    mk()
    env.loadstring = nil
    return hit == 0, sfmt("构造期调用 loadstring %d 次", hit)
end }

-- 8. 改 table.create
CASES[#CASES + 1] = { name = "table.create 观测分配", run = function()
    local env = modEnv()
    local n = 0
    env.table = {
        create = function(a, b) n = n + 1; return table.create(a, b) end,
        concat = table.concat,
    }
    local c = mk()
    fullRun(c:open(c:encrypt(PLAIN)))
    env.table = nil
    return n == 0, sfmt("构造+解密期 table.create 被观测 %d 次", n)
end }

-- 9. 元表 / 字段 / 调试钩子
CASES[#CASES + 1] = { name = "元表与调试钩子面", run = function()
    local c = mk()
    local m = c:open(c:encrypt(PLAIN))
    local mt = getmetatable(m)
    local okSet = pcall(setmetatable, m, {})
    local fields = 0
    for _ in pairs(m) do
        fields = fields + 1
    end
    local hook = debug.sethook
    local up = rawget(debug, "getupvalue")
    local blocked = mt == "locked" and not okSet and fields == 0 and hook == nil and up == nil
    return blocked,
        sfmt("getmetatable=%s, setmetatable 被拒=%s, 字段=%d, sethook=%s, getupvalue=%s",
            tostring(mt), tostring(not okSet), fields, tostring(hook), tostring(up))
end }

-- 控制组：加固不能把功能弄坏
CASES[#CASES + 1] = { name = "控制组：合法往返", control = true, run = function()
    local c = mk()
    local m = c:open(c:encrypt(PLAIN))
    fullRun(m)
    local ok = m:digest() == core.digestOfString(PLAIN)
    return ok, sfmt("digest 与明文摘要一致=%s", tostring(ok))
end }

--------------------------------------------------------------------------------
-- 跑
--------------------------------------------------------------------------------
local function dispWidth(str)
    local w = 0
    for _, cp in utf8.codes(str) do
        w = w + ((cp >= 0x2E80) and 2 or 1)
    end
    return w
end

local function pad(str, width)
    return str .. (" "):rep(math.max(0, width - dispWidth(str)))
end

print("== 插桩面复核（同进程，纯 Luau 层）==")
print(sfmt("  内核: x=%d, TTL=%.0f ms, 明文 %d B；明文摘要 %s", X, 50, #PLAIN, core.digestOfString(PLAIN)))
print(("  %s %s %s"):format(pad("#", 3), pad("攻击", 30), "结论"))

local failures = 0
for i, case in ipairs(CASES) do
    local ok, blocked, detail = pcall(case.run)
    if not ok then
        failures = failures + 1
        print(("  %s %s FAIL  %s"):format(pad(tostring(i), 3), pad(case.name, 30), tostring(blocked)))
    else
        local verdict
        if case.control then
            verdict = blocked and "PASS" or "FAIL"
        else
            verdict = blocked and "BLOCKED" or "PWNED"
        end
        if verdict == "PWNED" or verdict == "FAIL" then
            failures = failures + 1
        end
        print(("  %s %s %s  %s"):format(pad(tostring(i), 3), pad(case.name, 30), pad(verdict, 7),
            detail or ""))
    end
end

print("")
if failures == 0 then
    print("全部 BLOCKED：Luau 层插桩拿不到明文字节，也拿不到可离线还原密钥的熵。")
    print("注意：这只覆盖 Luau 层。gdb 断点 / 内存 dump / 改解释器 不在此列。")
else
    print(sfmt("%d 条未通过：加固出现回退。", failures))
    error("instrument probe failed", 0)
end
