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
    // Upstream matches `"IB_MAX_CFLOW_START"` / `"IB_MAX_CFLOW_END"`, but the
    // second name *contains* the first one, and `case` in C# is an equality
    // test on the full string — so `END` only ever matches its own arm. The
    // port has to be explicit about that: testing `contains("IB_MAX_CFLOW")`
    // would treat every END as a fresh START and recurse forever.
    let mut start: Option<usize> = None;
    let mut i = 0;
    while i + 1 < code.ins.len() {
        let is_gget = code.ins[i].ins.opcode == Opcode::GetGlobal;
        let is_call = code.ins[i + 1].ins.opcode == Opcode::Call;
        if is_gget && is_call {
            if let Some(name) = const_name(p, code.ins[i].ins.b) {
                let marker = match name.as_str() {
                    "IB_MAX_CFLOW_START" => Some(true),
                    "IB_MAX_CFLOW_END" => Some(false),
                    _ => None,
                };
                match marker {
                    Some(true) => {
                        start = Some(i);
                        has_cflow = true;
                        neutralize(&mut code, i);
                    }
                    Some(false) => {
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
                        // an END closes the region: a later block has to open
                        // with its own START, exactly like upstream's
                        // `CBegin` being overwritten only on START
                        start = None;
                        neutralize(&mut code, i);
                    }
                    None => {}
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

/// `TestSpam.DoInstructions`.
///
/// Upstream clones each comparison into a group and points junk jumps at
/// `Instructions[Random.Next(0, i - 2)]`. Those junk jumps are *reachable* —
/// a Lua 5.1 comparison skips the following instruction when the condition
/// differs from `A`, so `cmp; JMP correct; JMP junk` really does run `JMP junk`
/// — which is why the original occasionally produces bytecode that only runs
/// by luck, and why it can also throw (`Random.Next(0, n)` itself throws for
/// `n <= 0`).
///
/// The port keeps the *shape* (clone the comparison, re-evaluate it, grow the
/// group recursively, leave junk in the chunk) but makes the control flow
/// provable: the true branch of the original is redirected through the clone,
/// and the clone ends with an explicit `JMP true_target` / `JMP fall_through`
/// pair. The junk is appended after that terminator, so it can never run.
///
/// A comparison therefore gets evaluated twice on the true path, and the group
/// grows by a factor of 3 per round, exactly like the original's `for j < 3`.
pub fn test_spam(
    code: &mut Code,
    slice: &std::ops::Range<usize>,
    rng: &mut DotNetRandom,
    opts: &Opts,
) -> usize {
    let mut total = 0;
    let lo = slice.start.min(code.ins.len());
    let hi = slice.end.min(code.ins.len());
    let originals: Vec<usize> = (lo..hi)
        .filter(|i| is_testlike(code.ins[*i].ins.opcode))
        .collect();

    for &pos in originals.iter().rev() {
        let mut group: Vec<usize> = Vec::new();
        if let Some(c) = add_tv_group(code, pos, rng) {
            group.push(c);
            total += 1;
        }
        for _ in 1..opts.spam_rounds.max(1) {
            let mut grown = Vec::new();
            for g in &group {
                if let Some(c) = add_tv_group(code, *g, rng) {
                    grown.push(c);
                    total += 1;
                }
            }
            if grown.is_empty() {
                break;
            }
            group = grown;
        }
    }
    total
}

fn is_testlike(op: Opcode) -> bool {
    matches!(
        op,
        Opcode::Eq | Opcode::Lt | Opcode::Le | Opcode::Test | Opcode::TestSet
    )
}

/// One `AddTVGroup(test)`: append `clone; JMP true; JMP fall_through; JMP junk`
/// and redirect the original true branch through the clone. Returns the index
/// of the clone.
///
/// Lua 5.1 semantics used here: `EQ A B C` skips the next instruction when
/// `(B == C) ~= A`, so the `JMP` right after a comparison is taken exactly
/// when the condition matches `A`. The clone keeps `A/B/C` verbatim — `A` is
/// the polarity for comparisons and `C` is a *register* for `TEST`/`TESTSET`,
/// so rewriting either of them breaks the program.
fn add_tv_group(code: &mut Code, pos: usize, rng: &mut DotNetRandom) -> Option<usize> {
    if !is_testlike(code.ins[pos].ins.opcode) {
        return None;
    }
    let paired = pos + 1;
    if paired >= code.ins.len() || code.ins[paired].ins.opcode != Opcode::Jmp {
        return None;
    }
    let true_target = code.ins[paired].target?;
    let fall_through = paired + 1;

    let clone = code.ins.len();
    code.push(Ins {
        ins: code.ins[pos].ins.clone(),
        target: None,
    });
    code.push(jump_to(true_target));
    code.push(jump_to(fall_through));
    // unreachable noise, kept because the original leaves junk behind too
    let junk_at = if pos > 2 { rng.next(pos as i32 - 2) as usize } else { 0 };
    code.push(jump_to(junk_at));

    // the original's true path now detours through the clone
    code.ins[paired].target = Some(clone);
    Some(clone)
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
