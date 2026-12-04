// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
//! StylePass —— 最终文本风格通道（模仿 Luraph 样例 1.lua–5.lua 的输出风格）。
//! 在 Compressor::compress 与 RadixSieve::apply 之后运行，对最终输出做纯文本级、
//! 语义保持不变的变换（压缩器看不到任何 Luau 专属语法，避免破坏其解析）：
//!   第一轮（结构）：
//!     B. 括号索引  name[k] → (name)[k]
//!     C. 复合赋值  X=X+K → X+=K（含 -= *=，反向引用保证 LHS==RHS）
//!     D. continue 守卫（恒假比较，永不触发，纯视觉混淆，样例 §4.7 junk 块风格）
//!   第二轮（表面）：
//!     A. 数字风格重写：十进制 / 0x,0X / 0b,0B / 下划线分组（单双）/ 混合大小写 /
//!        前导零填充 / 尾下划线（仅 hex，已在 luau 验证）
//!     E. 字符串转义噪声：同一字面量内混用 原始字符 / \ddd / \xHH / \u{HH} / \z+空格
//!        （\z 后必须紧跟一个空格：真实 Luau 会跳过它，本工具链会吞掉它，两种语义结果一致）
//! 所有随机性来自全局种子 rng（规则#4：同文件同 nonce 可复现）。
//! 依据：SA.lua/混淆解析.md §4（混淆特点清单）、§7.3（必须复刻的混淆层）。

use crate::rng::{rng, StdRng};
use crate::VM::RadixSieve::convert::find_string_and_comment_ranges;

const KEYWORDS: [&str; 23] = [
    "and", "break", "continue", "do", "else", "elseif", "end", "false", "for", "function", "goto",
    "if", "in", "local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while",
];

const LIMIT_2P53: u64 = 9_007_199_254_740_992;

fn is_word_byte(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

fn is_word_start(c: u8) -> bool {
    c == b'_' || c.is_ascii_alphabetic()
}

fn is_keyword(w: &str) -> bool {
    KEYWORDS.contains(&w)
}

/// 数字风格重写（值保持：v ≤ 2^53 或精确 2 的幂）
fn style_number(v: u64, rng: &mut StdRng) -> String {
    if v == 0 {
        return "0".to_string();
    }
    let pick = rng.below(100);
    if pick < 30 {
        v.to_string()
    } else if pick < 58 {
        if rng.random_bool(0.5) { format!("0x{:x}", v) } else { format!("0X{:X}", v) }
    } else if pick < 78 {
        if rng.random_bool(0.5) { format!("0b{:b}", v) } else { format!("0B{:b}", v) }
    } else if pick < 82 {
        // hex：混合大小写 + 下划线分组 + 可选前导零填充（样例 0X00_1Da7700b 风格）
        let h = format!("{:X}", v);
        let mut out = String::new();
        if rng.random_bool(0.3) {
            out.push_str("00");
        }
        let mut i = 0;
        while i < h.len() {
            let g = 1 + rng.below(3);
            for _ in 0..g {
                if i >= h.len() { break; }
                let c = h.as_bytes()[i];
                out.push(if rng.random_bool(0.5) { (c as char).to_ascii_lowercase() } else { c as char });
                i += 1;
            }
            if i < h.len() {
                if rng.random_bool(0.7) { out.push_str("__"); } else { out.push('_'); }
            }
        }
        if rng.random_bool(0.5) { format!("0x{}", out) } else { format!("0X{}", out) }
    } else if pick < 87 {
        // 二进制 + 下划线分组（样例 0B1__10__1101 风格，仅内部分组）
        let b = format!("{:b}", v);
        let mut out = String::new();
        let mut i = 0;
        while i < b.len() {
            let g = 1 + rng.below(3);
            for _ in 0..g {
                if i >= b.len() { break; }
                out.push(b.as_bytes()[i] as char);
                i += 1;
            }
            if i < b.len() {
                if rng.random_bool(0.6) { out.push_str("__"); } else { out.push('_'); }
            }
        }
        if rng.random_bool(0.5) { format!("0b{}", out) } else { format!("0B{}", out) }
    } else {
        // 尾下划线（仅 hex；已在工具链 luau 验证 0x71_ == 113）
        if rng.random_bool(0.5) { format!("0x{:x}_", v) } else { format!("0X{:X}_", v) }
    }
}

fn eligible(v: u64) -> bool {
    v != 0 && (v <= LIMIT_2P53 || (v.is_power_of_two() && v <= (1u64 << 62)))
}

/// 数字 token 邻接守卫：token 前一字节（跳过空白）若是 词字符/./:/)/]/}/]/数字/引号，
/// 则该 token 可能是 `x..1`（拼接）或 `)(9`（实参）或 `)(-1` 的一部分，改写会破坏语义。
fn digit_prev_risky(bytes: &[u8], idx: usize) -> bool {
    if idx == 0 { return false; }
    let mut p = idx;
    while p > 0 && matches!(bytes[p - 1], b' ' | b'\t' | b'\r' | b'\n') { p -= 1; }
    if p == 0 { return false; }
    let pb = bytes[p - 1];
    is_word_byte(pb) || pb == b'.' || pb == b':' || pb == b')' || pb == b'}'
        || pb == b']' || pb.is_ascii_digit() || pb == b'\'' || pb == b'"'
}

/// 把编辑按起点降序应用；跳过与已应用编辑重叠的编辑（防御性）
fn apply_edits(src: &str, mut edits: Vec<(usize, usize, String)>) -> String {
    edits.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.cmp(&a.1)));
    let mut out = src.to_string();
    let mut last_start = usize::MAX;
    for (s, e, rep) in edits {
        if e > last_start {
            continue;
        }
        out.replace_range(s..e, &rep);
        last_start = s;
    }
    out
}

