//! The custom instruction set: the canonical instructions the Lua front-end
//! emits, and the containers they live in.
//!
//! This ISA is deliberately *not* Lua 5.1's.  Highlights:
//!
//! * **Registers are 1-based.**  Slot 0 is never allocated; r1 is the first
//!   local of every function.  (5.1 uses 0-based and lets r0 be `(for index)`
//!   or the callee.)
//! * **Comparisons branch directly.**  There is no compare-then-skip-next
//!   pairing: `BrLtT a b target` means "if a < b goto target".  Every branch
//!   carries an *absolute* instruction index.
//! * **Truth tests have two forms.**  `BrT`/`BrF` branch on one register;
//!   `BrSetT`/`BrSetF` copy a value to a destination *and* branch, which is
//!   how logical expressions materialise their result.
//! * **`LoadBool` has no skip bit**; materialising a comparison into a
//!   boolean is done with an explicit `LoadBool + Jmp` pair.
//! * **Operand kinds are typed** (`R`egister, `K`onstant, `U`pvalue,
//!   `J`ump target, `P`roto index, `I`mmediate), so the encoder can salt each
//!   kind independently.
//!
//! `ircompile.rs` lowers canonical instructions into a Lua 5.1 `Proto` for
//! the existing IR, serializer, and VM-generation pipeline.

use crate::chunk::Constant;

/// One operand of a canonical instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arg {
    /// register index (1-based)
    R(i32),
    /// constant pool index
    K(i32),
    /// upvalue index (0-based)
    U(i32),
    /// absolute instruction index (0..=code.len(); code.len() = past the end)
    J(i32),
    /// child proto index (0-based)
    P(i32),
    /// small immediate
    I(i32),
}

impl Arg {
    pub fn val(self) -> i32 {
        match self {
            Arg::R(v) | Arg::K(v) | Arg::U(v) | Arg::J(v) | Arg::P(v) | Arg::I(v) => v,
        }
    }
    pub fn is_k(self) -> bool {
        matches!(self, Arg::K(_))
    }
    pub fn is_r(self) -> bool {
        matches!(self, Arg::R(_))
    }
}

/// Canonical opcodes produced by the compiler.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum COp {
    /// R[A] = R[B]
    Mov,
    /// R[A] = K[B]  (B is a constant index)
    LoadK,
    /// nil R[A] .. R[A+B-1]  (B >= 1)
    LoadNil,
    /// R[A] = (B != 0)
    LoadBool,
    /// R[A] = U[B]
    GetUp,
    /// U[B] = R[A]
    SetUp,
    /// R[A] = Env[K[B]]
    GetGlob,
    /// Env[K[B]] = R[A]
    SetGlob,
    /// R[A] = R[B][key]   (a,b are registers, c is RK)
    GetTab,
    /// R[A][B] = C        (a is register, b and c are RK)
    SetTab,
    /// R[A] = new table (B = array hint, C = hash hint, both fb-encoded)
    NewTab,
    /// R[A+1] = R[B]; R[A] = R[B][C]  (c is RK)
    SelfOp,
    /// R[A] = R[B] + R[C_RK]
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Pow,
    /// R[A] = -R[B]
    Unm,
    /// R[A] = not R[B]
    Not,
    /// R[A] = #R[B]
    Len,
    /// R[A] = R[B] .. ... .. R[C]
    Concat,
    /// goto A
    Jmp,
    /// if RK(A) == RK(B) goto C
    BrEqT,
    /// if RK(A) ~= RK(B) goto C
    BrEqF,
    /// if RK(A) < RK(B) goto C
    BrLtT,
    /// if not (RK(A) < RK(B)) goto C
    BrLtF,
    /// if RK(A) <= RK(B) goto C
    BrLeT,
    /// if not (RK(A) <= RK(B)) goto C
    BrLeF,
    /// if truthy(R[A]) goto C
    BrT,
    /// if falsey(R[A]) goto C
    BrF,
    /// if truthy(R[B]) then R[A] = R[B]; goto C
    BrSetT,
    /// if falsey(R[B]) then R[A] = R[B]; goto C
    BrSetF,
    /// call R[A] with B-1 args (B=0: to Top); C-1 results (C=0: all -> Top)
    Call,
    /// return tail call R[A] with B-1 args (B=0: to Top)
    TailCall,
    /// return B-1 values from R[A] (B=0: to Top)
    Return,
    /// numeric for prologue: check numbers, init -= step, goto B
    ForPrep,
    /// numeric for step: idx += step; if in range then R[A+3] = idx and goto B
    ForLoop,
    /// generic for: call R[A] with 2 args, results into R[A+3]..; if first
    /// result non-nil then R[A+2] = it and goto B, else fall through
    TForLoop,
    /// flush R[A+1]..R[A+B] into table R[A] at block C (B=0: to Top)
    SetList,
    /// close upvalues with stack level >= A
    Close,
    /// R[A] = closure of child proto B
    Closure,
    /// R[A] .. = varargs; B-1 values (B=0: all -> Top)
    VarArg,
}

