// semantic instruction ids for the compiler ir. emission assigns randomized ids.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum Op {
    Load = 1,
    Nil,
    Move,
    Clear,
    Cell,
    GetCell,
    SetCell,
    GetUp,
    SetUp,
    Global,
    GlobalV,
    SetGlobal,
    IterCheck,
    GetTable,
    GetSort,
    CheckMethod,
    SetTable,
    Table,
    Expand,
    Args,
    Take,
    Vararg,
    Call,
    Return,
    TailCall,
    Closure,
    Jmp,
    JFalse,
    JTrue,
    Add,
    Sub,
    Mul,
    Div,
    IDiv,
    Mod,
    Pow,
    Concat,
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
    Ne,
    Not,
    Neg,
    Len,
    ForPrep,
    ForCheck,
    ForNext,
    ClearS,
    Call0,
    Call1,
    Call2,
    Call3,
    TailCall0,
    TailCall1,
    TailCall2,
    TailCall3,
    Return0,
    Return1,
    Return2,
    Return3,
    IterNext,
    AddSub,
    // Super opcodes: fused adjacent instruction pairs produced by the
    // optimizer peephole. Arithmetic supers carry [dst, x, y, z] and compute
    // (x op1 y) op2 z in one dispatch; the intermediate register is either
    // the destination itself or provably dead after the pair. Compare-jump
    // supers carry [left, right, target, temp] and evaluate the comparison,
    // clear the boolean temp (as JTrue/JFalse do) and branch in one dispatch.
    MulAdd,
    MulSub,
    MulSubR,
    AddMod,
    MulMod,
    ModAdd,
    ModMod,
    AddAdd,
    SubAdd,
    SubSub,
    LtJFalse,
    LtJTrue,
    LeJFalse,
    LeJTrue,
    GtJFalse,
    GtJTrue,
    GeJFalse,
    GeJTrue,
    EqJFalse,
    EqJTrue,
    NeJFalse,
    NeJTrue,
    // Constant-operand variants of the arithmetic supers: the third operand
    // slot is a constant index (K[d]) instead of a register, created when a
    // Load feeding the consumer sits between the pair and is dropped.
    MulAddK,
    MulSubK,
    MulSubRK,
    AddModK,
    MulModK,
    ModAddK,
    ModModK,
    AddAddK,
    SubAddK,
    SubSubK,
    AddSubK,
    // Slot-rotated variants of the constant-operand supers, produced by the
    // instruction mutator: [x, y, k, dst] instead of [dst, x, y, k].
    MulAddKAlt,
    MulSubKAlt,
    MulSubRKAlt,
    AddModKAlt,
    MulModKAlt,
    ModAddKAlt,
    ModModKAlt,
    AddAddKAlt,
    SubAddKAlt,
    SubSubKAlt,
    AddSubKAlt,
    // One-to-one operand-layout variants used by the VM instruction mutator.
    // They preserve the operation and operand evaluation order, but move the
    // destination/source fields so the bytecode does not expose one fixed form.
    LoadAlt,
    MoveAlt,
    GetTableAlt,
    SetTableAlt,
    AddAlt,
    SubAlt,
    MulAlt,
    DivAlt,
    ConcatAlt,
    LtAlt,
    EqAlt,
    NotAlt,
}

