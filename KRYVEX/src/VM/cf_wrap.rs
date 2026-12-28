// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
// 解码器控制流混淆：把每条功能语句包进随机化的控制流。
//
// 原则（用户 2026-11-17 / 2026-11-18 指示）：
// - 多用 repeat/while/for 代替裸 if；elseif 与 else if 混用
// - 判断条件里 60% 左右引用 scratch 变量 `_`（解码器入口统一 hoist 一个 upvalue `_`）
// - 常量对比（如 a>b、c<d、_>5031）全部随机生成：变量/常量/算术式随机组合，
//   not/and/or 随机嵌套；没有固定形态（如 a==2 and nil 之类不再硬编码）
// - 中等密度控制流：以单层包装为主，少量多层嵌套
// - 不走的分支用 break / return 随机数字或变量
// - 重复 until 的收尾条件也全随机生成，不再固定为 `until not nil`
// - 判断用 not / and / or 组合，scratch 变量复用，尽量少声明 local
//
// 保留给 entry 的 4 个常量局部变量 a/b/c/d（随机选取且严格 a>b>c>d），
// 它们经 compressor 直通重命名（keep-list），输出里会直接看到 `a>b` 这类判断
//
// 正确性铁律：
// - 每个 wrapper 执行 BODY 恰好一次，且所有条件的真假都在生成期被精确推算
// - 真实循环（m_bxor / m_next / 初始化循环）的守卫只用 const_true，不能引用 `_`
// - DEAD 分支永远不执行（条件恒真/恒假由常量保证），其中的 return/break 仅需语法合法
use crate::VM::VM_Backend::Generator::GenRng;
use std::cell::Cell;

thread_local! {
    /// entry 里随机抽取的 4 个常量值（a>b>c>d），用于判断条件的真假推算
    static CONST_VALS: Cell<[i64; 4]> = Cell::new([1500, 1000, 600, 200]);
}

/// 由 packer 在装配时写入 entry 常量（与 `local a,b,c,d = ...` 保持一致）
pub fn set_constants(a: i64, b: i64, c: i64, d: i64) {
    CONST_VALS.with(|cell| cell.set([a, b, c, d]));
}

fn const_vals() -> [i64; 4] {
    CONST_VALS.with(|cell| cell.get())
}

/// scratch 常量（恒真分支配合使用的初始值，保证 _>L 等关系成立）
fn sval(rng: &mut GenRng) -> usize {
    rng.range(100, 100000)
}

fn cmp_val(a: i64, b: i64, op: &str) -> bool {
    match op {
        ">" => a > b,
        ">=" => a >= b,
        "<" => a < b,
        "<=" => a <= b,
        "==" => a == b,
        "~=" => a != b,
        _ => unreachable!(),
    }
}

fn pick_op(rng: &mut GenRng) -> &'static str {
    const OPS: [&str; 6] = [">", ">=", "<", "<=", "==", "~="];
    OPS[rng.range(0, OPS.len())]
}

const LETTERS: [&str; 4] = ["a", "b", "c", "d"];

fn letter_val(vals: &[i64; 4], l: &str) -> i64 {
    match l {
        "a" => vals[0],
        "b" => vals[1],
        "c" => vals[2],
        "d" => vals[3],
        _ => 0,
    }
}

fn pick_letter(rng: &mut GenRng) -> &'static str {
    LETTERS[rng.range(0, 4)]
}

fn fmt_letter_cmp(
    rng: &mut GenRng,
    l1: &str,
    op: &str,
    l2: &str,
    vals: &[i64; 4],
) -> (String, bool) {
    // 用变量 + 非零常量偏移替代裸常量或 +0/-0 噪声，按变量已知值精确推算真假
    let v1 = letter_val(vals, l1);
    let v2 = letter_val(vals, l2);
    match rng.range(0, 4) {
        0 => (format!("{}{}{}", l1, op, l2), cmp_val(v1, v2, op)),
        1 => {
            let k = rng.range(1, 98) as i64;
            (
                format!("({}+{}){}{}", l1, k, op, l2),
                cmp_val(v1 + k, v2, op),
            )
        }
        2 => {
            let k = rng.range(1, 98) as i64;
            (
                format!("({}-{}){}{}", l1, k, op, l2),
                cmp_val(v1 - k, v2, op),
            )
        }
        _ => {
            let k = rng.range(1, 98) as i64;
            (
                format!("{}{}({}+{})", l1, op, l2, k),
                cmp_val(v1, v2 + k, op),
            )
        }
    }
}

