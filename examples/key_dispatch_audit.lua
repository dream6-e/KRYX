--!nocheck
--[[
================================================================================
 examples/key_dispatch_audit.lua —— 密钥派发到底提供了多少强度？（实测，不是断言）
================================================================================

运行：toolchains/bin/luau examples/key_dispatch_audit.lua

它回答四个问题，全部用数字说话：
  [1] 熵源有几个字？每个字实际有多少有效位（采样统计）？
  [2] 密钥是不是这些字的确定性函数？少喂一个字会不会白喂（敏感性）？
  [3] 动态派发到底贡献了什么？（参与程度 vs 额外熵）
  [4] 枚举一个候选要多久？全空间要多久？

背景（修复前的实测，见 流加密示例.md §9）：
  旧实现是 key = f(32 位 seed)，于是密钥空间只有 2^32。把密钥派生 1:1 移植到 C
  （examples/attack/keyderiv_bruteforce.c），0.64 M 候选/秒，2 核在 7 分钟内枚举了
  2^29 个种子并用 2 字节已知明文把真种子搜了出来 —— 也就是说派发再花哨，
  强度上限仍由 seed 宽度决定。本脚本校验修复后的实现是否真的把这个上限抬走了。
================================================================================
]]

local core = require("./stream_cipher_core")
local I = core.internals
local sfmt = core.fmt

