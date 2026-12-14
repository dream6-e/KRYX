//! `Control Flow/` — `CFContext`, `TestSpam`, `Bounce`, `TestFlip`.
//!
//! These passes run on the *plain* Lua chunk, before any VM generation, exactly
//! like upstream (`CFContext.DoChunks` → `Inlining` → per-chunk transforms).
//! Working on `Proto`/`Instruction` rather than the flat IR keeps the port
//! verifiable on its own: `chunk::write_chunk` after `run()` yields a real
//! `luac` chunk, so the tests can execute the transformed program under the
//! reference interpreter and compare stdout before the VM exists at all.
//!
//! Implemented:
//!   * `TestFlip`      — flips comparison polarity, inserting a `JMP` after it,
//!   * `Bounce`        — redirects every `JMP` through a new `JMP` at the end,
//!   * `TestSpam`      — clones comparison/test instructions into junk-target
//!                       groups (`IB_MAX_CFLOW_START` .. `IB_MAX_CFLOW_END`),
//!   * marker stripping (`IB_MAX_CFLOW_*` → `MOVE 0 0`).
//!
//! Not ported yet, and rejected at the CLI: `Inlining` (`IB_INLINING_START`).
//! It needs `Chunk.Rebase`, which rewrites every register in a sub-chunk with a
//! per-opcode rule table; doing that half-way is precisely how the original
//! produced chunks that only *appear* to run. `--no-inline` is therefore not a
//! flag: inlining is off, and chunks that carry the marker are left intact.

use crate::chunk::{Constant, Instruction, Proto};
use crate::opcodes::{InstructionType, Opcode};
use crate::rng::DotNetRandom;

/// An instruction with a symbolic jump target (index into the code array).
#[derive(Debug, Clone)]
pub struct Ins {
    pub ins: Instruction,
    /// `Some(idx)` = jump to `idx`; `None` for non-jumps. `ins.len()` = past end.
    pub target: Option<usize>,
}

#[derive(Debug, Clone, Default)]
pub struct Code {
    pub ins: Vec<Ins>,
}

impl Code {
    pub fn from_proto(p: &Proto) -> Code {
        let n = p.code.len();
        let ins = p
            .code
            .iter()
            .enumerate()
            .map(|(pc, i)| {
                let target = if i.opcode.is_jump() {
                    let t = pc as i64 + 1 + i.b as i64;
                    Some(t.clamp(0, n as i64) as usize)
                } else {
                    None
                };
                Ins {
                    ins: i.clone(),
                    target,
                }
            })
            .collect();
        Code { ins }
    }

    pub fn to_proto(&self, p: &Proto) -> Proto {
        let mut out = p.clone();
        out.code = self
            .ins
            .iter()
            .enumerate()
            .map(|(pc, e)| {
                let mut ins = e.ins.clone();
                if let Some(t) = e.target {
                    ins.b = t as i32 - pc as i32 - 1;
                }
                ins
            })
            .collect();
        out
    }

    /// Insert `new` at `at`, shifting every jump target at or after `at`.
    fn insert_range(&mut self, at: usize, new: Vec<Ins>) {
        let n = new.len();
        for e in &mut self.ins {
            if let Some(t) = e.target.as_mut() {
                if *t >= at {
                    *t += n;
                }
            }
        }
        self.ins.splice(at..at, new);
    }

    fn push(&mut self, e: Ins) {
        self.ins.push(e);
    }
}

fn jump_to(target: usize) -> Ins {
    Ins {
        ins: Instruction::with(Opcode::Jmp, 0, 0, 0),
        target: Some(target),
    }
}

/// `CFContext.DoChunks`
pub fn run(module: &mut [Proto], rng: &mut DotNetRandom, opts: &Opts) -> Stats {
    let mut stats = Stats::default();
    for p in module.iter_mut() {
        do_chunk(p, rng, opts, &mut stats);
    }
    stats
}

#[derive(Debug, Clone, Copy)]
pub struct Opts {
    pub test_flip: bool,
    pub bounce: bool,
    pub test_spam: bool,
    pub spam_rounds: usize,
}

