// Vmify step

use crate::ast::Ast;
use crate::pipeline::StepSpec;
use crate::steps::{Settings, Step, StepCtx};
use crate::Error;

pub struct Vmify;

impl Vmify {
    pub fn new(spec: &StepSpec) -> Result<Vmify, Error> {
        Settings::parse(spec, "Vmify", &[])?;
        Ok(Vmify)
    }
}

impl Step for Vmify {
    fn name(&self) -> &'static str {
        "Vmify"
    }

    fn apply(&mut self, ast: &mut Ast, ctx: &mut StepCtx) -> Result<Option<Ast>, Error> {
        if ast.line_mode {
            crate::steps::flatten_dispatch(ast, ctx.rng);
            return Ok(None);
        }
        if crate::steps::has_class(ast) {
            crate::steps::flatten_dispatch(ast, ctx.rng);
            return Ok(None);
        }
        let proto = crate::vm::compile(ast)?;
        crate::vm::emit_ast(ast, proto, &mut *ctx.rng, ctx.cfg.lua_version)?;
        Ok(None)
    }
}
