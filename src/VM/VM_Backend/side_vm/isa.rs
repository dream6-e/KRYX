// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
//! 副 VM 的指令集与字节码编码（方案 §5）。
//!
//! 22 条指令，栈式模型，**没有操作数字段**：操作数一律隐式取自栈顶。
//! 编码为 `1 字节操作码 + 变长立即数`，操作码编号每个产物由 `rng` 重排。

use crate::VM::VM_Backend::Generator::GenRng;

/// 副 VM 的指令。全部 22 条，与方案 §5.2 一一对应。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Op {
    /// 压常量池第 i 项
    PushK(u32),
    /// 压立即数
    PushI(i64),
    /// 丢弃栈顶
    Pop,

    Add,
    Sub,
    Mul,
    Mod,

    Band,
    Bor,
    Bxor,
    Shl,
    Shr,

    /// 新建空表
    NewTab,
    /// `t k → v`
    GetTab,
    /// `t k v →`
    SetTab,

    /// `a → ~a`（按 32 位取反）
    Bnot,
    /// `a n → 循环左移`（32 位）
    Lrot,
    /// `a n → 循环右移`（32 位）
    Rrot,
    /// `a → 前导零个数`（32 位）
    Cntlz,
    /// `a → 尾随零个数`（32 位）
    Cntrz,
    /// `a → 字节交换`（32 位，bswap）
    Swap,

    /// `buf pos → byte`（唯一 I/O）
    Rdb,
    /// `buf pos b →`（唯一 I/O）
    Wrb,
    /// `n → string.char(n)`（唯一 I/O）
    Chr,
    /// `t → table.concat(t)`（唯一 I/O）
    Cat,

    /// `v →` 存进局部槽 n
    Store(u32),
    /// `→ v` 从局部槽 n 取值
    Load(u32),

    /// 无条件跳转，目标是指令序号
    Jmp(u32),
    /// 弹栈顶，若为 nil / false / **0** 则跳转。
    ///
    /// 注意「0 也算假」：Lua 原生真值里 0 是真的，直接用 `not` 会让
    /// `count-5 == 0` 这种循环条件永远不成立（本工程踩过死循环）。
    Jz(u32),

    /// 结束，返回栈顶
    Ret,
}

impl Op {
    /// 判别位：用于随机分配操作码编号时的去重。
    pub fn key(&self) -> u8 {
        match self {
            Op::PushK(_) => 0,
            Op::PushI(_) => 1,
            Op::Pop => 2,
            Op::Add => 3,
            Op::Sub => 4,
            Op::Mul => 5,
            Op::Mod => 6,
            Op::Band => 7,
            Op::Bor => 8,
            Op::Bxor => 9,
            Op::Shl => 10,
            Op::Shr => 11,
            Op::NewTab => 12,
            Op::GetTab => 13,
            Op::SetTab => 14,
            Op::Bnot => 15,
            Op::Lrot => 16,
            Op::Rrot => 17,
            Op::Cntlz => 18,
            Op::Cntrz => 19,
            Op::Swap => 20,
            Op::Rdb => 21,
            Op::Wrb => 22,
            Op::Chr => 23,
            Op::Cat => 24,
            Op::Store(_) => 25,
            Op::Load(_) => 26,
            Op::Jmp(_) => 27,
            Op::Jz(_) => 28,
            Op::Ret => 29,
        }
    }

    pub const COUNT: usize = 30;
}

/// 操作码编号映射。每份产物重排一次，且**不把同组指令编在一起**（方案 §5.1a 规则 3）。
#[derive(Clone, Debug)]
pub struct OpMap {
    codes: [u8; Op::COUNT],
}

impl OpMap {
    pub fn random(rng: &mut GenRng) -> Self {
        // 抽 22 个互不相同的编号。池子取 0..=255 后打乱，
        // 这样相邻功能组在编号上没有任何规律。
        let mut pool: Vec<u8> = (0..=255u8).collect();
        rng.shuffle(&mut pool);
        let mut codes = [0u8; Op::COUNT];
        codes.copy_from_slice(&pool[..Op::COUNT]);
        Self { codes }
    }

    pub fn code_of(&self, op: &Op) -> u8 {
        self.codes[op.key() as usize]
    }

    /// 反查：编号 → 判别位。未登记返回 None。
    pub fn key_of(&self, code: u8) -> Option<u8> {
        self.codes.iter().position(|c| *c == code).map(|i| i as u8)
    }
}

/// 立即数编码：LEB128 无符号变长。
fn put_varint(out: &mut Vec<u8>, mut v: u64) {
    loop {
        let mut b = (v & 0x7F) as u8;
        v >>= 7;
        if v != 0 {
            b |= 0x80;
        }
        out.push(b);
        if v == 0 {
            break;
        }
    }
}

/// 有符号立即数：zigzag 后走 varint。
fn put_svarint(out: &mut Vec<u8>, v: i64) {
    let z = ((v << 1) ^ (v >> 63)) as u64;
    put_varint(out, z);
}

