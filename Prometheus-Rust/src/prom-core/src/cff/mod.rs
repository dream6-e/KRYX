// control flow flattening compiler. see cff/*.rs

pub mod block;
pub mod compile_core;
pub mod compile_top;
pub mod compiler;
pub mod constants;
pub mod emit;
pub mod expressions;
pub mod native;
pub mod register;
pub mod statements;
pub mod strings;
pub mod upvalue;

use std::collections::{HashMap, HashSet};

use crate::ast::{Ast, NodeId};
use crate::rng::Rng;
use crate::Error;

#[derive(Default, Clone)]
pub struct Opts {
    pub source_map: bool,
    // nodes compiled as native lua instead of through the dispatcher
    pub native: HashSet<NodeId>,
}

// compiles the given TopNode subtree into a new TopNode in the same arena
pub fn compile(ast: &mut Ast, root: NodeId, opts: &Opts, rng: &mut Rng) -> Result<NodeId, Error> {
    compiler::run(ast, root, opts, rng).map(|(r, _)| r)
}

// like compile, also returning the final ids of the native nodes
pub fn compile_with_results(
    ast: &mut Ast,
    root: NodeId,
    opts: &Opts,
    rng: &mut Rng,
) -> Result<(NodeId, HashMap<NodeId, NodeId>), Error> {
    compiler::run(ast, root, opts, rng)
}

pub fn share_strings(ast: &mut Ast, rng: &mut Rng) -> Result<(), Error> {
    strings::run(ast, rng)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::Kind;
    use crate::lex::LuaVersion;
    use crate::parse::Parser;
    use crate::unparse::Unparser;

    fn build(src: &str) -> (Ast, NodeId) {
        let mut ast = Ast::new();
        let sid = ast.source("test", Some(src.as_bytes().to_vec()), false);
        let root =
            Parser::parse_top(&mut ast, src.as_bytes(), sid, LuaVersion::Lua51, false).unwrap();
        (ast, root)
    }

    fn has_kind(ast: &Ast, root: NodeId, f: impl Fn(&Kind) -> bool) -> bool {
        ast.collect(root).into_iter().any(|n| f(ast.kind(n)))
    }

    #[test]
    fn compiles_tiny_chunk() {
        let (mut ast, root) = build("local a = 1\nlocal b = a + 2\nreturn b\n");
        let mut rng = Rng::new(11);
        let top = compile(&mut ast, root, &Opts::default(), &mut rng).unwrap();
        ast.root = top;
        assert!(matches!(ast.kind(top), Kind::Top { .. }));
        assert!(has_kind(&ast, top, |k| matches!(k, Kind::While { .. })));
        let mut up = Unparser::new(LuaVersion::Lua51, false, false, true);
        assert!(up.unparse(&mut ast, &mut rng).is_ok());
    }

    #[test]
    fn cff_dispatch_state_stays_underscore_after_renaming() {
        let src = "local value = 1\nvalue = value + 2\nvalue = value + 3\nreturn value\n";
        let (mut ast, root) = build(src);
        let mut rng = Rng::new(23);
        let top = compile(&mut ast, root, &Opts::default(), &mut rng).unwrap();
        ast.root = top;
        crate::bind::analyze(&mut ast).unwrap();

        let mut gen = crate::names::NameGen::new(crate::names::GenKind::Letters);
        gen.prepare(&mut rng);
        crate::names::rename(
            &mut ast,
            &gen,
            "",
            crate::lex::conventions(LuaVersion::Lua51).keywords,
        )
        .unwrap();

        let mut up = Unparser::new(LuaVersion::Lua51, false, false, true);
        let (output, _) = up.unparse(&mut ast, &mut rng).unwrap();
        assert!(output.contains("while _ do"), "{output}");
    }

    #[test]
    fn compiles_upvalues_and_calls() {
        let src = "local x = 1\nlocal function f(y) return x + y end\nreturn f(2)\n";
        let (mut ast, root) = build(src);
        let mut rng = Rng::new(5);
        let top = compile(&mut ast, root, &Opts::default(), &mut rng).unwrap();
        ast.root = top;
        assert!(has_kind(&ast, top, |k| matches!(k, Kind::FuncLit { .. })));
        assert!(has_kind(&ast, top, |k| matches!(k, Kind::While { .. })));
        let mut up = Unparser::new(LuaVersion::Lua51, false, false, true);
        assert!(up.unparse(&mut ast, &mut rng).is_ok());
    }

    #[test]
    fn pools_repeated_strings() {
        let (mut ast, root) = build("local a = \"hello\"\nlocal b = \"hello\"\nreturn a, b\n");
        let mut rng = Rng::new(3);
        let top = compile(&mut ast, root, &Opts::default(), &mut rng).unwrap();
        ast.root = top;
        share_strings(&mut ast, &mut rng).unwrap();
        let body = match ast.kind(ast.root) {
            Kind::Top { body } => *body,
            _ => panic!("top"),
        };
        let first = match ast.kind(body) {
            Kind::Block { stmts } => stmts[0],
            _ => panic!("block"),
        };
        assert!(matches!(ast.kind(first), Kind::LocalDecl { .. }));
        let mut up = Unparser::new(LuaVersion::Lua51, false, false, true);
        assert!(up.unparse(&mut ast, &mut rng).is_ok());
    }

    #[test]
    fn keeps_native_functions() {
        let src = "local x = 2\nlocal f = function(a) return x + a end\nreturn f(3)\n";
        let (mut ast, root) = build(src);
        let native = ast
            .collect(root)
            .into_iter()
            .find(|n| matches!(ast.kind(*n), Kind::FuncLit { .. }))
            .unwrap();
        let opts = Opts {
            source_map: false,
            native: [native].into_iter().collect(),
        };
        let mut rng = Rng::new(9);
        let (top, results) = compile_with_results(&mut ast, root, &opts, &mut rng).unwrap();
        ast.root = top;
        assert_eq!(results.get(&native).copied(), Some(native));
        assert!(matches!(ast.kind(native), Kind::FuncLit { .. }));
        assert!(matches!(ast.kind(top), Kind::Top { .. }));
        let mut up = Unparser::new(LuaVersion::Lua51, false, false, true);
        up.unparse(&mut ast, &mut rng).unwrap();
    }
}
