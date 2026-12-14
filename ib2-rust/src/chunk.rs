//! Byte-accurate Lua 5.1 chunk (luac) reader and writer.
//!
//! The obfuscator has to speak the real Lua 5.1 binary format on the way in;
//! the way out is IronBrew's own format (see `serializer.rs`).

use crate::opcodes::{InstructionType, Opcode};

#[derive(Debug, Clone, PartialEq)]
pub enum Constant {
    Nil,
    Bool(bool),
    Number(f64),
    String(Vec<u8>),
}

impl Constant {
    pub fn as_str(&self) -> Option<&[u8]> {
        match self {
            Constant::String(s) => Some(s),
            _ => None,
        }
    }
    pub fn type_id(&self) -> u8 {
        match self {
            Constant::Nil => 0,
            Constant::Bool(_) => 1,
            Constant::Number(_) => 3,
            Constant::String(_) => 4,
        }
    }
}

/// A decoded Lua 5.1 instruction. `pc` is not stored: instructions live in a
/// `Proto` and their position *is* the program counter.
#[derive(Debug, Clone, PartialEq)]
pub struct Instruction {
    pub opcode: Opcode,
    pub itype: InstructionType,
    pub a: i32,
    pub b: i32,
    pub c: i32,
    /// raw 32-bit word as read from the file (needed for SETLIST continuations)
    pub data: u32,
    pub line: i32,
    /// operand indices that carry a constant-pool reference
    pub const_mask: u8,
}

impl Instruction {
    pub fn new(opcode: Opcode) -> Instruction {
        Instruction {
            opcode,
            itype: opcode.instruction_type(),
            a: 0,
            b: 0,
            c: 0,
            data: 0,
            line: 0,
            const_mask: 0,
        }
    }

    pub fn with(opcode: Opcode, a: i32, b: i32, c: i32) -> Instruction {
        let mut i = Instruction::new(opcode);
        i.a = a;
        i.b = b;
        i.c = c;
        i
    }

    /// Repack into a Lua 5.1 32-bit word (used for the `data` field and for
    /// vanilla round-trip checks).
    pub fn pack(&self) -> u32 {
        let op = self.opcode as u32;
        let a = (self.a as u32) & 0xFF;
        match self.itype {
            InstructionType::ABC => {
                op | (a << 6) | (((self.c as u32) & 0x1FF) << 14) | (((self.b as u32) & 0x1FF) << 23)
            }
            InstructionType::ABx => op | (a << 6) | (((self.b as u32) & 0x3FFFF) << 14),
            InstructionType::AsBx => {
                let bx = ((self.b as i64) + 131071) as u32;
                op | (a << 6) | ((bx & 0x3FFFF) << 14)
            }
            InstructionType::AsBxC | InstructionType::Data => self.data,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LocalVar {
    pub name: Vec<u8>,
    pub start_pc: i32,
    pub end_pc: i32,
}

#[derive(Debug, Clone, Default)]
pub struct Proto {
    /// `upvalues[i] = (instack, idx)` (Lua 5.1 `Upvaldesc`)
    pub upval_desc: Vec<(bool, i32)>,
    pub name: Vec<u8>,
    pub line_defined: i32,
    pub last_line_defined: i32,
    pub upvalue_count: u8,
    pub param_count: u8,
    pub is_vararg: u8,
    pub max_stack: u8,
    pub code: Vec<Instruction>,
    pub constants: Vec<Constant>,
    pub protos: Vec<Proto>,
    pub locvars: Vec<LocalVar>,
    pub upvalues: Vec<Vec<u8>>,
}

#[derive(Debug)]
pub enum ChunkError {
    Eof,
    BadHeader,
    BadVersion(u8),
    Unsupported(&'static str),
    BadOpcode(u8),
    Io(String),
}

impl std::fmt::Display for ChunkError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ChunkError::Eof => write!(f, "unexpected end of chunk"),
            ChunkError::BadHeader => write!(f, "invalid luac header"),
            ChunkError::BadVersion(v) => write!(f, "unsupported Lua version byte 0x{v:02X}"),
            ChunkError::Unsupported(s) => write!(f, "unsupported: {s}"),
            ChunkError::BadOpcode(o) => write!(f, "invalid opcode {o}"),
            ChunkError::Io(s) => write!(f, "io error: {s}"),
        }
    }
}

impl std::error::Error for ChunkError {}

pub struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
    pub big_endian: bool,
    pub sizeof_int: usize,
    pub sizeof_size_t: usize,
    pub sizeof_instruction: usize,
    pub sizeof_number: usize,
    pub sizeof_integer: usize,
    /// Lua 5.1 writes `size_t` for string lengths but the C# IronBrew
    /// deserializer writes a 32-bit int, so keep both knobs explicit.
    pub extern_string_len: bool,
}

