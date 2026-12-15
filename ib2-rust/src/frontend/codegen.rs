//! Lua 5.1 code generator: AST → canonical ISA (`crate::isa`).
//!
//! This is a port of `lparser.c` + `lcode.c` where every 5.1 instruction maps
//! onto a canonical op of `crate::isa`.  The parts that carry semantics are
//! reproduced faithfully:
//!
//! * expression descriptors (`VLOCAL`, `VUPVAL`, `VGLOBAL`, `VINDEXED`,
//!   `VRELOCABLE`, `VNONRELOC`, `VVOID`, `VKNUM`, `VTRUE`, `VFALSE`, `VNIL`)
//!   together with their `t`/`f` jump lists (logical `and`/`or` still use the
//!   short-circuit jump-chain machinery so the produced *values* match 5.1);
//! * `exp2reg`/`exp2anyreg`/`exp2nextreg`/`exp2RK`/`storevar`/`self` and the
//!   `setoneret`/`setreturns`/`setmultret` return-count plumbing;
//! * constant folding in `codearith`/`codecomp` (with 5.1's division-by-zero
//!   and NaN rules);
//! * table constructors: eval order is source order, `NewTab` carries the same
//!   fb-encoded `na`/`nh` counts 5.1 computes (so the VM preallocates the array
//!   part identically, which is observable through `#`), items are flushed in
//!   blocks of 50 with `SetList`;
//! * `for` loops keep the three hidden control variables: registers are
//!   1-based, so `base` is the register of the first control variable, the
//!   control variables live at `R[base]`, `R[base+1]`, `R[base+2]` and the
//!   declared variables at `R[base+3]`…; `ForLoop` copies the index into
//!   `R[base+3]` every iteration;
//! * `Break` jumps are patched to the end of the loop; blocks that closed over
//!   a captured local emit `Close` before jumping out;
//! * `...` is only an error outside a vararg function (the main chunk is
//!   always vararg).  The implicit `arg` table of 5.1 is not modelled (this
//!   ISA has no `arg` slot); referencing `arg` simply resolves like any other
//!   global name.
//!
//! With the custom ISA, a comparison is a single branch with an absolute
//! target, so 5.1's `OP_LT/LT + JMP` pairs collapse into one `Br*` instruction.
//! The t/f jump lists therefore hold pcs of `Br*`/`BrT`/`BrF`/`BrSet*`/`Jmp`
//! instructions directly; patching a list means writing the absolute target
//! into that instruction's jump slot.  `BrSetT`/`BrSetF` take the role of
//! 5.1's `TESTSET`: they materialise the tested value into a register while
//! branching, which is what `and`/`or` produce.
//!
//! Because every branch carries its own absolute target, a jump list is a
//! plain `Vec<usize>` of instructions (no linked chain through the jump slot),
//! and `NO_JUMP` is never stored in a slot.

use super::parser::{BinOp, Block, Chunk, Expr, FuncBody, Stat, TableField, UnOp};
use crate::chunk::Constant;
use crate::isa::{int2fb, Arg, AsmProto, CIns, COp, Program};

/// Marker for "no jump in a patch list"; also used for `NoReg` in
/// `patchtestreg`.  5.1 uses `NO_JUMP = -1` and `NO_REG = MAXARG_A`; here both
/// roles are served by a negative register value, since registers are 1-based.
const NO_REG: i32 = 0;
const MULTRET: i32 = -1;
/// 5.1's `MAXSTACK - 1` register limit (1-based here, so a slot index up to
/// 249; max_stack then <= 250).
const MAXSTACK: i32 = 250;
const LUAI_MAXVARS: usize = 200;
const MAX_UPVALUES: usize = 60;
const LFIELDS_PER_FLUSH: usize = 50;

type PatchList = Vec<usize>;

fn join(mut a: PatchList, mut b: PatchList) -> PatchList {
    a.append(&mut b);
    a
}

#[derive(Debug, Clone)]
enum Ek {
    /// no value (`VVOID`)
    Void,
    Nil,
    True,
    False,
    /// numeric constant not yet in the pool (`VKNUM`)
    Num(f64),
    /// string constant (index into `constants`)
    Str(i32),
    /// constant-pool index holding a true/false/nil (`VK`); used only by
    /// `exp2RK`, never produced as an expression result directly
    K(i32),
    /// local variable (register, 1-based)
    Local(i32),
    /// upvalue index
    Upval(i32),
    /// global name constant index
    Global(i32),
    /// indexed: table register, key (register or constant)
    Indexed { table: i32, key: Arg },
    /// value lives in register `reg`
    NonReloc(i32),
    /// result of the instruction at `pc`; rewriting `pc`'s destination gives
    /// the result a different home without a `Mov`
    Reloc(i32),
    /// an open call whose results start at register `a`, with `nresults`
    /// (`MULTRET` = open)
    Call { a: i32, nresults: i32, pc: usize },
    /// `...` at the given pc (open until `setoneret`/`setmultret`)
    VarArg { pc: usize },
    /// a jump instruction (pc) waiting for a t/f target
    Jump(i32),
}

impl Ek {
    fn hasmultret(&self) -> bool {
        matches!(self, Ek::Call { .. } | Ek::VarArg { .. })
    }
}

#[derive(Debug, Clone)]
struct Desc {
    k: Ek,
    t: PatchList,
    f: PatchList,
}

impl Desc {
    fn new(k: Ek) -> Desc {
        Desc {
            k,
            t: Vec::new(),
            f: Vec::new(),
        }
    }
    fn hasjumps(&self) -> bool {
        !self.t.is_empty() || !self.f.is_empty()
    }
    fn is_numeral(&self) -> bool {
        matches!(self.k, Ek::Num(_)) && !self.hasjumps()
    }
}

struct LocalVar {
    name: String,
    reg: i32,
    startpc: usize,
}

struct UpvalDesc {
    /// captures a parent register (true) or the parent's upvalue (false)
    instack: bool,
    idx: i32,
}

struct BlockCnt {
    breaklist: PatchList,
    /// number of active locals outside this block
    nactvar: usize,
    /// some local declared in this block is captured by a closure
    upval: bool,
    isbreakable: bool,
}

struct FuncState {
    code: Vec<CIns>,
    constants: Vec<Constant>,
    /// child protos of this function, by proto id (index into `done`)
    children: Vec<usize>,
    upvals: Vec<UpvalDesc>,
    /// declared locals still in scope form a stack: `locals[..]` is the active
    /// list, indexed 0-based; local `i` lives in `R[i+1]` (registers 1-based).
    locals: Vec<LocalVar>,
    /// number of active locals == `locals.len()` (kept for 5.1 parity)
    nactvar: usize,
    /// next free register (1-based: starts at 1)
    freereg: i32,
    max_stack: i32,
    param_count: u8,
    is_vararg: bool,
    line_defined: u32,
    last_line_defined: u32,
    blocks: Vec<BlockCnt>,
    /// pending "jumps to here" (5.1's `fs->jpc`)
    jpc: PatchList,
    /// pc of the current label target; `-1` before the first
    lasttarget: i32,
}

impl FuncState {
    fn new() -> FuncState {
        FuncState {
            code: Vec::new(),
            constants: Vec::new(),
            children: Vec::new(),
            upvals: Vec::new(),
            locals: Vec::new(),
            nactvar: 0,
            freereg: 1,
            max_stack: 2,
            param_count: 0,
            is_vararg: false,
            line_defined: 0,
            last_line_defined: 0,
            blocks: Vec::new(),
            jpc: Vec::new(),
            lasttarget: -1,
        }
    }
}

struct Gen {
    /// current function state
    fs: FuncState,
    /// enclosing function states, innermost last
    parents: Vec<FuncState>,
    /// finished child protos, by proto id
    done: Vec<AsmProto>,
    chunkname: String,
}

impl Gen {
    fn new(chunkname: &str) -> Gen {
        Gen {
            fs: FuncState::new(),
            parents: Vec::new(),
            done: Vec::new(),
            chunkname: chunkname.to_string(),
        }
    }

    fn here(&self) -> i32 {
        self.fs.code.len() as i32
    }

    // ---------------- emit helpers ----------------

    /// 5.1's `luaK_code`: flush `jpc` to the pc about to be emitted, then push.
    fn code(&mut self, op: COp, a: Arg, b: Arg, c: Arg) -> usize {
        self.discharge_jpc();
        self.fs.code.push(CIns::new(op, a, b, c));
        self.fs.code.len() - 1
    }

    /// 5.1's `luaK_jump`: save `jpc`, clear it, emit a fresh `Jmp` (no target
    /// yet), then splice the saved list onto the returned list.
    fn emit_jmp(&mut self) -> PatchList {
        let held = std::mem::take(&mut self.fs.jpc);
        let j = self.code(COp::Jmp, Arg::J(0), Arg::I(0), Arg::I(0));
        let mut list = vec![j];
        list.append(&mut join(Vec::new(), held));
        list
    }

