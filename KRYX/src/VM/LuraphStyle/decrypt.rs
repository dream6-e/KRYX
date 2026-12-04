// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
//! Luraph 风格解密与读取器的 Lua 文本生成（样例 §3.1–3.5 / §5.3 复刻）：
//! - 解密函数：'z' 噪声 gsub 展开 → 5 字符组 base-85（权重 52200625/614125/7225/85/1，
//!   减 33 偏置）→ 组记忆化（十进制/hex 键混用）→ buffer.create((Z/5)*4) + writeu32，
//!   for j=5,Z,5 循环内重写循环变量（样例原形态，Lua 数值 for 内部拷贝故安全）
//! - 读取器族：readu8/readu16/readu32/readf64 + 游标推进（+1/+2/+4/+8）+ 2^31 回绕 +
//!   长度前缀串读 + LEB128（repeat/until、2^shift 累加、b>127 and b-128 or b 形态）
//! - 偏置读取器按流烘焙（每文件 3 个不同偏置，样例 §3.3：读取后减偏置）

use crate::rng::rng;
use crate::VM::LuraphStyle::naming;
use crate::VM::LuraphStyle::LS;

pub fn uf(ls: &LS, role: &str) -> String {
    format!("{}[{}]", ls.n_u, ls.uslot(role))
}

/// 解密函数（与样例 3.lua u[0x27] 同构）
pub fn decrypt_fn(ls: &LS) -> String {
    let mut r = rng();
    let mut r = r;
    let u = ls.n_u.clone();
    let gsub = format!("{}[{}]", ls.n_u, ls.uslot("GSUB"));
    let sub = format!("{}[{}]", ls.n_u, ls.uslot("SUB"));
    let sbyte = format!("{}[{}]", ls.n_u, ls.uslot("SBYTE"));
    let bcreate = format!("{}[{}]", ls.n_u, ls.uslot("BCREATE"));
    let wu32 = format!("{}[{}]", ls.n_u, ls.uslot("WU32"));
    let dec = ls.uslot("DEC");
    // 模式 '\u{7A}'（='z'）与替换 "\!\z!!\33!"（求值 = 5 个 '!'，即一个全零 base85 组）
    let pat = if r.random_bool(0.5) { "\\u{7A}" } else { "\\122" };
    let rep = "\\!\\z!!\\33!";
    let w85 = naming::fmt_num(&mut r, 85);
    let w7225 = naming::fmt_num(&mut r, 7225);
    let w614125 = naming::fmt_num(&mut r, 614125);
    let w52200625 = naming::fmt_num(&mut r, 52200625);
    let w33a = naming::fmt_num(&mut r, 33);
    let w33b = naming::fmt_num(&mut r, 33);
    let w33c = naming::fmt_num(&mut r, 33);
    let w33d = naming::fmt_num(&mut r, 33);
    let w33e = naming::fmt_num(&mut r, 33);
    let four = naming::fmt_num(&mut r, 4);
    let five = naming::fmt_num(&mut r, 5);
    format!(
        "{u}[{dec}]=function(p) \
p={gsub}(p,\"{pat}\",\"{rep}\"); \
local h,J,Z={{}},0,(#p-{four}); \
local b={bcreate}((Z/{five})*{four}); \
for j=5,Z,{five} do \
local Z={sub}(p,j,j+{four}); \
j=h[Z]; \
if not j then \
local c1,c2,c3,c4,c5={sbyte}(Z,1,{five}); \
local z=((c1-{w33a})+(c2-{w33b})*{w85}+(c3-{w33c})*{w7225}+(c4-{w33d})*{w614125}+(c5-{w33e})*{w52200625}); \
j=z; h[Z]=j; \
end \
({wu32})(b,J,j); \
J+={four}; \
end; \
return b; end; ",
        u = u, dec = dec, gsub = gsub, pat = pat, rep = rep, four = four, five = five,
        bcreate = bcreate, sub = sub, sbyte = sbyte, wu32 = wu32,
        w85 = w85, w7225 = w7225, w614125 = w614125, w52200625 = w52200625,
        w33a = w33a, w33b = w33b, w33c = w33c, w33d = w33d, w33e = w33e
    )
}

