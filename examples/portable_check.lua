--!nocheck
--[[
================================================================================
 examples/portable_check.lua —— 受限运行时自检（接其他混淆器 / Lua 5.1 用）
================================================================================

同一份内核在**没有** bit32 / table.create / buffer 的环境里也要能跑：
缺的库由内核自带垫片补上，垫片只求正确、不求快。

两种跑法：
  toolchains/bin/luau   examples/portable_check.lua   # 原生库，垫片不启用
  toolchains/bin/lua5.1 examples/portable_check.lua   # bit32/table.create/buffer 全部走垫片

全部断言通过才 exit 0。

为什么这关系到“接入混淆器”：
  多数 Luau 混淆器会对**已经存在的字节码/源码**做变换，但管不到 loadstring 在运行时
  现拼出来的代码；VM 型混淆器还可能把 tostring(fn) 变成常量串 —— 于是内核里靠地址
  取熵的那部分会失效。本文件把这两种情况都测一遍：
    * 关掉 loadstring（codegen=false）：回退到本地闭包，仍能往返；
    * 地址字为 0（entropyAddrWords=0）：用 opts.entropy 注入宿主熵，密钥照样随实例变化。
================================================================================
]]

-- Luau 走模块相对路径；Lua 5.1 只能走 package.path，这里两边都试
local okReq, core = pcall(require, "./stream_cipher_core")
if not okReq then
    package.path = "./examples/?.lua;examples/?.lua;./?.lua;" .. package.path
    core = require("stream_cipher_core")
end

local PLAIN = "TOPSECRET-PAYLOAD-2026-12-01"
local REAL = core.digestOfString(PLAIN)

