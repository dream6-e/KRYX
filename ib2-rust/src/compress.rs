//! Bytecode compression — replaces IronBrew's Lua-side LZW + base36 packing.
//!
//! The user asked for two changes here:
//!   * drop the XOR pass and the LZW encoder the C#/Lua original used,
//!   * make the compressor a Rust module that is embedded in the obfuscator
//!     instead of shelling out to Lua.
//!
//! The constraint LZW was solving: the output has to inflate itself on a bare
//! Lua 5.1 (no FFI, no `require`, no bit library). So the decoder has to stay
//! tiny and pure Lua. The scheme below is cheaper to inflate than LZW and
//! compresses better on the streams this program produces:
//!
//! **Stage A — alphabet remap.** Count byte frequencies, take the 126 most
//! frequent values, and give them the codes `0..125`. Code `126` is the escape
//! marker; an escapable byte `b` is written as `126, b>>4, b&15`. Every emitted
//! code is therefore `< 128`, which is what stage B needs. The 126-byte table
//! travels as one Lua string literal.
//!
//! **Stage B — 7-bit packing.** Eight codes (8 × 7 = 56 bits) become seven
//! bytes. This alone takes the stream to 87.5% of stage A's size; real
//! instruction streams contain very few escapes, so the combined result beats
//! IronBrew's `base36(code)`-per-symbol format, which spent ≥2 bytes per symbol.
//!
//! Both stages are ordinary Rust functions; the emitted Lua is a fixed
//! template whose only per-file input is the table literal. Nothing about the
//! algorithm appears in the output as generated source, unlike IronBrew's
//! inlined `decompress` string.

use crate::rng::DotNetRandom;

/// The single string an obfuscated file carries.
///
/// An earlier version emitted `unbase86('<payload>', n, '<alphabet>')`: a
/// function whose name said exactly what it did, next to a literal that was
/// recognisably a 86-symbol alphabet and three magic numbers. Anyone could
/// decode the file in a dozen lines of Lua without understanding anything.
///
/// The blob removes every one of those handholds:
///
/// * the alphabet is *inside* the blob — it is carried as 108 of the blob's own
///   base-86 digits (21 groups of 4 bytes plus a 2-byte tail), so the blob is
///   one uniform stream of digits with no plaintext prefix to spot;
/// * the byte count follows from the length (5 digits -> 4 bytes), so no number
///   is passed;
/// * the whitening key is derived from the alphabet, so no number is passed;
/// * the decoder is called `T` and takes one argument.
///
/// Only the first [`HEAD_DIGITS`] == 108 digits are the alphabet; the rest are
/// the whitened payload. Getting that split wrong yields garbage, which is the
/// point.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blob {
    pub alphabet: Base86,
    /// `digits(permutation) || digits(whiten(payload))` — one uniform base-86
    /// stream, [`HEAD_DIGITS`] + 5/4·payload digits long.
    pub text: String,
}

impl Blob {
    /// Recover `(alphabet, payload)` from a blob — the same steps `unpack_lua`
    /// performs, used by the tests.
    pub fn decode(&self) -> (Base86, Vec<u8>) {
        decode_blob(&self.text)
    }
}

/// Wrap `data` as one opaque base-86 string that carries its own alphabet.
///
/// Layout: `digits(permutation) || digits(whiten(data))`. The head is the
/// alphabet's order relative to the fixed pool, written with the pool's own
/// digits; the body is written with the real alphabet. Chicken and egg: the
/// head cannot be written with the shuffled order, because that order is what
/// it stores.
///
/// This is also why nothing looks like a table any more: the pool and any
/// shuffle of it contain the same 86 characters, so the head and the body are
/// drawn from one character set. No literal is a permutation of the symbols,
/// and no literal is a readable run of the pool in order.
pub fn encode_blob(al: &Base86, data: &[u8]) -> String {
    let pool = Base86::pool();
    let mut slot = [0xFFu8; 256];
    for (i, b) in al.symbols.iter().enumerate() {
        slot[*b as usize] = i as u8;
    }
    let perms: Vec<u8> = pool.iter().map(|b| slot[*b as usize]).collect();
    let wh = Whitening::from_alphabet(&al.symbols);
    let mut text = Base86 { symbols: pool }.encode(&perms);
    debug_assert_eq!(text.len(), HEAD_DIGITS);
    text.push_str(&al.encode(&wh.apply(data)));
    text
}