    fn getlabel(&mut self) -> i32 {
        self.fs.lasttarget = self.here();
        self.here()
    }

    /// 5.1's `luaK_patchtohere`: route `list` to the current position by
    /// adding it to `jpc`, and mark a jump target here.
    fn patchtohere(&mut self, mut list: PatchList) {
        self.getlabel();
        self.fs.jpc.append(&mut list);
    }

    /// Write the absolute target into the jump slot of every instruction in
    /// `list`.
    fn patch_to(&mut self, list: &PatchList, target: i32) {
        for &pc in list {
            let slot = self.fs.code[pc].op.jump_slot().expect("not a jump op");
            *self.fs.code[pc].slot_mut(slot) = Arg::J(target);
        }
    }

    /// 5.1's `luaK_patchlist`.
    fn patchlist(&mut self, list: PatchList, target: i32) {
        if target == self.here() {
            self.patchtohere(list);
        } else {
            self.patchlistaux(&list, target, NO_REG, target);
        }
    }

    /// 5.1's `dischargejpc`.
    fn discharge_jpc(&mut self) {
        if !self.fs.jpc.is_empty() {
            let here = self.here();
            let list = std::mem::take(&mut self.fs.jpc);
            self.patchlistaux(&list, here, NO_REG, here);
        }
    }

    // ---------------- registers ----------------

    fn checkstack(&mut self, n: i32) {
        let newstack = self.fs.freereg + n;
        if newstack > self.fs.max_stack {
            if newstack > MAXSTACK {
                // 5.1 raises "function or expression too complex"
                panic!("{}: function or expression too complex", self.chunkname);
            }
            self.fs.max_stack = newstack;
        }
    }

    fn reserveregs(&mut self, n: i32) {
        self.checkstack(n);
        self.fs.freereg += n;
    }

    /// 5.1's `freereg`: frees a temporary register; registers at or below
    /// `nactvar` (locals) or at/above `freereg` are never freed.
    fn free_reg(&mut self, reg: i32) {
        if reg >= 1 && reg > self.fs.nactvar as i32 && reg < self.fs.freereg {
            self.fs.freereg -= 1;
            debug_assert_eq!(reg, self.fs.freereg, "register allocation mismatch");
        }
    }

    fn freeexp(&mut self, e: &Desc) {
        if let Ek::NonReloc(r) = e.k {
            self.free_reg(r);
        }
    }

    // ---------------- constants ----------------

    fn add_const(&mut self, k: Constant) -> i32 {
        for (i, c) in self.fs.constants.iter().enumerate() {
            if const_eq(c, &k) {
                return i as i32;
            }
        }
        self.fs.constants.push(k);
        (self.fs.constants.len() - 1) as i32
    }

    fn str_const(&mut self, s: &[u8]) -> i32 {
        self.add_const(Constant::String(s.to_vec()))
    }

    fn num_const(&mut self, n: f64) -> i32 {
        self.add_const(Constant::Number(n))
    }

    fn bool_const(&mut self, b: bool) -> i32 {
        self.add_const(Constant::Bool(b))
    }

    fn nil_const(&mut self) -> i32 {
        self.add_const(Constant::Nil)
    }

    // ---------------- LoadNil / LoadBool helpers ----------------

    /// 5.1's `luaK_nil`: emit `LoadNil` for `from..from+n-1`, merging into a
    /// preceding `LoadNil` when the previous instruction is contiguous.
    fn emit_nil(&mut self, from: i32, n: i32) {
        if self.here() > self.fs.lasttarget {
            if self.here() == 0 {
                if from >= self.fs.nactvar as i32 + 1 {
                    return;
                }
            } else if let Some(prev) = self.fs.code.last() {
                if prev.op == COp::LoadNil {
                    if let (Arg::R(pfrom), Arg::I(pto)) = (prev.a, prev.b) {
                        if pfrom <= from && from <= pto + 1 {
                            if from + n - 1 > pto {
                                let last = self.fs.code.last_mut().unwrap();
                                last.b = Arg::I(from + n - 1);
                            }
                            return;
                        }
                    }
                }
            }
        }
        self.code(COp::LoadNil, Arg::R(from), Arg::I(from + n - 1), Arg::I(0));
    }

    /// `luaK_code_label` with the old LOADBOOL skip bit made explicit. The
    /// false label loads false and jumps over the true load; a true path lands
    /// directly on the true load. Returns the load's pc plus the optional
    /// false-path skip jump that must be patched to the common continuation.
    fn code_label(&mut self, reg: i32, load_true: bool) -> (usize, Option<usize>) {
        self.getlabel();
        let pc = self.code(
            COp::LoadBool,
            Arg::R(reg),
            Arg::I(load_true as i32),
            Arg::I(0),
        );
        let skip = if load_true {
            None
        } else {
            Some(self.code(COp::Jmp, Arg::J(0), Arg::I(0), Arg::I(0)))
        };
        (pc, skip)
    }

    // ---------------- jump list plumbing ----------------

    /// 5.1's `need_value`: does any jump in the list fail to materialise its
    /// value?  Only `BrSetT`/`BrSetF` (the TESTSET analogue) can materialise.
    fn need_value(&self, list: &PatchList) -> bool {
        for &pc in list {
            match self.fs.code[pc].op {
                COp::BrSetT | COp::BrSetF => {}
                _ => return true,
            }
        }
        false
    }

    /// 5.1's `patchtestreg`: give the value-producing test in `node` a
    /// destination register `reg`, or degrade it to a plain branch.  Returns
    /// true if `node` was a settest (and is now patchable to the value
    /// target).
    fn patchtestreg(&mut self, node: usize, reg: i32) -> bool {
        let op = self.fs.code[node].op;
        match op {
            COp::BrSetT | COp::BrSetF => {
                let reg_b = match self.fs.code[node].b {
                    Arg::R(r) => r,
                    _ => unreachable!("settest operand must be a register"),
                };
                if reg != NO_REG && reg != reg_b {
                    self.fs.code[node].a = Arg::R(reg);
                } else {
                    let (nop, tgt) = match op {
                        COp::BrSetT => (COp::BrT, self.fs.code[node].c),
                        COp::BrSetF => (COp::BrF, self.fs.code[node].c),
                        _ => unreachable!(),
                    };
                    self.fs.code[node] = CIns::new(nop, Arg::R(reg_b), Arg::I(0), tgt);
                }
                true
            }
            _ => false,
        }
    }

    fn removevalues(&mut self, list: &PatchList) {
        for &node in list {
            self.patchtestreg(node, NO_REG);
        }
    }

    /// 5.1's `patchlistaux`.
    fn patchlistaux(&mut self, list: &PatchList, vtarget: i32, reg: i32, dtarget: i32) {
        for &node in list {
            if self.patchtestreg(node, reg) {
                self.patch_to(&vec![node], vtarget);
            } else {
                self.patch_to(&vec![node], dtarget);
            }
        }
    }

    // ---------------- expression discharge ----------------

    /// 5.1's `luaK_dischargevars`.
    fn dischargevars(&mut self, e: &mut Desc) {
        match e.k {
            Ek::Local(reg) => {
                e.k = Ek::NonReloc(reg);
            }
            Ek::Upval(u) => {
                let pc = self.code(COp::GetUp, Arg::R(0), Arg::U(u), Arg::I(0));
                e.k = Ek::Reloc(pc as i32);
            }
            Ek::Global(k) => {
                let pc = self.code(COp::GetGlob, Arg::R(0), Arg::K(k), Arg::I(0));
                e.k = Ek::Reloc(pc as i32);
            }
            Ek::Indexed { table, key } => {
                if let Arg::R(r) = key {
                    self.free_reg(r);
                }
                self.free_reg(table);
                let pc = self.code(COp::GetTab, Arg::R(0), Arg::R(table), key);
                e.k = Ek::Reloc(pc as i32);
            }
            Ek::VarArg { .. } | Ek::Call { .. } => {
                self.setoneret(e);
            }
            _ => {}
        }
    }

    /// 5.1's `luaK_setoneret`.
    fn setoneret(&mut self, e: &mut Desc) {
        match e.k {
            Ek::Call { a, .. } => {
                e.k = Ek::NonReloc(a);
            }
            Ek::VarArg { pc } => {
                self.fs.code[pc].b = Arg::I(2);
                e.k = Ek::Reloc(pc as i32);
            }
            _ => {}
        }
    }

