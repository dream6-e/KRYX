// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
//! Luraph 风格构建链与工厂（样例 §7.1-2/3/4 复刻）：
//! - 生成文本零新局部名：一切状态经 u 槽（样例 g2..g9/g4/g7 链式构建同机理）
//! - install_static：u 骨架 + 引擎表哨兵组 + 密钥哨兵（add/bxor/band/rshift 两级）
//! - build_fns：g2(哨兵组)/g3(bit32 引擎)/g4(读取器族)/g5(数据段解码+块构建器)/
//!   g6(运行时库)/g7(DI 注入+工厂注册)/g9(池+块构建器+助手)
//! - factory：`local FX=function(w) … while true do if w[TAG] then break … end end;
//!   return u[FACT](m,w)` 状态机形态（魔数标签 + 记忆化分支，样例 J/T 工厂同构）

use crate::rng::rng;
use crate::VM::LuraphStyle::{decrypt, naming};
use crate::VM::LuraphStyle::LS;

/// 链式构建函数名（样例 g2..g9/g4/g7 同规模）
pub struct BuildNames {
    pub g2: String,
    pub g3: String,
    pub g4: String,
    pub g5: String,
    pub g6: String,
    pub g7: String,
    pub g9: String,
}

pub fn chain_names(r: &mut crate::rng::StdRng, ls: &LS) -> BuildNames {
    let mut np = naming::NamePool::with_block(&["g2", "g3", "g4", "g5", "g6", "g7", "g9"]);
    let g2 = np.next();
    let g3 = np.next();
    let g4 = np.next();
    let g5 = np.next();
    let g6 = np.next();
    let g7 = np.next();
    let g9 = np.next();
    let _ = ls;
    BuildNames { g2, g3, g4, g5, g6, g7, g9 }
}

/// 静态安装：u 骨架 + 引擎表 + 9 大数密钥哨兵 + 两级子表键 + 数据容器
pub fn install_static(ls: &LS) -> String {
    let mut r = rng();
    let mut r = r;
    let u = &ls.n_u;
    let zero = naming::num(0);

    let e6 = ls.uslot("ENGINE");
    let mut out = String::new();
    out.push_str(&format!("{} = {{}}; ", u));

    // 9 个大数密钥哨兵（样例 w.z={9 大数} 同规模）
    for t in ls.keytab.iter() {
        out.push_str(&format!(
            "{}[{}]={}; ",
            u,
            naming::fmt_num(&mut r, *t as i64),
            naming::fmt_num(&mut r, (*t as i64) ^ ls.seed as i64)
        ));
    }
    // 引擎表两级子表（不透明谓词/数字混淆用；与旧管线 Control_flow 同契约：
    // ENGINE[g1][key_bx/key_add/key_ba] 与 ENGINE[g2][key_ba2/key_bs2] 均为函数；
    // bit32 族经 (u)[eslot] 惰性引用，由 g3/BR 在安装段之后填充）
    let g1 = naming::fmt_num(&mut r, ls.e_grp1 as i64);
    let g2 = naming::fmt_num(&mut r, ls.e_grp2 as i64);
    let e_bx = ls.eslot("EBXOR");
    let e_ba = ls.eslot("EBAND");
    let e_rs = ls.eslot("ERSHIFT");
    let k_bx = naming::fmt_num(&mut r, ls.keys.key_bx as i64);
    let k_add = naming::fmt_num(&mut r, ls.keys.key_add as i64);
    let k_ba = naming::fmt_num(&mut r, ls.keys.key_ba as i64);
    let k_ba2 = naming::fmt_num(&mut r, ls.keys.key_ba2 as i64);
    let k_bs2 = naming::fmt_num(&mut r, ls.keys.key_bs2 as i64);
    out.push_str(&format!(
        "{}[{}]={{}}; {}[{}][{}]={{}}; {}[{}][{}]={{}}; {}[{}][{}][{}]=function(a,b) return (u)[{}] (a,b) end; {}[{}][{}][{}]=function(a,b) return a+b end; {}[{}][{}][{}]=function(a,b) return (u)[{}] (a,b) end; {}[{}][{}][{}]=function(a) return (u)[{}] (a,2^32-1) end; {}[{}][{}][{}]=function(a) return (u)[{}] (a,1) end; ",
        u, e6,
        u, e6, g1,
        u, e6, g2,
        u, e6, g1, k_bx, e_bx,
        u, e6, g1, k_add,
        u, e6, g1, k_ba, e_ba,
        u, e6, g2, k_ba2, e_ba,
        u, e6, g2, k_bs2, e_rs
    ));
    // 数据容器（缓存/字符串池/数字池/记录/内建寄存器）一律空表；游标/计数为 0
    out.push_str(&format!(
        "{}[{}]={{}}; {}[{}]={{}}; {}[{}]={{}}; {}[{}]={{}}; {}[{}]={{}}; {}[{}]={}; {}[{}]={}; ",
        u, ls.uslot("CACHE"),
        u, ls.uslot("SP"),
        u, ls.uslot("NP"),
        u, ls.uslot("REC"),
        u, ls.uslot("BREG"),
        u, ls.uslot("CUR"), zero,
        u, ls.uslot("VCNT"), zero
    ));
    out.push_str(&format!("{}[{}]={}; ", u, ls.uslot("SENT"), zero));
    out
}

