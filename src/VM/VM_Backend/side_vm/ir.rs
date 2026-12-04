// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
//! IR 构建器：**构建期用寄存器风格，产物里仍是纯栈字节码**。
//!
//! 这是对方案的重要补充。原因：
//! - 纯栈 ISA 的强度来自「没有操作数字段，指令边界只能靠栈平衡推断」，**必须保留**。
//! - 但手写栈操作序列极易出错（本工程已实际踩过 3 次编号错位、栈不平衡）。
//!
//! 因此把「寄存器风格」放到构建期：调用方写 `b.bxor(b.get(1), b.get(2))` 这种可读代码，
//! 由构建器负责 `Load`/`Store` 往返与临时槽分配。**产物里没有寄存器编号字段。**
//!
//! ## 槽模型
//!
//! 槽是一张 Lua 表的下标（`Load n` / `Store n`）。分两类：
//! - **持久槽**：调用方显式指定编号（如状态 `s[1..8]`），生命周期由调用方管。
//! - **临时槽**：`mark()` 之后的分配，`release(mark)` 一次性回收。每条语句用完即回收，
//!   所以临时槽数量只取决于**单条语句**的嵌套深度，不随程序变长而增长。

use crate::VM::VM_Backend::side_vm::isa::{Assembler, Op, OpMap};

/// 一个值：当前存放在槽 `slot` 里。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Val(pub u32);

/// 临时槽水位标记。
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    watermark: u32,
}

/// IR 构建器。
///
/// `a` 与 `next` 放在 `Cell` 里，是为了让 `imm()` / `kst()` 这类「产生新值」的方法
/// 取 `&self` —— 否则 `b.set(C1, b.un(Op::Swap, nonce))` 这种最自然的写法会因
/// 同时两次可变借用而编译失败。内部仍是严格顺序发射，不会重排。
pub struct Builder {
    a: std::cell::RefCell<Assembler>,
    /// 下一个可分配的槽号
    next: std::cell::Cell<u32>,
    /// 已冻结（持久）的槽数，临时分配从这里开始
    frozen: u32,
    /// 临时槽的「高低水位」：表达式求值开始时的水位。
    /// 临时值一律后进先出，因此所有语句都写完之后可以整体退回到水底。
    floor: std::cell::Cell<u32>,
}

impl Builder {
    /// `persistent` 是需要预留的持久槽数量（编号 0..persistent-1 由调用方自行使用）。
    pub fn new(persistent: u32) -> Self {
        Self {
            a: std::cell::RefCell::new(Assembler::new()),
            next: std::cell::Cell::new(persistent),
            frozen: persistent,
            floor: std::cell::Cell::new(persistent),
        }
    }

    /// 记录水位，之后分配的临时槽在 `release` 时统一回收。
    pub fn mark(&self) -> Mark {
        Mark { watermark: self.next.get() }
    }

    /// 回收 `mark` 之后分配的临时槽。
    pub fn release(&self, m: Mark) {
        debug_assert!(m.watermark >= self.frozen);
        self.next.set(m.watermark);
    }

    /// 语句边界：把临时槽水位退回到 `floor`。
    ///
    /// **只能在一条完整语句写完之后调用**。在表达式中间调用会回收掉
    /// 仍然活跃的中间值，导致下一次 alloc 覆盖它（产物能跑但结果是 nil）。
    /// 不能在 `set()` 里自动调用 —— `add32` 这种内部要连续 alloc 多个临时值的
    /// 组合运算会被打断。
    pub fn stmt(&self) {
        self.next.set(self.floor.get());
    }

    /// 把当前水位设为新的水底（用于进入函数体/循环体）。
    pub fn push_floor(&self) -> u32 {
        let old = self.floor.get();
        self.floor.set(self.next.get());
        old
    }

    /// 恢复水底并回退临时槽。
    pub fn pop_floor(&self, old: u32) {
        self.floor.set(old);
        self.next.set(old.max(self.frozen));
    }

    /// 申请一个临时槽（不回收，调用方自己负责 `stmt()`）。
    pub fn temp(&self) -> Val {
        self.alloc()
    }

    fn alloc(&self) -> Val {
        let v = Val(self.next.get());
        self.next.set(v.0 + 1);
        v
    }

