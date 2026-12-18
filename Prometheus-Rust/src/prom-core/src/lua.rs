// lua value semantics used for parser constant folding.

use crate::num;

#[derive(Clone, Debug, PartialEq)]
pub enum Val {
    Nil,
    Bool(bool),
    Num(f64),
    Str(Vec<u8>),
}

impl Val {
    pub fn truthy(&self) -> bool {
        !matches!(self, Val::Nil | Val::Bool(false))
    }

    pub fn tonum(&self) -> Option<f64> {
        match self {
            Val::Num(n) => Some(*n),
            Val::Str(s) => num::tonumber(s),
            _ => None,
        }
    }

    pub fn tostr(&self) -> Option<Vec<u8>> {
        match self {
            Val::Nil => Some(b"nil".to_vec()),
            Val::Bool(true) => Some(b"true".to_vec()),
            Val::Bool(false) => Some(b"false".to_vec()),
            Val::Num(n) => Some(num::tostring_num(*n).into_bytes()),
            Val::Str(s) => Some(s.clone()),
        }
    }
}

pub fn eq(a: &Val, b: &Val) -> bool {
    match (a, b) {
        (Val::Nil, Val::Nil) => true,
        (Val::Bool(x), Val::Bool(y)) => x == y,
        (Val::Num(x), Val::Num(y)) => x == y,
        (Val::Str(x), Val::Str(y)) => x == y,
        _ => false,
    }
}

#[derive(Clone, Copy)]
pub enum Arith {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Pow,
}

pub fn arith(op: Arith, a: &Val, b: &Val) -> Option<Val> {
    let x = a.tonum()?;
    let y = b.tonum()?;
    let v = match op {
        Arith::Add => x + y,
        Arith::Sub => x - y,
        Arith::Mul => x * y,
        Arith::Div => x / y,
        // lua uses floor modulo, not famod
        Arith::Mod => x - (x / y).floor() * y,
        Arith::Pow => x.powf(y),
    };
    Some(Val::Num(v))
}

pub fn concat(a: &Val, b: &Val) -> Option<Val> {
    fn piece(v: &Val) -> Option<Vec<u8>> {
        match v {
            Val::Str(s) => Some(s.clone()),
            Val::Num(n) => Some(num::tostring_num(*n).into_bytes()),
            _ => None,
        }
    }
    let mut out = piece(a)?;
    out.extend(piece(b)?);
    Some(Val::Str(out))
}

pub fn compare_lt(a: &Val, b: &Val) -> Option<bool> {
    match (a, b) {
        (Val::Num(x), Val::Num(y)) => Some(x < y),
        (Val::Str(x), Val::Str(y)) => Some(x < y),
        _ => None,
    }
}

pub fn compare_le(a: &Val, b: &Val) -> Option<bool> {
    match (a, b) {
        (Val::Num(x), Val::Num(y)) => Some(x <= y),
        (Val::Str(x), Val::Str(y)) => Some(x <= y),
        _ => None,
    }
}

pub fn negate(a: &Val) -> Option<Val> {
    Some(Val::Num(-a.tonum()?))
}

pub fn len(a: &Val) -> Option<Val> {
    match a {
        Val::Str(s) => Some(Val::Num(s.len() as f64)),
        _ => None,
    }
}
