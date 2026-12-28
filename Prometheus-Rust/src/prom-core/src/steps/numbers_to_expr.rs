// Numbers To Expressions step

use crate::ast::*;
use crate::lex::LuaVersion;
use crate::num;
use crate::pipeline::StepSpec;
use crate::rng::Rng;
use crate::steps::{Setting, Settings, Step, StepCtx};
use crate::visit::{walk, VData, Visitor};
use crate::Error;

pub struct NumbersToExpressions {
    threshold: f64,
    internal_threshold: f64,
    mutation: bool,
    formats: Vec<String>,
    /// `compact`: rewrite a constant into the shortest literal that still hides
    /// its value (`0x1F3A`, `314e-2`). `expression`: the old behaviour, split the
    /// constant into an arithmetic expression (`(a-b)+c`, `lhs%rhs`).
    compact: bool,
    /// compact mode: leave numbers with fewer decimal digits alone
    min_digits: usize,
    /// compact mode: chance that an integer is written as hex instead of decimal
    hex_chance: f64,
}

impl NumbersToExpressions {
    pub fn new(spec: &StepSpec) -> Result<NumbersToExpressions, Error> {
        let d = [
            Setting::num("Threshold", 1.0).min(0.0).max(1.0),
            Setting::num("InternalThreshold", 0.2).min(0.0).max(0.8),
            Setting::enumeration("Mode", "compact", &["compact", "expression"]),
            Setting::num("MinDigits", 0.0).min(0.0).max(20.0),
            Setting::num("HexChance", 0.5).min(0.0).max(1.0),
            Setting::boolean("NumberRepresentationMutation", false)
                .alias("NumberRepresentationMutaton"),
            Setting::strings(
                "AllowedNumberRepresentations",
                &["hex", "scientific", "normal"],
            ),
        ];
        let s = Settings::parse(spec, "Numbers To Expressions", &d)?;
        Ok(NumbersToExpressions {
            threshold: s.num("Threshold"),
            internal_threshold: s.num("InternalThreshold"),
            mutation: s.boolean("NumberRepresentationMutation"),
            formats: s.str_list("AllowedNumberRepresentations"),
            compact: s.string("Mode") != "expression",
            min_digits: s.num("MinDigits") as usize,
            hex_chance: s.num("HexChance"),
        })
    }
}

// lua's % on numbers, used by the modulo round-trip guard
fn lua_mod(a: f64, b: f64) -> f64 {
    if b == 0.0 {
        return f64::NAN;
    }
    a - (a / b).floor() * b
}

// value after lua's tostring -> tonumber round trip
fn round_trip(v: f64) -> f64 {
    num::tonumber(num::tostring_num(v).as_bytes()).unwrap_or(f64::NAN)
}

struct Gen<'a> {
    rng: &'a mut Rng,
    formats: &'a [String],
    mutation: bool,
    internal: f64,
    min_digits: usize,
    hex_chance: f64,
    allow_hex_underscores: bool,
}

const TWO_POW_53: f64 = 9007199254740992.0;
const HEX_UNDERSCORE_CHANCE: f64 = 0.4;

/// Add one or two separators between hex digits on a subset of literals.
/// Lua 5.1 does not accept numeric separators, so callers only enable this for Luau.
fn maybe_add_hex_underscores(rng: &mut Rng, digits: &mut Vec<u8>, enabled: bool) {
    if !enabled || digits.len() < 2 || rng.f() >= HEX_UNDERSCORE_CHANCE {
        return;
    }

    let mut positions: Vec<usize> = (1..digits.len()).collect();
    rng.shuffle(&mut positions);
    let count = 1 + rng.below(positions.len().min(2));
    positions.truncate(count);
    positions.sort_unstable_by(|a, b| b.cmp(a));
    for position in positions {
        digits.insert(position, b'_');
    }
}

/// `0x1A3f` with the case of every hex letter picked at random.
/// Negative values come out as `-0x…` (unary minus on a hex literal, which both
/// Lua 5.1 and Luau accept). Returns `None` when the text does not read back as
/// the very same double.
fn hex_text(rng: &mut Rng, val: f64, allow_underscores: bool) -> Option<Vec<u8>> {
    if val != val.floor() || val.abs() > TWO_POW_53 {
        return None;
    }
    let mut prefix = Vec::new();
    if val < 0.0 {
        prefix.push(b'-');
    }
    prefix.push(b'0');
    prefix.push(if rng.below(2) == 0 { b'x' } else { b'X' });

    let mut digits = format!("{:X}", val.abs() as u64).into_bytes();
    for c in &mut digits {
        if c.is_ascii_alphabetic() && rng.below(2) == 0 {
            *c = c.to_ascii_lowercase();
        }
    }
    let digit_start = prefix.len();
    prefix.extend_from_slice(&digits);
    if num::tonumber(&prefix) != Some(val) {
        return None;
    }

    maybe_add_hex_underscores(rng, &mut digits, allow_underscores);
    prefix.truncate(digit_start);
    prefix.extend_from_slice(&digits);
    Some(prefix)
}