/// Inverse of [`encode_blob`].
pub fn decode_blob(text: &str) -> (Base86, Vec<u8>) {
    let raw = text.as_bytes();
    let (head_digits, rest) = raw.split_at(HEAD_DIGITS);
    // The head digits are written in pool order, so each one *is* a slot number.
    let pool_b86 = Base86 {
        symbols: Base86::pool(),
    };
    let perms = pool_b86.decode(head_digits, RADIX as usize);
    let mut syms = vec![0u8; RADIX as usize];
    for (i, slot) in perms.iter().enumerate().take(RADIX as usize) {
        syms[*slot as usize] = pool_b86.symbols[i];
    }
    let al = Base86 { symbols: syms };
    let n = bytes_for_digits(rest.len());
    let wh = Whitening::from_alphabet(&al.symbols);
    let out = wh.invert(&al.decode(rest, n));
    (al, out)
}

/// Inverse of the digit/byte arithmetic used when grouping: 5 digits carry 4
/// bytes, and a short tail of 2..4 digits carries 1..3 bytes.
pub fn bytes_for_digits(digits: usize) -> usize {
    let rem = digits % 5;
    (digits - rem) / 5 * 4 + if rem > 1 { rem - 1 } else { 0 }
}

/// A compressed stream, ready to be embedded.
#[derive(Debug, Clone)]
pub struct Compressed {
    /// The packed byte stream as one opaque base-86 blob (see [`encode_blob`]).
    pub base86: Option<Blob>,
}

/// Compress `data`; `None` if the result would not be smaller than embedding
/// the stream verbatim (then the caller should store it raw).
///
/// "Compress" here is just the base-86 layer: eight-bit bytes become printable
/// 86-ary digits, which is a 5/4 expansion in the worst case but needs no
/// escape sequences at all — an escaped byte costs 4 characters, so anything
/// above 31% non-printable wins. The old IronBrew pipeline fed this a 126-symbol
/// Huffman-ish dictionary first; that table had to travel with the data and cost
/// more than it saved (see the README).
pub fn compress(data: &[u8]) -> Option<Compressed> {
    compress_with(data, None)
}

/// `base86` is the alphabet for the base-86 layer. A fresh random one is what
/// makes every obfuscated file look different; passing `None` falls back to a
/// fixed order, which only the tests do.
pub fn compress_with(
    data: &[u8],
    base86: Option<&mut DotNetRandom>,
) -> Option<Compressed> {
    let raw_cost: usize = data.iter().map(|b| escape_len(*b)).sum::<usize>();
    let full = data.len() / 4;
    let rem = data.len() % 4;
    let digits = full * 5 + if rem > 0 { digits_for(rem) } else { 0 };
    let blob_cost = digits + HEAD_DIGITS;
    if blob_cost >= raw_cost {
        return None;
    }
    let al = match base86 {
        Some(rng) => Base86::random(rng),
        None => Base86 { symbols: Base86::pool() },
    };
    let text = encode_blob(&al, data);
    Some(Compressed {
        base86: Some(Blob { alphabet: al, text }),
    })
}

fn escape_len(b: u8) -> usize {
    match b {
        b'\\' | b'"' => 2,
        32..=126 => 1,
        _ => 4, // \ddd
    }
}

pub fn unpack_lua() -> &'static str {
    unpack_lua_with("").leak()
}

