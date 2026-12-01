--!nocheck
--[[
================================================================================
 examples/attack/honeypot_demo.lua —— 诱饵与毒化：能抓什么、抓不到什么
================================================================================

`Cipher.new({ trap = true })` 会在每条流里布一段**假明文**（诱饵），正常路径只校验、
从不使用。诱饵的校验读取走的是全内核唯一一处**动态查表**（`getfenv(1).buffer.readu8`），
所以谁把 `env.buffer` 换成了代理，谁的代码就会经手诱饵。

一旦校验和不对（诱饵被消费、被清零、被改写），模块级标志 `TRAP_POISONED` 置位，
**本进程后续所有解密全部解成乱码**，换个实例也洗不掉。

运行：toolchains/bin/luau examples/attack/honeypot_demo.lua
全部断言通过才 exit 0。

本文件实测并固化的四条结论：
  A 正常路径            : 4 次校验 0 不匹配，解出正确明文
  B 只读代理            : **抓不到**（readu8 没有副作用），明文照常解出
  C 偷读并擦除          : 抓到，触发毒化，解出乱码
  D 整块清零            : 抓到，触发毒化，解出乱码
  E 毒化的作用域        : 模块级 —— 换新实例、重新 open 都还是乱码
  F 误伤检查            : 合法但慢（超 TTL 丢弃字节）不应触发
  G 代价                : 每次 drain 多一次 60 B 校验，可按 trapSample 抽样降本

边界（别当成防御）：
  * 纯读抓不到 —— Luau 没有 hook，`readu8` 也不产生副作用；
  * 触发即自曝（输出变乱码），对方会改成只读或走原生内存 dump；
  * 对原生层完全无效（gdb / 内存 dump 不经过 `readu8`）；
  * 模块级毒化不可恢复，生产上应换成告警回调，只毒化可疑流。
================================================================================
]]

local core = require("../stream_cipher_core")

local PLAIN = "TOPSECRET-PAYLOAD-2026-12-01"
local REAL = core.digestOfString(PLAIN)
local X = 8

local function newCipher(opts)
    local o = { x = X, ttl = 0.05, cap = 16, interval = 0.0 }
    for k, v in pairs(opts or {}) do
        o[k] = v
    end
    return core.Cipher.new(o)
end

-- 解完整段，返回 digest / 消费字节数 / 池统计 / 诱饵统计
local function decryptAll(c, ct)
    local m = c:open(ct)
    local consumed = 0
    while true do
        local ok = m:pump()
        if not ok then break end
        consumed = consumed + m:drain()
    end
    local result = {
        digest = m:digest(),
        consumed = consumed,
        trap = m:trapStats(),
    }
    m:close()
    return result
end

-- 把一个代理装到模块环境表的 buffer 上，跑完自动拆掉
local function withBufferProxy(proxyOf, body)
    local env = getfenv(newCipher().open)
    local real = env.buffer
    env.buffer = proxyOf(real)
    local ok, err = pcall(body)
    env.buffer = nil
    if not ok then
        error(err, 0)
    end
end