    /// 把栈顶存进 `v`。
    fn def(&self, v: Val) {
        self.emit(Op::Store(v.0));
    }

    /// 把 `v` 压到栈顶。
    fn use_(&self, v: Val) {
        self.emit(Op::Load(v.0));
    }

    fn emit(&self, op: Op) {
        self.a.borrow_mut().emit(op);
    }

    // ---- 产生值 ----

    /// 常量池第 `kst` 项。
    pub fn kst(&self, kst: u32) -> Val {
        let v = self.alloc();
        self.emit(Op::PushK(kst));
        self.def(v);
        v
    }

    /// 立即数。
    pub fn imm(&self, n: i64) -> Val {
        let v = self.alloc();
        self.emit(Op::PushI(n));
        self.def(v);
        v
    }

    /// 读持久槽（不新分配，直接返回它的句柄）。
    ///
    /// 取 `&self` 是刻意的：让 `b.bin(op, b.get(1), b.get(2))` 这类写法能通过借用检查。
    pub fn get(&self, slot: u32) -> Val {
        Val(slot)
    }

    /// 写入持久槽。**这也是语句边界**：写完就把临时槽归还。
    pub fn set(&self, slot: u32, v: Val) {
        if slot != v.0 {
            self.use_(v);
            self.emit(Op::Store(slot));
        }
    }

    /// 二元运算。`op` 必须是纯二元指令（Add/Sub/Mul/Mod/Band/Bor/Bxor/Shl/Shr/Lrot/Rrot）。
    pub fn bin(&self, op: Op, x: Val, y: Val) -> Val {
        let v = self.alloc();
        self.use_(x);
        self.use_(y);
        self.emit(op);
        self.def(v);
        v
    }

    /// 一元运算（Bnot/Cntlz/Cntrz/Swap）。
    pub fn un(&self, op: Op, x: Val) -> Val {
        let v = self.alloc();
        self.use_(x);
        self.emit(op);
        self.def(v);
        v
    }

    /// `t[k]`，`t` 是表值，`k` 是键值。
    pub fn index(&self, t: Val, k: Val) -> Val {
        let v = self.alloc();
        self.use_(t);
        self.use_(k);
        self.emit(Op::GetTab);
        self.def(v);
        v
    }

    /// 新建空表。
    pub fn new_table(&self) -> Val {
        let v = self.alloc();
        self.emit(Op::NewTab);
        self.def(v);
        v
    }

    /// `t[k] = v`。
    ///
    /// **压栈顺序必须是 t, k, v**：分派器里 `SetTab` 的写法是
    /// `local v,k,t = pop(),pop(),pop() t[k]=v`，即先弹值、再弹键、最后弹表。
    /// 反了的话 `t[k]=v` 会变成 `v[k]=t`，产物能跑但表里全是 nil。
    pub fn set_tab(&self, t: Val, k: Val, v: Val) {
        self.use_(t);
        self.use_(k);
        self.use_(v);
        self.emit(Op::SetTab);
    }

    /// `PushK(kst)` 后立刻 `Store(slot)`，不经过临时槽。
    pub fn pushk_to(&self, kst: u32, slot: u32) {
        self.emit(Op::PushK(kst));
        self.emit(Op::Store(slot));
    }

    /// `PushI(n)` 后立刻 `Store(slot)`。
    pub fn imm_to(&self, n: i64, slot: u32) {
        self.emit(Op::PushI(n));
        self.emit(Op::Store(slot));
    }

    /// 把**当前栈顶**直接存进持久槽（用于接收宿主压入的输入，如 cipher）。
    pub fn store_top(&self, slot: u32) {
        self.emit(Op::Store(slot));
    }

    /// 拼接（`table.concat`）。
    pub fn concat(&self, t: Val) -> Val {
        let v = self.alloc();
        self.use_(t);
        self.emit(Op::Cat);
        self.def(v);
        v
    }

    // ---- 便捷算术（带 32 位取模）----

    /// `(x + y) mod 2^32`。
    pub fn add32(&self, x: Val, y: Val) -> Val {
        let s = self.bin(Op::Add, x, y);
        let k = self.imm(4294967296);
        self.bin(Op::Mod, s, k)
    }

