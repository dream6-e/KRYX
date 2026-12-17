// Watermark step

use crate::ast::*;
use crate::pipeline::StepSpec;
use crate::steps::{Setting, Settings, Step, StepCtx};
use crate::Error;

pub struct Watermark {
    pub content: String,
    pub custom_variable: String,
}

impl Watermark {
    pub fn new(spec: &StepSpec) -> Result<Watermark, Error> {
        let d = [
            Setting::string(
                "Content",
                "This Script is Part of the LeakD Obfuscator by levno-710",
            ),
            Setting::string("CustomVariable", "_WATERMARK"),
        ];
        let s = Settings::parse(spec, "Watermark", &d)?;
        Ok(Watermark {
            content: s.string("Content").to_string(),
            custom_variable: s.string("CustomVariable").to_string(),
        })
    }

    pub fn plain(content: String, custom: String) -> Watermark {
        Watermark {
            content,
            custom_variable: custom,
        }
    }
}

impl Step for Watermark {
    fn name(&self) -> &'static str {
        "Watermark"
    }

    fn apply(&mut self, ast: &mut Ast, _ctx: &mut StepCtx) -> Result<Option<Ast>, Error> {
        if self.content.is_empty() {
            return Ok(None);
        }
        let span = ast.generated_span("Watermark");
        let content = ast.string(self.content.clone().into_bytes());
        let pattern = ast.str_expr(".+");
        let arg = ast.sym("_watermark_arg");
        let target = ast.add(Kind::AssignGlobal {
            name: self.custom_variable.clone(),
        });
        let var = ast.var(arg);
        let assign = ast.add(Kind::Assign {
            lhs: vec![target],
            rhs: vec![var],
        });
        let body = ast.block(vec![assign]);
        let args = vec![var];
        let lit = ast.add(Kind::FuncLit { args, body });
        let stmt = ast.add(Kind::PassSelfCallStmt {
            base: content,
            name: "gsub".into(),
            args: vec![pattern, lit],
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
