//! Container writer + independent reader (PLAN §6.5, §6.4).
//!
//! Wire format v6 (all integers little-endian; `buffer.read*` native order):
//!
//! ```text
//! header:  magic u32 = 0x4D565550 ("PUVM") | version u8 = 6 | flags u8 = 0 | reserved u16 = 0
//! proto (recursive, root first; protos numbered in preorder, root = 0):
//!   stored_child_count u32   (= child_count + Layout.off_child)
//!   stored_const_count u32   (= const_count + Layout.off_const)
//!   stored_instr_count u32   (= instr_count + Layout.off_instr)
//!   max_regs           u32
//!   params             u8
//!   is_vararg          u8 (0/1)
//!   reserved           u16 = 0
//!   constants[const_count]:
//!       tag 0 = nil,   followed by 1 encrypted word (decrypts to 0x4E)
//!       tag 1 = bool,  followed by 1 encrypted word (decrypts to 0/1)
//!       tag 2 = int,   followed by 2 encrypted words (lo, hi LE bit pattern)
//!       tag 3 = float, followed by 2 encrypted words (lo, hi LE bit pattern)
//!       tag 4 = string, followed by u32 original byte length + encrypted padded bytes
//!   instructions[instr_count]: 4 masked u32 LE words per instruction
//!       (wire_opcode, a, b, c as bit patterns; jump `a` permuted first)
//!   children[child_count]: nested proto records, same layout
//! ```
//!
//! Hardening transforms (phase 3, PLAN §7.1/§7.3), keyed from the per-build
//! `Layout` seeds and mirrored exactly by the Lua reader:
//!
//! - Shared LCG step: `next(s) = s*1664525 + 1013904223 (mod 2^32)`. Every
//!   intermediate fits f64 exactly (`s < 2^32` => product `< 2^53`).
//! - Per-index seed mixing: `mix(seed, i) = seed XOR (i*2654435761 mod 2^32)`.
//! - Instruction cipher (v3, ported from the Luraph 15.2 report §2.5):
//!   a 29-bit xorshift stream (shifts 13/13/14, mask `2^29-1`). Per proto:
//!   `m = lcg28(mix(mask_seed, proto_idx) mod 2^28)` (28-bit LCG
//!   `772109*x + 99839573 (mod 2^28)`), `kf = (m XOR ((m>>29)&7)) & mask29`.
//!   Instruction 0's op word is stored `plain XOR kf`, so the decoder
//!   recovers the xorshift seed `L = plain op`; then one xorshift step per
//!   instruction XORs 7-bit chunks into the low bits of each word
//!   (a@0, b@7, op@14, c@21 -- the report's o/n/E/e chunk layout).
//!   Only low 7 bits are masked, exactly like the report; high bits of
//!   each word are stored plain (jump `a` still permuted first).
//!   Adaptation: the report decrypts blocks lazily at runtime (SMC);
//!   here the whole proto is one stream decrypted at load.
//! - Jump permutation: per proto a Fisher-Yates shuffle of `0..n` driven by
//!   `next` from `mix(jump_seed, proto_idx)` (draw `(state*(i+1)) >> 32` for
//!   descending `i`); jump ops store `perm[target]`. Readers invert at load.
//! - Unified const word cipher (v7): one round function for every const
//!   type -- chain-XOR -> rotate -> odd-round byte-swap -> modular add ->
//!   post-XOR -> rotated-chain-key XOR -- with per-type round counts
//!   (string 8, int 10, float 12, bool 6, nil 8) and rotation schedules
//!   `(ra*r + rb*i + rc) % 31 + 1`. Payloads: int/float = the (lo,hi)
//!   word pair; bool = a single word holding 0/1; nil = a single word
//!   holding the fixed marker 0x4E, validated on decode (tripwire);
//!   string = zero-padded LE words (length field stores the original).
//!   Per-round keys (chain/add/post) come from a full-width xorshift32
//!   stream. Seeds are stream-bound (not per-index): `seed_base` mixes
//!   both build seeds with the proto index, `stream_next` advances once
//!   per constant folding a type domain tag -- the reader replays the
//!   same advance order (its H[40] state), so decode order is keyed.
//!   Decryption inverts the rounds in reverse order, in place on a
//!   `buffer` via readu32/writeu32 in the Lua reader.
//!
//! `decode` is the pure-Rust container parser required by §6.5 ("the format
//! must be readable without running our own VM body"): it reconstructs the
//! IR proto and is what round-trip tests assert against. The Lua reader in
//! `runtime.rs` implements the same spec independently.

