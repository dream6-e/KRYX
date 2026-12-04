// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
//! Luraph 风格 junk 块生成（样例 §4/§5.3/§5.5 混淆层复刻）：
//! - 循环内：哨兵恒假比较（continue 守卫）、操作码流自修改（恒等写回）、
//!   数字恒真 while 陷阱（静态不可达）、一次性比较块
//! - 构建期：槽表扰动、不可达尾码（while true do return -1 end）、心跳搅动引用
//! 所有片段不引入新的局部名（避免与 handler/前导名碰撞），常数一律走槽位或字面量。

use crate::rng::rng;
use crate::VM::LuraphStyle::naming;
use crate::VM::LuraphStyle::LS;

/// 取一个与哨兵值不等的比较常数
fn wrong_const(ls: &LS, r: &mut crate::rng::StdRng) -> u64 {
    loop {
        let c = ls.cmp_consts[r.below(ls.cmp_consts.len())];
        if c != ls.sent_val && c != 0 {
            return c;
        }
    }
}

/// 主循环内 junk（op 取指之后、派发树之前）——恒等自修改 + 哨兵守卫 + 陷阱
pub fn loop_junk(ls: &LS) -> String {
    let mut r = rng();
    let mut r = r;
    let u = &ls.n_u;
    let sent = ls.uslot("SENT");
    let mut out = String::new();

    // 哨兵恒假比较 → continue（Luau continue 已在工具链验证）
    let c1 = wrong_const(ls, &mut r);
    let c1 = naming::fmt_num(&mut r, c1 as i64);
    out.push_str(&format!("if ({})[{}]=={} then continue end; ", u, sent, c1));

    // 操作码流自修改（恒等写回，静态不可读但语义不变；样例 (J)[K]=I 同机理）
    let c2 = wrong_const(ls, &mut r);
    let c2 = naming::fmt_num(&mut r, c2 as i64);
    out.push_str(&format!("if ({})[{}]~={} then (Y)[F-1]=(Y)[F-1]; end; ", u, sent, c2));

    // 数字恒真 while 陷阱（外层哨兵恒假 → 静态不可达；样例 while 0x92 do 防御）
    if r.random_bool(0.5) {
        let c3 = wrong_const(ls, &mut r);
        let c3 = naming::fmt_num(&mut r, c3 as i64);
        let n_raw = 1 + r.below(200) as i64;
        let num = naming::fmt_num(&mut r, n_raw);
        out.push_str(&format!("if ({})[{}]=={} then while {} do return end; end; ", u, sent, c3, num));
    }

    // 引擎表扰动读（无害：读一个引擎槽写入记录表）
    if r.random_bool(0.4) {
        let est = ls.eslot("EST3");
        let rec = ls.uslot("REC");
        let e6 = ls.uslot("ENGINE");
        let c4 = wrong_const(ls, &mut r);
        let c4 = naming::fmt_num(&mut r, c4 as i64);
        out.push_str(&format!("if ({u})[{sent}]=={c4} then ({u})[{rec}]=(u)[{e6}][{est}]; end; ", u = u, sent = sent, c4 = c4, rec = rec, e6 = e6, est = est));
    }
    out
}

/// 构建期槽表扰动（builder g9 / 状态机分支体）
pub fn state_junk(ls: &LS) -> String {
    let mut r = rng();
    let mut r = r;
    let u = &ls.n_u;
    let sent = ls.uslot("SENT");
    let rec = ls.uslot("REC");
    let cache = ls.uslot("CACHE");
    let e6 = ls.uslot("ENGINE");
    let est1 = ls.eslot("EST1");
    let _ = sent;
    let n_raw = (ls.sent_val as i64) + 1 + r.below(50) as i64;
    let num = naming::fmt_num(&mut r, n_raw);
    format!(
        "({u})[{rec}]={num}; if not({u})[{e6}][{est1}] then ({u})[{e6}][{est1}]={u}[{cache}]; end; ({u})[{cache}]=({u})[{cache}] or {{}}; ",
        u = u, rec = rec, num = num, e6 = e6, est1 = est1, cache = cache
    )
}

/// 不可达尾码（样例 t2: `while true do return -1 end; return 61693` 同构，恒假守卫内）
pub fn unreachable_tail(ls: &LS) -> String {
    let mut r = rng();
    let mut r = r;
    let u = &ls.n_u;
    let sent = ls.uslot("SENT");
    let c1v = wrong_const(ls, &mut r);
    let c1 = naming::fmt_num(&mut r, c1v as i64);
    let tag = naming::fmt_num(&mut r, ls.tags[0]);
    format!(
        "if ({})[{}]=={} then while true do return -1 end; return {}; end; ",
        u, sent, c1, tag
    )
}

/// 一次性比较块（样例 junk 状态块：`if u[0X24]==u[0b11110] then` 恒假/恒真比较）
pub fn one_shot_cmp(ls: &LS) -> String {
    let mut r = rng();
    let mut r = r;
    let u = &ls.n_u;
    let a = ls.uslot("TOSTR2");
    let b = ls.uslot("MT");
    let cv = wrong_const(ls, &mut r);
    let c = naming::fmt_num(&mut r, cv as i64);
    format!("if ({})[{}]==({})[{}] then ({})[{}]={}; end; ", u, a, u, b, u, b, c)
}