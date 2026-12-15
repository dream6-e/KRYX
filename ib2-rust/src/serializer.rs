//! IronBrew's own bytecode stream (`Serializer.cs`), minus the XOR.
//!
//! Wire layout, per proto, in `ChunkSteps` order:
//!
//! ```text
//! u32  constant count
//!      per constant: u8 mapped-type, then bool | f64 | string(len:u32 + bytes)
//!      [ParameterCount] u8 parameter count, u8 initial VM mode,
//!                       u32 block-mode entry count, then (u32 PC, u8 mode) pairs
//!      [StringTable]   (empty)
//!      [Instructions]  u32 count, then per instruction:
//!                        if InstructionType == Data: u8 1
//!                        else: descriptor u8 = type<<1 | mask<<3 | tagged-arithmetic<<6,
//!                              u16 opcode-vindex, u16 A, then B/Bx/C per type
//!                              (tagged arithmetic stores its per-run operator in A's high byte)
//!      [Functions]     u32 count, then each proto with factorXor=false
//!      [LineInfo]      u32 count + u32 lines (only when PreserveLineInfo)
//! ```
//!
//! Deviations from IronBrew 2.7.0, both requested:
//!   * the `PrimaryXorKey` byte-XOR is gone (the C# version XORs every byte
//!     except the id words, which was the source of its "writeu32 needed the
//!     key twice" bug),
//!   * compression is no longer the Lua-side LZW decoder; the whole stream is
//!     pushed through `compress.rs` and the VM inflates it before parsing.

use crate::chunk::Constant;
use crate::context::ChunkStep;
use crate::ir::{InstrId, IrInstr, Module, ProtoId};
use crate::opcodes::InstructionType;
use crate::vops;

pub struct Serializer<'a> {
    module: &'a Module,
    settings: &'a crate::settings::ObfuscationSettings,
    ctx: &'a crate::context::ObfuscationContext,
    /// resolved virtual opcode ids: (proto, pc) -> vindex within that PC's mode
    vindex: &'a std::collections::HashMap<(ProtoId, usize), i32>,
    /// initial per-prototype mode, serialized beside the parameter count
    proto_modes: &'a [u8],
    /// sparse block-entry mode tags, serialized with the prototype metadata
    mode_transitions: &'a [Vec<(usize, u8)>],
    pub out: Vec<u8>,
}

impl<'a> Serializer<'a> {
    pub fn new(
        module: &'a Module,
        settings: &'a crate::settings::ObfuscationSettings,
        ctx: &'a crate::context::ObfuscationContext,
        vindex: &'a std::collections::HashMap<(ProtoId, usize), i32>,
        proto_modes: &'a [u8],
        mode_transitions: &'a [Vec<(usize, u8)>],
    ) -> Self {
        debug_assert_eq!(proto_modes.len(), module.protos.len());
        debug_assert_eq!(mode_transitions.len(), module.protos.len());
        Serializer {
            module,
            settings,
            ctx,
            vindex,
            proto_modes,
            mode_transitions,
            out: Vec::new(),
        }
    }

    fn u8(&mut self, v: u8) {
        self.out.push(v);
    }
    fn u16(&mut self, v: i32) {
        self.out.extend_from_slice(&(v as u16).to_le_bytes());
    }
    fn u32(&mut self, v: i32) {
        self.out.extend_from_slice(&(v as u32).to_le_bytes());
    }
    fn f64(&mut self, v: f64) {
        self.out.extend_from_slice(&v.to_le_bytes());
    }
    fn bytes(&mut self, v: &[u8]) {
        self.out.extend_from_slice(v);
    }

    fn write_string(&mut self, s: &[u8]) {
        self.u32(s.len() as i32);
        self.bytes(s);
    }

    pub fn serialize(&mut self) -> Vec<u8> {
        self.serialize_proto(self.module.root);
        std::mem::take(&mut self.out)
    }