    /// `(x * y) mod 2^32`，**16 位分块乘法**。
    ///
    /// 不能直接 `(x*y) % 2^32`：两个 32 位数的乘积可达 2^64，而出租环境的数字是
    /// IEEE-754 double，整数精度只有 2^53。实测 `0x12345678 * 0x9E3779B1` 的
    /// 精确值 810717494063300856 会被舍入，结果差 8。
    ///
    /// 分块后每步的中间值都不超过 2^32 * 2^16 = 2^48，安全。
    pub fn mul32(&self, x: Val, y: Val) -> Val {
        let m = self.mark();
        // a0 = x % 65536, a1 = (x - a0) / 65536
        let k16 = self.imm(65536);
        let a0 = self.bin(Op::Mod, x, k16);
        let a1 = self.bin(Op::Sub, x, a0);
        // `(x - a0)` 必是 65536 的倍数，右移 16 位与整除等价，且不需要新增 Div 指令
        let s16 = self.imm(16);
        let a1 = self.bin(Op::Shr, a1, s16);
        // b0, b1 同理
        let k16 = self.imm(65536);
        let b0 = self.bin(Op::Mod, y, k16);
        let b1 = self.bin(Op::Sub, y, b0);
        let s16 = self.imm(16);
        let b1 = self.bin(Op::Shr, b1, s16);
        // (a0*b1 + a1*b0) % 65536
        let p1 = self.bin(Op::Mul, a0, b1);
        let p2 = self.bin(Op::Mul, a1, b0);
        let sum = self.bin(Op::Add, p1, p2);
        let k16 = self.imm(65536);
        let cross = self.bin(Op::Mod, sum, k16);
        // a0*b0 + cross*65536
        let p0 = self.bin(Op::Mul, a0, b0);
        let k16 = self.imm(65536);
        let cs = self.bin(Op::Mul, cross, k16);
        let r = self.bin(Op::Add, p0, cs);
        let k32 = self.imm(4294967296);
        let r = self.bin(Op::Mod, r, k32);
        self.release_after_keep(m, r)
    }

    /// 回收 `mark` 之后的临时槽，但把结果 `keep` 搬到 `mark` 处保留。
    fn release_after_keep(&self, m: Mark, keep: Val) -> Val {
        if keep.0 < m.watermark {
            self.release(m);
            return keep;
        }
        // 把结果搬到 mark 处，**并把水位设为 mark+1**，
        // 让结果那个槽继续被占用。只 release 到 mark 的话，下一次 alloc()
        // 会立刻拿到同一个槽把结果覆盖成别的值（本工程踩过：后续读到 nil）。
        self.use_(keep);
        self.emit(Op::Store(m.watermark));
        self.release(m);
        self.next.set(m.watermark + 1);
        Val(m.watermark)
    }

    /// `(x + y) & 0xFFFFFFFF` 的等价物，用于已经是 32 位数时省一次取模。
    pub fn add_raw(&self, x: Val, y: Val) -> Val {
        self.bin(Op::Add, x, y)
    }

    // ---- 控制流 ----

    /// 发出 `Jz`，返回待回填句柄。语义：**弹栈顶，若为假则跳转**。
    ///
    /// 注意：目标地址取决于调用方后续发了多少指令，所以回填要在最后做。
    pub fn jz(&self, cond: Val) -> PendingJump {
        self.use_(cond);
        let at = self.a.borrow_mut().emit_jz();
        PendingJump(at)
    }

    pub fn jmp(&self) -> PendingJump {
        PendingJump(self.a.borrow_mut().emit_jmp())
    }

    /// 当前指令序号（作为跳转目标锚点）。
    pub fn here(&self) -> u32 {
        self.a.borrow().here()
    }

    /// 回填跳转。
    pub fn patch(&self, p: PendingJump, target: u32) {
        self.a.borrow_mut().patch(p.0, target);
    }

    /// 结束，返回栈顶值。
    pub fn ret(&self, v: Val) {
        self.use_(v);
        self.emit(Op::Ret);
    }

    /// 编码成最终字节码。
    pub fn encode(self, map: &OpMap) -> Vec<u8> {
        self.a.borrow().encode(map)
    }

    /// 当前已分配的槽数（调试/测试用）。
    pub fn slot_count(&self) -> u32 {
        self.next.get()
    }
}