/// The same decoder, with the blob baked in. Splitting it this way keeps the
/// template static while letting the data live inside the decoder block.
pub fn unpack_lua_with(blob: &str) -> String {
    let body = r#"
-- Printable ASCII minus the handful the emitter skips, rebuilt from a range:
-- spelling the 86 symbols out would put a sorted alphabet table back in the
-- file, which is exactly what the data blob is hiding.
local E={}
for _,b in ipairs({32,34,39,92,36,64,62,60,96}) do E[b]=true end
local P=string.char
local Pl=""
for b=32,126 do if not E[b] then Pl=Pl..P(b) end end
local Sub,Byte,Floor=string.sub,string.byte,math.floor
local Blob=Blobin
local Raw,Ix,Mul,Inv,Add
local Ready=false
local Done={}
local At=0
local function setup()
	Raw=Blob:gsub("[^%w%p]","")
	local pm={}
	for k=1,#Pl do pm[Sub(Pl,k,k)]=k-1 end
	local hb={}
	local n=-1
	local function group(str)
		local acc,cnt=0,0
		for q=1,#str do
			local c=str:sub(q,q)
			local d=pm[c]
			if Ix then d=Ix[c] end
			-- An unknown symbol contributes 0 rather than raising: a wrong
			-- symbol must not announce itself, or it points at the byte that
			-- was tampered with.
			acc=acc*86+(d or 0)
			cnt=cnt+1
		end
		for q=cnt-2,0,-1 do
			n=n+1
			hb[n]=Floor(acc/2^(8*q))%256
		end
	end
	for k=1,101,5 do group(Sub(Raw,k,k+4)) end
	group(Sub(Raw,106,108))
	Ix={}
	local sum=0
	for k=0,85 do
		local slot=hb[k] or 0
		if slot>85 then slot=slot%86 end
		local c=Sub(Pl,k+1,k+1)
		Ix[c]=slot
		sum=sum+Byte(c)
	end
	Mul=sum%256
	if Mul%2==0 then Mul=Mul+1 end
	Inv=Mul
	for k=1,3 do Inv=Inv*(2-Mul*Inv)%256 end
	Add=sum*7%256
	Ready=true
end
-- byte(j): the j-th plaintext byte (0-based), decoded on demand. There is no
-- function in this file that returns the whole stream: each call decodes one
-- 5-digit group with the alphabet, undoes the whitening chain against the byte
-- before it, and remembers the result. A caller can only walk the stream
-- forwards, one byte at a time, which is exactly what the deserializer does.
local G={}
local Base={}
local Total=0
local PrevE=0
local function groupat(g)
	local grp=G[g]
	if grp then return grp end
	local off=109+g*5
	local acc,cnt=0,0
	for q=0,4 do
		local c=Sub(Raw,off+q,off+q)
		if c=="" then break end
		acc=acc*86+(Ix[c] or 0)
		cnt=cnt+1
	end
	grp={}
	for q=0,cnt-2 do grp[q]=Floor(acc/2^(8*(cnt-2-q)))%256 end
	Base[g]=Total
	LastN=cnt-1
	Total=Total+LastN
	G[g]=grp
	return grp
end
local function gb(j)
	if not Ready then setup() end
	while At<=j do
		local g=Floor(At/4)
		local grp=groupat(g)
		local e=grp[At-Base[g]]
		if not e then return 0 end
		local x=(Inv*(e-Add))%256
		x=(x-(PrevE or 0))%256
		if x<0 then x=x+256 end
		Done[At]=x
		PrevE=e
		At=At+1
	end
	return Done[j]
end
"#;
    let quoted = long_quote(blob);
    body.replace("Blobin", &quoted)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blob_of(data: &[u8], seed: i32) -> Blob {
        let mut rng = DotNetRandom::new(seed);
        let c = compress_with(data, Some(&mut rng)).expect("compresses");
        c.base86.expect("base86 layer")
    }

    #[test]
    fn roundtrips_instruction_stream() {
        let mut data = Vec::new();
        for i in 0..20000u32 {
            data.push((i % 40) as u8);
            data.push(0);
            data.push(((i * 3) % 128) as u8);
            data.push(0);
        }
        let blob = blob_of(&data, 7);
        let (_, got) = blob.decode();
        assert_eq!(got, data);
    }

    #[test]
    fn roundtrips_all_256_values() {
        let data: Vec<u8> = (0..=255u8).cycle().take(4096).collect();
        let blob = blob_of(&data, 7);
        let (_, got) = blob.decode();
        assert_eq!(got, data);
    }

    #[test]
    fn roundtrips_noise() {
        let data: Vec<u8> = (0..8192u32)
            .map(|i| (i.wrapping_mul(2654435761) >> 13) as u8)
            .collect();
        let blob = blob_of(&data, 7);
        let (_, got) = blob.decode();
        assert_eq!(got, data);
    }

    #[test]
    fn every_length_round_trips() {
        for n in 0..300usize {
            let data: Vec<u8> = (0..n).map(|i| ((i * 37 + 11) % 256) as u8).collect();
            let mut rng = DotNetRandom::new(7);
            let text = encode_blob(&Base86::random(&mut rng), &data);
            let (_, got) = decode_blob(&text);
            assert_eq!(got, data, "n={n}");
        }
    }

    #[test]
    fn compress_beats_raw_on_chunk_like_data() {
        // the win over raw is Lua's escaping: an escaped byte costs 4 chars
        let mut data = Vec::new();
        for i in 0..100_000u32 {
            data.push((i % 37) as u8);
            data.push(0);
            data.push((i % 250) as u8);
            data.push(0);
        }
        let mut rng = DotNetRandom::new(7);
        let c = compress_with(&data, Some(&mut rng)).expect("base86 wins on this stream");
        let blob = c.base86.unwrap();
        // 5 digits per 4 bytes plus the 108-digit head
        assert_eq!(blob.text.len(), data.len() / 4 * 5 + HEAD_DIGITS);
        assert_eq!(blob.decode().1, data);
    }

    #[test]
    fn tiny_inputs_fall_back_to_raw() {
        // a one-byte input: the head alone is longer than quoting one byte
        let mut rng = DotNetRandom::new(7);
        assert!(compress_with(&[65u8], Some(&mut rng)).is_none());
    }
}