impl<'a> Reader<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        Reader {
            buf,
            pos: 0,
            big_endian: false,
            sizeof_int: 4,
            sizeof_size_t: 4,
            sizeof_instruction: 4,
            sizeof_number: 8,
            sizeof_integer: 8,
            extern_string_len: false,
        }
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], ChunkError> {
        if self.pos + n > self.buf.len() {
            eprintln!("[chunk] eof at pos {} (need {} more, have {})", self.pos, n, self.buf.len().saturating_sub(self.pos));
            return Err(ChunkError::Eof);
        }
        let s = &self.buf[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }

    fn u8(&mut self) -> Result<u8, ChunkError> {
        Ok(self.take(1)?[0])
    }

    fn int(&mut self) -> Result<i32, ChunkError> {
        let n = self.sizeof_int;
        let raw = self.take(n)?;
        let mut tmp = [0u8; 8];
        if self.big_endian {
            for (i, b) in raw.iter().rev().enumerate() {
                tmp[i] = *b;
            }
        } else {
            tmp[..n].copy_from_slice(raw);
        }
        Ok(i32::from_le_bytes([tmp[0], tmp[1], tmp[2], tmp[3]]))
    }

    #[allow(dead_code)] // kept next to `string()` for 32-bit chunk readers
    fn size_t(&mut self) -> Result<u64, ChunkError> {
        let n = self.sizeof_size_t;
        let raw = self.take(n)?;
        let mut v: u64 = 0;
        if self.big_endian {
            for b in raw.iter() {
                v = (v << 8) | *b as u64;
            }
        } else {
            for (i, b) in raw.iter().enumerate() {
                v |= (*b as u64) << (8 * i);
            }
        }
        Ok(v)
    }

    fn number(&mut self) -> Result<f64, ChunkError> {
        if self.sizeof_number != 8 {
            return Err(ChunkError::Unsupported("non-double number type"));
        }
        let raw = self.take(8)?;
        let mut bytes = [0u8; 8];
        if self.big_endian {
            for (i, b) in raw.iter().rev().enumerate() {
                bytes[i] = *b;
            }
        } else {
            bytes.copy_from_slice(raw);
        }
        Ok(f64::from_le_bytes(bytes))
    }

    /// Lua's `LoadString`: size_t length including trailing NUL, may be 0.
    fn string(&mut self) -> Result<Vec<u8>, ChunkError> {
        let n = if self.extern_string_len {
            let raw = self.take(8)?;
            let mut tmp = [0u8; 8];
            tmp.copy_from_slice(raw);
            if self.big_endian { u64::from_be_bytes(tmp) } else { u64::from_le_bytes(tmp) }
        } else {
            let raw = self.take(4)?;
            let mut tmp = [0u8; 4];
            tmp.copy_from_slice(raw);
            if self.big_endian { u32::from_be_bytes(tmp) as u64 } else { u32::from_le_bytes(tmp) as u64 }
        } as usize;
        if n == 0 {
            return Ok(Vec::new());
        }
        let raw = self.take(n)?;
        Ok(raw[..n - 1].to_vec())
    }
}

/// Read a whole Lua 5.1 chunk file (what `luac -o` produces).
pub fn read_chunk(buf: &[u8]) -> Result<Proto, ChunkError> {
    let mut r = Reader::new(buf);
    let sig = r.take(4)?;
    if sig != [0x1B, b'L', b'u', b'a'] {
        return Err(ChunkError::BadHeader);
    }
    let version = r.u8()?;
    if version != 0x51 {
        return Err(ChunkError::BadVersion(version));
    }
    let _format = r.u8()?;
    // Lua writes `*(char*)&x` for a little-endian int x=1, i.e. the byte is 1
    // for little-endian and 0 for big-endian (same test as IronBrew's
    // `_bigEndian = ReadByte() == 0`).
    r.big_endian = r.u8()? == 0;
    r.sizeof_int = r.u8()? as usize;
    r.sizeof_size_t = r.u8()? as usize;
    r.sizeof_instruction = r.u8()? as usize;
    r.sizeof_number = r.u8()? as usize;
    let _integral = r.u8()?;
    // Lua 5.1 in luaconf.h has `#define LUAI_BITSINT 32` and `int` = 4,
    // `size_t` = 8 on 64-bit builds. dumps use sizeof(size_t) for strings.
    r.extern_string_len = r.sizeof_size_t == 8;
    if r.sizeof_int != 4 || r.sizeof_instruction != 4 || (r.sizeof_size_t != 4 && r.sizeof_size_t != 8) {
        return Err(ChunkError::Unsupported("sizeof_int/size_t/instruction mismatch"));
    }
    read_proto(&mut r)
}

