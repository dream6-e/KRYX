// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
use super::Generator::GenRng;
use crate::VM::Opcodes::OpcodeConfig;
use rand::rngs::StdRng;
use rand::Rng;
use std::collections::{HashMap, HashSet};

pub fn write_pad(w: &mut Vec<u8>, rng: &mut StdRng, max: u32) {
    let n = rng.random_range(0..=max);
    w.push(n as u8);
    for _ in 0..n { w.push(rng.random()); }
}

pub fn inst_layout(rng: &mut StdRng) -> (u8, Vec<u8>, [u8; 4]) {
    let stride = rng.random_range(13..=16) as u8;
    let mut order = vec![0u8, 1, 2, 3, 4];
    for i in (1..order.len()).rev() { order.swap(i, rng.random_range(0..=i)); }
    let mut offsets = [0u8; 4];
    let mut pos = 0u8;
    for &field in &order {
        match field {
            0 => { offsets[0] = pos; pos += 4; }
            1 => { offsets[1] = pos; pos += 1; }
            2 => { offsets[2] = pos; pos += 4; }
            3 => { offsets[3] = pos; pos += 4; }
            _ => { pos += stride - 13; }
        }
    }
    (stride, order, offsets)
}

pub fn write_inst(w: &mut Vec<u8>, rng: &mut StdRng, vals: [u32; 4], stride: u8, order: &[u8]) {
    for &field in order {
        match field {
            0 => w.extend_from_slice(&vals[0].to_le_bytes()),
            1 => w.push(vals[1] as u8),
            2 => w.extend_from_slice(&vals[2].to_le_bytes()),
            3 => w.extend_from_slice(&vals[3].to_le_bytes()),
            _ => for _ in 0..(stride - 13) { w.push(rng.random()); },
        }
    }
}

struct Rule {
    op1: u8,
    op2: u8,
    code: u32,
    variant: usize,
}

pub struct FusionPlan {
    rules: Vec<Rule>,
    by_pair: HashMap<(u8, u8), u32>,
}

impl FusionPlan {
    pub fn disabled() -> Self { Self { rules: Vec::new(), by_pair: HashMap::new() } }
    pub fn random(rng: &mut GenRng) -> Self {
        let candidates: Vec<(u8, u8)> = vec![
            (1, 0), (1, 1), (0, 12), (1, 12), (12, 0),
            (0, 13), (1, 13), (0, 14), (1, 14), (14, 0), (0, 18), (1, 18),
            (0, 19), (1, 19), (0, 20), (1, 20), (18, 0), (19, 0), (12, 1), (13, 1),
        ];
        let mut order: Vec<usize> = (0..candidates.len()).collect();
        rng.shuffle(&mut order);
        let mut used = HashSet::new();
        let mut rules = Vec::new();
        let mut by_pair = HashMap::new();
        for idx in order.into_iter().take(16) {
            let (op1, op2) = candidates[idx];
            let code = loop { let v = rng.range(100_100, 199_000) as u32; if used.insert(v) { break v; } };
            let variant = rng.range(0, 3);
            rules.push(Rule { op1, op2, code, variant });
            by_pair.insert((op1, op2), code);
        }
        Self { rules, by_pair }
    }
}

pub fn mark_fusions(raw: &[(u8, u8, u32, u32)], inverse: &[u8; 90], plan: &FusionPlan) -> Vec<Option<u32>> {
    let n = raw.len();
    let mut targets = vec![false; n];
    if n > 0 { targets[0] = true; }
    let mark = |pos: i64, targets: &mut Vec<bool>| { if pos >= 0 && (pos as usize) < n { targets[pos as usize] = true; } };
    for (pos, &(op, _a, b, c)) in raw.iter().enumerate() {
        let real = inverse[op as usize];
        let off_b = b as i32 as i64;
        let off_c = c as i32 as i64;
        if real == 45 { mark(pos as i64 + 2, &mut targets); }
        if matches!(real, 2 | 22 | 23 | 24 | 25 | 26 | 27 | 31 | 32 | 33 | 47 | 48 | 69 | 70 | 71 | 72 | 73 | 74 | 75 | 76 | 81 | 82 | 83 | 84) {
            mark(pos as i64 + 2, &mut targets);
            for off in [off_b, off_c] {
                mark(pos as i64 + 1 + off, &mut targets);
                mark(pos as i64 + 2 + off, &mut targets);
            }
        }
    }
    let mut out = vec![None; n];
    let mut i = 0usize;
    while i + 1 < n {
        let a = inverse[raw[i].0 as usize];
        let b = inverse[raw[i + 1].0 as usize];
        if !targets[i + 1] {
            if let Some(&code) = plan.by_pair.get(&(a, b)) {
                out[i] = Some(code);
                i += 2;
                continue;
            }
        }
        i += 1;
    }
    out
}

fn op_index(arr: &str, p: &str, off: usize) -> String {
    if off == 0 { format!("{}[{}]", arr, p) } else { format!("{}[{}+{}]", arr, p, off) }
}