/// blob 装载（factory 内）：`u[DECRES]=u[DEC]([==[LPH…]==]);`（样例 (u)[0X28]=u[0X27](blob) 同构）
pub fn blob_assign(ls: &LS) -> String {
    let dec = ls.uslot("DEC");
    let blob = ls.uslot("BLOB");
    format!("{}[{}]={}[{}]({}); ", ls.n_u, blob, ls.n_u, dec, ls.blob.text)
}

/// 读取器族安装（游标 0 基；样例 §5.3 读游标体系 u[41]/u[0x2d]/u[0x2e]/u[48]/u[57]）
pub fn readers(ls: &LS) -> String {
    let mut r = rng();
    let mut r = r;
    let cur_role = format!("w[{}]", ls.uslot("CUR"));
    let gsub = format!("w[{}]", ls.uslot("GSUB"));
    let charf = format!("w[{}]", ls.uslot("CHAR"));
    let concat = format!("w[{}]", ls.uslot("CONCAT"));
    let r1 = format!("w[{}]", ls.uslot("R1"));
    let r4 = format!("w[{}]", ls.uslot("R4"));
    let r8 = format!("w[{}]", ls.uslot("R8"));
    let rstr = format!("w[{}]", ls.uslot("RSTR"));
    let rvar = format!("w[{}]", ls.uslot("RVAR"));
    let ub = format!("w[{}]", ls.uslot("UB"));
    let sb = format!("w[{}]", ls.uslot("SB"));
    let ubc = format!("w[{}]", ls.uslot("UBC"));
    let sbc = format!("w[{}]", ls.uslot("SBC"));
    let uba = format!("w[{}]", ls.uslot("UBA"));
    let sba = format!("w[{}]", ls.uslot("SBA"));
    let blob = format!("w[{}]", ls.uslot("BLOB"));
    let bu8 = format!("w[{}]", ls.uslot("BU8"));
    let bu32 = format!("w[{}]", ls.uslot("BU32"));
    let bias_a = naming::fmt_num(&mut r, ls.biases[0]);
    let bias_b = naming::fmt_num(&mut r, ls.biases[1]);
    let bias_c = naming::fmt_num(&mut r, ls.biases[2]);
    let one = naming::fmt_num(&mut r, 1);
    let four = naming::fmt_num(&mut r, 4);
    let zero = naming::fmt_num(&mut r, 0);
    let hundred28 = naming::fmt_num(&mut r, 128);
    let seven = naming::fmt_num(&mut r, 7);
    let body = format!(
        "{gsub}=string.gsub; {charf}=string.char; {concat}=table.concat; {cur}={zero}; {r1}=function() local v={bu8}({blob},{cur}); {cur}+={one}; return v; end; {r4}=function() local v={bu32}({blob},{cur}); {cur}+={four}; return v; end; {r8}=function() local v1,v2=({r4})(),({r4})(); return v1+v2*2^32; end; {rstr}=function(n) local t={{}}; local i=0; while i<n do t[i+1]={charf}({r1}()); i+={one}; end; return {concat}(t); end; {rvar}=function() local res,shift,b=0,0,0; repeat b={r1}(); res+=((b>={hundred28} and b-{hundred28} or b)*2^shift); shift+={seven}; until b<{hundred28}; return res; end; {ub}=function() return ({rvar})()-({bias_b}); end; {sb}=function() local x=({rvar})()-({bias_b}); local s=x%2; if s==0 then return x/2 else return -(x+1)/2 end; end; {ubc}=function() return ({rvar})()-({bias_c}); end; {sbc}=function() local x=({rvar})()-({bias_c}); local s=x%2; if s==0 then return x/2 else return -(x+1)/2 end; end; {uba}=function() return ({rvar})()-({bias_a}); end; {sba}=function() local x=({rvar})()-({bias_a}); local s=x%2; if s==0 then return x/2 else return -(x+1)/2 end; end; ",
        gsub = gsub, charf = charf, concat = concat, cur = cur_role, zero = zero,
        r1 = r1, r4 = r4, r8 = r8, rstr = rstr, rvar = rvar, ub = ub, sb = sb,
        ubc = ubc, sbc = sbc, uba = uba, sba = sba, blob = blob, bu8 = bu8,
        bu32 = bu32, bias_a = bias_a, bias_b = bias_b, bias_c = bias_c,
        one = one, four = four, hundred28 = hundred28, seven = seven
    );
    body
}
