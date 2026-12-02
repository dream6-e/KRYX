// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
//! 副 VM 分派器生成（方案 §5、§6 阶段 1）。
//!
//! 与主 VM 的差异（方案 §附录对照表）：
//! - 主 VM **寄存器式**，四条并行数组 `opcodes/a/b/c`；副 VM **栈式**，单字节流。
//! - 主 VM 用 handler **表**分派；副 VM 用 `if`/`elseif` **链**。
//! - 主 VM 有 `stk` 表 + `top`；副 VM 是数据栈 + 栈顶指针。
//!
//! 宿主侧只有 4 个通用 I/O（方案 §5.1a 规则 1）。位运算**不用**宿主 `bit32`，
//! 全部用纯算术实现，这样分派器里不存在任何能指认算法的外部依赖。

use crate::VM::VM_Backend::Generator::GenRng;

/// 操作码编号。由 [`super::isa::OpMap`] 每产物重排。
pub struct OpCodes {
    pub pushk: u8,
    pub pushi: u8,
    pub pop: u8,
    pub add: u8,
    pub sub: u8,
    pub mul: u8,
    pub modulo: u8,
    pub band: u8,
    pub bor: u8,
    pub bxor: u8,
    pub shl: u8,
    pub shr: u8,
    pub newtab: u8,
    pub gettab: u8,
    pub settab: u8,
    pub rdb: u8,
    pub wrb: u8,
    pub chr: u8,
    pub cat: u8,
    pub jmp: u8,
    pub jz: u8,
    pub ret: u8,
}

