// choose instruction encoding and metadata keys per vm. compiler ir stays semantic.

use std::collections::{HashMap, HashSet};

use crate::rng::Rng;

use super::opcodes::{Op, ALL};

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
}

pub const ALPHABET: &[u8; 64] =
    b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz+/";

pub struct Layout {
    pub ids: HashMap<Op, i64>,
    /// column keys of the SoA code table: opcode, operands A..D
    pub columns: [i64; 5],
    pub fields: Fields,
    pub count_key: i64,
    /// First line number that can be folded into an operand (kept in sync with
    /// upstream V1.1, which stores `-(v + line_base * line)` in slot 1).
    pub line_base: i64,
    // keyed digit alphabet for the packed code text
    pub alpha: String,
}

impl Layout {
    pub fn new(rng: &mut Rng) -> Layout {
        let mut shuffled: Vec<i64> = (1..=ALL.len() as i64).collect();
        rng.shuffle(&mut shuffled);
        let mut ids = HashMap::new();
        for (i, op) in ALL.iter().enumerate() {
            ids.insert(*op, shuffled[i]);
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
        };
        // keyed digit alphabet: a permutation of the 64 symbols
        let mut symbols: Vec<u8> = ALPHABET.to_vec();
        rng.shuffle(&mut symbols);
        let alpha = String::from_utf8(symbols).unwrap();
        // counted tuples also contain positive array indices, keep metadata negative
        let count_key = -rng.range(1024, 16777215);
        let line_base = ALL.len() as i64 + 1;
        Layout {
            ids,
            columns,
            fields,
            count_key,
            line_base,
            alpha,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    #[test]
    fn layout_is_seeded_and_permutes_ids() {
        let a = Layout::new(&mut Rng::new(1234));
        let b = Layout::new(&mut Rng::new(1234));
        for op in ALL {
            assert_eq!(a.ids[&op], b.ids[&op]);
        }
        assert_eq!(a.columns, b.columns);
        assert_eq!(a.fields, b.fields);
        assert_eq!(a.count_key, b.count_key);
        assert_eq!(a.line_base, b.line_base);
        assert!(a.line_base > ALL.len() as i64);
        let mut ids: Vec<i64> = a.ids.values().copied().collect();
        ids.sort();
        assert_eq!(ids, (1..=ALL.len() as i64).collect::<Vec<_>>());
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
        ];
        let unique: std::collections::HashSet<i64> = field_keys.iter().copied().collect();
        assert_eq!(unique.len(), field_keys.len());
        assert!(a.count_key < 0);
        // a different seed permutes the opcode ids differently
        let c = Layout::new(&mut Rng::new(9876));
        assert_ne!(a.ids, c.ids);
        assert_eq!(ALL.len(), 64);
    }

}