use crate::compiler::{Const, Proto};
use crate::layout::Layout;
use crate::opcode::Instr;

pub const MAGIC: u32 = 0x4D56_5550; // "PUVM" little-endian
pub const VERSION: u8 = 7;
const MAX_DEPTH: usize = 256;

const TAG_NIL: u8 = 0;
const TAG_BOOL: u8 = 1;
const TAG_INT: u8 = 2;
const TAG_FLOAT: u8 = 3;
const TAG_STR: u8 = 4;

/// Shared LCG step (encoder <-> Lua reader agree bit-for-bit; every
/// intermediate fits f64 exactly: `s < 2^32` => `s*1664525 < 2^53`).
fn lcg(s: u32) -> u32 {
    s.wrapping_mul(1664525).wrapping_add(1013904223)
}

/// Per-proto (mask/jump) or per-constant (strings) seed mixing.
/// 28-bit LCG (report §2.5): `772109*x + 99839573 (mod 2^28)`.
fn lcg28(x: u32) -> u32 {
    ((772109u64 * x as u64 + 99839573) % 268435456) as u32
}

/// Xorshift seed key from a 28-bit LCG state (report §2.5 formula):
/// `band(bxor(m, band(rshift(m, 29), 7)), 536870911)`.
fn xs_seed_key(m: u32) -> u32 {
    (m ^ ((m >> 29) & 7)) & 0x1FFF_FFFF
}

/// 29-bit xorshift step (report §2.5): shifts 13/13/14, mask 2^29-1.
/// (Middle step carries no band in the report; state < 2^29 keeps it
/// equivalent.)
fn xs29(l: u32) -> u32 {
    let l = (l ^ l.wrapping_shl(13)) & 0x1FFF_FFFF;
    let l = (l ^ (l >> 13)) & 0x1FFF_FFFF;
    (l ^ l.wrapping_shl(14)) & 0x1FFF_FFFF
}

/// 7-bit chunk of the xorshift state at `shift` (report: band(rshift(L, s), 127)).
fn xs_chunk(l: u32, shift: u32) -> u32 {
    (l >> shift) & 127
}

fn mix_seed(seed: u32, idx: u32) -> u32 {
    seed ^ idx.wrapping_mul(2654435761)
}

/// Fisher-Yates permutation of `0..n` (`perm[real] = stored`) driven by the
/// shared LCG. The Lua reader rebuilds the identical permutation.
fn jump_perm(n: usize, seed: u32) -> Vec<u32> {
    let mut p: Vec<u32> = (0..n as u32).collect();
    let mut s = seed;
    for i in (1..n).rev() {
        s = lcg(s);
        let j = ((s as u64 * (i as u64 + 1)) >> 32) as usize;
        p.swap(i, j);
    }
    p
}

/// String-constant XOR keystream (symmetric). `seed` is already mixed with
/// the constant's pool index by the caller.
/// Iteration parameters for the unified constant-pool word cipher
/// (v7): one round function for every const type -- chain-xor, rotate,
/// odd-round byte-swap, modular add, post-xor, rotated-chain-key xor --
/// with per-type round counts and rotation schedules
/// `(ra*r + rb*i + rc) % 31 + 1`. Per-constant seeds come from the
/// runtime-bound stream (`seed_base`/`stream_next` below), not from
/// per-index mixing: decoding must replay the same advance order.
#[derive(Clone, Copy)]
struct WordCfg {
    rounds: usize,
    ra: usize,
    rb: usize,
    rc: usize,
}

const CFG_STR: WordCfg = WordCfg { rounds: 8, ra: 7, rb: 5, rc: 3 };
const CFG_INT: WordCfg = WordCfg { rounds: 10, ra: 11, rb: 7, rc: 5 };
const CFG_FLOAT: WordCfg = WordCfg { rounds: 12, ra: 5, rb: 13, rc: 9 };
const CFG_BOOL: WordCfg = WordCfg { rounds: 6, ra: 13, rb: 0, rc: 3 };
const CFG_NIL: WordCfg = WordCfg { rounds: 8, ra: 13, rb: 0, rc: 11 };

/// Stream domain tags (v7): folded into the per-constant seed advance
/// so each type's key stream diverges even at equal pool positions.
pub(crate) const STAG_NIL: u32 = 0x9E37;
pub(crate) const STAG_BOOL: u32 = 0x51AB;
pub(crate) const STAG_INT: u32 = 0xC3D2;
pub(crate) const STAG_FLOAT: u32 = 0x77E1;
pub(crate) const STAG_STR: u32 = 0x2B59;