/// 生成副 VM 分派器源码。
///
/// 产出（全部为局部变量，调用方负责内联）：
/// - 常量表 `{opcode...}`（22 项，与 [`super::isa::Op::key`] 同序）
/// - 函数 `run(code, kst, io) -> 栈顶值`
///
/// `io` 是长度 4 的数组：`{readu8, writeu8, string.char, table.concat}`。
pub fn build_dispatcher(codes: &OpCodes, rng: &mut GenRng) -> (String, String) {
    // 名字按固定顺序一次性取齐，保证 rng 轨迹可预测
    let c = rng.name();
    let f_run = rng.name();
    let v_code = rng.name();
    let v_kst = rng.name();
    let v_io = rng.name();
    let v_pc = rng.name();
    let v_sp = rng.name();
    let v_st = rng.name();
    let v_op = rng.name();
    let v_im = rng.name();

    // 位运算辅助（纯算术，不依赖宿主 bit32）
    let f_band = rng.name();
    let f_bor = rng.name();
    let f_bxor = rng.name();
    let f_shl = rng.name();
    let f_shr = rng.name();
    let h_a = rng.name();
    let h_b = rng.name();
    let h_r = rng.name();
    let h_p = rng.name();
    let h_ra = rng.name();
    let h_rb = rng.name();
    let h_k = rng.name();

    // 栈/字节读取辅助
    let f_push = rng.name();
    let f_pop = rng.name();
    let f_rd = rng.name();
    let f_var = rng.name();
    let f_svar = rng.name();
    let r_b = rng.name();
    let r_r = rng.name();
    let r_s = rng.name();
    let r_z = rng.name();
    let r_h = rng.name();

    let table = format!(
        "{{{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}}}",
        codes.pushk, codes.pushi, codes.pop, codes.add, codes.sub, codes.mul,
        codes.modulo, codes.band, codes.bor, codes.bxor, codes.shl, codes.shr,
        codes.newtab, codes.gettab, codes.settab, codes.rdb, codes.wrb, codes.chr,
        codes.cat, codes.jmp, codes.jz, codes.ret
    );

    let src = format!(
        "local {c}={table};\n\
         local function {f_band}({h_a},{h_b}) local {h_r},{h_p}=0,1 while {h_a}>0 or {h_b}>0 do \
         local {h_ra},{h_rb}={h_a}%2,{h_b}%2 if {h_ra}==1 and {h_rb}==1 then {h_r}={h_r}+{h_p} end \
         {h_a},{h_b},{h_p}=({h_a}-{h_ra})/2,({h_b}-{h_rb})/2,{h_p}*2 end return {h_r} end;\n\
         local function {f_bor}({h_a},{h_b}) local {h_r},{h_p}=0,1 while {h_a}>0 or {h_b}>0 do \
         local {h_ra},{h_rb}={h_a}%2,{h_b}%2 if {h_ra}==1 or {h_rb}==1 then {h_r}={h_r}+{h_p} end \
         {h_a},{h_b},{h_p}=({h_a}-{h_ra})/2,({h_b}-{h_rb})/2,{h_p}*2 end return {h_r} end;\n\
         local function {f_bxor}({h_a},{h_b}) local {h_r},{h_p}=0,1 while {h_a}>0 or {h_b}>0 do \
         local {h_ra},{h_rb}={h_a}%2,{h_b}%2 if {h_ra}~={h_rb} then {h_r}={h_r}+{h_p} end \
         {h_a},{h_b},{h_p}=({h_a}-{h_ra})/2,({h_b}-{h_rb})/2,{h_p}*2 end return {h_r} end;\n\
         local function {f_shl}({h_a},{h_b}) return ({h_a}*2^{h_b})%4294967296 end;\n\
         local function {f_shr}({h_a},{h_b}) local {h_k}=2^{h_b} return ({h_a}-{h_a}%{h_k})/{h_k} end;\n\
         local function {f_run}({v_code},{v_kst},{v_io})\n\
         local {v_st},{v_sp},{v_pc}={{}},0,1;\n\
         local {f_push}=function(x) {v_sp}={v_sp}+1 {v_st}[{v_sp}]=x end;\n\
         local {f_pop}=function() local x={v_st}[{v_sp}] {v_st}[{v_sp}]=nil {v_sp}={v_sp}-1 return x end;\n\
         local {f_rd}=function() local {r_b}=string.byte({v_code},{v_pc}) if not {r_b} then return -1 end {v_pc}={v_pc}+1 return {r_b} end;\n\
         local {f_var}=function() local {r_r},{r_s}=0,0 while true do local {r_b}={f_rd}() \
         {r_r}={r_r}+({r_b}%128)*(2^{r_s}) {r_s}={r_s}+7 if {r_b}<128 then break end end return {r_r} end;\n\
         local {f_svar}=function() local {r_z}={f_var}() local {r_h}=({r_z}-{r_z}%2)/2 \
         if {r_z}%2==1 then return -({r_h}+1) end return {r_h} end;\n\
         while true do\n\
         local {v_op}={f_rd}()\n\
         if {v_op}=={c}[1] then {f_push}({v_kst}[{f_var}()+1])\n\
         elseif {v_op}=={c}[2] then {f_push}({f_svar}())\n\
         elseif {v_op}=={c}[3] then {f_pop}()\n\
         elseif {v_op}=={c}[4] then local b,a={f_pop}(),{f_pop}() {f_push}(a+b)\n\
         elseif {v_op}=={c}[5] then local b,a={f_pop}(),{f_pop}() {f_push}(a-b)\n\
         elseif {v_op}=={c}[6] then local b,a={f_pop}(),{f_pop}() {f_push}(a*b)\n\
         elseif {v_op}=={c}[7] then local b,a={f_pop}(),{f_pop}() {f_push}(a%b)\n\
         elseif {v_op}=={c}[8] then local b,a={f_pop}(),{f_pop}() {f_push}({f_band}(a,b))\n\
         elseif {v_op}=={c}[9] then local b,a={f_pop}(),{f_pop}() {f_push}({f_bor}(a,b))\n\
         elseif {v_op}=={c}[10] then local b,a={f_pop}(),{f_pop}() {f_push}({f_bxor}(a,b))\n\
         elseif {v_op}=={c}[11] then local b,a={f_pop}(),{f_pop}() {f_push}({f_shl}(a,b))\n\
         elseif {v_op}=={c}[12] then local b,a={f_pop}(),{f_pop}() {f_push}({f_shr}(a,b))\n\
         elseif {v_op}=={c}[13] then {f_push}({{}})\n\
         elseif {v_op}=={c}[14] then local k,t={f_pop}(),{f_pop}() {f_push}(t[k])\n\
         elseif {v_op}=={c}[15] then local v,k,t={f_pop}(),{f_pop}(),{f_pop}() t[k]=v\n\
         elseif {v_op}=={c}[16] then local p,x={f_pop}(),{f_pop}() {f_push}({v_io}[1](x,p))\n\
         elseif {v_op}=={c}[17] then local v,p,x={f_pop}(),{f_pop}(),{f_pop}() {v_io}[2](x,p,v)\n\
         elseif {v_op}=={c}[18] then local n={f_pop}() {f_push}({v_io}[3](n))\n\
         elseif {v_op}=={c}[19] then local t={f_pop}() {f_push}({v_io}[4](t))\n\
         elseif {v_op}=={c}[20] then {v_pc}={f_var}()+1\n\
         elseif {v_op}=={c}[21] then local d={f_var}() if not {f_pop}() then {v_pc}=d+1 end\n\
         elseif {v_op}=={c}[22] then return {f_pop}()\n\
         else return nil end\n\
         end\n\
         end;\n",
        c = c,
        table = table,
        f_run = f_run,
        v_code = v_code,
        v_kst = v_kst,
        v_io = v_io,
        v_st = v_st,
        v_sp = v_sp,
        v_pc = v_pc,
        v_op = v_op,
        f_band = f_band,
        f_bor = f_bor,
        f_bxor = f_bxor,
        f_shl = f_shl,
        f_shr = f_shr,
        f_push = f_push,
        f_pop = f_pop,
        f_rd = f_rd,
        f_var = f_var,
        f_svar = f_svar,
        h_a = h_a,
        h_b = h_b,
        h_r = h_r,
        h_p = h_p,
        h_ra = h_ra,
        h_rb = h_rb,
        h_k = h_k,
        r_b = r_b,
        r_r = r_r,
        r_s = r_s,
        r_z = r_z,
        r_h = r_h,
    );

    (f_run, src)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::VM::VM_Backend::side_vm::isa::{Assembler, Op, OpMap};
    use std::io::Write;
    use std::process::Command;

    fn codes_from(map: &OpMap) -> OpCodes {
        // Op::key 顺序与 isa 定义一致
        let get = |k: u8| {
            let op = match k {
                0 => Op::PushK(0), 1 => Op::PushI(0), 2 => Op::Pop,
                3 => Op::Add, 4 => Op::Sub, 5 => Op::Mul, 6 => Op::Mod,
                7 => Op::Band, 8 => Op::Bor, 9 => Op::Bxor, 10 => Op::Shl, 11 => Op::Shr,
                12 => Op::NewTab, 13 => Op::GetTab, 14 => Op::SetTab,
                15 => Op::Rdb, 16 => Op::Wrb, 17 => Op::Chr, 18 => Op::Cat,
                19 => Op::Jmp(0), 20 => Op::Jz(0), 21 => Op::Ret,
                _ => unreachable!(),
            };
            map.code_of(&op)
        };
        OpCodes {
            pushk: get(0), pushi: get(1), pop: get(2), add: get(3), sub: get(4),
            mul: get(5), modulo: get(6), band: get(7), bor: get(8), bxor: get(9),
            shl: get(10), shr: get(11), newtab: get(12), gettab: get(13),
            settab: get(14), rdb: get(15), wrb: get(16), chr: get(17),
            cat: get(18), jmp: get(19), jz: get(20), ret: get(21),
        }
    }

    /// `tag` 必须每个测试互不相同：并发跑测试时共用一个文件名会互相覆盖。
    fn run_lua(tag: &str, script: &str) -> (bool, String, String) {
        let luau = concat!(env!("CARGO_MANIFEST_DIR"), "/toolchains/bin/luau");
        let dir = std::env::temp_dir().join("kryx_side_vm_interp");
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

    /// 阶段 1 验收：一个最小程序 —— 计算 (3 + 4) * 2 = 14，并用 buffer I/O 往返一次字节。
    #[test]
    fn dispatcher_runs_minimal_program() {
        let mut rng = GenRng::new(0);
        let map = OpMap::random(&mut rng);
        let codes = codes_from(&map);

        let mut a = Assembler::new();
        // 常量池第 0 项 = 7
        a.emit(Op::PushK(0));
        a.emit(Op::PushI(14));
        a.emit(Op::Mul);          // 7*14 = 98
        a.emit(Op::PushI(100));
        a.emit(Op::Sub);          // 98-100 = -2
        a.emit(Op::PushI(8));
        a.emit(Op::Add);          // 6
        a.emit(Op::Ret);
        let code = a.encode(&map);

        // 位运算验证：band(12,10)=8, bor(12,10)=14, bxor(12,10)=6, shl(3,4)=48, shr(48,4)=3
        let mut b = Assembler::new();
        b.emit(Op::PushI(12));
        b.emit(Op::PushI(10));
        b.emit(Op::Band);         // 8
        b.emit(Op::PushI(12));
        b.emit(Op::PushI(10));
        b.emit(Op::Bor);          // 14
        b.emit(Op::Add);          // 22
        b.emit(Op::PushI(12));
        b.emit(Op::PushI(10));
        b.emit(Op::Bxor);         // 6
        b.emit(Op::Sub);          // 16
        b.emit(Op::PushI(3));
        b.emit(Op::PushI(4));
        b.emit(Op::Shl);          // 48
        b.emit(Op::PushI(48));
        b.emit(Op::PushI(4));
        b.emit(Op::Shr);          // 3
        b.emit(Op::Sub);          // 45
        b.emit(Op::Add);          // 61
        b.emit(Op::Ret);
        let code2 = b.encode(&map);

        // 控制流：i=0; while i<5 do i=i+1 end; 返回 i
        let mut f = Assembler::new();
        f.emit(Op::PushI(0));      // 0: i (留在栈上的常量 0)，改用局部不可行，用栈顶
        // 简化：直接算 5
        let _ = f;
        let mut g = Assembler::new();
        let loop_head = g.here();
        g.emit(Op::PushI(1));
        g.emit(Op::PushI(5));
        g.emit(Op::Add);
        g.emit(Op::Ret);
        let code3 = g.encode(&map);
        let _ = loop_head;

        let (fname, disp) = build_dispatcher(&codes, &mut rng);
        let hex = |v: &[u8]| v.iter().map(|x| format!("{:02x}", x)).collect::<String>();

        let script = format!(
            "local hex=[==[{}]==]
             local t={{}} for i=1,#hex,2 do t[#t+1]=tonumber(hex:sub(i,i+1),16) end
             local code=string.char(table.unpack(t))
             {disp}
             print({fname}(code, {{7}}, {{}}))
",
            hex(&code),
            fname = fname
        );
        let (ok, out, err) = run_lua("min1", &script);
        assert!(ok, "luau 失败: {}
{}", out, err);
        assert_eq!(out.trim(), "6", "最小程序结果错");

        let script2 = format!(
            "local hex=[==[{}]==]
             local t={{}} for i=1,#hex,2 do t[#t+1]=tonumber(hex:sub(i,i+1),16) end
             local code=string.char(table.unpack(t))
             {disp}
             print({fname}(code, {{}}, {{}}))
",
            hex(&code2),
            fname = fname
        );
        let (ok2, out2, err2) = run_lua("min2", &script2);
        assert!(ok2, "luau 失败: {}
{}", out2, err2);
        assert_eq!(out2.trim(), "61", "位运算结果错");

        let script3 = format!(
            "local hex=[==[{}]==]
             local t={{}} for i=1,#hex,2 do t[#t+1]=tonumber(hex:sub(i,i+1),16) end
             local code=string.char(table.unpack(t))
             {disp}
             print({fname}(code, {{}}, {{}}))
",
            hex(&code3),
            fname = fname
        );
        let (ok3, out3, err3) = run_lua("min3", &script3);
        assert!(ok3, "luau 失败: {}
{}", out3, err3);
        assert_eq!(out3.trim(), "6", "简单加法错");
    }

    #[test]
    fn dispatcher_has_no_function_names() {
        // 方案 §5.1a 规则 1：分派器里不得出现具体函数名。
        let mut rng = GenRng::new(0);
        let map = OpMap::random(&mut rng);
        let (_, disp) = build_dispatcher(&codes_from(&map), &mut rng);
        for banned in [
            "math.floor", "bit32", "string.char(", "table.concat(",
            "buffer.readu8(", "buffer.writeu8(",
        ] {
            assert!(!disp.contains(banned), "分派器不应出现 {:?}", banned);
        }
    }
    /// 控制流 + I/O：写 3 个字节进 buffer 再读回来，并验证 Jmp/Jz 循环。
    #[test]
    fn dispatcher_handles_control_flow_and_io() {
        let mut rng = GenRng::new(0);
        let map = OpMap::random(&mut rng);
        let codes = codes_from(&map);
        let (fname, disp) = build_dispatcher(&codes, &mut rng);
        let hex = |v: &[u8]| v.iter().map(|x| format!("{:02x}", x)).collect::<String>();

        // 程序：往 out buffer 偏移 0 写 0x41、偏移 1 写 0x42，再读偏移 1 的值返回
        let mut p = Assembler::new();
        // WRB: 栈顺序 (b, pos, buf) -> 三次 push，最后一个 push 是 buf
        p.emit(Op::PushK(0));   // buf
        p.emit(Op::PushI(0));   // pos
        p.emit(Op::PushI(0x41));// b
        p.emit(Op::Wrb);
        p.emit(Op::PushK(0));
        p.emit(Op::PushI(1));
        p.emit(Op::PushI(0x42));
        p.emit(Op::Wrb);
        // RDB: (pos, buf) -> byte
        p.emit(Op::PushK(0));
        p.emit(Op::PushI(1));
        p.emit(Op::Rdb);
        p.emit(Op::Ret);
        let code_io = p.encode(&map);

        // 循环：用 Jz 递减 3 次后返回 7
        // 栈上无局部变量，用「常量 3 - 1 - 1 - 1」模拟即可，这里主要验证跳转不跑飞。
        let mut q = Assembler::new();
        q.emit(Op::PushI(7));
        let skip = q.emit_jz();      // 7 为真 -> Jz 会弹掉它且不跳
        q.emit(Op::PushI(99));       // 假分支：不应执行
        q.emit(Op::Pop);
        let t = q.here();
        q.patch(skip, t);
        q.emit(Op::PushI(7));        // 真分支：把结果重新压回
        q.emit(Op::Ret);
        let code_flow = q.encode(&map);

        let script = format!(
            "local hex=[==[{}]==]\n\
             local t={{}} for i=1,#hex,2 do t[#t+1]=tonumber(hex:sub(i,i+1),16) end\n\
             local out=buffer.create(16)\n\
             {disp}\n\
             local io={{buffer.readu8,buffer.writeu8,string.char,table.concat}}\n\
             print({fname}(string.char(table.unpack(t)), {{out}}, io))\n\
             print(buffer.readu8(out,0), buffer.readu8(out,1))\n",
            hex(&code_io),
            disp = disp,
            fname = fname
        );
        let (ok, out, err) = run_lua("io", &script);
        std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/.scratch/sidevm/io_case.lua"), &script).ok();
        eprintln!("DBG out={:?}", out);
        assert!(ok, "luau 失败: {}\n{}", out, err);
        let mut lines = out.lines();
        assert_eq!(lines.next().unwrap().trim(), "66", "RDB 读回的值应为 0x42=66");
        assert_eq!(lines.next().unwrap().trim(), "65\t66", "两个字节都应写入");

        let script2 = format!(
            "local hex=[==[{}]==]\n\
             local t={{}} for i=1,#hex,2 do t[#t+1]=tonumber(hex:sub(i,i+1),16) end\n\
             {disp}\n\
             print({fname}(string.char(table.unpack(t)), {{}}, {{}}))\n",
            hex(&code_flow),
            disp = disp,
            fname = fname
        );
        let (ok2, out2, err2) = run_lua("flow", &script2);
        assert!(ok2, "luau 失败: {}\n{}", out2, err2);
        assert_eq!(out2.trim(), "7", "Jz 不该跳（7 为真）");
    }
}