    /// 5.1's `luaK_setreturns`.
    fn setreturns(&mut self, e: &mut Desc, nresults: i32) {
        match e.k {
            Ek::Call { a, nresults: ref mut nr, pc } => {
                *nr = nresults;
                self.fs.code[pc].c = Arg::I(nresults + 1);
                let _ = a;
            }
            Ek::VarArg { pc } => {
                self.fs.code[pc].b = Arg::I(nresults + 1);
                let fr = self.fs.freereg;
                self.fs.code[pc].a = Arg::R(fr);
                self.reserveregs(1);
            }
            _ => {}
        }
    }

    /// 5.1's `luaK_setmultret` (sets the open call/vararg to MULTRET results).
    fn setmultret(&mut self, e: &mut Desc) {
        self.setreturns(e, MULTRET);
    }

    fn discharge2reg(&mut self, e: &mut Desc, reg: i32) {
        self.dischargevars(e);
        match e.k {
            Ek::Nil => {
                self.emit_nil(reg, 1);
            }
            Ek::False => {
                self.code(COp::LoadBool, Arg::R(reg), Arg::I(0), Arg::I(0));
            }
            Ek::True => {
                self.code(COp::LoadBool, Arg::R(reg), Arg::I(1), Arg::I(0));
            }
            Ek::Str(idx) => {
                self.code(COp::LoadK, Arg::R(reg), Arg::K(idx), Arg::I(0));
            }
            Ek::Num(n) => {
                let idx = self.num_const(n);
                self.code(COp::LoadK, Arg::R(reg), Arg::K(idx), Arg::I(0));
            }
            Ek::K(idx) => {
                self.code(COp::LoadK, Arg::R(reg), Arg::K(idx), Arg::I(0));
            }
            Ek::Reloc(pc) => {
                self.fs.code[pc as usize].a = Arg::R(reg);
            }
            Ek::NonReloc(r) => {
                if reg != r {
                    self.code(COp::Mov, Arg::R(reg), Arg::R(r), Arg::I(0));
                }
            }
            _ => {
                // Void or Jump: nothing to write
                return;
            }
        }
        e.k = Ek::NonReloc(reg);
    }

    fn discharge2anyreg(&mut self, e: &mut Desc) {
        if !matches!(e.k, Ek::NonReloc(_)) {
            self.reserveregs(1);
            let r = self.fs.freereg - 1;
            self.discharge2reg(e, r);
        }
    }

    /// 5.1's `exp2reg`.
    fn exp2reg(&mut self, e: &mut Desc, reg: i32) {
        self.discharge2reg(e, reg);
        if let Ek::Jump(pc) = e.k {
            e.t.push(pc as usize);
        }
        if e.hasjumps() {
            let mut p_f = None;
            let mut p_t = None;
            let mut skip_false = None;
            if self.need_value(&e.t) || self.need_value(&e.f) {
                let fj: PatchList = if matches!(e.k, Ek::Jump(_)) {
                    Vec::new()
                } else {
                    self.emit_jmp()
                };
                let (false_label, skip) = self.code_label(reg, false);
                let (true_label, _) = self.code_label(reg, true);
                p_f = Some(false_label as i32);
                p_t = Some(true_label as i32);
                skip_false = skip;
                self.patchtohere(fj);
            }
            let final_label = self.getlabel();
            if let Some(skip) = skip_false {
                self.patch_to(&vec![skip], final_label);
            }
            self.patchlistaux(
                &e.f,
                final_label,
                reg,
                p_f.unwrap_or(final_label),
            );
            self.patchlistaux(
                &e.t,
                final_label,
                reg,
                p_t.unwrap_or(final_label),
            );
        }
        e.f.clear();
        e.t.clear();
        e.k = Ek::NonReloc(reg);
    }

    /// 5.1's `luaK_exp2nextreg`.
    fn exp2nextreg(&mut self, e: &mut Desc) {
        self.dischargevars(e);
        self.freeexp(e);
        self.reserveregs(1);
        let reg = self.fs.freereg - 1;
        self.exp2reg(e, reg);
    }

    /// 5.1's `luaK_exp2anyreg`.
    fn exp2anyreg(&mut self, e: &mut Desc) -> i32 {
        self.dischargevars(e);
        if let Ek::NonReloc(r) = e.k {
            if !e.hasjumps() {
                return r;
            }
            if r > self.fs.nactvar as i32 {
                self.exp2reg(e, r);
                return r;
            }
        }
        self.exp2nextreg(e);
        match e.k {
            Ek::NonReloc(r) => r,
            _ => unreachable!(),
        }
    }

    /// 5.1's `luaK_exp2val`.
    fn exp2val(&mut self, e: &mut Desc) {
        if e.hasjumps() {
            self.exp2anyreg(e);
        } else {
            self.dischargevars(e);
        }
    }

    /// 5.1's `luaK_exp2RK`: returns an RK operand (register or `Arg::K`).
    fn exp2rk(&mut self, e: &mut Desc) -> Arg {
        self.exp2val(e);
        match e.k {
            Ek::Num(n) => {
                let idx = self.num_const(n);
                e.k = Ek::K(idx);
                return Arg::K(idx);
            }
            Ek::True => {
                let idx = self.bool_const(true);
                e.k = Ek::K(idx);
                return Arg::K(idx);
            }
            Ek::False => {
                let idx = self.bool_const(false);
                e.k = Ek::K(idx);
                return Arg::K(idx);
            }
            Ek::Nil => {
                let idx = self.nil_const();
                e.k = Ek::K(idx);
                return Arg::K(idx);
            }
            Ek::Str(idx) => {
                return Arg::K(idx);
            }
            Ek::K(idx) => {
                return Arg::K(idx);
            }
            _ => {}
        }
        let r = self.exp2anyreg(e);
        Arg::R(r)
    }

    /// 5.1's `luaK_storevar`.
    fn storevar(&mut self, var: &Desc, ex: &mut Desc) {
        match var.k {
            Ek::Local(reg) => {
                self.freeexp(ex);
                self.exp2reg(ex, reg);
                return;
            }
            Ek::Upval(u) => {
                let r = self.exp2anyreg(ex);
                self.code(COp::SetUp, Arg::R(r), Arg::U(u), Arg::I(0));
            }
            Ek::Global(k) => {
                let r = self.exp2anyreg(ex);
                self.code(COp::SetGlob, Arg::R(r), Arg::K(k), Arg::I(0));
            }
            Ek::Indexed { table, key } => {
                let v = self.exp2rk(ex);
                self.code(COp::SetTab, Arg::R(table), key, v);
            }
            _ => panic!("invalid var kind to store"),
        }
        self.freeexp(ex);
    }

    /// 5.1's `luaK_self`.
    fn self_op(&mut self, e: &mut Desc, key: &mut Desc) {
        let obj = self.exp2anyreg(e);
        // freeexp(e) on a NonReloc obj: if obj is a temporary it gets freed
        self.free_reg(obj);
        let func = self.fs.freereg;
        self.reserveregs(2);
        let k = self.exp2rk(key);
        self.code(COp::SelfOp, Arg::R(func), Arg::R(obj), k);
        self.freeexp(key);
        e.k = Ek::NonReloc(func);
    }

    /// 5.1's `luaK_indexed`: `t` becomes `t[k]`.
    fn indexed(&mut self, t: &mut Desc, k: &mut Desc) {
        let aux = self.exp2rk(k);
        let table = match t.k {
            Ek::Local(r) => r,
            Ek::NonReloc(r) => r,
            _ => {
                // t was already discharged to a register before `indexed`
                let r = self.exp2anyreg(t);
                r
            }
        };
        t.k = Ek::Indexed { table, key: aux };
    }

    fn invertjump(&mut self, e: &Desc) {
        if let Ek::Jump(pc) = e.k {
            let pc = pc as usize;
            let op = self.fs.code[pc].op;
            let nop = match op {
                COp::BrEqT => COp::BrEqF,
                COp::BrEqF => COp::BrEqT,
                COp::BrLtT => COp::BrLtF,
                COp::BrLtF => COp::BrLtT,
                COp::BrLeT => COp::BrLeF,
                COp::BrLeF => COp::BrLeT,
                COp::BrT => COp::BrF,
                COp::BrF => COp::BrT,
                other => panic!("cannot invert {:?}", other),
            };
            self.fs.code[pc].op = nop;
        }
    }

