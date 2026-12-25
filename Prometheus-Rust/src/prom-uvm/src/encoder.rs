//! Container writer + independent reader (PLAN §6.5, §6.4).
//!
//! Wire format v10 (all integers little-endian; `buffer.read*` native
//! order). The container carries NO file header (no magic, version,
//! flags or padding), and no debug information of any kind: there are
//! no line numbers, source names, local/upvalue names or per-instruction
//! line records anywhere in the format (the IR `Proto` has no such
//! fields). Every structural field that must remain is masked under
//! per-build keys (see `hdr_keys`/`tag_key`), so the bytes alone
//! reveal nothing:
//!
//! ```text
//! bootstrap proto record first (plain derivations, index 0), then the
//! main proto tree (recursive, root first; indices continue preorder
//! from 1). Every derivation seed of a main-tree proto is additionally
//! mixed with `u`, the value obtained by executing the bootstrap proto
//! (straight-line arithmetic, `boot_value` interprets it), through the
//! nonlinear `mix_u` (v10): header keys, const stream seed,
//! instruction keystream seed, jump-perm seed. The bootstrap proto's
//! arithmetic folds in `root_header_checksum` (main root header
//! words), so `u` binds the bootstrap to this container's main tree.
//! proto (recursive, root first; protos numbered in preorder):
//!   hdr0 u32 = (child_count  + Layout.off_child) XOR hk0
//!   hdr1 u32 = (const_count  + Layout.off_const) XOR hk1
//!   hdr2 u32 = (instr_count  + Layout.off_instr) XOR hk2
//!   hdr3 u32 = meta XOR hk3,
//!              meta = max_regs | (params << 24) | (is_vararg << 31)
//!              (encoder asserts max_regs < 2^24 and params < 128)
//!   constants[const_count]:
//!       tag byte XOR top byte of xs32(const_stream), then per type:
//!       tag 0 = nil,   followed by 1 encrypted word (decrypts to 0x4E)
//!       tag 1 = bool,  followed by 1 encrypted word (decrypts to 0/1)
//!       tag 2 = int,   followed by 2 encrypted words (lo, hi LE bit pattern)
//!       tag 3 = float, followed by 2 encrypted words (lo, hi LE bit pattern)
//!       tag 4 = string, followed by (original byte length) XOR
//!         xs32(const_stream) + encrypted padded bytes
//!   instructions[instr_count]: 4 fully masked u32 LE words per
//!         instruction (wire_opcode, a, b, c as bit patterns; jump `a`
//!         permuted first), each XORed with the next xorshift32
//!         keystream word
//!   children[child_count]: nested proto records, same layout
//! ```
//!
//! Hardening transforms (phase 3, PLAN §7.1/§7.3), keyed from the per-build
//! `Layout` seeds and mirrored exactly by the Lua reader:
//!
//! - Shared LCG step: `next(s) = s*1664525 + 1013904223 (mod 2^32)`. Every
//!   intermediate fits f64 exactly (`s < 2^32` => product `< 2^53`).
//! - Per-index seed mixing: `mix(seed, i) = seed XOR (i*2654435761 mod 2^32)`.
//! - Instruction cipher (v8): a full-width xorshift32 keystream. Per
//!   proto: `m = lcg28(mix(mask_seed, proto_idx) mod 2^28)` (28-bit LCG
//!   `772109*x + 99839573 (mod 2^28)`), `kf = (m XOR ((m>>29)&7)) & mask29`,
//!   stream seeded `mix_u(kf XOR 0x9E3779B9, u, proto_idx)` (v10; `mix_u`
//!   ends in an xorshift step); every stored word is the
//!   plain word XOR the next keystream word, so all 32 bits of every
//!   instruction word are masked (jump `a` still permuted first). The
//!   whole proto is one stream decrypted at load.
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
//!   stream. The type tag byte itself is masked with the top byte of
//!   `xs32(stream)` (pre-advance) and the string length word with
//!   `xs32(stream)` (post-advance), so neither tags nor lengths appear
//!   in plaintext. Seeds are stream-bound (not per-index): `seed_base` mixes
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
use crate::opcode::{Instr, Op};

