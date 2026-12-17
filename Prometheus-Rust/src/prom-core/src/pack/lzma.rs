// Raw LZMA1 encoder (no container header).
//
// The parameters are the ones the Lua decoder in `template.lua` implements:
//
//     lc = 3, lp = 0, pb = 2      (literal context bits / position bits)
//     12 states, 2..273 match lengths, 5-bit-free 6-bit pos slots,
//     reverse bit trees for the extra distance bits, end marker 0xFFFFFFFF.
//
// The stream is literally LZMA1 ("alone" payload without the 13 byte header),
// so `xz --format=raw --lzma1=lc=3,lp=0,pb=2 -d` decodes it as an independent
// check (see pack/tests.rs).
//
// The matcher is deliberately simple (greedy hash chain, no optimal parse and
// no rep matches): this is an obfuscator's packer, ratio matters less than
// decoding cost on the other side.

const LC: u32 = 3;
const _LP: u32 = 0;
const PB: u32 = 2;
const NUM_STATES: usize = 12;
const POS_STATES: usize = 1 << PB;
const LEN_TO_POS_STATES: usize = 4;
const MATCH_MIN_LEN: usize = 2;
const MATCH_MAX_LEN: usize = 273;
const TOP: u32 = 1 << 24;
const PROB_INIT: u16 = 1024;
const NUM_ALIGN_BITS: u32 = 4;
const START_POS_MODEL: u32 = 4;
const END_POS_MODEL: u32 = 14;
const NUM_FULL_DISTANCES: usize = 1 << (END_POS_MODEL / 2); // 128
const NUM_POS_SLOT_BITS: u32 = 6;

// model block offsets (flat array, all initialised to PROB_INIT)
const LIT: usize = 0; // 0x300 << (LC + LP) = 6144
const LIT_SIZE: usize = 0x300 << (LC + _LP);
const IS_MATCH: usize = LIT + LIT_SIZE; // NUM_STATES * POS_STATES
const IS_REP: usize = IS_MATCH + NUM_STATES * POS_STATES; // NUM_STATES
const IS_REP_G0: usize = IS_REP + NUM_STATES;
const IS_REP_G1: usize = IS_REP_G0 + NUM_STATES;
const IS_REP_G2: usize = IS_REP_G1 + NUM_STATES;
const IS_REP0_LONG: usize = IS_REP_G2 + NUM_STATES; // NUM_STATES * POS_STATES
const POS_SLOT: usize = IS_REP0_LONG + NUM_STATES * POS_STATES; // 4 * 64
const SPEC_POS: usize = POS_SLOT + LEN_TO_POS_STATES * 64; // 114
const ALIGN: usize = SPEC_POS + (NUM_FULL_DISTANCES - END_POS_MODEL as usize); // 16
const LEN: usize = ALIGN + (1usize << NUM_ALIGN_BITS);
const LEN_SIZE: usize = 2 + POS_STATES * 8 + POS_STATES * 8 + 256;
const REP_LEN: usize = LEN + LEN_SIZE;
pub const MODELS: usize = REP_LEN + LEN_SIZE;

pub struct Encoder {
    low: u64,
    range: u32,
    cache: u8,
    cache_size: u64,
    out: Vec<u8>,
}

impl Encoder {
    fn new() -> Encoder {
        Encoder {
            low: 0,
            range: 0xFFFF_FFFF,
            cache: 0,
            cache_size: 1,
            out: Vec::new(),
        }
    }

    fn shift_low(&mut self) {
        if (self.low as u32) < 0xFF00_0000 || (self.low >> 32) != 0 {
            let carry = (self.low >> 32) as u8;
            self.out.push(self.cache.wrapping_add(carry));
            let mut i = 1;
            while i < self.cache_size {
                self.out.push(0xFFu8.wrapping_add(carry));
                i += 1;
            }
            self.cache = ((self.low >> 24) & 0xFF) as u8;
            self.cache_size = 0;
        }
        self.cache_size += 1;
        self.low = (self.low & 0x00FF_FFFF) << 8;
    }

    fn bit(&mut self, probs: &mut [u16], i: usize, bit: u32) {
        let p = probs[i] as u32;
        let bound = (self.range >> 11) * p;
        if bit == 0 {
            self.range = bound;
            probs[i] = (p + ((2048 - p) >> 5)) as u16;
        } else {
            self.low += bound as u64;
            self.range -= bound;
            probs[i] = (p - (p >> 5)) as u16;
        }
        if self.range < TOP {
            self.range <<= 8;
            self.shift_low();
        }
    }

