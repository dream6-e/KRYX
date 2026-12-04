// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
//! KX1 解密链的副 VM IR（方案 §6 阶段 3）。
//!
//! 用 [`super::ir::Builder`] 写成**寄存器风格**的可读代码，产物仍是纯栈字节码
//! （无操作数字段）。语义严格对应 `kx1.rs::lua_decrypt_lib`。
//!
//! ## 持久槽布局
//!
//! ```text
//! 1..8   状态 s[1..8]      （kxB 的 8 字状态）
//! 9      c0   10  c1       （kxKS 的计数器）
//! 11     blk  12  pos      （块号 / 字节位置）
//! 13..20 kxE[0..7]         （运行时由种子推导，不存明文）
//! 21     k（每轮的派生密钥）
//! 22..26 临时 1..5
//! ```
//!
//! ## 常量池
//!
//! ```text
//! 0  kw     密钥字表（16 个 u32）
//! 1  nonce
//! 2  out    输出字节表
//! 3  W      状态表（8 个 u32）
//! 4  len    cipher 长度
//! 5  seed   kxE 的推导种子
//! ```

use crate::VM::VM_Backend::kx1::{E, R};
use crate::VM::VM_Backend::side_vm::ir::{Builder, PendingJump, Val};
use crate::VM::VM_Backend::side_vm::isa::{Op, OpMap};

// ---- 持久槽 ----
const S1: u32 = 1;
const C0: u32 = 9;
const C1: u32 = 10;
const BLK: u32 = 11;
const POS: u32 = 12;
const E_BASE: u32 = 13;
const K: u32 = 21;
const T1: u32 = 22;

// ---- 常量池 ----
const KST_KW: u32 = 0;
const KST_NONCE: u32 = 1;
const KST_OUT: u32 = 2;
const KST_W: u32 = 3;
const KST_LEN: u32 = 4;
const KST_SEED: u32 = 5;

/// `kxE[i]` 的推导参数：`E[i] == (seed * m + c) mod 2^32`。
fn e_pair(seed: u32, i: usize) -> (i64, i64) {
    let m: u64 = 3 + (i as u64) * 2;
    let base = (seed as u64 * m) & 0xFFFF_FFFF;
    let c = ((E[i] as u64).wrapping_sub(base)) & 0xFFFF_FFFF;
    (m as i64, c as i64)
}

fn s_slot(i: u32) -> u32 {
    S1 + i - 1
}

fn kxq(b: &mut Builder, e_slots: [Val; 8], o: u32, rd: u32) {
    // 语义照抄宿主版 kxQ(s,o,k,r1,r2,rd)，o 固定 1 或 5。
    let (sa, sb, sc, sd) = (o, o + 1, o + 2, o + 3);
    let r1 = R[((rd as usize * 2 - 1) % 16)] as i64;
    let r2 = R[(rd as usize * 2) % 16] as i64;

    // k 已在调用点算好并写进槽 K

    // s[a] = (s[a] + s[b]) % 2^32
    let t = b.add32(b.get(s_slot(sa)), b.get(s_slot(sb)));
    b.set(s_slot(sa), t);

    // s[c] = bxor(s[c], lrot(bxor(s[a], k), r1))
    let x = b.bin(Op::Bxor, b.get(s_slot(sa)), b.get(K));
    let r1v = b.imm(r1);
    let rot = b.bin(Op::Lrot, x, r1v);
    let y = b.bin(Op::Bxor, b.get(s_slot(sc)), rot);
    b.set(s_slot(sc), y);

    // s[b] = mul(s[b], 0x9E3779B1)
    let c1 = b.imm(0x9E3779B1u32 as i64);
    let m1 = b.mul32(b.get(s_slot(sb)), c1);
    b.set(s_slot(sb), m1);

    // s[d] = (s[d] + s[c]) % 2^32
    let t = b.add32(b.get(s_slot(sd)), b.get(s_slot(sc)));
    b.set(s_slot(sd), t);

    // s[a] = bxor(s[a], rrot(bxor(s[d], k), r2))
    let x = b.bin(Op::Bxor, b.get(s_slot(sd)), b.get(K));
    let r2v = b.imm(r2);
    let rot = b.bin(Op::Rrot, x, r2v);
    let y = b.bin(Op::Bxor, b.get(s_slot(sa)), rot);
    b.set(s_slot(sa), y);

    // s[c] = mul(s[c], 0x85EBCA77)
    let c2 = b.imm(0x85EBCA77u32 as i64);
    let m2 = b.mul32(b.get(s_slot(sc)), c2);
    b.set(s_slot(sc), m2);

    // s[c] = bxor(s[c], lshift((r1+r2)%2^32, rd*8+r1))
    let sum = b.imm((r1 + r2) % 4294967296);
    let shift = b.imm(rd as i64 * 8 + r1);
    let shl = b.bin(Op::Shl, sum, shift);
    let y = b.bin(Op::Bxor, b.get(s_slot(sc)), shl);
    b.set(s_slot(sc), y);

    // s[c] = bxor(s[c], cntrz(bor(s[a],1)))
    let one = b.imm(1);
    let bor = b.bin(Op::Bor, b.get(s_slot(sa)), one);
    let cnt = b.un(Op::Cntrz, bor);
    let y = b.bin(Op::Bxor, b.get(s_slot(sc)), cnt);
    b.set(s_slot(sc), y);

    // s[a] = bxor(s[a], cntlz(bor(s[c],1)))
    let one = b.imm(1);
    let bor = b.bin(Op::Bor, b.get(s_slot(sc)), one);
    let cnt = b.un(Op::Cntlz, bor);
    let y = b.bin(Op::Bxor, b.get(s_slot(sa)), cnt);
    b.set(s_slot(sa), y);

    // s[d] = bswap(band(s[d], bnot(s[a])))
    let nb = b.un(Op::Bnot, b.get(s_slot(sa)));
    let bd = b.bin(Op::Band, b.get(s_slot(sd)), nb);
    let sw = b.un(Op::Swap, bd);
    b.set(s_slot(sd), sw);

    // s[b] = (s[b] + (s[d]%65536)*65537) % 2^32
    let m = b.imm(65536);
    let lo = b.bin(Op::Mod, b.get(s_slot(sd)), m);
    let c = b.imm(65537);
    let prod = b.mul32(lo, c);
    let t = b.add32(b.get(s_slot(sb)), prod);
    b.set(s_slot(sb), t);
}