    /// 5.1's `jumponcond`: emit a branch on `e` going to a placeholder list
    /// when the condition holds.  Returns the patch list (single branch).
    fn jumponcond(&mut self, e: &mut Desc, cond: bool) -> PatchList {
        // if `e` is the result of a `Not` instruction, drop it and invert.
        if let Ek::Reloc(pc) = e.k {
            let pc = pc as usize;
            if self.fs.code[pc].op == COp::Not {
                let b = self.fs.code[pc].b;
                // remove the Not (it must be the last instruction)
                debug_assert_eq!(pc + 1, self.fs.code.len());
                self.fs.code.pop();
                let reg = match b {
                    Arg::R(r) => r,
                    _ => unreachable!(),
                };
                let op = if cond { COp::BrF } else { COp::BrT };
                let pc2 = self.code(op, Arg::R(reg), Arg::I(0), Arg::J(0));
                return vec![pc2];
            }
        }
        self.discharge2anyreg(e);
        let reg = match e.k {
            Ek::NonReloc(r) => r,
            _ => unreachable!(),
        };
        self.freeexp(e);
        // TESTSET: if (falsey(rb) != C) jump.  With C = cond:
        //   cond=1 → jump when rb is truthy? Wait: it jumps when
        //   l_isfalse(rb) != cond.  If cond=1: l_isfalse(rb) != 1 → rb truthy.
        // For goiftrue (cond=0 in 5.1's jumponcond), 5.1 calls
        //   condjump(OP_TESTSET, NO_REG, rb, cond=0) → jump when
        //   l_isfalse(rb) != 0, i.e. when rb is truthy → this is the "false"
        //   list jump.  So `cond` here is 5.1's C argument.
        let op = if cond { COp::BrSetT } else { COp::BrSetF };
        let pc = self.code(op, Arg::R(NO_REG), Arg::R(reg), Arg::J(0));
        vec![pc]
    }

    /// 5.1's `luaK_goiftrue`: append a jump-to-`f` when `e` is false.
    fn goiftrue(&mut self, e: &mut Desc) {
        self.dischargevars(e);
        let mut pc: PatchList = Vec::new();
        match e.k {
            Ek::K(_) | Ek::Num(_) | Ek::True => {
                // always true: no jump
            }
            Ek::Jump(p) => {
                self.invertjump(e);
                pc.push(p as usize);
            }
            _ => {
                pc = self.jumponcond(e, false);
            }
        }
        e.f.append(&mut pc);
        let t = std::mem::take(&mut e.t);
        self.patchtohere(t);
    }

    /// 5.1's `luaK_goiffalse`: append a jump-to-`t` when `e` is true.
    fn goiffalse(&mut self, e: &mut Desc) {
        self.dischargevars(e);
        let mut pc: PatchList = Vec::new();
        match e.k {
            Ek::Nil | Ek::False => {
                // always false: no jump
            }
            Ek::Jump(p) => {
                pc.push(p as usize);
            }
            _ => {
                pc = self.jumponcond(e, true);
            }
        }
        e.t.append(&mut pc);
        let f = std::mem::take(&mut e.f);
        self.patchtohere(f);
    }

    /// 5.1's `codenot`.
    fn codenot(&mut self, e: &mut Desc) {
        self.dischargevars(e);
        match e.k {
            Ek::Nil | Ek::False => {
                e.k = Ek::True;
            }
            Ek::K(_) | Ek::Num(_) | Ek::True => {
                e.k = Ek::False;
            }
            Ek::Jump(_) => {
                self.invertjump(e);
            }
            Ek::Reloc(_) | Ek::NonReloc(_) => {
                self.discharge2anyreg(e);
                let r = match e.k {
                    Ek::NonReloc(r) => r,
                    _ => unreachable!(),
                };
                self.freeexp(e);
                let pc = self.code(COp::Not, Arg::R(0), Arg::R(r), Arg::I(0));
                e.k = Ek::Reloc(pc as i32);
            }
            _ => panic!("cannot negate expression kind"),
        }
        std::mem::swap(&mut e.f, &mut e.t);
        let f = e.f.clone();
        let t = e.t.clone();
        self.removevalues(&f);
        self.removevalues(&t);
    }

    // ---------------- arithmetic / comparison helpers ----------------

    fn constfolding(&mut self, op: COp, e1: &mut Desc, e2: &Desc) -> bool {
        if !e1.is_numeral() || !e2.is_numeral() {
            return false;
        }
        let v1 = match e1.k {
            Ek::Num(v) => v,
            _ => unreachable!(),
        };
        let v2 = match e2.k {
            Ek::Num(v) => v,
            _ => unreachable!(),
        };
        let r = match op {
            COp::Add => v1 + v2,
            COp::Sub => v1 - v2,
            COp::Mul => v1 * v2,
            COp::Div => {
                if v2 == 0.0 {
                    return false;
                }
                v1 / v2
            }
            COp::Mod => {
                if v2 == 0.0 {
                    return false;
                }
                v1 - (v1 / v2).floor() * v2
            }
            COp::Pow => v1.powf(v2),
            COp::Unm => -v1,
            COp::Len => return false,
            _ => unreachable!(),
        };
        if r.is_nan() {
            return false;
        }
        e1.k = Ek::Num(r);
        true
    }

    fn codearith(&mut self, op: COp, e1: &mut Desc, e2: &mut Desc) {
        if self.constfolding(op, e1, e2) {
            return;
        }
        let o2 = if op != COp::Unm && op != COp::Len {
            self.exp2rk(e2)
        } else {
            Arg::I(0)
        };
        let o1 = self.exp2rk(e1);
        // free in the right order (see lcode.c)
        let o1_r = o1.val();
        let o2_r = o2.val();
        if o1_r > o2_r {
            self.freeexp(e1);
            self.freeexp(e2);
        } else {
            self.freeexp(e2);
            self.freeexp(e1);
        }
        let pc = self.code(op, Arg::R(0), o1, o2);
        e1.k = Ek::Reloc(pc as i32);
    }

    /// 5.1's `codecomp`.  `op` is one of `BrEqT/BrSetT`, `BrLtT/BrSetT`,
    /// `BrLeT/BrSetT`; `cond` selects polarity:
    ///   5.1: `codecomp(OP_EQ, 1, e1, e2)` for `==`, `codecomp(OP_EQ, 0, ...)`
    ///   for `~=`.  `OP_LT`/`OP_LE` with `cond=0` are swapped to reverse the
    ///   order (`a > b` → `b < a`), then emitted with `cond=1`.
    fn codecomp(&mut self, op: COp, cond: i32, e1: &mut Desc, e2: &mut Desc) {
        let mut o1 = self.exp2rk(e1);
        let mut o2 = self.exp2rk(e2);
        self.freeexp(e2);
        self.freeexp(e1);
        let mut cond = cond;
        if cond == 0 && op != COp::BrEqT {
            std::mem::swap(&mut o1, &mut o2);
            cond = 1;
        }
        // Pick the branch opcode.
        // `op` is the "true" compare (BrEqT / BrLtT / BrLeT).
        //   cond=1 (==, <, <=): branch when true   → *T
        //   cond=0 (~=): branch when false         → BrEqF
        let bop = match (op, cond) {
            (COp::BrEqT, 1) => COp::BrEqT,
            (COp::BrEqT, 0) => COp::BrEqF,
            (COp::BrLtT, _) => {
                if cond == 1 {
                    COp::BrLtT
                } else {
                    COp::BrLtF
                }
            }
            (COp::BrLeT, _) => {
                if cond == 1 {
                    COp::BrLeT
                } else {
                    COp::BrLeF
                }
            }
            _ => unreachable!(),
        };
        let pc = self.code(bop, o1, o2, Arg::J(0));
        e1.k = Ek::Jump(pc as i32);
    }

    /// 5.1's `luaK_prefix`.
    fn prefix(&mut self, op: UnOp, e: &mut Desc) {
        let mut e2 = Desc::new(Ek::Num(0.0));
        match op {
            UnOp::Neg => {
                if !e.is_numeral() {
                    self.exp2anyreg(e);
                }
                self.codearith(COp::Unm, e, &mut e2);
            }
            UnOp::Not => self.codenot(e),
            UnOp::Len => {
                self.exp2anyreg(e);
                self.codearith(COp::Len, e, &mut e2);
            }
        }
    }

    /// 5.1's `luaK_infix`.
    fn infix(&mut self, op: BinOp, v: &mut Desc) {
        match op {
            BinOp::And => self.goiftrue(v),
            BinOp::Or => self.goiffalse(v),
            BinOp::Concat => self.exp2nextreg(v),
            BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Mod | BinOp::Pow => {
                if !v.is_numeral() {
                    self.exp2rk(v);
                }
            }
            _ => {
                self.exp2rk(v);
            }
        }
    }

