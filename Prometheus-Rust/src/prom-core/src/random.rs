// random literal helpers, ported from randomliterals.lua / randomstrings.lua

use crate::ast::{Ast, NodeId};
use crate::names::NameGen;
use crate::rng::Rng;

pub const CHARSET: &[u8] = b"qwertyuiopasdfghjklzxcvbnmQWERTYUIOPASDFGHJKLZXCVBNM1234567890";

pub fn random_string(rng: &mut Rng, len: Option<usize>) -> Vec<u8> {
    let n = len.unwrap_or_else(|| rng.range(2, 15) as usize);
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        out.push(CHARSET[rng.below(CHARSET.len())]);
    }
    out
}

pub fn random_string_node(ast: &mut Ast, rng: &mut Rng, len: Option<usize>) -> NodeId {
    let s = random_string(rng, len);
    ast.string(s)
}

pub fn random_literal_string(ast: &mut Ast, rng: &mut Rng, gen: &NameGen) -> NodeId {
    let n = rng.range(1, 4096) as usize;
    ast.string(gen.generate(n).into_bytes())
}

pub fn random_literal_number(ast: &mut Ast, rng: &mut Rng) -> NodeId {
    let n = rng.range(-8388608, 8388607);
    ast.num(n as f64)
}

pub fn random_literal_any(ast: &mut Ast, rng: &mut Rng, gen: &NameGen) -> NodeId {
    match rng.range(1, 3) {
        1 => random_literal_string(ast, rng, gen),
        2 => random_literal_number(ast, rng),
        _ => random_string_node(ast, rng, None),
    }
}
