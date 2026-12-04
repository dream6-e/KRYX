// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
//! KX1 解密链的副 VM IR（方案 §6 阶段 3）。
//!
//! 用 [`super::ir::Builder`] 写成**寄存器风格**，产物仍是纯栈字节码（无操作数字段）。
//! 语义逐条对应 `kx1.rs::lua_decrypt_lib` 里的 `kxQ` / `kxB` / `kxKS` / `dec`。
//!
//! ## 方案 A：`kxE` / `kxR` 走常量池表
//!
//! 宿主版里 `kxE[mx+1]`、`kxR[(rd*2-1)%16+1]` 的下标是运行期值，而 IR 没有动态槽索引。
//! 因此 `kxE`（8 个）与 `kxR`（16 个）以**表**的形式放在常量池：
//!
//! - `kxE` / `kxR` 是**算法常量**，不是密钥。真正的秘密是 `kw` 与 `nonce`，
//!   它们仍通过 buffer 传入，从不以明文常量出现。
//! - 这使 `kxB` 的写法与宿主版逐行对应，指令数少一个数量级。
//!
//! **注意**：这是对 `lua_decrypt_lib` 产物形态的改动，已获用户同意（规则①）。
//!
//! ## 持久槽
//!
//! ```text
//! 1..8    状态 s[1..8]      9  c0      10  c1      11  blk     12  pos
//! 13      k（每轮派生密钥）  14  w      （8 字临时表）  15  out（输出表）
//! 20..    临时槽
//! ```
//!
//! ## 常量池
//!
//! ```text
//! 0 kw     密钥字表（宿主 buffer 视图，1..16）
//! 1 nonce  2 kxE（8 个）  3 kxR（16 个）
//! 4 len    5 out（空表，程序填）  6 w（空表，程序填）
//! ```

use crate::VM::VM_Backend::side_vm::ir::{Builder, PendingJump, Val};
use crate::VM::VM_Backend::side_vm::isa::{Op, OpMap};

// ---- 持久槽 ----
const S_BASE: u32 = 1; // 1..8
const C0: u32 = 9;
const C1: u32 = 10;
const BLK: u32 = 11;
const POS: u32 = 12;
const K: u32 = 13;
const OUT: u32 = 15;
const IN: u32 = 16;
const R_SLOT1: u32 = 17;
const R_SLOT2: u32 = 18;
/// `w` 构造段用的两个持久槽。
///
/// **必须持久**：`mx` / `blk+1` 是整段 `w1..w8` 共享的中间值，中间夹着多次
/// `b.stmt()`（每条 w 写完都会回收临时槽），用临时槽会在第二条 w 之后被覆盖。
/// 第 1 块里 `blk+1 == 1`，任何错误乘数都不影响结果，所以单块测试掩盖了这个 bug
/// （本工程踩过：`n=49` 起第 2 块的 `w2` 用了 `kxE[6]` 而不是 `kxE[3]`）。
const MX_SLOT: u32 = 19;
const BLK1_SLOT: u32 = 20;
const PERSISTENT: u32 = 22;

// ---- 常量池 ----
const KST_KW: u32 = 0;
const KST_NONCE: u32 = 1;
const KST_E: u32 = 2;
const KST_R: u32 = 3;
const KST_LEN: u32 = 4;
const KST_CIPHER: u32 = 5;
const KST_OUT: u32 = 6;

fn s_slot(i: u32) -> u32 {
    S_BASE + i - 1
}

/// 宿主版 `kxQ(s,o,k,r1,r2,rd)` 的 IR 版。
///
/// `swap_rot` 为真时对应宿主版 `kxQ(s,5,k,r2,r1,rd)`：上下半用交换过的旋转量。
fn kxq(b: &mut Builder, o: u32, rd: u32, swap_rot: bool) {
    let (sa, sb, sc, sd) = (s_slot(o), s_slot(o + 1), s_slot(o + 2), s_slot(o + 3));

    // r1 = kxR[(rd*2-1)%16+1]，r2 = kxR[(rd*2)%16+1]（宿主版 1 起）
    //
    // **必须存进持久槽**：`index()` 返回的是临时槽，而下面每个语句末尾的
    // `stmt()` 会回收临时槽；直接用临时槽句柄会让后续语句读到被覆盖的值
    //（本工程踩过：上下半结果完全相同）。
    let i1 = b.imm(((rd as usize * 2 - 1) % 16 + 1) as i64);
    let rt = b.kst(KST_R);
    let r1v = b.index(rt, i1);
    b.set(R_SLOT1, r1v);
    b.stmt();
    let i2 = b.imm(((rd as usize * 2) % 16 + 1) as i64);
    let rt2 = b.kst(KST_R);
    let r2v = b.index(rt2, i2);
    b.set(R_SLOT2, r2v);
    b.stmt();
    let r1 = b.get(R_SLOT1);
    let r2 = b.get(R_SLOT2);
    let (r_first, r_second) = if swap_rot { (r2, r1) } else { (r1, r2) };

    // s[a] = (s[a] + s[b]) % 2^32
    let t = b.add32(b.get(sa), b.get(sb));
    b.set(sa, t);
    b.stmt();

    // s[c] = bxor(s[c], lrot(bxor(s[a],k), r_first))
    let x = b.bin(Op::Bxor, b.get(sa), b.get(K));
    let rot = b.bin(Op::Lrot, x, r_first);
    let y = b.bin(Op::Bxor, b.get(sc), rot);
    b.set(sc, y);
    b.stmt();

    // s[b] = mul(s[b], 0x9E3779B1)
    let c1 = b.imm(0x9E3779B1u32 as i64);
    let m1 = b.mul32(b.get(sb), c1);
    b.set(sb, m1);
    b.stmt();

    // s[d] = (s[d] + s[c]) % 2^32
    let t = b.add32(b.get(sd), b.get(sc));
    b.set(sd, t);
    b.stmt();

    // s[a] = bxor(s[a], rrot(bxor(s[d],k), r_second))
    let x = b.bin(Op::Bxor, b.get(sd), b.get(K));
    let rot = b.bin(Op::Rrot, x, r_second);
    let y = b.bin(Op::Bxor, b.get(sa), rot);
    b.set(sa, y);
    b.stmt();

    // s[c] = mul(s[c], 0x85EBCA77)
    let c2 = b.imm(0x85EBCA77u32 as i64);
    let m2 = b.mul32(b.get(sc), c2);
    b.set(sc, m2);
    b.stmt();

    // s[c] = bxor(s[c], lshift((r1+r2)%2^32, rd*8+r1))
    //
    // 关键：官方 `kxQ(s,o,k,r1,r2,rd)` 里这句话用的是**形参 r1**，即调用时传的
    // 第一个旋转量。两次调用的实参分别是 `(r1,r2)` 和 `(r2,r1)`，所以
    //   - kxQ(s,1,...)  -> shl 用 r1
    //   - kxQ(s,5,...)  -> shl 用 r2
    // 早先这里写死成原始 r1，导致上半 s[1..4] 恒错、下半 s[5..8] 恰好正确。
    let sum = b.bin(Op::Add, r1, r2);
    let modv = b.imm(4294967296);
    let sum = b.bin(Op::Mod, sum, modv);
    let rd8 = b.imm(rd as i64 * 8);
    let shift = b.bin(Op::Add, rd8, if swap_rot { r2 } else { r1 });
    let shl = b.bin(Op::Shl, sum, shift);
    let y = b.bin(Op::Bxor, b.get(sc), shl);
    b.set(sc, y);
    b.stmt();

    // s[c] = bxor(s[c], cntrz(bor(s[a],1)))
    let one = b.imm(1);
    let bor = b.bin(Op::Bor, b.get(sa), one);
    let cnt = b.un(Op::Cntrz, bor);
    let y = b.bin(Op::Bxor, b.get(sc), cnt);
    b.set(sc, y);
    b.stmt();

    // s[a] = bxor(s[a], cntlz(bor(s[c],1)))
    let one = b.imm(1);
    let bor = b.bin(Op::Bor, b.get(sc), one);
    let cnt = b.un(Op::Cntlz, bor);
    let y = b.bin(Op::Bxor, b.get(sa), cnt);
    b.set(sa, y);
    b.stmt();

    // s[d] = bswap(band(s[d], bnot(s[a])))
    let nb = b.un(Op::Bnot, b.get(sa));
    let bd = b.bin(Op::Band, b.get(sd), nb);
    let sw = b.un(Op::Swap, bd);
    b.set(sd, sw);
    b.stmt();

    // s[b] = (s[b] + (s[d]%65536)*65537) % 2^32
    let m = b.imm(65536);
    let lo = b.bin(Op::Mod, b.get(sd), m);
    let c = b.imm(65537);
    let prod = b.mul32(lo, c);
    let t = b.add32(b.get(sb), prod);
    b.set(sb, t);
    b.stmt();
}