/// `314e-2` for `3.14`: shift the decimal point by a random exponent and keep
/// every candidate that reads back exactly (`tonumber` round trip).
fn sci_text(rng: &mut Rng, val: f64, mutation: bool) -> Option<Vec<u8>> {
    let mut cands: Vec<String> = Vec::new();
    for e in -6i32..=6 {
        if e == 0 {
            continue;
        }
        let m = val / 10f64.powi(e);
        if !m.is_finite() {
            continue;
        }
        let mantissa = if m == m.floor() && m.abs() < TWO_POW_53 {
            format!("{}", m as i64)
        } else {
            num::format_g(m, 17)
        };
        let text = format!("{}e{}", mantissa, e);
        if num::tonumber(text.as_bytes()) == Some(val) {
            cands.push(text);
        }
    }
    if cands.is_empty() {
        return None;
    }
    let pick = if mutation {
        rng.below(cands.len())
    } else {
        let mut best = 0;
        for (i, c) in cands.iter().enumerate() {
            if c.len() < cands[best].len() {
                best = i;
            }
        }
        best
    };
    Some(cands[pick].clone().into_bytes())
}

impl<'a> Gen<'a> {
    /// compact mode: pick the shortest literal that no longer spells out the
    /// value -- hex for integers, decimal-point shifted scientific otherwise.
    fn compact(&mut self, ast: &mut Ast, val: f64) -> NodeId {
        if val.is_nan() || val.is_infinite() || val == 0.0 {
            return ast.num(val);
        }
        let digits = num::tostring_num(val)
            .bytes()
            .filter(|c| c.is_ascii_digit())
            .count();
        if digits < self.min_digits {
            return ast.num(val);
        }
        let hexable = val == val.floor() && val.abs() <= TWO_POW_53;
        let hex_allowed = hexable && self.formats.iter().any(|f| f == "hex");
        let sci_allowed = self.formats.iter().any(|f| f == "scientific");

        // Only part of the integers become hex, the rest stay decimal: `0x2A`
        // next to `42` reads less like a machine translation than a file where
        // every single number is hex.
        if hex_allowed && self.rng.f() < self.hex_chance {
            if let Some(t) = hex_text(self.rng, val, self.allow_hex_underscores) {
                return ast.num_raw(t);
            }
        }
        if sci_allowed {
            if let Some(t) = sci_text(self.rng, val, self.mutation) {
                let plain = num::tostring_num(val);
                // integers keep their decimal spelling unless the shifted form
                // is actually shorter (`1000` -> `1e3`); fractions have no
                // decimal form that hides the value, so they always shift.
                if !hexable || t.len() < plain.len() {
                    return ast.num_raw(t);
                }
            }
        }
        ast.num(val)
    }

    fn create(&mut self, ast: &mut Ast, val: f64, depth: usize) -> NodeId {
        if val.is_nan() || val.is_infinite() || val == 0.0 {
            return ast.num(val);
        }
        let mut rand = false;
        if depth > 0 {
            rand = self.rng.f() >= self.internal;
        }
        if rand || depth > 15 {
            if self.formats.is_empty() {
                return ast.num(val);
            }
            let fi = self.rng.below(self.formats.len());
            let format = self.formats[fi].clone();
            if !self.mutation {
                return ast.num(val);
            }
            match format.as_str() {
                "hex" => {
                    if val.fract() != 0.0 || val < 0.0 || val > u32::MAX as f64 {
                        return ast.num(val);
                    }
                    let _ = self.rng.f(); // preserve the old draw for the leading `0`
                    let x = if self.rng.f() > 0.5 { b'X' } else { b'x' };
                    let mut digits = format!("{:X}", val as u64).into_bytes();
                    for c in &mut digits {
                        if self.rng.f() > 0.5 {
                            *c = c.to_ascii_uppercase();
                        } else {
                            *c = c.to_ascii_lowercase();
                        }
                    }
                    maybe_add_hex_underscores(self.rng, &mut digits, self.allow_hex_underscores);
                    let mut out = vec![b'0', x];
                    out.extend_from_slice(&digits);
                    return ast.num_raw(out);
                }
                "binary" => {
                    if val.fract() != 0.0 || val < 0.0 {
                        return ast.num(val);
                    }
                    let mut bits = Vec::new();
                    let mut n = val;
                    if n == 0.0 {
                        bits.push(b'0');
                    } else {
                        while n > 0.0 {
                            bits.insert(0, b'0' + (n % 2.0) as u8);
                            n = (n / 2.0).floor();
                        }
                    }
                    let mut out = b"0b".to_vec();
                    out.extend_from_slice(&bits);
                    return ast.num_raw(out);
                }
                "scientific" => {
                    if val == 0.0 {
                        return ast.num(val);
                    }
                    let exp = val.abs().log10().floor();
                    let mantissa = val / 10f64.powf(exp);
                    // shortest precision that still parses back to val
                    let mut text = None;
                    for prec in 1..=15 {
                        let cand = format!("{}e{}", num::format_g(mantissa, prec), exp as i64);
                        if num::tonumber(cand.as_bytes()) == Some(val) {
                            text = Some(cand);
                            break;
                        }
                    }
                    let Some(text) = text else {
                        return ast.num(val);
                    };
                    return ast.num_raw(text.into_bytes());
                }
                "normal" => return ast.num(val),
                _ => {}
            }
        }

        let mut order = [0usize, 1, 2];
        self.rng.shuffle(&mut order);
        for g in order {
            let node = match g {
                0 => self.gen_add(ast, val, depth),
                1 => self.gen_sub(ast, val, depth),
                _ => self.gen_mod(ast, val, depth),
            };
            if let Some(n) = node {
                return n;
            }
        }
        ast.num(val)
    }

