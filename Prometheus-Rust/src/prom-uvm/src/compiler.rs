//! prom-uvm compiler: `prom-core` AST -> own register IR (PLAN §10).
//!
//! Reuse boundary (D0, PLAN §2.3/§10.1): the frontend (lex/parse/ast/bind in
//! `prom-core`) is reused to parse stage-1 code; everything from here on —
//! IR, register allocation, constant pool — is new code. Nothing from
//! `prom-core/src/vm/` is called or copied.
//!
//! Phase 2 (PLAN §15): the common Luau surface needed by generated stage-1
//! code — calls (incl. method calls and tail calls), table constructors and
//! indexing, closures with cell-boxed locals/upvalues, vararg, multi-value
//! contexts (local/assignment/return/call args), numeric and generic for,
//! repeat, compound assignment, and/or + if-expressions. Constructs outside
//! that surface (Luau class syntax — the frontend is invoked with classes
//! disabled — is the main one) still fail with an explicit error, never a
//! silent skip or miscompile (PLAN §10.1).
//!
//! Calling convention (PLAN §8): a call is compiled into a register window
//! [func, arg1, arg2, ...]. `Call` truncates/pads results to an exact count
//! or, with -1, leaves them open and publishes the end in the frame `top`;
//! `Return`/`Vararg` understand the same open encoding. Every local lives
//! in a frame cell (shared by closures that capture it); a `Cell` op makes
//! a fresh cell at each declaration and loop iteration, which is what makes
//! per-iteration captures correct. Upvalues are registered on demand while
//! compiling nested functions and emitted as pseudo-instructions right
//! after `Closure` (see `opcode.rs`).

use std::collections::HashMap;

use prom_core::ast::{Ast, CompoundOp, Kind, NodeId, Num, SymId};

use crate::opcode::{const_op, reg_op, Instr, Op};

/// Constant-pool entry. `Int` is exact for |v| < 2^53 (see `encoder`).
#[derive(Clone, Debug, PartialEq)]
pub enum Const {
    Nil,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(Vec<u8>),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum ConstKey {
    Nil,
    Bool(bool),
    Int(i64),
    Float(u64), // f64 bits
    Str(Vec<u8>),
}

impl Const {
    fn key(&self) -> ConstKey {
        match self {
            Const::Nil => ConstKey::Nil,
            Const::Bool(b) => ConstKey::Bool(*b),
            Const::Int(i) => ConstKey::Int(*i),
            Const::Float(f) => ConstKey::Float(f.to_bits()),
            Const::Str(s) => ConstKey::Str(s.clone()),
        }
    }
}

/// One compiled function/chunk in IR (pre-encoding form of a container proto).
#[derive(Clone, Debug, PartialEq)]
pub struct Proto {
    pub params: u32,
    pub is_vararg: bool,
    pub max_regs: u32,
    pub consts: Vec<Const>,
    pub code: Vec<Instr>,
    pub children: Vec<Proto>,
}

/// Where a nested function captures a variable from its parent frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UpDesc {
    /// Cell index in the parent frame.
    Local(u32),
    /// Upvalue index in the parent frame's own upvalue list.
    Up(u32),
}

#[derive(Clone, Copy, Debug)]
enum VarRef {
    Cell(u32),
    Up(u32),
}

/// Result count of a multi-value compilation, relative to its base reg.
#[derive(Clone, Copy, Debug)]
enum Resolved {
    Fixed(i32),
    Open,
}

struct LoopCtx {
    /// Known jump target for `continue`, if already determined.
    continue_target: Option<usize>,
    /// `continue` jumps whose target becomes known only later
    /// (repeat-until condition / numeric-for increment).
    continue_patches: Vec<usize>,
    break_jumps: Vec<usize>,
}

/// Per-function compilation state (one stack entry per nested function).
struct FnState {
    code: Vec<Instr>,
    consts: Vec<Const>,
    const_map: HashMap<ConstKey, u32>,
    /// sym -> frame cell index for locals declared in this function.
    locals: HashMap<SymId, u32>,
    cells_next: u32,
    /// Upvalues captured by this function, in registration order.
    upvals: Vec<UpDesc>,
    up_map: HashMap<SymId, u32>,
    next_reg: u32,
    max_regs: u32,
    temp_depth: u32,
    loops: Vec<LoopCtx>,
    children: Vec<Proto>,
}

impl FnState {
    fn new(params: usize) -> FnState {
        FnState {
            code: Vec::new(),
            consts: Vec::new(),
            const_map: HashMap::new(),
            locals: HashMap::new(),
            cells_next: 0,
            upvals: Vec::new(),
            up_map: HashMap::new(),
            next_reg: 0,
            max_regs: params as u32,
            temp_depth: 0,
            loops: Vec::new(),
            children: Vec::new(),
        }
    }
}

pub struct Compiler<'a> {
    ast: &'a Ast,
    fns: Vec<FnState>,
}

/// Compile the bound AST (from `prom-core` frontend, LuaU) into a root proto.
pub fn compile(ast: &Ast, root: NodeId) -> Result<Proto, String> {
    let mut c = Compiler {
        ast,
        fns: vec![FnState::new(0)],
    };
    let body = match ast.kind(root) {
        Kind::Top { body } => *body,
        _ => return Err("prom-uvm: expected a Top node from the frontend".into()),
    };
    let (proto, _ups) = c.compile_pushed(Vec::new(), body)?;
    Ok(proto)
}

fn num_const(v: f64) -> Const {
    // Preserve -0.0 (observable via 1/x); integers stay exact below 2^53.
    if v == 0.0 && v.is_sign_negative() {
        return Const::Float(v);
    }
    if v == v.trunc() && v.abs() < 9_007_199_254_740_992.0 {
        Const::Int(v as i64)
    } else {
        Const::Float(v)
    }
}

fn num_value(v: &Num) -> Result<f64, String> {
    match v {
        Num::F(f) => Ok(*f),
        Num::Raw(bytes) => {
            let text = String::from_utf8_lossy(bytes);
            let text = text.trim();
            let (neg, digits) = match text.strip_prefix('-') {
                Some(rest) => (true, rest),
                None => (false, text),
            };
            if let Some(hex) = digits
                .strip_prefix("0x")
                .or_else(|| digits.strip_prefix("0X"))
            {
                let n = i64::from_str_radix(hex, 16)
                    .map_err(|_| format!("prom-uvm: bad number literal {text:?}"))?;
                return Ok(if neg { -(n as f64) } else { n as f64 });
            }
            text.parse::<f64>()
                .map_err(|_| format!("prom-uvm: bad number literal {text:?}"))
        }
    }
}