    fn serialize_proto(&mut self, pid: ProtoId) {
        let p = &self.module.protos[pid];

        self.u32(p.constants.len() as i32);
        for c in &p.constants {
            self.u8(self.ctx.map_constant_type(constant_type_index(c)));
            match c {
                Constant::Nil => {}
                Constant::Bool(b) => self.u8(*b as u8),
                Constant::Number(n) => self.f64(*n),
                Constant::String(s) => self.write_string(s),
            }
        }

        let steps = self.ctx.chunk_steps.clone();
        for step in steps {
            match step {
                ChunkStep::ParameterCount => {
                    self.u8(p.param_count);
                    self.u8(self.proto_modes[pid]);
                    let transition_count = self.mode_transitions[pid].len();
                    self.u32(transition_count as i32);
                    for index in 0..transition_count {
                        let (pc, mode) = self.mode_transitions[pid][index];
                        self.u32(pc as i32);
                        self.u8(mode);
                    }
                }
                ChunkStep::StringTable => {}
                ChunkStep::Instructions => {
                    self.u32(p.code.len() as i32);
                    for (pc, iid) in p.code.iter().enumerate() {
                        self.serialize_instruction(pid, pc, *iid);
                    }
                }
                ChunkStep::Functions => {
                    self.u32(p.children.len() as i32);
                    let children = p.children.clone();
                    for c in children {
                        self.serialize_proto(c);
                    }
                }
                ChunkStep::LineInfo => {
                    if self.settings.preserve_line_info {
                        self.u32(p.code.len() as i32);
                        for iid in &p.code {
                            self.u32(self.module.instrs[*iid].line);
                        }
                    }
                }
                ChunkStep::StepCount => {}
            }
        }
    }

    fn serialize_instruction(&mut self, pid: ProtoId, pc: usize, iid: InstrId) {
        let ins = &self.module.instrs[iid];
        if ins.itype == InstructionType::Data {
            // C# wrote the literal byte 1 and (crucially) never applied the
            // XOR to it; the VM reads the raw word back out of the stream.
            self.u8(1);
            return;
        }

        let descriptor = descriptor_for(ins);
        let opcode = self.opcode_for(pid, pc, iid);
        self.u8(descriptor);
        self.u16(opcode);
        self.u16(ins.a);

        match ins.itype {
            InstructionType::AsBx => {
                let b = ins.b + (1 << 16);
                self.u32(b);
            }
            InstructionType::AsBxC => {
                let b = ins.b + (1 << 16);
                self.u32(b);
                self.u16(ins.c);
            }
            InstructionType::ABC => {
                self.u16(ins.b);
                self.u16(ins.c);
            }
            InstructionType::ABx => {
                self.u32(ins.b);
            }
            InstructionType::Data => unreachable!(),
        }
    }

    /// `cData.WrittenOpcode?.VIndex ?? virtualOpcode.VIndex`
    fn opcode_for(&self, pid: ProtoId, pc: usize, _iid: InstrId) -> i32 {
        self.vindex.get(&(pid, pc)).copied().unwrap_or(-1)
    }
}

fn descriptor_for(ins: &IrInstr) -> u8 {
    let t = itype_code(ins.itype);
    let m = ins.const_mask;
    // `m` is the InstructionConstantMask value (1/2/4), stored at bits 3..5.
    // Reserved bit 6 identifies arithmetic A fields carrying a high-byte tag.
    let semantic = if vops::arithmetic_opcode_index(ins.opcode).is_some() {
        vops::ARITHMETIC_DESCRIPTOR_FLAG
    } else {
        0
    };
    ((t << 1) | ((m & 0x7) << 3) | semantic) as u8
}

pub fn constant_type_index(c: &Constant) -> usize {
    match c {
        Constant::Nil => 0,
        Constant::Bool(_) => 1,
        Constant::Number(_) => 2,
        Constant::String(_) => 3,
    }
}

fn itype_code(t: InstructionType) -> u8 {
    match t {
        InstructionType::ABC => 0,
        InstructionType::ABx => 1,
        InstructionType::AsBx => 2,
        InstructionType::AsBxC => 3,
        InstructionType::Data => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::opcodes::Opcode;

    #[test]
    fn descriptor_marks_tagged_arithmetic_without_overlapping_type_or_mask() {
        let mut add = IrInstr::new(Opcode::Add);
        add.const_mask = 0b110;
        let descriptor = descriptor_for(&add);
        assert_eq!(
            descriptor & vops::ARITHMETIC_DESCRIPTOR_FLAG,
            vops::ARITHMETIC_DESCRIPTOR_FLAG
        );
        assert_eq!(descriptor & 0b0011_1000, 0b0011_0000);

        let plain = descriptor_for(&IrInstr::new(Opcode::Move));
        assert_eq!(plain & vops::ARITHMETIC_DESCRIPTOR_FLAG, 0);
    }
}