// ---------------------------------------------------------------------------
// Base-86 layer: the packed byte stream as one long printable string.
// ---------------------------------------------------------------------------
//
// Why 86 and not 64: 62 alphanumerics plus 24 punctuation characters can be
// written inside a Lua string literal *without an escape*, and every extra
// symbol is a shorter string (86**5 > 2**32, so five characters carry four
// bytes). Any of the remaining 8 (and every byte >= 128)
// would cost four characters (`\ddd`) in the output, so they are avoided.
//
// The alphabet carries no positional meaning: it is shuffled from the
// obfuscation seed and embedded in the file, so the same byte stream produces
// a different-looking string for every seed. The Lua decoder rebuilds the
// 86-entry row and reads each character's digit from it, which costs nothing
// at runtime because the string is decoded once per file.

/// The 24 punctuation characters a base-86 digit may use. All of them are
/// printable inside a Lua string literal with no escape; the ones left out are
/// `"`, `'` and `\` (escapes) plus `@`, `^`, `` ` `` and `~`, which only exist
/// to keep the pool at exactly 86.
pub const SAFE_PUNCT: &[u8] = b"!#%&()*+,-./:;<=>?[]_{|}";

/// Printable ASCII bytes left out of the pool: the three that would need
/// escaping inside a Lua string, plus a few the emitted code uses for its own
/// punctuation. Seven exclusions land the 95 printable bytes exactly on 86.
///
/// `pool() == (32..=126).filter(not EXCLUDED)` holds on both sides — the Rust
/// encoder and the Lua decoder agree on the same 86 bytes without either one
/// spelling them out.
pub const EXCLUDED: &[u8] = &[b' ', b'"', b'\'', b'\\', b'$', b'@', b'>', b'<', b'`'];

/// Number of symbols in a base-86 digit.
pub const RADIX: u32 = 86;

/// Digits the 86-symbol alphabet occupies inside a blob.
///
/// It is grouped exactly like the payload — 21 groups of 4 bytes (5 digits
/// each) plus a 2-byte tail (3 digits) — so the head and the body are encoded
/// by the same rules and end up as one seamless stream. (A single big integer
/// would have needed 110 digits and, worse, could not be split off without
/// decoding the whole thing first.)
pub const HEAD_DIGITS: usize = 21 * 5 + 3;