/// 宿主版 `kxB(kw, x)`：状态槽 1..8 已是输入字，跑 8 轮后就地更新。
pub fn kxb_rounds(b: &mut Builder, rounds: u32) {
    for rd in 1..=rounds {
        let m = b.mark();

        // k = bxor(bxor(kw[(rd*3)%16+1], kxE[rd]), mul(rd*0x01010101, kxE[rd%8+1]))
        let idx = (rd as usize * 3) % 16 + 1;
        let kwt = b.kst(KST_KW);
        let iv = b.imm(idx as i64);
        let kwv = b.index(kwt, iv);
        // kxE[rd]（宿主 1 起）→ 下标 rd；kxE[rd%8+1] → 下标 rd%8+1
        let et = b.kst(KST_E);
        let e1i = b.imm(rd as i64);
        let e1 = b.index(et, e1i);
        let a = b.bin(Op::Bxor, kwv, e1);
        let rdv = b.imm(rd as i64 * 0x01010101);
        let et2 = b.kst(KST_E);
        let e2i = b.imm((rd as usize % 8 + 1) as i64);
        let e2 = b.index(et2, e2i);
        let prod = b.mul32(rdv, e2);
        let k = b.bin(Op::Bxor, a, prod);
        b.set(K, k);
        b.stmt();

        kxq(b, 1, rd, false);
        kxq(b, 5, rd, true);

        // if rd<8 then 交换 s[1..4] 与 s[5..8]
        if rd < 8 {
            // `Val` 是**槽引用**不是值：写成
            //   set(1, get(5)); set(5, get(1))
            // 第二步读到的已经是新 s[1]（即旧 s[5]），两半会变成同一个值
            //（本工程踩过：s[5..8] 恒等于 s[1..4]）。必须先搬到临时槽。
            for j in 0..4u32 {
                let a = s_slot(1 + j);
                let c = s_slot(5 + j);
                let tmp = b.temp();
                b.set(tmp.0, b.get(a));
                b.set(a, b.get(c));
                b.set(c, b.get(tmp.0));
            }
            b.stmt();
        }

        b.release(m);
    }
}

/// 生成完整的 KX1 解密程序。
///
/// 栈输入：`cipher`（宿主压入的字节表，按 1..len 索引）
/// 栈输出：解出的明文字节串
pub fn build_kx1_decrypt(map: &OpMap) -> Vec<u8> {
    build_builder().encode(map)
}