/// Full-width 32-bit xorshift step (13/17/5): pure bit32 shifts/xors,
/// period 2^32-1 over nonzero states (seeds are forced nonzero).
fn xs32(mut s: u32) -> u32 {
    s ^= s << 13;
    s ^= s >> 17;
    s ^= s << 5;
    s
}

/// Per-round keys (chain, post-xor, additive) drawn from the xorshift32
/// stream with rotate mixing; identical schedule for every const type.
fn word_round_keys(seed: u32, rounds: usize) -> Vec<[u32; 3]> {
    let mut s = seed;
    let mut keys = Vec::with_capacity(rounds);
    for _ in 0..rounds {
        s = xs32(s);
        let rk1 = s ^ s.rotate_left(11);
        s = xs32(s);
        let rk2 = s ^ s.rotate_right(7);
        s = xs32(s);
        keys.push([rk1, rk2, s]);
    }
    keys
}

/// Per-word rotated chain-key schedule (v7 extra mixing step).
fn word_krot(r: usize, i: usize) -> u32 {
    (((i * 13 + r * 7) % 31) + 1) as u32
}

fn word_rot(cfg: &WordCfg, r: usize, i: usize) -> u32 {
    ((cfg.ra * r + cfg.rb * i + cfg.rc) % 31 + 1) as u32
}

/// Encrypt words with the unified cipher (see `WordCfg`).
fn cipher_words(words: &mut [u32], seed: u32, cfg: &WordCfg) {
    let keys = word_round_keys(seed, cfg.rounds);
    for r in 0..cfg.rounds {
        let mut chain = keys[r][0];
        for (i, w) in words.iter_mut().enumerate() {
            let mut x = *w ^ chain;
            x = x.rotate_left(word_rot(cfg, r, i));
            if r % 2 == 1 {
                x = x.swap_bytes();
            }
            x = x.wrapping_add(keys[r][2]);
            x ^= keys[r][1];
            x ^= keys[r][0].rotate_left(word_krot(r, i));
            *w = x;
            chain = x;
        }
    }
}

/// Decrypt words (inverse rounds in reverse order).
fn decipher_words(words: &mut [u32], seed: u32, cfg: &WordCfg) {
    let keys = word_round_keys(seed, cfg.rounds);
    for r in (0..cfg.rounds).rev() {
        for i in (0..words.len()).rev() {
            let chain = if i == 0 { keys[r][0] } else { words[i - 1] };
            let mut x = words[i] ^ keys[r][0].rotate_left(word_krot(r, i));
            x ^= keys[r][1];
            x = x.wrapping_sub(keys[r][2]);
            if r % 2 == 1 {
                x = x.swap_bytes();
            }
            x = x.rotate_right(word_rot(cfg, r, i));
            x ^= chain;
            words[i] = x;
        }
    }
}

/// String encryption = unified cipher over zero-padded LE words.
fn str_encrypt(bytes: &[u8], seed: u32) -> Vec<u8> {
    let mut words: Vec<u32> = bytes
        .chunks(4)
        .map(|c| {
            let mut b = [0u8; 4];
            b[..c.len()].copy_from_slice(c);
            u32::from_le_bytes(b)
        })
        .collect();
    cipher_words(&mut words, seed, &CFG_STR);
    let mut out = Vec::with_capacity(words.len() * 4);
    for w in words {
        out.extend_from_slice(&w.to_le_bytes());
    }
    out
}

fn str_decrypt(bytes: &[u8], seed: u32, orig_len: usize) -> Vec<u8> {
    debug_assert_eq!(bytes.len(), orig_len.div_ceil(4) * 4);
    let mut words: Vec<u32> = bytes
        .chunks_exact(4)
        .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect();
    decipher_words(&mut words, seed, &CFG_STR);
    let mut out = Vec::with_capacity(words.len() * 4);
    for w in words {
        out.extend_from_slice(&w.to_le_bytes());
    }
    out.truncate(orig_len);
    out
}

/// Base stream seed for one proto's constant pool (v7): binds both
/// build seeds to the proto index; `stream_next` advances it once per
/// constant (folding the type domain tag), so the decode order itself
/// is part of the key schedule (mirrors the reader's H[40] state).
fn seed_base(layout: &Layout, proto_idx: u32) -> u32 {
    let t = layout.num_seed
        ^ layout.str_seed.rotate_left(9)
        ^ proto_idx.wrapping_mul(2654435761);
    xs32(xs32(t) ^ 2773483373) | 1
}