/// A reversible whitening pass over the packed stream.
///
/// 7-bit packing leaves a lot of `0x00` bytes behind (48% on `demo.lua`): the
/// 7-bit groups straddle byte boundaries, so a padding group lands in every
/// fourth byte. Encoded to base 86 as-is, those zeros all collapse onto the
/// first few symbols of the alphabet — one symbol ends up being a quarter of
/// the payload and the result looks like a table of repeated tokens instead of
/// noise.
///
/// `e[i] = m * (x[i] + e[i-1]) + a  (mod 256)` fixes that at zero cost: the
/// output is the same length, one extra add and multiply in the decoder, and
/// it spreads every input byte over all 256 outputs. `m` must be odd to be
/// invertible; `m` and `a` are drawn fresh per obfuscation from the same RNG as
/// the alphabet, so the payload of two runs shares no structure at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Whitening {
    pub mul: u8,
    pub add: u8,
}

impl Whitening {
    /// Derive the key from the alphabet instead of shipping it.
    ///
    /// The alphabet is already in the file and already different every run, so
    /// the two numbers were pure decoration: an attacker who could recognise
    /// the alphabet could read them off anyway, and anyone else just sees two
    /// unexplained magic numbers in the output. `sum` is the same arithmetic in
    /// `base86_lua`, so the two sides cannot drift apart.
    pub fn from_alphabet(symbols: &[u8]) -> Whitening {
        let mut sum: u32 = 0;
        for b in symbols {
            sum = sum.wrapping_add(*b as u32);
        }
        let mut mul = (sum & 0xFF) as u8;
        if mul % 2 == 0 {
            mul = mul.wrapping_add(1);
        }
        Whitening {
            mul,
            add: ((sum.wrapping_mul(7)) & 0xFF) as u8,
        }
    }

    /// Only used by the tests: the emitter derives the key from the alphabet
    /// ([`Whitening::from_alphabet`]), so nothing ships these two numbers.
    #[cfg(test)]
    pub fn random(rng: &mut DotNetRandom) -> Whitening {
        // odd multiplier => gcd(m, 256) == 1 => invertible mod 256
        let mut mul = rng.next(256) as u8;
        if mul % 2 == 0 {
            mul = mul.wrapping_add(1);
        }
        Whitening {
            mul,
            add: rng.next(256) as u8,
        }
    }

    pub fn apply(&self, data: &[u8]) -> Vec<u8> {
        let mut prev: u8 = 0;
        let mut out = Vec::with_capacity(data.len());
        for x in data {
            prev = self.mul.wrapping_mul(x.wrapping_add(prev)).wrapping_add(self.add);
            out.push(prev);
        }
        out
    }

    pub fn invert(&self, data: &[u8]) -> Vec<u8> {
        let inv = mod_inverse_256(self.mul);
        let mut prev: u8 = 0;
        let mut out = Vec::with_capacity(data.len());
        for e in data {
            // e = m*(x+prev)+a  =>  x = m^-1*(e-a) - prev
            let x = inv
                .wrapping_mul(e.wrapping_sub(self.add))
                .wrapping_sub(prev);
            out.push(x);
            prev = *e;
        }
        out
    }
}

/// `a * inv == 1 (mod 256)`; exists because `a` is odd.
pub fn mod_inverse_256(a: u8) -> u8 {
    // Newton iteration doubles the correct number of low bits each round; three
    // rounds are exact for 8 bits.
    let mut inv = a;
    for _ in 0..3 {
        let two_minus = 2u8.wrapping_sub(a.wrapping_mul(inv));
        inv = inv.wrapping_mul(two_minus);
    }
    debug_assert!(a.wrapping_mul(inv) == 1);
    inv
}

/// A shuffled 86-character alphabet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Base86 {
    pub symbols: Vec<u8>,
}

impl Base86 {
    /// The full pool, in a fixed order, before shuffling.
    ///
    /// It is "every printable ASCII byte except a handful", *not* a table
    /// written out in the emitted Lua: a literal `"0-9a-zA-Z!#%&..."` in the
    /// decoder would itself be a sorted 86-symbol alphabet — the exact thing
    /// that is supposed to be hidden — and `grep`ping for a run of 86 distinct
    /// characters would find the decoder instead of the data. The Lua side
    /// rebuilds the same set from `32..126` with a few exclusions, so no
    /// character-set literal appears anywhere in a result.
    pub fn pool() -> Vec<u8> {
        let p: Vec<u8> = (0x20u8..=0x7E)
            .filter(|b| !EXCLUDED.contains(b))
            .collect();
        debug_assert_eq!(p.len(), RADIX as usize);
        debug_assert!(p.iter().all(|b| b.is_ascii_graphic() && !b"\\\"'".contains(b)));
        p
    }