impl COp {
    /// Canonical slot index (0=A, 1=B, 2=C) holding the jump target.
    pub fn jump_slot(self) -> Option<usize> {
        use COp::*;
        match self {
            Jmp => Some(0),
            BrEqT | BrEqF | BrLtT | BrLtF | BrLeT | BrLeF | BrT | BrF | BrSetT | BrSetF => {
                Some(2)
            }
            ForPrep | ForLoop | TForLoop => Some(1),
            _ => None,
        }
    }

    pub fn is_cmp(self) -> bool {
        use COp::*;
        matches!(self, BrEqT | BrEqF | BrLtT | BrLtF | BrLeT | BrLeF)
    }

    pub fn is_settest(self) -> bool {
        matches!(self, COp::BrSetT | COp::BrSetF)
    }

    pub fn name(self) -> &'static str {
        use COp::*;
        match self {
            Mov => "Mov",
            LoadK => "LoadK",
            LoadNil => "LoadNil",
            LoadBool => "LoadBool",
            GetUp => "GetUp",
            SetUp => "SetUp",
            GetGlob => "GetGlob",
            SetGlob => "SetGlob",
            GetTab => "GetTab",
            SetTab => "SetTab",
            NewTab => "NewTab",
            SelfOp => "Self",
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
            BrEqT => "BrEqT",
            BrEqF => "BrEqF",
            BrLtT => "BrLtT",
            BrLtF => "BrLtF",
            BrLeT => "BrLeT",
            BrLeF => "BrLeF",
            BrT => "BrT",
            BrF => "BrF",
            BrSetT => "BrSetT",
            BrSetF => "BrSetF",
            Call => "Call",
            TailCall => "TailCall",
            Return => "Return",
            ForPrep => "ForPrep",
            ForLoop => "ForLoop",
            TForLoop => "TForLoop",
            SetList => "SetList",
            Close => "Close",
            Closure => "Closure",
            VarArg => "VarArg",
        }
    }
}

/// One canonical instruction: three operand slots (A, B, C), where unused
/// slots are `Arg::I(0)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CIns {
    pub op: COp,
    pub a: Arg,
    pub b: Arg,
    pub c: Arg,
}

impl CIns {
    pub fn new(op: COp, a: Arg, b: Arg, c: Arg) -> CIns {
        CIns { op, a, b, c }
    }
    pub fn slot(&self, i: usize) -> Arg {
        match i {
            0 => self.a,
            1 => self.b,
            _ => self.c,
        }
    }
    pub fn slot_mut(&mut self, i: usize) -> &mut Arg {
        match i {
            0 => &mut self.a,
            1 => &mut self.b,
            _ => &mut self.c,
        }
    }
}

