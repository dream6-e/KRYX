-- prom-uvm VM body (PLAN S4.2 / S9.1 / S15 phases 1-2), in the Luraph
-- vm.lua outer idiom: `local R = ...` is the ONLY chunk local; every
-- library capture, helper and entry point is a field of one returned
-- table, invoked as `return ({...}):entry()`. Field names in the
-- rendered output are per-build two-letter identifiers substituted by
-- runtime.rs from the Layout bundle (F_-prefixed tokens, like the
-- numeric layout tokens); runtime.rs also minifies the rendered chunk
-- to a single line and shuffles the field order per build (captures
-- dispersed among methods, like vm.lua), so this file stays readable
-- multi-line source and
-- the phase1 Python mirror exercises the same text with its own
-- field-name substitution. loadstring chunk name for runtime errors
-- carries no message text (vm.lua format parity).
-- Interface: R is the container buffer; the entry call returns the
-- program closure.
--
-- Container v6 hardening (phase 3): per-proto instruction cipher is the
-- Luraph 15.2 report S2.5 bit32 29-bit xorshift (28-bit LCG-derived seed
-- key); jump-target permutation unchanged; constant pool uses one word
-- cipher family (chain-xor, rotate, odd-round byte-swap, modular add,
-- post-xor) with per-type iteration parameters (round count + rotation
-- schedule); strings additionally run on a scratch buffer; the four
-- seeds are layout tokens substituted per build.
--
-- Data operations (PLAN S9.6, measured 2026-12-24 on standalone Luau 0.735):
-- decoding reads the container buffer with direct inline buffer.read*
-- calls (no per-field Lua helper calls), segment bounds via buffer.len;
-- decoded numeric columns are presized with table.create. The pure
-- buffer-fetch variant decoded ~3.4x faster but executed ~43% slower,
-- so the fetch loop keeps SoA table columns with RK operands resolved
-- inline. Constant pool and register file stay Lua tables: they hold
-- untyped values a buffer cannot store.
--
-- Frames: locals live in cells (cells[idx] = {value}); closures capture
-- cell objects as upvalues. Each compiled closure carries its host
-- function's environment through the wrapper: at CLOSURE time the wrapper
-- is setfenv'd to the creating frame's env, and at call time the wrapper
-- reads its own env via `getfenv(clos)` (self-reference), so a later
-- stage-1 `setfenv(closure, env)` takes effect exactly as it would for
-- native code. Tail calls between compiled closures go through a
-- trampoline (frame fields swapped, outer loop continues), so tail
-- recursion does not grow the host stack.
local R = ...

