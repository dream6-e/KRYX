-- prom-uvm VM body (PLAN §4.2 / §9.1 / §15 phases 1-2).
-- Tokens like %%COL_OP%% are substituted per build by runtime.rs from the
-- shared Layout bundle; the container format is defined in encoder.rs.
-- Interface one: local R = ... (a Luau buffer) -> program closure.
-- Outer shape imitates the Luraph vm.lua idiom: `local R = ...` plus a
-- single `return ({...}):F()`; helpers are table fields invoked with
-- colon syntax (self first). Field names stay descriptive and the file
-- stays multi-line for maintainability; short random field names and
-- minification are render-stage concerns (phase 3+).
-- Container v6 hardening (phase 3): per-proto instruction cipher is the
-- Luraph 15.2 report §2.5 bit32 29-bit xorshift (28-bit LCG-derived seed
-- key); jump-target permutation unchanged; constant pool uses one word
-- cipher family (chain-xor, rotate, odd-round byte-swap, modular add,
-- post-xor) with per-type iteration parameters (round count + rotation
-- schedule); strings additionally run on a scratch buffer;
-- the four seeds are layout tokens substituted per build.
--
-- Data operations (PLAN §9.6, measured 2026-12-24 on standalone Luau 0.735):
-- decoding reads the container buffer with direct inline buffer.read*
-- calls (no per-field Lua helper calls), segment bounds via buffer.len;
-- decoded numeric columns are presized with table.create. The pure
-- buffer-fetch variant (skip columns, read fields in the loop) decoded
-- ~3.4x faster but executed ~43% slower (four native reads per instruction
-- lose to table lookups), so the fetch loop keeps SoA table columns with
-- RK operands resolved inline. Constant pool and register file stay Lua
-- tables: they hold untyped values a buffer cannot store.
--
-- Frames: locals live in cells (cells[idx] = {value}); closures capture
-- cell objects as upvalues. Each compiled closure carries its host
-- function's environment through the wrapper: at CLOSURE time the wrapper
-- is setfenv'd to the creating frame's env (Lua 5.1 creation-time env
-- inheritance, so nested closures see the creator's globals), and at call
-- time the wrapper reads its own env via `getfenv(clos)` (self-reference),
-- so a later stage-1 `setfenv(closure, env)` (the Wrap pattern) takes
-- effect exactly as it would for native code. (Luau quirk, measured:
-- `getfenv(0)` inside a function returns the thread globals, NOT the
-- function's setfenv env, even though global access does use that env --
-- hence the self-reference.) Tail calls between compiled
-- closures go through a trampoline (frame fields are swapped and the
-- outer loop continues), so tail recursion does not grow the host stack.
local R = ...
if type(R) ~= "buffer" then
  error("prom-uvm: container must be a buffer", 0)
end

-- Default environment (root closure / tail-call fallback): captured from
-- this chunk itself. NB on standalone Luau 0.735 the _G table is a readonly
-- snapshot and NOT the globals table (measured), while getfenv(0) of a
-- loadstring chunk is the writable global environment.
local env0 = (getfenv and getfenv(0)) or _G
local hostSetfenv = setfenv
local hostGetfenv = getfenv

local readu8 = buffer.readu8
local readu32 = buffer.readu32
local readi32 = buffer.readi32
local readf64 = buffer.readf64
local readstring = buffer.readstring
local bufferLen = buffer.len
local tableCreate = table.create
local unpack = table.unpack or unpack
local bxor = bit32.bxor
local band = bit32.band
local lshift = bit32.lshift
local rshift = bit32.rshift
local bor = bit32.bor
local lrotate = bit32.lrotate
local rrotate = bit32.rrotate
local writeu32 = buffer.writeu32
local bufferFromString = buffer.fromstring
local extractBits = bit32.extract
local stringByte = string.byte
local stringChar = string.char
local tableConcat = table.concat
local mathFloor = math.floor
local MOD32 = 4294967296

-- Container v2 ciphers (mirror encoder.rs exactly): shared LCG step and
-- per-index seed mixing. Every intermediate fits f64 exactly
-- (state < 2^32, small multiplier), so results match Rust bit-for-bit.
local function lcgNext(s)
  return (s * 1664525 + 1013904223) % MOD32
end
local function mixSeed(seed, idx)
  return bxor(seed, (idx * 2654435761) % MOD32)
end
-- 28-bit LCG (Luraph 15.2 report §2.5): 772109*x + 99839573 (mod 2^28).
local function lcg28(x)
  return (772109 * x + 99839573) % 268435456
end
-- 29-bit xorshift step (report §2.5): shifts 13/13/14, mask 2^29-1.
local function xsStep(l)
  l = band(bxor(l, lshift(l, 13)), 536870911)
  l = bxor(l, rshift(l, 13))
  l = band(bxor(l, lshift(l, 14)), 536870911)
  return l
end
local function bswap32(x)
  return bor(
    lshift(band(x, 255), 24),
    bor(lshift(band(x, 65280), 8), bor(rshift(band(x, 16711680), 8), rshift(x, 24)))
  )
end
-- v4 constant-pool string cipher, decrypt direction (mirror of
-- encoder.rs str_decrypt): six rounds over LE words in a scratch
-- buffer, inverted in reverse round/word order. `raw` is the padded
-- ciphertext; returns the original-length plaintext string.
-- Unified const-cipher round keys (mirror of encoder.rs
-- word_round_keys): (chain, post-xor, additive) per round from the LCG.
local function wordRoundKeys(seed, rounds)
  local rk1, rk2, adk = tableCreate(rounds), tableCreate(rounds), tableCreate(rounds)
  local s = seed
  for r = 1, rounds do
    s = lcgNext(s)
    rk1[r] = bxor(s, lrotate(s, 11))
    s = lcgNext(s)
    rk2[r] = bxor(s, rrotate(s, 7))
    s = lcgNext(s)
    adk[r] = s
  end
  return rk1, rk2, adk
end
local function decryptStr(raw, origLen, seed)
  local buf = bufferFromString(raw)
  local nw = #raw / 4
  local rk1, rk2, adk = wordRoundKeys(seed, 6)
  for r = 6, 1, -1 do
    for i = nw, 1, -1 do
      local chain = rk1[r]
      if i > 1 then
        chain = readu32(buf, (i - 2) * 4)
      end
      local x = bxor(readu32(buf, (i - 1) * 4), rk2[r])
      x = (x - adk[r]) % MOD32
      if r % 2 == 0 then
        x = bswap32(x)
      end
      local rot = ((r - 1) * 7 + (i - 1) * 5 + 3) % 31 + 1
      x = rrotate(x, rot)
      x = bxor(x, chain)
      writeu32(buf, (i - 1) * 4, x)
    end
  end
  return readstring(buf, 0, origLen)
end
-- v5 byte cipher (bool/nil), decrypt direction (mirror of encoder.rs
-- byte_decrypt): 10 rounds of keystream-xor / bit-rotate / xor-fold.
-- Unified const word cipher, decrypt direction (mirror of encoder.rs
-- decipher_words): same rounds as decryptStr with per-type iteration
-- parameters (rounds, rotation coeffs ra/rb/rc). Mutates `words` in place.
local function decryptWords(words, seed, rounds, ra, rb, rc)
  local rk1, rk2, adk = wordRoundKeys(seed, rounds)
  local n = #words
  for r = rounds, 1, -1 do
    local r0 = r - 1
    for i = n, 1, -1 do
      local chain = rk1[r]
      if i > 1 then
        chain = words[i - 1]
      end
      local x = bxor(words[i], rk2[r])
      x = (x - adk[r]) % MOD32
      if r0 % 2 == 1 then
        x = bswap32(x)
      end
      local rot = ((r0 * ra + (i - 1) * rb + rc) % 31) + 1
      x = rrotate(x, rot)
      words[i] = bxor(x, chain)
    end
  end
end

-- Compiled closure -> { proto = ..., upvals = ... }, for the tail-call
-- trampoline. Weak keys: closures stay collectable with the program.
local compiled = setmetatable({}, { __mode = "k" })

return ({
  pack = function(self, ...)
    return { n = select("#", ...), ... }
  end,
  decode = function(self, cur, depth)
  if depth > 256 then
    error("prom-uvm: proto nesting too deep", 0)
  end
  local myIdx = cur.idx
  cur.idx = myIdx + 1
  local childCount = readu32(R, cur.p) - %%OFF_CHILD%%
  cur.p += 4
  local constCount = readu32(R, cur.p) - %%OFF_CONST%%
  cur.p += 4
  local instrCount = readu32(R, cur.p) - %%OFF_INSTR%%
  cur.p += 4
  if
    childCount < 0
    or constCount < 0
    or instrCount < 0
    or constCount > cur.len
    or instrCount > cur.len
  then
    error("prom-uvm: bad segment counts (layout mismatch?)", 0)
  end
  local maxRegs = readu32(R, cur.p)
  cur.p += 4
  if maxRegs > 16777216 then
    error("prom-uvm: implausible register count", 0)
  end
  local params = readu8(R, cur.p)
  cur.p += 1
  local vararg = readu8(R, cur.p) ~= 0
  cur.p += 3 -- vararg u8 + reserved u16

  local consts = tableCreate(constCount)
  for i = 1, constCount do
    local tag = readu8(R, cur.p)
    cur.p += 1
    if tag == 0 then
      local words = { readu32(R, cur.p) }
      cur.p += 4
      decryptWords(words, mixSeed(%%NUM_SEED%%, (i - 1) * 16 + 4), 6, 13, 0, 11)
      if words[1] ~= 78 then
        error("prom-uvm: bad nil marker (layout mismatch?)", 0)
      end
      consts[i] = nil
    elseif tag == 1 then
      local words = { readu32(R, cur.p) }
      cur.p += 4
      decryptWords(words, mixSeed(%%NUM_SEED%%, (i - 1) * 16 + 3), 5, 13, 0, 3)
      consts[i] = words[1] ~= 0
    elseif tag == 2 then
      local words = { readu32(R, cur.p), readu32(R, cur.p + 4) }
      cur.p += 8
      decryptWords(words, mixSeed(%%NUM_SEED%%, (i - 1) * 16 + 1), 8, 11, 7, 5)
      local lo, hi = words[1], words[2]
      if hi >= 2147483648 then
        -- Sign-extend through hi_signed * 2^32 (exact for |v| < 2^53).
        consts[i] = lo + (hi - 4294967296) * 4294967296
      else
        consts[i] = lo + hi * 4294967296
      end
    elseif tag == 3 then
      local words = { readu32(R, cur.p), readu32(R, cur.p + 4) }
      cur.p += 8
      decryptWords(words, mixSeed(%%NUM_SEED%%, (i - 1) * 16 + 2), 9, 5, 13, 9)
      local fb = bufferFromString("\0\0\0\0\0\0\0\0")
      writeu32(fb, 0, words[1])
      writeu32(fb, 4, words[2])
      consts[i] = readf64(fb, 0)
    elseif tag == 4 then
      local len = readu32(R, cur.p)
      cur.p += 4
      local storedLen = len
      if len % 4 ~= 0 then
        storedLen = len + (4 - len % 4)
      end
      local raw = readstring(R, cur.p, storedLen)
      cur.p += storedLen
      if len == 0 then
        consts[i] = ""
      else
        consts[i] = decryptStr(raw, len, mixSeed(%%STR_SEED%%, i - 1))
      end
    else
      error("prom-uvm: bad const tag " .. tostring(tag), 0)
    end
  end

  local instrBytes = instrCount * 16
  if cur.p + instrBytes > cur.len then
    error("prom-uvm: truncated instruction segment", 0)
  end
  local opCol = tableCreate(instrCount)
  local aCol = tableCreate(instrCount)
  local bCol = tableCreate(instrCount)
  local cCol = tableCreate(instrCount)
  -- v3 instruction cipher (report §2.5 29-bit xorshift; mirror of
  -- encoder.rs): kf from the 28-bit LCG state; instr 1's op word
  -- recovers the xorshift seed L = plain op, then one step per
  -- instruction XORs 7-bit chunks into the low bits (a@0, b@7, op@14, c@21).
  local m0 = lcg28(band(mixSeed(%%MASK_SEED%%, myIdx), 268435455))
  local kf = band(bxor(m0, band(rshift(m0, 29), 7)), 536870911)
  local xsL = 0
  for i = 1, instrCount do
    local w0 = readu32(R, cur.p)
    local w1 = readu32(R, cur.p + 4)
    local w2 = readu32(R, cur.p + 8)
    local w3 = readu32(R, cur.p + 12)
    cur.p += 16
    local p0, p1, p2, p3
    if i == 1 then
      p0 = bxor(w0, kf)
      xsL = xsStep(p0)
      p1 = bxor(w1, band(rshift(xsL, 0), 127))
      p2 = bxor(w2, band(rshift(xsL, 7), 127))
      p3 = bxor(w3, band(rshift(xsL, 21), 127))
    else
      xsL = xsStep(xsL)
      p0 = bxor(w0, band(rshift(xsL, 14), 127))
      p1 = bxor(w1, band(rshift(xsL, 0), 127))
      p2 = bxor(w2, band(rshift(xsL, 7), 127))
      p3 = bxor(w3, band(rshift(xsL, 21), 127))
    end
    opCol[i] = p0
    aCol[i] = p1 >= 2147483648 and p1 - MOD32 or p1
    bCol[i] = p2 >= 2147483648 and p2 - MOD32 or p2
    cCol[i] = p3 >= 2147483648 and p3 - MOD32 or p3
  end

  -- Invert this proto's jump-target permutation (encoder.rs jump_perm).
  if instrCount > 0 then
    local perm = tableCreate(instrCount)
    for i = 1, instrCount do
      perm[i] = i - 1
    end
    local js = mixSeed(%%JUMP_SEED%%, myIdx)
    for i = instrCount, 2, -1 do
      js = lcgNext(js)
      local j = mathFloor(js * i / MOD32)
      perm[i], perm[j + 1] = perm[j + 1], perm[i]
    end
    local inv = tableCreate(instrCount)
    for real = 1, instrCount do
      inv[perm[real] + 1] = real - 1
    end
    for i = 1, instrCount do
      local op = opCol[i]
      if
        op == %%WIRE_JMP%%
        or op == %%WIRE_JFALSE%%
        or op == %%WIRE_JTRUE%%
      then
        local t = aCol[i]
        if t < 0 or t >= instrCount then
          error("prom-uvm: bad jump target", 0)
        end
        aCol[i] = inv[t + 1]
      end
    end
  end

  local children = tableCreate(childCount)
  for i = 1, childCount do
    children[i] = self:decode(cur, depth + 1)
  end

  local p = {}
  p[%%COL_OP%%] = opCol
  p[%%COL_A%%] = aCol
  p[%%COL_B%%] = bCol
  p[%%COL_C%%] = cCol
  p[%%COL_CONSTS%%] = consts
  p[%%COL_CHILDREN%%] = children
  p[%%COL_META%%] = { maxRegs, params, vararg, instrCount }
  return p
end,



  run = function(self, startProto, startUpvals, fenv, ...)
  local proto = startProto
  local upvals = startUpvals
  local argPack = self:pack(...)
  while true do
    local meta = proto[%%COL_META%%]
    local maxRegs = meta[1]
    local params = meta[2]
    local varargFlag = meta[3]
    local instrCount = meta[4]
    local regs = tableCreate(maxRegs)
    local cells = {}
    local va = { n = 0 }
    for i = 1, params do
      regs[i] = argPack[i]
    end
    if varargFlag then
      local extra = argPack.n - params
      if extra > 0 then
        va.n = extra
        for i = 1, extra do
          va[i] = argPack[params + i]
        end
      end
    end
    local OP = proto[%%COL_OP%%]
    local A = proto[%%COL_A%%]
    local B = proto[%%COL_B%%]
    local C = proto[%%COL_C%%]
    local consts = proto[%%COL_CONSTS%%]
    local children = proto[%%COL_CHILDREN%%]

    local top0 = 0
    local tailReq = nil
    local stop = false
    local pc = 1
    while not stop do
      if pc > instrCount then
        error("prom-uvm: pc out of range at " .. tostring(pc - 1), 0)
      end
      local op = OP[pc]
      local a = A[pc]
      local b = B[pc]
      local c = C[pc]
      pc += 1

      if op == %%WIRE_LOADK%% then
        if b < 0 then
          regs[a + 1] = consts[-b]
        else
          regs[a + 1] = regs[b + 1]
        end
      elseif op == %%WIRE_GETCELL%% then
        local cell = cells[b + 1]
        if cell then
          regs[a + 1] = cell[1]
        else
          regs[a + 1] = nil
        end
      elseif op == %%WIRE_SETCELL%% then
        local cell = cells[a + 1]
        if not cell then
          cell = {}
          cells[a + 1] = cell
        end
        cell[1] = regs[b + 1]
      elseif op == %%WIRE_MOVE%% then
        if b < 0 then
          regs[a + 1] = consts[-b]
        else
          regs[a + 1] = regs[b + 1]
        end
      elseif op == %%WIRE_CALL%% then
        local f = regs[a + 1]
        local nargs = b
        if nargs < 0 then
          nargs = top0 - (a + 1)
        end
        local res = self:pack(f(unpack(regs, a + 2, a + 1 + nargs)))
        if c < 0 then
          for i = 1, res.n do
            regs[a + i] = res[i]
          end
          top0 = a + res.n
        else
          for i = 1, c do
            regs[a + i] = res[i]
          end
          top0 = a + c
        end
      elseif op == %%WIRE_RETURN%% then
        local nret = b
        if nret < 0 then
          nret = top0 - a
        end
        if nret <= 0 then
          return
        end
        return unpack(regs, a + 1, a + nret)
      elseif op == %%WIRE_TAILCALL%% then
        local f = regs[a + 1]
        local nargs = b
        if nargs < 0 then
          nargs = top0 - (a + 1)
        end
        local info = compiled[f]
        if info then
          local np = { n = nargs }
          for i = 1, nargs do
            np[i] = regs[a + 1 + i]
          end
          tailReq = {
            proto = info.proto,
            upvals = info.upvals,
            fenv = (hostGetfenv and hostGetfenv(f)) or env0,
            pack = np,
          }
          stop = true
        else
          return f(unpack(regs, a + 2, a + 1 + nargs))
        end
      elseif op == %%WIRE_GETUP%% then
        local cell = upvals[b + 1]
        if cell then
          regs[a + 1] = cell[1]
        else
          regs[a + 1] = nil
        end
      elseif op == %%WIRE_SETUP%% then
        upvals[a + 1][1] = regs[b + 1]
      elseif op == %%WIRE_JMP%% then
        pc = a + 1
      elseif op == %%WIRE_JFALSE%% then
        local bv = b
        if bv < 0 then bv = consts[-bv] else bv = regs[bv + 1] end
        if not bv then
          pc = a + 1
        end
      elseif op == %%WIRE_JTRUE%% then
        local bv = b
        if bv < 0 then bv = consts[-bv] else bv = regs[bv + 1] end
        if bv then
          pc = a + 1
        end
      elseif op == %%WIRE_GETTABLE%% then
        local bv = b
        if bv < 0 then bv = consts[-bv] else bv = regs[bv + 1] end
        local cv = c
        if cv < 0 then cv = consts[-cv] else cv = regs[cv + 1] end
        regs[a + 1] = bv[cv]
      elseif op == %%WIRE_SETTABLE%% then
        local bv = b
        if bv < 0 then bv = consts[-bv] else bv = regs[bv + 1] end
        local cv = c
        if cv < 0 then cv = consts[-cv] else cv = regs[cv + 1] end
        regs[a + 1][bv] = cv
      elseif op == %%WIRE_ADD%% then
        local bv = b
        if bv < 0 then bv = consts[-bv] else bv = regs[bv + 1] end
        local cv = c
        if cv < 0 then cv = consts[-cv] else cv = regs[cv + 1] end
        regs[a + 1] = bv + cv
      elseif op == %%WIRE_SUB%% then
        local bv = b
        if bv < 0 then bv = consts[-bv] else bv = regs[bv + 1] end
        local cv = c
        if cv < 0 then cv = consts[-cv] else cv = regs[cv + 1] end
        regs[a + 1] = bv - cv
      elseif op == %%WIRE_MUL%% then
        local bv = b
        if bv < 0 then bv = consts[-bv] else bv = regs[bv + 1] end
        local cv = c
        if cv < 0 then cv = consts[-cv] else cv = regs[cv + 1] end
        regs[a + 1] = bv * cv
      elseif op == %%WIRE_DIV%% then
        local bv = b
        if bv < 0 then bv = consts[-bv] else bv = regs[bv + 1] end
        local cv = c
        if cv < 0 then cv = consts[-cv] else cv = regs[cv + 1] end
        regs[a + 1] = bv / cv
      elseif op == %%WIRE_IDIV%% then
        local bv = b
        if bv < 0 then bv = consts[-bv] else bv = regs[bv + 1] end
        local cv = c
        if cv < 0 then cv = consts[-cv] else cv = regs[cv + 1] end
        regs[a + 1] = bv // cv
      elseif op == %%WIRE_MOD%% then
        local bv = b
        if bv < 0 then bv = consts[-bv] else bv = regs[bv + 1] end
        local cv = c
        if cv < 0 then cv = consts[-cv] else cv = regs[cv + 1] end
        regs[a + 1] = bv % cv
      elseif op == %%WIRE_POW%% then
        local bv = b
        if bv < 0 then bv = consts[-bv] else bv = regs[bv + 1] end
        local cv = c
        if cv < 0 then cv = consts[-cv] else cv = regs[cv + 1] end
        regs[a + 1] = bv ^ cv
      elseif op == %%WIRE_CONCAT%% then
        local bv = b
        if bv < 0 then bv = consts[-bv] else bv = regs[bv + 1] end
        local cv = c
        if cv < 0 then cv = consts[-cv] else cv = regs[cv + 1] end
        regs[a + 1] = bv .. cv
      elseif op == %%WIRE_EQ%% then
        local bv = b
        if bv < 0 then bv = consts[-bv] else bv = regs[bv + 1] end
        local cv = c
        if cv < 0 then cv = consts[-cv] else cv = regs[cv + 1] end
        regs[a + 1] = bv == cv
      elseif op == %%WIRE_NE%% then
        local bv = b
        if bv < 0 then bv = consts[-bv] else bv = regs[bv + 1] end
        local cv = c
        if cv < 0 then cv = consts[-cv] else cv = regs[cv + 1] end
        regs[a + 1] = bv ~= cv
      elseif op == %%WIRE_LT%% then
        local bv = b
        if bv < 0 then bv = consts[-bv] else bv = regs[bv + 1] end
        local cv = c
        if cv < 0 then cv = consts[-cv] else cv = regs[cv + 1] end
        regs[a + 1] = bv < cv
      elseif op == %%WIRE_LE%% then
        local bv = b
        if bv < 0 then bv = consts[-bv] else bv = regs[bv + 1] end
        local cv = c
        if cv < 0 then cv = consts[-cv] else cv = regs[cv + 1] end
        regs[a + 1] = bv <= cv
      elseif op == %%WIRE_GT%% then
        local bv = b
        if bv < 0 then bv = consts[-bv] else bv = regs[bv + 1] end
        local cv = c
        if cv < 0 then cv = consts[-cv] else cv = regs[cv + 1] end
        regs[a + 1] = bv > cv
      elseif op == %%WIRE_GE%% then
        local bv = b
        if bv < 0 then bv = consts[-bv] else bv = regs[bv + 1] end
        local cv = c
        if cv < 0 then cv = consts[-cv] else cv = regs[cv + 1] end
        regs[a + 1] = bv >= cv
      elseif op == %%WIRE_LOADNIL%% then
        for i = 1, b do
          regs[a + i] = nil
        end
      elseif op == %%WIRE_LOADBOOL%% then
        regs[a + 1] = b ~= 0
      elseif op == %%WIRE_NEG%% then
        local bv = b
        if bv < 0 then bv = consts[-bv] else bv = regs[bv + 1] end
        regs[a + 1] = -bv
      elseif op == %%WIRE_NOT%% then
        local bv = b
        if bv < 0 then bv = consts[-bv] else bv = regs[bv + 1] end
        regs[a + 1] = not bv
      elseif op == %%WIRE_LEN%% then
        local bv = b
        if bv < 0 then bv = consts[-bv] else bv = regs[bv + 1] end
        regs[a + 1] = #bv
      elseif op == %%WIRE_VARARG%% then
        local cnt = b
        if cnt < 0 then
          cnt = va.n
        end
        for i = 1, cnt do
          regs[a + i] = va[i]
        end
        top0 = a + cnt
      elseif op == %%WIRE_TABLE%% then
        if b > 0 then
          regs[a + 1] = tableCreate(b)
        else
          regs[a + 1] = {}
        end
      elseif op == %%WIRE_SETLIST%% then
        local t = regs[a + 1]
        local cnt = top0 - b
        for i = 1, cnt do
          t[c + i - 1] = regs[b + i]
        end
      elseif op == %%WIRE_CELL%% then
        cells[a + 1] = {}
      elseif op == %%WIRE_CLOSURE%% then
        local child = children[b + 1]
        local ups = tableCreate(c)
        for i = 1, c do
          local dop = OP[pc + i - 1]
          local da = A[pc + i - 1]
          if dop == %%WIRE_UPVALLOCAL%% then
            local cell = cells[da + 1]
            if not cell then
              cell = {}
              cells[da + 1] = cell
            end
            ups[i] = cell
          elseif dop == %%WIRE_UPVALUP%% then
            ups[i] = upvals[da + 1]
          end
        end
        pc += c
        local clos
        clos = function(...)
          return self:run(child, ups, (hostGetfenv and hostGetfenv(clos)) or env0, ...)
        end
        if hostSetfenv then
          hostSetfenv(clos, fenv)
        end
        compiled[clos] = { proto = child, upvals = ups }
        regs[a + 1] = clos
      elseif op == %%WIRE_GETGLOBAL%% then
        local bv = b
        if bv < 0 then bv = consts[-bv] else bv = regs[bv + 1] end
        regs[a + 1] = fenv[bv]
      elseif op == %%WIRE_SETGLOBAL%% then
        local bv = b
        if bv < 0 then bv = consts[-bv] else bv = regs[bv + 1] end
        fenv[bv] = regs[a + 1]
      elseif op == %%WIRE_UPVALLOCAL%% or op == %%WIRE_UPVALUP%% then
        error("prom-uvm: upvalue descriptor executed outside Closure", 0)
      else
        error(
          "prom-uvm: bad opcode "
            .. tostring(op)
            .. " at pc "
            .. tostring(pc - 1)
            .. " (layout mismatch?)",
          0
        )
      end
    end

    if not tailReq then
      return
    end
    proto = tailReq.proto
    upvals = tailReq.upvals
    fenv = tailReq.fenv
    argPack = tailReq.pack
  end
end,
  F = function(self)
    local containerLen = bufferLen(R)
    if containerLen < 8 or readu32(R, 0) ~= %%MAGIC%% then
      error("prom-uvm: bad container magic", 0)
    end
    local version = readu8(R, 4)
    if version ~= %%VERSION%% then
      error("prom-uvm: unsupported container version " .. tostring(version), 0)
    end
    -- flags u8 + reserved u16 skipped; root proto starts at offset 8.
    local root = self:decode({ p = 8, len = containerLen, idx = 0 }, 0)
    local rootClosure
    rootClosure = function(...)
      return self:run(root, {}, (hostGetfenv and hostGetfenv(rootClosure)) or env0, ...)
    end
    if hostSetfenv then
      hostSetfenv(rootClosure, env0)
    end
    compiled[rootClosure] = { proto = root, upvals = {} }
    return rootClosure
  end,
}):F()