local results = {}
local function check(name, ok, detail)
    results[#results + 1] = { name = name, ok = ok, detail = detail }
end

local function newCipher(opts)
    local o = { x = 8, ttl = 0.05, cap = 16, interval = 0.0 }
    for k, v in pairs(opts or {}) do
        o[k] = v
    end
    return core.Cipher.new(o)
end

local function decryptAll(c, ct)
    local m = c:open(ct)
    local consumed = 0
    while true do
        local ok = m:pump()
        if not ok then break end
        consumed = consumed + m:drain()
    end
    return m, consumed
end

--------------------------------------------------------------------------------
-- 0. 能力表
--------------------------------------------------------------------------------
local caps = core.caps
print("== 受限运行时自检 ==")
print(("  能力: bit32=%s%s  table.create=%s%s  buffer=%s%s  loadstring=%s  getfenv=%s")
    :format(tostring(caps.bit32), caps.bit32_shim and "(垫片)" or "",
        tostring(caps.table_create), caps.table_create_shim and "(垫片)" or "",
        tostring(caps.buffer), caps.buffer_shim and "(垫片)" or "",
        tostring(caps.loadstring), tostring(caps.getfenv)))

--------------------------------------------------------------------------------
-- 1. 往返
--------------------------------------------------------------------------------
local c = newCipher()
local ct = c:encrypt(PLAIN)
local m, consumed = decryptAll(c, ct)
check("① 往返一致", m:digest() == REAL and consumed == #PLAIN,
    ("digest 一致=%s, 消费 %d B"):format(tostring(m:digest() == REAL), consumed))

--------------------------------------------------------------------------------
-- 2. 增量 + E_BACKLOG
--------------------------------------------------------------------------------
local burst = c:open(ct)
local ok1, n1 = burst:pump()
local ok2, e2 = burst:pump()
check("② 不能一次解完", ok1 == true and n1 == 8 and ok2 == false and e2 == "E_BACKLOG",
    ("第一次 %s/%s B，第二次 %s/%s"):format(tostring(ok1), tostring(n1), tostring(ok2), tostring(e2)))
burst:close()

--------------------------------------------------------------------------------
-- 3. TTL 过期即擦除
--------------------------------------------------------------------------------
local slow = c:open(ct)
local _, nS = slow:pump()
core.spin(0.12) -- > TTL 50 ms
local got = slow:drain()
check("③ TTL 过期即擦除", got == 0 and slow:stats().wiped >= nS,
    ("drain 取走 %d B，擦除 %d B"):format(got, slow:stats().wiped))
slow:close()

--------------------------------------------------------------------------------
-- 4. 诱饵：偷读擦除 -> 毒化；之后 reset
--------------------------------------------------------------------------------
core.trap.reset()
do
    local tc = newCipher({ trap = true })
    local tct = tc:encrypt(PLAIN)
    local env = getfenv(tc.open)
    -- 垫片模式下环境里没有 buffer，先把解析后的实现装进去，再套代理
    local realBuf = env.buffer or core.internals.buffer
    env.buffer = realBuf
    env.buffer = {
        create = realBuf.create, fill = realBuf.fill, writeu8 = realBuf.writeu8,
        readu8 = function(b, i)
            local v = realBuf.readu8(b, i)
            realBuf.writeu8(b, i, 0)
            return v
        end,
    }
    local tm = decryptAll(tc, tct)
    env.buffer = nil
    local st = tm:trapStats()
    check("④ 诱饵：偷读擦除触发毒化", st.poisoned and tm:digest() ~= REAL,
        ("tripwire=%s mismatches=%d poisoned=%s")
        :format(tostring(st.tripwire), st.mismatches, tostring(st.poisoned)))
    core.trap.reset()
end

--------------------------------------------------------------------------------
-- 5. 无 loadstring（混淆器常把 loadstring 拿掉）
--------------------------------------------------------------------------------
do
    local nc = newCipher({ codegen = false })
    local nct = nc:encrypt(PLAIN)
    local nm, nconsumed = decryptAll(nc, nct)
    local _, meta = newCipher({ codegen = false })
    check("⑤ 无 loadstring 仍可往返", nm:digest() == REAL and meta.usedCodegen == false,
        ("usedCodegen=%s, 消费 %d B"):format(tostring(meta.usedCodegen), nconsumed))
end

--------------------------------------------------------------------------------
-- 6. 地址熵不可用时，用 entropy 注入补熵
--------------------------------------------------------------------------------
do
    local _, baseMeta = newCipher()
    local addrN = baseMeta.entropyAddrWords

    local function fingerprintOf(extra)
        local _, meta = newCipher({ entropy = function() return extra end })
        return meta.fingerprint, meta.entropyExtra
    end
    local fpA, exA = fingerprintOf({ 1, 2, 3, 4 })
    local fpB, exB = fingerprintOf({ 9, 9, 9, 9 })
    check("⑥ 熵注入生效", exA == 4 and exB == 4 and fpA ~= fpB,
        ("地址字=%d, 注入=%d/%d 字, 指纹不同=%s")
        :format(addrN, exA, exB, tostring(fpA ~= fpB)))
end

--------------------------------------------------------------------------------
-- 7. 开销（垫片下会明显变慢，这是预期）
--------------------------------------------------------------------------------
do
    local pc = newCipher()
    local pct = pc:encrypt(PLAIN)
    local t0 = os.clock()
    for _ = 1, 50 do
        local mm = pc:open(pct)
        while true do
            local ok = mm:pump()
            if not ok then break end
            mm:drain()
        end
        mm:close()
    end
    print(("  单量子成本（含垫片）: %.1f µs/量子")
        :format((os.clock() - t0) / 50 / 4 * 1e6))
end

--------------------------------------------------------------------------------
-- 汇总
--------------------------------------------------------------------------------
local failures = 0
for _, r in ipairs(results) do
    if not r.ok then
        failures = failures + 1
    end
    print(("  %-26s %s  %s"):format(r.name, r.ok and "PASS" or "FAIL", r.detail))
end
print("")
if failures == 0 then
    print("受限运行时自检：全部通过。")
else
    error(("%d 条断言未通过"):format(failures), 0)
end
