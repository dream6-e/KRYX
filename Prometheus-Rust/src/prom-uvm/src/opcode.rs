//! prom-uvm instruction set (PLAN §5) — fully custom register VM.
//!
//! Format invariants (stage-1 slice, see `PLAN.md` §15 phase 1):
//! * Every instruction has three `i32` fields `a`, `b`, `c` plus an opcode.
//! * Operand fields `b`/`c` (and `a` where documented) use the RK encoding:
//!   `>= 0` means register index, `< 0` means constant-pool index `-v - 1`.
//! * Registers are 0-based in the container/IR; the Lua runtime stores them
//!   1-based in its register table (index + 1).
//! * Semantic op ids in this file are compile-time only. The wire id written
//!   to the container is assigned per build by `layout::Layout` (§5.3/§7.2).
//!
//! Field conventions per op (`dst` = destination register index):
//! | op        | a            | b                 | c            |
//! |-----------|--------------|-------------------|--------------|
//! | LoadK     | dst          | RK (usually K)    | unused       |
//! | LoadNil   | dst          | count (>= 1)      | unused       |
//! | LoadBool  | dst          | 0 / 1             | unused       |
//! | Move      | dst          | RK                | unused       |
//! | Add..Pow, Concat, Eq..Ge | dst | RK lhs   | RK rhs       |
//! | Neg/Not/Len | dst        | RK                | unused       |
//! | Jmp       | target pc (0-based instr index) | unused | unused |
//! | JFalse/JTrue | target pc   | RK condition      | unused       |
//! | Return    | first reg    | value count (-1 = open, use frame top) | unused |
//! | GetGlobal | dst          | RK const (name)   | unused       |
//! | SetGlobal | src register (raw >= 0) | RK const (name) | unused |
//!
//! Phase-2 additions (PLAN §15 phase 2, calls/tables/closures/vararg/loops):
//! * Cells: every local lives in a frame cell `cells[idx] = {value}` so
//!   closures can share it. `Cell` (a = cell idx) creates a *fresh* cell —
//!   emitted at each declaration/`for` iteration for capture freshness.
//!   `GetCell` a=dst b=cell idx; `SetCell` a=cell idx b=src reg.
//!   `GetUp`/`SetUp` are the same through the closure's upvalue cells.
//! * `Table` a=dst b=array-size hint. `GetTable` a=dst b=RK table c=RK key.
//!   `SetTable` a=table reg b=RK key c=RK value. `SetList` a=table reg
//!   b=values base reg c=start index (1-based); count comes from frame top.
//! * `Closure` a=dst b=child proto idx (raw) c=upvalue count, followed by
//!   c pseudo-instructions: `UpvalLocal` (a = frame cell idx) or `UpvalUp`
//!   (a = enclosing upvalue idx). The interpreter skips them after creation.
//! * Call window: function at reg a, arguments at a+1.. . `Call` b=arg
//!   count (-1 = open, to frame top), c=result count (-1 = open; results
//!   land at a.. and frame top is updated). `TailCall` same fields minus c.
//! * `Vararg` a=base reg b=count (-1 = all remaining varargs; sets top).

/// Semantic instruction ids (compile-time). Wire ids come from `Layout`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum Op {
    LoadK = 1,
    LoadNil,
    LoadBool,
    Move,
    Add,
    Sub,
    Mul,
    Div,
    IDiv,
    Mod,
    Pow,
    Concat,
    Neg,
    Not,
    Len,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Jmp,
    JFalse,
    JTrue,
    Return,
    GetGlobal,
    SetGlobal,
    // Phase 2: cells / tables / closures / calls / vararg.
    Cell,
    GetCell,
    SetCell,
    GetUp,
    SetUp,
    Table,
    GetTable,
    SetTable,
    SetList,
    Closure,
    UpvalLocal,
    UpvalUp,
    Vararg,
    Call,
    TailCall,
}