    /// 5.1's `luaK_posfix`.
    fn posfix(&mut self, op: BinOp, e1: &mut Desc, e2: &mut Desc) {
        match op {
            BinOp::And => {
                self.dischargevars(e2);
                let f = std::mem::take(&mut e1.f);
                e2.f.extend(f);
                *e1 = e2.clone();
            }
            BinOp::Or => {
                self.dischargevars(e2);
                let t = std::mem::take(&mut e1.t);
                e2.t.extend(t);
                *e1 = e2.clone();
            }
            BinOp::Concat => {
                self.exp2val(e2);
                let mut handled = false;
                if let Ek::Reloc(pc) = e2.k {
                    let pc = pc as usize;
                    if self.fs.code[pc].op == COp::Concat {
                        // merge: e1 must be in a register just below
                        let e1_reg = match e1.k {
                            Ek::NonReloc(r) => r,
                            Ek::Local(r) => r,
                            _ => self.exp2anyreg(e1),
                        };
                        self.freeexp(e1);
                        self.fs.code[pc].b = Arg::R(e1_reg);
                        e1.k = Ek::Reloc(pc as i32);
                        handled = true;
                    }
                }
                if !handled {
                    self.exp2nextreg(e2);
                    self.codearith(COp::Concat, e1, e2);
                }
            }
            BinOp::Add => self.codearith(COp::Add, e1, e2),
            BinOp::Sub => self.codearith(COp::Sub, e1, e2),
            BinOp::Mul => self.codearith(COp::Mul, e1, e2),
            BinOp::Div => self.codearith(COp::Div, e1, e2),
            BinOp::Mod => self.codearith(COp::Mod, e1, e2),
            BinOp::Pow => self.codearith(COp::Pow, e1, e2),
            BinOp::Eq => self.codecomp(COp::BrEqT, 1, e1, e2),
            BinOp::Ne => self.codecomp(COp::BrEqT, 0, e1, e2),
            BinOp::Lt => self.codecomp(COp::BrLtT, 1, e1, e2),
            BinOp::Le => self.codecomp(COp::BrLeT, 1, e1, e2),
            BinOp::Gt => self.codecomp(COp::BrLtT, 0, e1, e2),
            BinOp::Ge => self.codecomp(COp::BrLeT, 0, e1, e2),
        }
    }

    /// 5.1's `luaK_setlist`.
    fn setlist(&mut self, base: i32, nelems: i32, tostore: i32) {
        let c = (nelems - 1) / LFIELDS_PER_FLUSH as i32 + 1;
        let b = if tostore == MULTRET { 0 } else { tostore };
        self.code(
            COp::SetList,
            Arg::R(base),
            Arg::I(b),
            Arg::I(c),
        );
        self.fs.freereg = base + 1;
    }

    /// 5.1's `luaK_ret`.
    fn ret(&mut self, first: i32, nret: i32) {
        // 5.1 stores nret+1 in B, with MULTRET(-1)+1 = 0
        self.code(COp::Return, Arg::R(first), Arg::I(nret + 1), Arg::I(0));
    }
}

fn const_eq(a: &Constant, b: &Constant) -> bool {
    match (a, b) {
        (Constant::Nil, Constant::Nil) => true,
        (Constant::Bool(x), Constant::Bool(y)) => x == y,
        (Constant::Number(x), Constant::Number(y)) => x == y,
        (Constant::String(x), Constant::String(y)) => x == y,
        _ => false,
    }
}

// ============================================================================
// Parser-level rules (the rest of lparser.c)
// ============================================================================

impl Gen {
    // ---------------- scopes / locals ----------------

    fn searchvar(&self, name: &str) -> Option<usize> {
        // Locals pushed for a declaration are not visible in their own
        // initialisers until `adjustlocalvars` activates them.
        for i in (0..self.fs.nactvar).rev() {
            if self.fs.locals[i].name == name {
                return Some(i);
            }
        }
        None
    }

    fn markupval(&mut self, level: usize) {
        // mark the block that contains the local at `level`
        for bl in self.fs.blocks.iter_mut().rev() {
            if bl.nactvar > level {
                continue;
            }
            bl.upval = true;
            break;
        }
    }

    fn new_localvar(&mut self, name: &str) {
        if self.fs.locals.len() >= LUAI_MAXVARS {
            panic!("{}: too many local variables", self.chunkname);
        }
        let reg = (self.fs.locals.len() + 1) as i32;
        self.fs.locals.push(LocalVar {
            name: name.to_string(),
            reg,
            startpc: 0,
        });
    }

    /// 5.1's `adjustlocalvars`.
    fn adjustlocalvars(&mut self, nvars: usize) {
        let start = self.fs.locals.len() - nvars;
        let pc = self.fs.code.len();
        for i in self.fs.locals.len() - nvars..self.fs.locals.len() {
            self.fs.locals[i].startpc = pc;
        }
        let _ = start;
        self.fs.nactvar += nvars;
        debug_assert!(self.fs.nactvar <= self.fs.locals.len());
    }

    /// 5.1's `removevars`.
    fn removevars(&mut self, tolevel: usize) {
        self.fs.locals.truncate(tolevel);
        self.fs.nactvar = tolevel;
    }

    fn enterblock(&mut self, isbreakable: bool) {
        self.fs.blocks.push(BlockCnt {
            breaklist: Vec::new(),
            nactvar: self.fs.locals.len(),
            upval: false,
            isbreakable,
        });
    }

    fn leaveblock(&mut self) {
        let bl = self.fs.blocks.pop().expect("leaveblock without enterblock");
        self.removevars(bl.nactvar);
        if bl.upval {
            self.code(COp::Close, Arg::R(bl.nactvar as i32 + 1), Arg::I(0), Arg::I(0));
        }
        self.fs.freereg = bl.nactvar as i32 + 1;
        self.patchtohere(bl.breaklist);
    }

    // ---------------- upvalue resolution ----------------

    fn indexupvalue(&mut self, instack: bool, idx: i32) -> i32 {
        for (i, u) in self.fs.upvals.iter().enumerate() {
            if u.instack == instack && u.idx == idx {
                return i as i32;
            }
        }
        if self.fs.upvals.len() >= MAX_UPVALUES {
            panic!("{}: too many upvalues", self.chunkname);
        }
        self.fs.upvals.push(UpvalDesc { instack, idx });
        (self.fs.upvals.len() - 1) as i32
    }

    /// 5.1's `singlevaraux`.  Resolves `name` in the current function (and
    /// enclosing functions), recording upvalue captures along the way.
    /// Returns one of: Local(reg), Upval(idx), Global(const index).  For a
    /// global, the constant index is returned separately by the caller.
    fn singlevaraux(&mut self, name: &str, base: bool) -> SV {
        if let Some(i) = self.searchvar(name) {
            let reg = self.fs.locals[i].reg;
            if !base {
                self.markupval(i);
            }
            return SV::Local(reg);
        }
        if self.parents.is_empty() {
            return SV::Global;
        }
        // try enclosing function
        let parent = self.parents.pop().unwrap();
        let saved = std::mem::replace(&mut self.fs, parent);
        let res = self.singlevaraux(name, false);
        let parent = std::mem::replace(&mut self.fs, saved);
        self.parents.push(parent);
        match res {
            SV::Global => SV::Global,
            SV::Local(reg) => {
                // captured as a parent register: parent locals are 1-based
                let idx = self.indexupvalue(true, reg);
                SV::Upval(idx)
            }
            SV::Upval(idx) => {
                let idx = self.indexupvalue(false, idx);
                SV::Upval(idx)
            }
        }
    }

    fn singlevar(&mut self, name: &str) -> Desc {
        match self.singlevaraux(name, true) {
            SV::Local(reg) => Desc::new(Ek::Local(reg)),
            SV::Upval(idx) => Desc::new(Ek::Upval(idx)),
            SV::Global => {
                let k = self.str_const(name.as_bytes());
                Desc::new(Ek::Global(k))
            }
        }
    }

    /// 5.1's `funcname` (for `function a.b.c:d`), returns (desc, needself).
    fn funcname(&mut self, base: &str, dotted: &[String], method: Option<&str>) -> (Desc, bool) {
        let mut v = self.singlevar(base);
        for d in dotted {
            self.field(&mut v, d);
        }
        let mut needself = false;
        if let Some(m) = method {
            needself = true;
            self.field(&mut v, m);
        }
        (v, needself)
    }

    /// 5.1's `field`.
    fn field(&mut self, v: &mut Desc, name: &str) {
        self.exp2anyreg(v);
        let mut key = Desc::new(Ek::Str(self.str_const(name.as_bytes())));
        self.indexed(v, &mut key);
    }

    // ---------------- statements ----------------

    fn stat_block(&mut self, block: &Block) {
        self.enterblock(false);
        self.stat_chunk(block);
        self.leaveblock();
    }

    fn stat_chunk(&mut self, block: &Block) {
        for s in block {
            self.statement(s);
            self.fs.freereg = self.fs.locals.len() as i32 + 1;
        }
    }