/// `_` 相关的原子判断（真假按 v 精确推算）
fn atom_underscore(rng: &mut GenRng, v: i64) -> (String, bool) {
    match rng.range(0, 5) {
        // 与任意随机常数直接比较（如 _>5031）
        0 => {
            let b = rng.range(0, (v * 2) as usize) as i64;
            let op = pick_op(rng);
            (format!("_{}{}", op, b), cmp_val(v, b, op))
        }
        // 变量加减偏移比较（如 (_+53)>=200、(_-1)<500）
        1 => {
            let k = rng.range(1, 121) as i64;
            let b = rng.range(0, 5000) as i64;
            let op = pick_op(rng);
            if rng.range(0, 2) == 0 {
                (format!("(_+{}){}{}", k, op, b), cmp_val(v + k, b, op))
            } else {
                (format!("(_-{}){}{}", k, op, b), cmp_val(v - k, b, op))
            }
        }
        // 取模判余（如 _%7==3）
        2 => {
            let m = rng.range(3, 97) as i64;
            let r = rng.range(0, m as usize) as i64;
            let op = if rng.range(0, 2) == 0 { "==" } else { "~=" };
            (format!("_%{}{}{}", m, op, r), cmp_val(v % m, r, op))
        }
        // 乘法比较（如 (3*_)>120）
        3 => {
            let m = [2i64, 3, 5, 7][rng.range(0, 4)];
            let b = rng.range(0, (v * m) as usize + 1) as i64;
            let op = pick_op(rng);
            (format!("({}*_){}{}", m, op, b), cmp_val(v * m, b, op))
        }
        // 与小常数直接比较（老式 _>42 形态）
        _ => {
            let b = rng.range(0, 99) as i64;
            let op = pick_op(rng);
            (format!("_{}{}", op, b), cmp_val(v, b, op))
        }
    }
}

/// 字母常量之间的比较（如 a>b、c<=d），真假按 entry 里的实际常量值推算
fn atom_letter(rng: &mut GenRng) -> (String, bool) {
    let vals = const_vals();
    let l1 = pick_letter(rng);
    let mut l2 = pick_letter(rng);
    while l2 == l1 {
        l2 = pick_letter(rng);
    }
    let op = pick_op(rng);
    fmt_letter_cmp(rng, l1, op, l2, &vals)
}

/// 字母常量与随机整数比较（如 a>831、247<d），真假精确推算
fn atom_letter_const(rng: &mut GenRng) -> (String, bool) {
    let vals = const_vals();
    let l = pick_letter(rng);
    let b = rng.range(0, 9999) as i64;
    let op = pick_op(rng);
    if rng.range(0, 4) == 0 {
        (
            format!("{}{}{}", b, op, l),
            cmp_val(b, letter_val(&vals, l), op),
        )
    } else {
        (
            format!("{}{}{}", l, op, b),
            cmp_val(letter_val(&vals, l), b, op),
        )
    }
}

/// 变量加减偏移与常量比较（不再生成纯常量+常量的白板算术）
fn atom_const(rng: &mut GenRng) -> (String, bool) {
    let vals = const_vals();
    let l = pick_letter(rng);
    let lv = letter_val(&vals, l);
    let k = rng.range(1, 98) as i64;
    let b = rng.range(0, 9999) as i64;
    let op = pick_op(rng);
    if rng.range(0, 2) == 0 {
        (format!("({}+{}){}{}", l, k, op, b), cmp_val(lv + k, b, op))
    } else {
        (format!("({}-{}){}{}", l, k, op, b), cmp_val(lv - k, b, op))
    }
}

/// 可选的加法噪音二字母比较（如 a+k>b）
fn atom(rng: &mut GenRng, v: Option<i64>) -> (String, bool) {
    match rng.range(0, 10) {
        // 60% 的原子用 `_`（如果允许）
        0..=5 => match v {
            Some(vv) => atom_underscore(rng, vv),
            None => {
                if rng.range(0, 2) == 0 {
                    atom_letter(rng)
                } else {
                    atom_const(rng)
                }
            }
        },
        6..=7 => atom_letter(rng),
        8 => atom_letter_const(rng),
        _ => atom_const(rng),
    }
}