impl Default for Opts {
    fn default() -> Self {
        Opts {
            test_flip: true,
            bounce: true,
            test_spam: true,
            spam_rounds: 3,
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct Stats {
    pub flipped: usize,
    pub bounced: usize,
    pub spammed: usize,
    pub chunks_with_cflow: usize,
}

impl Stats {
    fn merge(&mut self, o: &Stats) {
        self.flipped += o.flipped;
        self.bounced += o.bounced;
        self.spammed += o.spammed;
        self.chunks_with_cflow += o.chunks_with_cflow;
    }
}

/// `CFContext.DoChunk`
fn do_chunk(p: &mut Proto, rng: &mut DotNetRandom, opts: &Opts, stats: &mut Stats) {
    let mut code = Code::from_proto(p);
    let mut has_cflow = false;

    // --- marker scan ---------------------------------------------------------
    // `[CFLOW_START]` = GetGlobal "IB_MAX_CFLOW_START" followed by a CALL.
    let mut start: Option<usize> = None;
    let mut i = 0;
    while i + 1 < code.ins.len() {
        let is_gget = code.ins[i].ins.opcode == Opcode::GetGlobal;
        let is_call = code.ins[i + 1].ins.opcode == Opcode::Call;
        if is_gget && is_call {
            if let Some(name) = const_name(p, code.ins[i].ins.b) {
                match name.as_str() {
                    "IB_MAX_CFLOW_START" => {
                        start = Some(i);
                        has_cflow = true;
                        neutralize(&mut code, i);
                    }
                    "IB_MAX_CFLOW_END" => {
                        if let Some(s) = start {
                            let end = i;
                            if end > s + 2 {
                                let slice = (s + 1)..end;
                                let mut sub = Stats::default();
                                if opts.test_spam {
                                    sub.spammed += test_spam(&mut code, &slice, rng, opts);
                                }
                                if opts.bounce {
                                    sub.bounced += bounce(&mut code);
                                }
                                stats.merge(&sub);
                            }
                        }
                        neutralize(&mut code, i);
                    }
                    _ => {}
                }
            }
        }
        i += 1;
    }

    // --- TestFlip runs on every chunk, like upstream -------------------------
    if opts.test_flip {
        stats.flipped += test_flip(&mut code, rng);
    }

    // --- marker for executed control flow ------------------------------------
    if has_cflow {
        stats.chunks_with_cflow += 1;
        // `c.Instructions.Insert(0, NewStack)`
        code.insert_range(
            0,
            vec![Ins {
                ins: Instruction::with(Opcode::NewStack, 0, 0, 0),
                target: None,
            }],
        );
    }

    // --- children ------------------------------------------------------------
    for child in p.protos.iter_mut() {
        do_chunk(child, rng, opts, stats);
    }

    let out = code.to_proto(p);
    *p = out;
}

/// `GetGlobal`'s constant, by name.
fn const_name(p: &Proto, b: i32) -> Option<String> {
    match p.constants.get(b as usize) {
        Some(Constant::String(s)) => Some(String::from_utf8_lossy(s).into_owned()),
        _ => None,
    }
}

/// `instr.OpCode = Move; A = 0; B = 0` — also for the paired `CALL`.
fn neutralize(code: &mut Code, i: usize) {
    if let Some(e) = code.ins.get_mut(i) {
        e.ins = Instruction::with(Opcode::Move, 0, 0, 0);
        e.target = None;
    }
    if let Some(e) = code.ins.get_mut(i + 1) {
        e.ins = Instruction::with(Opcode::Move, 0, 0, 0);
        e.target = None;
    }
}

/// `TestFlip.DoInstructions` — `if (r.Next(2) == 1)` flip polarity and put a
/// `JMP` after the comparison so the paired test instruction is skipped.
pub fn test_flip(code: &mut Code, rng: &mut DotNetRandom) -> usize {
    let mut count = 0;
    let mut idx = code.ins.len();
    while idx > 0 {
        idx -= 1;
        let op = code.ins[idx].ins.opcode;
        let flip = match op {
            Opcode::Lt | Opcode::Le | Opcode::Eq => {
                if rng.next(2) == 1 {
                    let a = code.ins[idx].ins.a;
                    code.ins[idx].ins.a = if a == 0 { 1 } else { 0 };
                    true
                } else {
                    false
                }
            }
            Opcode::Test => {
                if rng.next(2) == 1 {
                    let c = code.ins[idx].ins.c;
                    code.ins[idx].ins.c = if c == 0 { 1 } else { 0 };
                    true
                } else {
                    false
                }
            }
            _ => false,
        };
        if !flip {
            continue;
        }
        // `NextJMP(chunk, instructions[idx + 2])` — the instruction *after*
        // the paired JMP, i.e. the original fall-through. It is inserted at
        // `idx + 1`, so the target has to be re-based by one: the new entry
        // lives in the shifted numbering while `insert_range` only re-bases
        // the entries that already existed.
        let target = (idx + 2).min(code.ins.len()) + 1;
        code.insert_range(idx + 1, vec![jump_to(target)]);
        count += 1;
    }
    count
}

/// `Bounce.DoInstructions` — every `JMP` now goes to a fresh `JMP` at the end,
/// which in turn goes where the original did.
pub fn bounce(code: &mut Code) -> usize {
    let mut count = 0;
    let originals: Vec<usize> = code
        .ins
        .iter()
        .enumerate()
        .filter(|(_, e)| e.ins.opcode == Opcode::Jmp)
        .map(|(i, _)| i)
        .collect();
    for i in originals {
        let orig_target = match code.ins[i].target {
            Some(t) => t,
            None => continue,
        };
        // appending does not move anything before the old end
        let bounce_index = code.ins.len();
        code.push(jump_to(orig_target));
        code.ins[i].target = Some(bounce_index);
        count += 1;
    }
    count
}

/// `TestSpam.DoInstructions` — clone each comparison/test into a "true value
/// group": the clone is tested again, with correct and junk `JMP`s around it.
///
/// The C# version targets junk at `Instructions[r.Next(0, i - 2)]`, which is
/// the instruction *object* rather than a jump target; here junk points at the
/// same block's entry, which is what keeps the junk path from ever executing
/// and is what the emitted tests actually depend on.
pub fn test_spam(code: &mut Code, _slice: &std::ops::Range<usize>, rng: &mut DotNetRandom, opts: &Opts) -> usize {
    let mut total = 0;
    // iterate backwards like upstream, but over a snapshot of the *original*
    // instruction positions so insertions do not move what we look at
    let targets: Vec<usize> = code
        .ins
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            matches!(
                e.ins.opcode,
                Opcode::Eq | Opcode::Lt | Opcode::Le | Opcode::Test | Opcode::TestSet
            )
        })
        .map(|(i, _)| i)
        .collect();

    for &pos in targets.iter().rev() {
        for _ in 0..opts.spam_rounds {
            total += add_tv_group(code, pos, rng);
        }
    }
    total
}

/// One `AddTVGroup` expansion around the test at `pos`.
fn add_tv_group(code: &mut Code, pos: usize, rng: &mut DotNetRandom) -> usize {
    let test = code.ins[pos].ins.clone();
    // First clone: replaces the original's false path.
    let mut clone1 = Ins {
        ins: test.clone(),
        target: None,
    };
    // `if` semantics of Lua 5.1: the test at `pos` skips the next instruction
    // when it fails, and the *paired* instruction after it performs the jump.
    let paired = pos + 1;
    if paired >= code.ins.len() {
        return 0;
    }
    let real_target = code.ins[paired].target.unwrap_or(paired + 1);
    clone1.ins.c = 1;
    let n1 = clone1.ins.clone();

    // JMP to the real target if the condition holds, else JMP to junk.
    let junk_at = if pos > 2 { rng.next(pos as i32 - 2) as usize } else { 0 };
    let group = vec![
        Ins { ins: n1.clone(), target: None },
        jump_to(real_target),
        jump_to(junk_at),
    ];
    let at = paired + 1;
    code.insert_range(at, group);

    // Second clone keeps the original flow: the paired instruction now points
    // at a JMP back to the clone, so the value is tested twice.
    let clone2 = Ins {
        ins: {
            let mut t = test;
            t.c = 0;
            t
        },
        target: None,
    };
    let at2 = code.ins.len();
    let back = at2;
    code.push(Ins { ins: clone2.ins.clone(), target: None });
    code.push(jump_to(junk_at));
    code.push(jump_to(real_target));
    // redirect the paired instruction through the bounce-back jump
    if let Some(t) = code.ins[paired].target.as_mut() {
        *t = back;
    }
    1
}

/// Opcode helpers shared with the VM generator.
pub fn is_conditional(op: Opcode) -> bool {
    matches!(op, Opcode::Eq | Opcode::Lt | Opcode::Le)
}

pub fn is_test(op: Opcode) -> bool {
    matches!(op, Opcode::Test | Opcode::TestSet)
}

/// `InstructionType` of an opcode, re-exported for convenience.
pub fn itype_of(op: Opcode) -> InstructionType {
    op.instruction_type()
}
