// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
//! Luraph 风格解释器生成（样例 §2.2/2.4/2.6/5.3/5.5 VM 复刻）：
//! - `local function FX(J,u,upvals,...)`：寄存器帧（table.create）+ 变参计数/打包 +
//!   `pcall` 包裹全体 + `repeat local op=(Y)[F]; … F+=1; <二分派发> until false` 主循环
//! - 派发树：Opcodes::generate_handlers 同一套 handler 体（protocol 门控返回协议），
//!   build_opcode_tree 二分搜索形态（引擎表不透明谓词），操作码空间 0x00–0xCB
//! - 反调试错误路径：type 检查 → traceback 模式匹配 → "Luraph Script:"（转义噪声）+
//!   块名流 (Ln)[F] or "(internal)" + level 0；先冲刷 open_ups cell
//! - 返回协议分发：(true,start,count) → 裸 return / 单值 / unpack（>7997 走展开器槽）

use crate::rng::rng;
use crate::VM::Opcodes::{self, builtins, OpcodeConfig};
use crate::VM::VM_Backend::GenSupport::{build_opcode_tree, GenRng};
use crate::VM::LuraphStyle::{junk, naming, LS};

/// handler 链生成 + 变量重映射 + 二分派发树（与旧管线同 substitution 流程）
pub fn dispatch(ls: &LS) -> String {
    let cfg = OpcodeConfig {
        pc: "F".to_string(),
        stk: "a".to_string(),
        consts: format!("(J)[{}]", ls.jslot("CONSTS")),
        top: "top".to_string(),
        insts: "II".to_string(),
        inst: "I4".to_string(),
        upvals: "upvals".to_string(),
        env: "q".to_string(),
        protos: format!("(J)[{}]", ls.jslot("PROTOS")),
        handlers: String::new(),
        varargs: "D".to_string(),
        varargs_len: "x".to_string(),
        virtual_closures: "VCJ".to_string(),
        builtin_reg: format!("(u)[{}]", ls.uslot("BREG")),
        protocol: true,
    };
    let mapped: [Vec<u32>; builtins::TOTAL_OPCODES] =
        std::array::from_fn(|i| vec![ls.op_values[i]]);
    let mut raw = Opcodes::generate_handlers(&mapped, &cfg, ls.seed).replace("execute(", &format!("{}(", ls.n_fx));

    // 指令描述符替换（与旧管线同构：insts[pc][i] → 流读取；inst[i] → op/inst_*）
    // 直接插入实际槽值（format! 不会递归展开 {tree} 内容里的占位符）
    let jo = ls.jslot("OPS");
    let ja = ls.jslot("AS");
    let jb = ls.jslot("BS");
    let jc = ls.jslot("CS");
    // 指令流在 chunk 参数 J（非全局 u）：J 为 FX 形参，树内所有闭包均可见
    raw = raw
        .replace("II[F][1]", &format!("(J)[{}][F]", jo))
        .replace("II[F][2]", &format!("(J)[{}][F]", ja))
        .replace("II[F][3]", &format!("(J)[{}][F]", jb))
        .replace("II[F][4]", &format!("(J)[{}][F]", jc))
        .replace("II[F]", &format!("({{(J)[{0}][F],(J)[{1}][F],(J)[{2}][F],(J)[{3}][F]}})", jo, ja, jb, jc))
        .replace("I4[1]", "op")
        .replace("I4[2]", "inst_A")
        .replace("I4[3]", "inst_B")
        .replace("I4[4]", "inst_C")
        .replace("I4", "(op, inst_A, inst_B, inst_C)");

    if raw.trim_start().starts_with("if op") {
        raw = raw.replacen("if op", "elseif op", 1);
    }

    // 拆分 handlers_list（与 Generator 同一拆分逻辑；条件为十进制值可解析）
    let mut handlers_list: Vec<(u32, String)> = Vec::new();
    let mut remaining = raw.as_str();
    let mut current_ops: Vec<u32> = Vec::new();
    let mut current_code = String::new();
    while let Some(idx) = remaining.find("elseif op") {
        let before = &remaining[..idx];
        if !current_ops.is_empty() {
            current_code.push_str(before);
            let code_str = current_code.trim().to_string();
            for &op in &current_ops {
                handlers_list.push((op, code_str.clone()));
            }
            current_code.clear();
        }
        remaining = &remaining[idx + 9..];
        if let Some(then_idx) = remaining.find("then") {
            let ops: Vec<u32> = remaining[..then_idx]
                .split(|c: char| !c.is_numeric())
                .filter_map(|s| s.parse::<u32>().ok())
                .collect();
            if !ops.is_empty() {
                current_ops = ops;
                remaining = &remaining[then_idx + 4..];
            } else {
                current_code.push_str("elseif op");
                current_code.push_str(&remaining[..then_idx]);
                current_code.push_str("then");
                remaining = &remaining[then_idx + 4..];
            }
        }
    }
    if !current_ops.is_empty() {
        current_code.push_str(remaining);
        let code_str = current_code.trim().to_string();
        for &op in &current_ops {
            handlers_list.push((op, code_str.clone()));
        }
    }
    handlers_list.sort_by_key(|h| h.0);

    let mut rng = rng();
    let mut rng = GenRng::new(ls.seed);
    let _ = &mut rng;
    if handlers_list.is_empty() {
        return String::new();
    }
    let tree = build_opcode_tree(&handlers_list, 0, handlers_list.len() - 1, "op", &ls.keys, &mut rng);
    // 内层闭包引用外层流表：(Y)[F] → (u)[J]（Y/S/W/Z 是 FX 局部，闭包内不可见）
    tree
        .replace("(Y)[F]", &format!("(J)[{}][F]", ls.jslot("OPS")))
        .replace("(S)[F]", &format!("(J)[{}][F]", ls.jslot("AS")))
        .replace("(W)[F]", &format!("(J)[{}][F]", ls.jslot("BS")))
        .replace("(Z)[F]", &format!("(J)[{}][F]", ls.jslot("CS")))
}

