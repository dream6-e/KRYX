--!nocheck
--[[
================================================================================
 examples/stream_cipher.lua —— 演示入口（内核在 examples/stream_cipher_core.lua）
================================================================================

运行：toolchains/bin/luau examples/stream_cipher.lua

六项断言全过则 exit 0；任一项失败会 error() 退出。
================================================================================
]]

local core = require("./stream_cipher_core")

local Cipher = core.Cipher
local digestOfString = core.digestOfString
local spin = core.spin
local sfmt = core.fmt
local ssub = core.sub

--------------------------------------------------------------------------------
-- 7. 演示（只用 core 的公开接口 + 摘要工具）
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
    print(sfmt("  密钥来源 : 运行期熵 %d 字（%d bit 名义）-> 4 轮 × 32 次派发调用摊开，指纹 %s",
        meta.seedWords, meta.seedBits, meta.fingerprint))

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
