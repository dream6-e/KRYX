pub mod ast;
pub mod bind;
pub mod cff;
pub mod highlight;
pub mod json;
pub mod lex;
pub mod lua;
pub mod luaconf;
pub mod names;
pub mod num;
pub mod pack;
pub mod parse;
pub mod paths;
pub mod pipeline;
pub mod presets;
pub mod random;
pub mod rng;
pub mod sourcemap;
pub mod steps;
pub mod trace;
pub mod unparse;
pub mod visit;
pub mod vm;

use std::fmt;

#[derive(Debug, Clone)]
pub enum Error {
    Lex(String),
    Parse(String),
    General(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Lex(s) | Error::Parse(s) | Error::General(s) => write!(f, "{}", s),
        }
    }
}

impl std::error::Error for Error {}

pub type Res<T> = Result<T, Error>;

// library surface: Config/Pipeline/SourceMap/trace/presets, plus a one-call obfuscate
pub use lex::LuaVersion;
pub use pipeline::{Config, Pipeline, StepSpec};
pub use sourcemap::SourceMap;

pub mod traceback {
    pub use crate::trace::format;
}

pub fn obfuscate(code: &[u8], cfg: Config, filename: &str) -> Res<(Vec<u8>, Option<SourceMap>)> {
    let mut p = Pipeline::new(cfg)?;
    p.apply(code, filename)
}

pub fn err<T>(msg: impl Into<String>) -> Res<T> {
    Err(Error::General(msg.into()))
}

// helper used by the cli and tests: parse a full chunk and analyze it
pub fn parse_str(src: &[u8], version: lex::LuaVersion) -> Res<(ast::Ast, ast::NodeId)> {
    parse_str_with(src, version, false)
}

pub fn parse_str_with(
    src: &[u8],
    version: lex::LuaVersion,
    allow_declarations: bool,
) -> Res<(ast::Ast, ast::NodeId)> {
    let mut a = ast::Ast::new();
    let sid = a.source("Anonymous Script", Some(src.to_vec()), false);
    let root =
        parse::Parser::parse_top_with(&mut a, src, sid, version, false, allow_declarations, false)?;
    Ok((a, root))
}