pub const NAMES: [&str; 120] = [
    "LOAD",
    "NIL",
    "MOVE",
    "CLEAR",
    "CELL",
    "GETCELL",
    "SETCELL",
    "GETUP",
    "SETUP",
    "GLOBAL",
    "GLOBALV",
    "SETGLOBAL",
    "ITERCHECK",
    "GETTABLE",
    "GETSORT",
    "CHECKMETHOD",
    "SETTABLE",
    "TABLE",
    "EXPAND",
    "ARGS",
    "TAKE",
    "VARARG",
    "CALL",
    "RETURN",
    "TAILCALL",
    "CLOSURE",
    "JMP",
    "JFALSE",
    "JTRUE",
    "ADD",
    "SUB",
    "MUL",
    "DIV",
    "IDIV",
    "MOD",
    "POW",
    "CONCAT",
    "LT",
    "LE",
    "GT",
    "GE",
    "EQ",
    "NE",
    "NOT",
    "NEG",
    "LEN",
    "FORPREP",
    "FORCHECK",
    "FORNEXT",
    "CLEARS",
    "CALL0",
    "CALL1",
    "CALL2",
    "CALL3",
    "TAILCALL0",
    "TAILCALL1",
    "TAILCALL2",
    "TAILCALL3",
    "RETURN0",
    "RETURN1",
    "RETURN2",
    "RETURN3",
    "ITERNEXT",
    "ADDSUB",
    "MULADD",
    "MULSUB",
    "MULSUBR",
    "ADDMOD",
    "MULMOD",
    "MODADD",
    "MODMOD",
    "ADDADD",
    "SUBADD",
    "SUBSUB",
    "LTJFALSE",
    "LTJTRUE",
    "LEJFALSE",
    "LEJTRUE",
    "GTJFALSE",
    "GTJTRUE",
    "GEJFALSE",
    "GEJTRUE",
    "EQJFALSE",
    "EQJTRUE",
    "NEJFALSE",
    "NEJTRUE",
    "MULADDK",
    "MULSUBK",
    "MULSUBRK",
    "ADDMODK",
    "MULMODK",
    "MODADDK",
    "MODMODK",
    "ADDADDK",
    "SUBADDK",
    "SUBSUBK",
    "ADDSUBK",
    "MULADDK_ALT",
    "MULSUBK_ALT",
    "MULSUBRK_ALT",
    "ADDMODK_ALT",
    "MULMODK_ALT",
    "MODADDK_ALT",
    "MODMODK_ALT",
    "ADDADDK_ALT",
    "SUBADDK_ALT",
    "SUBSUBK_ALT",
    "ADDSUBK_ALT",
    "LOAD_ALT",
    "MOVE_ALT",
    "GETTABLE_ALT",
    "SETTABLE_ALT",
    "ADD_ALT",
    "SUB_ALT",
    "MUL_ALT",
    "DIV_ALT",
    "CONCAT_ALT",
    "LT_ALT",
    "EQ_ALT",
    "NOT_ALT",
];

pub const ALL: [Op; 120] = [
    Op::Load,
    Op::Nil,
    Op::Move,
    Op::Clear,
    Op::Cell,
    Op::GetCell,
    Op::SetCell,
    Op::GetUp,
    Op::SetUp,
    Op::Global,
    Op::GlobalV,
    Op::SetGlobal,
    Op::IterCheck,
    Op::GetTable,
    Op::GetSort,
    Op::CheckMethod,
    Op::SetTable,
    Op::Table,
    Op::Expand,
    Op::Args,
    Op::Take,
    Op::Vararg,
    Op::Call,
    Op::Return,
    Op::TailCall,
    Op::Closure,
    Op::Jmp,
    Op::JFalse,
    Op::JTrue,
    Op::Add,
    Op::Sub,
    Op::Mul,
    Op::Div,
    Op::IDiv,
    Op::Mod,
    Op::Pow,
    Op::Concat,
    Op::Lt,
    Op::Le,
    Op::Gt,
    Op::Ge,
    Op::Eq,
    Op::Ne,
    Op::Not,
    Op::Neg,
    Op::Len,
    Op::ForPrep,
    Op::ForCheck,
    Op::ForNext,
    Op::ClearS,
    Op::Call0,
    Op::Call1,
    Op::Call2,
    Op::Call3,
    Op::TailCall0,
    Op::TailCall1,
    Op::TailCall2,
    Op::TailCall3,
    Op::Return0,
    Op::Return1,
    Op::Return2,
    Op::Return3,
    Op::IterNext,
    Op::AddSub,
    Op::MulAdd,
    Op::MulSub,
    Op::MulSubR,
    Op::AddMod,
    Op::MulMod,
    Op::ModAdd,
    Op::ModMod,
    Op::AddAdd,
    Op::SubAdd,
    Op::SubSub,
    Op::LtJFalse,
    Op::LtJTrue,
    Op::LeJFalse,
    Op::LeJTrue,
    Op::GtJFalse,
    Op::GtJTrue,
    Op::GeJFalse,
    Op::GeJTrue,
    Op::EqJFalse,
    Op::EqJTrue,
    Op::NeJFalse,
    Op::NeJTrue,
    Op::MulAddK,
    Op::MulSubK,
    Op::MulSubRK,
    Op::AddModK,
    Op::MulModK,
    Op::ModAddK,
    Op::ModModK,
    Op::AddAddK,
    Op::SubAddK,
    Op::SubSubK,
    Op::AddSubK,
    Op::MulAddKAlt,
    Op::MulSubKAlt,
    Op::MulSubRKAlt,
    Op::AddModKAlt,
    Op::MulModKAlt,
    Op::ModAddKAlt,
    Op::ModModKAlt,
    Op::AddAddKAlt,
    Op::SubAddKAlt,
    Op::SubSubKAlt,
    Op::AddSubKAlt,
    Op::LoadAlt,
    Op::MoveAlt,
    Op::GetTableAlt,
    Op::SetTableAlt,
    Op::AddAlt,
    Op::SubAlt,
    Op::MulAlt,
    Op::DivAlt,
    Op::ConcatAlt,
    Op::LtAlt,
    Op::EqAlt,
    Op::NotAlt,
];