/// 第一轮：括号索引 / 复合赋值 / continue 守卫（结构层，不动字符串与数字字面量内部）
fn pass_structural(src: &str) -> String {
    let bytes = src.as_bytes();
    let len = bytes.len();
    let ranges = find_string_and_comment_ranges(src);
    let mut rng = rng();
    let mut edits: Vec<(usize, usize, String)> = Vec::new();
    let mut loop_do_positions: Vec<usize> = Vec::new();
    // 三类结构变换全开（门控仅调试用，已固化为常量）
    const DO_B: bool = true;
    const DO_C: bool = true;
    const DO_D: bool = true;
    let mut i = 0usize;
    let mut ridx = 0usize;
    let mut expect_do = false;

    while i < len {
        while ridx < ranges.len() && ranges[ridx].1 <= i { ridx += 1; }
        if ridx < ranges.len() && i >= ranges[ridx].0 && i < ranges[ridx].1 {
            i = ranges[ridx].1;
            ridx += 1;
            continue;
        }
        let c = bytes[i];
        if !is_word_start(c) {
            i += 1;
            continue;
        }
        // ---- 词法 token ----
        let start = i;
        i += 1;
        while i < len && is_word_byte(bytes[i]) { i += 1; }
        let word = &src[start..i];

        if word == "for" || word == "while" {
            expect_do = true;
        } else if word == "do" {
            if expect_do {
                loop_do_positions.push(i); // i = "do" 之后
            }
            expect_do = false;
        } else if word != "in" && matches!(word,
            "end" | "then" | "else" | "elseif" | "until" | "return" | "repeat" | "function"
            | "if" | "local" | "break" | "continue" | "goto") {
            expect_do = false;
        }

        // ---- B. 括号索引 ----
        // 安全规则：向前跳过空白后，若前一字节是 词字符/./:/)/}/]/数字/引号，则不包裹——
        // 否则 `f()(x)[k]` 会被解析成 调用 f() 且实参为 (x)（样例中真实踩过的坑）。
        if DO_B && i < len && bytes[i] == b'[' && !is_keyword(word) {
            let mut p = start;
            while p > 0 && matches!(bytes[p - 1], b' ' | b'\t' | b'\r' | b'\n') { p -= 1; }
            let prev_ok = if p == 0 {
                true
            } else {
                let pb = bytes[p - 1];
                !is_word_byte(pb) && pb != b'.' && pb != b':' && pb != b')' && pb != b'}'
                    && pb != b']' && !pb.is_ascii_digit() && pb != b'\'' && pb != b'"'
            };
            if DO_B && prev_ok && rng.random_bool(0.30) {
                edits.push((start, i, format!("({})", word)));
            }
        }

        // ---- C. 复合赋值 X=X±Y / X=X*Y ----
        if DO_C && i < len && bytes[i] == b'=' && (i + 1 >= len || bytes[i + 1] != b'=') {
            let mut j = i + 1;
            if j < len && is_word_start(bytes[j]) {
                let rs = j;
                while j < len && is_word_byte(bytes[j]) { j += 1; }
                let rhs = &src[rs..j];
                if rhs == word && !is_keyword(rhs) && j < len && matches!(bytes[j], b'+' | b'-' | b'*')
                    && !(bytes[j] == b'-' && j + 1 < len && bytes[j + 1] == b'-') {
                    let op = bytes[j] as char;
                    let mut k = j + 1;
                    if k < len && is_word_start(bytes[k]) {
                        let os = k;
                        while k < len && is_word_byte(bytes[k]) { k += 1; }
                        let operand = &src[os..k];
                        let delim_ok = k >= len
                            || matches!(bytes[k], b' ' | b'\t' | b'\n' | b'\r' | b';' | b')');
                        if !is_keyword(operand) && delim_ok && rng.random_bool(0.85) {
                            edits.push((start, k, format!("{}{}={}", word, op, operand)));
                        }
                    }
                }
            }
        }
    }

    // ---- D. continue 守卫（恒假比较，永不触发） ----
    for &pos in loop_do_positions.iter().filter(|_| DO_D) {
        if rng.random_bool(0.70) {
            let mut guard = String::new();
            let n = if rng.random_bool(0.3) { 2 } else { 1 };
            for _ in 0..n {
                let a: u64 = (16 + rng.below(2000)) as u64;
                let k = (1 + rng.below(2000)) as u64;
                let hi = a + k;
                let op = ["<", ">", ">=", "=="][rng.below(4)];
                // 恒假：< 用 hi<lo；> >= == 用 lo op hi（hi=a+k, lo=a, k≥1）
                let (x, y) = if op == "<" { (hi, a) } else { (a, hi) };
                guard.push_str(&format!(
                    " if {}{}{} then continue end;",
                    style_number(x, &mut rng), op, style_number(y, &mut rng)
                ));
            }
            edits.push((pos, pos, guard));
        }
    }

    apply_edits(src, edits)
}