/// 数据段解码（样例 g5 同构：长度前缀串流 + 数字流 + 常数 %4 缓存 + 递归块树）
/// 所有构建器体内一律 `w[裸槽]`（w 为传入的运行表，即全局 u）
pub fn build_fns(ls: &LS) -> String {
    let mut r = rng();
    let mut r = r;
    let ub = ls.uslot("UB");
    let sb = ls.uslot("SB");
    let ubc = ls.uslot("UBC");
    let sbc = ls.uslot("SBC");
    let uba = ls.uslot("UBA");
    let rvar = ls.uslot("RVAR");
    let r1 = ls.uslot("R1");
    let r8 = ls.uslot("R8");
    let _ = &r8;
    let rstr = ls.uslot("RSTR");
    let sp = ls.uslot("SP");
    let np = ls.uslot("NP");
    let cache = ls.uslot("CACHE");
    let bch = ls.uslot("BCH");
    let pool = ls.uslot("POOL");
    let one = naming::num(1);

    let bn = chain_names(&mut r, ls);
    let mut s = String::new();

    // ---- g2：密钥哨兵组安装 ----
    let e6 = ls.uslot("ENGINE");
    let mut g2_body = String::new();
    for (i, t) in ls.keytab.iter().enumerate() {
        let v = (*t as i64) ^ ls.seed as i64 ^ (i as i64);
        g2_body.push_str(&format!(
            "w[{}][{}]={}; ",
            e6,
            naming::fmt_num(&mut r, *t as i64),
            naming::fmt_num(&mut r, v)
        ));
    }
    s.push_str(&format!(
        "function {g2}(w) {body}end; {g2}(u); \n",
        g2 = bn.g2, body = g2_body
    ));

    // ---- g3：bit32 引擎族 + string.unpack ----
    let mut g3_body = String::new();
    let fam: [(&str, &str); 11] = [
        ("EBOR", "bit32.bor"), ("EBAND", "bit32.band"), ("EBXOR", "bit32.bxor"),
        ("EBNOT", "bit32.bnot"), ("ELSHIFT", "bit32.lshift"), ("ERSHIFT", "bit32.rshift"),
        ("ELROT", "bit32.lrotate"), ("ERROT", "bit32.rrotate"), ("ECLZ", "bit32.countlz"),
        ("ECRZ", "bit32.countrz"), ("EUNPACK", "string.unpack"),
    ];
    for (role, expr) in fam.iter() {
        g3_body.push_str(&format!("w[{}][{}]={}; ", e6, ls.eslot(role), expr));
    }
    s.push_str(&format!(
        "function {g3}(w) {body}end; {g3}(u); \n",
        g3 = bn.g3, body = g3_body
    ));

    // ---- g4：读取器族 ----
    s.push_str(&format!(
        "function {g4}(w) {body}end; {g4}(u); \n",
        g4 = bn.g4, body = decrypt::readers(ls)
    ));

    // ---- g5：数据段解码（池 + 块构建器递归；输出字段用数值 jslot 键，供 FX 读取）----
    let j_ops = ls.jslot("OPS");
    let j_as = ls.jslot("AS");
    let j_bs = ls.jslot("BS");
    let j_cs = ls.jslot("CS");
    let j_lines = ls.jslot("LINES");
    let j_consts = ls.jslot("CONSTS");
    let j_protos = ls.jslot("PROTOS");
    let j_params = ls.jslot("PARAMS");
    let j_reg = ls.jslot("REGCNT");
    let g5_body = format!(
        "w[{pool}]=function() \
local P=w[{sp}] or {{}}; \
local D1=w[{uba}](); \
for i=1,D1 do local L=w[{uba}](); P[i]=w[{rstr}](L) end; \
w[{sp}]=P; \
local N=w[{np}] or {{}}; \
local D2=w[{uba}](); \
for i=1,D2 do local L2=w[{uba}](); N[i]=tonumber(w[{rstr}](L2)) end; \
w[{np}]=N; \
end; \
w[{bch}]=function() local c={{}}; local i,k,nx; \
nx=w[{ubc}](); \
c.name=w[{sp}][nx+{one}]; \
c.ld=w[{sbc}](); c.lld=w[{sbc}](); \
c.nups=w[{rvar}](); c.numparams=w[{rvar}](); c.isvararg=w[{r1}](); c.maxstack=w[{rvar}](); \
c[{j_params}]=c.numparams; c[{j_reg}]=c.maxstack; \
nx=w[{ub}](); \
local A1,B1,C1,K1,E1={{}},{{}},{{}},{{}},{{}}; \
for i=1,nx do A1[i]=w[{r1}](); B1[i]=w[{ub}](); C1[i]=w[{sb}](); K1[i]=w[{sb}]() end; \
for i=1,nx do E1[i]=w[{sbc}]() end; \
c[{j_ops}]=A1; c[{j_as}]=B1; c[{j_bs}]=C1; c[{j_cs}]=K1; c[{j_lines}]=E1; \
nx=w[{rvar}](); \
local K2=w[{cache}] or {{}}; \
local CC={{}}; \
for i=1,nx do local M=w[{rvar}](); k=M%4; local V=K2[M]; \
if k==0 then V=nil elseif V==nil then \
if k==1 then V=w[{r1}]() else \
if k==2 then V=w[{np}][w[{rvar}]()+{one}] else V=w[{sp}][w[{rvar}]()+{one}] end end; \
K2[M]=V; end; \
CC[i]=V; end; \
c[{j_consts}]=CC; \
w[{cache}]=K2; \
nx=w[{ubc}](); \
local PP={{}}; \
for i=1,nx do PP[i]=w[{bch}]() end; \
c[{j_protos}]=PP; \
return c end; \
",
        sp = sp, np = np, cache = cache, bch = bch, uba = uba, rstr = rstr,
        ub = ub, ubc = ubc, sbc = sbc, rvar = rvar, r1 = r1, sb = sb, one = one, pool = pool,
        j_ops = j_ops, j_as = j_as, j_bs = j_bs, j_cs = j_cs, j_lines = j_lines,
        j_consts = j_consts, j_protos = j_protos, j_params = j_params, j_reg = j_reg
    );
    s.push_str(&format!(
        "function {g5}(w) {body}end; {g5}(u); \n",
        g5 = bn.g5, body = g5_body
    ));

    // ---- g6：运行时库槽 ----
    let mut g6_body = String::new();
    let roles = [
        ("SELECT", "select"), ("SUB", "string.sub"), ("GSUB", "string.gsub"),
        ("SBYTE", "string.byte"), ("CHAR", "string.char"), ("MATCH", "string.match"),
        ("UNPACK", "table.unpack"), ("BCREATE", "buffer.create"), ("WU32", "buffer.writeu32"),
        ("BU8", "buffer.readu8"), ("BU16", "buffer.readu16"), ("BU32", "buffer.readu32"),
        ("BF64", "buffer.readf64"), ("TYPE", "type"), ("ERROR", "error"),
        ("TOSTRING", "tostring"), ("TC", "table.create"), ("GETFENV", "getfenv"),
        ("SETFENV", "setfenv"), ("PCALL", "pcall"),
    ];
    for (role, expr) in roles.iter() {
        g6_body.push_str(&format!("w[{}]={}; ", ls.uslot(role), expr));
    }
    s.push_str(&format!(
        "function {g6}(w) {body}end; {g6}(u); \n",
        g6 = bn.g6, body = g6_body
    ));

    // ---- g9：展开器 + 心跳 + nil 陷阱 + 变参计数 ----
    let exp = ls.uslot("EXP");
    let heart = naming::ident(&mut r); // 心跳局部函数名（标识符，不能用数字槽）
    let niltrap = ls.uslot("NILTRAP");
    let vcnt = ls.uslot("VCNT");
    let seven997 = naming::fmt_num(&mut r, 7997);
    let hb1 = naming::fmt_num(&mut r, ls.hb[0] as i64);
    let hb2 = naming::fmt_num(&mut r, ls.hb[1] as i64);
    let rd_n = 1 + r.below(24) as i64;
    let rounds = naming::fmt_num(&mut r, rd_n);
    let g9_body = format!(
        "w[{exp}]=function(t,i,n) if n>{s7} then local acc={{}}; local k=0; while k<n do k+=1; acc[k]=t[i+k-1] end; return table.unpack(acc,1,n) else return table.unpack(t,i,i+n-1) end end; \
local function {hb}() local R={h1}; local y={h2}; local c=0; while c<{rd} do R=(R*y)%2^24; c+=1 end; return R end; \
{hb}(); \
w[{nt}]=nil; \
w[{vc}]=function(...) return select('#',...) end; \
",
        exp = exp, s7 = seven997, hb = heart, h1 = hb1, h2 = hb2, rd = rounds,
        nt = niltrap, vc = vcnt
    );
    s.push_str(&format!(
        "function {g9}(w) {body}end; {g9}(u); \n",
        g9 = bn.g9, body = g9_body
    ));

    // ---- g7：DI 注入（引擎表）+ 工厂注册（u 槽）----
    let fn_ident = ls.n_fx.clone();
    let fact = ls.uslot("FACT");
    let g7_body = format!(
        "w[{}][{}]=error; w[{}][{}]=pcall; w[{}][{}]=getfenv; w[{}][{}]=setfenv; \
w[{}]={fn}; \
",
        e6, ls.eslot("EDI_ERR"), e6, ls.eslot("EDI_PCALL"),
        e6, ls.eslot("EDI_GETFENV"), e6, ls.eslot("EDI_SETFENV"),
        fact, fn = fn_ident
    );
    s.push_str(&format!(
        "function {g7}(w) {body}end; {g7}(u); \n",
        g7 = bn.g7, body = g7_body
    ));
    let _ = ub;
    s
}