/// 统一的随机布尔表达式生成器：
/// - 1~3 个原子，随机 and/or 连接
/// - 每个原子可带 0~2 个 not() 包装
/// - `force=true` 保证整体恒真，`force=false` 保证整体恒假
fn gen_bool(rng: &mut GenRng, v: Option<i64>, force: bool) -> String {
    {
        let want_underscore = v.is_some() && matches!(rng.range(0, 10), 0..=5);
        let n_leaves = if rng.range(0, 10) < 2 { 2 } else { 1 };

        let mut attempt = 0usize;
        loop {
            // 叶子最多一层 not，外层补 not 时总深度仍不超过两层。
            let max_leaf_nots = 1;
            let mut leaves: Vec<(String, bool, usize)> = Vec::with_capacity(n_leaves);
            for _ in 0..n_leaves {
                let leaf_v = if want_underscore {
                    v
                } else {
                    // 这个原子不强制用 `_`，按原子级 60/40 规则
                    if v.is_some() && rng.range(0, 10) < 6 {
                        v
                    } else {
                        None
                    }
                };
                let (txt, tr) = atom(rng, leaf_v);
                let nots = rng.range(0, max_leaf_nots + 1);
                let mut t = tr;
                let mut s = txt;
                for _ in 0..nots {
                    s = format!("not({})", s);
                    t = !t;
                }
                leaves.push((s, t, nots));
            }

            let mut expr = leaves[0].0.clone();
            let mut truth = leaves[0].1;
            for leaf in leaves.iter().skip(1) {
                // 必须带括号：Lua 里 and 优先级高于 or，若写 `A or B and C`，
                // 其语义是 A or (B and C)，与这里的左结合真值推算不一致
                if rng.range(0, 2) == 0 {
                    expr = format!("({} and {})", expr, leaf.0);
                    truth = truth && leaf.1;
                } else {
                    expr = format!("({} or {})", expr, leaf.0);
                    truth = truth || leaf.1;
                }
            }

            if n_leaves > 1 && rng.range(0, 2) == 0 {
                expr = format!("({})", expr);
            }
            if truth != force {
                // 外层补 not 时，内部叶子最多只能带 1 层 not，保证总嵌套深度 <= 2
                if leaves.iter().any(|l| l.2 > 1) {
                    attempt += 1;
                    continue;
                }
                expr = format!("not({})", expr);
            }
            break expr;
        }
    }
}

/// 恒真判断（按 v 精确推算；Some 时 60% 原子用 `_`）
fn truthy(rng: &mut GenRng, v: Option<i64>) -> String {
    gen_bool(rng, v, true)
}

/// 恒假判断（按 v 精确推算）
fn falsy(rng: &mut GenRng, v: Option<i64>) -> String {
    gen_bool(rng, v, false)
}

/// 恒真常量表达式（不涉及 `_`），用于真实循环守卫
pub fn const_true(rng: &mut GenRng) -> String {
    gen_bool(rng, None, true)
}

/// 恒假常量表达式（不涉及 `_`）
#[allow(dead_code)]
pub fn const_false(rng: &mut GenRng) -> String {
    gen_bool(rng, None, false)
}

/// 恒真判断（Some(v) 时可 60% 用 `_`）
pub fn guard_true(rng: &mut GenRng) -> String {
    truthy(rng, None) // 兼容旧调用点：不绑定 v，纯常量
}

/// 恒假判断
pub fn guard_false(rng: &mut GenRng) -> String {
    falsy(rng, None)
}

/// until 收尾（恒真，保证单趟）——全随机，不再固定为 `until not nil`。
/// 铁律：until 条件在 BODY 之后求值，而 BODY 可能改写 scratch `_`，
/// 因此 until 只允许使用不含 `_` 的纯常量判断（否则真假不可推算，单趟性被打破）。
fn gen_until(rng: &mut GenRng) -> String {
    gen_bool(rng, None, true)
}

