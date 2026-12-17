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
    };
    c.frames[0].proto.line = 1;
    c.block(body, true)?;
    c.emit(Op::Return0, &[]);
    let mut proto = c.frames.pop().unwrap().proto;
    optimize::run(&mut proto);
    Ok(proto)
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

    fn owner_of(&self, scope: ScopeId) -> ScopeId {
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

    // two adjacent registers, for call results consumed as a pair
    pub(crate) fn alloc_pair(&mut self) -> (u32, u32) {
        let fi = self.cur;
        let f = &mut self.frames[fi];
        let mut free: Vec<u32> = f.free.to_vec();
        free.sort_unstable();
        for w in free.windows(2) {
            if w[1] == w[0] + 1 {
                let (a, b) = (w[0], w[1]);
                f.free.retain(|r| *r != a && *r != b);
                f.regs.insert(a, RegKind::Temporary);
                f.regs.insert(b, RegKind::Temporary);
                return (a, b);
            }
        }
        let a = f.proto.max_register + 1;
        let b = a + 1;
        f.proto.max_register = b;
        f.regs.insert(a, RegKind::Temporary);
        f.regs.insert(b, RegKind::Temporary);
        (a, b)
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

    pub(crate) fn free(&mut self, register: u32) {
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

    pub(crate) fn function_literal(&mut self, node: NodeId) -> Result<u32, Error> {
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
        let mut proto = self.frames.pop().unwrap().proto;
        proto.name = name;
        proto.line = line;
        self.cur = parent;
        let index = {
            let f = &mut self.frames[parent];
            f.proto.children.push(proto);
            f.proto.children.len() as u32
        };
        let register = self.alloc();
        self.emit(Op::Closure, &[n(register), n(index)]);
        Ok(register)
    }
}