/// 待回填的跳转。
#[derive(Clone, Copy, Debug)]
pub struct PendingJump(u32);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::VM::VM_Backend::side_vm::interp::{build_dispatcher, OpCodes};
    use std::io::Write;
    use std::process::Command;

    fn codes_from(map: &OpMap) -> OpCodes {
        let get = |k: u8| {
            let op = match k {
                0 => Op::PushK(0), 1 => Op::PushI(0), 2 => Op::Pop,
                3 => Op::Add, 4 => Op::Sub, 5 => Op::Mul, 6 => Op::Mod,
                7 => Op::Band, 8 => Op::Bor, 9 => Op::Bxor, 10 => Op::Shl, 11 => Op::Shr,
                12 => Op::NewTab, 13 => Op::GetTab, 14 => Op::SetTab,
                15 => Op::Bnot, 16 => Op::Lrot, 17 => Op::Rrot,
                18 => Op::Cntlz, 19 => Op::Cntrz, 20 => Op::Swap,
                21 => Op::Rdb, 22 => Op::Wrb, 23 => Op::Chr, 24 => Op::Cat,
                25 => Op::Store(0), 26 => Op::Load(0),
                27 => Op::Jmp(0), 28 => Op::Jz(0), 29 => Op::Ret,
                _ => unreachable!(),
            };
            map.code_of(&op)
        };
        OpCodes {
            pushk: get(0), pushi: get(1), pop: get(2), add: get(3), sub: get(4),
            mul: get(5), modulo: get(6), band: get(7), bor: get(8), bxor: get(9),
            shl: get(10), shr: get(11), newtab: get(12), gettab: get(13),
            settab: get(14), bnot: get(15), lrot: get(16), rrot: get(17),
            cntlz: get(18), cntrz: get(19), swap: get(20),
            rdb: get(21), wrb: get(22), chr: get(23), cat: get(24),
            store: get(25), load: get(26),
            jmp: get(27), jz: get(28), ret: get(29),
        }
    }

    fn run_lua(tag: &str, script: &str) -> (bool, String, String) {
        let luau = concat!(env!("CARGO_MANIFEST_DIR"), "/toolchains/bin/luau");
        let dir = std::env::temp_dir().join("kryx_side_vm_ir");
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

    /// 用构建器写一个中等复杂度的表达式，在 luau 里执行并核对。
    #[test]
    fn builder_expression_matches_reference() {
        let mut rng = crate::VM::VM_Backend::Generator::GenRng::new(0);
        let map = OpMap::random(&mut rng);
        let codes = codes_from(&map);
        let (fname, disp) = build_dispatcher(&codes, &mut rng);

        // 计算：(s1 + s2) ^ (s3 * 3 mod 2^32)，全部 32 位
        let mut b = Builder::new(4); // 槽 0..3 为持久（这里只用 1..3）
        let m = b.mark();
        let s1 = b.get(1);
        let s2 = b.get(2);
        let sum = b.add32(s1, s2);
        let s3 = b.get(3);
        let three = b.imm(3);
        let prod = b.mul32(s3, three);
        let x = b.bin(Op::Bxor, sum, prod);
        b.ret(x);
        b.release(m);
        let code = b.encode(&map);

        let hex: String = code.iter().map(|x| format!("{:02x}", x)).collect();
        // 输入：s1=0x1234, s2=0x1111, s3=0x10000
        let script = format!(
            "local t={{}} local hx=[==[{}]==] for i=1,#hx,2 do t[#t+1]=tonumber(hx:sub(i,i+1),16) end\n\
             local code=string.char(table.unpack(t))\n\
             {disp}\n\
             local slots={{0, 0x1234, 0x1111, 0x10000}}\n\
             print({fname}(code, {{}}, {{}}))\n",
            hex, disp = disp, fname = fname
        );
        // 注意：槽表由分派器内部创建，宿主无法直接注入。
        // 因此这里改用另一种方式：把初值写进常量池，程序开头 Load 出来。
        let _ = script;

        // 重建：程序开头从常量池取初值写入槽
        let mut b2 = Builder::new(4);
        let m2 = b2.mark();
        let c1 = b2.kst(0);
        b2.set(1, c1);
        let c2 = b2.kst(1);
        b2.set(2, c2);
        let c3 = b2.kst(2);
        b2.set(3, c3);
        let sum = b2.add32(b2.get(1), b2.get(2));
        let three = b2.imm(3);
        let prod = b2.mul32(b2.get(3), three);
        let x = b2.bin(Op::Bxor, sum, prod);
        b2.ret(x);
        b2.release(m2);
        let code2 = b2.encode(&map);
        let hex2: String = code2.iter().map(|x| format!("{:02x}", x)).collect();

        let script2 = format!(
            "local t={{}} local hx=[==[{}]==] for i=1,#hx,2 do t[#t+1]=tonumber(hx:sub(i,i+1),16) end\n\
             local code=string.char(table.unpack(t))\n\
             {disp}\n\
             print({fname}(code, {{0x1234,0x1111,0x10000}}, {{}}))\n",
            hex2, disp = disp, fname = fname
        );
        let (ok, out, err) = run_lua("expr", &script2);
        assert!(ok, "luau 失败: {}\n{}", out, err);

        // Rust 侧参考值
        // 32 位语义：先各自取模 2^32，再做异或
        let sum32 = 0x1234u64.wrapping_add(0x1111) % 4294967296;
        let prod32 = (0x10000u64 * 3) % 4294967296;
        let expect = (sum32 ^ prod32) as u32;
        let got: i64 = out.trim().parse().expect("输出不是整数");
        assert_eq!(got as u32, expect, "构建器产出的表达式结果错");
    }

    /// 临时槽必须真的被回收：同一水位反复分配不应线性增长。
    #[test]
    fn temps_are_recycled() {
        let mut b = Builder::new(8);
        let mut max_slots = 0;
        for _ in 0..100 {
            let m = b.mark();
            let a = b.imm(1);
            let bb = b.imm(2);
            let _ = b.add32(a, bb);
            max_slots = max_slots.max(b.slot_count());
            b.release(m);
        }
        assert!(max_slots <= 16, "临时槽未被回收，峰值槽数 = {}", max_slots);
        assert_eq!(b.slot_count(), 8, "release 后应回到持久槽数量");
    }

    /// 循环：累加 1..5，验证 Jz/Jmp 回填正确。
    #[test]
    fn builder_loop_works() {
        let mut rng = crate::VM::VM_Backend::Generator::GenRng::new(0);
        let map = OpMap::random(&mut rng);
        let codes = codes_from(&map);
        let (fname, disp) = build_dispatcher(&codes, &mut rng);

        // 槽 1 = 累加器, 槽 2 = 计数器
        let mut b = Builder::new(4);
        let m = b.mark();
        let z = b.imm(0);
        b.set(1, z);
        let o = b.imm(1);
        b.set(2, o);
        let head = b.here();
        // 先累加、再自增、最后判条件（do-while）。
        // 早先写成「先判条件」，在 counter==5 时提前跳出，少加一轮，结果 10 而非 15。
        let s = b.add32(b.get(1), b.get(2));
        b.set(1, s);
        let one = b.imm(1);
        let inc = b.bin(Op::Add, b.get(2), one);
        b.set(2, inc);
        // counter - 6 != 0 时继续（累加 1..5）
        let six = b.imm(6);
        let diff = b.bin(Op::Sub, b.get(2), six);
        let exit = b.jz(diff);
        let back = b.jmp();
        let after = b.here();
        b.patch(back, head);
        b.patch(exit, after);
        b.ret(b.get(1));
        b.release(m);
        let code = b.encode(&map);
        let hex: String = code.iter().map(|x| format!("{:02x}", x)).collect();

        let script = format!(
            "local t={{}} local hx=[==[{}]==] for i=1,#hx,2 do t[#t+1]=tonumber(hx:sub(i,i+1),16) end\n\
             local code=string.char(table.unpack(t))\n\
             {disp}\n\
             print({fname}(code, {{}}, {{}}))\n",
            hex, disp = disp, fname = fname
        );
        let (ok, out, err) = run_lua("loop", &script);
        assert!(ok, "luau 失败: {}\n{}", out, err);
        // 1+2+3+4+5 = 15
        assert_eq!(out.trim(), "15", "循环累加结果错");
    }
}