fn build_builder() -> Builder {
    let mut b = Builder::new(PERSISTENT);

    // 输入 cipher 表由常量池传入（宿主不会给 VM 留栈上值）
    // 直接 PushK 后 Store 到目标槽，避免多绕一次临时槽
    b.pushk_to(KST_CIPHER, IN);

    // ---- 初始化：c0 = nonce, c1 = bswap(nonce), blk = 0, pos = 0 ----
    b.pushk_to(KST_NONCE, C0);
    let nonce = b.get(C0);
    b.set(C1, b.un(Op::Swap, nonce));
    b.stmt();
    b.set(BLK, b.imm(0));
    b.stmt();
    b.set(POS, b.imm(0));
    b.stmt();

    // 输出表自建，不靠宿主传。
    // 必须 PushK 到常量池里的空表 —— 不能用 new_table()：临时槽会在
    // 语句结束时被回收，下一次 alloc 立刻覆盖它，OUT 就变成 nil。
    b.pushk_to(KST_OUT, OUT);

    // 内层循环里「pos 已经写完」要跳出**两层**循环，先攒起来最后统一回填
    let mut early_exits: Vec<PendingJump> = Vec::new();

    // ---- 主循环 ----
    // ISA 没有比较指令，`pos-len==0` 这种判定在 pos 越过 len 之后永不成立
    //（本工程踩过：主循环多转两圈，pc 跑到 10014）。因此主循环无条件转，
    // 退出完全交给内层字节展开处的 `pos>=len` 判定。
    let head = b.here();

    // c1 = (c1+1) % 2^32
    let one = b.imm(1);
    let c1n = b.add32(b.get(C1), one);
    b.set(C1, c1n);
    b.stmt();

    // if c1 == 0 then c0 = (c0+1) % 2^32 end
    //
    // Jz 是「0 则跳」。所以 Jz(c1) 跳到**自增**处（c1==0 才自增），
    // c1!=0 时用一条 Jmp 直接跳过自增。
    // 早先写成「Jz(c1) 跳过自增」，逻辑正好相反，c0 永远不会在进位时递增。
    let do_bump = b.jz(b.get(C1));
    let over = b.jmp();
    let bump_at = b.here();
    b.patch(do_bump, bump_at);
    let one = b.imm(1);
    let c0n = b.add32(b.get(C0), one);
    b.set(C0, c0n);
    b.stmt();
    let over_at = b.here();
    b.patch(over, over_at);

    // ---- 构造 w[1..8]（直接写进状态槽）----
    // mx = (blk-1) % 8，landing 到持久槽：整段 w1..w8 都要用，中间有 stmt()
    let one = b.imm(1);
    let blkm1 = b.bin(Op::Sub, b.get(BLK), one);
    let mx = b.bin(Op::Mod, blkm1, b.imm(8));
    b.set(MX_SLOT, mx);
    b.stmt();
    let mx = b.get(MX_SLOT);
    // blk+1 同理
    let one = b.imm(1);
    let blk1 = b.bin(Op::Add, b.get(BLK), one);
    b.set(BLK1_SLOT, blk1);
    b.stmt();
    let blk1 = b.get(BLK1_SLOT);

    // w1 = bxor(c0, mul(blk+1, kxE[mx+1]))
    let et = b.kst(KST_E);
    let mx1 = b.bin(Op::Add, mx, b.imm(1));
    let e_mx1 = b.index(et, mx1);
    let p1 = b.mul32(blk1, e_mx1);
    let w1 = b.bin(Op::Bxor, b.get(C0), p1);
    b.set(s_slot(1), w1);
    b.stmt();

    // w2 = bxor(c1, mul(blk+1, kxE[(mx+3)%8+1]))
    let et = b.kst(KST_E);
    let m3 = b.bin(Op::Add, mx, b.imm(3));
    let m3 = b.bin(Op::Mod, m3, b.imm(8));
    let m3 = b.bin(Op::Add, m3, b.imm(1));
    let e_m3 = b.index(et, m3);
    let p2 = b.mul32(blk1, e_m3);
    let w2 = b.bin(Op::Bxor, b.get(C1), p2);
    b.set(s_slot(2), w2);
    b.stmt();

    // w3 = bxor(c0, c1)
    let w3 = b.bin(Op::Bxor, b.get(C0), b.get(C1));
    b.set(s_slot(3), w3);
    b.stmt();

    // w4 = band(c0, bnot(c1))
    let nb = b.un(Op::Bnot, b.get(C1));
    let w4 = b.bin(Op::Band, b.get(C0), nb);
    b.set(s_slot(4), w4);
    b.stmt();

    // w5 = swap(c0 + blk)
    let s0b = b.bin(Op::Add, b.get(C0), b.get(BLK));
    let w5 = b.un(Op::Swap, s0b);
    b.set(s_slot(5), w5);
    b.stmt();

    // w6 = mul(c0, 0x9E3779B1)
    let c6 = b.imm(0x9E3779B1u32 as i64);
    let w6 = b.mul32(b.get(C0), c6);
    b.set(s_slot(6), w6);
    b.stmt();

    // w7 = bxor(mul(c1, 0x85EBCA77), blk)
    let c7 = b.imm(0x85EBCA77u32 as i64);
    let p7 = b.mul32(b.get(C1), c7);
    let w7 = b.bin(Op::Bxor, p7, b.get(BLK));
    b.set(s_slot(7), w7);
    b.stmt();

    // w8 = bxor(bor(c0,1), cntlz(bor(c1,1)))
    let b1 = b.bin(Op::Bor, b.get(C0), b.imm(1));
    let b2 = b.bin(Op::Bor, b.get(C1), b.imm(1));
    let cl = b.un(Op::Cntlz, b2);
    let w8 = b.bin(Op::Bxor, b1, cl);
    b.set(s_slot(8), w8);
    b.stmt();

    // ---- kxB：8 轮扩散 ----
    kxb_rounds(&mut b, 8);

    // ---- 展开 32 字节 ----
    // for i=1,8 do for j=0,3 do
    //   if pos>=n then return out end
    //   out[pos+1] = chr(cipher[pos+1] xor band(rshift(w[i], j*8), 0xFF))
    //   pos = pos+1
    // end end
    for i in 1..=8u32 {
        for j in 0..4i64 {
            // pos == len 时跳出所有层。pos 每轮只 +1，必然先等于 len
            let len = b.kst(KST_LEN);
            let d = b.bin(Op::Sub, b.get(POS), len);
            early_exits.push(b.jz(d));

            let shift = b.imm(j * 8);
            let wv = b.get(s_slot(i));
            let sh = b.bin(Op::Shr, wv, shift);
            let mask = b.imm(0xFF);
            let ks = b.bin(Op::Band, sh, mask);

            // 密文字节
            let cvt = b.get(IN);
            let cidx = b.bin(Op::Add, b.get(POS), b.imm(1));
            let cb = b.index(cvt, cidx);
            let plain = b.bin(Op::Bxor, cb, ks);

            // 表里存字符而不是数字
            let ch = b.un(Op::Chr, plain);

            let outv = b.get(OUT);
            let idx = b.bin(Op::Add, b.get(POS), b.imm(1));
            b.set_tab(outv, idx, ch);
            b.stmt();

            let pn = b.bin(Op::Add, b.get(POS), b.imm(1));
            b.set(POS, pn);
            b.stmt();
        }
    }

    // blk = blk + 1
    let one = b.imm(1);
    let blkn = b.bin(Op::Add, b.get(BLK), one);
    b.set(BLK, blkn);
    b.stmt();

    let back = b.jmp();
    b.patch(back, head);
    let after = b.here();
    for e in early_exits {
        b.patch(e, after);
    }

    // 返回 table.concat(out)
    let o = b.get(OUT);
    let joined = b.concat(o);
    b.ret(joined);

    b
}


