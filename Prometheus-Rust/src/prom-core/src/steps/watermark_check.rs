// WatermarkCheck step: checks the watermark global and adds a Watermark step

use crate::ast::*;
use crate::names::NameGen;
use crate::pipeline::StepSpec;
use crate::steps::watermark::Watermark;
use crate::steps::{Setting, Settings, Step, StepCtx};
use crate::Error;

pub struct WatermarkCheck {
    content: String,
}

impl WatermarkCheck {
    pub fn new(spec: &StepSpec) -> Result<WatermarkCheck, Error> {
        let d = [Setting::string(
            "Content",
            "This Script is Part of the LeakD Obfuscator by levno-710",
        )];
        let s = Settings::parse(spec, "WatermarkCheck", &d)?;
        Ok(WatermarkCheck {
            content: s.string("Content").to_string(),
        })
    }
}

impl Step for WatermarkCheck {
    fn name(&self) -> &'static str {
        "WatermarkCheck"
    }

    fn apply(&mut self, ast: &mut Ast, ctx: &mut StepCtx) -> Result<Option<Ast>, Error> {
        let span = ast.generated_span("WatermarkCheck");
        let n = ctx.rng.range(10_000_000_000, 100_000_000_000);
        let gen = NameGen::new(ctx.cfg.name_generator);
        let custom = format!("_{}", gen.generate(n as usize));
        let content = self.content.clone();
        ctx.added
            .push(Box::new(Watermark::plain(content.clone(), custom.clone())));

        let watermark = ast.global(&custom);
        let value = ast.string(content.into_bytes());
        let cond = ast.add(Kind::Ne {
            lhs: watermark,
            rhs: value,
        });
        let ret = ast.add(Kind::Return { args: Vec::new() });
        let body = ast.block(vec![ret]);
        let stmt = ast.add(Kind::If {
            cond,
            body,
            elseifs: Vec::new(),
            elsebody: None,
        });
        ast.fill(stmt, Some(span));
        let body = match ast.node(ast.root).kind {
            Kind::Top { body } => body,
            _ => return Ok(None),
        };
        if let Kind::Block { stmts } = &mut ast.node_mut(body).kind {
            stmts.insert(0, stmt);
        }
        Ok(None)
    }
}