fn stream_next(s: u32, domain_tag: u32) -> u32 {
    xs32(xs32(s ^ domain_tag))
}

/// Serialize `root` into a container byte string under `layout`.

pub fn encode(root: &Proto, layout: &Layout) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&MAGIC.to_le_bytes());
    out.push(VERSION);
    out.push(0); // flags
    out.extend_from_slice(&0u16.to_le_bytes());
    let mut idx = 0u32;
    write_proto(root, layout, &mut out, &mut idx);
    out
}

fn write_proto(p: &Proto, layout: &Layout, out: &mut Vec<u8>, idx: &mut u32) {
    let my = *idx;
    *idx += 1;
    let stored = |count: usize, off: u32| (count as u32).checked_add(off).expect("count overflow");
    out.extend_from_slice(&stored(p.children.len(), layout.off_child).to_le_bytes());
    out.extend_from_slice(&stored(p.consts.len(), layout.off_const).to_le_bytes());
    out.extend_from_slice(&stored(p.code.len(), layout.off_instr).to_le_bytes());
    out.extend_from_slice(&p.max_regs.to_le_bytes());
    out.push(p.params as u8);
    out.push(p.is_vararg as u8);
    out.extend_from_slice(&0u16.to_le_bytes());

    let mut stream = seed_base(layout, my);
    for c in p.consts.iter() {
        match c {
            Const::Nil => {
                out.push(TAG_NIL);
                let mut words = [0x4Eu32];
                stream = stream_next(stream, STAG_NIL);
                cipher_words(&mut words, stream, &CFG_NIL);
                out.extend_from_slice(&words[0].to_le_bytes());
            }
            Const::Bool(b) => {
                out.push(TAG_BOOL);
                let mut words = [*b as u32];
                stream = stream_next(stream, STAG_BOOL);
                cipher_words(&mut words, stream, &CFG_BOOL);
                out.extend_from_slice(&words[0].to_le_bytes());
            }
            Const::Int(i) => {
                out.push(TAG_INT);
                let bits = *i as u64;
                let mut words = [bits as u32, (bits >> 32) as u32];
                stream = stream_next(stream, STAG_INT);
                cipher_words(&mut words, stream, &CFG_INT);
                out.extend_from_slice(&words[0].to_le_bytes());
                out.extend_from_slice(&words[1].to_le_bytes());
            }
            Const::Float(f) => {
                out.push(TAG_FLOAT);
                let bits = f.to_bits();
                let mut words = [bits as u32, (bits >> 32) as u32];
                stream = stream_next(stream, STAG_FLOAT);
                cipher_words(&mut words, stream, &CFG_FLOAT);
                out.extend_from_slice(&words[0].to_le_bytes());
                out.extend_from_slice(&words[1].to_le_bytes());
            }
            Const::Str(bytes) => {
                out.push(TAG_STR);
                out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
                stream = stream_next(stream, STAG_STR);
                out.extend_from_slice(&str_encrypt(bytes, stream));
            }
        }
    }

    let perm = jump_perm(p.code.len(), mix_seed(layout.jump_seed, my));
    // 29-bit xorshift instruction cipher (report §2.5; see module doc).
    let m = lcg28(mix_seed(layout.mask_seed, my) & 0x0FFF_FFFF);
    let kf = xs_seed_key(m);
    let mut l_state: u32 = 0;
    for (i, ins) in p.code.iter().enumerate() {
        let a_plain: u32 = if ins.op.is_jump() {
            let t = ins.a;
            assert!(
                t >= 0 && (t as usize) < perm.len(),
                "prom-uvm encoder: jump target {t} out of range"
            );
            perm[t as usize]
        } else {
            ins.a as u32
        };
        let mut stored = [layout.wire_id(ins.op), a_plain, ins.b as u32, ins.c as u32];
        debug_assert!(stored[0] < (1 << 29), "wire id must fit xorshift seed");
        if i == 0 {
            l_state = stored[0];
            stored[0] ^= kf;
            l_state = xs29(l_state);
            stored[1] ^= xs_chunk(l_state, 0);
            stored[2] ^= xs_chunk(l_state, 7);
            stored[3] ^= xs_chunk(l_state, 21);
        } else {
            l_state = xs29(l_state);
            stored[0] ^= xs_chunk(l_state, 14);
            stored[1] ^= xs_chunk(l_state, 0);
            stored[2] ^= xs_chunk(l_state, 7);
            stored[3] ^= xs_chunk(l_state, 21);
        }
        for w in stored {
            out.extend_from_slice(&w.to_le_bytes());
        }
    }

    for child in &p.children {
        write_proto(child, layout, out, idx);
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let end = self
            .pos
            .checked_add(n)
            .ok_or_else(|| "prom-uvm container: offset overflow".to_string())?;
        let bytes: &'a [u8] = self.bytes;
        let slice = bytes
            .get(self.pos..end)
            .ok_or_else(|| "prom-uvm container: truncated".to_string())?;
        self.pos = end;
        Ok(slice)
    }

    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }

    fn u16(&mut self) -> Result<u16, String> {
        let b = self.take(2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }

    fn u32(&mut self) -> Result<u32, String> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

}