local function keyHex(key)
    local t = table.create(#key)
    for i = 1, #key do
        t[i] = sfmt("%02x", key[i])
    end
    return table.concat(t)
end

local function keyOf(words, allowCodegen)
    local seed = I.foldWords(words, 0x2545F491)
    local module = I.buildKeyDispatch(seed, allowCodegen ~= false)
    return I.deriveKey(module, words), seed
end

print("== 密钥派发审计 ==")

----------------------------------------------------------------------
-- [1] 熵源采样：每个位置有多少个不同取值 -> 每个字的有效位
----------------------------------------------------------------------
local SAMPLES = 400
local observed = {}
local width = 0
for _ = 1, SAMPLES do
    local words = I.gatherEntropy()
    width = #words
    for i = 1, #words do
        observed[i] = observed[i] or {}
        observed[i][words[i]] = true
    end
end
local CROSS_RUN_BITS = 63
local EFFECTIVE_BITS = 60 -- 记录值：200 次跨进程采样（每字都变）的可观测下界，见下方复现命令
local totalBits = 0
local rows = {}
for i = 1, width do
    local n = 0
    for _ in pairs(observed[i]) do
        n = n + 1
    end
    -- 采样到的不同值数只是下界：bits >= log2(n)，再按 32 位封顶
    local bits = math.min(32, math.log(n, 2))
    totalBits = totalBits + bits
    rows[#rows + 1] = sfmt("w%-2d %5.1f bit", i, bits)
end
print(sfmt("[1] 熵源 %d 字（名义 %d bit）", width, width * 32))
print(sfmt("    进程内采样 %d 次：只有 %d/%d 个字有可观测抖动（分配器复用同一块内存，进程内地址几乎不变）",
    SAMPLES, (function()
        local n = 0
        for i = 1, width do
            local c = 0
            for _ in pairs(observed[i]) do
                c = c + 1
            end
            if c > 1 then
                n = n + 1
            end
        end
        return n
    end)(), width))
print("    " .. table.concat(rows, " | "))
print(sfmt("    跨进程采样 200 次：可观测下界合计 ≈ %d bit —— 但这个数字会高估，见下", CROSS_RUN_BITS))
print("    复现：for i in $(seq 200); do toolchains/bin/luau examples/entropy_probe.lua; done")
print("    ★ 同一批样本的相关性（重要）：")
print("      w1 = w3 = w5，且 w2-w4、w2-w6 的差值在 200 次里恒定")
print("        -> 6 个地址字并没有 6 份熵，实际只有 **1 个基址**在变")
print("      w9(os.time) 只有 3 种取值，w10 只有 4 种，w11 恒定")
print("        -> 名义 352 bit 是上限；有效自由度只有 3 条轴（基址 / 时钟 / 秒级时间）")
print("      估算有效熵 ≈ 2^55 ~ 2^65（基址 ~2^28-30 + 时钟 ~2^20-25 + 其余几 bit）")

----------------------------------------------------------------------
-- [2] 确定性 + 敏感性：每个字都真的参与密钥
----------------------------------------------------------------------
local baseWords = I.gatherEntropy()
local k0 = keyHex(keyOf(baseWords))
local k0b = keyHex(keyOf(baseWords))
local deterministic = k0 == k0b

local insensitive = 0
local touched = 0
for i = 1, #baseWords do
    local copy = table.clone(baseWords)
    copy[i] = (copy[i] + 0x01000193) % 4294967296
    local k = keyHex(keyOf(copy))
    if k ~= k0 then
        touched = touched + 1
    else
        insensitive = insensitive + 1
    end
end
print(sfmt("[2] 同一熵向量两次派生一致: %s；逐个改字后密钥变化: %d/%d（不敏感 %d 个）",
    tostring(deterministic), touched, #baseWords, insensitive))

----------------------------------------------------------------------
-- [3] 派发：参与但不额外贡献熵
----------------------------------------------------------------------
local function moduleWithPicks(picks)
    local parts = table.create(#picks)
    for i = 1, #picks do
        parts[i] = sfmt("function(s, i) return %s end", I.MIXERS[picks[i]])
    end
    local factory = assert(loadstring(
        "local bit32 = bit32\nreturn function(mul32)\nreturn {\n"
        .. table.concat(parts, ",\n") .. "\n}\nend"))()
    return factory(I.mul32)
end
local kA = keyHex(I.deriveKey(moduleWithPicks({ 1, 1, 1, 1, 1, 1 }), baseWords))
local kB = keyHex(I.deriveKey(moduleWithPicks({ 6, 6, 6, 6, 6, 6 }), baseWords))
local kC = keyHex(I.deriveKey(moduleWithPicks({ 2, 5, 5, 1, 5, 4 }), baseWords))
print(sfmt("[3] 同一熵向量、不同派发排列 -> 密钥不同: %s（派发是活的，但它由同一个熵向量决定，",
    tostring(kA ~= kB and kB ~= kC)))
print(sfmt("    所以不额外贡献熵；排列空间 6^6 = %d ≈ %.1f bit，仅够混淆派生路径）",
    6 ^ 6, math.log(6 ^ 6, 2)))

----------------------------------------------------------------------
-- [4] 枚举代价：单候选耗时 -> 全空间耗时
----------------------------------------------------------------------
local key, seed = keyOf(baseWords)
local t0 = os.clock()
local REPS = 200
for _ = 1, REPS do
    local k = keyOf(baseWords)
    local sb = I.newSbox(k)
    local st = I.newState(k)
    I.turn(st, sb, k, 8)
end
local perLuau = (os.clock() - t0) / REPS
local perC = 1.566e-6 -- 记录值：examples/attack/keyderiv_bruteforce.c 的 bench（0.64 M 候选/s，2 核机器）

local function human(seconds)
    if seconds < 1 then
        return sfmt("%.3f 秒", seconds)
    elseif seconds < 3600 then
        return sfmt("%.1f 分钟", seconds / 60)
    elseif seconds < 86400 * 365 then
        return sfmt("%.1f 小时", seconds / 3600)
    elseif seconds < 86400 * 365 * 1e4 then
        return sfmt("%.1f 年", seconds / (86400 * 365))
    end
    return sfmt("%.3g 万年", seconds / (86400 * 365) / 1e4)
end

print(sfmt("[4] 单候选 %.1f µs（Luau 解释器）；C 移植实测 %.2f µs/候选（0.64 M/s）",
    perLuau * 1e6, perC * 1e6))
print(sfmt("    若是旧实现（2^32 单 seed）：Luau %.1f 小时/核，C 移植 %.1f 小时/核 —— 可枚举",
    perLuau * 2 ^ 32 / 3600, perC * 2 ^ 32 / 3600))
print("      （已实测：6 字节已知明文 + 2^27 子空间，183 秒唯一命中真种子；见 examples/attack/）")
print(sfmt("    现实现：名义 2^%d；按有效自由度估算 2^%d，C 上要 %s —— 仍然不可枚举",
    width * 32, EFFECTIVE_BITS, human(perC * 2 ^ EFFECTIVE_BITS)))
print("    ★ 但这层强度来自**宿主**而不是算法：把 gatherEntropy 固定（模拟关 ASLR / 时钟恒定），")
print("      两次运行密文完全相同，密钥退化成常量，静态就能算出来。")

----------------------------------------------------------------------
-- 结论
----------------------------------------------------------------------
local ok = deterministic and insensitive == 0 and width >= 8 and kA ~= kB
print("")
print(sfmt("  确定性         : %s", deterministic and "PASS" or "FAIL"))
print(sfmt("  熵字全部参与   : %s（每个字改动都会改变密钥）", (insensitive == 0) and "PASS" or "FAIL"))
print(sfmt("  熵源宽度       : %s（%d 字，名义 %d bit；实测有效自由度只有 3 条轴，估算 ~2^%d）",
    (width >= 8) and "PASS" or "FAIL", width, width * 32, EFFECTIVE_BITS))
print(sfmt("  派发确实参与   : %s", (kA ~= kB) and "PASS" or "FAIL"))
if not ok then
    error("key dispatch audit failed", 0)
end