fn describe(kind: &Kind) -> &'static str {
    match kind {
        Kind::Top { .. } => "top node",
        Kind::Block { .. } => "block",
        Kind::Continue { .. } => "continue statement",
        Kind::Break { .. } => "break statement",
        Kind::Do { .. } => "do statement",
        Kind::While { .. } => "while statement",
        Kind::Return { .. } => "return statement",
        Kind::Repeat { .. } => "repeat statement",
        Kind::ForIn { .. } => "generic-for statement",
        Kind::For { .. } => "numeric-for statement",
        Kind::If { .. } => "if statement",
        Kind::FuncDecl { .. } => "function declaration",
        Kind::LocalFuncDecl { .. } => "local function declaration",
        Kind::LocalDecl { .. } => "local declaration",
        Kind::Class { .. } | Kind::ClassProperty { .. } | Kind::ClassMethod { .. } => "class syntax",
        Kind::CallStmt { .. } => "call statement",
        Kind::PassSelfCallStmt { .. } => "method call statement",
        Kind::Assign { .. } => "assignment statement",
        Kind::Compound { .. } => "compound assignment",
        Kind::Bool { .. } => "boolean literal",
        Kind::Number { .. } => "number literal",
        Kind::Str { .. } => "string literal",
        Kind::Nil => "nil literal",
        Kind::Vararg => "vararg expression",
        Kind::Or { .. } | Kind::And { .. } => "short-circuit expression",
        Kind::Call { .. } => "call expression",
        Kind::PassSelfCall { .. } => "method call expression",
        Kind::Index { .. } => "index expression",
        Kind::AssignIndex { .. } => "index target",
        Kind::FuncLit { .. } => "function literal",
        Kind::Table { .. } | Kind::TableEntry { .. } | Kind::KeyedEntry { .. } => "table constructor",
        Kind::IfElse { .. } => "if-expression",
        _ => "expression/statement node",
    }
}

impl<'a> Compiler<'a> {
    fn byte_pos(&self, node: NodeId) -> usize {
        self.ast
            .node(node)
            .span
            .as_ref()
            .map(|s| s.start_off)
            .unwrap_or(0)
    }

    fn unsupported(&self, node: NodeId, what: &str) -> String {
        format!(
            "prom-uvm: unsupported {} at input byte {} (see PLAN §15)",
            what,
            self.byte_pos(node)
        )
    }

    fn cur(&mut self) -> &mut FnState {
        self.fns.last_mut().expect("compiler fn stack")
    }

    fn code_len(&self) -> usize {
        self.fns.last().expect("compiler fn stack").code.len()
    }

    fn emit(&mut self, op: Op, a: i32, b: i32, c: i32) -> usize {
        let f = self.cur();
        f.code.push(Instr::new(op, a, b, c));
        f.code.len() - 1
    }

    fn patch(&mut self, instr: usize, target: usize) {
        self.cur().code[instr].a = target as i32;
    }

    fn add_const(&mut self, c: Const) -> u32 {
        let key = c.key();
        let f = self.cur();
        if let Some(&idx) = f.const_map.get(&key) {
            return idx;
        }
        let idx = f.consts.len() as u32;
        f.consts.push(c);
        f.const_map.insert(key, idx);
        idx
    }

    fn alloc_reg(&mut self) -> u32 {
        let f = self.cur();
        let r = f.next_reg;
        f.next_reg += 1;
        if f.next_reg > f.max_regs {
            f.max_regs = f.next_reg;
        }
        r
    }

    fn alloc_temp(&mut self) -> u32 {
        let r = self.alloc_reg();
        self.cur().temp_depth += 1;
        r
    }

    fn free_temp(&mut self, r: u32) -> Result<(), String> {
        let f = self.cur();
        f.temp_depth = f
            .temp_depth
            .checked_sub(1)
            .ok_or_else(|| "prom-uvm compiler: temp underflow".to_string())?;
        if f.next_reg != r + 1 {
            return Err("prom-uvm compiler: temp register imbalance".into());
        }
        f.next_reg -= 1;
        Ok(())
    }

    /// Allocate a contiguous register block (call windows, multi results).
    fn alloc_block(&mut self, n: u32) -> u32 {
        let f = self.cur();
        let base = f.next_reg;
        f.next_reg += n;
        if f.next_reg > f.max_regs {
            f.max_regs = f.next_reg;
        }
        base
    }

    fn free_block(&mut self, base: u32, n: u32) -> Result<(), String> {
        let f = self.cur();
        if f.next_reg != base + n {
            return Err("prom-uvm compiler: block register imbalance".into());
        }
        f.next_reg = base;
        Ok(())
    }

    /// Allocate (and register) a fresh cell index for a new local symbol.
    fn alloc_cell(&mut self, sym: SymId) -> u32 {
        let f = self.cur();
        let idx = f.cells_next;
        f.cells_next += 1;
        f.locals.insert(sym, idx);
        idx
    }

    // -- variable resolution ----------------------------------------------

    fn ensure_upvalue(&mut self, pos: usize, sym: SymId, node: NodeId) -> Result<u32, String> {
        if let Some(&idx) = self.fns[pos].up_map.get(&sym) {
            return Ok(idx);
        }
        let parent = pos - 1;
        let desc = if let Some(&cell) = self.fns[parent].locals.get(&sym) {
            UpDesc::Local(cell)
        } else if parent == 0 {
            return Err(self.unsupported(
                node,
                "variable reference (no such local in enclosing scope)",
            ));
        } else {
            UpDesc::Up(self.ensure_upvalue(parent, sym, node)?)
        };
        let idx = self.fns[pos].upvals.len() as u32;
        self.fns[pos].upvals.push(desc);
        self.fns[pos].up_map.insert(sym, idx);
        Ok(idx)
    }

    fn resolve_var(&mut self, node: NodeId, sym: SymId) -> Result<VarRef, String> {
        let pos = self.fns.len() - 1;
        if let Some(&cell) = self.fns[pos].locals.get(&sym) {
            return Ok(VarRef::Cell(cell));
        }
        if pos == 0 {
            return Err(self.unsupported(
                node,
                "variable reference (unresolved local; globals use Global nodes)",
            ));
        }
        Ok(VarRef::Up(self.ensure_upvalue(pos, sym, node)?))
    }

    fn load_var(&mut self, node: NodeId, sym: SymId, dst: u32) -> Result<(), String> {
        match self.resolve_var(node, sym)? {
            VarRef::Cell(cell) => {
                self.emit(Op::GetCell, reg_op(dst), cell as i32, 0);
            }
            VarRef::Up(up) => {
                self.emit(Op::GetUp, reg_op(dst), up as i32, 0);
            }
        }
        Ok(())
    }