/// An assembled function.
#[derive(Debug, Clone, Default)]
pub struct AsmProto {
    pub code: Vec<CIns>,
    pub constants: Vec<Constant>,
    /// indices into `Program::protos`
    pub children: Vec<usize>,
    /// `(from_parent_local, index)`: for each upvalue of this function, whether
    /// it captures a parent *register* (true) or the parent's upvalue (false),
    /// and the register / upvalue index.
    pub upvals: Vec<(bool, i32)>,
    pub param_count: u8,
    pub is_vararg: bool,
    pub max_stack: u8,
}

/// A compiled chunk: protos in post-order (children before parents), root last.
#[derive(Debug, Clone)]
pub struct Program {
    pub protos: Vec<AsmProto>,
    pub root: usize,
}

/// `luaO_int2fb` (5.1's floating-byte size hint for NEWTABLE).
pub fn int2fb(mut x: u32) -> u32 {
    let mut e = 0u32;
    while x >= 16 {
        x = (x + 1) >> 1;
        e += 1;
    }
    if x < 8 {
        x
    } else {
        ((e + 1) << 3) | (x - 8)
    }
}

/// `luaO_fb2int`.
pub fn fb2int(x: u32) -> u32 {
    let e = (x >> 3) & 31;
    if e == 0 {
        x
    } else {
        ((x & 7) + 8) << (e - 1)
    }
}

/// The table sizes a NEWTABLE hint really preallocates.
pub fn real_sizes(na: u32, nh: u32) -> (u32, u32) {
    (fb2int(int2fb(na)), fb2int(int2fb(nh)))
}

/// Human-readable disassembly of one proto.
pub fn disasm_proto(p: &AsmProto, pid: usize) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "proto #{pid}: params={} vararg={} stack={} consts={} children={} upvals={}\n",
        p.param_count,
        p.is_vararg as u8,
        p.max_stack,
        p.constants.len(),
        p.children.len(),
        p.upvals.len()
    ));
    let fmt = |p: &AsmProto, a: Arg| -> String {
        match a {
            Arg::R(v) => format!("R{v}"),
            Arg::K(v) => match p.constants.get(v as usize) {
                Some(Constant::String(s)) => format!("K({:?})", String::from_utf8_lossy(s)),
                Some(Constant::Number(n)) => format!("K({n})"),
                Some(Constant::Bool(b)) => format!("K({b})"),
                Some(Constant::Nil) => "K(nil)".to_string(),
                None => format!("K?{v}"),
            },
            Arg::U(v) => format!("U{v}"),
            Arg::J(v) => format!("->{v}"),
            Arg::P(v) => format!("P{v}"),
            Arg::I(v) => format!("{v}"),
        }
    };
    for (i, ins) in p.code.iter().enumerate() {
        let parts: Vec<String> = match ins.op {
            COp::Jmp => vec![fmt(p, ins.a)],
            COp::LoadNil | COp::Close | COp::LoadBool | COp::Unm | COp::Not | COp::Len
            | COp::GetUp | COp::SetUp | COp::GetGlob | COp::SetGlob | COp::Closure
            | COp::ForPrep | COp::ForLoop | COp::VarArg | COp::NewTab => {
                vec![fmt(p, ins.a), fmt(p, ins.b)]
            }
            COp::BrT | COp::BrF => vec![fmt(p, ins.a), fmt(p, ins.c)],
            _ => vec![fmt(p, ins.a), fmt(p, ins.b), fmt(p, ins.c)],
        };
        out.push_str(&format!("  [{i:03}] {:<8} {}\n", ins.op.name(), parts.join(", ")));
    }
    out
}

pub fn disassemble(prog: &Program, pid: usize, depth: usize, out: &mut String) {
    let p = &prog.protos[pid];
    for line in disasm_proto(p, pid).lines() {
        out.push_str(&"  ".repeat(depth));
        out.push_str(line);
        out.push('\n');
    }
    for c in &p.children {
        disassemble(prog, *c, depth + 1, out);
    }
}