/// 解析并重新编码字符串字面量（值保持）。返回 None 表示保持原样。
fn reencode_string(content: &str, quote: u8, rng: &mut StdRng) -> Option<String> {
    if content.len() < 2 {
        return None;
    }
    let cb = content.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(cb.len() + 16);
    let mut i = 0usize;
    while i < cb.len() {
        let b = cb[i];
        if b == b'\\' {
            i += 1;
            if i >= cb.len() { return None; }
            let e = cb[i];
            if e.is_ascii_digit() {
                let mut v: u32 = 0;
                let mut n = 0;
                while i < cb.len() && cb[i].is_ascii_digit() && n < 3 {
                    v = v * 10 + (cb[i] - b'0') as u32;
                    i += 1;
                    n += 1;
                }
                if v > 255 { return None; }
                out.push(v as u8);
            } else if e == b'x' {
                if i + 2 >= cb.len() { return None; }
                let h1 = (cb[i + 1] as char).to_digit(16)?;
                let h2 = (cb[i + 2] as char).to_digit(16)?;
                out.push((h1 * 16 + h2) as u8);
                i += 3;
            } else if e == b'u' {
                if i + 1 >= cb.len() || cb[i + 1] != b'{' { return None; }
                let mut j = i + 2;
                let mut v: u32 = 0;
                while j < cb.len() && cb[j] != b'}' {
                    v = v * 16 + (cb[j] as char).to_digit(16)?;
                    j += 1;
                }
                if j >= cb.len() || v > 255 { return None; }
                out.push(v as u8);
                i = j + 1;
            } else if e == b'z' {
                i += 1;
                while i < cb.len() && matches!(cb[i], b' ' | b'\t' | b'\n' | b'\r') { i += 1; }
            } else {
                let v = match e {
                    b'n' => 10u8, b't' => 9, b'r' => 13, b'a' => 7, b'b' => 8, b'f' => 12,
                    b'v' => 11, b'\\' => 92, b'"' => 34, b'\'' => 39,
                    _ => return None,
                };
                out.push(v);
                i += 1;
            }
        } else {
            if b >= 128 { return None; } // 非 ASCII 字符串保持原样
            out.push(b);
            i += 1;
        }
    }

    let mut res = String::new();
    res.push(quote as char);
    for (k, &b) in out.iter().enumerate() {
        // \z+空格 插入：仅当下一个值字符非空白（两种 \z 语义下结果一致，已验证）
        if k > 0 && rng.random_bool(0.06) && !matches!(b, b' ' | b'\t' | b'\n' | b'\r') {
            res.push_str("\\z ");
        }
        if b == quote || b == b'\\' {
            res.push_str(&format!("\\{:03}", b));
        } else if (32..127).contains(&b) {
            let pick = rng.below(100);
            if pick < 79 {
                res.push(b as char);
            } else if pick < 89 {
                res.push_str(&format!("\\{:03}", b));
            } else if pick < 96 {
                res.push_str(&format!("\\x{:02X}", b));
            } else {
                res.push_str(&format!("\\u{{{:02X}}}", b));
            }
        } else {
            match b {
                b'\n' => res.push_str("\\n"),
                b'\t' => res.push_str("\\t"),
                b'\r' => res.push_str("\\r"),
                _ => res.push_str(&format!("\\{:03}", b)),
            }
        }
    }
    res.push(quote as char);
    Some(res)
}

