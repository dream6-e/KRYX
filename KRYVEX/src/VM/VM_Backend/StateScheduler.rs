// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
// 线性辅助代码的通用外层调度器：子状态 return (下一状态码, 上下文...)，
// 最后状态返回 (nil, 上下文..., 结果)。循环本身只负责状态调度。

use super::Generator::{CipherKeys, GenRng};

pub fn random_codes(rng: &mut GenRng, keys: &CipherKeys, count: usize) -> Vec<String> {
    let base = rng.range64(100_000, 500_000_000);
    let step = rng.range64(1_000, 100_000);
    (0..count)
        .map(|i| rng.obfuscate_num(base + (i as i64) * step, 2, keys))
        .collect()
}

pub fn linear(
    fn_name: &str,
    contexts: &[String],
    initial: &[String],
    stages: Vec<(String, Option<String>)>,
    codes: &[String],
    rng: &mut GenRng,
) -> String {
    assert_eq!(stages.len(), codes.len());
    assert_eq!(contexts.len(), initial.len());
    let ctx_names = contexts.join(",");
    let initial_values = initial.join(",");
    let mut defs = Vec::new();
    let mut branches = Vec::new();
    for (i, (body, finish)) in stages.iter().enumerate() {
        let state_name = format!("{fn_name}s{i}");
        let next_state = format!("c{}_", i + 1);
        let returns = if let Some(result_expr) = finish {
            format!("{last}={result_expr}; return nil,{ctx_names}", last = contexts.last().unwrap())
        } else {
            format!("return {next_state},{ctx_names}", next_state = if i + 1 < stages.len() { next_state.clone() } else { "c0_".to_string() })
        };
        defs.push(format!("local function {state_name}({ctx_names}) {body} {returns} end;"));
        let call = if finish.is_some() { format!("({ctx_names})") } else { format!("({ctx_names})") };
        branches.push(format!(
            "if st_==c{i}_ then st_,{ctx_names}={state_name}{call} end;"
        ));
    }
    rng.shuffle(&mut defs);
    rng.shuffle(&mut branches);
    let mut out = String::new();
    for (i, code) in codes.iter().enumerate() {
        out.push_str(&format!("local c{i}_={code}; "));
    }
    for def in defs { out.push_str(&def); }
    out.push_str(&format!(
        "local function {fn_name}() local st_,{ctx_names}={next}, {initial_values}; while st_ do {branches} end; return {last} end; ",
        next = format!("c0_"),
        branches = branches.join(""),
        last = contexts.last().unwrap(),
    ));
    out
}