/// All ops in semantic-id order; `ALL[op as usize - 1] == op`.
pub const ALL: [Op; 42] = [
    Op::LoadK,
    Op::LoadNil,
    Op::LoadBool,
    Op::Move,
    Op::Add,
    Op::Sub,
    Op::Mul,
    Op::Div,
    Op::IDiv,
    Op::Mod,
    Op::Pow,
    Op::Concat,
    Op::Neg,
    Op::Not,
    Op::Len,
    Op::Eq,
    Op::Ne,
    Op::Lt,
    Op::Le,
    Op::Gt,
    Op::Ge,
    Op::Jmp,
    Op::JFalse,
    Op::JTrue,
    Op::Return,
    Op::GetGlobal,
    Op::SetGlobal,
    Op::Cell,
    Op::GetCell,
    Op::SetCell,
    Op::GetUp,
    Op::SetUp,
    Op::Table,
    Op::GetTable,
    Op::SetTable,
    Op::SetList,
    Op::Closure,
    Op::UpvalLocal,
    Op::UpvalUp,
    Op::Vararg,
    Op::Call,
    Op::TailCall,
];

pub fn name(op: Op) -> &'static str {
    match op {
        Op::LoadK => "LOADK",
        Op::LoadNil => "LOADNIL",
        Op::LoadBool => "LOADBOOL",
        Op::Move => "MOVE",
        Op::Add => "ADD",
        Op::Sub => "SUB",
        Op::Mul => "MUL",
        Op::Div => "DIV",
        Op::IDiv => "IDIV",
        Op::Mod => "MOD",
        Op::Pow => "POW",
        Op::Concat => "CONCAT",
        Op::Neg => "NEG",
        Op::Not => "NOT",
        Op::Len => "LEN",
        Op::Eq => "EQ",
        Op::Ne => "NE",
        Op::Lt => "LT",
        Op::Le => "LE",
        Op::Gt => "GT",
        Op::Ge => "GE",
        Op::Jmp => "JMP",
        Op::JFalse => "JFALSE",
        Op::JTrue => "JTRUE",
        Op::Return => "RETURN",
        Op::GetGlobal => "GETGLOBAL",
        Op::SetGlobal => "SETGLOBAL",
        Op::Cell => "CELL",
        Op::GetCell => "GETCELL",
        Op::SetCell => "SETCELL",
        Op::GetUp => "GETUP",
        Op::SetUp => "SETUP",
        Op::Table => "TABLE",
        Op::GetTable => "GETTABLE",
        Op::SetTable => "SETTABLE",
        Op::SetList => "SETLIST",
        Op::Closure => "CLOSURE",
        Op::UpvalLocal => "UPVALLOCAL",
        Op::UpvalUp => "UPVALUP",
        Op::Vararg => "VARARG",
        Op::Call => "CALL",
        Op::TailCall => "TAILCALL",
    }
}

/// One register instruction. `b`/`c` follow the RK encoding (see module doc).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Instr {
    pub op: Op,
    pub a: i32,
    pub b: i32,
    pub c: i32,
}

impl Instr {
    pub fn new(op: Op, a: i32, b: i32, c: i32) -> Instr {
        Instr { op, a, b, c }
    }
}

/// RK operand for register `r`.
pub fn reg_op(r: u32) -> i32 {
    r as i32
}

/// RK operand for constant-pool entry `k` (0-based).
pub fn const_op(k: u32) -> i32 {
    -(k as i32) - 1
}

/// RK operand decoding helpers (mirror of the Lua runtime's inline RK).
pub fn is_const(v: i32) -> bool {
    v < 0
}

pub fn const_index(v: i32) -> u32 {
    debug_assert!(v < 0);
    (-v - 1) as u32
}

impl Op {
    /// Whether this op's `a` operand is an absolute jump target (the only
    /// operand class the container permutes, PLAN §7.3).
    pub fn is_jump(self) -> bool {
        matches!(self, Op::Jmp | Op::JFalse | Op::JTrue)
    }
}
