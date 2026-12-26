// Shared per-entry pool encryption for EncryptStrings and ConstantArray.
//
// Threat model (static cracking / crib): every pool entry is encrypted
// under a key derived from a build master value and a per-entry salt.
// The master never appears as a literal: it is assembled by generated
// code (varied shapes, share literals only), and the derivation drops
// bits twice (plus a quadratic round), so recovering one entry's
// plaintext reveals nothing usable about the master or other entries.
//
// All arithmetic stays inside f64-exact integer range (< 2^53) so the
// Lua decoder and this Rust mirror agree bit-for-bit on Lua 5.1.

use crate::rng::Rng;

pub const P45: u64 = 35184372088832; // 2^45

#[derive(Clone, Copy)]
pub struct DeriveParams {
    pub ss_mul: u64,   // salt pre-mix multiplier
    pub ss_add: u64,   // salt pre-mix additive
    pub dm1: u64,      // master multiplier (round 1)
    pub dm2: u64,      // salt multiplier (round 1)
    pub dc: u64,       // additive (round 1)
    pub dm3: u64,      // state multiplier (round 2)
    pub dm4: u64,      // salt multiplier (round 2)
    pub dc2: u64,      // additive (round 2)
}

#[derive(Clone)]
pub struct PoolCrypto {
    pub master: u64,
    pub derive: DeriveParams,
    pub stream_mul: u64,
    pub stream_add: u64,
}

fn rand_below(rng: &mut Rng, n: u64) -> u64 {
    // rng.range is i64-based; n <= 2^45 fits.
    rng.range(0, n as i64 - 1) as u64
}

fn odd_small(rng: &mut Rng, lo: u64, hi: u64) -> u64 {
    let mut v = rand_below(rng, hi - lo) + lo;
    if v % 2 == 0 {
        v += 1;
    }
    v
}

impl PoolCrypto {
    /// Build a fresh instance and return it together with Lua code that
    /// computes `local __M` (the master) at load time. The code is a
    /// single blob (statements joined by ';') so callers may shuffle it
    /// among other prologue lines without breaking dependencies.
    pub fn new(rng: &mut Rng) -> (PoolCrypto, String) {
        let derive = DeriveParams {
            ss_mul: odd_small(rng, 257, 4095),
            ss_add: rand_below(rng, 16777216),
            dm1: odd_small(rng, 33, 251),
            dm2: odd_small(rng, 1023, 8191),
            dc: rand_below(rng, 104729 * 4),
            dm3: odd_small(rng, 129, 4095),
            dm4: odd_small(rng, 15, 1023),
            dc2: rand_below(rng, 4096),
        };
        let stream_mul = odd_small(rng, 33, 251);
        let stream_add = rand_below(rng, 65536);

        let shape = rng.below(3);
        let (master, code) = match shape {
            0 => {
                // arithmetic chain over share literals
                let rounds = 2 + rng.below(3);
                let mut code = format!("local __M={}", rand_below(rng, P45));
                let mut m: u64 = code["local __M=".len()..].parse().unwrap();
                for _ in 0..rounds {
                    let a = odd_small(rng, 17, 251);
                    let s = rand_below(rng, P45);
                    code.push_str(&format!(";__M=(__M*{}+{})%{}", a, s, P45));
                    m = (m * a + s) % P45;
                }
                (m, code)
            }
            1 => {
                // string hash + share rounds
                const KEYCHARS: &[u8] =
                    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
                let klen = 16 + rng.below(13);
                let mut key = String::with_capacity(klen);
                for _ in 0..klen {
                    key.push(KEYCHARS[rng.below(KEYCHARS.len())] as char);
                }
                let mut m: u64 = 0;
                for &b in key.as_bytes() {
                    m = (m * 33 + b as u64) % P45;
                }
                let mut code = format!(
                    "local __K=\"{}\";local __M=0;for __i=1,#__K do __M=(__M*33+string.byte(__K,__i))%{} end",
                    key, P45
                );
                let rounds = 1 + rng.below(3);
                for _ in 0..rounds {
                    if rng.below(2) == 0 {
                        let a = odd_small(rng, 17, 251);
                        let s = rand_below(rng, P45);
                        code.push_str(&format!(";__M=(__M*{}+{})%{}", a, s, P45));
                        m = (m * a + s) % P45;
                    } else {
                        let b = odd_small(rng, 17, 251);
                        let s = rand_below(rng, P45);
                        code.push_str(&format!(";__M=(__M+{}*{})%{}", s, b, P45));
                        m = (m + s * b) % P45;
                    }
                }
                (m, code)
            }
            _ => {
                // split halves combined, then chain rounds
                let a = odd_small(rng, 1025, 4095);
                let s1 = rand_below(rng, P45);
                let s2 = rand_below(rng, P45);
                let mut m = ((s1 % 16777216) * a + s2 % 16777216) % P45;
                let mut code = format!("local __M=(({}%16777216)*{}+{}%16777216)%{}", s1, a, s2, P45);
                let rounds = 1 + rng.below(2);
                for _ in 0..rounds {
                    let a2 = odd_small(rng, 17, 251);
                    let s = rand_below(rng, P45);
                    code.push_str(&format!(";__M=(__M*{}+{})%{}", a2, s, P45));
                    m = (m * a2 + s) % P45;
                }
                (m, code)
            }
        };

        (
            PoolCrypto {
                master,
                derive,
                stream_mul,
                stream_add,
            },
            code,
        )
    }