    fn store_var(&mut self, node: NodeId, sym: SymId, src: u32) -> Result<(), String> {
        match self.resolve_var(node, sym)? {
            VarRef::Cell(cell) => {
                self.emit(Op::SetCell, cell as i32, reg_op(src), 0);
            }
            VarRef::Up(up) => {
                self.emit(Op::SetUp, up as i32, reg_op(src), 0);
            }
        }
        Ok(())
    }

    // -- function compilation ----------------------------------------------

    fn param_syms(&self, args: &[NodeId], owner: NodeId) -> Result<Vec<SymId>, String> {
        let mut out = Vec::new();
        for a in args {
            match self.ast.kind(*a).clone() {
                Kind::Var { sym } => out.push(sym),
                Kind::Vararg => {}
                other => {
                    return Err(
                        self.unsupported(owner, describe(&other))
                    )
                }
            }
        }
        Ok(out)
    }

    /// Compile the function whose state is on top of the stack; pops it and
    /// returns its proto plus its upvalue descriptors (for the parent).
    fn compile_pushed(
        &mut self,
        params: Vec<SymId>,
        body: NodeId,
    ) -> Result<(Proto, Vec<UpDesc>), String> {
        for (i, sym) in params.iter().enumerate() {
            let cell = self.alloc_cell(*sym);
            self.emit(Op::Cell, cell as i32, 0, 0);
            self.emit(Op::SetCell, cell as i32, reg_op(i as u32), 0);
        }
        self.compile_block(body)?;
        self.emit(Op::Return, 0, 0, 0);
        let st = self.fns.pop().expect("pushed state");
        let proto = Proto {
            params: params.len() as u32,
            is_vararg: true,
            max_regs: st.max_regs.max(1),
            consts: st.consts,
            code: st.code,
            children: st.children,
        };
        Ok((proto, st.upvals))
    }

    /// Compile a nested function; returns (child index in parent, upvalues).
    fn compile_child(
        &mut self,
        args: &[NodeId],
        body: NodeId,
        owner: NodeId,
    ) -> Result<(u32, Vec<UpDesc>), String> {
        let params = self.param_syms(args, owner)?;
        self.fns.push(FnState::new(params.len()));
        let (proto, ups) = self.compile_pushed(params, body)?;
        let parent = self.cur();
        let idx = parent.children.len() as u32;
        parent.children.push(proto);
        Ok((idx, ups))
    }

    fn emit_closure(&mut self, dst: u32, child: u32, ups: &[UpDesc]) {
        self.emit(Op::Closure, reg_op(dst), child as i32, ups.len() as i32);
        for d in ups {
            match d {
                UpDesc::Local(cell) => {
                    self.emit(Op::UpvalLocal, *cell as i32, 0, 0);
                }
                UpDesc::Up(up) => {
                    self.emit(Op::UpvalUp, *up as i32, 0, 0);
                }
            }
        }
    }

    fn compile_block(&mut self, node: NodeId) -> Result<(), String> {
        let saved_reg = self.cur().next_reg;
        let saved_temps = self.cur().temp_depth;
        let stmts = match self.ast.kind(node).clone() {
            Kind::Block { stmts } => stmts,
            other => {
                return Err(self.unsupported(
                    node,
                    &format!("{} where a block was expected", describe(&other)),
                ))
            }
        };
        for stmt in stmts {
            self.compile_stmt(stmt)?;
        }
        let f = self.cur();
        if f.temp_depth != saved_temps {
            return Err("prom-uvm compiler: unbalanced temps at block end".into());
        }
        f.next_reg = saved_reg;
        Ok(())
    }

    fn is_multi_kind(&self, node: NodeId) -> bool {
        matches!(
            self.ast.kind(node),
            Kind::Call { .. } | Kind::PassSelfCall { .. } | Kind::Vararg
        )
    }

    // -- multi-value compilation -------------------------------------------

    /// Compile a call/method-call into the window at `base` (func at base,
    /// args after). Returns the encoded arg count (-1 = open).
    fn compile_call_window(&mut self, node: NodeId, base: u32) -> Result<i32, String> {
        // The window occupies [base, base+size). Most callers alloc_block it,
        // but compile_multi's contract only guarantees the *result* regs at
        // base (e.g. LocalDecl allocates max(syms, exprs) regs). Bump
        // next_reg to cover the window so temps allocated while compiling
        // the func/args never alias window registers; restore on exit.
        let size = match self.ast.kind(node).clone() {
            Kind::Call { args, .. } | Kind::CallStmt { args, .. } => 1 + args.len() as u32,
            Kind::PassSelfCall { args, .. } | Kind::PassSelfCallStmt { args, .. } => {
                2 + args.len() as u32
            }
            _ => 0,
        };
        let saved = self.cur().next_reg;
        let need = base + size;
        let bumped = saved < need;
        if bumped {
            let f = self.cur();
            f.next_reg = need;
            if f.next_reg > f.max_regs {
                f.max_regs = f.next_reg;
            }
        }
        let r = self.compile_call_window_inner(node, base);
        if bumped {
            self.cur().next_reg = saved;
        }
        r
    }

    fn compile_call_window_inner(&mut self, node: NodeId, base: u32) -> Result<i32, String> {
        match self.ast.kind(node).clone() {
            Kind::Call { base: fb, args } | Kind::CallStmt { base: fb, args } => {
                self.compile_expr_to_reg(fb, base)?;
                if args.is_empty() {
                    return Ok(0);
                }
                match self.compile_exprs(&args, base + 1, -1)? {
                    Resolved::Fixed(n) => Ok(n),
                    Resolved::Open => Ok(-1),
                }
            }
            Kind::PassSelfCall { base: ob, name, args }
            | Kind::PassSelfCallStmt { base: ob, name, args } => {
                self.compile_expr_to_reg(ob, base + 1)?;
                let k = self.add_const(Const::Str(name.into_bytes()));
                self.emit(Op::GetTable, reg_op(base), reg_op(base + 1), const_op(k));
                if args.is_empty() {
                    return Ok(1);
                }
                match self.compile_exprs(&args, base + 2, -1)? {
                    Resolved::Fixed(n) => Ok(n + 1),
                    Resolved::Open => Ok(-1),
                }
            }
            _ => Err(self.unsupported(node, "call window on a non-call node")),
        }
    }

    fn compile_multi(&mut self, node: NodeId, base: u32, want: i32) -> Result<Resolved, String> {
        match self.ast.kind(node).clone() {
            Kind::Call { .. } | Kind::PassSelfCall { .. } => {
                let argc = self.compile_call_window(node, base)?;
                self.emit(Op::Call, reg_op(base), argc, want);
                Ok(if want < 0 {
                    Resolved::Open
                } else {
                    Resolved::Fixed(want)
                })
            }
            Kind::Vararg => {
                self.emit(Op::Vararg, reg_op(base), want, 0);
                Ok(if want < 0 {
                    Resolved::Open
                } else {
                    Resolved::Fixed(want)
                })
            }
            _ => {
                self.compile_expr_to_reg(node, base)?;
                if want > 1 {
                    self.emit(Op::LoadNil, reg_op(base + 1), want - 1, 0);
                }
                Ok(Resolved::Fixed(want.max(0)))
            }
        }
    }