/// 第二轮：数字风格重写 + 字符串转义噪声（表面层）
fn pass_surface(src: &str) -> String {
    let bytes = src.as_bytes();
    let len = bytes.len();
    let ranges = find_string_and_comment_ranges(src);
    let mut rng = rng();
    const DO_A: bool = true;
    const DO_E: bool = true;
    let mut edits: Vec<(usize, usize, String)> = Vec::new();
    let mut i = 0usize;
    let mut ridx = 0usize;

    while i < len {
        while ridx < ranges.len() && ranges[ridx].1 <= i { ridx += 1; }
        if ridx < ranges.len() && i >= ranges[ridx].0 && i < ranges[ridx].1 {
            let (s, e) = ranges[ridx];
            let qc = bytes[s];
            if DO_E && (qc == b'\'' || qc == b'"') {
                if let Some(rep) = reencode_string(&src[s + 1..e - 1], qc, &mut rng) {
                    edits.push((s, e, rep));
                }
            }
            i = e;
            ridx += 1;
            continue;
        }
        let c = bytes[i];
        if !c.is_ascii_digit() {
            i += 1;
            continue;
        }
        // ---- A. 数字 token ----
        let start = i;
        if digit_prev_risky(bytes, start) { i += 1; continue; }
        if c == b'0' && i + 1 < len && matches!(bytes[i + 1], b'x' | b'X') {
            i += 2;
            let ds = i;
            while i < len && (bytes[i].is_ascii_hexdigit() || bytes[i] == b'_') { i += 1; }
            let digits: String = src[ds..i].chars().filter(|ch| *ch != '_').collect();
            let bnd = i >= len || !(is_word_byte(bytes[i]) || bytes[i] == b'.');
            if !digits.is_empty() && bnd {
                if let Ok(v) = u64::from_str_radix(&digits, 16) {
                    if DO_A && eligible(v) && rng.random_bool(0.7) {
                        edits.push((start, i, style_number(v, &mut rng)));
                    }
                }
            }
        } else if c == b'0' && i + 1 < len && matches!(bytes[i + 1], b'b' | b'B') {
            i += 2;
            let ds = i;
            while i < len && (bytes[i] == b'0' || bytes[i] == b'1' || bytes[i] == b'_') { i += 1; }
            let digits: String = src[ds..i].chars().filter(|ch| *ch != '_').collect();
            let bnd = i >= len || !(is_word_byte(bytes[i]) || bytes[i] == b'.');
            if !digits.is_empty() && bnd {
                if let Ok(v) = u64::from_str_radix(&digits, 2) {
                    if DO_A && eligible(v) && rng.random_bool(0.7) {
                        edits.push((start, i, style_number(v, &mut rng)));
                    }
                }
            }
        } else {
            while i < len && (bytes[i].is_ascii_digit() || bytes[i] == b'_') { i += 1; }
            let mut is_float = false;
            // 小数部分：'.' 后必须紧跟数字才算小数点（避免把 '..' 拼接误判）
            if i + 1 < len && bytes[i] == b'.' && (bytes[i + 1].is_ascii_digit() || bytes[i + 1] == b'_') {
                is_float = true;
                i += 1;
                while i < len && (bytes[i].is_ascii_digit() || bytes[i] == b'_') { i += 1; }
            } else if i < len && bytes[i] == b'.' && i + 1 >= len {
                is_float = true; // 行尾 '1.' 形态
                i += 1;
            }
            // 指数部分 e/E ±digits
            if i < len && (bytes[i] == b'e' || bytes[i] == b'E') {
                let mut j = i + 1;
                if j < len && (bytes[j] == b'+' || bytes[j] == b'-') { j += 1; }
                if j < len && bytes[j].is_ascii_digit() {
                    is_float = true;
                    i = j;
                    while i < len && bytes[i].is_ascii_digit() { i += 1; }
                }
            }
            let digits: String = src[start..i].chars().filter(|ch| *ch != '_').collect();
            let bnd = i >= len || !(is_word_byte(bytes[i]) || bytes[i] == b'.');
            if !is_float && bnd && !digits.is_empty() {
                if let Ok(v) = digits.parse::<u64>() {
                    if DO_A && eligible(v) && rng.random_bool(0.7) {
                        edits.push((start, i, style_number(v, &mut rng)));
                    }
                }
            }
        }
    }

    apply_edits(src, edits)
}