return ({
  %%F_readu8%% = buffer.readu8,
  %%F_readu32%% = buffer.readu32,
  %%F_readi32%% = buffer.readi32,
  %%F_readf64%% = buffer.readf64,
  %%F_readstring%% = buffer.readstring,
  %%F_bufferLen%% = buffer.len,
  %%F_tableCreate%% = table.create,
  %%F_unpack%% = table.unpack or unpack,
  %%F_bxor%% = bit32.bxor,
  %%F_band%% = bit32.band,
  %%F_lshift%% = bit32.lshift,
  %%F_rshift%% = bit32.rshift,
  %%F_bor%% = bit32.bor,
  %%F_lrotate%% = bit32.lrotate,
  %%F_rrotate%% = bit32.rrotate,
  %%F_writeu32%% = buffer.writeu32,
  %%F_bufferFromString%% = buffer.fromstring,
  %%F_extractBits%% = bit32.extract,
  %%F_stringByte%% = string.byte,
  %%F_stringChar%% = string.char,
  %%F_tableConcat%% = table.concat,
  %%F_mathFloor%% = math.floor,
  %%F_mod32%% = 4294967296,
  %%F_env0%% = (getfenv and getfenv(0)) or _G,
  %%F_hostSetfenv%% = setfenv,
  %%F_hostGetfenv%% = getfenv,
  -- Compiled closure -> { proto = ..., upvals = ... }, for the tail-call
  -- trampoline. Weak keys: closures stay collectable with the program.
  %%F_compiled%% = setmetatable({}, { __mode = "k" }),

  -- Container v2 ciphers (mirror encoder.rs exactly): shared LCG step and
  -- per-index seed mixing. Every intermediate fits f64 exactly
  -- (state < 2^32, small multiplier), so results match Rust bit-for-bit.
  %%F_lcgNext%% = function(self, s)
    return (s * 1664525 + 1013904223) % self.%%F_mod32%%
  end,
  %%F_mixSeed%% = function(self, seed, idx)
    return self.%%F_bxor%%(seed, (idx * 2654435761) % self.%%F_mod32%%)
  end,
  -- 28-bit LCG (Luraph 15.2 report §2.5): 772109*x + 99839573 (mod 2^28).
  %%F_lcg28%% = function(self, x)
    return (772109 * x + 99839573) % 268435456
  end,
  -- 29-bit xorshift step (report §2.5): shifts 13/13/14, mask 2^29-1.
  %%F_xsStep%% = function(self, l)
    l = self.%%F_band%%(self.%%F_bxor%%(l, self.%%F_lshift%%(l, 13)), 536870911)
    l = self.%%F_bxor%%(l, self.%%F_rshift%%(l, 13))
    l = self.%%F_band%%(self.%%F_bxor%%(l, self.%%F_lshift%%(l, 14)), 536870911)
    return l
  end,
  %%F_bswap32%% = function(self, x)
    return self.%%F_bor%%(
      self.%%F_lshift%%(self.%%F_band%%(x, 255), 24),
      self.%%F_bor%%(self.%%F_lshift%%(self.%%F_band%%(x, 65280), 8), self.%%F_bor%%(self.%%F_rshift%%(self.%%F_band%%(x, 16711680), 8), self.%%F_rshift%%(x, 24)))
    )
  end,
  -- v4 constant-pool string cipher, decrypt direction (mirror of
  -- encoder.rs str_decrypt): six rounds over LE words in a scratch
  -- buffer, inverted in reverse round/word order. `raw` is the padded
  -- ciphertext; returns the original-length plaintext string.
  -- Unified const-cipher round keys (mirror of encoder.rs
  -- word_round_keys): (chain, post-xor, additive) per round from the LCG.
  %%F_wordRoundKeys%% = function(self, seed, rounds)
    local rk1, rk2, adk = self.%%F_tableCreate%%(rounds), self.%%F_tableCreate%%(rounds), self.%%F_tableCreate%%(rounds)
    local s = seed
    for r = 1, rounds do
      s = self:%%F_lcgNext%%(s)
      rk1[r] = self.%%F_bxor%%(s, self.%%F_lrotate%%(s, 11))
      s = self:%%F_lcgNext%%(s)
      rk2[r] = self.%%F_bxor%%(s, self.%%F_rrotate%%(s, 7))
      s = self:%%F_lcgNext%%(s)
      adk[r] = s
    end
    return rk1, rk2, adk
  end,
  %%F_decryptStr%% = function(self, raw, origLen, seed)
    local buf = self.%%F_bufferFromString%%(raw)
    local nw = #raw / 4
    local rk1, rk2, adk = self:%%F_wordRoundKeys%%(seed, 6)
    for r = 6, 1, -1 do
      for i = nw, 1, -1 do
        local chain = rk1[r]
        if i > 1 then
          chain = self.%%F_readu32%%(buf, (i - 2) * 4)
        end
        local x = self.%%F_bxor%%(self.%%F_readu32%%(buf, (i - 1) * 4), rk2[r])
        x = (x - adk[r]) % self.%%F_mod32%%
        if r % 2 == 0 then
          x = self:%%F_bswap32%%(x)
        end
        local rot = ((r - 1) * 7 + (i - 1) * 5 + 3) % 31 + 1
        x = self.%%F_rrotate%%(x, rot)
        x = self.%%F_bxor%%(x, chain)
        self.%%F_writeu32%%(buf, (i - 1) * 4, x)
      end
    end
    return self.%%F_readstring%%(buf, 0, origLen)
  end,
  -- v5 byte cipher (bool/nil), decrypt direction (mirror of encoder.rs
  -- byte_decrypt): 10 rounds of keystream-xor / bit-rotate / xor-fold.
  -- Unified const word cipher, decrypt direction (mirror of encoder.rs
  -- decipher_words): same rounds as decryptStr with per-type iteration
  -- parameters (rounds, rotation coeffs ra/rb/rc). Mutates `words` in place.
  %%F_decryptWords%% = function(self, words, seed, rounds, ra, rb, rc)
    local rk1, rk2, adk = self:%%F_wordRoundKeys%%(seed, rounds)
    local n = #words
    for r = rounds, 1, -1 do
      local r0 = r - 1
      for i = n, 1, -1 do
        local chain = rk1[r]
        if i > 1 then
          chain = words[i - 1]
        end
        local x = self.%%F_bxor%%(words[i], rk2[r])
        x = (x - adk[r]) % self.%%F_mod32%%
        if r0 % 2 == 1 then
          x = self:%%F_bswap32%%(x)
        end
        local rot = ((r0 * ra + (i - 1) * rb + rc) % 31) + 1
        x = self.%%F_rrotate%%(x, rot)
        words[i] = self.%%F_bxor%%(x, chain)
      end
    end
  end,

  %%F_pack%% = function(self, ...)
    return { n = select("#", ...), ... }
  end,
  %%F_decode%% = function(self, cur, depth)
  if depth > 256 then
    error("", 0)
  end
  local myIdx = cur.idx
  cur.idx = myIdx + 1
  local childCount = self.%%F_readu32%%(R, cur.p) - %%OFF_CHILD%%
  cur.p += 4
  local constCount = self.%%F_readu32%%(R, cur.p) - %%OFF_CONST%%
  cur.p += 4
  local instrCount = self.%%F_readu32%%(R, cur.p) - %%OFF_INSTR%%
  cur.p += 4
  if
    childCount < 0
    or constCount < 0
    or instrCount < 0
    or constCount > cur.len
    or instrCount > cur.len
  then
    error("", 0)
  end
  local maxRegs = self.%%F_readu32%%(R, cur.p)
  cur.p += 4
  if maxRegs > 16777216 then
    error("", 0)
  end
  local params = self.%%F_readu8%%(R, cur.p)
  cur.p += 1
  local vararg = self.%%F_readu8%%(R, cur.p) ~= 0
  cur.p += 3 -- vararg u8 + reserved u16

  local consts = self.%%F_tableCreate%%(constCount)
  for i = 1, constCount do
    local tag = self.%%F_readu8%%(R, cur.p)
    cur.p += 1
    if tag == 0 then
      local words = { self.%%F_readu32%%(R, cur.p) }
      cur.p += 4
      self:%%F_decryptWords%%(words, self:%%F_mixSeed%%(%%NUM_SEED%%, (i - 1) * 16 + 4), 6, 13, 0, 11)
      if words[1] ~= 78 then
        error("", 0)
      end
      consts[i] = nil
    elseif tag == 1 then
      local words = { self.%%F_readu32%%(R, cur.p) }
      cur.p += 4
      self:%%F_decryptWords%%(words, self:%%F_mixSeed%%(%%NUM_SEED%%, (i - 1) * 16 + 3), 5, 13, 0, 3)
      consts[i] = words[1] ~= 0
    elseif tag == 2 then
      local words = { self.%%F_readu32%%(R, cur.p), self.%%F_readu32%%(R, cur.p + 4) }
      cur.p += 8
      self:%%F_decryptWords%%(words, self:%%F_mixSeed%%(%%NUM_SEED%%, (i - 1) * 16 + 1), 8, 11, 7, 5)
      local lo, hi = words[1], words[2]
      if hi >= 2147483648 then
        -- Sign-extend through hi_signed * 2^32 (exact for |v| < 2^53).
        consts[i] = lo + (hi - 4294967296) * 4294967296
      else
        consts[i] = lo + hi * 4294967296
      end
    elseif tag == 3 then
      local words = { self.%%F_readu32%%(R, cur.p), self.%%F_readu32%%(R, cur.p + 4) }
      cur.p += 8
      self:%%F_decryptWords%%(words, self:%%F_mixSeed%%(%%NUM_SEED%%, (i - 1) * 16 + 2), 9, 5, 13, 9)
      local fb = self.%%F_bufferFromString%%("\0\0\0\0\0\0\0\0")
      self.%%F_writeu32%%(fb, 0, words[1])
      self.%%F_writeu32%%(fb, 4, words[2])
      consts[i] = self.%%F_readf64%%(fb, 0)
    elseif tag == 4 then
      local len = self.%%F_readu32%%(R, cur.p)
      cur.p += 4
      local storedLen = len
      if len % 4 ~= 0 then
        storedLen = len + (4 - len % 4)
      end
      local raw = self.%%F_readstring%%(R, cur.p, storedLen)
      cur.p += storedLen
      if len == 0 then
        consts[i] = ""
      else
        consts[i] = self:%%F_decryptStr%%(raw, len, self:%%F_mixSeed%%(%%STR_SEED%%, i - 1))
      end
    else
      error("", 0)
    end
  end

  local instrBytes = instrCount * 16
  if cur.p + instrBytes > cur.len then
    error("", 0)
  end
  local opCol = self.%%F_tableCreate%%(instrCount)
  local aCol = self.%%F_tableCreate%%(instrCount)
  local bCol = self.%%F_tableCreate%%(instrCount)
  local cCol = self.%%F_tableCreate%%(instrCount)
  -- v3 instruction cipher (report §2.5 29-bit xorshift; mirror of
  -- encoder.rs): kf from the 28-bit LCG state; instr 1's op word
  -- recovers the xorshift seed L = plain op, then one step per
  -- instruction XORs 7-bit chunks into the low bits (a@0, b@7, op@14, c@21).
  local m0 = self:%%F_lcg28%%(self.%%F_band%%(self:%%F_mixSeed%%(%%MASK_SEED%%, myIdx), 268435455))
  local kf = self.%%F_band%%(self.%%F_bxor%%(m0, self.%%F_band%%(self.%%F_rshift%%(m0, 29), 7)), 536870911)
  local xsL = 0
  for i = 1, instrCount do
    local w0 = self.%%F_readu32%%(R, cur.p)
    local w1 = self.%%F_readu32%%(R, cur.p + 4)
    local w2 = self.%%F_readu32%%(R, cur.p + 8)
    local w3 = self.%%F_readu32%%(R, cur.p + 12)
    cur.p += 16
    local p0, p1, p2, p3
    if i == 1 then
      p0 = self.%%F_bxor%%(w0, kf)
      xsL = self:%%F_xsStep%%(p0)
      p1 = self.%%F_bxor%%(w1, self.%%F_band%%(self.%%F_rshift%%(xsL, 0), 127))
      p2 = self.%%F_bxor%%(w2, self.%%F_band%%(self.%%F_rshift%%(xsL, 7), 127))
      p3 = self.%%F_bxor%%(w3, self.%%F_band%%(self.%%F_rshift%%(xsL, 21), 127))
    else
      xsL = self:%%F_xsStep%%(xsL)
      p0 = self.%%F_bxor%%(w0, self.%%F_band%%(self.%%F_rshift%%(xsL, 14), 127))
      p1 = self.%%F_bxor%%(w1, self.%%F_band%%(self.%%F_rshift%%(xsL, 0), 127))
      p2 = self.%%F_bxor%%(w2, self.%%F_band%%(self.%%F_rshift%%(xsL, 7), 127))
      p3 = self.%%F_bxor%%(w3, self.%%F_band%%(self.%%F_rshift%%(xsL, 21), 127))
    end
    opCol[i] = p0
    aCol[i] = p1 >= 2147483648 and p1 - self.%%F_mod32%% or p1
    bCol[i] = p2 >= 2147483648 and p2 - self.%%F_mod32%% or p2
    cCol[i] = p3 >= 2147483648 and p3 - self.%%F_mod32%% or p3
  end

  -- Invert this proto's jump-target permutation (encoder.rs jump_perm).
  if instrCount > 0 then
    local perm = self.%%F_tableCreate%%(instrCount)
    for i = 1, instrCount do
      perm[i] = i - 1
    end
    local js = self:%%F_mixSeed%%(%%JUMP_SEED%%, myIdx)
    for i = instrCount, 2, -1 do
      js = self:%%F_lcgNext%%(js)
      local j = self.%%F_mathFloor%%(js * i / self.%%F_mod32%%)
      perm[i], perm[j + 1] = perm[j + 1], perm[i]
    end
    local inv = self.%%F_tableCreate%%(instrCount)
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
          error("", 0)
        end
        aCol[i] = inv[t + 1]
      end
    end
  end

  local children = self.%%F_tableCreate%%(childCount)
  for i = 1, childCount do
    children[i] = self:%%F_decode%%(cur, depth + 1)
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



  %%F_run%% = function(self, startProto, startUpvals, fenv, ...)
  local proto = startProto
  local upvals = startUpvals
  local argPack = self:%%F_pack%%(...)
  while true do
    local meta = proto[%%COL_META%%]
    local maxRegs = meta[1]
    local params = meta[2]
    local varargFlag = meta[3]
    local instrCount = meta[4]
    local regs = self.%%F_tableCreate%%(maxRegs)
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
        error("", 0)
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
        local res = self:%%F_pack%%(f(self.%%F_unpack%%(regs, a + 2, a + 1 + nargs)))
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
        return self.%%F_unpack%%(regs, a + 1, a + nret)
      elseif op == %%WIRE_TAILCALL%% then
        local f = regs[a + 1]
        local nargs = b
        if nargs < 0 then
          nargs = top0 - (a + 1)
        end
        local info = self.%%F_compiled%%[f]
        if info then
          local np = { n = nargs }
          for i = 1, nargs do
            np[i] = regs[a + 1 + i]
          end
          tailReq = {
            proto = info.proto,
            upvals = info.upvals,
            fenv = (self.%%F_hostGetfenv%% and self.%%F_hostGetfenv%%(f)) or self.%%F_env0%%,
            pack = np,
          }
          stop = true
        else
          return f(self.%%F_unpack%%(regs, a + 2, a + 1 + nargs))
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
          regs[a + 1] = self.%%F_tableCreate%%(b)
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
        local ups = self.%%F_tableCreate%%(c)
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
          return self:%%F_run%%(child, ups, (self.%%F_hostGetfenv%% and self.%%F_hostGetfenv%%(clos)) or self.%%F_env0%%, ...)
        end
        if self.%%F_hostSetfenv%% then
          self.%%F_hostSetfenv%%(clos, fenv)
        end
        self.%%F_compiled%%[clos] = { proto = child, upvals = ups }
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
        error("", 0)
      else
        error("", 0)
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
  %%F_entry%% = function(self)
  if type(R) ~= "buffer" then
    error("", 0)
  end
    local containerLen = self.%%F_bufferLen%%(R)
    if containerLen < 8 or self.%%F_readu32%%(R, 0) ~= %%MAGIC%% then
      error("", 0)
    end
    local version = self.%%F_readu8%%(R, 4)
    if version ~= %%VERSION%% then
      error("", 0)
    end
    -- flags u8 + reserved u16 skipped; root proto starts at offset 8.
    local root = self:%%F_decode%%({ p = 8, len = containerLen, idx = 0 }, 0)
    local rootClosure
    rootClosure = function(...)
      return self:%%F_run%%(root, {}, (self.%%F_hostGetfenv%% and self.%%F_hostGetfenv%%(rootClosure)) or self.%%F_env0%%, ...)
    end
    if self.%%F_hostSetfenv%% then
      self.%%F_hostSetfenv%%(rootClosure, self.%%F_env0%%)
    end
    self.%%F_compiled%%[rootClosure] = { proto = root, upvals = {} }
    return rootClosure
  end,
}):%%F_entry%%()
