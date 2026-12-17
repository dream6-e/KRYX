// WrapInFunction step

use crate::ast::*;
use crate::pipeline::StepSpec;
use crate::steps::{Setting, Settings, Step, StepCtx};
use crate::Error;

pub struct WrapInFunction {
    iterations: i64,
}

impl WrapInFunction {
    pub fn new(spec: &StepSpec) -> Result<WrapInFunction, Error> {
        let d = [Setting::num("Iterations", 1.0).min(1.0)];
        let s = Settings::parse(spec, "Wrap in Function", &d)?;
        Ok(WrapInFunction {
            iterations: s.num("Iterations") as i64,
        })
    }
}

impl Step for WrapInFunction {
    fn name(&self) -> &'static str {
        "Wrap in Function"
    }

    fn apply(&mut self, ast: &mut Ast, _ctx: &mut StepCtx) -> Result<Option<Ast>, Error> {
        if crate::steps::wrap_sensitive(ast) && crate::steps::ast_uses(ast, &[b"coroutine"]) {
            if !ast.dispatched {
                crate::steps::flatten_dispatch(ast);
            }
            return Ok(None);
        }
        let span = ast.generated_span("WrapInFunction");
        for _ in 0..self.iterations {
            let body = match ast.node(ast.root).kind {
                Kind::Top { body } => body,
                _ => continue,
            };
            let va1 = ast.vararg();
            let va2 = ast.vararg();
            let args = vec![va1];
            let lit = ast.add(Kind::FuncLit { args, body });
            let call = ast.call(lit, vec![va2]);
            let ret = ast.add(Kind::Return { args: vec![call] });
            let block = ast.block(vec![ret]);
            ast.fill(block, Some(span));
            if let Kind::Top { body } = &mut ast.node_mut(ast.root).kind {
                *body = block;
            }
        }
        Ok(None)
    }
}
