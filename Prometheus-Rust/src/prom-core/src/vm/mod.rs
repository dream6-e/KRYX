// register vm. see vm/*.rs

pub mod analysis;
pub mod calls;
pub mod compiler;
pub mod control_flow;
pub mod data;
pub mod emit;
pub mod expressions;
pub mod expressions_tables;
pub mod flatten;
pub mod instruction_mutation;
pub mod layout;
pub mod opcodes;
pub mod optimize;
pub mod runtime;
pub mod runtime_calls;
pub mod runtime_dispatch;
pub mod statements;
pub mod strings;

use crate::ast::Ast;
use crate::lex::LuaVersion;
use crate::Error;

pub use opcodes::Op;

// one instruction operand: a number or an inline register list
// (clears and fixed-arity call arguments)
#[derive(Clone, Debug, PartialEq)]
pub enum Arg {
    N(i64),
    L(Vec<i64>),
}

impl Arg {
    pub fn num(&self) -> i64 {
        match self {
            Arg::N(v) => *v,
            Arg::L(v) => v.len() as i64,
        }
    }
}

pub fn n(v: impl Into<i64>) -> Arg {
    Arg::N(v.into())
}

pub fn l(v: &[u32]) -> Arg {
    Arg::L(v.iter().map(|x| *x as i64).collect())
}

// semantic instruction stream used between compiler and emitter
#[derive(Clone, Debug, PartialEq)]
pub struct Ins {
    pub op: Op,
    pub args: Vec<Arg>,
    pub line: u32,
}

impl Ins {
    pub fn new(op: Op, args: Vec<Arg>) -> Ins {
        Ins { op, args, line: 0 }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Proto {
    pub code: Vec<Ins>,
    pub constants: Vec<KConst>,
    pub children: Vec<Proto>,
    // (kind, index): 0 = local register, 1 = parent upvalue
    pub captures: Vec<(u32, u32)>,
    // (register, captured)
    pub params: Vec<(u32, bool)>,
    pub vararg: bool,
    pub max_register: u32,
    pub name: Option<String>,
    pub line: u32,
    /// Per-prototype token-to-PC entries added by VM control-flow obfuscation.
    #[doc(hidden)]
    pub jump_map: Vec<(i64, i64)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum KConst {
    Nil,
    Bool(bool),
    Num(f64),
    Str(Vec<u8>),
}

// compile the whole tree into one prototype
pub fn compile(ast: &mut Ast) -> Result<Proto, Error> {
    compiler::run(ast)
}

// replace the ast body with the runtime invocation for the prototype
pub fn emit_ast(
    ast: &mut Ast,
    proto: Proto,
    rng: &mut crate::rng::Rng,
    version: LuaVersion,
) -> Result<(), Error> {
    emit::run(ast, proto, rng, version)
}

// flatten a generated vm interpreter through cff; returns true when flattened
pub fn flatten(ast: &mut Ast, rng: &mut crate::rng::Rng) -> Result<bool, Error> {
    flatten::run(ast, rng)
}

pub fn hoist_strings(ast: &mut Ast) {
    strings::run(ast)
}
