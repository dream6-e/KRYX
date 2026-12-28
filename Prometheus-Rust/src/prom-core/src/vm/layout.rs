// choose instruction encoding and metadata keys per vm. compiler ir stays semantic.

use std::collections::{HashMap, HashSet};

use crate::rng::Rng;

use super::opcodes::{Op, ALL};

const OPCODE_ID_MIN: i64 = 100_000;
const OPCODE_ID_MAX: i64 = 1_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fields {
    pub code: i64,
    pub constants: i64,
    pub captures: i64,
    pub params: i64,
    pub vararg: i64,
    pub max_register: i64,
    pub children: i64,
    pub name: i64,
    pub line: i64,
    pub iline: i64,
    pub meta: i64,
    pub jump_map: i64,
}

pub const ALPHABET: &[u8; 64] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz+/";

pub struct Layout {
    pub ids: HashMap<Op, i64>,
    /// column keys of the SoA code table: opcode, operands A..D
    pub columns: [i64; 5],
    pub fields: Fields,
    pub count_key: i64,
    /// Radix above every opcode ID; also used to fold line numbers into opcodes.
    pub line_base: i64,
    /// Affine mask for threshold literals in the dispatch tree:
    /// enc(x) = (mask_mul * x + mask_add) % line_base, inverted by mask_inv.
    /// Generated per build so the mask table contents are seed-dependent.
    pub mask_mul: i64,
    pub mask_add: i64,
    pub mask_inv: i64,
    // keyed digit alphabet for the packed code text
    pub alpha: String,
}

impl Layout {
    pub fn new(rng: &mut Rng) -> Layout {
        let mut ids = HashMap::new();
        let mut opcode_ids = HashSet::new();
        for op in ALL.iter() {
            let id = loop {
                let candidate = rng.range(OPCODE_ID_MIN, OPCODE_ID_MAX);
                if opcode_ids.insert(candidate) {
                    break candidate;
                }
            };
            ids.insert(*op, id);
        }
        let mut used = HashSet::new();
        let mut key = |rng: &mut Rng| loop {
            let k = rng.range(1024, 16777215);
            if used.insert(k) {
                return k;
            }
        };
        let mut columns = [0i64; 5];
        for c in columns.iter_mut() {
            *c = key(rng);
        }
        let fields = Fields {
            code: key(rng),
            constants: key(rng),
            captures: key(rng),
            params: key(rng),
            vararg: key(rng),
            max_register: key(rng),
            children: key(rng),
            name: key(rng),
            line: key(rng),
            iline: key(rng),
            meta: key(rng),
            jump_map: key(rng),
        };
        // keyed digit alphabet: a permutation of the 64 symbols
        let mut symbols: Vec<u8> = ALPHABET.to_vec();
        rng.shuffle(&mut symbols);
        let alpha = String::from_utf8(symbols).unwrap();
        // counted tuples also contain positive array indices, keep metadata negative
        let count_key = -rng.range(1024, 16777215);
        let line_base = ids.values().copied().max().expect("VM opcode IDs") + 1;
        let mask_mul = loop {
            let a = rng.range(1, line_base);
            if a > 1 && gcd(a, line_base) == 1 {
                break a;
            }
        };
        let mask_add = rng.range(0, line_base);
        let mask_inv = modinv(mask_mul, line_base);
        Layout {
            ids,
            columns,
            fields,
            count_key,
            line_base,
            mask_mul,
            mask_add,
            mask_inv,
            alpha,
        }
    }

    /// Mask an opcode threshold id for storage in the runtime mask table.
    pub fn mask_enc(&self, id: i64) -> i64 {
        (self.mask_mul * id + self.mask_add) % self.line_base
    }
}

fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        let t = b;
        b = a % b;
        a = t;
    }
    a.abs()
}

fn modinv(a: i64, m: i64) -> i64 {
    // extended Euclid; a and m are below 1e6 so i128 intermediates are ample
    let (mut old_r, mut r) = (a, m);
    let (mut old_s, mut s) = (1i128, 0i128);
    while r != 0 {
        let q = old_r / r;
        let t = r;
        r = old_r - q * r;
        old_r = t;
        let t2 = s;
        s = old_s - q as i128 * s;
        old_s = t2;
    }
    debug_assert_eq!(old_r, 1);
    let inv = old_s % m as i128;
    (if inv < 0 { inv + m as i128 } else { inv }) as i64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    #[test]
    fn layout_is_seeded_and_randomizes_large_ids() {
        let a = Layout::new(&mut Rng::new(1234));
        let b = Layout::new(&mut Rng::new(1234));
        for op in ALL {
            assert_eq!(a.ids[&op], b.ids[&op]);
        }
        assert_eq!(a.columns, b.columns);
        assert_eq!(a.fields, b.fields);
        assert_eq!(a.count_key, b.count_key);
        assert_eq!(a.line_base, b.line_base);
        let mut ids: Vec<i64> = a.ids.values().copied().collect();
        ids.sort();
        assert_eq!(ids.len(), ALL.len());
        assert!(ids
            .iter()
            .all(|id| (OPCODE_ID_MIN..=OPCODE_ID_MAX).contains(id)));
        assert!(ids.windows(2).all(|pair| pair[0] < pair[1]));
        assert_eq!(a.line_base, ids[ids.len() - 1] + 1);
        let unique: std::collections::HashSet<i64> = a.columns.iter().copied().collect();
        assert_eq!(unique.len(), a.columns.len());
        let field_keys = [
            a.fields.meta,
            a.fields.code,
            a.fields.constants,
            a.fields.captures,
            a.fields.params,
            a.fields.vararg,
            a.fields.max_register,
            a.fields.children,
            a.fields.name,
            a.fields.line,
            a.fields.iline,
            a.fields.jump_map,
        ];
        let unique: std::collections::HashSet<i64> = field_keys.iter().copied().collect();
        assert_eq!(unique.len(), field_keys.len());
        assert!(a.count_key < 0);
        // a different seed assigns different opcode ids
        let c = Layout::new(&mut Rng::new(9876));
        assert_ne!(a.ids, c.ids);
        assert_eq!(ALL.len(), 76);
    }
}