/// 死分支：永不执行。return 随机数字/变量，或 loop 上下文里 break。
fn dead(rng: &mut GenRng, in_loop: bool) -> String {
    if in_loop && rng.range(0, 10) < 3 {
        if rng.range(0, 2) == 0 {
            return "break".into();
        }
        return format!("return {}", rng.range(2, 9999));
    }
    match rng.range(0, 4) {
        0 => format!("return {}", rng.range(2, 9999)),
        1 => format!("do _ = {}; return _ end", rng.range(2, 9999)),
        2 => "return _".into(),
        _ => format!("return {} + {}", rng.range(2, 999), rng.range(2, 999)),
    }
}

/// elseif 与 else if 两种拼写混用：随机构造链
fn elseif_chain(rng: &mut GenRng, v: i64, body: &str) -> String {
    let use_elseif = rng.range(0, 2) == 0;
    if use_elseif {
        format!(
            "_={};if {} then {} elseif {} then {} else {} end",
            v,
            falsy(rng, Some(v)),
            dead(rng, false),
            truthy(rng, Some(v)),
            body,
            dead(rng, false)
        )
    } else {
        format!(
            "_={};if {} then {} else if {} then {} else {} end end",
            v,
            falsy(rng, Some(v)),
            dead(rng, false),
            truthy(rng, Some(v)),
            body,
            dead(rng, false)
        )
    }
}

/// 把一条功能语句包进随机控制流（每次混淆结果都不同）。
/// `body` 必须是单条 Lua 语句（可含内部任意控制流），不含尾 `end` 匹配问题。
pub fn wrap_stmt(body: &str, rng: &mut GenRng) -> String {
    let v = sval(rng) as i64;
    // 外层统一补分号：wrapper 以 end 收尾时，后续 `st=...` 等 token 不会被粘成一个标识符
    let roll = rng.range(0, 100);
    let variant = match roll {
        0..=17 => 0,
        18..=29 => 1,
        30..=39 => 2,
        40..=47 => 3,
        48..=59 => 15,
        60..=67 => 17,
        68..=74 => 5,
        75..=80 => 6,
        81..=83 => 4,
        84..=86 => 8,
        87..=88 => 9,
        89..=91 => 12,
        92..=93 => 14,
        94..=95 => 16,
        96..=97 => 19,
        _ => 20,
    };
    let out = match variant {
        // if + 随机恒真条件（scratch 复用 + 恒真判断）
        0 => format!(
            "_={};if {} then {} else {} end",
            v,
            truthy(rng, Some(v)),
            body,
            dead(rng, false)
        ),
        // 纯常量守卫 if（不碰 _）
        1 => format!(
            "if {} then {} else {} end",
            const_true(rng),
            body,
            dead(rng, false)
        ),
        // if not _ then ... else ...（scratch 恒真取反恒假）
        2 => format!(
            "_={};if not _ then {} else {} end",
            v,
            dead(rng, false),
            body
        ),
        // 双 not：if not(not _)
        3 => format!(
            "_={};if not(not _) then {} else {} end",
            v,
            body,
            dead(rng, false)
        ),
        // repeat ... until <随机恒真条件>（单趟环，不再固定 not nil）
        4 => format!(
            "_={};repeat if {} then {} else {} end until {}",
            v,
            truthy(rng, Some(v)),
            body,
            dead(rng, true),
            gen_until(rng)
        ),
        // repeat + 单侧死分支（无 break）
        5 => format!(
            "_={};repeat if {} then {} end {} until {}",
            v,
            falsy(rng, Some(v)),
            dead(rng, true),
            body,
            gen_until(rng)
        ),
        // for __=1,1（loop 变量名不能遮蔽刮擦 `_` —— BODY 里的 `_` 必须绑定到 entry hoist 的 upvalue）
        6 => format!(
            "for __=1,1 do if __==1 then {} else {} end end",
            body,
            dead(rng, true)
        ),
        // elseif 与 else if 两种拼写混用（随机构造链）
        7 => elseif_chain(rng, v, body),
        // 双层 if 嵌套（多层条件）
        8 => format!(
            "_={};if {} then if {} then {} else return {} end else return {} end",
            v,
            truthy(rng, Some(v)),
            truthy(rng, Some(v)),
            body,
            rng.range(2, 9999),
            rng.range(2, 9999)
        ),
        // 用户例子：if not _ then else if _ and <恒真> or not _ then --代码 end end
        9 => format!(
            "_={};if not _ then else if _ and {} or not _ then {} end end",
            v,
            truthy(rng, Some(v)),
            body
        ),
        // 用户例子：if not _ then elseif not _ and <恒假> then else --代码 end
        10 => format!(
            "_={};if not _ then elseif not _ and {} then else {} end",
            v,
            falsy(rng, Some(v)),
            body
        ),
        // 用户例子：repeat a==2 and nil 风格（左侧 _==v 恒真、链上随机恒假原子）
        11 => format!(
            "_={};repeat if _=={} and {} then else if {} then {} else break end end until {}",
            v,
            v,
            falsy(rng, Some(v)),
            truthy(rng, Some(v)),
            body,
            gen_until(rng)
        ),
        // repeat + 双层 if（多层条件嵌套，无 break）
        12 => format!(
            "_={};repeat if {} then if {} then {} else do return {} end end else do return {} end end until {}",
            v,
            truthy(rng, Some(v)),
            const_true(rng),
            body,
            rng.range(2, 9999),
            rng.range(2, 9999),
            gen_until(rng)
        ),
        // for + elseif（混拼写）
        13 => {
            if rng.range(0, 2) == 0 {
                format!("for __=1,1 do if __==1 then {} else break end end", body)
            } else {
                format!(
                    "for __=1,1 do if not __ then break else if __==1 then {} else break end end end",
                    body
                )
            }
        }
        // 常量守卫嵌套 repeat（多层 + 非 scratch 判断）
        14 => format!(
            "if {} then repeat if {} then {} else {} end until {} else return {} end",
            const_true(rng),
            const_true(rng),
            body,
            dead(rng, true),
            gen_until(rng),
            rng.range(2, 9999)
        ),
        // 单趟 repeat：body 直接躺在环里，until 全随机
        15 => format!("_={};repeat {} until {}", v, body, gen_until(rng)),
        // 三层嵌套 if（字母常量比较在里面随机出现）
        16 => format!(
            "_={};if {} then if {} then if {} then {} else do return {} end end else do return {} end end else do return {} end end",
            v,
            truthy(rng, Some(v)),
            truthy(rng, None),
            truthy(rng, Some(v)),
            body,
            rng.range(2, 9999),
            rng.range(2, 9999),
            rng.range(2, 9999)
        ),
        // if <恒假> then dead else BODY end（反写单侧）
        17 => format!(
            "if {} then {} else {} end",
            falsy(rng, None),
            dead(rng, false),
            body
        ),
        // for + repeat 嵌套（两层循环 + 随机 until）
        18 => format!("for __=1,1 do repeat {} until {} end", body, gen_until(rng)),
        // 双包裹：if <字母常量恒真> then repeat BODY until <随机> end
        19 => format!(
            "if {} then repeat {} until {} end",
            const_true(rng),
            body,
            gen_until(rng)
        ),
        // 双层 repeat（嵌套单趟环）
        _ => format!(
            "_={};repeat repeat {} until {} until {}",
            v,
            body,
            gen_until(rng),
            gen_until(rng)
        ),
    };
    format!("{};", out)
}

