-- 对比 4 种 Base85 变体在真实 Luau (luau-0.735) 下的表现
local N = 148872                      -- 期望的字节数
local function mk(seed)
  -- 造 N 字节伪随机数据（xorshift32，纯 Luau）
  local b = buffer.create(N)
  local x = seed
  for i = 0, N - 1 do
    x = bit32.bxor(x, bit32.lshift(x, 13)); x = bit32.band(x, 4294967295)
    x = bit32.bxor(x, bit32.rshift(x, 17))
    x = bit32.bxor(x, bit32.lshift(x, 5));  x = bit32.band(x, 4294967295)
    buffer.writeu8(b, i, x % 256)
  end
  return b
end
local data = mk(0x12345678)

local ALPHA = {}
for i = 0, 84 do ALPHA[i] = string.char(32 + i) end   -- 顺序字母表，只为占位

-- (A) Adobe ASCII85：每 4 字节 -> 5 位，全零组写 'z'，不补位
local function enc_ascii85(b, n)
  local out = {}
  local full = n - (n % 4)
  for i = 0, full - 1, 4 do
    local v = buffer.readu32(b, i)
    if v == 0 then out[#out+1] = "z"
    else
      local t = {}
      for k = 4, 0, -1 do t[k+1] = string.char(32 + v % 85); v = math.floor(v / 85) end
      out[#out+1] = table.concat(t)
    end
  end
  -- 尾部: 补零到 4 字节，编码后截断
  local rem = n - full
  if rem > 0 then
    local pad = 4 - rem
    local v = 0
    for k = 0, 3 do
      local byte = 0
      if k < rem then byte = buffer.readu8(b, full + k) end
      v = v * 256 + byte
    end
    local t = {}
    for k = 4, 0, -1 do t[k+1] = string.char(32 + v % 85); v = math.floor(v / 85) end
    out[#out+1] = string.sub(table.concat(t), 1, rem + 1)
  end
  return table.concat(out)
end

-- (B) RFC1924：每 4 字节 -> 5 位，输出反序（低位先）
local function enc_rfc1924(b, n)
  local out = {}
  for i = 0, n - 4, 4 do
    local v = buffer.readu32(b, i)
    local t = {}
    for k = 0, 4 do t[#t+1] = string.char(33 + v % 85); v = math.floor(v / 85) end
    out[#out+1] = table.concat(t)
  end
  return table.concat(out)
end

-- (C) Z85：从 85^4 向下取位
local function enc_z85(b, n)
  local out = {}
  for i = 0, n - 4, 4 do
    local v = buffer.readu32(b, i)
    local t = {}
    for p = 4, 0, -1 do
      local d = math.floor(v / 85^p); v = v - d * 85^p
      t[#t+1] = string.char(32 + d)
    end
    out[#out+1] = table.concat(t)
  end
  return table.concat(out)
end

-- (D) 变长（base85 varint 风格：短！）
--     每字符承载 7 bit，前 4 位存长度类信息——用于检验 C 方案不可能的“5 整除”矛盾
local function enc_var85(b, n)
  local out = {}
  local bits, acc, cnt = 0, 0, 0
  for i = 0, n - 1 do
    acc = acc + buffer.readu8(b, i) * 2^bits
    bits = bits + 8
    while bits >= 7 do
      local d = acc % 128; acc = math.floor(acc / 128); bits = bits - 7
      out[#out+1] = string.char(32 + d % 85)
      cnt = cnt + 1
    end
  end
  if bits > 0 then out[#out+1] = string.char(32 + acc % 85) end
  return table.concat(out)
end

local a = enc_ascii85(data, N)
local b2 = enc_rfc1924(data, N)
local c = enc_z85(data, N)
local d2 = enc_var85(data, N)

print(string.format("A ascii85       len=%d  ratio=%.4f  mod5=%d", #a,  #a / N, #a % 5))
print(string.format("B rfc1924       len=%d  ratio=%.4f  mod5=%d", #b2, #b2 / N, #b2 % 5))
print(string.format("C z85           len=%d  ratio=%.4f  mod5=%d", #c,  #c / N, #c % 5))
print(string.format("D var85(7bit)   len=%d  ratio=%.4f  mod5=%d", #d2, #d2 / N, #d2 % 5))
print("--- 观测值(目标样本) ---")
print(string.format("sample          len=%d  ratio=%.5f  mod5=%d", 186090, 186090 / N, 186090 % 5))
