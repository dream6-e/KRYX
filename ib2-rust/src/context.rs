//! `ObfuscationContext`: the random decisions made once per obfuscation run.

use crate::ir::Module;
use crate::rng::DotNetRandom;
use crate::vops::OpDef;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ChunkStep {
    ParameterCount,
    StringTable,
    Instructions,
    Functions,
    LineInfo,
    StepCount,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum InstructionStep1 {
    Type,
    A,
    B,
    C,
    StepCount,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum InstructionStep2 {
    Op,
    Bx,
    D,
    StepCount,
}

pub struct ObfuscationContext {
    pub chunk_steps: Vec<ChunkStep>,
    pub instruction_steps1: Vec<InstructionStep1>,
    pub instruction_steps2: Vec<InstructionStep2>,
    /// 4-entry permutation mapping constant *type* ids onto the wire
    pub constant_mapping: [u8; 4],
    /// per-source-opcode -> the virtual opcode that claims it
    pub instruction_mapping: Vec<Option<&'static OpDef>>,
    pub primary_xor_key: u8,
    pub ixor_key1: u8,
    pub ixor_key2: u8,
}

impl ObfuscationContext {
    pub fn new(_module: &Module, rng: &mut DotNetRandom) -> Self {
        let mut chunk_steps = [
            ChunkStep::ParameterCount,
            ChunkStep::StringTable,
            ChunkStep::Instructions,
            ChunkStep::Functions,
            ChunkStep::LineInfo,
        ];
        crate::rng::shuffle(rng, &mut chunk_steps);

        let mut steps1 = [
            InstructionStep1::Type,
            InstructionStep1::A,
            InstructionStep1::B,
            InstructionStep1::C,
        ];
        crate::rng::shuffle(rng, &mut steps1);

        let mut steps2 = [InstructionStep2::Op, InstructionStep2::Bx, InstructionStep2::D];
        crate::rng::shuffle(rng, &mut steps2);

        // C# built `Enumerable.Range(0, 4)` and looked entries up by
        // `ConstantMapping[(int) type]`, so this is a permutation of the type
        // ids, *not* a value remap.
        let mut constant_mapping = [0u8, 1, 2, 3];
        crate::rng::shuffle(rng, &mut constant_mapping);

        ObfuscationContext {
            chunk_steps: chunk_steps.to_vec(),
            instruction_steps1: steps1.to_vec(),
            instruction_steps2: steps2.to_vec(),
            constant_mapping,
            // NOTE: filled in by `vmgen` once the virtual opcode set is known.
            instruction_mapping: vec![None; crate::opcodes::ALL_OPCODES.len()],
            primary_xor_key: rng.next(256) as u8,
            ixor_key1: rng.next(256) as u8,
            ixor_key2: rng.next(256) as u8,
        }
    }

    /// `ConstantMapping[(int) c.Type]` — the id written to the wire.
    pub fn map_constant_type(&self, type_id: usize) -> u8 {
        self.constant_mapping[type_id]
    }
}
