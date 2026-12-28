// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
//! 数字字面量混淆：随机生成十进制、十六进制或受阈值限制的小数值二进制字面量。
//!
//! 十六进制和二进制按概率在数字字符之间插入 `_`，其中一部分为连续双下划线 `__`；
//! 十进制保持纯数字，避免自定义 Compressor 词法器把十进制下划线拆开。

use rand::Rng;

/// 生成随机的二进制数字字面量：前缀 `0b`/`0B`（大小写随机），
/// 每个字面量最多 2 个 `_`（0/1/2 个随机），位置随机分布（前缀之后的任意间隙或末尾，不重复）。
/// 返回值不含符号，`val` 由调用方先取绝对值。
pub(crate) fn random_binary_literal(val: u64) -> String {
    let body = format!("{:b}", val);
    let mut rng = rand::rng();

    // s = "0" + ("b"|"B") + body
    let mut s = String::with_capacity(body.len() + 2);
    s.push('0');
    s.push(if rng.random::<bool>() { 'b' } else { 'B' });
    s.push_str(&body);

    // 候选插入位置：s 下标 2..=s.len()（插入到该字符之前；== s.len() 表示末尾）。
    // 注意不含 s 下标 1（b/B 前缀字符），即不允许在 '0' 与前缀之间插入 '_'
    //（"0_b1010" Lua 能解析，但 compressor 的极简 lexer 不认，且没有必要保留）。
    let s_len = s.len();
    let mut gaps: Vec<usize> = (2..=s_len).collect();

    // 每个字面量最多 2 个 '_'，个数 0/1/2 均匀随机
    let want = rng.random_range(0..=2usize).min(gaps.len());
    // 局部 Fisher-Yates，随机选出 want 个不重复位置
    for i in 0..want {
        let j = rng.random_range(i..gaps.len());
        gaps.swap(i, j);
    }
    let chosen = &gaps[..want];

    let mut out = String::with_capacity(s.len() + want);
    for (i, c) in s.chars().enumerate() {
        if chosen.contains(&i) {
            out.push('_');
        }
        out.push(c);
    }
    if chosen.contains(&s_len) {
        out.push('_');
    }
    out
}

/// 二进制字面量允许的最大数值（最多 12 个二进制位），超过此值只生成十／十六进制。
pub(crate) const MAX_BINARY_LITERAL_VALUE: u64 = 0xFFF;

/// 在十六／二进制 body 的相邻字符之间随机插入 1~2 个连续 `_`。
/// 不插在前缀后或末尾（避免词法器兼容问题），同一间隙最多选一次，因此不会产生三连 `_`。
fn with_random_underscores(prefix: &str, body: &str) -> String {
    let chars: Vec<char> = body.chars().collect();
    let mut rng = rand::rng();
    if chars.len() < 2 || !rng.random_bool(0.55) {
        return format!("{}{}", prefix, body);
    }

    let mut gaps: Vec<usize> = (1..chars.len()).collect();
    let cluster_count = if chars.len() >= 3 && rng.random_bool(0.35) {
        2
    } else {
        1
    };
    let mut chosen: Vec<(usize, usize)> = Vec::with_capacity(cluster_count);
    for _ in 0..cluster_count {
        if gaps.is_empty() {
            break;
        }
        let idx = rng.random_range(0..gaps.len());
        let gap = gaps.swap_remove(idx);
        let width = if rng.random_bool(0.30) { 2 } else { 1 };
        chosen.push((gap, width));
    }
    chosen.sort_by_key(|x| x.0);

    let mut out = String::with_capacity(prefix.len() + body.len() + 6);
    out.push_str(prefix);
    for (i, ch) in chars.iter().enumerate() {
        if let Some(&(_, width)) = chosen.iter().find(|(g, _)| *g == i) {
            for _ in 0..width {
                out.push('_');
            }
        }
        out.push(*ch);
    }
    out
}

/// 随机数字字面量（不含符号）：小数值可生成二进制，大数值只用十／十六进制；
/// 十六进制和二进制按概率带 `_` 或连续双 `__`。
pub(crate) fn random_number_literal(val: u64) -> String {
    let mut rng = rand::rng();
    if val <= MAX_BINARY_LITERAL_VALUE && rng.random_range(0..3) == 0 {
        let prefix = if rng.random_bool(0.5) { "0b" } else { "0B" };
        let body = format!("{:b}", val);
        return with_random_underscores(prefix, &body);
    }
    if rng.random_bool(0.5) {
        let prefix = if rng.random_bool(0.5) { "0x" } else { "0X" };
        let body = format!("{:x}", val);
        with_random_underscores(prefix, &body)
    } else {
        val.to_string()
    }
}

pub(crate) fn random_signed_literal(val: i64) -> String {
    let lit = random_number_literal(val.unsigned_abs());
    if val < 0 { format!("-{lit}") } else { lit }
}

#[cfg(test)]
mod tests {
    use super::random_binary_literal;

    fn strip_underscores(s: &str) -> String {
        s.chars().filter(|&c| c != '_').collect()
    }

    #[test]
    fn binary_literal_roundtrip() {
        let values: [u64; 8] = [0, 1, 2, 5, 255, 4096, 4294967295, 0x7FFF_FFFF_FFFF];
        for &v in &values {
            for _ in 0..200 {
                let lit = random_binary_literal(v);
                let stripped = strip_underscores(&lit);
                assert!(
                    stripped.starts_with("0b") || stripped.starts_with("0B"),
                    "前缀非法: {lit}"
                );
                let body = &stripped[2..];
                assert!(!body.is_empty(), "二进制体为空: {lit}");
                let parsed = u64::from_str_radix(body, 2).expect("去掉 _ 后必须是合法二进制数");
                assert_eq!(parsed, v, "去 _ 解析结果不一致: {lit}");
                assert!(
                    lit.chars()
                        .all(|c| c == '0' || c == '1' || c == '_' || c == 'b' || c == 'B'),
                    "字面量含非法字符: {lit}"
                );
                assert!(
                    lit.chars().filter(|&c| c == '_').count() <= 2,
                    "字面量 _ 数量超过 2 个: {lit}"
                );
            }
        }
    }

    #[test]
    fn case_and_underscore_vary() {
        let mut saw_lower = false;
        let mut saw_upper = false;
        let mut saw_underscore = false;
        let mut saw_plain = false;
        for _ in 0..500 {
            let lit = random_binary_literal(0b1010_1010);
            if lit.starts_with("0b") {
                saw_lower = true;
            } else {
                saw_upper = true;
            }
            if lit.contains('_') {
                saw_underscore = true;
            } else {
                saw_plain = true;
            }
        }
        assert!(saw_lower && saw_upper, "b/B 大小写没有同时出现");
        assert!(
            saw_underscore && saw_plain,
            "未同时出现带 _ 与不带 _ 的形式"
        );
    }
}