    fn direct(&mut self, value: u32, bits: u32) {
        let mut i = bits as i32 - 1;
        while i >= 0 {
            self.range >>= 1;
            if (value >> i) & 1 == 1 {
                self.low += self.range as u64;
            }
            if self.range < TOP {
                self.range <<= 8;
                self.shift_low();
            }
            i -= 1;
        }
    }

    fn tree(&mut self, probs: &mut [u16], base: usize, bits: u32, value: u32) {
        let mut m = 1usize;
        let mut i = bits as i32 - 1;
        while i >= 0 {
            let b = (value >> i) & 1;
            self.bit(probs, base + m, b);
            m = (m << 1) | b as usize;
            i -= 1;
        }
    }

    fn rtree(&mut self, probs: &mut [u16], base: usize, bits: u32, value: u32) {
        let mut m = 1usize;
        let mut i = 0;
        while i < bits {
            let b = (value >> i) & 1;
            self.bit(probs, base + m, b);
            m = (m << 1) | b as usize;
            i += 1;
        }
    }

    fn flush(&mut self) {
        let mut i = 0;
        while i < 5 {
            self.shift_low();
            i += 1;
        }
    }
}

fn len_to_pos_state(len: usize) -> usize {
    if len < 6 {
        len - MATCH_MIN_LEN
    } else {
        LEN_TO_POS_STATES - 1
    }
}

fn pos_slot(dist: u32) -> u32 {
    if dist < 4 {
        return dist;
    }
    let n = 31 - dist.leading_zeros();
    2 * n + ((dist >> (n - 1)) & 1)
}

fn encode_len(enc: &mut Encoder, probs: &mut [u16], base: usize, pos_state: usize, len: usize) {
    let v = len - MATCH_MIN_LEN;
    if v < 8 {
        enc.bit(probs, base, 0);
        enc.tree(probs, base + 2 + pos_state * 8, 3, v as u32);
    } else if v < 16 {
        enc.bit(probs, base, 1);
        enc.bit(probs, base + 1, 0);
        enc.tree(probs, base + 2 + POS_STATES * 8 + pos_state * 8, 3, (v - 8) as u32);
    } else {
        enc.bit(probs, base, 1);
        enc.bit(probs, base + 1, 1);
        enc.tree(probs, base + 2 + POS_STATES * 16, 8, (v - 16) as u32);
    }
}

fn encode_literal(
    enc: &mut Encoder,
    probs: &mut [u16],
    state: usize,
    prev: u8,
    value: u8,
    match_byte: u8,
) {
    let lit = (prev >> (8 - LC)) as usize; // lp = 0, so the low bits are 0
    let base = LIT + 0x300 * lit;
    if state >= 7 {
        // literal coded against the byte the previous match would have produced
        let mut symbol = value as u32 | 0x100;
        let mut mb = match_byte as u32;
        let mut offs: u32 = 0x100;
        loop {
            mb <<= 1;
            let idx = base + (offs + (mb & offs) + (symbol >> 8)) as usize;
            enc.bit(probs, idx, (symbol >> 7) & 1);
            symbol <<= 1;
            offs &= !(mb ^ symbol);
            if symbol >= 0x10000 {
                break;
            }
        }
    } else {
        let mut m = 1usize;
        let mut i = 7i32;
        while i >= 0 {
            let b = (value >> i) & 1;
            enc.bit(probs, base + m, b as u32);
            m = (m << 1) | b as usize;
            i -= 1;
        }
    }
}

fn state_literal(state: usize) -> usize {
    if state < 4 {
        0
    } else if state < 10 {
        state - 3
    } else {
        state - 6
    }
}

fn state_match(state: usize) -> usize {
    if state < 7 {
        7
    } else {
        10
    }
}