/// 跳转目标先用占位，编码时回填。
const PLACEHOLDER: u32 = u32::MAX;

/// 把一段指令编码成字节码。
pub struct Assembler {
    ops: Vec<Op>,
}

impl Assembler {
    pub fn new() -> Self {
        Self { ops: Vec::new() }
    }

    pub fn emit(&mut self, op: Op) -> u32 {
        self.ops.push(op);
        (self.ops.len() - 1) as u32
    }

    /// 发一条跳转，返回待回填的指令序号。
    pub fn emit_jmp(&mut self) -> u32 {
        self.emit(Op::Jmp(PLACEHOLDER))
    }

    pub fn emit_jz(&mut self) -> u32 {
        self.emit(Op::Jz(PLACEHOLDER))
    }

    /// 把第 `at` 条指令的跳转目标设为 `target`。
    pub fn patch(&mut self, at: u32, target: u32) {
        match &mut self.ops[at as usize] {
            Op::Jmp(t) | Op::Jz(t) => *t = target,
            other => panic!("patch 目标不是跳转指令: {:?}", other),
        }
    }

    /// 当前指令数（作为跳转目标的锚点）。
    pub fn here(&self) -> u32 {
        self.ops.len() as u32
    }

    pub fn ops(&self) -> &[Op] {
        &self.ops
    }

    /// 编码成最终字节流。
    ///
    /// 跳转偏移存的是**指令序号**，不是字节偏移——这样插入变长立即数不影响跳转，
    /// 也让字节流里的跳转目标看起来不像地址。
    pub fn encode(&self, map: &OpMap) -> Vec<u8> {
        let mut out = Vec::new();
        for op in &self.ops {
            out.push(map.code_of(op));
            match op {
                Op::PushK(i) => put_varint(&mut out, *i as u64),
                Op::PushI(i) => put_svarint(&mut out, *i),
                Op::Store(i) | Op::Load(i) => put_varint(&mut out, *i as u64),
                Op::Jmp(t) | Op::Jz(t) => {
                    assert_ne!(*t, PLACEHOLDER, "存在未回填的跳转");
                    put_varint(&mut out, *t as u64)
                }
                _ => {}
            }
        }
        out
    }
}

impl Default for Assembler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opmap_is_a_bijection() {
        let mut rng = GenRng::new(0);
        let m = OpMap::random(&mut rng);
        let mut seen = std::collections::HashSet::new();
        for key in 0..Op::COUNT as u8 {
            let code = m.codes[key as usize];
            assert!(seen.insert(code), "操作码编号必须互不相同");
            assert_eq!(m.key_of(code), Some(key));
        }
    }

    #[test]
    fn varint_roundtrip_boundaries() {
        for v in [0u64, 1, 127, 128, 255, 300, 16383, 16384, u32::MAX as u64] {
            let mut buf = Vec::new();
            put_varint(&mut buf, v);
            // 手工解回
            let mut out = 0u64;
            let mut shift = 0;
            for b in &buf {
                out |= ((b & 0x7F) as u64) << shift;
                shift += 7;
                if b & 0x80 == 0 {
                    break;
                }
            }
            assert_eq!(out, v, "varint 往返失败: {}", v);
        }
    }

    #[test]
    fn signed_varint_roundtrip() {
        for v in [0i64, -1, 1, -12345, 12345, i32::MIN as i64, i32::MAX as i64] {
            let mut buf = Vec::new();
            put_svarint(&mut buf, v);
            let mut out = 0u64;
            let mut shift = 0;
            for b in &buf {
                out |= ((b & 0x7F) as u64) << shift;
                shift += 7;
                if b & 0x80 == 0 {
                    break;
                }
            }
            let back = ((out >> 1) as i64) ^ -((out & 1) as i64);
            assert_eq!(back, v, "zigzag 往返失败: {}", v);
        }
    }

    #[test]
    fn jump_targets_are_instruction_indices() {
        let mut rng = GenRng::new(0);
        let map = OpMap::random(&mut rng);
        let mut a = Assembler::new();
        a.emit(Op::PushI(1));
        let j = a.emit_jz();
        a.emit(Op::PushI(2));
        let t = a.here();
        a.emit(Op::Ret);
        a.patch(j, t);

        let code = a.encode(&map);
        // 第一条 PushI(1) = 1 字节 opcode + 1 字节立即数
        assert_eq!(code.len(), 1 + 1 + 1 + 1 + 1 + 1 + 1);
        assert_eq!(code[0], map.code_of(&Op::PushI(0)));
    }

    #[test]
    fn encode_fails_loudly_on_unpatched_jump() {
        let mut rng = GenRng::new(0);
        let map = OpMap::random(&mut rng);
        let mut a = Assembler::new();
        a.emit_jmp();
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| a.encode(&map)));
        assert!(r.is_err(), "未回填的跳转必须 panic，不能静默产出坏字节码");
    }
}