pub const OP_COUNT: usize = ALL.len();
/// Opcode zero is unused; compiler IR discriminants are one-based.
pub const WEIGHT_COUNT: usize = OP_COUNT + 1;
pub type Weights = [u64; WEIGHT_COUNT];

/// Arithmetic super opcodes with operand layout [dst, x, y, z] computing
/// `(x op1 y) op2 z` in one dispatch (AddSub included).
pub fn is_arith_super(op: Op) -> bool {
    matches!(
        op,
        Op::AddSub
            | Op::MulAdd
            | Op::MulSub
            | Op::MulSubR
            | Op::AddMod
            | Op::MulMod
            | Op::ModAdd
            | Op::ModMod
            | Op::AddAdd
            | Op::SubAdd
            | Op::SubSub
            | Op::MulAddK
            | Op::MulSubK
            | Op::MulSubRK
            | Op::AddModK
            | Op::MulModK
            | Op::ModAddK
            | Op::ModModK
            | Op::AddAddK
            | Op::SubAddK
            | Op::SubSubK
            | Op::AddSubK
            | Op::MulAddKAlt
            | Op::MulSubKAlt
            | Op::MulSubRKAlt
            | Op::AddModKAlt
            | Op::MulModKAlt
            | Op::ModAddKAlt
            | Op::ModModKAlt
            | Op::AddAddKAlt
            | Op::SubAddKAlt
            | Op::SubSubKAlt
            | Op::AddSubKAlt
    )
}

/// Compare-and-branch super opcodes with operand layout
/// [left, right, target, temp]: evaluate the comparison, clear the boolean
/// temp register and conditionally set pc to target, in one dispatch.
/// The branch target is operand index 2.
pub fn is_cmp_jump(op: Op) -> bool {
    matches!(
        op,
        Op::LtJFalse
            | Op::LtJTrue
            | Op::LeJFalse
            | Op::LeJTrue
            | Op::GtJFalse
            | Op::GtJTrue
            | Op::GeJFalse
            | Op::GeJTrue
            | Op::EqJFalse
            | Op::EqJTrue
            | Op::NeJFalse
            | Op::NeJTrue
    )
}

pub fn name(op: Op) -> &'static str {
    NAMES[op as usize - 1]
}

pub fn id(name: &str) -> Option<Op> {
    let i = NAMES.iter().position(|x| *x == name)?;
    Some(ALL[i])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opcode_names_round_trip_and_ids_are_one_based() {
        assert_eq!(NAMES.len(), ALL.len());
        assert_eq!(ALL.len(), 120);
        for (index, op) in ALL.iter().enumerate() {
            assert_eq!(*op as usize, index + 1);
            assert_eq!(name(*op), NAMES[index]);
            assert_eq!(id(NAMES[index]), Some(*op));
            assert!((*op as usize) < WEIGHT_COUNT);
        }
    }
}
