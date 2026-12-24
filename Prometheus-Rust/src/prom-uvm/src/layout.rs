//! Per-build parameter bundle (PLAN §5.3, §6.4, §7.4).
//!
//! One `Layout` is the single source of truth shared by the container
//! writer (`encoder`), the VM-body generator (`runtime`) and the manual
//! bench assembly: opcode wire-id permutation, segment-count offsets and
//! SoA column keys are all drawn from it, so encoder/decoder/runtime can
//! never drift apart for a given seed (risk R1).
//!
//! The RNG is a self-contained SplitMix64 stream owned by prom-uvm; it does
//! not borrow `prom-core`'s pipeline seed stream (PLAN §10.1: each side uses
//! its own seed stream). Same seed + same input => identical layout.

use crate::opcode::{Op, ALL};

/// SplitMix64: small, seedable, dependency-free PRNG for layout drawing.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        // Mix the seed once so seeds 0/1/2 produce unrelated streams.
        Rng(seed.wrapping_add(0x9E37_79B9_7F4A_7C15))
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Value in `0..bound` (bound must be > 0). Modulo bias is acceptable
    /// here: the layout only needs unpredictability across seeds, not
    /// cryptographic uniformity.
    pub fn below(&mut self, bound: u64) -> u64 {
        debug_assert!(bound > 0);
        self.next_u64() % bound
    }
}

/// Sparse wire-id space (vm.lua §6 form): real and decoy ids are
/// drawn distinct from `1..=WIRE_SPACE_MAX`.
pub const WIRE_SPACE_MAX: u32 = 152;
/// Number of decoy (never-emitted) fragment leaves in the dispatch
/// tree, on top of the 42 real ops (64 leaves total, as in vm.lua).
pub const DECOY_WIRES: usize = 22;

/// Everything randomized per build that encoder and runtime must agree on.
#[derive(Clone, Debug)]
pub struct Layout {
    pub seed: u64,
    /// semantic op index (`op as usize - 1`) -> wire opcode id drawn
    /// from the sparse space `1..=WIRE_SPACE_MAX`.
    wire_of_semantic: [u8; ALL.len()],
    /// Decoy wire ids (dispatch-tree fragment leaves the compiler
    /// never emits), drawn from the same sparse space, disjoint
    /// from every semantic op's wire id.
    pub decoy_wires: [u32; DECOY_WIRES],
    /// segment-count offsets added on write, subtracted on read (PLAN §6.5).
    pub off_child: u32,
    pub off_const: u32,
    pub off_instr: u32,
    /// SoA column keys in the decoded proto table (PLAN §6.1/§6.2):
    /// large distinct numbers, never small positional ids.
    pub col_op: i32,
    pub col_a: i32,
    pub col_b: i32,
    pub col_c: i32,
    pub col_consts: i32,
    pub col_children: i32,
    pub col_meta: i32,
    /// Container v2 (phase 3) hardening seeds, drawn last so existing
    /// bundles are unchanged for a given seed: xorshift instruction
    /// seed material, string XOR keystream base, jump-permutation base.
    /// Per-proto/per-const variation mixes the replay index in (encoder.rs).
    pub mask_seed: u32,
    pub str_seed: u32,
    pub jump_seed: u32,
    /// v5: base seed for the non-string constant ciphers (per-type
    /// domain separation by pool index; see encoder.rs).
    pub num_seed: u32,
}

