//! Flat IR over an instruction arena. Control flow is expressed with labels
//! instead of raw `sBx` offsets so that passes can insert/remove instructions
//! safely — the equivalent of IronBrew's `Chunk.InstructionMap` (object
//! identity -> index) plus `UpdateRegisters()`, but borrow-checkable.

use crate::chunk::{Constant, Instruction, Proto};
use crate::opcodes::{InstructionType, Opcode};

pub type ProtoId = usize;
pub type InstrId = usize;

/// A branch target. A label with `instr == None` means "past the end of the
/// proto", which Lua bytecode can express and generated code sometimes needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Label(pub u32);

#[derive(Debug, Clone)]
pub struct IrInstr {
    pub opcode: Opcode,
    pub itype: InstructionType,
    pub a: i32,
    pub b: i32,
    pub c: i32,
    /// bitmask of operand slots holding constant-pool indices
    pub const_mask: u8,
    /// jump target for JMP/FORLOOP/FORPREP/paired-tests
    pub target: Option<Label>,
    pub line: i32,
    pub data: u32,
    /// index in the source proto, `u32::MAX` for generated instructions
    pub origin: u32,
}

impl IrInstr {
    pub fn new(opcode: Opcode) -> IrInstr {
        IrInstr {
            opcode,
            itype: opcode.instruction_type(),
            a: 0,
            b: 0,
            c: 0,
            const_mask: 0,
            target: None,
            line: 0,
            data: 0,
            origin: u32::MAX,
        }
    }

    pub fn with(opcode: Opcode, a: i32, b: i32, c: i32) -> IrInstr {
        let mut i = IrInstr::new(opcode);
        i.a = a;
        i.b = b;
        i.c = c;
        i
    }

    /// Does this opcode carry a jump target in `b`?
    pub fn is_jump(&self) -> bool {
        matches!(self.opcode, Opcode::Jmp | Opcode::ForLoop | Opcode::ForPrep)
    }
}

#[derive(Debug, Clone)]
pub struct ProtoIr {
    pub parent: Option<ProtoId>,
    pub code: Vec<InstrId>,
    pub constants: Vec<Constant>,
    pub children: Vec<ProtoId>,
    pub param_count: u8,
    pub vararg: u8,
    pub max_stack: u8,
    pub upvalue_count: u8,
    pub locvars: Vec<crate::chunk::LocalVar>,
    pub upvalues: Vec<Vec<u8>>,
    pub line_defined: i32,
    pub last_line_defined: i32,
    /// upvalue descriptors (`instack`, `idx`) — the `CLOSE` upvalue list
    pub upval_desc: Vec<(bool, i32)>,
    /// true when a slot is a `SETLIST C==0` continuation, not an opcode
    pub is_data: Vec<bool>,
}