    fn statement(&mut self, s: &Stat) {
        match s {
            Stat::Empty => {}
            Stat::Local { names, exprs, .. } => self.localstat(names, exprs),
            Stat::LocalFunc { name, body, .. } => self.localfunc(name, body),
            Stat::FuncDef {
                name,
                dotted,
                method,
                body,
                line,
            } => self.funcstat(name, dotted, method.as_deref(), body, *line),
            Stat::Assign { targets, exprs, .. } => self.assignstat(targets, exprs),
            Stat::Call(e) => self.exprstat_call(e),
            Stat::Do(b) => self.stat_block(b),
            Stat::While { cond, body } => self.whilestat(cond, body),
            Stat::Repeat { body, cond } => self.repeatstat(body, cond),
            Stat::If { arms, else_block } => self.ifstat(arms, else_block.as_ref()),
            Stat::ForNum {
                var,
                init,
                limit,
                step,
                body,
                line,
            } => self.fornum(var, init, limit, step.as_ref(), body, *line),
            Stat::ForIn {
                vars,
                exprs,
                body,
                line,
            } => self.forlist(vars, exprs, body, *line),
            Stat::Return(exprs, _) => self.retstat(exprs),
            Stat::Break(_) => self.breakstat(),
        }
    }

    /// 5.1's `localstat`.
    fn localstat(&mut self, names: &[String], exprs: &[Expr]) {
        let base = self.fs.locals.len();
        for n in names {
            self.new_localvar(n);
        }
        let nvars = names.len();
        let nexps = exprs.len();
        if nexps == 0 {
            let e = Desc::new(Ek::Void);
            self.adjust_assign(nvars, 0, e);
        } else {
            let e = self.explist1(exprs);
            self.adjust_assign(nvars, nexps, e);
        }
        self.adjustlocalvars(nvars);
        let _ = base;
    }

    /// 5.1's `localfunc`.
    fn localfunc(&mut self, name: &str, body: &FuncBody) {
        let reg = self.fs.locals.len() as i32 + 1;
        self.new_localvar(name);
        self.reserveregs(1);
        self.adjustlocalvars(1);
        let mut b = self.body(body, false, body.line);
        let v = Desc::new(Ek::Local(reg));
        self.storevar(&v, &mut b);
        let pc = self.fs.code.len();
        if let Some(last) = self.fs.locals.last_mut() {
            last.startpc = pc;
        }
    }

    /// 5.1's `funcstat`.
    fn funcstat(
        &mut self,
        name: &str,
        dotted: &[String],
        method: Option<&str>,
        body: &FuncBody,
        _line: u32,
    ) {
        let (v, needself) = self.funcname(name, dotted, method);
        let mut b = self.body(body, needself, body.line);
        self.storevar(&v, &mut b);
    }

    /// 5.1's `exprstat` for a call statement: call with zero results.
    fn exprstat_call(&mut self, e: &Expr) {
        let d = self.expr(e);
        if let Ek::Call { pc, .. } = d.k {
            self.fs.code[pc].c = Arg::I(1);
        } else {
            panic!("call statement did not produce a call");
        }
    }

    /// 5.1's `assignment` / expression statement `lhs = rhs`.
    fn assignstat(&mut self, targets: &[Expr], exprs: &[Expr]) {
        // Evaluate LHS descriptors left to right, checking conflicts (5.1's
        // check_conflict): if an earlier indexed target uses a local that is
        // assigned later, the earlier target gets a safe copy in a temp reg.
        let mut lhs: Vec<Desc> = Vec::new();
        let mut saved_copies: Vec<i32> = Vec::new();
        for t in targets {
            let d = self.suffixed_expr(t);
            if let Ek::Local(reg) = d.k {
                // If any earlier indexed target references this local as the
                // table or key register, copy it to a temp so the write is
                // not clobbered by the later assignment.
                let extra = self.fs.freereg;
                let mut conflict = false;
                for l in lhs.iter_mut() {
                    if let Ek::Indexed { table, key } = l.k {
                        if table == reg {
                            conflict = true;
                            l.k = Ek::Indexed {
                                table: extra,
                                key,
                            };
                        }
                        if let Arg::R(r) = key {
                            if r == reg {
                                conflict = true;
                                l.k = Ek::Indexed {
                                    table,
                                    key: Arg::R(extra),
                                };
                            }
                        }
                    }
                }
                if conflict {
                    self.code(COp::Mov, Arg::R(self.fs.freereg), Arg::R(reg), Arg::I(0));
                    self.reserveregs(1);
                    saved_copies.push(reg);
                }
            }
            lhs.push(d);
        }
        let nvars = targets.len();
        let nexps = exprs.len();
        let mut e = if nexps > 0 {
            self.explist1(exprs)
        } else {
            Desc::new(Ek::Void)
        };
        if nexps != nvars {
            self.adjust_assign(nvars, nexps, e.clone());
            if nexps > nvars {
                self.fs.freereg -= (nexps - nvars) as i32;
            }
            // Values are now in their final register slots; store targets in
            // reverse order, as lparser.c does for overlapping assignments.
            self.store_assignment_targets(&lhs, &mut e, nvars);
        } else {
            self.setoneret(&mut e);
            // 5.1 assigns the last var first (`lh->v`), then recurses.  We
            // store from the last target to the first so that overlapping
            // table/local targets behave like 5.1.
            self.storevar(&lhs[nvars - 1], &mut e);
            let mut source = self.fs.freereg - 1;
            for i in (0..nvars - 1).rev() {
                let mut d = Desc::new(Ek::NonReloc(source));
                self.storevar(&lhs[i], &mut d);
                source -= 1;
            }
        }
        let _ = saved_copies;
    }

    fn store_assignment_targets(&mut self, lhs: &[Desc], _e: &mut Desc, nvars: usize) {
        // Values live at R[freereg - nvars .. freereg-1] after adjust_assign
        // (or were folded to temps).  Assign each target its slot.
        let base = self.fs.freereg - nvars as i32;
        for i in (0..nvars).rev() {
            let mut d = Desc::new(Ek::NonReloc(base + i as i32));
            self.storevar(&lhs[i], &mut d);
        }
    }

    /// 5.1's `ifstat`.
    fn ifstat(&mut self, arms: &[(Expr, Block)], else_block: Option<&Block>) {
        let mut escapelist: PatchList = Vec::new();
        let mut flist = self.test_then_block(&arms[0].0, &arms[0].1);
        for (cond, body) in &arms[1..] {
            let mut j = self.emit_jmp();
            escapelist.append(&mut j);
            self.patchtohere(flist);
            flist = self.test_then_block(cond, body);
        }
        if let Some(eb) = else_block {
            let mut j = self.emit_jmp();
            escapelist.append(&mut j);
            self.patchtohere(flist);
            self.stat_block(eb);
        } else {
            escapelist.append(&mut flist);
        }
        self.patchtohere(escapelist);
    }

    /// 5.1's `test_then_block`.
    fn test_then_block(&mut self, cond: &Expr, body: &Block) -> PatchList {
        let condexit = self.cond(cond);
        self.stat_block(body);
        condexit
    }

    /// 5.1's `cond`: expression as condition, return the false-jump list.
    fn cond(&mut self, e: &Expr) -> PatchList {
        let mut v = self.expr(e);
        if let Ek::Nil = v.k {
            v.k = Ek::False;
        }
        self.goiftrue(&mut v);
        std::mem::take(&mut v.f)
    }

    /// 5.1's `whilestat`.
    fn whilestat(&mut self, cond: &Expr, body: &Block) {
        let whileinit = self.getlabel();
        let condexit = self.cond(cond);
        self.enterblock(true);
        self.stat_block(body);
        let mut j = self.emit_jmp();
        self.patchlist(j.clone(), whileinit);
        j.clear();
        self.leaveblock();
        self.patchtohere(condexit);
    }

    /// 5.1's `repeatstat`.
    fn repeatstat(&mut self, body: &Block, cond: &Expr) {
        let repeat_init = self.getlabel();
        self.enterblock(true); // loop block
        self.enterblock(false); // scope block
        self.stat_block(body);
        let condexit = self.cond(cond);
        let scope_upval = self.fs.blocks.last().map(|b| b.upval).unwrap_or(false);
        if !scope_upval {
            self.leaveblock();
            self.patchlist(condexit, repeat_init);
            self.leaveblock();
        } else {
            self.breakstat();
            self.patchtohere(condexit);
            self.leaveblock();
            let j = self.emit_jmp();
            self.patchlist(j, repeat_init);
            self.leaveblock();
        }
    }

    /// 5.1's `breakstat`.
    fn breakstat(&mut self) {
        let mut idx = None;
        let mut upval = false;
        for (i, bl) in self.fs.blocks.iter().enumerate().rev() {
            if bl.isbreakable {
                idx = Some(i);
                break;
            }
            upval |= bl.upval;
        }
        let i = match idx {
            Some(i) => i,
            None => panic!("{}: no loop to break", self.chunkname),
        };
        if upval {
            let nactvar = self.fs.blocks[i].nactvar as i32 + 1;
            self.code(COp::Close, Arg::R(nactvar), Arg::I(0), Arg::I(0));
        }
        let mut j = self.emit_jmp();
        self.fs.blocks[i].breaklist.append(&mut j);
    }

