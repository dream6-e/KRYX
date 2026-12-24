// Cff step: flatten control flow through a randomized block dispatcher

use std::collections::HashSet;

use crate::ast::Ast;
use crate::cff::{self, Opts};
use crate::pipeline::StepSpec;
use crate::steps::{Setting, Settings, Step, StepCtx};
use crate::Error;

pub struct Cff {
    exclude_vm: bool,
}

impl Cff {
    pub fn new(spec: &StepSpec) -> Result<Cff, Error> {
        let d = [Setting::boolean("ExcludeVm", false)];
        let s = Settings::parse(spec, "Cff", &d)?;
        Ok(Cff {
            exclude_vm: s.boolean("ExcludeVm"),
        })
    }
}

impl Step for Cff {
    fn name(&self) -> &'static str {
        "Cff"
    }

    fn apply(&mut self, ast: &mut Ast, ctx: &mut StepCtx) -> Result<Option<Ast>, Error> {
        if ast.line_mode || ast.vm_runtime.is_some() {
            crate::steps::flatten_dispatch(ast, ctx.rng);
            return Ok(None);
        }
        if crate::steps::has_class(ast) {
            crate::steps::flatten_dispatch(ast, ctx.rng);
            return Ok(None);
        }
        if ast.vm_runtime.is_none() {
            let proto = crate::vm::compile(ast)?;
            crate::vm::emit_ast(ast, proto, &mut *ctx.rng, ctx.cfg.lua_version)?;
            return Ok(None);
        }
        let source_map = ctx.cfg.source_map;
        if self.exclude_vm {
            if let Some(rt) = ast.vm_runtime {
                let mut native = HashSet::new();
                native.insert(rt);
                let data = ast.vm_data;
                if let Some(d) = data {
                    native.insert(d);
                }
                let opts = Opts { source_map, native };
                let root = ast.root;
                let (new_root, results) = cff::compile_with_results(ast, root, &opts, ctx.rng)?;
                ast.root = new_root;
                if let Some(x) = results.get(&rt).copied() {
                    ast.vm_runtime = Some(x);
                }
                if let Some(d) = data {
                    if let Some(x) = results.get(&d).copied() {
                        ast.vm_data = Some(x);
                    }
                }
                cff::share_strings(ast, ctx.rng)?;
                return Ok(None);
            }
        }
        if ast.vm_runtime.is_some() && crate::vm::flatten(ast, ctx.rng)? {
            cff::share_strings(ast, ctx.rng)?;
            return Ok(None);
        }
        let opts = Opts {
            source_map,
            native: HashSet::new(),
        };
        let root = ast.root;
        let new_root = cff::compile(ast, root, &opts, ctx.rng)?;
        ast.root = new_root;
        cff::share_strings(ast, ctx.rng)?;
        Ok(None)
    }
}

/// AST-level control-flow flattening only: the transform the Cff step
/// applies in the preset route (per-function block dispatch via
/// `flatten_dispatch`), without VM compilation and without any other
/// step. Used by the prom-uvm runtime route.
pub struct FlattenDispatch;

impl FlattenDispatch {
    pub fn new(spec: &StepSpec) -> Result<FlattenDispatch, Error> {
        Settings::parse(spec, "FlattenDispatch", &[])?;
        Ok(FlattenDispatch)
    }
}

impl Step for FlattenDispatch {
    fn name(&self) -> &'static str {
        "FlattenDispatch"
    }

    fn apply(&mut self, ast: &mut Ast, ctx: &mut StepCtx) -> Result<Option<Ast>, Error> {
        crate::steps::flatten_dispatch(ast, ctx.rng);
        Ok(None)
    }
}