impl Default for ProtoIr {
    fn default() -> Self {
        ProtoIr {
            parent: None,
            code: Vec::new(),
            constants: Vec::new(),
            children: Vec::new(),
            param_count: 0,
            vararg: 0,
            max_stack: 2,
            upvalue_count: 0,
            locvars: Vec::new(),
            upvalues: Vec::new(),
            line_defined: 0,
            last_line_defined: 0,
            upval_desc: Vec::new(),
            is_data: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Module {
    pub protos: Vec<ProtoIr>,
    pub instrs: Vec<IrInstr>,
    /// label -> instruction index in the owning proto (None = past the end)
    pub labels: Vec<Option<InstrId>>,
    pub root: ProtoId,
}

impl Module {
    pub fn new_label(&mut self, target: Option<InstrId>) -> Label {
        self.labels.push(target);
        Label((self.labels.len() - 1) as u32)
    }

    pub fn resolve(&self, l: Label) -> Option<InstrId> {
        self.labels[l.0 as usize]
    }

    /// Build from a `luac` chunk.
    pub fn from_proto(root: &Proto) -> Module {
        let mut m = Module::default();
        m.root = m.add_proto(root, None);
        m
    }

    fn add_proto(&mut self, src: &Proto, parent: Option<ProtoId>) -> ProtoId {
        let pid = self.protos.len();
        self.protos.push(ProtoIr {
            parent,
            line_defined: src.line_defined,
            last_line_defined: src.last_line_defined,
            param_count: src.param_count,
            vararg: src.is_vararg,
            max_stack: src.max_stack,
            upvalue_count: src.upvalue_count,
            upvalues: src.upvalues.clone(),
            upval_desc: src.upval_desc.clone(),
            locvars: src.locvars.clone(),
            constants: src.constants.clone(),
            ..Default::default()
        });

        let base = self.instrs.len();
        for (pc, ins) in src.code.iter().enumerate() {
            let mut ir = IrInstr::new(ins.opcode);
            ir.itype = ins.itype;
            ir.a = ins.a;
            ir.b = ins.b;
            ir.c = ins.c;
            ir.const_mask = ins.const_mask;
            ir.line = ins.line;
            ir.data = ins.data;
            ir.origin = pc as u32;
            self.instrs.push(ir);
        }
        let n = src.code.len();
        let code: Vec<InstrId> = (base..base + n).collect();
        let is_data: Vec<bool> = src
            .code
            .iter()
            .map(|i| i.itype == InstructionType::Data)
            .collect();

        // jump targets -> labels
        for (pc, ins) in src.code.iter().enumerate() {
            if ins.opcode.is_jump() {
                let t = pc as i64 + 1 + ins.b as i64;
                let target = if t >= 0 && (t as usize) < n {
                    Some(code[t as usize])
                } else {
                    None
                };
                let label = self.new_label(target);
                self.instrs[code[pc]].target = Some(label);
            }
        }

        let children: Vec<ProtoId> = src.protos.iter().map(|c| self.add_proto(c, Some(pid))).collect();

        let p = &mut self.protos[pid];
        p.code = code;
        p.children = children;
        p.is_data = is_data;
        pid
    }

    /// Back to a `Proto` tree with `sBx` offsets recomputed from labels.
    pub fn to_proto(&self, pid: ProtoId) -> Proto {
        let p = &self.protos[pid];
        // pc of each instruction, for label -> relative offset
        let mut pos: std::collections::HashMap<InstrId, usize> =
            std::collections::HashMap::with_capacity(p.code.len());
        for (i, iid) in p.code.iter().enumerate() {
            pos.insert(*iid, i);
        }
        let n = p.code.len();
        let code: Vec<Instruction> = p
            .code
            .iter()
            .enumerate()
            .map(|(pc, iid)| {
                let ir = &self.instrs[*iid];
                let mut ins = Instruction::new(ir.opcode);
                ins.itype = ir.itype;
                ins.a = ir.a;
                ins.b = ir.b;
                ins.c = ir.c;
                ins.line = ir.line;
                ins.data = ir.data;
                ins.const_mask = ir.const_mask;
                if ir.opcode.is_jump() {
                    let target_pos = match ir.target {
                        Some(l) => self.resolve(l).and_then(|t| pos.get(&t).copied()),
                        None => None,
                    };
                    let t = target_pos.unwrap_or(n);
                    ins.b = t as i32 - pc as i32 - 1;
                }
                ins
            })
            .collect();
        Proto {
            name: Vec::new(),
            line_defined: p.line_defined,
            last_line_defined: p.last_line_defined,
            upvalue_count: p.upvalue_count,
            param_count: p.param_count,
            is_vararg: p.vararg,
            max_stack: p.max_stack,
            code,
            constants: p.constants.clone(),
            protos: p.children.iter().map(|c| self.to_proto(*c)).collect(),
            locvars: p.locvars.clone(),
            upvalues: p.upvalues.clone(),
            upval_desc: p.upval_desc.clone(),
        }
    }

    pub fn to_chunk(&self) -> Proto {
        self.to_proto(self.root)
    }

    /// Number of protos in the tree.
    pub fn proto_count(&self) -> usize {
        self.protos.len()
    }

    pub fn instr(&self, iid: InstrId) -> &IrInstr {
        &self.instrs[iid]
    }
}

/// Convenience: opcode of an instruction id.
pub fn opcode_of(m: &Module, iid: InstrId) -> Opcode {
    m.instrs[iid].opcode
}

/// A readable listing, handy when diffing against the C# implementation.
pub fn disassemble(m: &Module, pid: ProtoId) -> String {
    let mut out = String::new();
    dump(m, pid, 0, &mut out);
    out
}

fn dump(m: &Module, pid: ProtoId, depth: usize, out: &mut String) {
    let p = &m.protos[pid];
    let ind = "  ".repeat(depth);
    out.push_str(&format!(
        "{ind}proto #{pid}: params={} vararg={} stack={} upvals={} consts={} protos={}\n",
        p.param_count,
        p.vararg,
        p.max_stack,
        p.upvalue_count,
        p.constants.len(),
        p.children.len()
    ));
    for (pc, iid) in p.code.iter().enumerate() {
        let i = &m.instrs[*iid];
        out.push_str(&format!(
            "{ind}  [{pc:03}] {:<11} A={:<3} B={:<6} C={:<3}",
            i.opcode.name(),
            i.a,
            i.b,
            i.c
        ));
        if let Some(l) = i.target {
            match m.resolve(l) {
                Some(t) => {
                    if let Some(tp) = p.code.iter().position(|x| *x == t) {
                        out.push_str(&format!(" -> [{tp:03}]"));
                    } else {
                        out.push_str(" -> <label>");
                    }
                }
                None => out.push_str(" -> <end>"),
            }
        }
        out.push('\n');
    }
    for c in &p.children {
        dump(m, *c, depth + 1, out);
    }
}