/// Rebuild `upval_desc` the way Lua's parser produced it: pseudo-instructions
/// inside `OP_CLOSURE` are `OP_MOVE` for "capture this register" and
/// `OP_GETUPVAL` for "capture this context slot".
fn derive_upvals(p: &mut Proto) {
    if p.upvalue_count == 0 {
        return;
    }
    for (pc, ins) in p.code.iter().enumerate() {
        if ins.opcode != Opcode::Closure {
            continue;
        }
        let child = ins.b as usize;
        let nups = p.protos.get(child).map(|c| c.upvalue_count as usize).unwrap_or(0);
        let mut desc = Vec::with_capacity(nups);
        for k in 0..nups {
            match p.code.get(pc + 1 + k) {
                Some(pseudo) if pseudo.opcode == Opcode::GetUpval => {
                    desc.push((false, pseudo.b))
                }
                Some(pseudo) => desc.push((true, pseudo.b)),
                None => desc.push((false, 0)),
            }
        }
        if let Some(c) = p.protos.get_mut(child) {
            if c.upval_desc.is_empty() {
                c.upval_desc = desc;
            }
        }
    }
}

fn read_proto(r: &mut Reader<'_>) -> Result<Proto, ChunkError> {
    let mut p = Proto::default();
    p.name = r.string()?;
    p.line_defined = r.int()?;
    p.last_line_defined = r.int()?;
    p.upvalue_count = r.u8()?;
    p.param_count = r.u8()?;
    p.is_vararg = r.u8()?;
    p.max_stack = r.u8()?;

    let ncode = r.int()? as usize;
    p.code.reserve(ncode);
    // `SETLIST C==0` stores its count in the *next* code word (Lua 5.1's
    // `SETARG_C(i, 0); pc++; setbvalue(RA(pc), n);`). That word has no opcode,
    // so it is decoded as `InstructionType::Data` — exactly like IronBrew's
    // `_expectingSetlistData` in `Deserializer.DecodeInstruction`.
    let mut expecting_setlist_data = false;
    for _ in 0..ncode {
        let w = r.int()? as u32;
        if expecting_setlist_data {
            expecting_setlist_data = false;
            let mut ins = Instruction::new(Opcode::Move);
            ins.itype = InstructionType::Data;
            ins.data = w;
            ins.a = 0;
            ins.b = 0;
            ins.c = 0;
            p.code.push(ins);
            continue;
        }
        let op = (w & 0x3F) as u8;
        let opcode = Opcode::from_u8(op).ok_or(ChunkError::BadOpcode(op))?;
        let itype = opcode.instruction_type();
        let mut ins = Instruction::new(opcode);
        ins.data = w;
        ins.a = ((w >> 6) & 0xFF) as i32;
        match itype {
            InstructionType::ABC => {
                ins.c = ((w >> 14) & 0x1FF) as i32;
                ins.b = ((w >> 23) & 0x1FF) as i32;
            }
            InstructionType::ABx => {
                ins.b = ((w >> 14) & 0x3FFFF) as i32;
            }
            InstructionType::AsBx => {
                ins.b = (((w >> 14) & 0x3FFFF) as i32) - 131071;
            }
            _ => {}
        }
        if opcode == Opcode::SetList && ins.c == 0 {
            expecting_setlist_data = true;
        }
        p.code.push(ins);
    }

    let nk = r.int()? as usize;
    p.constants.reserve(nk);
    for _ in 0..nk {
        let t = r.u8()?;
        p.constants.push(match t {
            0 => Constant::Nil,
            1 => Constant::Bool(r.u8()? != 0),
            3 => Constant::Number(r.number()?),
            4 => Constant::String(r.string()?),
            other => return Err(ChunkError::Unsupported(match other {
                2 => "LUA_TLIGHTUSERDATA constant",
                5 => "LUA_TTABLE constant",
                _ => "unknown constant type",
            })),
        });
    }

    let np = r.int()? as usize;
    p.protos.reserve(np);
    for _ in 0..np {
        p.protos.push(read_proto(r)?);
    }

    // debug info: lineinfo, locvars, upvalue names
    let nline = r.int()? as usize;
    for i in 0..nline {
        let l = r.int()?;
        if let Some(ins) = p.code.get_mut(i) {
            ins.line = l;
        }
    }
    let nloc = r.int()? as usize;
    p.locvars.reserve(nloc);
    for _ in 0..nloc {
        let name = r.string()?;
        let start_pc = r.int()?;
        let end_pc = r.int()?;
        p.locvars.push(LocalVar { name, start_pc, end_pc });
    }
    let nup = r.int()? as usize;
    for _ in 0..nup {
        p.upvalues.push(r.string()?);
    }
    // Lua 5.1 does not dump upvalue descriptors at all (see `DumpDebug` in
    // ldump.c); they are rebuilt from the OP_CLOSURE pseudo-instructions,
    // exactly like the parser produced them.
    derive_upvals(&mut p);

    Ok(p)
}