    /// Compile an expression list into regs starting at `base`.
    /// `want >= 0`: exactly that many result regs (pad nil / truncate;
    /// all expressions are still evaluated). `want == -1`: open — the last
    /// expression expands if it is multi-valued, else the count is fixed
    /// at `nodes.len()`. Callers must allocate the block with room for
    /// `max(want, nodes.len())` regs (open expansion may write past the
    /// nominal end; the runtime register table grows on demand).
    fn compile_exprs(
        &mut self,
        nodes: &[NodeId],
        base: u32,
        want: i32,
    ) -> Result<Resolved, String> {
        if nodes.is_empty() {
            if want > 0 {
                self.emit(Op::LoadNil, reg_op(base), want, 0);
            }
            return Ok(Resolved::Fixed(want.max(0)));
        }
        for (i, node) in nodes.iter().enumerate() {
            let last = i + 1 == nodes.len();
            if last && self.is_multi_kind(*node) {
                let w = if want < 0 {
                    -1
                } else {
                    (want - i as i32).max(0)
                };
                return match self.compile_multi(*node, base + i as u32, w)? {
                    Resolved::Open => Ok(Resolved::Open),
                    Resolved::Fixed(n) => {
                        let total = i as i32 + n;
                        if want >= 0 && total < want {
                            self.emit(
                                Op::LoadNil,
                                reg_op(base + total as u32),
                                want - total,
                                0,
                            );
                            Ok(Resolved::Fixed(want))
                        } else if want >= 0 {
                            Ok(Resolved::Fixed(want))
                        } else {
                            Ok(Resolved::Fixed(total))
                        }
                    }
                };
            }
            self.compile_expr_to_reg(*node, base + i as u32)?;
        }
        if want >= 0 {
            if (nodes.len() as i32) < want {
                self.emit(
                    Op::LoadNil,
                    reg_op(base + nodes.len() as u32),
                    want - nodes.len() as i32,
                    0,
                );
            }
            Ok(Resolved::Fixed(want))
        } else {
            Ok(Resolved::Fixed(nodes.len() as i32))
        }
    }

    fn store_target(&mut self, node: NodeId, src: u32) -> Result<(), String> {
        match self.ast.kind(node).clone() {
            Kind::AssignVar { sym } => self.store_var(node, sym, src),
            Kind::AssignGlobal { name } => {
                let k = self.add_const(Const::Str(name.into_bytes()));
                self.emit(Op::SetGlobal, reg_op(src), const_op(k), 0);
                Ok(())
            }
            Kind::AssignIndex { base, index, .. } => {
                let tb = self.alloc_temp();
                self.compile_expr_to_reg(base, tb)?;
                let tk = self.alloc_temp();
                self.compile_expr_to_reg(index, tk)?;
                self.emit(Op::SetTable, reg_op(tb), reg_op(tk), reg_op(src));
                self.free_temp(tk)?;
                self.free_temp(tb)
            }
            other => Err(self.unsupported(
                node,
                &format!("{} as an assignment target", describe(&other)),
            )),
        }
    }

    // -- statements ----------------------------------------------------------