    /// 5.1's `fornum`.
    fn fornum(&mut self, var: &str, init: &Expr, limit: &Expr, step: Option<&Expr>, body: &Block, line: u32) {
        self.enterblock(true);
        let base = self.fs.freereg;
        self.new_localvar("(for index)");
        self.new_localvar("(for limit)");
        self.new_localvar("(for step)");
        self.new_localvar(var);
        // exp1(init)
        let mut e = self.expr(init);
        self.exp2nextreg(&mut e);
        let mut e = self.expr(limit);
        self.exp2nextreg(&mut e);
        if let Some(st) = step {
            let mut e = self.expr(st);
            self.exp2nextreg(&mut e);
        } else {
            let k = self.num_const(1.0);
            self.code(COp::LoadK, Arg::R(self.fs.freereg), Arg::K(k), Arg::I(0));
            self.reserveregs(1);
        }
        self.forbody_full(base, line, 1, true, body);
        self.leaveblock();
    }

    /// 5.1's `forlist`.
    fn forlist(&mut self, vars: &[String], exprs: &[Expr], body: &Block, line: u32) {
        self.enterblock(true);
        let base = self.fs.freereg;
        self.new_localvar("(for generator)");
        self.new_localvar("(for state)");
        self.new_localvar("(for control)");
        for v in vars {
            self.new_localvar(v);
        }
        let nvars = vars.len() + 3;
        let e = self.explist1(exprs);
        let nexps = exprs.len();
        self.adjust_assign(3, nexps, e);
        self.checkstack(3);
        self.forbody_full(base, line, nvars - 3, false, body);
        self.leaveblock();
    }

    /// Combined `forbody` that compiles the loop body.
    fn forbody_full(&mut self, base: i32, _line: u32, nvars: usize, isnum: bool, body: &Block) {
        self.adjustlocalvars(3);
        let (prep_pc, prep_jmp) = if isnum {
            let pc = self.code(COp::ForPrep, Arg::R(base), Arg::J(0), Arg::I(0));
            (Some(pc as i32), Vec::new())
        } else {
            (None, self.emit_jmp())
        };
        self.enterblock(false);
        self.adjustlocalvars(nvars);
        self.reserveregs(nvars as i32);
        self.stat_chunk(body);
        self.leaveblock();
        if isnum {
            let p = prep_pc.unwrap();
            let loop_pc = self.code(COp::ForLoop, Arg::R(base), Arg::J(0), Arg::I(0)) as i32;
            // ForPrep subtracts the step, then transfers to ForLoop for the
            // first bounds check; ForLoop sends successful iterations to the
            // first body instruction.
            self.fs.code[p as usize].b = Arg::J(loop_pc);
            self.fs.code[loop_pc as usize].b = Arg::J(p + 1);
        } else {
            let body_start = prep_jmp[0] as i32 + 1;
            let tfor_pc = self.code(
                COp::TForLoop,
                Arg::R(base),
                Arg::J(body_start),
                Arg::I(nvars as i32),
            ) as i32;
            // The initial jump skips the body on entry; TForLoop then branches
            // directly back to its first instruction in the canonical ISA.
            self.patchlist(prep_jmp, tfor_pc);
        }
    }

    // ---------------- returns / calls ----------------

    /// 5.1's `retstat`.
    fn retstat(&mut self, exprs: &[Expr]) {
        let (first, mut nret): (i32, i32);
        if exprs.is_empty() {
            first = 1;
            nret = 0;
        } else {
            let mut e = self.explist1(exprs);
            nret = exprs.len() as i32;
            if e.k.hasmultret() {
                self.setmultret(&mut e);
                if nret == 1 {
                    if let Ek::Call { pc, .. } = &e.k {
                        self.fs.code[*pc].op = COp::TailCall;
                    }
                }
                // The final call/vararg is open, but preceding expressions
                // in the return list were already placed immediately after
                // the active locals. Return from that first result register,
                // not from the final call's base (which would drop all earlier
                // return expressions).
                first = self.fs.nactvar as i32 + 1;
                nret = MULTRET;
            } else if nret == 1 {
                first = self.exp2anyreg(&mut e);
            } else {
                self.exp2nextreg(&mut e);
                first = self.fs.locals.len() as i32 + 1;
            }
        }
        self.ret(first, nret);
    }

    /// 5.1's `funcargs` + call emission.  `f` holds the function descriptor
    /// in a register; emits `Call`/`MethodCall` and returns the call desc.
    fn funcargs(&mut self, f: &mut Desc, args: &[Expr]) -> Desc {
        let base = match f.k {
            Ek::NonReloc(r) => r,
            _ => self.exp2anyreg(f),
        };
        let mut args_desc = if args.is_empty() {
            Desc::new(Ek::Void)
        } else {
            self.explist1(args)
        };
        let nparams;
        if args_desc.k.hasmultret() {
            self.setmultret(&mut args_desc);
            nparams = MULTRET;
        } else {
            if !matches!(args_desc.k, Ek::Void) {
                self.exp2nextreg(&mut args_desc);
            }
            nparams = self.fs.freereg - (base + 1);
        }
        let b = if nparams == MULTRET { 0 } else { nparams + 1 };
        let pc = self.code(COp::Call, Arg::R(base), Arg::I(b), Arg::I(2));
        self.fs.freereg = base + 1;
        Desc::new(Ek::Call {
            a: base,
            nresults: 1,
            pc,
        })
    }

    // ---------------- expressions ----------------

    /// 5.1's `explist1`: evaluates a comma list, leaving all but the last in
    /// registers (via exp2nextreg); returns the last expression's descriptor.
    fn explist1(&mut self, exprs: &[Expr]) -> Desc {
        let mut d = Desc::new(Ek::Void);
        for (i, e) in exprs.iter().enumerate() {
            if i > 0 {
                self.exp2nextreg(&mut d);
            }
            d = self.expr(e);
        }
        d
    }

    /// 5.1's `adjust_assign`.
    fn adjust_assign(&mut self, nvars: usize, nexps: usize, mut e: Desc) {
        let mut extra = nvars as i32 - nexps as i32;
        if e.k.hasmultret() {
            extra += 1; // includes call itself
            if extra < 0 {
                extra = 0;
            }
            self.setreturns(&mut e, extra);
            if extra > 1 {
                self.reserveregs(extra - 1);
            }
        } else {
            if !matches!(e.k, Ek::Void) {
                self.exp2nextreg(&mut e);
            }
            if extra > 0 {
                let reg = self.fs.freereg;
                self.reserveregs(extra);
                self.emit_nil(reg, extra);
            }
        }
    }

    /// 5.1's `primaryexp` / `suffixed_expr`: resolve a prefix expression and
    /// apply any suffixes (`.field`, `[k]`, `:method(...)`, `(...)`).  Stops
    /// at the first operator not handled here (needed for LHS targets, which
    /// are not full call-chains but can include field/index).  For an
    /// expression used as an LHS we only want the field/index prefixes, but a
    /// call in the middle would have been parsed as a `Call` expr already.
    fn suffixed_expr(&mut self, e: &Expr) -> Desc {
        // Re-interpret the AST node directly: since parser already built the
        // suffix chain into the AST (`Field/Index/Call/MethodCall`), we can
        // just evaluate it.  For an assignment target that is `a.b` or
        // `a[k]`, evaluating `e` yields an Indexed desc.
        self.expr(e)
    }