    /// Shuffle the pool with the obfuscator's own RNG, so the alphabet is
    /// reproducible from `--seed` but different for every run otherwise.
    pub fn random(rng: &mut DotNetRandom) -> Base86 {
        let mut symbols = Self::pool();
        crate::rng::shuffle(rng, &mut symbols);
        Base86 { symbols }
    }

    /// Digit -> byte and byte -> digit, both indexed by the 86 symbols.
    fn digits(&self) -> [u8; 256] {
        let mut d = [0xFFu8; 256];
        for (i, s) in self.symbols.iter().enumerate() {
            d[*s as usize] = i as u8;
        }
        d
    }

    /// Encode as one base-86 string. Every group is `digits_for(k)` characters
    /// for `k` input bytes (4 -> 5, 3 -> 4, 2 -> 3, 1 -> 2), so a group is
    /// self-describing and no padding or width rules are needed.
    pub fn encode(&self, data: &[u8]) -> String {
        let mut out = String::with_capacity(data.len() * 5 / 4 + 4);
        for word in data.chunks(4) {
            // the group is a plain big-endian integer of its own length, so a
            // short final group costs no padding: 1 byte -> 2 digits, etc.
            let mut v: u64 = 0;
            for b in word {
                v = (v << 8) | *b as u64;
            }
            let ndigits = digits_for(word.len());
            let mut buf = [0u8; 5];
            for i in (0..ndigits).rev() {
                buf[i] = self.symbols[(v % RADIX as u64) as usize];
                v /= RADIX as u64;
            }
            for b in &buf[..ndigits] {
                out.push(*b as char);
            }
        }
        out
    }

    /// Inverse of `encode`.
    pub fn decode(&self, s: &[u8], out_len: usize) -> Vec<u8> {
        let d = self.digits();
        let mut out = Vec::with_capacity(out_len);
        let mut pos = 0usize;
        while pos < s.len() && out.len() < out_len {
            let n = (out_len - out.len()).min(4);
            let ndigits = digits_for(n).min(s.len() - pos);
            let mut v: u64 = 0;
            for b in &s[pos..pos + ndigits] {
                let digit = d[*b as usize];
                if digit == 0xFF {
                    break;
                }
                v = v * RADIX as u64 + digit as u64;
            }
            let word = (v as u32).to_be_bytes();
            out.extend_from_slice(&word[4 - n..]);
            pos += ndigits;
        }
        out
    }
}

/// How many base-86 digits hold `n` input bytes without loss: the smallest `k`
/// with `86^k >= 256^n`.
/// Wrap `text` as a Lua long-bracket string with a safe level: `[=[…]=]`.
///
/// The blob is written as `local a=([=[…]=])` rather than as an escaped quoted
/// string, because a long bracket needs no `\\ddd` escapes at all and reads as
/// one uninterrupted run. The level is not fixed at one: `]` is one of the 86
/// symbols, so `]=]` can turn up inside the data by chance, and a fixed level
/// would produce a file that fails to lex on some unlucky seed. The lowest
/// level whose closing sequence does not appear in `text` is used instead.
pub fn long_quote(text: &str) -> String {
    let mut level = 1usize;
    loop {
        let eq = "=".repeat(level);
        let close = format!("]{eq}]");
        if !text.contains(&close) {
            return format!("([{eq}[{text}]{eq}])");
        }
        level += 1;
    }
}

pub fn digits_for(n: usize) -> usize {
    let mut k = 1usize;
    let mut cap: u64 = RADIX as u64;
    let target: u128 = 1u128 << (8 * n as u32).min(63);
    while (cap as u128) < target && k < 8 {
        cap *= RADIX as u64;
        k += 1;
    }
    k
}