    fn gen_add(&mut self, ast: &mut Ast, val: f64, depth: usize) -> Option<NodeId> {
        let val2 = self.rng.range(-999, 999) as f64;
        let diff = val - val2;
        if round_trip(diff) + round_trip(val2) != val {
            return None;
        }
        let a = self.create(ast, val2, depth + 1);
        let b = self.create(ast, diff, depth + 1);
        Some(ast.add(Kind::Add { lhs: a, rhs: b }))
    }

    fn gen_sub(&mut self, ast: &mut Ast, val: f64, depth: usize) -> Option<NodeId> {
        let val2 = self.rng.range(-999, 999) as f64;
        let diff = val + val2;
        if round_trip(diff) - round_trip(val2) != val {
            return None;
        }
        let a = self.create(ast, diff, depth + 1);
        let b = self.create(ast, val2, depth + 1);
        Some(ast.add(Kind::Sub { lhs: a, rhs: b }))
    }

    fn gen_mod(&mut self, ast: &mut Ast, val: f64, depth: usize) -> Option<NodeId> {
        let rhs = val + self.rng.range(1, 999) as f64;
        let mult = self.rng.range(1, 16) as f64;
        let lhs = val + mult * rhs;
        if lua_mod(round_trip(lhs), round_trip(rhs)) != val {
            return None;
        }
        let a = self.create(ast, lhs, depth + 1);
        let b = self.create(ast, rhs, depth + 1);
        Some(ast.add(Kind::Mod { lhs: a, rhs: b }))
    }
}

struct V<'a> {
    gen: Gen<'a>,
    threshold: f64,
    compact: bool,
    skip: std::collections::HashSet<NodeId>,
}

impl Visitor for V<'_> {
    fn pre(&mut self, _ast: &mut Ast, id: NodeId, _d: &mut VData) -> crate::visit::Act {
        if self.skip.contains(&id) {
            return crate::visit::Act::Skip;
        }
        crate::visit::Act::Continue
    }

    fn post(&mut self, ast: &mut Ast, id: NodeId, _d: &mut VData) -> Option<Vec<NodeId>> {
        if let Kind::Number { value: Num::F(v) } = ast.node(id).kind.clone() {
            if self.gen.rng.f() <= self.threshold {
                let new = if self.compact {
                    self.gen.compact(ast, v)
                } else {
                    self.gen.create(ast, v, 0)
                };
                ast.inherit(new, id);
                let kind = ast.node(new).kind.clone();
                ast.node_mut(id).kind = kind;
            }
        }
        None
    }
}

