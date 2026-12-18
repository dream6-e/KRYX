// lower scoped ast nodes into function prototypes of semantic instructions.

use std::collections::HashMap;

use crate::ast::{Ast, Kind, NodeId, ScopeId};
use crate::bind;
use crate::Error;

use super::analysis;
use super::opcodes::Op;
use super::optimize;
use super::statements::LoopRec;
use super::{n, Arg, Ins, KConst, Proto};

#[derive(Clone, Copy, PartialEq, Eq)]
enum RegKind {
    Temporary,
    Local,
}

#[derive(PartialEq, Eq, Hash)]
enum CKey {
    Nil,
    Bool(bool),
    Num(u64),
    Str(Vec<u8>),
}

struct Frame {
    proto: Proto,
    owner: ScopeId,
    parent: Option<usize>,
    locals: HashMap<(ScopeId, u32), u32>,
    upvalues: HashMap<(ScopeId, u32), u32>,
    const_ids: HashMap<CKey, u32>,
    regs: HashMap<u32, RegKind>,
    free: Vec<u32>,
    active_loops: u32,
    hoisted: HashMap<u32, u32>,
    constant_regs: std::collections::HashSet<u32>,
}

impl Frame {
    fn new(owner: ScopeId, parent: Option<usize>, vararg: bool) -> Frame {
        Frame {
            proto: Proto {
                vararg,
                ..Default::default()
            },
            owner,
            parent,
            locals: HashMap::new(),
            upvalues: HashMap::new(),
            const_ids: HashMap::new(),
            regs: HashMap::new(),
            free: Vec::new(),
            active_loops: 0,
            hoisted: HashMap::new(),
            constant_regs: std::collections::HashSet::new(),
        }
    }
}

pub(crate) struct Compiler<'a> {
    pub(crate) ast: &'a Ast,
    owners: HashMap<ScopeId, ScopeId>,
    captured: std::collections::HashSet<(ScopeId, u32)>,
    frames: Vec<Frame>,
    cur: usize,
    pub(crate) scope_stack: Vec<ScopeId>,
    pub(crate) loops: Vec<LoopRec>,
    pub(crate) cur_line: u32,
    fn_names: HashMap<NodeId, String>,
    // loop variables whose per-iteration cleanup is handled by the loop itself
    pub(crate) skip_clear: std::collections::HashSet<(ScopeId, u32)>,
}

pub fn run(ast: &mut Ast) -> Result<Proto, Error> {
    bind::analyze(ast)?;
    let an = analysis::build(ast);
    let root = ast.root;
    let body = body_of(ast, root)?;
    let owner = ast
        .node(body)
        .scope
        .ok_or_else(|| Error::General("vm: function body has no scope".into()))?;
    let mut fn_names: HashMap<NodeId, String> = HashMap::new();
    for n in ast.collect(root) {
        match ast.kind(n) {
            Kind::Assign { lhs, rhs } => {
                for (target, value) in lhs.iter().zip(rhs.iter()) {
                    if !matches!(ast.kind(*value), Kind::FuncLit { .. }) {
                        continue;
                    }
                    let name = match ast.kind(*target) {
                        Kind::AssignVar { sym } => Some(ast.sym_name(*sym).to_string()),
                        Kind::AssignGlobal { name } => Some(name.clone()),
                        Kind::AssignIndex { index, .. } => match ast.kind(*index) {
                            Kind::Str { value } => {
                                Some(String::from_utf8_lossy(value).into_owned())
                            }
                            _ => None,
                        },
                        _ => None,
                    };
                    if let Some(name) = name {
                        fn_names.insert(*value, name);
                    }
                }
            }
            Kind::Table { entries } => {
                for entry in entries {
                    if let Kind::KeyedEntry { key, value } = ast.kind(*entry) {
                        if let (Kind::Str { value: name }, Kind::FuncLit { .. }) =
                            (ast.kind(*key), ast.kind(*value))
                        {
                            fn_names.insert(*value, String::from_utf8_lossy(name).into_owned());
                        }
                    }
                }
            }
            Kind::LocalDecl { syms, exprs, .. } => {
                for (sym, value) in syms.iter().zip(exprs.iter()) {
                    if matches!(ast.kind(*value), Kind::FuncLit { .. }) {
                        fn_names.insert(*value, ast.sym_name(*sym).to_string());
                    }
                }
            }
            _ => {}
        }
    }
    let mut c = Compiler {
        ast,
        owners: an.owners,
        captured: an.captured,
        frames: vec![Frame::new(owner, None, true)],
        cur: 0,
        scope_stack: Vec::new(),
        loops: Vec::new(),
        cur_line: 1,
        fn_names,
        skip_clear: std::collections::HashSet::new(),
    };
    c.frames[0].proto.line = 1;
    c.block(body, true)?;
    c.emit(Op::Return0, &[]);
    let hoisted = std::mem::take(&mut c.frames[0].hoisted);
    let mut proto = c.frames.pop().unwrap().proto;
    flush_hoisted(&mut proto, &hoisted);
    optimize::run(&mut proto);
    Ok(proto)
}