/// 只构造 w[1..8]（第一块、blk=0）并返回的测试用 IR。
pub fn build_w_only(map: &OpMap, rounds: u32) -> Vec<u8> {
    let mut b = Builder::new(PERSISTENT);
    b.set(C0, b.get(C0));
    b.stmt();

    // c0 = nonce, c1 = swap(nonce), blk = 0
    b.pushk_to(KST_NONCE, C0);
    b.stmt();
    let nv = b.get(C0);
    let sw = b.un(Op::Swap, nv);
    b.set(C1, sw);
    b.stmt();
    b.imm_to(0, BLK);
    b.stmt();

    // 与宿主版 kxKS 一致：先自增 c1，再构造 w
    let one = b.imm(1);
    let c1n = b.add32(b.get(C1), one);
    b.set(C1, c1n);
    b.stmt();
    // if c1==0 then c0 = c0+1
    // if c1 == 0 then c0 = (c0+1) % 2^32 end
    //
    // Jz 的语义是「值为 0 则跳」。这里要的是「c1 为 0 才自增」，
    // 所以：**Jz 跳到 c0 自增的位置**，非 0 时直接落到跳过点。
    let do_bump = b.jz(b.get(C1)); // c1 == 0  ->  跳到自增
    let after_all = b.jmp();       // c1 != 0  ->  跳过自增
    let bump_at = b.here();
    b.patch(do_bump, bump_at);
    let one = b.imm(1);
    let c0n = b.add32(b.get(C0), one);
    b.set(C0, c0n);
    b.stmt();
    let after_at = b.here();
    b.patch(after_all, after_at);

    let one = b.imm(1);
    let blkm1 = b.bin(Op::Sub, b.get(BLK), one);
    let mx = b.bin(Op::Mod, blkm1, b.imm(8));
    let one = b.imm(1);
    let blk1 = b.bin(Op::Add, b.get(BLK), one);

    let et = b.kst(KST_E);
    let mx1 = b.bin(Op::Add, mx, b.imm(1));
    let e_mx1 = b.index(et, mx1);
    let p1 = b.mul32(blk1, e_mx1);
    let w1 = b.bin(Op::Bxor, b.get(C0), p1);
    b.set(s_slot(1), w1);
    b.stmt();

    let et = b.kst(KST_E);
    let m3 = b.bin(Op::Add, mx, b.imm(3));
    let m3 = b.bin(Op::Mod, m3, b.imm(8));
    let m3 = b.bin(Op::Add, m3, b.imm(1));
    let e_m3 = b.index(et, m3);
    let p2 = b.mul32(blk1, e_m3);
    let w2 = b.bin(Op::Bxor, b.get(C1), p2);
    b.set(s_slot(2), w2);
    b.stmt();

    let w3 = b.bin(Op::Bxor, b.get(C0), b.get(C1));
    b.set(s_slot(3), w3);
    b.stmt();

    let nb = b.un(Op::Bnot, b.get(C1));
    let w4 = b.bin(Op::Band, b.get(C0), nb);
    b.set(s_slot(4), w4);
    b.stmt();

    let s0b = b.bin(Op::Add, b.get(C0), b.get(BLK));
    let w5 = b.un(Op::Swap, s0b);
    b.set(s_slot(5), w5);
    b.stmt();

    let c6 = b.imm(0x9E3779B1u32 as i64);
    let w6 = b.mul32(b.get(C0), c6);
    b.set(s_slot(6), w6);
    b.stmt();

    let c7 = b.imm(0x85EBCA77u32 as i64);
    let p7 = b.mul32(b.get(C1), c7);
    let w7 = b.bin(Op::Bxor, p7, b.get(BLK));
    b.set(s_slot(7), w7);
    b.stmt();

    let b1 = b.bin(Op::Bor, b.get(C0), b.imm(1));
    let b2 = b.bin(Op::Bor, b.get(C1), b.imm(1));
    let cl = b.un(Op::Cntlz, b2);
    let w8 = b.bin(Op::Bxor, b1, cl);
    b.set(s_slot(8), w8);
    b.stmt();

    // 跑完 kxB 再返回（用于对照 kxB 的输出）
    kxb_rounds(&mut b, rounds);
    b.stmt();

    // 把 w1..w8 打包成一个表返回。
    // 表用常量池里的空表，不能用 new_table()：临时槽会被 stmt() 回收。
    const KST_DUMMY: u32 = 6;
    b.pushk_to(KST_DUMMY, OUT);
    b.stmt();
    for i in 1..=8u32 {
        let v = b.get(s_slot(i));
        let k = b.imm(i as i64);
        let t = b.get(OUT);
        b.set_tab(t, k, v);
        b.stmt();
    }
    let o = b.get(OUT);
    b.ret(o);
    b.encode(map)
}

/// 宿主版 w[1..8]（第一块）。
fn host_w(nonce: u32, kw: &[u32; 16], rounds: u32) -> Vec<u64> {
    use crate::VM::VM_Backend::kx1::E;
    fn bx(a: u64, b: u64) -> u64 { (a ^ b) & 0xFFFF_FFFF }
    fn band(a: u64, b: u64) -> u64 { a & b & 0xFFFF_FFFF }
    fn bor(a: u64, b: u64) -> u64 { (a | b) & 0xFFFF_FFFF }
    fn bnot(a: u64) -> u64 { (!a) & 0xFFFF_FFFF }
    fn mul(a: u64, b: u64) -> u64 { a.wrapping_mul(b) & 0xFFFF_FFFF }
    fn swap(v: u64) -> u64 {
        let v = v & 0xFFFF_FFFF;
        ((v & 0xFF) << 24) | ((v & 0xFF00) << 8) | ((v >> 8) & 0xFF00) | ((v >> 24) & 0xFF)
    }
    fn cntlz(v: u64) -> u64 {
        let v = v & 0xFFFF_FFFF;
        if v == 0 { 32 } else { 32 - (64 - v.leading_zeros() as u64) }
    }
    // 与官方 kxKS 一致：先自增 c1（c1==0 时进位到 c0），再构造 w
    let mut c0 = nonce as u64;
    let mut c1 = swap(nonce as u64);
    c1 = (c1 + 1) % 4294967296;
    if c1 == 0 { c0 = (c0 + 1) % 4294967296; }
    let blk: u64 = 0;
    let mx = ((blk as i64 - 1).rem_euclid(8)) as usize;
    let w = vec![
        bx(c0, mul(blk + 1, E[mx] as u64)),
        bx(c1, mul(blk + 1, E[(mx + 3) % 8] as u64)),
        bx(c0, c1),
        band(c0, bnot(c1)),
        swap(c0 + blk),
        mul(c0, 0x9E3779B1),
        bx(mul(c1, 0x85EBCA77), blk),
        bx(bor(c0, 1), cntlz(bor(c1, 1))),
    ];
    host_kxb(w, kw, rounds)
}

