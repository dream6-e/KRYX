--!nocheck
--[[
================================================================================
 examples/stream_cipher_core.lua —— 自定义流加密内核（Luau 0.735，库形态）
================================================================================

定位：**独立的参考示例**。本分支已移除混淆器，这里不被任何构建流程引用。
      本文件只是库（无副作用，可直接 require）；演示入口是 examples/stream_cipher.lua，
      审计脚本是 examples/key_dispatch_audit.lua。
      运行示例：toolchains/bin/luau examples/stream_cipher.lua

它演示五个要点（对应需求 1..5）：

1) 增量解密：明文按「量子」推进，每次 ``pump()`` 只做 x 轮解密、最多落下 x 字节，
   上一量子的字节没被消费/擦除之前，下一次 pump 会被 E_BACKLOG 挡住 —— 不存在
   “一次调用把整段解完”的路径。
2) 每 x 次做 x 次迭代：``x`` 是唯一旋钮。每个量子 = x 字节，**每个字节还要过 x 次
   轮函数迭代**（roundsPerByte 默认 = x），所以第 n 个量子的解密代价是 x·x 次混合。
3) 定时清空池：解出来的字节只落在 buffer 里，每个槽位带 TTL 截止时间；任何一次池操作
   都会先 sweep 掉过期槽（写 0 + 置空），过期即不可恢复。池容量 cap 只够装一个量子。
4) 明文不可 print / 不可 dump：明文只存在于 buffer 与内部 sink 的参数里；对象用元表守死
   （__index 抛错、__metatable="locked"、pairs 看不到字段），密钥/S 盒/池句柄全在闭包里。
   对外只有「摘要十六进制」和「计数」，没有反解路径。
5) 密钥不是明文常量：密钥 32 字节由**运行期熵**（函数/表的真实地址、os.clock 微秒、
   os.time）经**动态派发**摊开 —— 派发模块是 loadstring 在运行时拼出来的一组闭包，选用
   哪个闭包由熵驱动的排列决定。源码里没有密钥、没有 S 盒，静态读代码得到的只能是算法
   骨架；而“同一个明文，两次运行密文不同”正是密钥必须实际运行才能得到的直接证据。

6) 抗插桩：构造期与解密期都**不查全局**（原语在 require 时钉成 local，派发源码用参数注入），
   所以 `getfenv(任一对外方法).buffer = 记录型代理` 这类同进程插桩拿不到字节；实测 9 条攻击
   全 NO，见 examples/attack/instrument_probe.lua。注意这只挡 Luau 层插桩 —— 原生调试器
   （gdb 断点 / 内存 dump / 改解释器）不在防御范围内。

7) 诱饵陷阱（opt-in）：`Cipher.new({ trap = true })` 会在流里铺一段假明文，正常路径只校验不使用；
   校验读取故意走**唯一一处动态查表**，所以换过 `env.buffer` 的代理会经手它。诱饵被消费/清零
   即**模块级毒化**，本进程后续解密全部乱码。能抓消费、抓不到纯读，详见 examples/attack/honeypot_demo.lua。

重要说明（别误用）：
  * 这不是密码学意义上的安全加密，没有经过任何证明；它是**混淆/拖延型**设计，
    目标是“让静态复现与批量脚本解密变贵”，不是抗密码分析。
  * 由于密钥绑定进程运行期状态（ASLR 地址 + 时钟），密文只在**同一次运行内**可解；
    换进程后密钥不同，旧密文就解不开。示例的意义是机制演示，不是持久化加密。
  * 算法本身可以 1:1 复现（examples/attack/ 里有一份 C 移植，密钥逐字节一致）。
    挡住的不是“看不懂”，而是**拿不到熵**：密钥材料来自本进程的地址与时钟。
  * 也因此，强度等同于熵的宽度，而不是派发有多花。修复前密钥只吃一个 32 位 seed，
    空间就是 2^32，实测可在十几分钟内枚举（examples/流加密示例.md §8）；
    现在密钥吃整条熵向量，请以 examples/key_dispatch_audit.lua 的实测输出为准。
================================================================================
]]