fn flush_hoisted(proto: &mut Proto, hoisted: &HashMap<u32, u32>) {
    if hoisted.is_empty() {
        return;
    }
    let mut items: Vec<(u32, u32)> = hoisted.iter().map(|(k, r)| (*r, *k)).collect();
    items.sort();
    let count = items.len();
    let prologue: Vec<Ins> = items
        .into_iter()
        .map(|(reg, k)| Ins {
            op: Op::Load,
            args: vec![n(reg), n(k)],
            line: proto.line,
        })
        .collect();
    proto.code.splice(0..0, prologue);
    for ins in &mut proto.code[count..] {
        let shift = |arg: Option<&mut Arg>| {
            if let Some(Arg::N(v)) = arg {
                if *v > 0 {
                    *v += count as i64;
                }
            }
        };
        match ins.op {
            Op::Jmp => shift(ins.args.first_mut()),
            Op::JTrue | Op::JFalse => shift(ins.args.get_mut(1)),
            Op::ForNext => shift(ins.args.get_mut(3)),
            Op::IterNext => {
                if let Some(Arg::L(list)) = ins.args.get_mut(3) {
                    for pos in [0usize, 3] {
                        if let Some(v) = list.get_mut(pos) {
                            if *v > 0 {
                                *v += count as i64;
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

fn body_of(ast: &Ast, id: NodeId) -> Result<NodeId, Error> {
    match &ast.node(id).kind {
        Kind::Top { body } => Ok(*body),
        Kind::FuncLit { body, .. } => Ok(*body),
        Kind::FuncDecl { body, .. } => Ok(*body),
        Kind::LocalFuncDecl { body, .. } => Ok(*body),
        _ => Err(Error::General("vm: expected a function node".into())),
    }
}

impl<'a> Compiler<'a> {
    fn frame(&mut self) -> &mut Frame {
        &mut self.frames[self.cur]
    }

    pub(crate) fn owner_of(&self, scope: ScopeId) -> ScopeId {
        self.owners.get(&scope).copied().unwrap_or(scope)
    }

    fn alloc_at(&mut self, fi: usize) -> u32 {
        let f = &mut self.frames[fi];
        if let Some(r) = f.free.pop() {
            assert!(!f.regs.contains_key(&r), "Register already allocated");
            f.regs.insert(r, RegKind::Temporary);
            return r;
        }
        f.proto.max_register += 1;
        let r = f.proto.max_register;
        assert!(!f.regs.contains_key(&r), "Register already allocated");
        f.regs.insert(r, RegKind::Temporary);
        r
    }

    pub(crate) fn alloc(&mut self) -> u32 {
        let fi = self.cur;
        self.alloc_at(fi)
    }

    pub(crate) fn emit_at(&mut self, fi: usize, op: Op, args: &[Arg]) -> usize {
        let line = self.cur_line;
        let code = &mut self.frames[fi].proto.code;
        code.push(Ins {
            op,
            args: args.to_vec(),
            line,
        });
        code.len()
    }

    pub(crate) fn emit(&mut self, op: Op, args: &[Arg]) -> usize {
        let fi = self.cur;
        self.emit_at(fi, op, args)
    }

    pub(crate) fn position(&self) -> i64 {
        self.frames[self.cur].proto.code.len() as i64 + 1
    }

    // operand is 1-based like the reference
    pub(crate) fn patch(&mut self, index: usize, operand: usize, value: i64) {
        let ins = &mut self.frames[self.cur].proto.code[index - 1];
        if operand <= ins.args.len() {
            ins.args[operand - 1] = n(value);
        } else {
            while ins.args.len() < operand {
                ins.args.push(n(0));
            }
            ins.args[operand - 1] = n(value);
        }
    }

    // patch an element of an inline list operand (operand and element are 1-based)
    pub(crate) fn patch_list(&mut self, index: usize, operand: usize, element: usize, value: i64) {
        let ins = &mut self.frames[self.cur].proto.code[index - 1];
        if let Some(Arg::L(list)) = ins.args.get_mut(operand - 1) {
            if element <= list.len() {
                list[element - 1] = value;
            }
        }
    }

    pub(crate) fn free(&mut self, register: u32) {
        if self.frames[self.cur].constant_regs.contains(&register) {
            return;
        }
        let fi = self.cur;
        {
            let f = &mut self.frames[fi];
            assert!(
                f.regs.get(&register) == Some(&RegKind::Temporary),
                "Cannot release register {}",
                register
            );
        }
        self.emit(Op::Clear, &[n(register)]);
        let f = &mut self.frames[fi];
        f.regs.remove(&register);
        f.free.push(register);
    }

    // return an allocated but still untouched temporary to the free list
    fn discard_unused(&mut self, register: u32) {
        let fi = self.cur;
        let f = &mut self.frames[fi];
        assert!(
            f.regs.get(&register) == Some(&RegKind::Temporary),
            "Cannot release register {}",
            register
        );
        f.regs.remove(&register);
        f.free.push(register);
    }

    fn can_into(&self, node: NodeId) -> bool {
        if self.ast.node(node).paren {
            return false;
        }
        let kind = &self.ast.node(node).kind;
        match kind {
            Kind::Number { .. }
            | Kind::Bool { .. }
            | Kind::Str { .. }
            | Kind::Nil
            | Kind::Var { .. }
            | Kind::Global { .. }
            | Kind::Index { .. }
            | Kind::FuncLit { .. }
            | Kind::Table { .. } => true,
            other => {
                super::expressions::bin_op(other).is_some()
                    || super::expressions::un_op(other).is_some()
            }
        }
    }

    pub(crate) fn local_register_at(&mut self, fi: usize, scope: ScopeId, id: u32) -> u32 {
        assert_eq!(
            self.owners.get(&scope).copied(),
            Some(self.frames[fi].owner),
            "Local belongs to another function"
        );
        if let Some(r) = self.frames[fi].locals.get(&(scope, id)) {
            return *r;
        }
        let r = self.alloc_at(fi);
        let f = &mut self.frames[fi];
        f.regs.insert(r, RegKind::Local);
        f.locals.insert((scope, id), r);
        r
    }

    pub(crate) fn local_register(&mut self, scope: ScopeId, id: u32) -> u32 {
        let fi = self.cur;
        self.local_register_at(fi, scope, id)
    }

    pub(crate) fn is_captured(&self, scope: ScopeId, id: u32) -> bool {
        self.captured.contains(&(scope, id))
    }

    pub(crate) fn constant(&mut self, value: KConst) -> u32 {
        let key = match &value {
            KConst::Nil => CKey::Nil,
            KConst::Bool(b) => CKey::Bool(*b),
            KConst::Num(v) => {
                if v.is_nan() {
                    // nan cannot be a table key
                    let f = &mut self.frame();
                    f.proto.constants.push(value);
                    return f.proto.constants.len() as u32;
                }
                CKey::Num(v.to_bits())
            }
            KConst::Str(s) => CKey::Str(s.clone()),
        };
        let f = &mut self.frame();
        if let Some(i) = f.const_ids.get(&key) {
            return *i;
        }
        f.proto.constants.push(value);
        let index = f.proto.constants.len() as u32;
        f.const_ids.insert(key, index);
        index
    }

    pub(crate) fn load(&mut self, value: Option<KConst>) -> u32 {
        let register = self.alloc();
        match value {
            None => {
                self.emit(Op::Nil, &[n(register)]);
            }
            Some(KConst::Num(v)) if v == 0.0 && v.is_sign_negative() => {
                // lua 5.1 merges signed zero literals in one function's constants
                let k = self.constant(KConst::Num(0.0));
                self.emit(Op::Load, &[n(register), n(k)]);
                self.emit(Op::Neg, &[n(register), n(register)]);
            }
            Some(v) => {
                let k = self.constant(v);
                self.emit(Op::Load, &[n(register), n(k)]);
            }
        }
        register
    }

    pub(crate) fn enter_loop(&mut self) {
        let fi = self.cur;
        self.frames[fi].active_loops += 1;
    }

    pub(crate) fn leave_loop(&mut self) {
        let fi = self.cur;
        self.frames[fi].active_loops -= 1;
    }

    fn literal_kconst(&self, node: NodeId) -> Result<Option<KConst>, Error> {
        Ok(match &self.ast.node(node).kind {
            Kind::Nil => Some(KConst::Nil),
            Kind::Bool { value } => Some(KConst::Bool(*value)),
            Kind::Str { value } => Some(KConst::Str(value.clone())),
            Kind::Number { value } => Some(KConst::Num(super::expressions::number_value(value)?)),
            _ => None,
        })
    }

    // give a constant used inside a loop a dedicated register loaded once at
    // function entry; the register is never cleared
    pub(crate) fn hoist_literal(&mut self, value: KConst) -> u32 {
        let k = self.constant(value);
        let fi = self.cur;
        if let Some(reg) = self.frames[fi].hoisted.get(&k) {
            return *reg;
        }
        let reg = self.frames[fi].proto.max_register + 1;
        self.frames[fi].proto.max_register = reg;
        self.frames[fi].hoisted.insert(k, reg);
        self.frames[fi].constant_regs.insert(reg);
        reg
    }

    fn capture_at(&mut self, fi: usize, scope: ScopeId, id: u32) -> u32 {
        if let Some(i) = self.frames[fi].upvalues.get(&(scope, id)) {
            return *i;
        }
        let parent = match self.frames[fi].parent {
            Some(p) => p,
            None => panic!("Unresolved root upvalue"),
        };
        let description = if self.owner_of(scope) == self.frames[parent].owner {
            assert!(
                self.is_captured(scope, id),
                "Captured local missing analysis"
            );
            let r = self.local_register_at(parent, scope, id);
            (0u32, r)
        } else {
            let c = self.capture_at(parent, scope, id);
            (1u32, c)
        };
        let f = &mut self.frames[fi];
        f.proto.captures.push(description);
        let index = f.proto.captures.len() as u32;
        f.upvalues.insert((scope, id), index);
        index
    }

    pub(crate) fn capture(&mut self, scope: ScopeId, id: u32) -> u32 {
        let fi = self.cur;
        self.capture_at(fi, scope, id)
    }

    fn scope_name(&self, scope: ScopeId, id: u32) -> Vec<u8> {
        self.ast.scopes[scope as usize].variables[id as usize - 1]
            .as_bytes()
            .to_vec()
    }

    pub(crate) fn read_variable(&mut self, scope: ScopeId, id: u32) -> u32 {
        let register = self.alloc();
        if self.ast.scopes[scope as usize].is_global {
            let name = self.scope_name(scope, id);
            let op = if matches!(
                name.as_slice(),
                b"getfenv"
                    | b"setfenv"
                    | b"loadstring"
                    | b"load"
                    | b"debug"
                    | b"pcall"
                    | b"xpcall"
                    | b"error"
                    | b"assert"
            ) {
                Op::GlobalV
            } else {
                Op::Global
            };
            let k = self.constant(KConst::Str(name));
            self.emit(op, &[n(register), n(k)]);
        } else if self.owner_of(scope) == self.frames[self.cur].owner {
            let captured = self.is_captured(scope, id);
            let local = self.local_register(scope, id);
            let op = if captured { Op::GetCell } else { Op::Move };
            self.emit(op, &[n(register), n(local)]);
        } else {
            let up = self.capture(scope, id);
            self.emit(Op::GetUp, &[n(register), n(up)]);
        }
        register
    }

    pub(crate) fn write_variable(&mut self, scope: ScopeId, id: u32, source: u32) {
        if self.ast.scopes[scope as usize].is_global {
            let k = self.constant(KConst::Str(self.scope_name(scope, id)));
            self.emit(Op::SetGlobal, &[n(k), n(source)]);
        } else if self.owner_of(scope) == self.frames[self.cur].owner {
            let captured = self.is_captured(scope, id);
            let local = self.local_register(scope, id);
            let op = if captured { Op::SetCell } else { Op::Move };
            self.emit(op, &[n(local), n(source)]);
        } else {
            let up = self.capture(scope, id);
            self.emit(Op::SetUp, &[n(up), n(source)]);
        }
    }

    pub(crate) fn init_variable(&mut self, scope: ScopeId, id: u32, source: Option<u32>) {
        let captured = self.is_captured(scope, id);
        let local = self.local_register(scope, id);
        let op = if captured { Op::Cell } else { Op::Move };
        self.emit(op, &[n(local), n(source.unwrap_or(0))]);
    }

    // true when the variable can be written directly: plain local in this function
    pub(crate) fn plain_local(&self, scope: ScopeId, id: u32) -> bool {
        !self.ast.scopes[scope as usize].is_global
            && self.owner_of(scope) == self.frames[self.cur].owner
            && !self.is_captured(scope, id)
    }

    pub(crate) fn plain_local_register(&mut self, scope: ScopeId, id: u32) -> u32 {
        self.local_register(scope, id)
    }

    // literal or plain local: evaluating it cannot run user code
    pub(crate) fn readonly(&self, node: NodeId) -> bool {
        if self.ast.node(node).paren {
            return false;
        }
        match self.ast.node(node).kind {
            Kind::Nil | Kind::Number { .. } | Kind::Bool { .. } | Kind::Str { .. } => true,
            Kind::Var { .. } => match self.ast.node(node).scope {
                Some(scope) => self.plain_local(scope, self.ast.node(node).id),
                None => false,
            },
            _ => false,
        }
    }

    // register holding the value of a plain local, without emitting a copy
    pub(crate) fn operand_register(&mut self, node: NodeId) -> Option<u32> {
        if self.ast.node(node).paren {
            return None;
        }
        match self.ast.node(node).kind {
            Kind::Var { .. } => {
                let scope = self.ast.node(node).scope?;
                let id = self.ast.node(node).id;
                if self.plain_local(scope, id) {
                    Some(self.local_register(scope, id))
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    // true when the body writes the given local variable (direct assignment or
    // function declaration target)
    pub(crate) fn body_writes_local(&self, body: NodeId, scope: ScopeId, id: u32) -> bool {
        for node in self.ast.collect(body) {
            let nd = self.ast.node(node);
            match &nd.kind {
                Kind::AssignVar { .. } => {
                    if nd.scope == Some(scope) && nd.id == id {
                        return true;
                    }
                }
                Kind::Compound { lhs, .. } => {
                    let target = self.ast.node(*lhs);
                    if matches!(target.kind, Kind::AssignVar { .. })
                        && target.scope == Some(scope)
                        && target.id == id
                    {
                        return true;
                    }
                }
                Kind::FuncDecl { .. } | Kind::LocalFuncDecl { .. }
                    if nd.scope == Some(scope) && nd.id == id =>
                {
                    return true;
                }
                _ => {}
            }
        }
        false
    }

    // true when a node reads the plain local mapped to the given register
    pub(crate) fn node_reads_register(&self, node: NodeId, register: u32) -> bool {
        let mut stack = vec![node];
        while let Some(id) = stack.pop() {
            let nd = self.ast.node(id);
            if matches!(nd.kind, Kind::Var { .. }) {
                if let Some(scope) = nd.scope {
                    if self.plain_local(scope, nd.id)
                        && self.frames[self.cur].locals.get(&(scope, nd.id)) == Some(&register)
                    {
                        return true;
                    }
                }
            }
            self.ast.children(id, &mut stack);
        }
        false
    }

    // map a read-only loop variable directly onto an existing register
    pub(crate) fn alias_local(&mut self, scope: ScopeId, id: u32, register: u32) {
        self.skip_clear.insert((scope, id));
        let fi = self.cur;
        self.frames[fi].locals.insert((scope, id), register);
    }

    // evaluate an operand: reuse a plain local's register directly, otherwise
    // emit into a temporary (recursively using direct destinations)
    fn operand(&mut self, node: NodeId, _allow_direct: bool) -> Result<(u32, bool), Error> {
        self.eval_operand(node)
    }

    // returns (register, owned); owned registers are temporaries to free
    pub(crate) fn eval_operand(&mut self, node: NodeId) -> Result<(u32, bool), Error> {
        if let Some(span) = self.ast.span(node) {
            self.cur_line = span.start_line;
        }
        if let Some(reg) = self.operand_register(node) {
            return Ok((reg, false));
        }
        if self.frames[self.cur].active_loops > 0 && !self.ast.node(node).paren {
            if let Some(value) = self.literal_kconst(node)? {
                if !matches!(value, KConst::Num(v) if v == 0.0 && v.is_sign_negative()) {
                    let reg = self.hoist_literal(value);
                    return Ok((reg, false));
                }
            }
        }
        if self.can_into(node) {
            let tmp = self.alloc();
            if self.expression_into(node, tmp)? {
                return Ok((tmp, true));
            }
            self.discard_unused(tmp);
        }
        Ok((self.expression(node, 1)?[0], true))
    }

    // evaluate the expression straight into the destination local when it is a
    // simple producer; returns true when the destination was written directly
    pub(crate) fn expression_into(&mut self, node: NodeId, dst: u32) -> Result<bool, Error> {
        if let Some(span) = self.ast.span(node) {
            self.cur_line = span.start_line;
        }
        let kind = self.ast.node(node).kind.clone();
        match kind {
            Kind::Number { value } => {
                let value = super::expressions::number_value(&value)?;
                self.load_constant_into(KConst::Num(value), dst);
                Ok(true)
            }
            Kind::Bool { value } => {
                self.load_constant_into(KConst::Bool(value), dst);
                Ok(true)
            }
            Kind::Str { value } => {
                self.load_constant_into(KConst::Str(value), dst);
                Ok(true)
            }
            Kind::Nil => {
                self.emit(Op::Nil, &[n(dst)]);
                Ok(true)
            }
            Kind::Var { .. } | Kind::Global { .. } => {
                let scope = self.ast.node(node).scope.unwrap();
                let id = self.ast.node(node).id;
                if self.ast.scopes[scope as usize].is_global {
                    let name = self.scope_name(scope, id);
                    let op = if matches!(
                        name.as_slice(),
                        b"getfenv"
                            | b"setfenv"
                            | b"loadstring"
                            | b"load"
                            | b"debug"
                            | b"pcall"
                            | b"xpcall"
                            | b"error"
                            | b"assert"
                    ) {
                        Op::GlobalV
                    } else {
                        Op::Global
                    };
                    let k = self.constant(KConst::Str(name));
                    self.emit(op, &[n(dst), n(k)]);
                    Ok(true)
                } else if self.owner_of(scope) == self.frames[self.cur].owner {
                    let captured = self.is_captured(scope, id);
                    let local = self.local_register(scope, id);
                    if local == dst {
                        return Ok(true);
                    }
                    let op = if captured { Op::GetCell } else { Op::Move };
                    self.emit(op, &[n(dst), n(local)]);
                    Ok(true)
                } else {
                    let up = self.capture(scope, id);
                    self.emit(Op::GetUp, &[n(dst), n(up)]);
                    Ok(true)
                }
            }
            Kind::Index { base, index, .. } => {
                if let Kind::Str { value } = self.ast.kind(index) {
                    if value.as_slice() == b"sort" {
                        let table_global = matches!(
                            self.ast.kind(base),
                            Kind::Global { name } if name.as_bytes() == b"table"
                        );
                        if table_global {
                            self.emit(Op::GetSort, &[n(dst)]);
                            return Ok(true);
                        }
                    }
                }
                let (base_reg, base_tmp) = self.operand(base, self.readonly(index))?;
                let (key_reg, key_tmp) = self.operand(index, true)?;
                self.emit(Op::GetTable, &[n(dst), n(base_reg), n(key_reg)]);
                if key_tmp {
                    self.free(key_reg);
                }
                if base_tmp {
                    self.free(base_reg);
                }
                Ok(true)
            }
            Kind::FuncLit { .. } => {
                self.function_literal_into(node, Some(dst))?;
                Ok(true)
            }
            Kind::Table { .. } => {
                self.compile_table_into(node, Some(dst))?;
                Ok(true)
            }
            _ => {
                let bin = super::expressions::bin_op(&kind);
                let un = super::expressions::un_op(&kind);
                let bin_ids = super::expressions::two(&kind);
                let un_id = super::expressions::one(&kind);
                if let Some(op) = bin {
                    let (lhs, rhs) = bin_ids.unwrap();
                    // write a nested left subexpression straight into dst when
                    // the right operand is a literal or a different plain local
                    let lhs_direct_other = match self.operand_register(lhs) {
                        Some(reg) => reg != dst,
                        None => false,
                    };
                    if !lhs_direct_other && self.can_into(lhs) && self.readonly(rhs) {
                        let rhs_not_dst = match self.operand_register(rhs) {
                            Some(reg) => reg != dst,
                            None => true,
                        };
                        if rhs_not_dst && self.expression_into(lhs, dst)? {
                            let (right, right_tmp) = self.eval_operand(rhs)?;
                            debug_assert_ne!(right, dst);
                            self.emit(op, &[n(dst), n(dst), n(right)]);
                            if right_tmp {
                                self.free(right);
                            }
                            return Ok(true);
                        }
                    }
                    let (left, left_tmp) = self.operand(lhs, self.readonly(rhs))?;
                    let (right, right_tmp) = self.operand(rhs, true)?;
                    self.emit(op, &[n(dst), n(left), n(right)]);
                    if right_tmp {
                        self.free(right);
                    }
                    if left_tmp {
                        self.free(left);
                    }
                    return Ok(true);
                }
                if let Some(op) = un {
                    let operand = un_id.unwrap();
                    let (source, source_tmp) = self.operand(operand, true)?;
                    self.emit(op, &[n(dst), n(source)]);
                    if source_tmp {
                        self.free(source);
                    }
                    return Ok(true);
                }
                Ok(false)
            }
        }
    }

    fn load_constant_into(&mut self, value: KConst, dst: u32) {
        match value {
            KConst::Num(v) if v == 0.0 && v.is_sign_negative() => {
                let k = self.constant(KConst::Num(0.0));
                self.emit(Op::Load, &[n(dst), n(k)]);
                self.emit(Op::Neg, &[n(dst), n(dst)]);
            }
            other => {
                let k = self.constant(other);
                self.emit(Op::Load, &[n(dst), n(k)]);
            }
        }
    }

    pub(crate) fn function_literal(&mut self, node: NodeId) -> Result<u32, Error> {
        self.function_literal_into(node, None)
    }

    pub(crate) fn function_literal_into(
        &mut self,
        node: NodeId,
        dst: Option<u32>,
    ) -> Result<u32, Error> {
        let kind = self.ast.node(node).kind.clone();
        // names are debug metadata only; keep them out of the data unless the
        // script observes them through debug
        let keep = self.ast.keep_function_names || self.ast.line_mode;
        let name = if keep {
            match &kind {
                Kind::FuncDecl { name: Some(n), .. } => Some(n.clone()),
                Kind::LocalFuncDecl { sym, .. } => Some(self.ast.sym_name(*sym).to_string()),
                _ => self.fn_names.get(&node).cloned(),
            }
        } else {
            None
        };
        let line = self.ast.span(node).map(|s| s.start_line).unwrap_or(0);
        let (args, body) = match kind {
            Kind::FuncLit { args, body } => (args, body),
            Kind::FuncDecl { args, body, .. } => (args, body),
            Kind::LocalFuncDecl { args, body, .. } => (args, body),
            _ => return Err(Error::General("vm: not a function literal".into())),
        };
        let body_scope = self
            .ast
            .node(body)
            .scope
            .ok_or_else(|| Error::General("vm: function body has no scope".into()))?;
        let parent = self.cur;
        self.frames
            .push(Frame::new(body_scope, Some(parent), false));
        let fi = self.frames.len() - 1;
        self.cur = fi;
        for arg in args {
            let kind = self.ast.node(arg).kind.clone();
            if matches!(kind, Kind::Vararg) {
                self.frames[fi].proto.vararg = true;
            } else {
                let scope = self.ast.node(arg).scope.unwrap();
                let id = self.ast.node(arg).id;
                let register = self.local_register_at(fi, scope, id);
                let captured = self.is_captured(scope, id);
                self.frames[fi].proto.params.push((register, captured));
            }
        }
        self.block(body, true)?;
        self.emit(Op::Return0, &[]);
        let hoisted = std::mem::take(&mut self.frames[fi].hoisted);
        let mut proto = self.frames.pop().unwrap().proto;
        flush_hoisted(&mut proto, &hoisted);
        proto.name = name;
        proto.line = line;
        self.cur = parent;
        let index = {
            let f = &mut self.frames[parent];
            f.proto.children.push(proto);
            f.proto.children.len() as u32
        };
        let register = dst.unwrap_or_else(|| self.alloc());
        self.emit(Op::Closure, &[n(register), n(index)]);
        Ok(register)
    }
}