    fn compile_stmt(&mut self, node: NodeId) -> Result<(), String> {
        let kind = self.ast.kind(node).clone();
        match kind {
            Kind::Block { .. } => self.compile_block(node),
            Kind::Do { body } => self.compile_block(body),
            Kind::LocalDecl { syms, exprs, .. } => {
                let mut cells = Vec::with_capacity(syms.len());
                for s in &syms {
                    cells.push(self.alloc_cell(*s));
                }
                // Fresh cells first: closures created by the initializers
                // must capture these exact cell objects.
                for &cell in &cells {
                    self.emit(Op::Cell, cell as i32, 0, 0);
                }
                let want = syms.len().max(1);
                let block = syms.len().max(exprs.len()).max(1);
                let base = self.alloc_block(block as u32);
                self.compile_exprs(&exprs, base, want as i32)?;
                for (i, &cell) in cells.iter().enumerate() {
                    self.emit(Op::SetCell, cell as i32, reg_op(base + i as u32), 0);
                }
                self.free_block(base, block as u32)
            }
            Kind::LocalFuncDecl { sym, args, body } => {
                let cell = self.alloc_cell(sym);
                self.emit(Op::Cell, cell as i32, 0, 0);
                let t = self.alloc_temp();
                let (child, ups) = self.compile_child(&args, body, node)?;
                self.emit_closure(t, child, &ups);
                self.emit(Op::SetCell, cell as i32, reg_op(t), 0);
                self.free_temp(t)
            }
            Kind::FuncDecl {
                sym,
                name,
                indices,
                args,
                body,
            } => {
                let t = self.alloc_temp();
                let (child, ups) = self.compile_child(&args, body, node)?;
                self.emit_closure(t, child, &ups);
                if indices.is_empty() {
                    match (sym, name) {
                        (Some(s), _) => self.store_var(node, s, t)?,
                        (None, Some(n)) => {
                            let k = self.add_const(Const::Str(n.into_bytes()));
                            self.emit(Op::SetGlobal, reg_op(t), const_op(k), 0);
                        }
                        (None, None) => {
                            return Err(self.unsupported(node, "function declaration"))
                        }
                    }
                    return self.free_temp(t);
                }
                let tb = self.alloc_temp();
                match (sym, &name) {
                    (Some(s), _) => self.load_var(node, s, tb)?,
                    (None, Some(n)) => {
                        let k = self.add_const(Const::Str(n.clone().into_bytes()));
                        self.emit(Op::GetGlobal, reg_op(tb), const_op(k), 0);
                    }
                    (None, None) => return Err(self.unsupported(node, "function declaration")),
                }
                for idx in &indices[..indices.len() - 1] {
                    let k = self.add_const(Const::Str(idx.clone().into_bytes()));
                    self.emit(Op::GetTable, reg_op(tb), reg_op(tb), const_op(k));
                }
                let last = indices.last().expect("indices non-empty");
                let k = self.add_const(Const::Str(last.clone().into_bytes()));
                self.emit(Op::SetTable, reg_op(tb), const_op(k), reg_op(t));
                self.free_temp(tb)?;
                self.free_temp(t)
            }
            Kind::Assign { lhs, rhs } => {
                let block = lhs.len().max(rhs.len()).max(1);
                let base = self.alloc_block(block as u32);
                self.compile_exprs(&rhs, base, lhs.len() as i32)?;
                for (i, target) in lhs.iter().enumerate() {
                    self.store_target(*target, base + i as u32)?;
                }
                self.free_block(base, block as u32)
            }
            Kind::Compound { op, lhs, rhs } => {
                let bop = match op {
                    CompoundOp::Add => Op::Add,
                    CompoundOp::Sub => Op::Sub,
                    CompoundOp::Mul => Op::Mul,
                    CompoundOp::Div => Op::Div,
                    CompoundOp::IDiv => Op::IDiv,
                    CompoundOp::Mod => Op::Mod,
                    CompoundOp::Pow => Op::Pow,
                    CompoundOp::Concat => Op::Concat,
                };
                match self.ast.kind(lhs).clone() {
                    Kind::AssignVar { sym } => {
                        let t1 = self.alloc_temp();
                        self.load_var(lhs, sym, t1)?;
                        let t2 = self.alloc_temp();
                        self.compile_expr_to_reg(rhs, t2)?;
                        self.emit(bop, reg_op(t1), reg_op(t1), reg_op(t2));
                        self.store_var(lhs, sym, t1)?;
                        self.free_temp(t2)?;
                        self.free_temp(t1)
                    }
                    Kind::AssignGlobal { name } => {
                        let t1 = self.alloc_temp();
                        let k = self.add_const(Const::Str(name.clone().into_bytes()));
                        self.emit(Op::GetGlobal, reg_op(t1), const_op(k), 0);
                        let t2 = self.alloc_temp();
                        self.compile_expr_to_reg(rhs, t2)?;
                        self.emit(bop, reg_op(t1), reg_op(t1), reg_op(t2));
                        let k = self.add_const(Const::Str(name.into_bytes()));
                        self.emit(Op::SetGlobal, reg_op(t1), const_op(k), 0);
                        self.free_temp(t2)?;
                        self.free_temp(t1)
                    }
                    Kind::AssignIndex { base, index, .. } => {
                        let tb = self.alloc_temp();
                        self.compile_expr_to_reg(base, tb)?;
                        let tk = self.alloc_temp();
                        self.compile_expr_to_reg(index, tk)?;
                        let t1 = self.alloc_temp();
                        self.emit(Op::GetTable, reg_op(t1), reg_op(tb), reg_op(tk));
                        let t2 = self.alloc_temp();
                        self.compile_expr_to_reg(rhs, t2)?;
                        self.emit(bop, reg_op(t1), reg_op(t1), reg_op(t2));
                        self.emit(Op::SetTable, reg_op(tb), reg_op(tk), reg_op(t1));
                        self.free_temp(t2)?;
                        self.free_temp(t1)?;
                        self.free_temp(tk)?;
                        self.free_temp(tb)
                    }
                    other => Err(self.unsupported(
                        lhs,
                        &format!("{} as a compound-assignment target", describe(&other)),
                    )),
                }
            }
            Kind::Return { args } => {
                if args.is_empty() {
                    self.emit(Op::Return, 0, 0, 0);
                    return Ok(());
                }
                if args.len() == 1 && self.is_multi_kind(args[0]) {
                    if matches!(
                        self.ast.kind(args[0]),
                        Kind::Call { .. } | Kind::PassSelfCall { .. }
                    ) {
                        let extra = match self.ast.kind(args[0]).clone() {
                            Kind::Call { args: a, .. } => a.len(),
                            Kind::PassSelfCall { args: a, .. } => a.len() + 1,
                            _ => unreachable!(),
                        };
                        let w = self.alloc_block((extra + 1) as u32);
                        let argc = self.compile_call_window(args[0], w)?;
                        self.emit(Op::TailCall, reg_op(w), argc, 0);
                        self.free_block(w, (extra + 1) as u32)?;
                        self.emit(Op::Return, 0, 0, 0);
                        return Ok(());
                    }
                    // Plain vararg tail: fall through to the general path.
                }
                let base = self.alloc_block(args.len() as u32);
                match self.compile_exprs(&args, base, -1)? {
                    Resolved::Fixed(n) => {
                        self.emit(Op::Return, reg_op(base), n, 0);
                    }
                    Resolved::Open => {
                        self.emit(Op::Return, reg_op(base), -1, 0);
                    }
                }
                self.free_block(base, args.len() as u32)
            }
            Kind::If {
                cond,
                body,
                elseifs,
                elsebody,
            } => {
                let mut branches: Vec<(NodeId, NodeId)> = vec![(cond, body)];
                for e in elseifs {
                    branches.push((e.cond, e.body));
                }
                let mut end_jumps = Vec::new();
                for (c, b) in branches {
                    let t = self.alloc_temp();
                    self.compile_expr_to_reg(c, t)?;
                    let jf = self.emit(Op::JFalse, 0, reg_op(t), 0);
                    self.free_temp(t)?;
                    self.compile_block(b)?;
                    let j = self.emit(Op::Jmp, 0, 0, 0);
                    end_jumps.push(j);
                    self.patch(jf, self.code_len());
                }
                if let Some(eb) = elsebody {
                    self.compile_block(eb)?;
                }
                let end = self.code_len();
                for j in end_jumps {
                    self.patch(j, end);
                }
                Ok(())
            }
            Kind::While { body, cond } => {
                let start = self.code_len();
                let t = self.alloc_temp();
                self.compile_expr_to_reg(cond, t)?;
                let jf = self.emit(Op::JFalse, 0, reg_op(t), 0);
                self.free_temp(t)?;
                self.cur().loops.push(LoopCtx {
                    continue_target: Some(start),
                    continue_patches: Vec::new(),
                    break_jumps: Vec::new(),
                });
                self.compile_block(body)?;
                let ctx = self.cur().loops.pop().expect("loop ctx pushed above");
                self.emit(Op::Jmp, start as i32, 0, 0);
                let end = self.code_len();
                self.patch(jf, end);
                for b in ctx.break_jumps {
                    self.patch(b, end);
                }
                Ok(())
            }
            Kind::Repeat { cond, body } => {
                let start = self.code_len();
                self.cur().loops.push(LoopCtx {
                    continue_target: None,
                    continue_patches: Vec::new(),
                    break_jumps: Vec::new(),
                });
                self.compile_block(body)?;
                let cond_start = self.code_len();
                let patches = {
                    let ctx = self.cur().loops.last_mut().expect("loop ctx");
                    ctx.continue_target = Some(cond_start);
                    std::mem::take(&mut ctx.continue_patches)
                };
                for p in patches {
                    self.patch(p, cond_start);
                }
                let t = self.alloc_temp();
                self.compile_expr_to_reg(cond, t)?;
                // repeat-until loops while the condition is FALSE.
                self.emit(Op::JFalse, start as i32, reg_op(t), 0);
                self.free_temp(t)?;
                let ctx = self.cur().loops.pop().expect("loop ctx pushed above");
                let end = self.code_len();
                for b in ctx.break_jumps {
                    self.patch(b, end);
                }
                Ok(())
            }
            Kind::For {
                sym,
                init,
                fin,
                inc,
                body,
                ..
            } => {
                let init_r = self.alloc_reg();
                let fin_r = self.alloc_reg();
                let step_r = self.alloc_reg();
                self.compile_expr_to_reg(init, init_r)?;
                self.compile_expr_to_reg(fin, fin_r)?;
                self.compile_expr_to_reg(inc, step_r)?;
                let cell = self.alloc_cell(sym);
                let loop_start = self.code_len();
                self.emit(Op::Cell, cell as i32, 0, 0);
                self.emit(Op::SetCell, cell as i32, reg_op(init_r), 0);
                let zero_k = self.add_const(Const::Int(0));
                let t_step = self.alloc_temp();
                self.emit(Op::Lt, reg_op(t_step), reg_op(step_r), const_op(zero_k));
                let jf_neg = self.emit(Op::JFalse, 0, reg_op(t_step), 0);
                self.free_temp(t_step)?;
                let t_cmp = self.alloc_temp();
                self.emit(Op::Ge, reg_op(t_cmp), reg_op(init_r), reg_op(fin_r));
                let jmp_test = self.emit(Op::Jmp, 0, 0, 0);
                self.patch(jf_neg, self.code_len());
                self.emit(Op::Le, reg_op(t_cmp), reg_op(init_r), reg_op(fin_r));
                // The negative-step path (Ge above) jumps to the shared
                // test here -- patching after the JFalse would skip it.
                self.patch(jmp_test, self.code_len());
                let jf_end = self.emit(Op::JFalse, 0, reg_op(t_cmp), 0);
                self.free_temp(t_cmp)?;
                self.cur().loops.push(LoopCtx {
                    continue_target: None,
                    continue_patches: Vec::new(),
                    break_jumps: Vec::new(),
                });
                self.compile_block(body)?;
                let inc_start = self.code_len();
                let patches = {
                    let ctx = self.cur().loops.last_mut().expect("loop ctx");
                    ctx.continue_target = Some(inc_start);
                    std::mem::take(&mut ctx.continue_patches)
                };
                for p in patches {
                    self.patch(p, inc_start);
                }
                self.emit(Op::Add, reg_op(init_r), reg_op(init_r), reg_op(step_r));
                self.emit(Op::Jmp, loop_start as i32, 0, 0);
                let ctx = self.cur().loops.pop().expect("loop ctx pushed above");
                let end = self.code_len();
                self.patch(jf_end, end);
                for b in ctx.break_jumps {
                    self.patch(b, end);
                }
                self.cur().locals.remove(&sym);
                Ok(())
            }
            Kind::ForIn {
                syms,
                exprs,
                body,
                ..
            } => {
                let hbase = self.alloc_block(3);
                let (it_r, state_r, ctl_r) = (hbase, hbase + 1, hbase + 2);
                self.compile_exprs(&exprs, hbase, 3)?;
                let mut cells = Vec::with_capacity(syms.len());
                for s in &syms {
                    cells.push(self.alloc_cell(*s));
                }
                let loop_start = self.code_len();
                for &cell in &cells {
                    self.emit(Op::Cell, cell as i32, 0, 0);
                }
                let wsize = (syms.len().max(3)) as u32;
                let w = self.alloc_block(wsize);
                self.emit(Op::Move, reg_op(w), reg_op(it_r), 0);
                self.emit(Op::Move, reg_op(w + 1), reg_op(state_r), 0);
                self.emit(Op::Move, reg_op(w + 2), reg_op(ctl_r), 0);
                let nres = syms.len().max(1) as i32;
                self.emit(Op::Call, reg_op(w), 2, nres);
                let nil_k = self.add_const(Const::Nil);
                let t = self.alloc_temp();
                self.emit(Op::Eq, reg_op(t), reg_op(w), const_op(nil_k));
                let j_exit = self.emit(Op::JTrue, 0, reg_op(t), 0);
                self.free_temp(t)?;
                self.emit(Op::Move, reg_op(ctl_r), reg_op(w), 0);
                for (i, &cell) in cells.iter().enumerate() {
                    self.emit(Op::SetCell, cell as i32, reg_op(w + i as u32), 0);
                }
                self.cur().loops.push(LoopCtx {
                    continue_target: Some(loop_start),
                    continue_patches: Vec::new(),
                    break_jumps: Vec::new(),
                });
                self.compile_block(body)?;
                let ctx = self.cur().loops.pop().expect("loop ctx pushed above");
                self.emit(Op::Jmp, loop_start as i32, 0, 0);
                let end = self.code_len();
                self.patch(j_exit, end);
                for b in ctx.break_jumps {
                    self.patch(b, end);
                }
                self.free_block(w, wsize)?;
                for s in &syms {
                    self.cur().locals.remove(s);
                }
                self.free_block(hbase, 3)
            }
            Kind::Break { .. } => {
                if self.cur().loops.is_empty() {
                    return Err(self.unsupported(node, "break outside a loop"));
                }
                let j = self.emit(Op::Jmp, 0, 0, 0);
                self.cur()
                    .loops
                    .last_mut()
                    .expect("checked above")
                    .break_jumps
                    .push(j);
                Ok(())
            }
            Kind::Continue { .. } => {
                if self.cur().loops.is_empty() {
                    return Err(self.unsupported(node, "continue outside a loop"));
                }
                // Copy the target out first so no borrow is held across emit.
                let target = self.cur().loops.last().and_then(|l| l.continue_target);
                match target {
                    Some(t) => {
                        self.emit(Op::Jmp, t as i32, 0, 0);
                        Ok(())
                    }
                    None => {
                        // Target (repeat condition / numeric-for increment)
                        // is only known after the body; patch it later.
                        let j = self.emit(Op::Jmp, 0, 0, 0);
                        self.cur()
                            .loops
                            .last_mut()
                            .expect("checked above")
                            .continue_patches
                            .push(j);
                        Ok(())
                    }
                }
            }
            Kind::CallStmt { .. } => {
                let n = match self.ast.kind(node).clone() {
                    Kind::CallStmt { args, .. } => args.len() + 1,
                    _ => unreachable!(),
                };
                let w = self.alloc_block(n as u32);
                let argc = self.compile_call_window(node, w)?;
                self.emit(Op::Call, reg_op(w), argc, 0);
                self.free_block(w, n as u32)
            }
            Kind::PassSelfCallStmt { .. } => {
                let n = match self.ast.kind(node).clone() {
                    Kind::PassSelfCallStmt { args, .. } => args.len() + 2,
                    _ => unreachable!(),
                };
                let w = self.alloc_block(n as u32);
                let argc = self.compile_call_window(node, w)?;
                self.emit(Op::Call, reg_op(w), argc, 0);
                self.free_block(w, n as u32)
            }
            other => Err(self.unsupported(node, describe(&other))),
        }
    }