/// Container format version (in-code only; v10 stores no header bytes).
pub const VERSION: u8 = 10;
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

/// Domain constant for the proto-header key chain (v8): separates the
/// header keys from the constant-pool `seed_base` stream (which uses
/// 2773483373) while sharing the same seed-mixing shape.
const HDR_CONST: u32 = 0x4850_4452;
/// Domain constant for the instruction keystream seed (v8).
const INSTR_CONST: u32 = 0x9E37_79B9;

/// Nonlinear mixing of the bootstrap result `u` into a derivation
/// seed word (v10): `u` enters through an XOR, a full multiply and a
/// rotated multiply, so no linear relation connects one proto's
/// seeds to another's or to `u` itself -- knowledge of `u` alone
/// (e.g. from lifting the bootstrap in isolation) yields nothing
/// about other protos' keystreams without also knowing each seed
/// base. Mirrored bit-exactly by the `mixu` fragment in runtime.rs
/// (16-bit split multiplies, exact under f64).
fn mix_u(x: u32, u: u32, idx: u32) -> u32 {
    let mut t = x ^ u;
    t = t.wrapping_mul(0x9E37_79B1);
    t = t.rotate_left(13) ^ u.wrapping_mul(0x85EB_CA6B).rotate_left(7);
    t ^= idx.wrapping_mul(0x27D4_EB2D);
    xs32(t)
}

/// Per-proto header mask keys (v8): `hk[i]` XORs header word `i`.
/// Mirrors `seed_base`'s mixing (num_seed/str_seed rotated, proto idx)
/// under a different domain constant, then chains xorshift32.
fn hdr_keys(layout: &Layout, proto_idx: u32, u: u32) -> [u32; 4] {
    let t = layout.num_seed
        ^ layout.str_seed.rotate_left(9)
        ^ proto_idx.wrapping_mul(2654435761);
    let mut s = mix_u(t ^ HDR_CONST, u, proto_idx) | 1;
    let mut keys = [0u32; 4];
    for k in keys.iter_mut() {
        s = xs32(s);
        *k = s;
    }
    keys
}