impl Step for NumbersToExpressions {
    fn name(&self) -> &'static str {
        "NumbersToExpressions"
    }

    fn apply(&mut self, ast: &mut Ast, ctx: &mut StepCtx) -> Result<Option<Ast>, Error> {
        if self.formats.iter().any(|f| f == "binary") {
            ast.warnings.push(
                "Warning: Binary representation is only supported in Lua 5.2 and above!".into(),
            );
        }
        let mut skip = std::collections::HashSet::new();
        if let Some(rt) = ast.vm_runtime {
            skip.extend(ast.collect(rt));
        }
        let mut v = V {
            gen: Gen {
                rng: ctx.rng,
                formats: &self.formats,
                mutation: self.mutation,
                internal: self.internal_threshold,
                min_digits: self.min_digits,
                hex_chance: self.hex_chance,
                allow_hex_underscores: ctx.cfg.lua_version == LuaVersion::LuaU,
            },
            threshold: self.threshold,
            compact: self.compact,
            skip,
        };
        walk(ast, &mut v);
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw_of(node: NodeId, ast: &Ast) -> Vec<u8> {
        match &ast.node(node).kind {
            Kind::Number { value: Num::Raw(r) } => r.clone(),
            other => panic!("not a raw number: {:?}", other),
        }
    }

    #[test]
    fn representations_round_trip() {
        let cases: [(f64, &str, &str); 3] = [
            (255.0, "hex", "0x"),
            (5.0, "binary", "0b"),
            (1500.0, "scientific", "1.5e3"),
        ];
        for (val, format, prefix) in cases {
            let mut ast = Ast::new();
            let mut rng = Rng::new(7);
            let formats = vec![format.to_string()];
            let mut g = Gen {
                rng: &mut rng,
                formats: &formats,
                mutation: true,
                internal: 0.2,
                min_digits: 0,
                hex_chance: 1.0,
                allow_hex_underscores: false,
            };
            let node = g.create(&mut ast, val, 16);
            let raw = raw_of(node, &ast);
            let text = String::from_utf8(raw).unwrap();
            let lower = text.to_ascii_lowercase();
            assert!(lower.starts_with(prefix), "{}", text);
            if format == "binary" {
                let parsed = i64::from_str_radix(&lower[2..], 2).unwrap() as f64;
                assert_eq!(parsed, val, "{}", text);
            } else {
                assert_eq!(num::tonumber(text.as_bytes()), Some(val), "{}", text);
            }
        }
    }

    #[test]
    fn hex_literals_get_random_separators_for_luau_only() {
        let value = 0xABCDEF as f64;
        let mut rng = Rng::new(12345);
        let mut separated = 0usize;
        let mut layouts = std::collections::HashSet::new();
        const SAMPLES: usize = 10_000;

        for _ in 0..SAMPLES {
            let text = hex_text(&mut rng, value, true).unwrap();
            let text = String::from_utf8(text).unwrap();
            let digits = &text[2..];
            let positions: Vec<usize> = digits
                .match_indices('_')
                .map(|(position, _)| position)
                .collect();
            assert!(positions.len() <= 2, "{}", text);
            if !positions.is_empty() {
                separated += 1;
                assert!((1..=2).contains(&positions.len()), "{}", text);
                for &position in &positions {
                    assert!(position > 0 && position + 1 < digits.len());
                    assert!(digits.as_bytes()[position - 1].is_ascii_hexdigit());
                    assert!(digits.as_bytes()[position + 1].is_ascii_hexdigit());
                }
                layouts.insert(positions);
            }
            let plain = text.replace('_', "");
            assert_eq!(num::tonumber(plain.as_bytes()), Some(value));
        }

        let rate = separated as f64 / SAMPLES as f64;
        assert!((0.37..=0.43).contains(&rate), "separator rate: {rate}");
        assert!(layouts.len() >= 4, "separator positions were not varied");

        for _ in 0..32 {
            let text = hex_text(&mut rng, value, false).unwrap();
            assert!(!text.contains(&b'_'));
        }
    }

    #[test]
    fn expression_mode_hex_mutation_can_add_separators() {
        let value = 0xABCDEF as f64;
        let mut rng = Rng::new(54321);
        let formats = vec!["hex".to_string()];
        let mut gen = Gen {
            rng: &mut rng,
            formats: &formats,
            mutation: true,
            internal: 0.2,
            min_digits: 0,
            hex_chance: 1.0,
            allow_hex_underscores: true,
        };
        let mut ast = Ast::new();
        let mut separated = 0usize;
        const SAMPLES: usize = 1_000;

        for _ in 0..SAMPLES {
            let node = gen.create(&mut ast, value, 16);
            let text = String::from_utf8(raw_of(node, &ast)).unwrap();
            let separator_count = text.bytes().filter(|&byte| byte == b'_').count();
            assert!(separator_count <= 2, "{}", text);
            if separator_count > 0 {
                separated += 1;
            }
            assert_eq!(num::tonumber(text.replace('_', "").as_bytes()), Some(value));
        }

        let rate = separated as f64 / SAMPLES as f64;
        assert!((0.35..=0.45).contains(&rate), "separator rate: {rate}");
    }

    #[test]
    fn modulo_guard_matches_lua() {
        assert_eq!(lua_mod(-1.0, 3.0), 2.0);
        assert_eq!(lua_mod(7.0, 3.0), 1.0);
        assert!(lua_mod(1.0, 0.0).is_nan());
    }
}