    // -- expressions ---------------------------------------------------------

    fn compile_expr_to_reg(&mut self, node: NodeId, dst: u32) -> Result<(), String> {
        let kind = self.ast.kind(node).clone();

        // Binary operators (arith / compare / concat): lhs/rhs through temps.
        let bin: Option<(Op, NodeId, NodeId)> = match &kind {
            Kind::Add { lhs, rhs } => Some((Op::Add, *lhs, *rhs)),
            Kind::Sub { lhs, rhs } => Some((Op::Sub, *lhs, *rhs)),
            Kind::Mul { lhs, rhs } => Some((Op::Mul, *lhs, *rhs)),
            Kind::Div { lhs, rhs } => Some((Op::Div, *lhs, *rhs)),
            Kind::IDiv { lhs, rhs } => Some((Op::IDiv, *lhs, *rhs)),
            Kind::Mod { lhs, rhs } => Some((Op::Mod, *lhs, *rhs)),
            Kind::Pow { lhs, rhs } => Some((Op::Pow, *lhs, *rhs)),
            Kind::Concat { lhs, rhs } => Some((Op::Concat, *lhs, *rhs)),
            Kind::Eq { lhs, rhs } => Some((Op::Eq, *lhs, *rhs)),
            Kind::Ne { lhs, rhs } => Some((Op::Ne, *lhs, *rhs)),
            Kind::Lt { lhs, rhs } => Some((Op::Lt, *lhs, *rhs)),
            Kind::Le { lhs, rhs } => Some((Op::Le, *lhs, *rhs)),
            Kind::Gt { lhs, rhs } => Some((Op::Gt, *lhs, *rhs)),
            Kind::Ge { lhs, rhs } => Some((Op::Ge, *lhs, *rhs)),
            _ => None,
        };
        if let Some((op, lhs, rhs)) = bin {
            let t1 = self.alloc_temp();
            self.compile_expr_to_reg(lhs, t1)?;
            let t2 = self.alloc_temp();
            self.compile_expr_to_reg(rhs, t2)?;
            self.emit(op, reg_op(dst), reg_op(t1), reg_op(t2));
            self.free_temp(t2)?;
            return self.free_temp(t1);
        }

        // Unary operators.
        let un: Option<(Op, NodeId)> = match &kind {
            Kind::Negate { rhs } => Some((Op::Neg, *rhs)),
            Kind::Not { rhs } => Some((Op::Not, *rhs)),
            Kind::Len { rhs } => Some((Op::Len, *rhs)),
            _ => None,
        };
        if let Some((op, rhs)) = un {
            let t = self.alloc_temp();
            self.compile_expr_to_reg(rhs, t)?;
            self.emit(op, reg_op(dst), reg_op(t), 0);
            return self.free_temp(t);
        }

        match kind {
            Kind::Number { value } => {
                let k = self.add_const(num_const(num_value(&value)?));
                self.emit(Op::LoadK, reg_op(dst), const_op(k), 0);
                Ok(())
            }
            Kind::Str { value } => {
                let k = self.add_const(Const::Str(value));
                self.emit(Op::LoadK, reg_op(dst), const_op(k), 0);
                Ok(())
            }
            Kind::Bool { value } => {
                let k = self.add_const(Const::Bool(value));
                self.emit(Op::LoadK, reg_op(dst), const_op(k), 0);
                Ok(())
            }
            Kind::Nil => {
                let k = self.add_const(Const::Nil);
                self.emit(Op::LoadK, reg_op(dst), const_op(k), 0);
                Ok(())
            }
            Kind::Var { sym } => self.load_var(node, sym, dst),
            Kind::Global { name } => {
                let k = self.add_const(Const::Str(name.into_bytes()));
                self.emit(Op::GetGlobal, reg_op(dst), const_op(k), 0);
                Ok(())
            }
            Kind::Vararg => {
                let t = self.alloc_temp();
                self.emit(Op::Vararg, reg_op(t), 1, 0);
                if dst != t {
                    self.emit(Op::Move, reg_op(dst), reg_op(t), 0);
                }
                self.free_temp(t)
            }
            Kind::And { lhs, rhs } => {
                let t = self.alloc_temp();
                self.compile_expr_to_reg(lhs, t)?;
                let jf = self.emit(Op::JFalse, 0, reg_op(t), 0);
                self.compile_expr_to_reg(rhs, dst)?;
                let j = self.emit(Op::Jmp, 0, 0, 0);
                self.patch(jf, self.code_len());
                self.emit(Op::Move, reg_op(dst), reg_op(t), 0);
                self.patch(j, self.code_len());
                self.free_temp(t)
            }
            Kind::Or { lhs, rhs } => {
                let t = self.alloc_temp();
                self.compile_expr_to_reg(lhs, t)?;
                let jt = self.emit(Op::JTrue, 0, reg_op(t), 0);
                self.compile_expr_to_reg(rhs, dst)?;
                let j = self.emit(Op::Jmp, 0, 0, 0);
                self.patch(jt, self.code_len());
                self.emit(Op::Move, reg_op(dst), reg_op(t), 0);
                self.patch(j, self.code_len());
                self.free_temp(t)
            }
            Kind::IfElse {
                cond,
                true_v,
                elseifs,
                false_v,
            } => {
                let mut branches: Vec<(NodeId, NodeId)> = vec![(cond, true_v)];
                for e in elseifs {
                    branches.push((e.cond, e.value));
                }
                let mut end_jumps = Vec::new();
                for (c, v) in branches {
                    let t = self.alloc_temp();
                    self.compile_expr_to_reg(c, t)?;
                    let jf = self.emit(Op::JFalse, 0, reg_op(t), 0);
                    self.free_temp(t)?;
                    self.compile_expr_to_reg(v, dst)?;
                    let j = self.emit(Op::Jmp, 0, 0, 0);
                    end_jumps.push(j);
                    self.patch(jf, self.code_len());
                }
                self.compile_expr_to_reg(false_v, dst)?;
                let end = self.code_len();
                for j in end_jumps {
                    self.patch(j, end);
                }
                Ok(())
            }
            Kind::Index { base, index, .. } => {
                let tb = self.alloc_temp();
                self.compile_expr_to_reg(base, tb)?;
                let tk = self.alloc_temp();
                self.compile_expr_to_reg(index, tk)?;
                self.emit(Op::GetTable, reg_op(dst), reg_op(tb), reg_op(tk));
                self.free_temp(tk)?;
                self.free_temp(tb)
            }
            Kind::Call { args, .. } => {
                let n = (args.len() + 1) as u32;
                let w = self.alloc_block(n);
                let argc = self.compile_call_window(node, w)?;
                self.emit(Op::Call, reg_op(w), argc, 1);
                if dst != w {
                    self.emit(Op::Move, reg_op(dst), reg_op(w), 0);
                }
                self.free_block(w, n)
            }
            Kind::PassSelfCall { args, .. } => {
                let n = (args.len() + 2) as u32;
                let w = self.alloc_block(n);
                let argc = self.compile_call_window(node, w)?;
                self.emit(Op::Call, reg_op(w), argc, 1);
                if dst != w {
                    self.emit(Op::Move, reg_op(dst), reg_op(w), 0);
                }
                self.free_block(w, n)
            }
            Kind::FuncLit { args, body } => {
                let (child, ups) = self.compile_child(&args, body, node)?;
                self.emit_closure(dst, child, &ups);
                Ok(())
            }
            Kind::Table { entries } => {
                let mut list_hint = 0u32;
                for e in &entries {
                    if matches!(self.ast.kind(*e), Kind::TableEntry { .. }) {
                        list_hint += 1;
                    }
                }
                self.emit(Op::Table, reg_op(dst), list_hint as i32, 0);
                let mut list_idx: i64 = 1;
                let total = entries.len();
                for (i, entry) in entries.iter().enumerate() {
                    match self.ast.kind(*entry).clone() {
                        Kind::TableEntry { value } => {
                            if i + 1 == total && self.is_multi_kind(value) {
                                let base = self.alloc_block(1);
                                self.compile_multi(value, base, -1)?;
                                self.emit(
                                    Op::SetList,
                                    reg_op(dst),
                                    reg_op(base),
                                    list_idx as i32,
                                );
                                self.free_block(base, 1)?;
                            } else {
                                let t = self.alloc_temp();
                                self.compile_expr_to_reg(value, t)?;
                                let k = self.add_const(Const::Int(list_idx));
                                self.emit(
                                    Op::SetTable,
                                    reg_op(dst),
                                    const_op(k),
                                    reg_op(t),
                                );
                                self.free_temp(t)?;
                                list_idx += 1;
                            }
                        }
                        Kind::KeyedEntry { key, value } => {
                            let tk = self.alloc_temp();
                            self.compile_expr_to_reg(key, tk)?;
                            let tv = self.alloc_temp();
                            self.compile_expr_to_reg(value, tv)?;
                            self.emit(
                                Op::SetTable,
                                reg_op(dst),
                                reg_op(tk),
                                reg_op(tv),
                            );
                            self.free_temp(tv)?;
                            self.free_temp(tk)?;
                        }
                        other => {
                            return Err(self.unsupported(
                                *entry,
                                describe(&other),
                            ))
                        }
                    }
                }
                Ok(())
            }
            other => Err(self.unsupported(node, describe(&other))),
        }
    }
}

