// AddVararg step

use crate::ast::*;
use crate::pipeline::StepSpec;
use crate::steps::{Settings, Step, StepCtx};
use crate::visit::{walk, VData, Visitor};
use crate::Error;

pub struct AddVararg;

impl AddVararg {
    pub fn new(spec: &StepSpec) -> Result<AddVararg, Error> {
        Settings::parse(spec, "Add Vararg", &[])?;
        Ok(AddVararg)
    }
}

struct V;

impl Visitor for V {
    fn post(&mut self, ast: &mut Ast, id: NodeId, _d: &mut VData) -> Option<Vec<NodeId>> {
        match ast.node(id).kind.clone() {
            Kind::FuncDecl {
                mut args,
                body,
                sym,
                name,
                indices,
            } => {
                let last_is_va = args
                    .last()
                    .map(|a| matches!(ast.node(*a).kind, Kind::Vararg))
                    .unwrap_or(false);
                if !last_is_va {
                    let va = ast.vararg();
                    args.push(va);
                    ast.node_mut(id).kind = Kind::FuncDecl {
                        sym,
                        name,
                        indices,
                        args,
                        body,
                    };
                }
            }
            Kind::LocalFuncDecl {
                sym,
                mut args,
                body,
            } => {
                let last_is_va = args
                    .last()
                    .map(|a| matches!(ast.node(*a).kind, Kind::Vararg))
                    .unwrap_or(false);
                if !last_is_va {
                    let va = ast.vararg();
                    args.push(va);
                    ast.node_mut(id).kind = Kind::LocalFuncDecl { sym, args, body };
                }
            }
            Kind::FuncLit { mut args, body } => {
                let last_is_va = args
                    .last()
                    .map(|a| matches!(ast.node(*a).kind, Kind::Vararg))
                    .unwrap_or(false);
                if !last_is_va {
                    let va = ast.vararg();
                    args.push(va);
                    ast.node_mut(id).kind = Kind::FuncLit { args, body };
                }
            }
            _ => {}
        }
        None
    }
}

impl Step for AddVararg {
    fn name(&self) -> &'static str {
        "Add Vararg"
    }

    fn apply(&mut self, ast: &mut Ast, _ctx: &mut StepCtx) -> Result<Option<Ast>, Error> {
        let span = ast.generated_span("AddVararg");
        walk(ast, &mut V);
        // generated varargs were created without spans; fill the whole tree with
        // the step span where needed, like Source.fill after each step
        let root = ast.root;
        ast.fill(root, Some(span));
        Ok(None)
    }
}