/// FX 解释器全文
pub fn fx(ls: &LS) -> String {
    let mut r = rng();
    let tree = dispatch(ls);
    let loop_junk = junk::loop_junk(ls);
    let tc = ls.uslot("TC");
    let sel = ls.uslot("SELECT");
    let getfenv = ls.uslot("GETFENV");
    let unpack = ls.uslot("UNPACK");
    let pcall = ls.uslot("PCALL");
    let exp = ls.uslot("EXP");
    let typef = ls.uslot("TYPE");
    let errf = ls.uslot("ERROR");
    let matchf = ls.uslot("MATCH");
    let tostr = ls.uslot("TOSTRING");
    let j_ops = ls.jslot("OPS");
    let j_as = ls.jslot("AS");
    let j_bs = ls.jslot("BS");
    let j_cs = ls.jslot("CS");
    let j_lines = ls.jslot("LINES");
    let j_params = ls.jslot("PARAMS");
    let j_reg = ls.jslot("REGCNT");

    // 错误路径转义字面量（样例 §2.6：三种转义写法混用）
    let esc_string = naming::esc(&mut r, "string");
    let esc_pattern = naming::esc(&mut r, ":(%d+)[:\r\n]");
    let esc_prefix = naming::esc(&mut r, "Luraph Script:");
    let esc_internal = naming::esc(&mut r, "(internal)");
    let seven997 = naming::fmt_num(&mut r, 7997);
    let one = naming::num(1);
    let colon_sp = "\": \"";

    format!(
        "local function {n_fx}(J,u,upvals,...) local j=(J)[{j_reg}]; local Y=(J)[{j_ops}]; local S=(J)[{j_as}]; local W=(J)[{j_bs}]; local Z=(J)[{j_cs}]; local Ln=(J)[{j_lines}]; local a=(u)[{tc}](j); local SEL=(u)[{sel}]; local L=SEL('#',...); local npar=(J)[{j_params}]; local x,D=L-npar,{{SEL(npar+1,...)}}; local top=0; for ix=1,npar do a[ix-1]=SEL(ix,...) end; local q=(u)[{getfenv}](2); local unpack=(u)[{unpack}]; local zm=function(...) return {{n=SEL('#',...),...}} end; local F=1; local N,P,A,y=(u)[{pcall}](function() repeat local op=(Y)[F]; local inst_A=(S)[F]; local inst_B=(W)[F]; local inst_C=(Z)[F]; F+={one}; {loop_junk} {tree} until false; end); if not(N) then if (u)[{typef}](P)~={esc_string} then (u)[{errf}](P,0) elseif (u)[{matchf}](P,{esc_pattern}) then (u)[{errf}]({esc_prefix}..((Ln)[F] or {esc_internal})..{colon_sp}..(u)[{tostr}](P),0) else (u)[{errf}](P,0) end; return; end; if P then if y>{seven997} then return (u)[{exp}](a,A,y) elseif y==1 then return a[A] elseif y==0 then return else return unpack(a,A,A+y-1) end end; return; end; ",
        j_reg = j_reg, j_ops = j_ops, j_as = j_as, j_bs = j_bs, j_cs = j_cs,
        j_lines = j_lines, j_params = j_params, tc = tc, sel = sel, getfenv = getfenv,
        unpack = unpack, pcall = pcall, exp = exp, typef = typef, errf = errf,
        matchf = matchf, tostr = tostr, esc_string = esc_string, esc_pattern = esc_pattern,
        esc_prefix = esc_prefix, esc_internal = esc_internal, seven997 = seven997,
        colon_sp = colon_sp, one = one, loop_junk = loop_junk, tree = tree, n_fx = ls.n_fx
    )
}