/// 批量包装多条语句并拼接（用于 handler 函数体等）
pub fn wrap_all(stmts: &[String], rng: &mut GenRng) -> String {
    stmts
        .iter()
        .map(|s| wrap_stmt(s, rng))
        .collect::<Vec<_>>()
        .join("")
}

/// 包装一个多语句块（如 `local function ... end`、`local x = {...}` 等定义）。
/// 每条顶层语句都独立包进随机控制流，适合把 sample2 风格的 `local function`
/// 字符串解码器、`local o={...}` 查表定义等整体混淆。
///
/// 示例（混淆前）：
///   local function Z(j)
///     local j=m(j)
///     if not j then return Y end
///     return o and n[j]
///   end
///   local o={[256484652]={218,219,216,0xeb,221}}
///   local function m(Y)
///     local o=o[Y]
///     local Y=''
///     for p=0X_1_,#o do Y=Y..s((o[p]+256-0X_0_76)%256) end
///     return Y
///   end
///
/// 混淆后每条语句都被包进 `if/while/repeat/for` 等随机控制流，`_` 变量和
/// `a>b` 等字母常量对比会出现在条件里，`dead` 分支放不可达代码。
pub fn wrap_block(stmts: &[String], rng: &mut GenRng) -> String {
    stmts
        .iter()
        .map(|s| wrap_stmt(s, rng))
        .collect::<Vec<_>>()
        .join("")
}
