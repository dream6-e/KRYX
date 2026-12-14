//! Lua 5.1 opcode set (Lua 5.1.5 `lopcodes.h`) plus the four custom opcodes
//! IronBrew 2 adds for its control-flow / inlining pass.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum Opcode {
    Move = 0,
    LoadConst = 1,
    LoadBool = 2,
    LoadNil = 3,
    GetUpval = 4,
    GetGlobal = 5,
    GetTable = 6,
    SetGlobal = 7,
    SetUpval = 8,
    SetTable = 9,
    NewTable = 10,
    Self_ = 11,
    Add = 12,
    Sub = 13,
    Mul = 14,
    Div = 15,
    Mod = 16,
    Pow = 17,
    Unm = 18,
    Not = 19,
    Len = 20,
    Concat = 21,
    Jmp = 22,
    Eq = 23,
    Lt = 24,
    Le = 25,
    Test = 26,
    TestSet = 27,
    Call = 28,
    TailCall = 29,
    Return = 30,
    ForLoop = 31,
    ForPrep = 32,
    TForLoop = 33,
    SetList = 34,
    Close = 35,
    Closure = 36,
    VarArg = 37,
    // ---- custom opcodes injected by IronBrew 2 ----
    SetTop = 38,
    PushStack = 39,
    NewStack = 40,
    SetFenv = 41,
}

pub const LUA_OPCOUNT: usize = 38;
pub const ALL_OPCODES: [Opcode; 42] = [
    Opcode::Move,
    Opcode::LoadConst,
    Opcode::LoadBool,
    Opcode::LoadNil,
    Opcode::GetUpval,
    Opcode::GetGlobal,
    Opcode::GetTable,
    Opcode::SetGlobal,
    Opcode::SetUpval,
    Opcode::SetTable,
    Opcode::NewTable,
    Opcode::Self_,
    Opcode::Add,
    Opcode::Sub,
    Opcode::Mul,
    Opcode::Div,
    Opcode::Mod,
    Opcode::Pow,
    Opcode::Unm,
    Opcode::Not,
    Opcode::Len,
    Opcode::Concat,
    Opcode::Jmp,
    Opcode::Eq,
    Opcode::Lt,
    Opcode::Le,
    Opcode::Test,
    Opcode::TestSet,
    Opcode::Call,
    Opcode::TailCall,
    Opcode::Return,
    Opcode::ForLoop,
    Opcode::ForPrep,
    Opcode::TForLoop,
    Opcode::SetList,
    Opcode::Close,
    Opcode::Closure,
    Opcode::VarArg,
    Opcode::SetTop,
    Opcode::PushStack,
    Opcode::NewStack,
    Opcode::SetFenv,
];

impl Opcode {
    pub fn from_u8(v: u8) -> Option<Opcode> {
        ALL_OPCODES.get(v as usize).copied()
    }

    pub fn name(self) -> &'static str {
        use Opcode::*;
        match self {
            Move => "Move",
            LoadConst => "LoadConst",
            LoadBool => "LoadBool",
            LoadNil => "LoadNil",
            GetUpval => "GetUpval",
            GetGlobal => "GetGlobal",
            GetTable => "GetTable",
            SetGlobal => "SetGlobal",
            SetUpval => "SetUpval",
            SetTable => "SetTable",
            NewTable => "NewTable",
            Self_ => "Self",
            Add => "Add",
            Sub => "Sub",
            Mul => "Mul",
            Div => "Div",
            Mod => "Mod",
            Pow => "Pow",
            Unm => "Unm",
            Not => "Not",
            Len => "Len",
            Concat => "Concat",
            Jmp => "Jmp",
            Eq => "Eq",
            Lt => "Lt",
            Le => "Le",
            Test => "Test",
            TestSet => "TestSet",
            Call => "Call",
            TailCall => "TailCall",
            Return => "Return",
            ForLoop => "ForLoop",
            ForPrep => "ForPrep",
            TForLoop => "TForLoop",
            SetList => "SetList",
            Close => "Close",
            Closure => "Closure",
            VarArg => "VarArg",
            SetTop => "SetTop",
            PushStack => "PushStack",
            NewStack => "NewStack",
            SetFenv => "SetFenv",
        }
    }

    /// Does the jump offset live in the `b` field?
    pub fn is_jump(self) -> bool {
        matches!(self, Opcode::Jmp | Opcode::ForLoop | Opcode::ForPrep)
    }

    /// Lua 5.1 instruction layout (`lopcodes.h`).
    pub fn instruction_type(self) -> InstructionType {
        use Opcode::*;
        match self {
            LoadConst | GetGlobal | SetGlobal | Closure => InstructionType::ABx,
            Jmp | ForLoop | ForPrep => InstructionType::AsBx,
            _ => InstructionType::ABC,
        }
    }
}

/// How the B/C fields of an instruction are laid out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstructionType {
    /// 3 operands: A, B, C (9/9 bits)
    ABC,
    /// 2 operands: A, Bx (18 bits)
    ABx,
    /// 2 operands: A, sBx (18 bits, biased by 131071)
    AsBx,
    /// IronBrew's own "A + sBx + C" shape (16/16/16 in the obfuscated stream)
    AsBxC,
    /// raw 32-bit payload (SETLIST continuation word)
    Data,
}

/// Mask telling the VM which operands refer to the constant pool.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ConstantMask(pub u8);

impl ConstantMask {
    pub const NK: u8 = 0;
    /// `.NET [Flags] InstructionConstantMask { NK = 0, RA = 1, RB = 2, RC = 4 }`
    /// — the *serialized* mask is `raw << 3` (see `serializer.rs`), which is
    /// why the VM tests bits 1..3 of the descriptor rather than bits 0..2.
    pub const RA: u8 = 1;
    pub const RB: u8 = 2;
    pub const RC: u8 = 4;

    /// The same mask as it travels on the wire. The serializer packs the field
    /// as `(t << 1) | (m << 3)` while the Lua side decodes
    /// `Mask = gBit(Descriptor, 4, 6)` — i.e. bits 3..5 of the byte — and then
    /// tests `gBit(Mask, 1, 1)`, i.e. bit 3 of the byte. That is upstream's
    /// own off-by-three, reproduced faithfully so the port and the original
    /// agree bit for bit.
    pub const WIRE_RA: u8 = 8;
    pub const WIRE_RB: u8 = 16;
    pub const WIRE_RC: u8 = 32;

    pub fn contains(self, bit: u8) -> bool {
        self.0 & bit != 0
    }
    pub fn insert(&mut self, bit: u8) {
        self.0 |= bit;
    }
}

impl std::ops::BitOr for ConstantMask {
    type Output = ConstantMask;
    fn bitor(self, rhs: ConstantMask) -> ConstantMask {
        ConstantMask(self.0 | rhs.0)
    }
}

impl std::ops::BitOrAssign for ConstantMask {
    fn bitor_assign(&mut self, rhs: ConstantMask) {
        self.0 |= rhs.0;
    }
}

/// `InstructionConstantMask.RB` etc. used verbatim by the ported code.
pub const MASK_RB: ConstantMask = ConstantMask(ConstantMask::RB);
pub const MASK_RC: ConstantMask = ConstantMask(ConstantMask::RC);
pub const MASK_RA: ConstantMask = ConstantMask(ConstantMask::RA);