impl Layout {
    pub fn from_seed(seed: u64) -> Layout {
        let mut rng = Rng::new(seed);

        // Sparse wire space (vm.lua §6 form): shuffle 1..=152, the
        // first ALL.len() values are the semantic ops' wire ids (in
        // shuffled order), the next DECOY_WIRES are decoy leaves the
        // compiler never emits; the rest stays unused gaps.
        let mut space: Vec<u32> = (1..=WIRE_SPACE_MAX).collect();
        for i in (1..space.len()).rev() {
            let j = rng.below((i as u64) + 1) as usize;
            space.swap(i, j);
        }
        let mut wire = [0u8; ALL.len()];
        for (i, w) in wire.iter_mut().enumerate() {
            *w = space[i] as u8;
        }
        let mut decoy_wires = [0u32; DECOY_WIRES];
        decoy_wires.copy_from_slice(&space[ALL.len()..ALL.len() + DECOY_WIRES]);

        // Distinct count offsets in 1..=1_000_000.
        let mut offs = [0u32; 3];
        for i in 0..offs.len() {
            loop {
                let v = 1 + (rng.below(1_000_000) as u32);
                if !offs[..i].contains(&v) {
                    offs[i] = v;
                    break;
                }
            }
        }

        // Distinct column keys, comfortably above any register/const index.
        let mut cols = [0i32; 7];
        for i in 0..cols.len() {
            loop {
                let v = 100_003 + (rng.below(1_900_000_000) as i32);
                if !cols[..i].contains(&v) {
                    cols[i] = v;
                    break;
                }
            }
        }

        // v2 hardening seeds, drawn after the v1 bundle so seeds keep
        // their v1 wire ids/offsets/columns (append-only extension).
        let mask_seed = rng.next_u64() as u32;
        let str_seed = rng.next_u64() as u32;
        let jump_seed = rng.next_u64() as u32;
        let num_seed = rng.next_u64() as u32;

        Layout {
            seed,
            wire_of_semantic: wire,
            decoy_wires,
            off_child: offs[0],
            off_const: offs[1],
            off_instr: offs[2],
            col_op: cols[0],
            col_a: cols[1],
            col_b: cols[2],
            col_c: cols[3],
            col_consts: cols[4],
            col_children: cols[5],
            col_meta: cols[6],
            mask_seed,
            str_seed,
            jump_seed,
            num_seed,
        }
    }

    /// Wire opcode id for a semantic op (what the container stores).
    pub fn wire_id(&self, op: Op) -> u32 {
        self.wire_of_semantic[op as usize - 1] as u32
    }

    /// Inverse of `wire_id`; `None` for ids outside the permutation (bad opcode).
    pub fn semantic(&self, wire: u32) -> Option<Op> {
        if wire == 0 {
            return None;
        }
        let pos = self
            .wire_of_semantic
            .iter()
            .position(|&w| w as u32 == wire)?;
        Some(ALL[pos])
    }

    /// Build-time invariant check (PLAN §6.4): wire ids (real and
    /// decoy) are distinct draws from the sparse space, column keys
    /// distinct, count offsets distinct. Encoder and runtime call
    /// sites assert this once per build.
    pub fn assert_invariants(&self) -> Result<(), String> {
        let mut seen = [false; (WIRE_SPACE_MAX + 1) as usize];
        for w in self
            .wire_of_semantic
            .iter()
            .map(|&w| w as u32)
            .chain(self.decoy_wires.iter().copied())
        {
            let w = w as usize;
            if w == 0 || w > WIRE_SPACE_MAX as usize || seen[w] {
                return Err("prom-uvm layout: wire ids are not distinct sparse draws".into());
            }
            seen[w] = true;
        }
        let cols = [
            self.col_op,
            self.col_a,
            self.col_b,
            self.col_c,
            self.col_consts,
            self.col_children,
            self.col_meta,
        ];
        for i in 0..cols.len() {
            for j in (i + 1)..cols.len() {
                if cols[i] == cols[j] {
                    return Err("prom-uvm layout: duplicate SoA column key".into());
                }
            }
        }
        let offs = [self.off_child, self.off_const, self.off_instr];
        for i in 0..offs.len() {
            for j in (i + 1)..offs.len() {
                if offs[i] == offs[j] {
                    return Err("prom-uvm layout: duplicate count offset".into());
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_is_deterministic_per_seed() {
        let a = Layout::from_seed(7);
        let b = Layout::from_seed(7);
        assert_eq!(a.wire_id(Op::Add), b.wire_id(Op::Add));
        assert_eq!(a.col_op, b.col_op);
        assert_eq!(a.off_const, b.off_const);
    }

    #[test]
    fn wire_ids_round_trip() {
        let l = Layout::from_seed(99);
        l.assert_invariants().unwrap();
        for op in ALL {
            assert_eq!(l.semantic(l.wire_id(op)), Some(op));
        }
        assert_eq!(l.semantic(0), None);
        assert_eq!(l.semantic(WIRE_SPACE_MAX + 1), None);
        assert_eq!(l.semantic(l.decoy_wires[0]), None);
    }

    #[test]
    fn different_seeds_draw_different_bundles() {
        let a = Layout::from_seed(1);
        let b = Layout::from_seed(2);
        assert_ne!(a.col_op, b.col_op);
        assert_ne!(a.off_const, b.off_const);
    }
}
