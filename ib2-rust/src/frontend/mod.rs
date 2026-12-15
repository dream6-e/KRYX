//! Lua 5.1 front-end: source → custom ISA.
//!
//! The parser is a close port of Lua 5.1.5's `lparser.c` (expression
//! descriptors, operator priorities, jump lists, scope/upvalue rules, the
//! table-constructor flush count and `for` control variables), but instead of
//! emitting Lua 5.1 instructions it emits the custom ISA defined in
//! `isa.rs`.  There is no `luac` step anywhere: the obfuscator consumes the
//! `Program` directly.
//!
//! ## Differences from 5.1 bytecode
//!
//! * registers are 1-based (`(for index)` lives in `R[base+1]`, the loop
//!   variable in `R[base+4]`); register 0 is never used;
//! * comparisons and truth tests are single branch instructions carrying an
//!   *absolute* target, so the paired `JMP` of 5.1 is gone;
//! * `BrSetT`/`BrSetF` replace `TESTSET`: they optionally copy a register and
//!   branch in one instruction;
//! * `LoadBool` has no skip bit: materialising a boolean uses a different
//!   construction (see `exp2reg`);
//! * logical `and`/`or` and unary `not` are compiled with the same
//!   t/f-jump-list machinery as 5.1 so short-circuit semantics and
//!   "what value is produced" match exactly;
//! * `for` loops keep the three hidden control variables and the same
//!   `ForPrep`/`ForLoop`/`TForLoop` shape (their opcodes are the custom ISA's,
//!   the VM implements them).
//!
//! The resulting instruction stream is then lowered further by `ircompile.rs`
//! (expanding canonical ops into `lower.rs` micro-ops) before serialization.

pub mod codegen;
pub mod lexer;
pub mod parser;

use crate::isa::Program;

/// Compile Lua 5.1 source to the custom ISA.  On error, returns
/// `<chunkname>:<line>: <message>` the way `luac` would speak.
pub fn compile(source: &[u8], chunkname: &str) -> Result<Program, String> {
    let parsed = parser::parse(source, chunkname)?;
    Ok(codegen::compile(&parsed, chunkname))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_chunk_compiles_to_a_single_return() {
        let p = compile(b"", "=t").unwrap();
        assert_eq!(p.protos.len(), 1);
        let root = &p.protos[p.root];
        assert_eq!(root.code.len(), 1);
        assert_eq!(root.code[0].op, crate::isa::COp::Return);
        assert!(root.is_vararg);
    }

    #[test]
    fn print_hello() {
        let p = compile(b"print('hi')", "=t").unwrap();
        let root = &p.protos[p.root];
        assert_eq!(root.constants.len(), 2); // "print" and "hi"
        assert!(root
            .code
            .iter()
            .any(|i| i.op == crate::isa::COp::GetGlob));
    }
}