--------------------------------------------------------------------------------
-- 0. 可移植层：缺什么补什么（接其他混淆器/受限运行时用）
--------------------------------------------------------------------------------
-- 内核本身不依赖 Luau 专属语法，真正卡住移植的是三样**库**：
--   bit32（Luau / Lua 5.2+ 才有）、table.create（Luau 才有）、buffer（Luau 才有）。
-- 这里按能力探测：有就用原生的，没有就用纯算术垫片。垫片只求正确，不求快。
-- 结果写进 CAPS，供 examples/portable_check.lua 打印与断言。
local CAPS = { bit32 = type(bit32) == "table", table_create = type(table.create) == "function",
    buffer = type(buffer) == "table", loadstring = type(loadstring) == "function",
    getfenv = type(getfenv) == "function" }

local bit32 = bit32
if not bit32 then
    -- 纯算术垫片：band/bxor 走 4 位查表（16×16），shift/rotate 走乘除。
    -- 初始化一次，调用期不分配临时表 —— 比逐位循环快一个量级。
    local BAND4, BXOR4 = {}, {}
    for a = 0, 15 do
        BAND4[a], BXOR4[a] = {}, {}
        for b = 0, 15 do
            local av, bv, band_v, bxor_v, bit = a, b, 0, 0, 1
            while bit <= 8 do
                local x, y = av % 2, bv % 2
                if x == 1 and y == 1 then
                    band_v = band_v + bit
                end
                if x ~= y then
                    bxor_v = bxor_v + bit
                end
                av, bv, bit = (av - x) / 2, (bv - y) / 2, bit * 2
            end
            BAND4[a][b], BXOR4[a][b] = band_v, bxor_v
        end
    end
    local function nibble(a, b, T)
        a, b = a % 4294967296, b % 4294967296
        local r, shift = 0, 1
        for _ = 1, 8 do
            local an, bn = a % 16, b % 16
            r = r + T[an][bn] * shift
            a, b, shift = (a - an) / 16, (b - bn) / 16, shift * 16
        end
        return r
    end
    bit32 = {
        band = function(a, b) return nibble(a, b, BAND4) end,
        bxor = function(a, b) return nibble(a, b, BXOR4) end,
        lshift = function(a, n) return math.floor((a % 4294967296) * 2 ^ (n % 32)) % 4294967296 end,
        rshift = function(a, n) return math.floor((a % 4294967296) / 2 ^ (n % 32)) end,
        lrotate = function(a, n)
            n = n % 32
            local v = a % 4294967296
            if n == 0 then return v end
            return (math.floor(v * 2 ^ n) % 4294967296) + math.floor(v / 2 ^ (32 - n))
        end,
        rrotate = function(a, n)
            n = n % 32
            local v = a % 4294967296
            if n == 0 then return v end
            return math.floor(v / 2 ^ n) + math.floor(v * 2 ^ (32 - n)) % 4294967296
        end,
    }
    CAPS.bit32_shim = true
else
    CAPS.bit32_shim = false
end

local band, bxor = bit32.band, bit32.bxor
local lrot, rrot = bit32.lrotate, bit32.rrotate
local lsh, rsh = bit32.lshift, bit32.rshift
local floor = math.floor
local sbyte = string.byte
local ssub = string.sub
local smatch = string.match
local sfmt = string.format
local M32 = 4294967296

-- [加固] 运行期原语在 require 时就钉成 local：构造期与解密期都不再查全局。
-- 于是 getfenv(任一对外方法).buffer = 记录型代理 这类同进程插桩什么都截不到。
-- 实测见 examples/attack/instrument_probe.lua（9 条攻击全 NO）。
local os_clock, os_time = os.clock, os.time
local math_max = math.max
local tonumber_, tostring_ = tonumber, tostring
local type_, pcall_, error_, setmetatable_ = type, pcall, error, setmetatable
local loadstring_ = loadstring
local table_concat = table.concat

-- table.create：Luau 才有。垫片返回空表（调用点都显式填，见 hex2bytes 的教训）
local table_create = table.create
if not table_create then
    table_create = function(n, v)
        local t = {}
        if v ~= nil then
            for i = 1, n do
                t[i] = v
            end
        end
        return t
    end
    CAPS.table_create_shim = true
else
    CAPS.table_create_shim = false
end