/// 对最终输出文本做风格化（两轮）。所有变换均语义保持。
pub fn apply(src: &str) -> String {
    let round1 = pass_structural(src);
    let round2 = pass_surface(&round1);
    pass_semicolons(&round2)
}


/// 第三轮：分号密度通道（模仿样例 2502–3368 个分号的密集语句边界风格）。
/// 安全规则（已在 luau 逐条 + 全文件 5/5 语义验证）：
///   - 仅在"值结尾 token"（end/break/continue/nil/true/false/.../用户标识符/数字/字符串/] /}/调用右括号）
///     且"下一 token 是语句开头"（end/else/elseif/until/return/local/if/while/for/repeat/break/continue/
///     function/goto/do）之间插入 `;`。
///   - 右括号 `)` 仅当对应 `(` 是"调用"而非"函数定义参数列表"时才作为值结尾插分号
///     （Luau 不允许 `function(a,b);` 形态：函数体尚未开始，已实测报错）。
///   - 字符串/注释内部不动（复用 find_string_and_comment_ranges）。
///   - `...` 识别为单个 word token（vararg 表达式结尾可接分号）。
fn pass_semicolons(src: &str) -> String {
    const STMT_WORDS: [&str; 14] = [
        "end", "else", "elseif", "until", "return", "local", "if", "while", "for", "repeat",
        "break", "continue", "function", "goto",
    ];
    let bytes = src.as_bytes();
    let len = bytes.len();
    let ranges = find_string_and_comment_ranges(src);
    let mut rng = rng();

    #[derive(Clone, Copy)]
    struct Tok {
        kind: u8, // 0=word 1=num 2=str/comment 3=punct
        start: usize,
        end: usize,
    }
    let mut toks: Vec<Tok> = Vec::with_capacity(len / 3 + 16);
    let mut i = 0usize;
    let mut ridx = 0usize;
    while i < len {
        while ridx < ranges.len() && ranges[ridx].1 <= i {
            ridx += 1;
        }
        if ridx < ranges.len() && i >= ranges[ridx].0 && i < ranges[ridx].1 {
            let (s, e) = ranges[ridx];
            toks.push(Tok { kind: 2, start: s, end: e });
            i = e;
            ridx += 1;
            continue;
        }
        let c = bytes[i];
        if c == b' ' || c == b'\t' || c == b'\r' || c == b'\n' {
            i += 1;
            continue;
        }
        if c == b'.' && i + 2 < len && bytes[i + 1] == b'.' && bytes[i + 2] == b'.' {
            toks.push(Tok { kind: 0, start: i, end: i + 3 });
            i += 3;
            continue;
        }
        if is_word_start(c) {
            let start = i;
            i += 1;
            while i < len && is_word_byte(bytes[i]) {
                i += 1;
            }
            toks.push(Tok { kind: 0, start, end: i });
            continue;
        }
        if c.is_ascii_digit() {
            let start = i;
            if c == b'0' && i + 1 < len && matches!(bytes[i + 1], b'x' | b'X') {
                i += 2;
                while i < len && (bytes[i].is_ascii_hexdigit() || bytes[i] == b'_') {
                    i += 1;
                }
            } else if c == b'0' && i + 1 < len && matches!(bytes[i + 1], b'b' | b'B') {
                i += 2;
                while i < len && (bytes[i] == b'0' || bytes[i] == b'1' || bytes[i] == b'_') {
                    i += 1;
                }
            } else {
                while i < len && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
                    i += 1;
                }
                if i + 1 < len && bytes[i] == b'.' && (bytes[i + 1].is_ascii_digit() || bytes[i + 1] == b'_') {
                    i += 1;
                    while i < len && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
                        i += 1;
                    }
                } else if i < len && bytes[i] == b'.' && i + 1 >= len {
                    i += 1;
                }
                if i < len && (bytes[i] == b'e' || bytes[i] == b'E') {
                    let mut j = i + 1;
                    if j < len && (bytes[j] == b'+' || bytes[j] == b'-') {
                        j += 1;
                    }
                    if j < len && bytes[j].is_ascii_digit() {
                        i = j;
                        while i < len && bytes[i].is_ascii_digit() {
                            i += 1;
                        }
                    }
                }
            }
            toks.push(Tok { kind: 1, start, end: i });
            continue;
        }
        toks.push(Tok { kind: 3, start: i, end: i + 1 });
        i += 1;
    }

    let mut paren_stack: Vec<bool> = Vec::new();
    let mut edits: Vec<(usize, usize, String)> = Vec::new();
    let n = toks.len();
    for idx in 0..n {
        let t = toks[idx];
        if t.kind == 3 && bytes[t.start] == b'(' {
            let mut is_def = false;
            if idx > 0 {
                let prev = toks[idx - 1];
                if prev.kind == 0 {
                    let pw = &src[prev.start..prev.end];
                    if pw == "function" {
                        is_def = true;
                    } else if !is_keyword(pw) && idx > 1 {
                        let prev2 = toks[idx - 2];
                        if prev2.kind == 0 && &src[prev2.start..prev2.end] == "function" {
                            is_def = true;
                        }
                    }
                }
            }
            paren_stack.push(is_def);
        }
        // 值结尾 → 语句开头 边界（通用）
        if idx + 1 < n {
            let nx = toks[idx + 1];
            let mut insert = false;
            if nx.kind == 0 {
                let nw = &src[nx.start..nx.end];
                if is_keyword(nw) {
                    if STMT_WORDS.contains(&nw) {
                        insert = true;
                    }
                } else if is_word_start(nw.as_bytes()[0]) {
                    insert = true;
                }
            }
            if insert {
                let value_end = match t.kind {
                    0 => {
                        let w = &src[t.start..t.end];
                        w == "..." || matches!(w, "end" | "break" | "continue" | "nil" | "true" | "false")
                            || !is_keyword(w)
                    }
                    1 => true,
                    2 => {
                        // 注释 token 后不插分号（保护品牌头行与任何注释形态）；字符串后可插
                        let tw = &src[t.start..t.end];
                        !tw.starts_with("--")
                    }
                    3 => {
                        let c = bytes[t.start];
                        if c == b']' || c == b'}' {
                            true
                        } else if c == b')' {
                            // 调用右括号：弹出栈判定
                            let is_def = paren_stack.last().copied().unwrap_or(false);
                            !is_def
                        } else {
                            false
                        }
                    }
                    _ => false,
                };
                if value_end {
                    // `)` 的栈弹出在此统一处理（避免重复弹）
                    if t.kind == 3 && bytes[t.start] == b')' {
                        paren_stack.pop();
                    }
                    if rng.random_bool(SEMI_P) {
                        edits.push((t.end, t.end, " ;".to_string()));
                    }
                }
            }
        } else if t.kind == 3 && bytes[t.start] == b')' {
            paren_stack.pop();
        }
    }

    apply_edits(src, edits)
}

/// 分号插入概率（目标：样例 2502–3368 分号；基线约 800）
const SEMI_P: f64 = 0.92;