#[cfg(test)]
mod base86_tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn base86_alphabet_is_printable_and_distinct() {
        let pool = Base86::pool();
        assert_eq!(pool.len(), RADIX as usize);
        let mut seen = std::collections::HashSet::new();
        for b in &pool {
            assert!(b.is_ascii_graphic(), "{} is not printable", *b as char);
            assert!(!b"\\\"'".contains(b), "{} needs escaping", *b as char);
            assert!(seen.insert(*b), "duplicate {}", *b as char);
        }
    }

    #[test]
    fn base86_round_trips_every_length() {
        let mut rng = DotNetRandom::new(7);
        let al = Base86::random(&mut rng);
        for n in 0..300usize {
            let data: Vec<u8> = (0..n).map(|i| ((i * 37 + 11) % 256) as u8).collect();
            let enc = al.encode(&data);
            assert_eq!(al.decode(enc.as_bytes(), data.len()), data, "n={n}");
        }
    }

    #[test]
    fn base86_handles_every_byte_value() {
        let mut rng = DotNetRandom::new(3);
        let al = Base86::random(&mut rng);
        // all byte values, and in a length that is not a multiple of 4
        let data: Vec<u8> = (0..=255u8).cycle().take(1001).collect();
        let enc = al.encode(&data);
        assert_eq!(al.decode(enc.as_bytes(), data.len()), data);
    }

    #[test]
    fn base86_is_four_fifths_plus_a_bit() {
        let mut rng = DotNetRandom::new(9);
        let al = Base86::random(&mut rng);
        let data = vec![0xA5u8; 40_000];
        // 5 digits per 4 bytes: 25% bigger than the input, and every character
        // is a plain printable so Lua's escaping costs nothing
        assert_eq!(al.encode(&data).len(), 40_000 / 4 * 5);
        assert!(al.encode(&data).bytes().all(|b| b.is_ascii_graphic()));
    }

    #[test]
    fn base86_alphabet_depends_on_the_seed() {
        let a = Base86::random(&mut DotNetRandom::new(1));
        let b = Base86::random(&mut DotNetRandom::new(2));
        let a2 = Base86::random(&mut DotNetRandom::new(1));
        assert_eq!(a, a2, "same seed, same alphabet");
        assert_ne!(a, b, "different seeds, different alphabets");
        // and the same payload looks different under each
        let data = b"the quick brown fox";
        assert_ne!(a.encode(data), b.encode(data));
    }

    #[test]
    fn mod_inverse_is_exact_for_every_odd_multiplier() {
        for a in (1..=255u8).step_by(2) {
            assert_eq!(a.wrapping_mul(mod_inverse_256(a)), 1, "a={a}");
        }
    }

    #[test]
    fn whitening_round_trips_every_multiplier() {
        let data: Vec<u8> = (0..=255u8).cycle().take(517).collect();
        for mul in (1..=255u8).step_by(2) {
            for add in [0u8, 1, 89, 255] {
                let wh = Whitening { mul, add };
                let masked = wh.apply(&data);
                assert_eq!(masked.len(), data.len(), "whitening must not change size");
                assert_eq!(wh.invert(&masked), data, "mul={mul} add={add}");
            }
        }
    }

    #[test]
    fn whitening_removes_the_zeros() {
        // Instruction streams are full of zero bytes: every u16 argument has a
        // high byte of zero, which used to be 48% of `demo.lua`'s payload. Left
        // alone, all of those collapse onto one base-86 symbol and the text
        // reads as a handful of repeated tokens instead of noise.
        let packed: Vec<u8> = (0..600u32)
            .map(|i| match i % 4 {
                0 => 0,
                2 => 0,
                _ => (i % 7) as u8,
            })
            .collect();
        let zeros = packed.iter().filter(|b| **b == 0).count();
        assert!(zeros * 3 > packed.len(), "test input must be mostly zeros");

        let wh = Whitening { mul: 5, add: 89 };
        let masked = wh.apply(&packed);
        let distinct = masked.iter().collect::<std::collections::BTreeSet<_>>().len();
        assert!(
            distinct > 20,
            "whitening left only {distinct} distinct values ({zeros} zeros before)"
        );
    }

    #[test]
    fn the_alphabet_order_is_shuffled_per_run() {
        // A frequency-ordered table put `zzzz` where the most common byte went,
        // which is a strong hint about the stream. Two seeds must not agree.
        let mut text = Vec::new();
        for seed in [1, 2] {
            let mut rng = DotNetRandom::new(seed);
            let mut c = compress_with(&(0..=255u8).cycle().take(2000).collect::<Vec<_>>(), Some(&mut rng))
                .expect("compresses");
            let s = c.base86.take().unwrap().text;
            text.push(s);
        }
        assert_ne!(text[0], text[1], "different seeds must differ");
    }

    #[test]
    fn the_key_comes_from_the_alphabet() {
        // whichever alphabet is drawn, Rust and the Lua template must agree: the
        // Lua side sums the same bytes with the same wrapping arithmetic
        for seed in [1, 2, 7, 99] {
            let mut rng = DotNetRandom::new(seed);
            let al = Base86::random(&mut rng);
            let wh = Whitening::from_alphabet(&al.symbols);
            let sum: u32 = al.symbols.iter().fold(0u32, |a, b| a.wrapping_add(*b as u32));
            assert_eq!(wh.mul % 2, 1, "multiplier must be odd (invertible)");
            assert_eq!(wh.mul, {
                let m = (sum & 0xFF) as u8;
                if m % 2 == 0 { m.wrapping_add(1) } else { m }
            });
            assert_eq!(wh.add, ((sum.wrapping_mul(7)) & 0xFF) as u8);
        }
    }

    #[test]
    fn the_emitted_call_needs_no_byte_counts() {
        // the payload length follows from the digit count: 5 digits -> 4 bytes,
        // and a tail of 2..4 digits -> 1..3 bytes
        assert_eq!(digits_for(4), 5);
        for n in 0..400usize {
            let full = n / 4;
            let rem = n % 4;
            let digits = full * 5 + if rem > 0 { digits_for(rem) } else { 0 };
            // this is the arithmetic the Lua template performs
            let r = digits % 5;
            let back = (digits - r) / 5 * 4 + if r > 1 { r - 1 } else { 0 };
            assert_eq!(back, n, "n={n} digits={digits}");
        }
    }

    #[test]
    fn the_blob_carries_its_own_alphabet() {
        // The old format put the alphabet in front of the digits, so a plain
        // `grep` for "a literal with 86 distinct characters" found it at once.
        // Now the alphabet is buried in the digit stream itself: the blob is
        // 108 digits of alphabet + digits of payload, and no window of the text
        // is a permutation of 86 symbols.
        let mut rng = DotNetRandom::new(7);
        let data: Vec<u8> = (0..=255u8).cycle().take(3000).collect();
        let c = compress_with(&data, Some(&mut rng)).expect("compresses");
        let blob = c.base86.as_ref().expect("base86 layer").clone();
        let text = blob.text.as_bytes();
        assert!(text.len() > HEAD_DIGITS);

        let widest = (0..text.len().saturating_sub(85))
            .map(|i| text[i..i + 86].iter().copied().collect::<BTreeSet<u8>>().len())
            .max()
            .unwrap();
        assert!(widest < 86, "an 86-symbol window found at width {widest}");

        // the whole text only ever uses symbols of the hidden alphabet
        let hidden: BTreeSet<u8> = blob.alphabet.symbols.iter().copied().collect();
        assert!(text.iter().all(|b| hidden.contains(b)));

        // and decoding gives back the payload, with no extra arguments
        let (al, got) = blob.decode();
        assert_eq!(al.symbols, blob.alphabet.symbols);
        assert_eq!(got, data);
    }

    #[test]
    fn bytes_for_digits_is_the_inverse_of_the_encoder() {
        for n in 0..400usize {
            let d = n / 4 * 5 + if n % 4 > 0 { digits_for(n % 4) } else { 0 };
            assert_eq!(bytes_for_digits(d), n, "n={n}");
        }
    }

    #[test]
    fn base86_digit_counts() {
        assert_eq!(digits_for(1), 2); // 86^2 = 7396 >= 256
        assert_eq!(digits_for(2), 3);
        assert_eq!(digits_for(3), 4);
        assert_eq!(digits_for(4), 5); // 86^5 = 4.7e9 >= 2^32
    }
}