    /// Test-only constructor with the reference prototype parameters.
    pub fn with_params(master: u64) -> PoolCrypto {
        PoolCrypto {
            master,
            derive: DeriveParams {
                ss_mul: 911,
                ss_add: 97,
                dm1: 149,
                dm2: 7717,
                dc: 104729,
                dm3: 911,
                dm4: 31,
                dc2: 7,
            },
            stream_mul: 149,
            stream_add: 12345,
        }
    }

    pub fn derive_seed(&self, salt: u64) -> u64 {
        let d = &self.derive;
        let ss = (salt * d.ss_mul + d.ss_add) % 16777216;
        let x = (self.master * d.dm1 + ss * d.dm2 + d.dc) % P45;
        let x = (x / 8192) % 2147483648;
        let y = x % 67108864;
        let x = (x * d.dm3 + y * y + ss * d.dm4 + d.dc2) % P45;
        x / 16384
    }

    fn stream_next(&self, s: &mut u64) -> u8 {
        *s = (*s * self.stream_mul + self.stream_add) % P45;
        ((*s / 137438953472) % 256) as u8
    }

    pub fn encrypt(&self, salt: u64, data: &[u8]) -> Vec<u8> {
        let mut s = self.derive_seed(salt) % P45;
        let mut prev: i64 = 0;
        let mut out = Vec::with_capacity(data.len());
        for &b in data {
            let k = self.stream_next(&mut s) as i64;
            out.push((((b as i64) - k - prev).rem_euclid(256)) as u8);
            prev = b as i64;
        }
        out
    }

    pub fn decrypt(&self, salt: u64, data: &[u8]) -> Vec<u8> {
        let mut s = self.derive_seed(salt) % P45;
        let mut prev: i64 = 0;
        let mut out = Vec::with_capacity(data.len());
        for &c in data {
            let k = self.stream_next(&mut s) as i64;
            let p = (((c as i64) + k + prev).rem_euclid(256)) as u8;
            out.push(p);
            prev = p as i64;
        }
        out
    }

    /// Lua source for the seed-derivation function (uses `__M` upvalue).
    pub fn derive_fn_lua(&self, fn_name: &str) -> String {
        let d = &self.derive;
        format!(
            "local function {fn}(salt) \
             local ss=(salt*{sm}+{sa})%16777216 \
             local x=(__M*{d1}+ss*{d2}+{dc})%{p45} \
             x=floor(x/8192)%2147483648 \
             local y=x%67108864 \
             x=(x*{d3}+y*y+ss*{d4}+{dc2})%{p45} \
             return floor(x/16384) end",
            fn = fn_name,
            sm = d.ss_mul,
            sa = d.ss_add,
            d1 = d.dm1,
            d2 = d.dm2,
            dc = d.dc,
            p45 = P45,
            d3 = d.dm3,
            d4 = d.dm4,
            dc2 = d.dc2,
        )
    }

    /// Lua source for a byte-decrypt function `DEC(data, salt) -> string`
    /// for the ConstantArray decoder (uses `__M` upvalue, string lib globals).
    pub fn decrypt_fn_lua(&self) -> String {
        let d = &self.derive;
        format!(
            "local function __D(data,salt) \
             local ss=(salt*{sm}+{sa})%16777216 \
             local x=(__M*{d1}+ss*{d2}+{dc})%{p45} \
             x=floor(x/8192)%2147483648 \
             local y=x%67108864 \
             x=(x*{d3}+y*y+ss*{d4}+{dc2})%{p45} \
             local s=floor(x/16384)%{p45} \
             local prev=0 local out={{}} \
             for i=1,#data do \
             s=(s*{stm}+{sta})%{p45} \
             local p=(string.byte(data,i)+floor(s/137438953472)%256+prev)%256 \
             out[i]=string.char(p) prev=p end \
             return table.concat(out) end",
            sm = d.ss_mul,
            sa = d.ss_add,
            d1 = d.dm1,
            d2 = d.dm2,
            dc = d.dc,
            p45 = P45,
            d3 = d.dm3,
            d4 = d.dm4,
            dc2 = d.dc2,
            stm = self.stream_mul,
            sta = self.stream_add,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derive_vectors_match_lua_prototype() {
        // vectors captured from the Lua prototype (lua5.1):
        // master=8857942328653
        let pc = PoolCrypto::with_params(8857942328653);
        assert_eq!(pc.derive_seed(0), 1107432614);
        assert_eq!(pc.derive_seed(1), 1112801767);
        assert_eq!(pc.derive_seed(42), 1332801921);
        assert_eq!(pc.derive_seed(262143), 1469355741);
        assert_eq!(pc.derive_seed(1048575), 1883210339);
        // first stream bytes for salt=0
        let mut s = pc.derive_seed(0) % P45;
        let bytes: Vec<u8> = (0..8).map(|_| pc.stream_next(&mut s)).collect();
        assert_eq!(bytes, vec![1, 178, 30, 153, 131, 142, 19, 60]);
    }

    #[test]
    fn round_trip() {
        let mut rng = Rng::new(7);
        let (pc, _code) = PoolCrypto::new(&mut rng);
        let cases: Vec<Vec<u8>> = vec![
            vec![],
            b"a".to_vec(),
            b"Tamper Detected!".to_vec(),
            (0u16..=255).map(|v| v as u8).collect(),
            vec![b'x'; 5000],
        ];
        for (i, data) in cases.iter().enumerate() {
            let salt = (i as u64) * 7919 + 13;
            let enc = pc.encrypt(salt, data);
            assert_eq!(pc.decrypt(salt, &enc), *data);
            // wrong salt must not decode (long-enough data only)
            if data.len() >= 8 {
                let bad = pc.decrypt(salt + 1, &enc);
                assert_ne!(bad, *data);
            }
        }
    }
}