/// The "u" in `luac` output: header + proto tree, no IronBrew XOR yet.
pub fn write_chunk(p: &Proto) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&[0x1B, b'L', b'u', b'a', 0x51, 0]);
    out.push(1); // endianness byte: 1 == little endian (see read_chunk)
    out.push(4); // sizeof(int)
    out.push(8); // sizeof(size_t)  (Debian's luac5.1 uses 64-bit size_t)
    out.push(4); // sizeof(instruction)
    out.push(8); // sizeof(lua_Number)
    out.push(0); // integral flag
    write_proto(&mut out, p);
    out
}

fn w_int(out: &mut Vec<u8>, v: i32) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn w_u8(out: &mut Vec<u8>, v: u8) {
    out.push(v);
}

/// A real (non-NULL) TString: `size_t len+1` followed by the bytes and a NUL.
/// Note that the empty string is *not* the same as a NULL TString in Lua's dump
/// format: `""` is written as len=1 plus the terminator.
fn w_string(out: &mut Vec<u8>, s: &[u8]) {
    out.extend_from_slice(&(s.len() as u64 + 1).to_le_bytes());
    out.extend_from_slice(s);
    out.push(0);
}

/// A NULL TString (what a stripped chunk name is) dumps as a bare size_t 0.
fn w_string_opt(out: &mut Vec<u8>, s: Option<&[u8]>) {
    match s {
        Some(v) => w_string(out, v),
        None => out.extend_from_slice(&0u64.to_le_bytes()),
    }
}

fn write_proto(out: &mut Vec<u8>, p: &Proto) {
    // `psource` is NULL unless `luac` was invoked without `-s`
    w_string_opt(out, if p.name.is_empty() { None } else { Some(&p.name) });
    w_int(out, p.line_defined);
    w_int(out, p.last_line_defined);
    w_u8(out, p.upvalue_count);
    w_u8(out, p.param_count);
    w_u8(out, p.is_vararg);
    w_u8(out, p.max_stack);

    w_int(out, p.code.len() as i32);
    for ins in &p.code {
        // a `SETLIST` continuation is a bare 32-bit word, not an instruction
        let word = if ins.itype == InstructionType::Data {
            ins.data
        } else {
            ins.pack()
        };
        w_int(out, word as i32);
    }
    w_int(out, p.constants.len() as i32);
    for c in &p.constants {
        w_u8(out, c.type_id());
        match c {
            Constant::Nil => {}
            Constant::Bool(b) => w_u8(out, *b as u8),
            Constant::Number(n) => out.extend_from_slice(&n.to_le_bytes()),
            Constant::String(s) => w_string(out, s),
        }
    }
    w_int(out, p.protos.len() as i32);
    for sub in &p.protos {
        write_proto(out, sub);
    }
    w_int(out, p.code.len() as i32);
    for ins in &p.code {
        w_int(out, ins.line);
    }
    w_int(out, p.locvars.len() as i32);
    for lv in &p.locvars {
        w_string_opt(out, Some(&lv.name));
        w_int(out, lv.start_pc);
        w_int(out, lv.end_pc);
    }
    w_int(out, p.upvalues.len() as i32);
    for u in &p.upvalues {
        w_string_opt(out, Some(u));
    }
}