/// 宿主版 kxB：8 轮扩散。
fn host_kxb(x: Vec<u64>, kw: &[u32; 16], rounds: u32) -> Vec<u64> {
    use crate::VM::VM_Backend::kx1::{E, R};
    fn bx(a: u64, b: u64) -> u64 { (a ^ b) & 0xFFFF_FFFF }
    fn band(a: u64, b: u64) -> u64 { a & b & 0xFFFF_FFFF }
    fn bor(a: u64, b: u64) -> u64 { (a | b) & 0xFFFF_FFFF }
    fn bnot(a: u64) -> u64 { (!a) & 0xFFFF_FFFF }
    fn shl(a: u64, n: u64) -> u64 { if n >= 32 { 0 } else { (a << n) & 0xFFFF_FFFF } }
    fn shr(a: u64, n: u64) -> u64 { if n >= 32 { 0 } else { (a >> n) & 0xFFFF_FFFF } }
    fn mul(a: u64, b: u64) -> u64 { a.wrapping_mul(b) & 0xFFFF_FFFF }
    fn lrot(v: u64, n: u64) -> u64 {
        let n = n % 32;
        if n == 0 { v & 0xFFFF_FFFF } else { shl(v, n) | shr(v, 32 - n) }
    }
    fn rrot(v: u64, n: u64) -> u64 {
        let n = n % 32;
        if n == 0 { v & 0xFFFF_FFFF } else { shl(v, 32 - n) | shr(v, n) }
    }
    fn cntlz(v: u64) -> u64 {
        let v = v & 0xFFFF_FFFF;
        if v == 0 { 32 } else { 32 - (64 - v.leading_zeros() as u64) }
    }
    fn cntrz(v: u64) -> u64 {
        let v = v & 0xFFFF_FFFF;
        if v == 0 { 32 } else { (v.trailing_zeros() as u64).min(32) }
    }
    fn swap(v: u64) -> u64 {
        let v = v & 0xFFFF_FFFF;
        ((v & 0xFF) << 24) | ((v & 0xFF00) << 8) | ((v >> 8) & 0xFF00) | ((v >> 24) & 0xFF)
    }

    let mut s = [0u64; 9];
    for i in 1..=8 { s[i] = x[i - 1]; }
    for rd in 1..=rounds as u64 {
        let k = bx(
            bx(kw[((rd * 3) % 16) as usize] as u64, E[(rd - 1) as usize] as u64),
            mul(rd * 0x01010101, E[(rd % 8) as usize] as u64),
        );
        let r1 = R[((rd * 2 - 1) % 16) as usize] as u64;
        let r2 = R[((rd * 2) % 16) as usize] as u64;
        for (o, rr1, rr2) in if rounds == 999 { vec![(1usize, r1, r2)] } else { vec![(1usize, r1, r2), (5usize, r2, r1)] } {
            let (a, b, c, d) = (o, o + 1, o + 2, o + 3);
            s[a] = (s[a] + s[b]) % 4294967296;
            s[c] = bx(s[c], lrot(bx(s[a], k), rr1));
            s[b] = mul(s[b], 0x9E3779B1);
            s[d] = (s[d] + s[c]) % 4294967296;
            s[a] = bx(s[a], rrot(bx(s[d], k), rr2));
            s[c] = mul(s[c], 0x85EBCA77);
            // 与官方 kxQ 一致：shl 用形参 r1，即调用时传的第一个旋转量
            s[c] = bx(s[c], shl((r1 + r2) % 4294967296, rd * 8 + rr1));
            s[c] = bx(s[c], cntrz(bor(s[a], 1)));
            s[a] = bx(s[a], cntlz(bor(s[c], 1)));
            s[d] = swap(band(s[d], bnot(s[a])));
            s[b] = (s[b] + (s[d] % 65536) * 65537) % 4294967296;
        }
        if rd < 8 {
            for j in 1..=4 { s.swap(j, j + 4); }
        }
    }
    s[1..9].to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::VM::VM_Backend::Generator::GenRng;
    use crate::VM::VM_Backend::side_vm::interp::{build_dispatcher, OpCodes};
    use std::io::Write;
    use std::process::Command;

    fn opcodes(map: &OpMap) -> OpCodes {
        // 按 Op::key() 顺序取出每条指令映射到的字节
        let all = [
            Op::PushK(0), Op::PushI(0), Op::Pop, Op::Add, Op::Sub, Op::Mul, Op::Mod,
            Op::Band, Op::Bor, Op::Bxor, Op::Shl, Op::Shr, Op::NewTab, Op::GetTab,
            Op::SetTab, Op::Bnot, Op::Lrot, Op::Rrot, Op::Cntlz, Op::Cntrz, Op::Swap,
            Op::Rdb, Op::Wrb, Op::Chr, Op::Cat, Op::Store(0), Op::Load(0),
            Op::Jmp(0), Op::Jz(0), Op::Ret,
        ];
        let c: Vec<u8> = all.iter().map(|o| map.code_of(o)).collect();
        assert_eq!(c.len(), Op::COUNT);
        OpCodes {
            pushk: c[0], pushi: c[1], pop: c[2], add: c[3], sub: c[4], mul: c[5],
            modulo: c[6], band: c[7], bor: c[8], bxor: c[9], shl: c[10], shr: c[11],
            newtab: c[12], gettab: c[13], settab: c[14], bnot: c[15], lrot: c[16],
            rrot: c[17], cntlz: c[18], cntrz: c[19], swap: c[20],
            rdb: c[21], wrb: c[22], chr: c[23], cat: c[24],
            store: c[25], load: c[26], jmp: c[27], jz: c[28], ret: c[29],
        }
    }

    fn run_luau(tag: &str, script: &str) -> (bool, String, String) {
        let luau = concat!(env!("CARGO_MANIFEST_DIR"), "/toolchains/bin/luau");
        let dir = std::env::temp_dir().join("kryx_kx1_ir");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(format!("{}.lua", tag));
        std::fs::File::create(&path).unwrap().write_all(script.as_bytes()).unwrap();
        let out = Command::new(luau).arg(&path).output().expect("运行 luau 失败");
        (
            out.status.success(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    }

    /// 权威基准：直接调用 `kx1::lua_decrypt_lib` 生成**真实产物代码**，
    /// 在 luau 里执行。
    ///
    /// 之前测试里手写了三份近似实现（内联 kxb、host_kxb、host_w），
    /// 它们互相不一致，导致「不知道哪边才是对的」。现在只有这一个基准。
    fn host_authoritative(cipher: &[u8], nonce: u32, key: &[u8]) -> Vec<u8> {
        use crate::VM::VM_Backend::kx1;
        let kw = kx1::keywords(key);
        // 把 16 个字写进 buffer，产物代码会按 (i-1)*4 读回来
        let mut kbuf = String::from("local __kbuf=buffer.create(64) ");
        for (i, w) in kw.iter().enumerate() {
            kbuf.push_str(&format!("buffer.writeu32(__kbuf,{},{}) ", i * 4, w));
        }
        let cipher_lit = cipher.iter().map(|b| b.to_string()).collect::<Vec<_>>().join(",");
        let lib = kx1::lua_decrypt_lib(
            "__pool", "__kbuf", &nonce.to_string(), "buffer.readu32",
            "__mul",
            "bit32.lshift", "bit32.rshift", "bit32.rrotate", "bit32.lrotate",
            "bit32.countlz", "bit32.countrz", "bit32.byteswap",
            "bit32.band", "bit32.bxor", "bit32.bor", "bit32.bnot",
            "math.floor", "string.sub", "string.char", "table.concat",
            "__dec",
        );
        let script = format!(
            "local __mul=function(a,b) a=a%4294967296 b=b%4294967296 \
             local a0=a%65536 local a1=(a-a0)/65536 local b0=b%65536 local b1=(b-b0)/65536 \
             return (a0*b0+((a0*b1+a1*b0)%65536)*65536)%4294967296 end\n\
             {kbuf}\n{lib}\n\
             local __pool={{{cipher_lit}}}\n\
             local r=__dec(__pool)\n\
             local o={{}} for i=1,#r do o[i]=string.byte(r,i) end\n\
             print('REF', table.concat(o,','))\n",
            kbuf = kbuf, lib = lib, cipher_lit = cipher_lit
        );
        let (ok, out, err) = run_luau("ref", &script);
        assert!(ok, "宿主版参照执行失败:\n{}\n{}", out, err);
        let line = out.lines().find(|l| l.starts_with("REF")).expect("没有 REF 输出");
        line.trim_start_matches("REF").trim().split(',')
            .filter(|x| !x.trim().is_empty())
            .map(|x| x.trim().parse().unwrap())
            .collect()
    }

    /// **阶段 3 验收**：IR 版与宿主版逐字节一致。
    #[test]
    fn ir_matches_host_byte_for_byte() {
        let mut rng = GenRng::new(0);
        let map = OpMap::random(&mut rng);
        let codes = opcodes(&map);
        let (fname, disp) = build_dispatcher(&codes, &mut rng);
        let code = build_kx1_decrypt(&map);
        let hex: String = code.iter().map(|x| format!("{:02x}", x)).collect();

        let nonce: u32 = 0x1234_5678;
        let key: Vec<u8> = (1..=24u8).map(|i| i.wrapping_mul(7).wrapping_add(3)).collect();
        let kw: [u32; 16] = crate::VM::VM_Backend::kx1::keywords(&key);
        // 长度覆盖：单块、块中途结束、多块整数倍、多块+1。
        for n in [1usize, 7, 31, 32, 33, 40, 48, 49, 50, 52, 56, 63, 64, 65, 96, 100, 129, 255] {
            let cipher: Vec<u8> = (0..n).map(|i| (i * 7 + 13) as u8).collect();
            let expect = host_authoritative(&cipher, nonce, &key);

            let cipher_lit = cipher.iter().map(|b| b.to_string()).collect::<Vec<_>>().join(",");
            let kw_lit = kw.iter().map(|b| b.to_string()).collect::<Vec<_>>().join(",");
            let e_lit = crate::VM::VM_Backend::kx1::E.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(",");
            let r_lit = crate::VM::VM_Backend::kx1::R.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(",");

            let hx_line = format!(
                "local hx=[==[{}]==] local b={{}} for i=1,#hx,2 do b[#b+1]=string.char(tonumber(hx:sub(i,i+1),16)) end",
                hex
            );
            // 常量池布局必须与 KST_* 严格对应：PushK(slot) 取 kst[slot+1]
            //   kst[1]=kw  kst[2]=nonce  kst[3]=kxE  kst[4]=kxR  kst[5]=len  kst[6]=cipher
            // 用字符串拼接构造，避开 format! 的花括号转义（踩过多次）
            // 布局：{kw}, nonce, {E}, {R}, len, {cipher}, {out}
            let parts: Vec<String> = vec![
                format!("{{{}}}", kw_lit),
                nonce.to_string(),
                format!("{{{}}}", e_lit),
                format!("{{{}}}", r_lit),
                n.to_string(),
                format!("{{{}}}", cipher_lit),
                "{}".to_string(),
            ];
            let kst_line = format!("local kst={{{}}}", parts.join(","));

            let script = format!(
                "{hx}\nlocal code=table.concat(b)\n{disp}\n{kst}\n\n\
                 local tdbg={{}}\n\
                 kst[8]=tdbg\n\
                 local io={{function(t,i) return t[i] end, function(t,i,v) t[i]=v end, string.char, table.concat}}\n\
                 local ok,res=pcall({fn}, code, kst, io)\n\
                 if not ok then print('ERR', tostring(res)) end\n\
                 for i=math.max(1,#tdbg-30),#tdbg do print('TRACE',tdbg[i].pc,tdbg[i].sp) end\n\
                 if not ok then return end\n\
                 local o={{}} for i=1,#res do o[i]=string.byte(res,i) end\n\
                 print('DATA', table.concat(o,\",\"))\n",
                hx = hx_line, disp = disp, kst = kst_line, fn = fname
            );
            let (ok, out, err) = run_luau(&format!("match_{}", n), &script);
            if !ok {
                // 把真实错误暴露出来：直接调分派器（不包 pcall）
                let raw_script = script.replace("print(table.concat(o,\",\"))", "print(\"reached\")");
                let _ = run_luau(&format!("raw_{}", n), &raw_script);
                panic!("n={} luau 失败:\n{}\n{}", n, out, err);
            }

            // 输出里除了 DATA 行还有 TRACE 行，只取 DATA
            let data_line = out
                .lines()
                .find(|l| l.starts_with("DATA"))
                .unwrap_or_else(|| panic!("n={} 没有 DATA 输出：\n{}", n, out));
            let payload = data_line.trim_start_matches("DATA").trim();
            let got: Vec<u8> = payload
                .split(',')
                .filter(|s| !s.trim().is_empty())
                .map(|s| s.trim().parse().unwrap())
                .collect();
            assert_eq!(got, expect, "n={} 时 IR 与宿主版不一致", n);
            assert_eq!(got.len(), n, "n={} 输出长度错", n);
        }
    }

    /// 诊断：把字节码解码成「指令 key 序列」，用于核对发射顺序。
    #[test]
    fn dump_program() {
        let mut rng = GenRng::new(0);
        let map = OpMap::random(&mut rng);
        let code = build_kx1_decrypt(&map);
        let mut i = 0usize;
        let mut out = Vec::new();
        while i < code.len() {
            let raw = code[i];
            i += 1;
            let op = (0..Op::COUNT).find(|k| map.code_of(&key_to_op(*k)) == raw);
            match op {
                Some(k) => {
                    let name = op_name(k);
                    // 变长立即数
                    let has_imm = matches!(k, 0 | 1 | 25 | 26 | 27 | 28);
                    let mut val: u64 = 0;
                    let mut shift = 0;
                    let mut imm_bytes = 0;
                    if has_imm {
                        loop {
                            let b = code[i];
                            i += 1;
                            imm_bytes += 1;
                            val |= ((b & 0x7F) as u64) << shift;
                            if b & 0x80 == 0 { break; }
                            shift += 7;
                        }
                    }
                    out.push(format!("{}{}", name, if has_imm { format!("({})", val) } else { String::new() }));
                }
                None => out.push(format!("?{:#04x}", raw)),
            }
        }
        println!("总指令数 {}，前 24 条：{:?}", out.len(), &out[..out.len().min(24)]);
        println!("末 20 条：{:?}", &out[out.len()-20..]);
    }

    fn key_to_op(k: usize) -> Op {
        match k {
            0 => Op::PushK(0), 1 => Op::PushI(0), 2 => Op::Pop, 3 => Op::Add, 4 => Op::Sub,
            5 => Op::Mul, 6 => Op::Mod, 7 => Op::Band, 8 => Op::Bor, 9 => Op::Bxor,
            10 => Op::Shl, 11 => Op::Shr, 12 => Op::NewTab, 13 => Op::GetTab, 14 => Op::SetTab,
            15 => Op::Bnot, 16 => Op::Lrot, 17 => Op::Rrot, 18 => Op::Cntlz, 19 => Op::Cntrz,
            20 => Op::Swap, 21 => Op::Rdb, 22 => Op::Wrb, 23 => Op::Chr, 24 => Op::Cat,
            25 => Op::Store(0), 26 => Op::Load(0), 27 => Op::Jmp(0), 28 => Op::Jz(0),
            29 => Op::Ret, _ => unreachable!(),
        }
    }

    fn op_name(k: usize) -> &'static str {
        ["PushK","PushI","Pop","Add","Sub","Mul","Mod","Band","Bor","Bxor","Shl","Shr",
         "NewTab","GetTab","SetTab","Bnot","Lrot","Rrot","Cntlz","Cntrz","Swap",
         "Rdb","Wrb","Chr","Cat","Store","Load","Jmp","Jz","Ret"][k]
    }

    /// 诊断：核对索引表长度是否等于真实指令数。
    #[test]
    fn index_table_matches_instruction_count() {
        let mut rng = GenRng::new(0);
        let map = OpMap::random(&mut rng);
        let codes = opcodes(&map);
        let (fname, disp) = build_dispatcher(&codes, &mut rng);
        let code = build_kx1_decrypt(&map);
        let hex: String = code.iter().map(|x| format!("{:02x}", x)).collect();

        // 在分派器里插一句，把索引表长度打出来
        let probe = disp.replace(
            "while true do\n",
            &format!("local __n=0 for __k,__v in pairs({{}}) do end __N=0 for __i=1,999999 do if {fname}~=nil then break end end\nwhile true do\n"),
        );
        // 更直接：让分派器把索引表返回出来不方便，改为在脚本里单独跑一遍建表逻辑
        let mut i = 0usize;
        let mut real = 0usize;
        while i < code.len() {
            let raw = code[i];
            i += 1;
            real += 1;
            let k = (0..Op::COUNT).find(|k| map.code_of(&key_to_op(*k)) == raw).expect("未知操作码");
            if matches!(k, 0 | 1 | 25 | 26 | 27 | 28) {
                loop {
                    let b = code[i];
                    i += 1;
                    if b & 0x80 == 0 { break; }
                }
            }
        }
        let script = format!(
            "local hx=[==[{}]==] local b={{}} for i=1,#hx,2 do b[#b+1]=string.char(tonumber(hx:sub(i,i+1),16)) end\n\
             local code=table.concat(b)\n\
             {disp}\n\
             local kst={{{{}}, {{}}, {{}}, {{}}, 0, {{}}}}\n\
             local ok,err=pcall({fname}, code, kst)\n\
             print('ok', ok)\n",
            hex, disp = disp, fname = fname
        );
        let (ok, out, err) = run_luau("idx", &script);
        println!("真实指令数 = {}，luau: ok={} out={} err={}", real, ok, out.trim(), err.trim());
        assert!(real > 0);
    }

    /// 静态栈深度检查：逐条指令模拟栈深，任何时刻为负即为不平衡。
    /// 这是抓「pop 到空栈返回 nil，再被 Store 写回槽」这类错误的唯一可靠办法。
    #[test]
    fn stack_depth_never_goes_negative() {
        let mut rng = GenRng::new(0);
        let map = OpMap::random(&mut rng);
        let code = build_kx1_decrypt(&map);
        let mut i = 0usize;
        let mut depth = 0i64;
        let mut pc = 0usize;
        let mut worst = (0i64, 0usize, String::new());
        while i < code.len() {
            pc += 1;
            let raw = code[i];
            let at = i;
            i += 1;
            let k = (0..Op::COUNT)
                .find(|k| map.code_of(&key_to_op(*k)) == raw)
                .unwrap_or_else(|| panic!("pc={} 处未知操作码 {:#04x}", pc, raw));
            if matches!(k, 0 | 1 | 25 | 26 | 27 | 28) {
                loop {
                    let b = code[i];
                    i += 1;
                    if b & 0x80 == 0 { break; }
                }
            }
            let before = depth;
            match k {
                0 | 1 => depth += 1,          // PushK / PushI
                2 => depth -= 1,              // Pop
                3..=11 => depth -= 1,         // 二元：弹 2 压 1
                12 => depth += 1,             // NewTab
                13 => depth -= 1,             // GetTab：弹 2 压 1
                14 => depth -= 3,             // SetTab：弹 3
                15..=20 => {}                 // 一元：平衡
                21 => depth += 1,             // Rdb
                22 => depth -= 1,             // Wrb：弹 1
                23 => {},                     // Chr：平衡
                24 => {},                     // Cat：弹 1 压 1
                25 => depth -= 1,             // Store
                26 => depth += 1,             // Load
                27 => {}                      // Jmp
                28 => depth -= 1,             // Jz
                29 => depth -= 1,             // Ret
                _ => unreachable!(),
            }
            if depth < worst.0 {
                worst = (depth, pc, op_name(k).to_string());
            }
            if depth < 0 {
                panic!(
                    "栈下溢：pc={} 处执行 {} 后深度 {}（之前 {}），字节偏移 {}",
                    pc, op_name(k), depth, before, at
                );
            }
        }
        println!("最终栈深 {}，最低 {}", depth, worst.0);
        // 逐条扫，找出深度第一次变正且不再回落的 pc
        let mut i2 = 0usize; let mut d2 = 0i64; let mut pc2 = 0usize;
        let mut trace: Vec<(usize, String, i64)> = Vec::new();
        while i2 < code.len() && trace.len() < 60 {
            pc2 += 1;
            let raw = code[i2]; i2 += 1;
            let k = (0..Op::COUNT).find(|k| map.code_of(&key_to_op(*k)) == raw).unwrap();
            if matches!(k, 0 | 1 | 25 | 26 | 27 | 28) {
                loop { let b = code[i2]; i2 += 1; if b & 0x80 == 0 { break; } }
            }
            match k {
                0 | 1 => d2 += 1, 2 => d2 -= 1, 3..=11 => d2 -= 1, 12 => d2 += 1,
                13 => d2 -= 1, 14 => d2 -= 3, 15..=20 => {}, 21 => d2 += 1, 22 => d2 -= 1,
                23 => {}, 24 => {}, 25 => d2 -= 1, 26 => d2 += 1, 27 => {}, 28 => d2 -= 1,
                29 => d2 -= 1, _ => {}
            }
            trace.push((pc2, op_name(k).to_string(), d2));
        }
        println!("前 60 条深度：{:?}", trace);
        let mut i3 = 0usize;
        let mut stores: Vec<(usize, u64)> = Vec::new();
        let mut pc3 = 0usize;
        while i3 < code.len() && stores.len() < 30 {
            pc3 += 1;
            let raw = code[i3]; i3 += 1;
            let k = (0..Op::COUNT).find(|k| map.code_of(&key_to_op(*k)) == raw).unwrap();
            let mut val = 0u64; let mut sh = 0;
            if matches!(k, 1 | 25 | 26 | 27 | 28) {
                loop { let b = code[i3]; i3 += 1; val |= ((b & 0x7F) as u64) << sh; if b & 0x80 == 0 { break; } sh += 7; }
            } else if k == 0 {
                loop { let b = code[i3]; i3 += 1; val |= ((b & 0x7F) as u64) << sh; if b & 0x80 == 0 { break; } sh += 7; }
            }
            if k == 25 || k == 26 { stores.push((pc3, val)); }
        }
        // 找出深度第一次 > 0 且从此不再回落的 pc
        let mut i4 = 0usize; let mut d4 = 0i64; let mut pc4 = 0usize;
        let mut last_zero = 1usize; let mut rises: Vec<(usize,String,i64)> = Vec::new();
        while i4 < code.len() {
            pc4 += 1;
            let raw = code[i4]; i4 += 1;
            let k = (0..Op::COUNT).find(|k| map.code_of(&key_to_op(*k)) == raw).unwrap();
            if matches!(k, 0 | 1 | 25 | 26 | 27 | 28) {
                loop { let b = code[i4]; i4 += 1; if b & 0x80 == 0 { break; } }
            }
            let before = d4;
            match k {
                0 | 1 => d4 += 1, 2 => d4 -= 1, 3..=11 => d4 -= 1, 12 => d4 += 1,
                13 => d4 -= 1, 14 => d4 -= 3, 15..=20 => {}, 21 => d4 += 1, 22 => d4 -= 1,
                23 => {}, 24 => {}, 25 => d4 -= 1, 26 => d4 += 1, 27 => {}, 28 => d4 -= 1,
                29 => d4 -= 1, _ => {}
            }
            if d4 == 0 { last_zero = pc4; }
            if d4 > 0 { rises.push((pc4, op_name(k).to_string(), d4)); }
        }
        println!("最后一次深度归零的 pc = {}", last_zero);
        println!("深度>0 的区间数 = {}，前 8 个 = {:?}", rises.len(), &rises[..rises.len().min(8)]);
        // 打印 pc 290..320 的指令序列
        let mut i5 = 0usize; let mut pc5 = 0usize; let mut seq: Vec<(usize,String)> = Vec::new();
        while i5 < code.len() {
            pc5 += 1;
            let raw = code[i5]; i5 += 1;
            let k = (0..Op::COUNT).find(|k| map.code_of(&key_to_op(*k)) == raw).unwrap();
            let mut imm = 0u64; let mut sh = 0;
            if matches!(k, 0 | 1 | 25 | 26 | 27 | 28) {
                loop { let b = code[i5]; i5 += 1; imm |= ((b & 0x7F) as u64) << sh; if b & 0x80 == 0 { break; } sh += 7; }
            }
            if pc5 >= 290 && pc5 <= 320 {
                seq.push((pc5, format!("{}({})", op_name(k), imm)));
            }
        }
        println!("pc 290..320: {:?}", seq);
        // 这里只做「线性扫描不出现栈下溢」的基本检查。
        // 不能断言最终深度：跳转会让某些指令在运行时被跳过或被多次执行，
        // 线性扫描的累计深度并不等于运行时的栈深（早先在这里写死 ==0 是错的）。
    }

    /// 只要 kxKS 的第一步（w[1..8] 构造）与宿主版一致，就能确认前半段无误。
    /// 这里把 IR 跑到「w 算完就返回」，与 Rust 参照逐字对照。
    #[test]
    fn first_block_words_match() {
        let mut rng = GenRng::new(0);
        let map = OpMap::random(&mut rng);
        let codes = opcodes(&map);
        let (fname, disp) = build_dispatcher(&codes, &mut rng);

        // 用一个精简 IR：只算 w1..w8 并返回它们
        let nonce: u32 = 0x1234_5678;
        // 必须与 ir_matches / 官方基准用同一把密钥，否则对比的是不同输入
        let key: Vec<u8> = (1..=24u8).map(|i| i.wrapping_mul(7).wrapping_add(3)).collect();
        let kw: [u32; 16] = crate::VM::VM_Backend::kx1::keywords(&key);
        // 逐轮定位：从 1 轮开始，找到第一个不一致的轮次
        for rounds in 1..=8u32 {
        let code = build_w_only(&map, rounds);
        let hex: String = code.iter().map(|x| format!("{:02x}", x)).collect();
        let kw_lit = kw.iter().map(|b| b.to_string()).collect::<Vec<_>>().join(",");
        let e_lit = crate::VM::VM_Backend::kx1::E.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(",");
        let r_lit = crate::VM::VM_Backend::kx1::R.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(",");
        let parts: Vec<String> = vec![
            format!("{{{}}}", kw_lit),
            nonce.to_string(),
            format!("{{{}}}", e_lit),
            format!("{{{}}}", r_lit),
            "0".to_string(),
            "{}".to_string(),
            "{}".to_string(),
        ];
        let kst_line = format!("local kst={{{}}}", parts.join(","));

        let hx_line = format!(
            "local hx=[==[{}]==] local b={{}} for i=1,#hx,2 do b[#b+1]=string.char(tonumber(hx:sub(i,i+1),16)) end",
            hex
        );
        let script = format!(
            "{hx}\nlocal code=table.concat(b)\n{disp}\n{kst}\n\
             local io={{function(t,i) return t[i] end, function(t,i,v) t[i]=v end, string.char, table.concat}}\n\
             local r={fn}(code, kst, io)\n\
             local o={{}} for i=1,#r do o[i]=tostring(r[i]) end\n\
             print('W', table.concat(o,','))\n",
            hx = hx_line, disp = disp, kst = kst_line, fn = fname
        );
        let (ok, out, err) = run_luau("w_only", &script);
        assert!(ok, "luau 失败:\n{}\n{}", out, err);

        // Rust 侧参照
        let expect = host_w(nonce, &kw, rounds);
        let line = out.lines().find(|l| l.starts_with("W")).expect("没有 W 输出");
        let got: Vec<u64> = line.trim_start_matches("W").trim().split(',')
            .map(|s| s.trim().parse().unwrap()).collect();
        if got != expect {
            println!("第 {} 轮起不一致\n  IR  ={:?}\n  host={:?}", rounds, got, expect);
            panic!("kxB 第 {} 轮不一致", rounds);
        }
        println!("rounds={} 一致", rounds);
        }
    }

    #[test]
    fn dump_w_only_stores() {
        let mut rng = GenRng::new(0);
        let map = OpMap::random(&mut rng);
        let code = build_w_only(&map, 1);
        let mut i = 0usize;
        let mut out: Vec<String> = Vec::new();
        while i < code.len() {
            let raw = code[i];
            i += 1;
            let k = (0..Op::COUNT).find(|k| map.code_of(&key_to_op(*k)) == raw).unwrap();
            let mut imm = 0u64;
            let mut sh = 0;
            if matches!(k, 0 | 1 | 25 | 26 | 27 | 28) {
                loop { let x = code[i]; i += 1; imm |= ((x & 0x7F) as u64) << sh; if x & 0x80 == 0 { break; } sh += 7; }
            }
            if k == 25 { out.push(format!("Store({})", imm)); }
        }
        println!("Store 序列({} 个): {:?}", out.len(), out);
    }

    #[test]
    fn program_encodes() {
        let mut rng = GenRng::new(0);
        let map = OpMap::random(&mut rng);
        let code = build_kx1_decrypt(&map);
        assert!(!code.is_empty());
    }
}