/// Compress `data` into a raw LZMA1 stream (end marker terminated).
pub fn compress(data: &[u8]) -> Vec<u8> {
    let mut probs = vec![PROB_INIT; MODELS];
    let mut enc = Encoder::new();
    let n = data.len();

    // hash chain matcher
    let hash_bits = 16;
    let mut head = vec![u32::MAX; 1 << hash_bits];
    let mut prev = vec![u32::MAX; n.max(1)];
    let hash = |d: &[u8], i: usize| -> usize {
        let a = *d.get(i).unwrap_or(&0) as usize;
        let b = *d.get(i + 1).unwrap_or(&0) as usize;
        let c = *d.get(i + 2).unwrap_or(&0) as usize;
        ((a << 10) ^ (b << 5) ^ c) & ((1 << hash_bits) - 1)
    };

    let mut state = 0usize;
    let mut rep0: usize = 0;
    let mut pos = 0usize;

    while pos < n {
        let pos_state = pos & (POS_STATES - 1);
        let mut best_len = 0usize;
        let mut best_dist = 0usize;

        if pos + MATCH_MIN_LEN <= n {
            let h = hash(data, pos);
            let mut cand = head[h];
            let mut depth = 0;
            let limit = pos.saturating_sub(1 << 20) as u32;
            while cand != u32::MAX && depth < 24 {
                let c = cand as usize;
                if c >= pos || cand < limit {
                    break;
                }
                let mut len = 0usize;
                while len < MATCH_MAX_LEN && pos + len < n && data[c + len] == data[pos + len] {
                    len += 1;
                }
                if len > best_len {
                    best_len = len;
                    best_dist = pos - c;
                    if len >= MATCH_MAX_LEN {
                        break;
                    }
                }
                cand = prev[c];
                depth += 1;
            }
        }

        let take_match = best_len >= 3 || (best_len == 2 && best_dist < 1024);

        if take_match {
            let len = best_len;
            enc.bit(&mut probs, IS_MATCH + state * POS_STATES + pos_state, 1);
            enc.bit(&mut probs, IS_REP + state, 0);
            state = state_match(state);
            encode_len(&mut enc, &mut probs, LEN, pos_state, len);

            let d = (best_dist - 1) as u32;
            let slot = pos_slot(d);
            enc.tree(
                &mut probs,
                POS_SLOT + len_to_pos_state(len) * 64,
                NUM_POS_SLOT_BITS,
                slot,
            );
            if slot >= START_POS_MODEL {
                let direct_bits = (slot >> 1) - 1;
                let base = (2 | (slot & 1)) << direct_bits;
                let rest = d - base;
                if slot < END_POS_MODEL {
                    enc.rtree(
                        &mut probs,
                        SPEC_POS + base as usize - slot as usize - 1,
                        direct_bits,
                        rest,
                    );
                } else {
                    enc.direct(rest >> NUM_ALIGN_BITS, direct_bits - NUM_ALIGN_BITS);
                    enc.rtree(&mut probs, ALIGN, NUM_ALIGN_BITS, rest & 0xF);
                }
            }
            rep0 = best_dist - 1;

            let stop = (pos + len).min(n);
            while pos < stop {
                if pos + 2 < n {
                    let h = hash(data, pos);
                    prev[pos] = head[h];
                    head[h] = pos as u32;
                }
                pos += 1;
            }
            continue;
        }

        // literal
        enc.bit(&mut probs, IS_MATCH + state * POS_STATES + pos_state, 0);
        let prev_byte = if pos > 0 { data[pos - 1] } else { 0 };
        let match_byte = if state >= 7 && pos > rep0 {
            data[pos - rep0 - 1]
        } else {
            0
        };
        encode_literal(&mut enc, &mut probs, state, prev_byte, data[pos], match_byte);
        state = state_literal(state);
        if pos + 2 < n {
            let h = hash(data, pos);
            prev[pos] = head[h];
            head[h] = pos as u32;
        }
        pos += 1;
    }

    // end marker: match with distance 0xFFFFFFFF
    let pos_state = pos & (POS_STATES - 1);
    enc.bit(&mut probs, IS_MATCH + state * POS_STATES + pos_state, 1);
    enc.bit(&mut probs, IS_REP + state, 0);
    encode_len(&mut enc, &mut probs, LEN, pos_state, MATCH_MIN_LEN);
    enc.tree(&mut probs, POS_SLOT, NUM_POS_SLOT_BITS, 63);
    enc.direct(0x03FF_FFFF, 26);
    enc.rtree(&mut probs, ALIGN, NUM_ALIGN_BITS, 0xF);
    enc.flush();
    enc.out
}