    /// 5.1's `expr` / `subexpr`: precedence climbing over the AST (the parser
    /// already grouped binary operators by precedence, so we just walk the
    /// tree in post-order).  `and`/`or` still need the infix/posfix dance to
    /// get 5.1's exact jump-list behavior.
    fn expr(&mut self, e: &Expr) -> Desc {
        match e {
            Expr::Nil => Desc::new(Ek::Nil),
            Expr::True => Desc::new(Ek::True),
            Expr::False => Desc::new(Ek::False),
            Expr::Num(n) => Desc::new(Ek::Num(*n)),
            Expr::Str(s) => Desc::new(Ek::Str(self.str_const(s))),
            Expr::Vararg => {
                if !self.fs.is_vararg {
                    panic!(
                        "{}: cannot use '...' outside a vararg function",
                        self.chunkname
                    );
                }
                let pc = self.code(COp::VarArg, Arg::R(0), Arg::I(1), Arg::I(0));
                Desc::new(Ek::VarArg { pc })
            }
            Expr::Name(name) => self.singlevar(name),
            Expr::Paren(inner) => {
                let mut d = self.expr(inner);
                self.dischargevars(&mut d);
                d
            }
            Expr::Field { obj, name, .. } => {
                let mut d = self.expr(obj);
                self.field(&mut d, name);
                d
            }
            Expr::Index { obj, key, .. } => {
                let mut t = self.expr(obj);
                self.exp2anyreg(&mut t);
                let mut k = self.expr(key);
                self.exp2val(&mut k);
                self.indexed(&mut t, &mut k);
                t
            }
            Expr::Call { func, args, .. } => {
                let mut f = self.expr(func);
                self.exp2nextreg(&mut f);
                self.funcargs(&mut f, args)
            }
            Expr::MethodCall {
                obj,
                method,
                args,
                ..
            } => {
                let mut o = self.expr(obj);
                let mut key = Desc::new(Ek::Str(self.str_const(method.as_bytes())));
                self.self_op(&mut o, &mut key);
                self.funcargs(&mut o, args)
            }
            Expr::Table {
                fields,
                array_len,
                hash_len,
                ..
            } => self.table_constructor(fields, *array_len, *hash_len),
            Expr::Func(body) => self.body(body, false, body.line),
            Expr::Un { op, e, .. } => {
                let mut v = self.expr(e);
                self.prefix(*op, &mut v);
                v
            }
            Expr::Bin { op, lhs, rhs, .. } => match op {
                BinOp::And | BinOp::Or => {
                    let mut v1 = self.expr(lhs);
                    self.infix(*op, &mut v1);
                    let mut v2 = self.expr(rhs);
                    self.posfix(*op, &mut v1, &mut v2);
                    v1
                }
                _ => {
                    let mut v1 = self.expr(lhs);
                    self.infix(*op, &mut v1);
                    let mut v2 = self.expr(rhs);
                    self.posfix(*op, &mut v1, &mut v2);
                    v1
                }
            },
        }
    }

    /// 5.1's `constructor`.
    fn table_constructor(&mut self, fields: &[TableField], array_len: usize, hash_len: usize) -> Desc {
        let pc = self.code(COp::NewTab, Arg::R(0), Arg::I(0), Arg::I(0));
        let mut t = Desc::new(Ek::Reloc(pc as i32));
        self.exp2nextreg(&mut t);
        let table_reg = match t.k {
            Ek::NonReloc(r) => r,
            _ => unreachable!(),
        };
        let mut na = 0usize;
        let mut nh = 0usize;
        let mut tostore = 0usize;
        let mut pending: Option<Desc> = None;
        for f in fields {
            match f {
                TableField::Pos(val) => {
                    // closelistfield
                    if pending.is_some() {
                        if let Some(mut v) = pending.take() {
                            self.exp2nextreg(&mut v);
                            if tostore == LFIELDS_PER_FLUSH {
                                self.setlist(table_reg, na as i32, tostore as i32);
                                tostore = 0;
                            }
                        }
                    }
                    pending = Some(self.expr(val));
                    na += 1;
                    tostore += 1;
                }
                TableField::Bracket { key, val } => {
                    if pending.is_some() {
                        if let Some(mut v) = pending.take() {
                            self.exp2nextreg(&mut v);
                            if tostore == LFIELDS_PER_FLUSH {
                                self.setlist(table_reg, na as i32, tostore as i32);
                                tostore = 0;
                            }
                        }
                    }
                    let reg = self.fs.freereg;
                    let mut kd = self.expr(key);
                    self.exp2val(&mut kd);
                    let rkkey = self.exp2rk(&mut kd);
                    let mut vd = self.expr(val);
                    let vv = self.exp2rk(&mut vd);
                    self.code(COp::SetTab, Arg::R(table_reg), rkkey, vv);
                    self.fs.freereg = reg;
                    nh += 1;
                }
                TableField::Named { name, val } => {
                    if pending.is_some() {
                        if let Some(mut v) = pending.take() {
                            self.exp2nextreg(&mut v);
                            if tostore == LFIELDS_PER_FLUSH {
                                self.setlist(table_reg, na as i32, tostore as i32);
                                tostore = 0;
                            }
                        }
                    }
                    let reg = self.fs.freereg;
                    let mut kd = Desc::new(Ek::Str(self.str_const(name.as_bytes())));
                    let rkkey = self.exp2rk(&mut kd);
                    let mut vd = self.expr(val);
                    let vv = self.exp2rk(&mut vd);
                    self.code(COp::SetTab, Arg::R(table_reg), rkkey, vv);
                    self.fs.freereg = reg;
                    nh += 1;
                }
            }
        }
        // lastlistfield
        if tostore > 0 {
            if let Some(mut v) = pending.take() {
                if v.k.hasmultret() {
                    self.setmultret(&mut v);
                    self.setlist(table_reg, na as i32, MULTRET);
                    na -= 1;
                } else {
                    if !matches!(v.k, Ek::Void) {
                        self.exp2nextreg(&mut v);
                    }
                    self.setlist(table_reg, na as i32, tostore as i32);
                }
            } else {
                // A record field followed the final list field: all list
                // values are already closed into registers, but still need a
                // final SETLIST flush.
                self.setlist(table_reg, na as i32, tostore as i32);
            }
        }
        let _ = (array_len, hash_len);
        let fb_na = int2fb(na as u32);
        let fb_nh = int2fb(nh as u32);
        self.fs.code[pc].b = Arg::I(fb_na as i32);
        self.fs.code[pc].c = Arg::I(fb_nh as i32);
        // The table descriptor `t` is now NonReloc(table_reg); but 5.1's
        // constructor returns `t` as VNONRELOC at the fixed register (since
        // exp2nextreg fixed it). Good.
        t
    }

    /// 5.1's `body`: compile a function body into a child proto, returning a
    /// `Reloc` expression pointing at the `Closure` instruction.
    fn body(&mut self, body: &FuncBody, needself: bool, line: u32) -> Desc {
        // Build the child FuncState.
        let mut child = FuncState::new();
        child.is_vararg = body.is_vararg;
        child.line_defined = line;
        child.last_line_defined = line;
        // Push current fs onto the parent stack; install child.
        let saved = std::mem::replace(&mut self.fs, child);
        self.parents.push(saved);

        // `parser::func_body` inserts the implicit `self` at the head of
        // `params` for method definitions, matching lparser.c's registration
        // order. Do not add it a second time here.
        debug_assert!(
            !needself || body.params.first().map(String::as_str) == Some("self"),
            "method body must have the implicit self parameter first"
        );
        let nparams = body.params.len();
        for p in &body.params {
            self.new_localvar(p);
        }
        self.adjustlocalvars(nparams);
        self.reserveregs(nparams as i32);
        self.fs.param_count = nparams as u8;
        // compile body
        self.stat_chunk(&body.body);
        // final return
        self.ret(1, 0);

        // Pop child, restore parent.
        let mut child_fs = std::mem::replace(&mut self.fs, self.parents.pop().unwrap());
        // Build AsmProto; children are already in self.done (post-order).
        let upvals: Vec<(bool, i32)> = child_fs
            .upvals
            .iter()
            .map(|u| (u.instack, u.idx))
            .collect();
        let proto = AsmProto {
            code: std::mem::take(&mut child_fs.code),
            constants: std::mem::take(&mut child_fs.constants),
            children: std::mem::take(&mut child_fs.children),
            upvals,
            param_count: child_fs.param_count,
            is_vararg: child_fs.is_vararg,
            max_stack: child_fs.max_stack.max(2) as u8,
        };
        let pid = self.done.len();
        self.done.push(proto);
        // Emit Closure in the parent.
        let pc = self.code(COp::Closure, Arg::R(0), Arg::P(pid as i32), Arg::I(0));
        // Record child in parent's children list for the program tree.
        self.fs.children.push(pid);
        Desc::new(Ek::Reloc(pc as i32))
    }
}

enum SV {
    Local(i32),
    Upval(i32),
    Global,
}

/// Entry point: compile a parsed chunk.
pub fn compile(chunk: &Chunk, chunkname: &str) -> Program {
    let mut g = Gen::new(chunkname);
    // main chunk is always vararg
    g.fs.is_vararg = true;
    g.stat_chunk(&chunk.block);
    g.ret(1, 0);
    let root_fs = std::mem::replace(&mut g.fs, FuncState::new());
    let proto = AsmProto {
        code: root_fs.code,
        constants: root_fs.constants,
        children: root_fs.children,
        upvals: Vec::new(),
        param_count: 0,
        is_vararg: true,
        max_stack: root_fs.max_stack.max(2) as u8,
    };
    // fixed: root_fs moved
    let _ = &proto;
    let root_id = g.done.len();
    g.done.push(proto);
    Program {
        protos: g.done,
        root: root_id,
    }
}

// keep parser imports used
#[allow(dead_code)]
fn _unused(_: UnOp, _: TableField) {}
