// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
//! Luraph 风格装配外壳（样例 §1 外壳形态）：
//! 输出顺序：注释头 → u 骨架(install_static) → 构建链 g2..g7(build_fns，含读取器/池/块构建器/
//! 运行时库/助手/DI) → 解密函数(decrypt_fn) → blob 装载(blob_assign，u[BLOB]=u[DEC](…)) →
//! 内建寄存器(builtin_reg) → 解释器 FX(interp::fx) → 工厂(u[FACT]=function(T)…) →
//! 尾码 `u[TAG]=1; return u[FACT](u)(…);`。
//! 所有文本一次性拼好；确定性：只依赖 seed 与输入。

use crate::rng::rng;
use crate::VM::LuraphStyle::{builders, decrypt, interp, naming};
use crate::VM::LuraphStyle::LS;

/// 注释头（品牌串变更须按用户规则 11 告知）
fn banner() -> String {
    "--Kryvex v2.2,by 1%@\n".to_string()
}

pub fn assemble(ls: &LS) -> String {
    let mut r = rng();
    let mut r = r;
    let u = &ls.n_u;

    let mut s = String::new();
    s.push_str(&banner());

    // ---- 静态段：u 骨架 + 引擎哨兵 + 9 大数密钥 + 两级子表键 + 数据容器 ----
    s.push_str(&builders::install_static(ls));
    s.push('\n');

    // ---- 构建链：g2(哨兵)/g3(bit32 引擎)/g4(读取器)/g5(池+块构建器)/g6(运行时库)/g9(助手)/g7(DI) ----
    s.push_str(&builders::build_fns(ls));

    // ---- 解密函数 + blob 装载（u[BLOB]=u[DEC]([==[LPH…]==])）----
    s.push_str(&decrypt::decrypt_fn(ls));
    s.push(' ');
    s.push_str(&decrypt::blob_assign(ls));
    s.push('\n');

    // ---- 内建寄存器表（50 内建名经 getfenv/getgenv 解析）----
    s.push_str(&builders::builtin_reg(ls));
    s.push('\n');

    // ---- 解释器 FX(J,u,upvals,…) ----
    s.push_str(&interp::fx(ls));
    s.push('\n');

    // ---- 工厂：u[FACT]=function(T) 状态机 + T[POOL]()/T[BCH]() 解码 + 返回入口闭包 ----
    s.push_str(&builders::factory(ls));
    s.push('\n');

    // ---- 尾码：u[TAG]=1; return u[FACT](u)(…); ----
    let tag = naming::fmt_num(&mut r, ls.tags[0]);
    let fact = &ls.n_f;
    s.push_str(&format!(
        "{}[{}]=1; return {}.{}({})(...); ",
        u, tag, u, fact, u
    ));
    s
}