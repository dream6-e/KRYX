// Pack step
//
// Marks the chunk for the terminal packing stage: the *whole* text the pipeline
// produced (after renaming and unparsing) is LZMA1 compressed, written as
// Ascii85 and wrapped into a small loader, so nothing the earlier steps
// generated survives verbatim in the artifact.
//
// The step itself touches no AST node -- the work happens after the unparser has
// run, in `pipeline::run`, so the payload is the final source text and not some
// intermediate tree.

use crate::ast::Ast;
use crate::pipeline::StepSpec;
use crate::steps::{Settings, Step, StepCtx};
use crate::Error;

pub struct Pack;

impl Pack {
    pub fn new(spec: &StepSpec) -> Result<Pack, Error> {
        // no settings yet; parsing still rejects typos in the config
        Settings::parse(spec, "Pack", &[])?;
        Ok(Pack)
    }
}

impl Step for Pack {
    fn name(&self) -> &'static str {
        "Pack"
    }

    fn apply(&mut self, _ast: &mut Ast, _ctx: &mut StepCtx) -> Result<Option<Ast>, Error> {
        Ok(None)
    }
}
