// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
//! 副 VM 接入点（方案 §6 阶段 1.1–1.3）。
//!
//! 此前 `side_vm` 只被单元测试调用，产物里一行都没有（`impl_generator.rs` 零引用）。
//! 本模块把「分派器源码 + 一份字节码」编成一段可以放进产物 `parts` 的 Lua。
//!
//! ## 为什么先跑最小程序
//!
//! 方案 §6 阶段 1 要求先只执行 `PUSHI 42; RET`。理由是**失败现象无法区分**：
//! 接入点错、`Reshape` 改写、字节码错，全都表现为「luau 报 nil 索引」。
//! 先用一条已知答案的程序打通管线，剩下的差异才可能归因。
//!
//! ## 与主 VM 的隔离
//!
//! 分派器所有变量都是 `local`，不引用壳表字段、不引用主 VM 的任何表。
//! 它只拿一个常量池（本模块生成的字面量表）和 4 个 I/O 能力。

use crate::VM::VM_Backend::Generator::GenRng;
use crate::VM::VM_Backend::side_vm::interp::{build_dispatcher, OpCodes};
use crate::VM::VM_Backend::side_vm::isa::{Assembler, Op, OpMap};

/// 按 `Op::key()` 顺序把 [`OpMap`] 摊平成 [`OpCodes`]。
///
/// 这段映射在 `interp.rs` / `probe.rs` / `kx1_ir.rs` 的测试里各写过一份，
/// 产物侧必须与它们完全一致，否则分派分支会整体错位（表现为「调用 nil」）。
pub fn opcodes(map: &OpMap) -> OpCodes {
    let all = [
        Op::PushK(0), Op::PushI(0), Op::Pop, Op::Add, Op::Sub, Op::Mul, Op::Mod,
        Op::Band, Op::Bor, Op::Bxor, Op::Shl, Op::Shr, Op::NewTab, Op::GetTab,
        Op::SetTab, Op::Bnot, Op::Lrot, Op::Rrot, Op::Cntlz, Op::Cntrz, Op::Swap,
        Op::Rdb, Op::Wrb, Op::Chr, Op::Cat, Op::Store(0), Op::Load(0),
        Op::Jmp(0), Op::Jz(0), Op::Ret,
    ];
    let c: Vec<u8> = all.iter().map(|o| map.code_of(o)).collect();
    assert_eq!(c.len(), Op::COUNT, "指令表项数必须等于 Op::COUNT");
    OpCodes {
        pushk: c[0], pushi: c[1], pop: c[2], add: c[3], sub: c[4],
        mul: c[5], modulo: c[6], band: c[7], bor: c[8], bxor: c[9],
        shl: c[10], shr: c[11], newtab: c[12], gettab: c[13],
        settab: c[14], bnot: c[15], lrot: c[16], rrot: c[17],
        cntlz: c[18], cntrz: c[19], swap: c[20],
        rdb: c[21], wrb: c[22], chr: c[23],
        cat: c[24], store: c[25], load: c[26],
        jmp: c[27], jz: c[28], ret: c[29],
    }
}

/// 最小自检程序：`PUSHI 42; RET`。
///
/// 期望返回值就是 42。用于验证「字节码进产物 → 分派器执行 → 拿回值」这条链路。
pub fn selfcheck_program(map: &OpMap) -> Vec<u8> {
    let mut a = Assembler::new();
    a.emit(Op::PushI(42));
    a.emit(Op::Ret);
    a.encode(map)
}

/// 把字节码编成 Lua 十六进制字符串字面量（`"\\x.."` 形式不可靠，统一走 hex）。
fn hex_lit(code: &[u8]) -> String {
    code.iter().map(|b| format!("{:02x}", b)).collect()
}

/// 接入产物的整段 Lua。
///
/// 产出形如：
/// ```lua
/// local <hx>="...."
/// local <code>=<unhex>
/// <dispatcher 源码>
/// local <kst>={...}
/// local <io>={...}
/// local <ok>,<val>=pcall(<run>,<code>,<kst>,<io>)
/// <selfcheck 变量> = (<ok> and <val>) or nil
/// ```
///
/// **自检失败不 `error()`**：方案 §6 阶段 2.3 的硬约束是「错就是错，不写 error()」，
/// 这里沿用同一原则 —— 自检只是把值记进 `out_var`，后续逻辑自己决定怎么用。
/// 这样接入本身不会引入任何新的崩溃路径。
pub fn build_selfcheck_block(rng: &mut GenRng, map: &OpMap, out_var: &str) -> String {
    let codes = opcodes(map);
    let (fname, disp) = build_dispatcher(&codes, rng);
    let code = selfcheck_program(map);

    let v_hx = rng.name();
    let v_code = rng.name();
    let v_kst = rng.name();
    let v_io = rng.name();
    let v_ok = rng.name();
    let v_val = rng.name();
    let v_buf = rng.name();
    let v_i = rng.name();

    // 常量池留空表占位：本程序只用 PushI，不取常量。
    // 但分派器里 `PushK` 分支会索引 kst，留一个空表比留 nil 安全。
    format!(
        "local {hx}=[==[{hex}]==]; local {code}={unhex};\n\
         {disp}\n\
         local {kst}={{}}; local {io}={{{buf},{buf},{buf},{buf}}};\n\
         local {ok},{val}=pcall({fn},{code},{kst},{io});\n\
         {out}=({ok} and type({val})==\"number\") and {val} or nil;\n",
        hx = v_hx,
        hex = hex_lit(&code),
        code = v_code,
        unhex = format!(
            "(function(h) local {b}={{}} for {i}=1,#h,2 do {b}[#{b}+1]=string.char(tonumber(string.sub(h,{i},{i}+1),16)) end return table.concat({b}) end)({hx})",
            b = v_buf, i = v_i, hx = v_hx
        ),
        disp = disp,
        kst = v_kst,
        io = v_io,
        buf = "function() return 0 end",
        ok = v_ok,
        val = v_val,
        fn = fname,
        out = out_var,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::process::Command;

    fn run_lua(tag: &str, script: &str) -> (bool, String, String) {
        let luau = concat!(env!("CARGO_MANIFEST_DIR"), "/toolchains/bin/luau");
        let dir = std::env::temp_dir().join("kryx_side_vm_emit");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(format!("{}.lua", tag));
        let mut f = std::fs::File::create(&path).unwrap();
        f.write_all(script.as_bytes()).unwrap();
        drop(f);
        let out = Command::new(luau).arg(&path).output().expect("运行 luau 失败");
        (
            out.status.success(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    }

    /// 自检块在真实 luau 里跑得出 42。
    #[test]
    fn selfcheck_block_returns_42() {
        let mut rng = GenRng::new(0);
        let map = OpMap::random(&mut rng);
        let block = build_selfcheck_block(&mut rng, &map, "res");
        let script = format!(
            "local function hex(h) local b={{}} for i=1,#h,2 do b[#b+1]=string.char(tonumber(h:sub(i,i+1),16)) end return table.concat(b) end\n\
             local res\n{block}\nprint('R', tostring(res))\n"
        );
        let (ok, out, err) = run_lua("selfcheck", &script);
        assert!(ok, "luau 失败:\n{}\n{}", out, err);
        assert!(
            out.contains("R\t42") || out.contains("R 42"),
            "自检值不是 42，实际输出:\n{}", out
        );
    }
}