-- buffer：Luau 才有。垫片用普通表存字节（索引从 0 起），只求正确
local buffer = buffer
if type(buffer) ~= "table" then
    buffer = {}
    function buffer.create(n)
        local b = {}
        for i = 0, n - 1 do
            b[i] = 0
        end
        return b
    end
    function buffer.writeu8(b, i, v)
        b[i] = v % 256
    end
    function buffer.readu8(b, i)
        return b[i] or 0
    end
    function buffer.fill(b, off, v, n)
        for i = off, off + n - 1 do
            b[i] = v % 256
        end
    end
    CAPS.buffer_shim = true
else
    CAPS.buffer_shim = false
end

local buf_create, buf_writeu8, buf_readu8 = buffer.create, buffer.writeu8, buffer.readu8
local buf_fill = buffer.fill

-- [TRAP] 诱饵与毒化（opt-in，默认关闭）。
-- 诱饵是一段固定的**假明文**，在 open 时直接铺进自家 buffer（不走解密，省掉构造期开销），
-- 正常路径只校验、从不使用。
-- 校验读取特意走**动态查表**（getfenv_(1).buffer.readu8）——这是全内核唯一保留的动态查表，
-- 它的唯一作用就是绊线：谁把 env.buffer 换成了代理，谁的代码就会经手诱饵。
-- 实测边界（examples/attack/honeypot_demo.lua）：
--   * 纯读（记录后原样返回）—— 抓不到，readu8 没有副作用；
--   * 偷读并擦除 / 整块清零 —— 抓得到，触发后本进程**后续所有解密全部乱码**（模块级，跨实例）。
local getfenv_ = getfenv            -- 陷阱需要它；没有就退化成“诱饵自校验”，绊线失效
local TRAP_POISONED = false
local DECOY_TEXT = "HONEY-KRYX-CANARY: bait plaintext. If you can read this, you took the hook."

-- 只校验、不复用：奇数倍 + 常数，全程 < 2^34，浮点精确
local function decoySum(readAt)
    local h = 0x9E3779B9
    for i = 0, #DECOY_TEXT - 1 do
        h = band(h * 3 + readAt(i) + 0x9E37, 0xFFFFFFFF)
    end
    return h
end

local function u32(x)
    return x % M32
end

-- 32 位截断乘法。Luau 没有 64 位整数，a*b 最大 2^64，会突破 double 的 2^53 精度；
-- 所以拆成 16 位两半：这既是正确性需要，也是“别的语言随手一写就不一样”的地方。
local function mul32(a, b)
    local alo = a % 65536
    local ahi = floor(a / 65536) % 65536
    local blo = b % 65536
    local bhi = floor(b / 65536) % 65536
    local lo = alo * blo                          -- < 2^32，精确
    local mid = (alo * bhi + ahi * blo) % 65536   -- < 2^33，精确
    return (lo + mid * 65536) % M32               -- < 2^33，精确
end