/// Mask byte for a constant's type tag (v8): top byte of the pre-advance
/// stream step. The reader holds the same stream state, so tags never
/// appear in plaintext.
fn tag_key(stream: u32) -> u8 {
    (xs32(stream) >> 24) as u8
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
fn seed_base(layout: &Layout, proto_idx: u32, u: u32) -> u32 {
    let t = layout.num_seed
        ^ layout.str_seed.rotate_left(9)
        ^ proto_idx.wrapping_mul(2654435761);
    mix_u(xs32(t) ^ 2773483373, u, proto_idx) | 1
}

fn stream_next(s: u32, domain_tag: u32) -> u32 {
    xs32(xs32(s ^ domain_tag))
}

/// Interpret the bootstrap proto (straight-line LoadK/Move/Add/Sub/
/// Mul/Return over registers, generated by `compiler::bootstrap_proto`)
/// and reduce its single return value modulo 2^32. This is the `u`
/// mixed into every main-tree derivation seed; the Lua runtime obtains
/// the same value by executing the bootstrap proto with the VM itself,
/// so the container cannot be decrypted by the cipher code alone.
fn boot_value(boot: &Proto) -> Result<u32, String> {
    fn const_val(boot: &Proto, k: i32) -> Result<f64, String> {
        let idx = (-k - 1) as usize;
        match boot.consts.get(idx) {
            Some(Const::Int(i)) => Ok(*i as f64),
            Some(Const::Float(f)) => Ok(*f),
            _ => Err("prom-uvm container: bad bootstrap constant".into()),
        }
    }
    fn rk(boot: &Proto, regs: &[f64], v: i32) -> Result<f64, String> {
        if v < 0 {
            const_val(boot, v)
        } else {
            regs.get(v as usize)
                .copied()
                .ok_or_else(|| "prom-uvm container: bad bootstrap register".to_string())
        }
    }
    let mut regs = vec![0.0f64; (boot.max_regs as usize).max(1)];
    for ins in &boot.code {
        let a = ins.a as usize;
        match ins.op {
            Op::LoadK => regs[a] = const_val(boot, ins.b)?,
            Op::Move => regs[a] = rk(boot, &regs, ins.b)?,
            Op::Add | Op::Sub | Op::Mul => {
                let x = rk(boot, &regs, ins.b)?;
                let y = rk(boot, &regs, ins.c)?;
                regs[a] = match ins.op {
                    Op::Add => x + y,
                    Op::Sub => x - y,
                    _ => x * y,
                };
            }
            Op::Return => {
                if ins.b != 1 {
                    return Err("prom-uvm container: bootstrap must return 1 value".into());
                }
                let v = regs
                    .get(a)
                    .copied()
                    .ok_or_else(|| "prom-uvm container: bad bootstrap register".to_string())?;
                return Ok(v.rem_euclid(4294967296.0) as u32);
            }
            other => {
                return Err(format!(
                    "prom-uvm container: unsupported bootstrap op {other:?}"
                ))
            }
        }
    }
    Err("prom-uvm container: bootstrap missing return".into())
}

/// Checksum over the main root proto's four header plaintext words
/// (v10 interlock): folded into the bootstrap proto's arithmetic by
/// `compiler::bootstrap_proto`, so the execution result `u` depends
/// on the main tree's root header -- the bootstrap cannot be lifted
/// and executed independently of the container it belongs to.
pub fn root_header_checksum(root: &Proto, layout: &Layout) -> u32 {
    let meta = root.max_regs
        | (root.params << 24)
        | if root.is_vararg { 1 << 31 } else { 0 };
    let mut s = xs32((root.children.len() as u32).wrapping_add(layout.off_child) ^ HDR_CONST);
    s = xs32(s ^ (root.consts.len() as u32).wrapping_add(layout.off_const));
    s = xs32(s ^ (root.code.len() as u32).wrapping_add(layout.off_instr));
    xs32(s ^ meta)
}

/// Serialize `boot` + `root` into a container byte string under `layout`.
pub fn encode(boot: &Proto, root: &Proto, layout: &Layout) -> Vec<u8> {
    // v10: no file header. The container starts with the bootstrap
    // proto record (plain derivations, proto index 0); every main-tree
    // proto's derivation seeds are additionally mixed with `u` (the
    // bootstrap execution result, itself bound to the main root
    // header via `root_header_checksum`; see `boot_value`, `mix_u`).
    let mut out = Vec::new();
    let mut idx = 0u32;
    write_proto(boot, layout, &mut out, &mut idx, 0);
    let u = boot_value(boot).expect("prom-uvm encoder: bootstrap proto not interpretable");
    write_proto(root, layout, &mut out, &mut idx, u);
    out
}

fn write_proto(p: &Proto, layout: &Layout, out: &mut Vec<u8>, idx: &mut u32, u: u32) {
    let my = *idx;
    *idx += 1;
    let stored = |count: usize, off: u32| (count as u32).checked_add(off).expect("count overflow");
    let hk = hdr_keys(layout, my, u);
    out.extend_from_slice(&(stored(p.children.len(), layout.off_child) ^ hk[0]).to_le_bytes());
    out.extend_from_slice(&(stored(p.consts.len(), layout.off_const) ^ hk[1]).to_le_bytes());
    out.extend_from_slice(&(stored(p.code.len(), layout.off_instr) ^ hk[2]).to_le_bytes());
    assert!(p.params < 128, "prom-uvm encoder: params overflow packed meta");
    assert!(p.max_regs < (1 << 24), "prom-uvm encoder: max_regs overflow packed meta");
    let meta = p.max_regs | (p.params << 24) | if p.is_vararg { 1 << 31 } else { 0 };
    out.extend_from_slice(&(meta ^ hk[3]).to_le_bytes());

    let mut stream = seed_base(layout, my, u);
    for c in p.consts.iter() {
        match c {
            Const::Nil => {
                out.push(TAG_NIL ^ tag_key(stream));
                let mut words = [0x4Eu32];
                stream = stream_next(stream, STAG_NIL);
                cipher_words(&mut words, stream, &CFG_NIL);
                out.extend_from_slice(&words[0].to_le_bytes());
            }
            Const::Bool(b) => {
                out.push(TAG_BOOL ^ tag_key(stream));
                let mut words = [*b as u32];
                stream = stream_next(stream, STAG_BOOL);
                cipher_words(&mut words, stream, &CFG_BOOL);
                out.extend_from_slice(&words[0].to_le_bytes());
            }
            Const::Int(i) => {
                out.push(TAG_INT ^ tag_key(stream));
                let bits = *i as u64;
                let mut words = [bits as u32, (bits >> 32) as u32];
                stream = stream_next(stream, STAG_INT);
                cipher_words(&mut words, stream, &CFG_INT);
                out.extend_from_slice(&words[0].to_le_bytes());
                out.extend_from_slice(&words[1].to_le_bytes());
            }
            Const::Float(f) => {
                out.push(TAG_FLOAT ^ tag_key(stream));
                let bits = f.to_bits();
                let mut words = [bits as u32, (bits >> 32) as u32];
                stream = stream_next(stream, STAG_FLOAT);
                cipher_words(&mut words, stream, &CFG_FLOAT);
                out.extend_from_slice(&words[0].to_le_bytes());
                out.extend_from_slice(&words[1].to_le_bytes());
            }
            Const::Str(bytes) => {
                out.push(TAG_STR ^ tag_key(stream));
                stream = stream_next(stream, STAG_STR);
                out.extend_from_slice(&((bytes.len() as u32) ^ xs32(stream)).to_le_bytes());
                out.extend_from_slice(&str_encrypt(bytes, stream));
            }
        }
    }

    let perm = jump_perm(p.code.len(), mix_u(mix_seed(layout.jump_seed, my), u, my));
    // v8 instruction cipher: full-width xorshift32 keystream (see module doc).
    let m = lcg28(mix_seed(layout.mask_seed, my) & 0x0FFF_FFFF);
    let kf = xs_seed_key(m);
    let mut xs = mix_u(kf ^ INSTR_CONST, u, my);
    for ins in p.code.iter() {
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
        for w in stored.iter_mut() {
            xs = xs32(xs);
            *w ^= xs;
        }
        for w in stored {
            out.extend_from_slice(&w.to_le_bytes());
        }
    }

    for child in &p.children {
        write_proto(child, layout, out, idx, u);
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

    fn u32(&mut self) -> Result<u32, String> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

}

/// Decode a container (inverse of `encode`; used by `--dump-decode` and
/// tests — the shipped runtime path never decodes in Rust).
pub fn decode(bytes: &[u8], layout: &Layout) -> Result<(Proto, Proto), String> {
    // v9: bootstrap record first (proto 0, plain derivations), then
    // the main proto tree (derivations XORed with the bootstrap value).
    let mut r = Reader { bytes, pos: 0 };
    let mut idx = 0u32;
    let boot = read_proto(&mut r, layout, 0, &mut idx, 0)?;
    let u = boot_value(&boot)?;
    let root = read_proto(&mut r, layout, 0, &mut idx, u)?;
    if r.pos != bytes.len() {
        return Err("prom-uvm container: trailing bytes".into());
    }
    Ok((boot, root))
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
    u: u32,
) -> Result<Proto, String> {
    if depth > MAX_DEPTH {
        return Err("prom-uvm container: proto nesting too deep".into());
    }
    let my = *idx;
    *idx += 1;
    let hk = hdr_keys(layout, my, u);
    let child_count = unoffset(r.u32()? ^ hk[0], layout.off_child, "child")? as usize;
    let const_count = unoffset(r.u32()? ^ hk[1], layout.off_const, "const")? as usize;
    let instr_count = unoffset(r.u32()? ^ hk[2], layout.off_instr, "instr")? as usize;
    let meta = r.u32()? ^ hk[3];
    let max_regs = meta & 0x00FF_FFFF;
    let params = (meta >> 24) & 0x7F;
    let is_vararg = meta & 0x8000_0000 != 0;

    let mut consts = Vec::with_capacity(const_count.min(1 << 20));
    let mut stream = seed_base(layout, my, u);
    for _ in 0..const_count {
        let tag = r.u8()? ^ tag_key(stream);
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
                stream = stream_next(stream, STAG_STR);
                let len = (r.u32()? ^ xs32(stream)) as usize;
                let stored_len = len.div_ceil(4) * 4;
                let raw = r.take(stored_len)?.to_vec();
                Const::Str(str_decrypt(&raw, stream, len))
            }
            other => return Err(format!("prom-uvm container: bad const tag {other}")),
        };
        consts.push(c);
    }

    // v8 instruction keystream (mirror of encode).
    let m = lcg28(mix_seed(layout.mask_seed, my) & 0x0FFF_FFFF);
    let kf = xs_seed_key(m);
    let mut xs = mix_u(kf ^ INSTR_CONST, u, my);
    let mut code = Vec::with_capacity(instr_count.min(1 << 20));
    for _ in 0..instr_count {
        let mut p = [0u32; 4];
        for j in 0..4 {
            xs = xs32(xs);
            p[j] = r.u32()? ^ xs;
        }
        let op = layout
            .semantic(p[0])
            .ok_or_else(|| format!("prom-uvm container: bad opcode id {}", p[0]))?;
        code.push(Instr::new(op, p[1] as i32, p[2] as i32, p[3] as i32));
    }
    // Invert this proto's jump permutation (stored -> real targets).
    if instr_count > 0 {
        let perm = jump_perm(instr_count, mix_u(mix_seed(layout.jump_seed, my), u, my));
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
        children.push(read_proto(r, layout, depth + 1, idx, u)?);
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

    fn sample_boot() -> Proto {
        Proto {
            params: 0,
            is_vararg: false,
            max_regs: 1,
            consts: vec![Const::Int(7)],
            code: vec![
                Instr::new(Op::LoadK, reg_op(0), const_op(0), 0),
                Instr::new(Op::Return, 0, 1, 0),
            ],
            children: vec![],
        }
    }

    #[test]
    fn round_trip() {
        let layout = Layout::from_seed(42);
        let (b, p) = (sample_boot(), sample());
        let bytes = encode(&b, &p, &layout);
        let (b2, p2) = decode(&bytes, &layout).unwrap();
        assert_eq!(b2, b);
        assert_eq!(p2, p);
    }

    #[test]
    fn wrong_layout_fails() {
        let bytes = encode(&sample_boot(), &sample(), &Layout::from_seed(1));
        // A different bundle must not silently decode to the same proto:
        // counts/opcodes will disagree (or error) — never equal.
        match decode(&bytes, &Layout::from_seed(2)) {
            Ok((_, p)) => assert_ne!(p, sample()),
            Err(_) => {}
        }
    }

    #[test]
    fn truncated_and_corrupt_header_fail() {
        let layout = Layout::from_seed(3);
        let bytes = encode(&sample_boot(), &sample(), &layout);
        assert!(decode(&bytes[..bytes.len() - 1], &layout).is_err());
        // v8 has no magic to corrupt: flipping the top byte of the first
        // masked header word blows up the child count and decode fails.
        let mut bad = bytes.clone();
        bad[3] ^= 0xFF;
        assert!(decode(&bad, &layout).is_err());
    }

    #[test]
    fn mix_u_vectors() {
        // Reference values computed independently from the mix_u
        // definition (mirrors the Lua `mixu` fragment; phase1's
        // Python mirror asserts the same vectors against Luau).
        assert_eq!(mix_u(0x1234_5678, 0x9E37_79B9, 3), 0x6244_A358);
        assert_eq!(mix_u(0x4850_4452, 987_654_321, 1), 0xDFF9_5398);
        assert_eq!(mix_u(0xFFFF_FFFF, 0xFFFF_FFFF, 65_535), 0xC365_B209);
        // Nonlinear in u: consecutive u values do not map to
        // consecutive (or linearly related) outputs.
        let a = mix_u(0x1234_5678, 100, 7);
        let b = mix_u(0x1234_5678, 101, 7);
        assert_eq!(
            a.wrapping_sub(b) != mix_u(0x1234_5678, 101, 7).wrapping_sub(mix_u(0x1234_5678, 102, 7)),
            true
        );
        assert_ne!(mix_u(0x1234_5678, 100, 7), mix_u(0x1234_5678, 100, 8));
    }
}