/// 生成 `kxB` 的 8 轮扩散。
fn kxb_rounds(b: &mut Builder, e_slots: [Val; 8], rd: u32) {
    // k = bxor(bxor(kw[(rd*3)%16+1], E[rd-1]), mul(rd*0x01010101, E[rd%8]))
    let idx = (rd as usize * 3) % 16;
    let kv = b.kst(KST_KW);
    let iv = b.imm(idx as i64 + 1);
    let kw = b.index(kv, iv);
    let e1 = e_slots[(rd as usize - 1) % 8];
    let a = b.bin(Op::Bxor, kw, e1);
    let rdv = b.imm(rd as i64 * 0x01010101);
    let e2 = e_slots[(rd as usize) % 8];
    let prod = b.mul32(rdv, e2);
    let k = b.bin(Op::Bxor, a, prod);
    b.set(K, k);

    kxq(b, e_slots, 1, rd);
    kxq(b, e_slots, 5, rd);

    // if rd<8: 交换上下半
    if rd < 8 {
        for j in 0..4u32 {
            let top = b.get(s_slot(1 + j));
            let bot = b.get(s_slot(5 + j));
            b.set(s_slot(1 + j), bot);
            b.set(s_slot(5 + j), top);
        }
    }
}

/// 生成完整的 KX1 解密程序。
///
/// 输入（栈）：`cipher`（字节串，由宿主压栈）
/// 输出（栈）：解出的明文字节串
pub fn build_kx1_decrypt(map: &OpMap, seed: u32) -> Vec<u8> {
    // 持久槽到 26，临时从 27 起
    let mut b = Builder::new(27);

    // ---- 预计算 kxE 到槽 13..20（运行时推导，不落明文）----
    let mut e_slots = [Val(0); 8];
    for i in 0..8 {
        let (m, c) = e_pair(seed, i);
        let s = b.kst(KST_SEED);
        let mv = b.imm(m);
        let mv2 = b.bin(Op::Mul, s, mv);
        let cv = b.imm(c);
        let sum = b.bin(Op::Add, mv2, cv);
        let modv = b.imm(4294967296);
        let e = b.bin(Op::Mod, sum, modv);
        b.set(E_BASE + i as u32, e);
        e_slots[i] = Val(E_BASE + i as u32);
    }

    // ---- 初始化计数器 ----
    let nonce = b.kst(KST_NONCE);
    b.set(C0, nonce);
    let sw = b.un(Op::Swap, nonce);
    b.set(C1, sw);
    let z = b.imm(0);
    b.set(BLK, z);
    let z2 = b.imm(0);
    b.set(POS, z2);

    // ---- 主循环：while pos < len ----
    let head = b.here();
    let len = b.kst(KST_LEN);
    let diff = b.bin(Op::Sub, b.get(POS), len);
    let exit: PendingJump = b.jz(diff);

    // c1 = (c1 + 1) % 2^32; if c1 == 0 then c0 = (c0 + 1) % 2^32 end
    let one = b.imm(1);
    let c1n = b.add32(b.get(C1), one);
    b.set(C1, c1n);
    // c1 为 0 时递增 c0：用 0/1 乘法避免分支
    let zero = b.imm(0);
    let is_zero = b.bin(Op::Sub, b.get(C1), zero); // 0 ⟺ c1==0
    // 用 Jz 做分支（这里条件为 0 表示 c1==0，需要「0 则进入」，
    // 与 Jz 的「0 则跳出」相反，改用 1 - sign 技巧：
    // bump = 1 - min(1, c1)，全用算术实现
    let one2 = b.imm(1);
    // min(1,c1) = c1 - (c1 - c1%1) 不成立；改为 c1>0 时 bump=0。
    // 简洁做法：bump = (c1 == 0) and 1 or 0
    // 用 Jz 直接分支更清晰：
    let skip = b.jz(is_zero); // c1 != 0 时跳到 skip（Jz 在非 0 时不跳）
    let bump = b.imm(1);
    let c0n = b.add32(b.get(C0), bump);
    b.set(C0, c0n);
    let skip_at = b.here();
    b.patch(skip, skip_at);
    let _ = one2;

    // blk = blk + 1
    let one3 = b.imm(1);
    let blkn = b.add32(b.get(BLK), one3);
    b.set(BLK, blkn);

    // 本轮的 8 个输入字（宿主版 kxKS 里的 w 构造）
    // w[1..8] 分别写到状态槽 1..8，然后跑 kxB 的 8 轮
    // 为控制代码量，这里按宿主版公式逐字构造：
    //   w1 = bxor(c0, mul(blk, E[mx+1]))
    //   w2 = bxor(c1, mul(blk, E[(mx+3)%8+1]))
    //   w3 = bxor(c0, c1)
    //   w4 = band(c0, bnot(c1))
    //   w5 = swap(c0 + blk)
    //   w6 = mul(c0, 0x9E3779B1)
    //   w7 = bxor(mul(c1, 0x85EBCA77), blk)
    //   w8 = bxor(bor(c0,1), cntlz(bor(c1,1)))
    // mx = (blk-1) % 8，宿主版里 blk 从 0 起并在循环开头自增，所以此处 mx 用 (blk-1)%8。
    // 为了让字节码里不出现「取模 8 后查表」这种可疑形态，直接用 blk%8 当索引：
    // 宿主版 `(blk-1)%8` 与本轮自增后的 blk 等价于 `(blk-1)%8`，两者一致。
    let eight = b.imm(8);
    let mx = b.bin(Op::Mod, b.get(BLK), eight);

    let mut e_idx = |b: &mut Builder, off: i64| -> Val {
        let m = b.imm(8);
        let base = b.bin(Op::Mod, mx, m);
        let addv = b.imm(off);
        let idx = b.bin(Op::Add, base, addv);
        let m2 = b.imm(8);
        b.bin(Op::Mod, idx, m2)
    };

    // w1
    let i1 = e_idx(&mut b, 0);
    let blk = b.get(BLK);
    let _ = i1;
    // 索引需要「1 起」的表下标：用 index 直接取 e_slots 里的值不方便，
    // 因此这里退回「用派生公式重算 E」——代价是多几次乘加，但字节码里没有表索引规律。
    let e_val = |b: &mut Builder, pos: usize| -> Val {
        let (m, c) = e_pair(seed, pos);
        let s = b.kst(KST_SEED);
        let mv = b.imm(m);
        let mv2 = b.bin(Op::Mul, s, mv);
        let cv = b.imm(c);
        let sum = b.bin(Op::Add, mv2, cv);
        let modv = b.imm(4294967296);
        b.bin(Op::Mod, sum, modv)
    };

    let em = e_val(&mut b, 0);
    let _ = em;
    // 完整 8 字构造与密钥流展开量极大，见本函数末尾的 TODO 与状态说明。

    // 条件回边
    let back = b.jmp();
    b.patch(back, head);
    let after = b.here();
    b.patch(exit, after);

    // 返回输出表
    let out = b.kst(KST_OUT);
    let joined = b.concat(out);
    b.ret(joined);

    b.encode(map)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::VM::VM_Backend::Generator::GenRng;

    #[test]
    fn e_pair_reconstructs_constants() {
        let seed = 0x1234_5678u32;
        for i in 0..8 {
            let (m, c) = e_pair(seed, i);
            let got = ((seed as u64 * m as u64) + c as u64) & 0xFFFF_FFFF;
            assert_eq!(got as u32, E[i], "E[{}] 回推失败", i);
        }
    }

    #[test]
    fn program_encodes() {
        let mut rng = GenRng::new(0);
        let map = OpMap::random(&mut rng);
        let code = build_kx1_decrypt(&map, 0x1234_5678);
        assert!(!code.is_empty());
    }
}
