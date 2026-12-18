// choose instruction encoding and metadata keys per vm. compiler ir stays semantic.

use std::collections::{HashMap, HashSet};

use crate::rng::Rng;

use super::opcodes::{Op, ALL};
use super::{Arg, Ins};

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
    // operand index (1..4) -> instruction slot (2..5)
    pub operands: [usize; 4],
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
        let mut operands = [2usize, 3, 4, 5];
        rng.shuffle(&mut operands);
        let mut used = HashSet::new();
        let mut key = |rng: &mut Rng| loop {
            let k = rng.range(1024, 16777215);
            if used.insert(k) {
                return k;
            }
        };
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
            operands,
            fields,
            count_key,
            line_base,
            alpha,
        }
    }

    // returns (slot, operand) pairs, slot 1 is the randomized opcode id
    pub fn encode(&self, ins: &Ins) -> Vec<(usize, Arg)> {
        let mut out = vec![(1usize, Arg::N(self.ids[&ins.op]))];
        for (i, arg) in ins.args.iter().enumerate() {
            let slot = self.operands[i];
            out.push((slot, arg.clone()));
        }
        out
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
        assert_eq!(a.operands, b.operands);
        assert_eq!(a.fields, b.fields);
        assert_eq!(a.count_key, b.count_key);
        assert_eq!(a.line_base, b.line_base);
        assert!(a.line_base > ALL.len() as i64);
        let mut ids: Vec<i64> = a.ids.values().copied().collect();
        ids.sort();
        assert_eq!(ids, (1..=ALL.len() as i64).collect::<Vec<_>>());
        let mut slots = a.operands.to_vec();
        slots.sort();
        assert_eq!(slots, vec![2, 3, 4, 5]);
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

    #[test]
    fn encode_places_operands_in_slots() {
        let layout = Layout::new(&mut Rng::new(7));
        let ins = Ins::new(Op::Load, vec![Arg::N(4), Arg::N(9)]);
        let encoded = layout.encode(&ins);
        assert_eq!(encoded[0], (1, Arg::N(layout.ids[&Op::Load])));
        assert_eq!(encoded[1], (layout.operands[0], Arg::N(4)));
        assert_eq!(encoded[2], (layout.operands[1], Arg::N(9)));
    }
}