local function hex2bytes(hex)
    local n = floor(#hex / 2)
    local out = table_create(n)
    for i = 1, n do
        out[i] = tonumber_(ssub(hex, i * 2 - 1, i * 2), 16) or 0
    end
    return out
end

local function bytes2hex(str)
    local out = table_create(#str)
    for i = 1, #str do
        out[i] = sfmt("%02x", sbyte(str, i))
    end
    return table_concat(out)
end

--------------------------------------------------------------------------------
-- 1. 运行期熵：源码里看不到的密钥源头
--------------------------------------------------------------------------------
-- tostring(函数) 给出 "function: 0x000055c1339c1760" —— 真实虚拟地址，
-- 受 ASLR 影响，每次运行都不同；tostring(表) 同理。这两个值不可能被静态预知，
-- 也不可能在另一个进程里复现。
local function addrWords(v)
    local h = smatch(tostring_(v) or "", "0x(%x+)")
    local out = {}
    if h then
        for i = 1, #h, 8 do
            out[#out + 1] = tonumber_(ssub(h, i, i + 7), 16) or 0
        end
    end
    return out
end

local function gatherEntropy()
    local w = {}
    local addrN = 0
    local function add(list)
        for i = 1, #list do
            w[#w + 1] = list[i] % M32
        end
    end
    local function addAddr(list)              -- 地址字单独计数：为 0 说明 tostring 被 VM 拦了
        addrN = addrN + #list
        add(list)
    end
    addAddr(addrWords(function() return 0 end))   -- 新建闭包的堆地址
    addAddr(addrWords({}))                        -- 新建表的堆地址
    addAddr(addrWords(print))                     -- 全局函数地址
    local c = os_clock()
    add({ floor(c * 1e6) % M32, floor((c * 1e9) % M32), os_time() % M32 })
    add({ #tostring_(c), #w + 1 })
    return w, addrN
end

local function foldWords(words, seed)
    local h = seed % M32
    for i = 1, #words do
        h = bxor(h, words[i] % M32)
        h = mul32(h, 0x01000193)
        h = band(h + lrot(h, 13), 0xFFFFFFFF)
        h = bxor(h, rsh(h, 15))
    end
    return h % M32
end

-- xorshift32：全部用 bit32 完成，天然 32 位环绕
local function xorshift(seed)
    local s = band(seed, 0xFFFFFFFF)
    if s == 0 then
        s = 0x9E3779B9
    end
    return function()
        s = bxor(s, lsh(s, 13))
        s = bxor(s, rsh(s, 17))
        s = bxor(s, lsh(s, 5))
        return s
    end
end

--------------------------------------------------------------------------------
-- 2. 动态派发：密钥由「运行时拼出来的一组闭包」摊开
--------------------------------------------------------------------------------
-- 这些是“程序片段”。运行时才会被拼成源码、送进 loadstring，然后由熵决定的排列
-- 决定第 i 个密钥字节走哪一条式子 —— 静态视角看到的是 6 选 1 的组合爆炸。
local MIXERS = {
    "bit32.bxor(s, bit32.lrotate(s, 7)) + i",
    "bit32.band(bit32.rrotate(s, 11) + mul32(i + 1, 2654435761), 0xFFFFFFFF)",
    "bit32.bxor(mul32(s, 0x85EBCA6B), bit32.lshift(i, 13))",
    "bit32.band(s + bit32.lrotate(s, 17) + 0x6D2B79F5, 0xFFFFFFFF)",
    "bit32.bxor(bit32.rshift(s, 3), mul32(s + i, 2246822519))",
    "bit32.band(bit32.lrotate(s, 5) - mul32(s, 374761393) - i, 0xFFFFFFFF)",
}

-- loadstring 不可用（更严的沙箱）时的等价本地实现；宁可退化，也不留一条走不通的路。
local LOCAL_MIXERS = {
    function(s, i) return bxor(s, lrot(s, 7)) + i end,
    function(s, i) return band(rrot(s, 11) + mul32(i + 1, 2654435761), 0xFFFFFFFF) end,
    function(s, i) return bxor(mul32(s, 0x85EBCA6B), lsh(i, 13)) end,
    function(s, i) return band(s + lrot(s, 17) + 0x6D2B79F5, 0xFFFFFFFF) end,
    function(s, i) return bxor(rsh(s, 3), mul32(s + i, 2246822519)) end,
    function(s, i) return band(lrot(s, 5) - mul32(s, 374761393) - i, 0xFFFFFFFF) end,
}

local function buildKeyDispatch(seed, allowCodegen)
    local rnd = xorshift(bxor(seed, 0xA5A5A5A5))
    local picks = table_create(#MIXERS)
    for i = 1, #MIXERS do
        picks[i] = (rnd() % #MIXERS) + 1
    end

    local module, src, usedCodegen = nil, nil, false
    if allowCodegen and type_(loadstring_) == "function" then
        local parts = table_create(#MIXERS)
        for i = 1, #MIXERS do
            parts[i] = sfmt("function(s, i) return %s end", MIXERS[picks[i]])
        end
        -- 注意：loadstring 出来的 chunk 绑的是线程环境（getfenv(0) 可写），
        -- 所以不能在里面写 `local bit32 = bit32`；改成把已捕获的 bit32 作为参数注入。
        src = "return function(mul32, bit32)\n"
            .. "return {\n"
            .. table_concat(parts, ",\n")
            .. "\n}\nend"
        local ok, factory = pcall_(loadstring_, src)
        if ok and type_(factory) == "function" then
            local ok2, built = pcall_(function()
                return factory()(mul32, bit32)
            end)
            if ok2 and type_(built) == "table" and #built == #MIXERS then
                module, usedCodegen = built, true
            end
        end
    end

    if not module then
        module = table_create(#MIXERS)
        for i = 1, #MIXERS do
            module[i] = LOCAL_MIXERS[picks[i]]
        end
        src = src or "(本地闭包回退，无 loadstring_)"
    end
    return module, picks, src, usedCodegen
end

-- 32 字节密钥：4 轮、每轮 32 次派发调用，字节是按索引“算”出来的，不是写出来的。
--
-- 注意这里的 words：**整条运行期熵向量**都要参与，而不是先折成一个 32 位 seed 再派生。
-- 只折 32 位的话密钥空间就只有 2^32 —— 攻击者拿一段已知明文枚举一遍就能还原密钥
-- （examples/key_dispatch_audit.lua 里有实测）。现在每个熵字都会在链条里被喂进去，
-- 且因为 s 是串联状态，任一字变化都会让后续所有字节变化。
local function deriveKey(module, words)
    local nw = #words
    local s = 0
    local key = table_create(32)
    for pass = 0, 3 do
        for i = 1, 32 do
            local f = module[(i - 1) % #module + 1]
            local w = words[(pass * 32 + i - 1) % nw + 1]
            s = band(f(s, i + pass * 32) + w, 0xFFFFFFFF)
            s = band(lrot(s, 5) + 0x9E3779B9 + i, 0xFFFFFFFF)
            key[i] = band(bxor(s, rsh(s, 16)), 0xFF)
        end
    end
    return key
end

local function keyIsDegenerate(key)
    local seen, distinct = {}, 0
    for i = 1, 32 do
        if not seen[key[i]] then
            seen[key[i]] = true
            distinct = distinct + 1
        end
    end
    return distinct < 8
end

--------------------------------------------------------------------------------
-- 3. 密钥调度：S 盒也在运行时生成（key 洗牌），源码里没有常量表
--------------------------------------------------------------------------------
local function newSbox(key)
    local rnd = xorshift(foldWords(key, 0x1B873593))
    local sbox = table_create(256)
    for i = 0, 255 do
        sbox[i] = i
    end
    for i = 255, 1, -1 do
        local j = rnd() % (i + 1)
        sbox[i], sbox[j] = sbox[j], sbox[i]
    end
    return sbox
end

local function newState(key)
    local s = 0x9E3779B9
    for i = 1, 32 do
        s = band(lrot(s, 3) + key[i] * 0x01000193 + i, 0xFFFFFFFF)
    end
    return {
        w0 = s,
        w1 = bxor(s, 0x85EBCA6B),
        w2 = bxor(lrot(s, 11), 0xC2B2AE35),
        pos = 0,
    }
end

-- 轮函数：一个字节 = rounds 次子轮迭代（默认 rounds = x）
local function turn(st, sbox, key, rounds)
    local w0, w1, w2 = st.w0, st.w1, st.w2
    local pos = st.pos
    for r = 1, rounds do
        local idx = band(bxor(w2, mul32((pos * 8 + r) % M32, 0x9E3779B1)), 0xFF)
        w0 = band(w0 + sbox[idx] + key[(pos + r) % 32 + 1], 0xFFFFFFFF)
        w0 = lrot(w0, 7)
        w1 = bxor(w1, mul32(w0, 0x85EBCA6B))
        w1 = band(lrot(w1, 13) + w2, 0xFFFFFFFF)
        w2 = band(w2 + bxor(w1, lrot(w0, 17)) + 0x6D2B79F5, 0xFFFFFFFF)
        w2 = lrot(w2, 11)
    end
    st.w0, st.w1, st.w2 = w0, w1, w2
    st.pos = pos + 1
    return band(bxor(sbox[band(w0 + w1 + w2 + st.pos, 0xFF)],
        band(bxor(rsh(w1, 24), rsh(w2, 8)), 0xFF)), 0xFF)
end

--------------------------------------------------------------------------------
-- 4. 定时清空池：明文只在这里短暂停留
--------------------------------------------------------------------------------
-- 槽位 = buffer 里的一字节 + 一个 TTL 截止时间。任何池操作先 sweep：过期的槽
-- 立即写 0 并置空，之后谁也拿不回来。容量 cap 刻意只够一个量子。
local function newPool(cap, ttl)
    local buf = buf_create(cap)
    local expireAt = table_create(cap, 0)
    local live = table_create(cap, false)
    local head, tail = 0, 0
    local stagedN, consumedN, wipedN = 0, 0, 0

    local pool = {}

    function pool.sweep(now)
        for i = 0, cap - 1 do
            if live[i] and expireAt[i] <= now then
                buf_writeu8(buf, i, 0)
                live[i] = false
                wipedN = wipedN + 1
            end
        end
    end

    function pool.pending()
        local n = 0
        for i = 0, cap - 1 do
            if live[i] then
                n = n + 1
            end
        end
        return n
    end

    function pool.stage(now, byte)
        pool.sweep(now)
        if live[head] then
            return false -- 池满：必须先消费或等它过期
        end
        buf_writeu8(buf, head, byte)
        expireAt[head] = now + ttl
        live[head] = true
        head = (head + 1) % cap
        stagedN = stagedN + 1
        return true
    end

    -- 消费：先 sweep（过期即丢），再按 FIFO 逐个喂给 sink，喂完立刻写 0
    function pool.drain(now, sink)
        pool.sweep(now)
        local consumed = 0
        while tail ~= head do
            if live[tail] then
                sink(buf_readu8(buf, tail))
                buf_writeu8(buf, tail, 0)
                live[tail] = false
                consumed = consumed + 1
            end
            tail = (tail + 1) % cap
        end
        consumedN = consumedN + consumed
        return consumed
    end

    function pool.wipeAll()
        buf_fill(buf, 0, 0, cap)
        for i = 0, cap - 1 do
            live[i] = false
        end
        head, tail = 0, 0
    end

    function pool.stats()
        return {
            staged = stagedN,
            consumed = consumedN,
            wiped = wipedN,
            pending = pool.pending(),
            cap = cap,
            ttl = ttl,
        }
    end

    return pool
end

--------------------------------------------------------------------------------
-- 5. 内部摘要 sink：明文只进这里，出去的只有不可逆摘要
--------------------------------------------------------------------------------
local function newDigest()
    local h1, h2, n = 0x811C9DC5 % M32, 0x1B873593, 0
    local function feed(b)
        h1 = mul32(bxor(h1, b), 0x01000193)
        h2 = bxor(mul32(u32(h2 + b + n), 0x85EBCA6B), rrot(h1, 7))
        n = n + 1
    end
    local function hex()
        return sfmt("%08x%08x%04x", band(h1, 0xFFFFFFFF), band(h2, 0xFFFFFFFF), n % 65536)
    end
    return feed, hex, function()
        return n
    end
end

local function digestOfString(str)
    local feed, hex = newDigest()
    for i = 1, #str do
        feed(sbyte(str, i))
    end
    return hex()
end

local function spin(seconds)
    local t0 = os_clock()
    while os_clock() - t0 < seconds do
        -- 忙等：Luau 单线程，这里就是“定时器”的驱动方式
    end
end

--------------------------------------------------------------------------------
-- 6. 密码对象：对外只暴露 encrypt / open，密钥与 S 盒在闭包里
--------------------------------------------------------------------------------
local Cipher = {}

local GUARD_TOSTRING = function(name, tag)
    return function()
        return sfmt("Sealed%s(%s)", name, tag)
    end
end

local function sealedObject(api, label, tag)
    return setmetatable_({}, {
        __index = function(_, k)
            local m = api[k]
            if m then
                return m
            end
            error_(sfmt("%s: 字段 '%s' 不可访问（状态在闭包里）", label, tostring_(k)), 2)
        end,
        __newindex = function()
            error_(label .. " 是只读的", 2)
        end,
        __tostring = GUARD_TOSTRING(label, tag),
        __metatable = "locked",
        __len = function()
            return 0
        end,
    })
end

function Cipher.new(opts)
    opts = opts or {}
    local x = opts.x or 8                    -- 量子大小 = 迭代次数
    local rounds = opts.roundsPerByte or x   -- 每字节的基础子轮数
    -- escalate=true：第 k 个量子做 k·x 次子轮（“越往后越贵”），加密侧同构
    local escalate = opts.escalate == true
    local ttl = opts.ttl or 0.05             -- 槽位存活时间（秒）
    local cap = opts.cap or 16               -- 池容量（只够放量子）
    local interval = opts.interval or 0.008  -- 两个量子之间的最小间隔
    local allowCodegen = opts.codegen ~= false
    local trapOn = opts.trap == true       -- 诱饵陷阱（默认关）：见上面 [TRAP]
    local trapSample = opts.trapSample or 1 -- 每 N 次 drain 校验一次诱饵（1 = 每次都查）

    -- 熵向量（每个 32 位字都参与密钥）；32 位 seed 只用来选派发排列
    local words, addrWordsN = gatherEntropy()
    -- 集成方可再注入自己的熵（pid / socket / 硬件随机 / 混淆器的 dummy 值都行）
    local extraN = 0
    if type_(opts.entropy) == "function" then
        local ok, extra = pcall_(opts.entropy)
        if ok and type_(extra) == "table" then
            for i = 1, #extra do
                if type_(extra[i]) == "number" then
                    words[#words + 1] = extra[i] % M32
                    extraN = extraN + 1
                end
            end
        end
    end
    local seed = foldWords(words, 0x2545F491)
    local module, picks, src, usedCodegen = buildKeyDispatch(seed, allowCodegen)
    local key = deriveKey(module, words)
    local guard = 0
    while keyIsDegenerate(key) and guard < 16 do
        words[1] = band(words[1] + 0x9E3779B1 * (guard + 1), 0xFFFFFFFF)
        seed = foldWords(words, 0x2545F491)
        module, picks, src, usedCodegen = buildKeyDispatch(seed, allowCodegen)
        key = deriveKey(module, words)
        guard = guard + 1
    end
    local sbox = newSbox(key)

    -- 第 index 个字节（0 起）要迭代几次：默认常数 rounds；escalate 时随量子序号增长
    local function roundsAt(index)
        if not escalate then
            return rounds
        end
        return rounds * (floor(index / x) + 1)
    end

    local api = {}

    function api.encrypt(_, plain)
        local st = newState(key)
        local out = table_create(#plain)
        for i = 1, #plain do
            local ks = turn(st, sbox, key, roundsAt(i - 1))
            out[i] = sfmt("%02x", bxor(sbyte(plain, i), ks))
        end
        return table_concat(out)
    end

    function api.open(_, ctHex)
        local total = floor(#ctHex / 2)
        local st = newState(key)
        local pool = newPool(cap, ttl)
        local feed, digestHex, digested = newDigest()
        local cursor, lastPump, finished = 0, -1e9, false

        -- 布诱饵：一段假明文，正常路径只校验、不使用
        local decoyBuf, decoyExpect
        local trapChecks, trapMismatches = 0, 0
        local poisoned = TRAP_POISONED       -- 模块级：一旦被钓到，本进程后续所有流都带毒
        if trapOn then
            decoyBuf = buf_create(#DECOY_TEXT)
            for i = 0, #DECOY_TEXT - 1 do
                buf_writeu8(decoyBuf, i, sbyte(DECOY_TEXT, i + 1))
            end
            decoyExpect = decoySum(function(i)
                return buf_readu8(decoyBuf, i)
            end)
        end

        -- 绊线读取：故意不捕获 buffer，走环境查表。
        -- 环境里根本没有 buffer（比如垫片模式）或没有 getfenv 时，退化为直接读：诱饵仍自校验，绊线失效。
        local tripwire = false
        if trapOn and getfenv_ ~= nil then
            local okEnv, envBuf = pcall_(function()
                return getfenv_(1).buffer
            end)
            tripwire = okEnv and envBuf ~= nil
        end
        local function readDecoyViaEnv(i)
            if tripwire then
                return getfenv_(1).buffer.readu8(decoyBuf, i)
            end
            return buf_readu8(decoyBuf, i)
        end

        local function verifyDecoy()
            if not trapOn then
                return
            end
            trapChecks = trapChecks + 1
            if (trapChecks - 1) % trapSample ~= 0 then
                return
            end
            local ok, sum = pcall_(decoySum, readDecoyViaEnv)
            if not ok or sum ~= decoyExpect then
                trapMismatches = trapMismatches + 1
                poisoned = true
                TRAP_POISONED = true         -- 跨实例钉死：换个实例也洗不掉
            end
        end

        local methods = {}

        -- 推进一个量子：最多 x 字节，每字节 rounds 次子轮；绝不整段解密
        function methods.pump()
            if finished then
                return false, "E_DONE"
            end
            local now = os_clock()
            pool.sweep(now)
            if pool.pending() > 0 then
                return false, "E_BACKLOG" -- 上一批还没被消费/擦除，不许往下推进
            end
            if now - lastPump < interval then
                spin(math_max(0, interval - (now - lastPump)))
                now = os_clock()
            end
            lastPump = now

            local produced = 0
            for _ = 1, x do
                if cursor >= total then
                    break
                end
                local c = tonumber_(ssub(ctHex, cursor * 2 + 1, cursor * 2 + 2), 16) or 0
                local ks = turn(st, sbox, key, roundsAt(cursor))
                local out = bxor(c, ks)
                if poisoned then
                    -- 毒化：掺入确定性杂波，之后的字节再也还原不回原文
                    out = band(bxor(out, 0x5A) + cursor * 17 + 0x9E, 0xFF)
                end
                if not pool.stage(now, out) then
                    break
                end
                cursor = cursor + 1
                produced = produced + 1
            end
            if cursor >= total then
                finished = true
            end
            return true, produced
        end

        function methods.drain()
            verifyDecoy()
            return pool.drain(os_clock(), feed)
        end

        function methods.digest()
            return digestHex()
        end

        -- 诱饵状态：只有计数与布尔，没有诱饵内容本身
        function methods.trapStats()
            return {
                enabled = trapOn,
                sample = trapSample,
                checks = trapChecks,
                mismatches = trapMismatches,
                poisoned = poisoned,
                tripwire = tripwire,
                decoyLen = trapOn and #DECOY_TEXT or 0,
            }
        end

        function methods.stats()
            -- 查看也是一次池访问：先 sweep，别让“看一眼”变成给明文续命
            pool.sweep(os_clock())
            local s = pool.stats()
            s.total = total
            s.cursor = cursor
            s.digested = digested()
            s.x = x
            s.roundsPerByte = rounds
            s.escalate = escalate
            return s
        end

        function methods.close()
            pool.wipeAll()
            finished = true
        end

        return sealedObject(methods, "Stream", sfmt("x=%d, 密文 %dB", x, total)), {
            picks = picks,
            src = src,
            usedCodegen = usedCodegen,
        }
    end

    local cipher = sealedObject(api, "Cipher", sfmt("x=%d, rounds=%d", x, rounds))
    return cipher, {
        x = x,
        rounds = rounds,
        escalate = escalate,
        ttl = ttl,
        cap = cap,
        interval = interval,
        picks = picks,
        usedCodegen = usedCodegen,
        trap = trapOn,
        trapSample = trapSample,
        entropyAddrWords = addrWordsN,   -- 0 = tostring 拿不到地址（VM 混淆常见），建议注入 entropy
        entropyExtra = extraN,
        portable = CAPS,
        srcDigest = digestOfString(src),
        seedWords = #words,
        seedBits = #words * 32,
        fingerprint = sfmt("%08x%08x", foldWords(words, 0x2545F491), foldWords(words, 0x9E3779B9)),
    }
end

--------------------------------------------------------------------------------
-- 8. 导出（库形态：demo 与审计脚本都 require 这里）
--------------------------------------------------------------------------------
return {
    Cipher = Cipher,
    -- 诱饵毒化的模块级开关（生产上应换成告警回调，见文档 §10）
    trap = {
        poisoned = function() return TRAP_POISONED end,
        reset = function() TRAP_POISONED = false end,
        text = DECOY_TEXT,
    },
    digestOfString = digestOfString,
    -- 能力探测结果：哪个库是原生的、哪个走了垫片
    caps = CAPS,
    spin = spin,
    fmt = sfmt,
    sub = ssub,
    internals = {
        buffer = buffer,          -- 解析后的实现（原生或垫片），集成调试用
        mul32 = mul32,
        u32 = u32,
        xorshift = xorshift,
        gatherEntropy = gatherEntropy,
        foldWords = foldWords,
        buildKeyDispatch = buildKeyDispatch,
        deriveKey = deriveKey,
        keyIsDegenerate = keyIsDegenerate,
        newSbox = newSbox,
        newState = newState,
        turn = turn,
        MIXERS = MIXERS,
    },
}