/// 工厂（样例 §5.5 J/T 工厂：状态机 while + 解码主块 + 返回入口闭包）
/// T 为运行表（全局 u）；返回 `function(...) return FX(D,T,nil,...) end`
pub fn factory(ls: &LS) -> String {
    let mut r = rng();
    let mut r = r;
    let tag = naming::fmt_num(&mut r, ls.tags[0]);
    let tag2 = naming::fmt_num(&mut r, ls.tags[1]);
    let sent = ls.uslot("SENT");
    let memo = ls.memo(0);
    let bch = ls.uslot("BCH");
    let pool = ls.uslot("POOL");
    let xfact = ls.n_f.clone();

    format!(
        "u.{xfact}=function(T) \
local m={{}}; \
while true do \
if T[{tag}] then break end; \
if not(m[{memo}]) then m[{memo}]=1; if T[{sent}]=={tag2} then m[{memo}]=2 end end; \
end; \
T[{pool}](); \
local D=T[{bch}](); \
return function(...) return {n_fx}(D,T,nil,...) end; \
end; ",
        xfact = xfact, tag = tag, tag2 = tag2, sent = sent, memo = memo, bch = bch, pool = pool, n_fx = ls.n_fx
    )
}

/// BUILTIN 寄存器表安装（50 内建名；旧管线同语义，经 getfenv/getgenv 解析）
pub fn builtin_reg(ls: &LS) -> String {
    let mut r = rng();
    let mut r = r;
    let breg = ls.uslot("BREG");
    let breg_tbl = format!("({})[{}]", ls.n_u, breg);
    let names = crate::VM::Opcodes::builtins::BUILTIN_NAMES;
    let mut out = String::new();
    out.push_str(&format!("local bev=({})[{}]() or {{}}; ", ls.n_u, ls.uslot("GETFENV")));
    for (i, name) in names.iter().enumerate() {
        let slot = ls.slot_perm[i] + 1;
        let ename = naming::esc(&mut r, name);
        out.push_str(&format!(
            "{}[{}]=bev[{}]; if {}[{}]==nil and getgenv then {}[{}]=getgenv()[{}] end; ",
            breg_tbl, slot, ename, breg_tbl, slot, breg_tbl, slot, ename
        ));
    }
    out
}