/// Decode a container (inverse of `encode`; used by `--dump-decode` and
/// tests — the shipped runtime path never decodes in Rust).
pub fn decode(bytes: &[u8], layout: &Layout) -> Result<Proto, String> {
    let mut r = Reader { bytes, pos: 0 };
    let magic = r.u32()?;
    if magic != MAGIC {
        return Err("prom-uvm container: bad magic".into());
    }
    let version = r.u8()?;
    if version != VERSION {
        return Err(format!(
            "prom-uvm container: unsupported version {version}"
        ));
    }
    let _flags = r.u8()?;
    let _reserved = r.u16()?;
    let mut idx = 0u32;
    let root = read_proto(&mut r, layout, 0, &mut idx)?;
    if r.pos != bytes.len() {
        return Err("prom-uvm container: trailing bytes".into());
    }
    Ok(root)
}

fn unoffset(stored: u32, off: u32, what: &str) -> Result<u32, String> {
    stored
        .checked_sub(off)
        .ok_or_else(|| format!("prom-uvm container: bad {what} count"))
}

fn read_proto(
    r: &mut Reader,
    layout: &Layout,
    depth: usize,
    idx: &mut u32,
) -> Result<Proto, String> {
    if depth > MAX_DEPTH {
        return Err("prom-uvm container: proto nesting too deep".into());
    }
    let my = *idx;
    *idx += 1;
    let child_count = unoffset(r.u32()?, layout.off_child, "child")? as usize;
    let const_count = unoffset(r.u32()?, layout.off_const, "const")? as usize;
    let instr_count = unoffset(r.u32()?, layout.off_instr, "instr")? as usize;
    let max_regs = r.u32()?;
    let params = r.u8()? as u32;
    let is_vararg = r.u8()? != 0;
    let _reserved = r.u16()?;

    let mut consts = Vec::with_capacity(const_count.min(1 << 20));
    let mut stream = seed_base(layout, my);
    for _ in 0..const_count {
        let tag = r.u8()?;
        let c = match tag {
            TAG_NIL => {
                let mut words = [r.u32()?];
                stream = stream_next(stream, STAG_NIL);
                decipher_words(&mut words, stream, &CFG_NIL);
                if words[0] != 0x4E {
                    return Err("prom-uvm container: bad nil marker (layout mismatch?)".into());
                }
                Const::Nil
            }
            TAG_BOOL => {
                let mut words = [r.u32()?];
                stream = stream_next(stream, STAG_BOOL);
                decipher_words(&mut words, stream, &CFG_BOOL);
                Const::Bool(words[0] != 0)
            }
            TAG_INT => {
                let mut words = [r.u32()?, r.u32()?];
                stream = stream_next(stream, STAG_INT);
                decipher_words(&mut words, stream, &CFG_INT);
                Const::Int(((words[1] as u64) << 32 | words[0] as u64) as i64)
            }
            TAG_FLOAT => {
                let mut words = [r.u32()?, r.u32()?];
                stream = stream_next(stream, STAG_FLOAT);
                decipher_words(&mut words, stream, &CFG_FLOAT);
                Const::Float(f64::from_bits(((words[1] as u64) << 32) | words[0] as u64))
            }
            TAG_STR => {
                let len = r.u32()? as usize;
                let stored_len = len.div_ceil(4) * 4;
                let raw = r.take(stored_len)?.to_vec();
                stream = stream_next(stream, STAG_STR);
                Const::Str(str_decrypt(&raw, stream, len))
            }
            other => return Err(format!("prom-uvm container: bad const tag {other}")),
        };
        consts.push(c);
    }

    // 29-bit xorshift instruction cipher (report §2.5; mirror of encode).
    let m = lcg28(mix_seed(layout.mask_seed, my) & 0x0FFF_FFFF);
    let kf = xs_seed_key(m);
    let mut l_state: u32 = 0;
    let mut code = Vec::with_capacity(instr_count.min(1 << 20));
    for i in 0..instr_count {
        let w0 = r.u32()?;
        let w1 = r.u32()?;
        let w2 = r.u32()?;
        let w3 = r.u32()?;
        let (p0, p1, p2, p3) = if i == 0 {
            let p0 = w0 ^ kf;
            l_state = xs29(p0);
            (
                p0,
                w1 ^ xs_chunk(l_state, 0),
                w2 ^ xs_chunk(l_state, 7),
                w3 ^ xs_chunk(l_state, 21),
            )
        } else {
            l_state = xs29(l_state);
            (
                w0 ^ xs_chunk(l_state, 14),
                w1 ^ xs_chunk(l_state, 0),
                w2 ^ xs_chunk(l_state, 7),
                w3 ^ xs_chunk(l_state, 21),
            )
        };
        let op = layout
            .semantic(p0)
            .ok_or_else(|| format!("prom-uvm container: bad opcode id {p0}"))?;
        code.push(Instr::new(op, p1 as i32, p2 as i32, p3 as i32));
    }
    // Invert this proto's jump permutation (stored -> real targets).
    if instr_count > 0 {
        let perm = jump_perm(instr_count, mix_seed(layout.jump_seed, my));
        let mut inv = vec![0u32; instr_count];
        for (real, &stored) in perm.iter().enumerate() {
            inv[stored as usize] = real as u32;
        }
        for ins in code.iter_mut() {
            if ins.op.is_jump() {
                let t = ins.a;
                if t < 0 || (t as usize) >= instr_count {
                    return Err("prom-uvm container: bad jump target".into());
                }
                ins.a = inv[t as usize] as i32;
            }
        }
    }

    let mut children = Vec::with_capacity(child_count.min(1 << 16));
    for _ in 0..child_count {
        children.push(read_proto(r, layout, depth + 1, idx)?);
    }

    Ok(Proto {
        params,
        is_vararg,
        max_regs,
        consts,
        code,
        children,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::opcode::{const_op, reg_op, Op};

    fn sample() -> Proto {
        Proto {
            params: 0,
            is_vararg: true,
            max_regs: 5,
            consts: vec![
                Const::Int(0),
                Const::Int(10),
                Const::Float(-0.5),
                Const::Str(b"hi\x00there".to_vec()),
                Const::Bool(true),
                Const::Nil,
                Const::Str(b"abc".to_vec()),
                Const::Str(b"hello, world!".to_vec()),
            ],
            code: vec![
                Instr::new(Op::LoadK, reg_op(0), const_op(0), 0),
                Instr::new(Op::Le, reg_op(1), reg_op(0), const_op(1)),
                Instr::new(Op::JFalse, 2, reg_op(1), 0),
                Instr::new(Op::Return, reg_op(0), 1, 0),
            ],
            children: vec![Proto {
                params: 2,
                is_vararg: false,
                max_regs: 3,
                consts: vec![],
                code: vec![Instr::new(Op::Return, 0, 0, 0)],
                children: vec![],
            }],
        }
    }

    #[test]
    fn round_trip() {
        let layout = Layout::from_seed(42);
        let p = sample();
        let bytes = encode(&p, &layout);
        assert_eq!(decode(&bytes, &layout).unwrap(), p);
    }

    #[test]
    fn wrong_layout_fails() {
        let bytes = encode(&sample(), &Layout::from_seed(1));
        // A different bundle must not silently decode to the same proto:
        // counts/opcodes will disagree (or error) — never equal.
        match decode(&bytes, &Layout::from_seed(2)) {
            Ok(p) => assert_ne!(p, sample()),
            Err(_) => {}
        }
    }

    #[test]
    fn truncated_and_bad_magic_fail() {
        let layout = Layout::from_seed(3);
        let bytes = encode(&sample(), &layout);
        assert!(decode(&bytes[..bytes.len() - 1], &layout).is_err());
        let mut bad = bytes.clone();
        bad[0] ^= 0xFF;
        assert!(decode(&bad, &layout).is_err());
    }
}