/// Build the bootstrap proto executed at load time to derive the `u`
/// mixed into every main-tree derivation seed (see `encoder`): a
/// straight-line sequence of LoadK/Add/Sub/Mul over 8 registers whose
/// result the encoder reproduces exactly (all intermediates are
/// integers with |v| < 2^53, exact in f64). Value-tracked during
/// generation; deterministic per build seed.
pub fn bootstrap_proto(seed: u64, root_checksum: u32) -> Proto {
    fn add_const(consts: &mut Vec<Const>, v: i64) -> u32 {
        consts.push(Const::Int(v));
        (consts.len() - 1) as u32
    }
    fn operand(
        rng: &mut crate::layout::Rng,
        consts: &mut Vec<Const>,
        vals: &[i64; 8],
    ) -> (i32, i64) {
        if rng.below(2) == 0 {
            let r = rng.below(8) as usize;
            (reg_op(r as u32), vals[r])
        } else {
            let v = rng.below(121) as i64 - 60;
            let k = add_const(consts, v);
            (const_op(k), v)
        }
    }
    let mut rng = crate::layout::Rng::new(seed ^ 0xB007_5754_900D_5EED);
    let mut consts: Vec<Const> = Vec::new();
    let mut code: Vec<Instr> = Vec::new();
    let mut vals = [0i64; 8];
    for (j, slot) in vals.iter_mut().enumerate() {
        let v = rng.below(2001) as i64 - 1000;
        let k = add_const(&mut consts, v);
        code.push(Instr::new(Op::LoadK, reg_op(j as u32), const_op(k), 0));
        *slot = v;
    }
    for _ in 0..28 {
        let mut op = match rng.below(3) {
            0 => Op::Add,
            1 => Op::Sub,
            _ => Op::Mul,
        };
        let (b, bv) = operand(&mut rng, &mut consts, &vals);
        let (c, cv) = operand(&mut rng, &mut consts, &vals);
        if op == Op::Mul && (bv.abs() > (1 << 20) || cv.abs() > (1 << 20)) {
            op = Op::Add;
        }
        let r = match op {
            Op::Add => bv + cv,
            Op::Sub => bv - cv,
            _ => bv * cv,
        };
        if r.abs() > (1i64 << 48) {
            continue;
        }
        let dest = rng.below(8) as usize;
        code.push(Instr::new(op, reg_op(dest as u32), b, c));
        vals[dest] = r;
    }
    let src = rng.below(8) as usize;
    // v10 interlock: fold the main root header checksum into the
    // result (`(src + checksum) * 3`; all magnitudes stay < 2^52 so
    // f64 arithmetic in the VM and in `boot_value` agree exactly).
    // The execution result `u` thereby depends on the main tree's
    // root header, not on the bootstrap proto alone.
    let dst = if src == 7 { 6 } else { 7 };
    let kchk = add_const(&mut consts, root_checksum as i64);
    code.push(Instr::new(Op::LoadK, reg_op(dst), const_op(kchk), 0));
    code.push(Instr::new(
        Op::Add,
        reg_op(dst),
        reg_op(src as u32),
        reg_op(dst),
    ));
    let k3 = add_const(&mut consts, 3);
    code.push(Instr::new(
        Op::Mul,
        reg_op(dst),
        reg_op(dst),
        const_op(k3),
    ));
    let kz = add_const(&mut consts, 0);
    code.push(Instr::new(
        Op::Add,
        reg_op(0),
        reg_op(dst),
        const_op(kz),
    ));
    code.push(Instr::new(Op::Return, reg_op(0), 1, 0));
    Proto {
        params: 0,
        is_vararg: false,
        max_regs: 8,
        consts,
        code,
        children: Vec::new(),
    }
}
