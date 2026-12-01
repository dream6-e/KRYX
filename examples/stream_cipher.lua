--!nocheck
--[[
================================================================================
 examples/stream_cipher.lua —— 自定义流加密 + 定时清空池（Luau 0.735 参考示例）
================================================================================

定位：**独立的参考示例**，不接入混淆器、不被 src/ 引用、不参与 cargo 构建。
      运行：toolchains/bin/luau examples/stream_cipher.lua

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

重要说明（别误用）：
  * 这不是密码学意义上的安全加密，没有经过任何证明；它是**混淆/拖延型**设计，
    目标是“让静态复现与批量脚本解密变贵”，不是抗密码分析。
  * 由于密钥绑定进程运行期状态（ASLR 地址 + 时钟），密文只在**同一次运行内**可解；
    换进程后密钥不同，旧密文就解不开。示例的意义是机制演示，不是持久化加密。
  * 想迁移到 Python 侧 1:1 复现，必须同时复刻：Luau 的 32 位环绕、16 位拆分的 32×32
    乘法（double 精度边界）、xorshift 序列、S 盒洗牌顺序、派发排列，以及**运行期熵**
    —— 最后一项在另一个进程里根本不存在，所以“复现算法”不等于“解得开”。
================================================================================
]]

--------------------------------------------------------------------------------
-- 0. 位运算与数值工具
--------------------------------------------------------------------------------
local bit32 = bit32
local band, bxor = bit32.band, bit32.bxor
local lrot, rrot = bit32.lrotate, bit32.rrotate
local lsh, rsh = bit32.lshift, bit32.rshift
local floor = math.floor
local sbyte = string.byte
local ssub = string.sub
local smatch = string.match
local sfmt = string.format
local M32 = 4294967296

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
    local out = table.create(floor(#hex / 2))
    for i = 1, #out do
        out[i] = tonumber(ssub(hex, i * 2 - 1, i * 2), 16) or 0
    end
    return out
end

local function bytes2hex(str)
    local out = table.create(#str)
    for i = 1, #str do
        out[i] = sfmt("%02x", sbyte(str, i))
    end
    return table.concat(out)
end

--------------------------------------------------------------------------------
-- 1. 运行期熵：源码里看不到的密钥源头
--------------------------------------------------------------------------------
-- tostring(函数) 给出 "function: 0x000055c1339c1760" —— 真实虚拟地址，
-- 受 ASLR 影响，每次运行都不同；tostring(表) 同理。这两个值不可能被静态预知，
-- 也不可能在另一个进程里复现。
local function addrWords(v)
    local h = smatch(tostring(v) or "", "0x(%x+)")
    local out = {}
    if h then
        for i = 1, #h, 8 do
            out[#out + 1] = tonumber(ssub(h, i, i + 7), 16) or 0
        end
    end
    return out
end

local function gatherEntropy()
    local w = {}
    local function add(list)
        for i = 1, #list do
            w[#w + 1] = list[i] % M32
        end
    end
    add(addrWords(function() return 0 end))   -- 新建闭包的堆地址
    add(addrWords({}))                        -- 新建表的堆地址
    add(addrWords(print))                     -- 全局函数地址
    local c = os.clock()
    add({ floor(c * 1e6) % M32, floor((c * 1e9) % M32), os.time() % M32 })
    add({ #tostring(c), #w + 1 })
    return w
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
    local picks = table.create(#MIXERS)
    for i = 1, #MIXERS do
        picks[i] = (rnd() % #MIXERS) + 1
    end

    local module, src, usedCodegen = nil, nil, false
    if allowCodegen and type(loadstring) == "function" then
        local parts = table.create(#MIXERS)
        for i = 1, #MIXERS do
            parts[i] = sfmt("function(s, i) return %s end", MIXERS[picks[i]])
        end
        src = "local bit32 = bit32\n"
            .. "return function(mul32)\n"
            .. "return {\n"
            .. table.concat(parts, ",\n")
            .. "\n}\nend"
        local ok, factory = pcall(loadstring, src)
        if ok and type(factory) == "function" then
            local ok2, built = pcall(function()
                return factory()(mul32)
            end)
            if ok2 and type(built) == "table" and #built == #MIXERS then
                module, usedCodegen = built, true
            end
        end
    end

    if not module then
        module = table.create(#MIXERS)
        for i = 1, #MIXERS do
            module[i] = LOCAL_MIXERS[picks[i]]
        end
        src = src or "(本地闭包回退，无 loadstring)"
    end
    return module, picks, src, usedCodegen
end

-- 32 字节密钥：4 轮、每轮 32 次派发调用，字节是按索引“算”出来的，不是写出来的
local function deriveKey(module, seed)
    local s = band(seed, 0xFFFFFFFF)
    local key = table.create(32)
    for pass = 0, 3 do
        for i = 1, 32 do
            local f = module[(i - 1) % #module + 1]
            s = band(f(s, i + pass * 32), 0xFFFFFFFF)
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
    local sbox = table.create(256)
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
    local buf = buffer.create(cap)
    local expireAt = table.create(cap, 0)
    local live = table.create(cap, false)
    local head, tail = 0, 0
    local stagedN, consumedN, wipedN = 0, 0, 0

    local pool = {}

    function pool.sweep(now)
        for i = 0, cap - 1 do
            if live[i] and expireAt[i] <= now then
                buffer.writeu8(buf, i, 0)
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
        buffer.writeu8(buf, head, byte)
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
                sink(buffer.readu8(buf, tail))
                buffer.writeu8(buf, tail, 0)
                live[tail] = false
                consumed = consumed + 1
            end
            tail = (tail + 1) % cap
        end
        consumedN = consumedN + consumed
        return consumed
    end

    function pool.wipeAll()
        buffer.fill(buf, 0, 0, cap)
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
    local t0 = os.clock()
    while os.clock() - t0 < seconds do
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
    return setmetatable({}, {
        __index = function(_, k)
            local m = api[k]
            if m then
                return m
            end
            error(sfmt("%s: 字段 '%s' 不可访问（状态在闭包里）", label, tostring(k)), 2)
        end,
        __newindex = function()
            error(label .. " 是只读的", 2)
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

    local ent = gatherEntropy()
    local seed = foldWords(ent, 0x2545F491)
    local module, picks, src, usedCodegen = buildKeyDispatch(seed, allowCodegen)
    local key = deriveKey(module, seed)
    local guard = 0
    while keyIsDegenerate(key) and guard < 16 do
        seed = foldWords({ seed, guard + 1 }, 0x7F4A7C15)
        module, picks, src, usedCodegen = buildKeyDispatch(seed, allowCodegen)
        key = deriveKey(module, seed)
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
        local out = table.create(#plain)
        for i = 1, #plain do
            local ks = turn(st, sbox, key, roundsAt(i - 1))
            out[i] = sfmt("%02x", bxor(sbyte(plain, i), ks))
        end
        return table.concat(out)
    end

    function api.open(_, ctHex)
        local total = floor(#ctHex / 2)
        local st = newState(key)
        local pool = newPool(cap, ttl)
        local feed, digestHex, digested = newDigest()
        local cursor, lastPump, finished = 0, -1e9, false

        local methods = {}

        -- 推进一个量子：最多 x 字节，每字节 rounds 次子轮；绝不整段解密
        function methods.pump()
            if finished then
                return false, "E_DONE"
            end
            local now = os.clock()
            pool.sweep(now)
            if pool.pending() > 0 then
                return false, "E_BACKLOG" -- 上一批还没被消费/擦除，不许往下推进
            end
            if now - lastPump < interval then
                spin(math.max(0, interval - (now - lastPump)))
                now = os.clock()
            end
            lastPump = now

            local produced = 0
            for _ = 1, x do
                if cursor >= total then
                    break
                end
                local c = tonumber(ssub(ctHex, cursor * 2 + 1, cursor * 2 + 2), 16) or 0
                local ks = turn(st, sbox, key, roundsAt(cursor))
                if not pool.stage(now, bxor(c, ks)) then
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
            return pool.drain(os.clock(), feed)
        end

        function methods.digest()
            return digestHex()
        end

        function methods.stats()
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
        srcDigest = digestOfString(src),
        seed = seed,
    }
end

--------------------------------------------------------------------------------
-- 7. 演示
--------------------------------------------------------------------------------
local PLAIN = "KRYX · Luau stream-cipher demo: 明文只在定时池里短暂停留，任何时刻都取不到整段。"

-- 中文按双宽计算，标题行才对得齐
local function dispWidth(str)
    local w = 0
    for _, cp in utf8.codes(str) do
        w = w + ((cp >= 0x2E80) and 2 or 1)
    end
    return w
end

local function hr(title)
    local head = "── " .. title .. " "
    print(head .. ("─"):rep(math.max(4, 64 - dispWidth(head))))
end

local function main()
    print("== 自定义流加密 / 定时清空池 演示（Luau 参考示例，不接入混淆器）==")

    -- 7.1 建两个独立的密码对象：同一明文，密文必须不同（密钥来自运行期熵）
    local c1, meta = Cipher.new({ x = 8, ttl = 0.05, cap = 16, interval = 0.008 })
    local c2 = Cipher.new({ x = 8, ttl = 0.05, cap = 16, interval = 0.008 })

    hr("1. 运行期密钥 / 动态派发")
    print(sfmt("  x(量子) = %d, roundsPerByte = %d, TTL = %.0f ms, cap = %d, 间隔 = %.0f ms",
        meta.x, meta.rounds, meta.ttl * 1000, meta.cap, meta.interval * 1000))
    print("  迭代策略 : " .. (meta.escalate and "第 k 个量子 = k·x 次子轮（递增）" or "每字节固定 rounds 次子轮"))
    print("  派发模块 : " .. (meta.usedCodegen and "loadstring 运行时生成" or "本地闭包回退"))
    print("  派发排列 : " .. table.concat(meta.picks, ","))
    print(sfmt("  生成源摘要: %s", meta.srcDigest))
    print(sfmt("  密钥来源 : 运行期熵(地址/时钟) -> seed=0x%08x（4 轮 × 32 次派发调用摊开）", meta.seed))

    local hex1 = c1:encrypt(PLAIN)
    local hex2 = c2:encrypt(PLAIN)
    print(sfmt("  明文长度 : %d B", #PLAIN))
    print(sfmt("  密文 #1  : %s", ssub(hex1, 1, 64) .. (("#" .. hex1):len() > 64 and "…" or "")))
    print(sfmt("  密文 #2  : %s", ssub(hex2, 1, 64) .. (("#" .. hex2):len() > 64 and "…" or "")))
    local distinctCipher = hex1 ~= hex2
    print("  同一明文两次密文相同? " .. tostring(not distinctCipher)
        .. (distinctCipher and "  <- 否：密钥随实例/运行变化" or ""))

    -- 7.2 正常节奏的增量解密
    hr("2. 增量解密（每轮 x 字节 × 每字节 x 次子轮，不能一次解完）")
    local stream = c1:open(hex1)
    local quanta = 0
    local t0 = os.clock()
    while true do
        local ok, produced = stream:pump()
        if not ok then
            break
        end
        quanta = quanta + 1
        local consumed = stream:drain()
        local s = stream:stats()
        print(sfmt("  量子 %2d: 产出 %d B, 消费 %d B, 池内 %d B | 摘要 %s",
            quanta, produced, consumed, s.pending, ssub(stream:digest(), 1, 16)))
        if produced == 0 then
            break
        end
    end
    local elapsed = os.clock() - t0
    local finalDigest = stream:digest()
    local oracle = digestOfString(PLAIN)
    local stats = stream:stats()
    print(sfmt("  量子总数 %d，耗时 %.3f s（受间隔 %.0f ms 约束），明文摘要 %s",
        quanta, elapsed, meta.interval * 1000, finalDigest))
    print(sfmt("  池计数   : stage=%d consumed=%d wiped=%d pending=%d",
        stats.staged, stats.consumed, stats.wiped, stats.pending))
    print("  与独立摘要一致? " .. tostring(finalDigest == oracle) .. "  (oracle " .. oracle .. ")")
    local roundTripOk = finalDigest == oracle

    -- 7.3 明文不可 print / 不可 dump
    hr("3. 反 dump：对象只有方法，状态全在闭包里")
    print("  tostring(stream)      -> " .. tostring(stream))
    print("  tostring(cipher)      -> " .. tostring(c1))
    local _, e1 = pcall(function()
        return stream.pool
    end)
    local _, e2 = pcall(function()
        return stream.key
    end)
    local _, e3 = pcall(function()
        return c1.key
    end)
    local _, e4 = pcall(function()
        return stream.buffer
    end)
    print("  stream.pool           -> 拒绝: " .. tostring(e1))
    print("  stream.key            -> 拒绝: " .. tostring(e2))
    print("  cipher.key            -> 拒绝: " .. tostring(e3))
    print("  stream.buffer         -> 拒绝: " .. tostring(e4))
    local visible = 0
    for _ in pairs(stream) do
        visible = visible + 1
    end
    print(sfmt("  pairs(stream) 可见字段数 -> %d（方法走 __index，raw 表是空的）", visible))
    print("  getmetatable(stream)  -> " .. tostring(getmetatable(stream)))
    print(sfmt("  池内明文当前 %d B，只存在于 buffer 里，封闭在 drain 的 sink 参数中，",
        stream:stats().pending))
    print("    对外只剩摘要和计数；没有 buffer 句柄、没有 __index 分支能取字节。")

    -- 7.4 一口气解完：被 E_BACKLOG 挡住
    hr("4. 不能一次全部解出")
    local burst = c1:open(hex1)
    local okB1, nB1 = burst:pump()
    local okB2, errB2 = burst:pump()
    local okB3, errB3 = burst:pump()
    print(sfmt("  第 1 次 pump -> ok=%s, 产出 %s B（= x）", tostring(okB1), tostring(nB1)))
    print(sfmt("  第 2 次 pump -> ok=%s, %s", tostring(okB2), tostring(errB2)))
    print(sfmt("  第 3 次 pump -> ok=%s, %s", tostring(okB3), tostring(errB3)))
    local backlogOk = (okB2 == false and errB2 == "E_BACKLOG")
    burst:close()

    -- 7.5 定时清空：不按时取走就没了
    hr("5. 定时清空（过期即擦除，不可恢复）")
    local slow = c1:open(hex1)
    local okS, nS = slow:pump()
    local before = slow:stats()
    spin(meta.ttl * 1.8)
    local consumed = slow:drain()
    local after = slow:stats()
    print(sfmt("  pump 产出 %d B，等待 %.0f ms（TTL %.0f ms）", nS, meta.ttl * 1800, meta.ttl * 1000))
    print(sfmt("  drain 消费 %d B，过期擦除 %d B，池内 %d B -> %s",
        consumed, after.wiped - before.wiped, after.pending,
        (consumed == 0 and (after.wiped - before.wiped) == nS) and "全部按 TTL 擦掉" or "异常"))
    print(sfmt("  慢速解密摘要 %s（与 oracle 不一致 = 过期字节无法找回）", slow:digest()))
    local expiryOk = consumed == 0 and (after.wiped - before.wiped) == nS
        and slow:digest() ~= oracle
    slow:close()

    -- 7.6 回退路径 + 递增迭代：no loadstring 也能跑，且 escalate 下仍能往返
    hr("6. 回退路径 + 递增迭代（第 k 个量子做 k·x 次子轮）")
    local MSG3 = "escalating rounds: 第 k 个量子的解密代价是 k·x"
    local c3, meta3 = Cipher.new({ x = 4, codegen = false, escalate = true })
    local hex3 = c3:encrypt(MSG3)
    local s3 = c3:open(hex3)
    local q3 = 0
    while true do
        local ok, produced = s3:pump()
        if not ok then
            break
        end
        q3 = q3 + 1
        s3:drain()
        if produced == 0 then
            break
        end
    end
    local fbOk = s3:digest() == digestOfString(MSG3)
    print(sfmt("  派发模块 : %s（密钥与 loadstring 版本不同，但自洽）",
        meta3.usedCodegen and "loadstring" or "本地闭包回退"))
    print(sfmt("  x=4, 量子数 %d（末个量子 %d 次子轮/字节）, 密文 %s…, 摘要一致? %s",
        q3, 4 * q3, ssub(hex3, 1, 16), tostring(fbOk)))
    s3:close()

    -- 7.7 汇总
    hr("结果")
    print(sfmt("  ① 增量往返一致          : %s", roundTripOk and "PASS" or "FAIL"))
    print(sfmt("  ② 同明文密文随运行变化  : %s", distinctCipher and "PASS" or "FAIL"))
    print(sfmt("  ③ 反 dump（字段不可达） : %s", visible == 0 and "PASS" or "FAIL"))
    print(sfmt("  ④ 禁止一次解完(E_BACKLOG): %s", backlogOk and "PASS" or "FAIL"))
    print(sfmt("  ⑤ TTL 过期即擦除        : %s", expiryOk and "PASS" or "FAIL"))
    print(sfmt("  ⑥ 回退路径 + 递增迭代  : %s", fbOk and "PASS" or "FAIL"))
    local allOk = roundTripOk and distinctCipher and visible == 0 and backlogOk and expiryOk and fbOk
    print("  " .. (allOk and "全部通过。" or "存在失败项，见上。"))
    if not allOk then
        error("stream_cipher demo failed", 0)
    end
end

main()