fn clean_step(op: u8, off: usize, style: usize, stk: &str, a_arr: &str, b_arr: &str, c_arr: &str, consts: &str) -> String {
    let p = "PCC";
    let a = op_index(a_arr, p, off);
    let b = op_index(b_arr, p, off);
    let ra = format!("{}[{}]", stk, a);
    let rb = format!("{}[{}]", stk, b);
    let vname = format!("v{}_", off);
    match op {
        0 => if style == 1 { format!("local {}={};{}={}", vname, rb, ra, vname) } else if style == 2 { format!("{}=({})", ra, rb) } else { format!("{}={}", ra, rb) },
        1 => if style == 1 { format!("local {}={}[{}+1];{}={}", vname, consts, b, ra, vname) } else { format!("{}={}[{}+1]", ra, consts, b) },
        18 => format!("{}=-{}", ra, rb),
        19 => if style == 1 { format!("{}=not({})", ra, rb) } else { format!("{}=not {}", ra, rb) },
        20 => format!("{}=#{}", ra, rb),
        12 | 13 | 14 => {
            let symbol = match op { 12 => "+", 13 => "-", _ => "*" };
            let b_expr = op_index(b_arr, p, off);
            let c_expr = op_index(c_arr, p, off);
            let bn = format!("b{}_", off); let cn = format!("c{}_", off); let xn = format!("x{}_", off); let yn = format!("y{}_", off);
            let pre = format!("local {},{}={},{ };local {},{};if {}>255 then {}={}[{}-255] else {}={}[{}] end;if {}>255 then {}={}[{}-255] else {}={}[{}] end;", bn, cn, b_expr, c_expr, xn, yn, bn, xn, consts, bn, xn, stk, bn, cn, yn, consts, cn, yn, stk, cn);
            let assign = if style == 1 { format!("{}=({} {} {})", ra, xn, symbol, yn) } else { format!("{}={} {} {}", ra, xn, symbol, yn) };
            format!("{};{}", pre, assign)
        }
        _ => format!("{}={}", ra, rb),
    }
}

fn super_body(rule: &Rule, cfg: &OpcodeConfig) -> String {
    let style = rule.variant;
    let stk_name = if style == 1 { "S__" } else { cfg.stk.as_str() };
    let s1 = clean_step(rule.op1, 0, style, stk_name, &cfg.a_arr, &cfg.b_arr, &cfg.c_arr, &cfg.consts).replace("PCC", &cfg.pc_cur).trim_end_matches(';').to_string();
    let s2 = clean_step(rule.op2, 1, (style + 1) % 3, stk_name, &cfg.a_arr, &cfg.b_arr, &cfg.c_arr, &cfg.consts).replace("PCC", &cfg.pc_cur).trim_end_matches(';').to_string();
    let body=if style == 1 {
        format!("local S__={};{};{};{}={}+1;", cfg.stk, s1, s2, cfg.pc, cfg.pc)
    } else {
        format!("{};{};{}={}+1;", s1, s2, cfg.pc, cfg.pc)
    };
    body.replace(";;", ";")
}

pub fn expand_handlers(list: &mut Vec<(u32, String)>, cfg: &OpcodeConfig, plan: &FusionPlan, rng: &mut GenRng) {
    for (idx, item) in list.iter_mut().enumerate() {
        let mode = (item.0 as usize + idx + rng.range(0, 2)) % 3;
        if mode == 0 { continue; }
        let sa = rng.name();
        let mut body = item.1.replace(&cfg.stk, &sa);
        if mode == 1 {
            body = format!("local {}={};{}", sa, cfg.stk, body);
        } else {
            let ca = rng.name();
            body = body.replace(&cfg.consts, &ca);
            body = format!("local {}={};local {}={};{}", sa, cfg.stk, ca, cfg.consts, body);
        }
        item.1 = body;
    }
    for rule in &plan.rules {
        list.push((rule.code, super_body(rule, cfg)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;

    #[test]
    fn fusion_keeps_positions_and_skips_target_tails() {
        let mut rng = GenRng::new(1);
        let plan = FusionPlan { rules: Vec::new(), by_pair: HashMap::from([((1, 12), 123456)]) };
        let raw = vec![(1, 0, 1, 0), (12, 1, 2, 3), (0, 2, 1, 0)];
        let inverse = std::array::from_fn(|i| i as u8);
        let out = mark_fusions(&raw, &inverse, &plan);
        assert_eq!(out, vec![Some(123456), None, None]);
        let mut r = StdRng::seed_from_u64(7);
        let (stride, order, offsets) = inst_layout(&mut r);
        assert!((13..=16).contains(&stride));
        assert_eq!(order.len(), 5);
        let mut encoded = Vec::new();
        write_inst(&mut encoded, &mut r, [123456, 4, 100, 200], stride, &order);
        assert_eq!(encoded.len(), stride as usize);
        let _ = offsets;
    }
}