local results = {}
local function check(name, cond, detail)
    results[#results + 1] = { name = name, ok = cond, detail = detail }
end

--------------------------------------------------------------------------------
-- A. 正常路径
--------------------------------------------------------------------------------
core.trap.reset()
do
    local c = newCipher({ trap = true })
    local ct = c:encrypt(PLAIN)
    local r = decryptAll(c, ct)
    check("A 正常路径（无攻击）", r.digest == REAL and r.trap.mismatches == 0 and not r.trap.poisoned,
        ("checks=%d mismatches=%d poisoned=%s 明文还原=%s")
        :format(r.trap.checks, r.trap.mismatches, tostring(r.trap.poisoned), tostring(r.digest == REAL)))
end

--------------------------------------------------------------------------------
-- B. 只读代理：记录后原样返回 —— 抓不到
--------------------------------------------------------------------------------
core.trap.reset()
do
    local c = newCipher({ trap = true })
    local ct = c:encrypt(PLAIN)
    local hits = 0
    local r
    withBufferProxy(function(real)
        return {
            create = real.create, fill = real.fill, writeu8 = real.writeu8,
            readu8 = function(b, i)
                hits = hits + 1
                return real.readu8(b, i)
            end,
        }
    end, function()
        r = decryptAll(c, ct)
    end)
    check("B 只读代理（应当抓不到）", r.trap.mismatches == 0 and not r.trap.poisoned and r.digest == REAL,
        ("代理读了 %d 次, mismatches=%d poisoned=%s —— 明文照常解出（这是已知边界）")
        :format(hits, r.trap.mismatches, tostring(r.trap.poisoned)))
end

--------------------------------------------------------------------------------
-- C. 偷读并擦除
--------------------------------------------------------------------------------
core.trap.reset()
do
    local c = newCipher({ trap = true })
    local ct = c:encrypt(PLAIN)
    local r
    withBufferProxy(function(real)
        return {
            create = real.create, fill = real.fill, writeu8 = real.writeu8,
            readu8 = function(b, i)
                local v = real.readu8(b, i)
                real.writeu8(b, i, 0) -- 典型的“拿走再清场”
                return v
            end,
        }
    end, function()
        r = decryptAll(c, ct)
    end)
    check("C 偷读并擦除（应当抓到）",
        r.trap.mismatches > 0 and r.trap.poisoned and r.digest ~= REAL and r.consumed == #PLAIN,
        ("mismatches=%d poisoned=%s 明文还原=%s 仍交付 %d B")
        :format(r.trap.mismatches, tostring(r.trap.poisoned), tostring(r.digest == REAL), r.consumed))
end

--------------------------------------------------------------------------------
-- D. 整块清零
--------------------------------------------------------------------------------
core.trap.reset()
do
    local c = newCipher({ trap = true })
    local ct = c:encrypt(PLAIN)
    local r
    withBufferProxy(function(real)
        return {
            create = real.create, fill = real.fill, writeu8 = real.writeu8,
            readu8 = function(b, i)
                local v = real.readu8(b, i)
                real.fill(b, 0, 0, 64)
                return v
            end,
        }
    end, function()
        r = decryptAll(c, ct)
    end)
    check("D 整块清零（应当抓到）", r.trap.poisoned and r.digest ~= REAL,
        ("mismatches=%d poisoned=%s 明文还原=%s")
        :format(r.trap.mismatches, tostring(r.trap.poisoned), tostring(r.digest == REAL)))
end

--------------------------------------------------------------------------------
-- E. 毒化作用域：模块级，换实例/重开都洗不掉
--------------------------------------------------------------------------------
do
    local fresh = newCipher({ trap = true })
    local ct = fresh:encrypt(PLAIN)
    local r = decryptAll(fresh, ct)
    check("E 毒化跨实例（换实例仍是乱码）", core.trap.poisoned() and r.digest ~= REAL,
        ("模块标志=%s 新实例明文还原=%s"):format(tostring(core.trap.poisoned()), tostring(r.digest == REAL)))
    core.trap.reset()
end

--------------------------------------------------------------------------------
-- F. 误伤：合法但慢（字节超 TTL 被擦掉）不该触发毒化
--------------------------------------------------------------------------------
core.trap.reset()
do
    local c = newCipher({ trap = true })
    local m = c:open(c:encrypt(PLAIN))
    m:pump()
    core.spin(0.12) -- > TTL 50 ms
    m:drain()
    local st = m:trapStats()
    check("F 合法慢消费不误伤", not st.poisoned and st.mismatches == 0 and not core.trap.poisoned(),
        ("poisoned=%s mismatches=%d"):format(tostring(st.poisoned), st.mismatches))
    m:close()
end

--------------------------------------------------------------------------------
-- G. 代价：trap 关 / 开（每次校验） / 开（每 4 次抽样）
--------------------------------------------------------------------------------
core.trap.reset()
do
    local function cost(opts)
        local c = newCipher(opts)
        local ct = c:encrypt(PLAIN)
        local n = 300
        local t0 = os.clock()
        for _ = 1, n do
            local m = c:open(ct)
            while true do
                local ok = m:pump()
                if not ok then break end
                m:drain()
            end
            m:close()
        end
        return (os.clock() - t0) / n * 1e6
    end
    local off = cost({ trap = false })
    local every = cost({ trap = true, trapSample = 1 })
    local sampled = cost({ trap = true, trapSample = 4 })
    print(("  G 代价：整段 28 B  关闭 %.0f µs | 每次校验 %.0f µs (+%.0f%%) | 每 4 次抽样 %.0f µs")
        :format(off, every, (every - off) / off * 100, sampled))
end

--------------------------------------------------------------------------------
-- 汇总
--------------------------------------------------------------------------------
local failures = 0
for _, r in ipairs(results) do
    if not r.ok then
        failures = failures + 1
    end
    print(("  %-32s %s  %s"):format(r.name, r.ok and "PASS" or "FAIL", r.detail))
end
print("")
if failures == 0 then
    print("诱饵演示：全部断言通过（B 抓不到是已记录的设计边界，不是缺陷）。")
else
    error(("%d 条断言未通过"):format(failures), 0)
end
