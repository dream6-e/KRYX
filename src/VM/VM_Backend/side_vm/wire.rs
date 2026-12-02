// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
//! 副 VM 线格式（方案 §4）：段表 + 段体。
//!
//! 设计约束（来自《副VM拆分方案.md》）：
//! - 只用于定位，**不做任何完整性校验**（无 CRC / 无长度比对 / 无魔数验证）。
//! - 段类型编号每产物由 `rng` 重排，不固定。
//! - 全部小端，段体之间无对齐。

use crate::VM::VM_Backend::Generator::GenRng;

/// 段类型。线上落地的编号由 [`SegIds`] 决定，不是下面的顺序值。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Seg {
    /// 输入侧：载荷字节（base85 解出的密文流）
    Payload,
    /// 输入侧：宿主随机种子
    Seed,
    /// 输出侧：主 proto 还原结果
    Proto,
    /// 输出侧：字符串池
    Str,
    /// 输出侧：数字池
    Num,
    /// 输出侧：报错格式串与分派常量
    Err,
    /// 输出侧：填充物，读取方直接跳过
    Pad,
}

impl Seg {
    pub const ALL: [Seg; 7] = [
        Seg::Payload, Seg::Seed, Seg::Proto, Seg::Str, Seg::Num, Seg::Err, Seg::Pad,
    ];
}

/// 段类型 → 线上编号 的映射。每份产物重排一次。
#[derive(Clone, Debug)]
pub struct SegIds {
    payload: u8,
    seed: u8,
    proto: u8,
    str_: u8,
    num: u8,
    err: u8,
    pad: u8,
}

impl SegIds {
    /// 从 rng 里抽 7 个互不相同的编号（0..=255），刻意打乱与 [`Seg::ALL`] 的顺序关系。
    pub fn random(rng: &mut GenRng) -> Self {
        let mut pool: Vec<u8> = (0..=255u8).collect();
        rng.shuffle(&mut pool);
        Self {
            payload: pool[0],
            seed: pool[1],
            proto: pool[2],
            str_: pool[3],
            num: pool[4],
            err: pool[5],
            pad: pool[6],
        }
    }

    pub fn of(&self, seg: Seg) -> u8 {
        match seg {
            Seg::Payload => self.payload,
            Seg::Seed => self.seed,
            Seg::Proto => self.proto,
            Seg::Str => self.str_,
            Seg::Num => self.num,
            Seg::Err => self.err,
            Seg::Pad => self.pad,
        }
    }

    /// 反查：线上编号 → 段类型。未登记的编号返回 None（调用方按「未知段」跳过）。
    pub fn seg_of(&self, id: u8) -> Option<Seg> {
        Seg::ALL.into_iter().find(|s| self.of(*s) == id)
    }

    /// 反查表的 Lua 字面量：`[线上编号] = 记号`。
    ///
    /// **记号是 [`Self::token`] 的产物，不是 [`Seg`] 的判别值。** 判别值从 0 起，
    /// 其中 `Seg::Payload` 是 0，而 `want == 0` 与读取器「找不到」的 `nil` 语义
    /// 容易混淆；改用 1 起的记号让两侧都无歧义。
    pub fn lua_lookup(&self, rng: &mut GenRng) -> String {
        let mut parts = Vec::new();
        for seg in Seg::ALL {
            let key = rng.format_num(self.of(seg) as i64);
            parts.push(format!("[{}]={}", key, rng.format_num(Self::token(seg) as i64)));
        }
        format!("{{{}}}", parts.join(","))
    }

    /// 段在读取器里的记号（1 起，与 [`Seg`] 的判别值无关）。
    pub fn token(seg: Seg) -> u8 {
        seg as u8 + 1
    }
}

/// 线格式的头部尺寸：1 字节版本 + 1 字节段数。
pub const HEADER_LEN: usize = 2;
/// 段表每一项的尺寸：1 字节类型 + 3 字节长度（u24 小端）。
pub const SEG_ENTRY_LEN: usize = 4;
/// 单个段体的上限（u24）。
pub const MAX_BODY: usize = 0xFF_FFFF;

/// 段体写入器：按顺序收集，最后拼成完整 buffer。
pub struct WireBuilder {
    version: u8,
    ids: SegIds,
    bodies: Vec<(Seg, Vec<u8>)>,
}

impl WireBuilder {
    /// `version` 建议由调用方随机取 `0x10..=0x7F`，唯一用途是让布局不像固定魔数。
    pub fn new(version: u8, ids: SegIds) -> Self {
        Self { version, ids, bodies: Vec::new() }
    }

    /// 追加一个段。同一 `Seg` 重复追加时按调用顺序全部保留（读取方自行取舍）。
    pub fn push(&mut self, seg: Seg, body: Vec<u8>) {
        assert!(body.len() <= MAX_BODY, "段体超过 u24 上限");
        self.bodies.push((seg, body));
    }

    pub fn len(&self) -> usize {
        HEADER_LEN
            + SEG_ENTRY_LEN * self.bodies.len()
            + self.bodies.iter().map(|(_, b)| b.len()).sum::<usize>()
    }

    pub fn is_empty(&self) -> bool {
        self.bodies.is_empty()
    }

    /// 拼成最终字节流。
    pub fn finish(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.len());
        out.push(self.version);
        out.push(self.bodies.len() as u8);

        // 段表
        for (seg, body) in &self.bodies {
            out.push(self.ids.of(*seg));
            let len = body.len();
            out.push((len & 0xFF) as u8);
            out.push(((len >> 8) & 0xFF) as u8);
            out.push(((len >> 16) & 0xFF) as u8);
        }

        // 段体
        for (_, body) in &self.bodies {
            out.extend_from_slice(body);
        }
        out
    }
}

/// 解出的一个段：段体在原始字节流中的区间。
#[derive(Clone, Copy, Debug)]
pub struct RawSeg {
    pub seg: Seg,
    pub off: usize,
    pub len: usize,
}

/// Rust 侧的解码器，**仅供单测核对**。产物里跑的是 `lua_reader` 生成的 Lua 版，
/// 两者必须逐字节一致。不做校验，越界读到哪个算哪个。
pub fn decode(bytes: &[u8], ids: &SegIds) -> (u8, Vec<RawSeg>) {
    if bytes.len() < HEADER_LEN {
        return (0, Vec::new());
    }
    let version = bytes[0];
    let n = bytes[1] as usize;
    let mut segs = Vec::with_capacity(n);
    let mut p = HEADER_LEN;
    let mut entries = Vec::with_capacity(n);
    for _ in 0..n {
        if p + SEG_ENTRY_LEN > bytes.len() {
            break;
        }
        let id = bytes[p];
        let len = bytes[p + 1] as usize
            | ((bytes[p + 2] as usize) << 8)
            | ((bytes[p + 3] as usize) << 16);
        entries.push((id, len));
        p += SEG_ENTRY_LEN;
    }
    let mut body_at = p;
    for (id, len) in entries {
        if let Some(seg) = ids.seg_of(id) {
            segs.push(RawSeg { seg, off: body_at, len });
        }
        body_at += len;
    }
    (version, segs)
}

// ---- 段体内部的编码原语（副 VM 输出侧要用）----

/// 写入 `u32`（小端）。
pub fn put_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

/// 写入 `f64`（小端）。
pub fn put_f64(out: &mut Vec<u8>, v: f64) {
    out.extend_from_slice(&v.to_le_bytes());
}

/// 写入长度前缀字节串：`u32 len` + bytes。
pub fn put_bytes(out: &mut Vec<u8>, b: &[u8]) {
    put_u32(out, b.len() as u32);
    out.extend_from_slice(b);
}

/// 把字符串池编码成 `STR` 段体：`u32 count` + 每项 `u32 len + bytes`。
pub fn encode_str_pool(items: &[Vec<u8>]) -> Vec<u8> {
    let mut out = Vec::new();
    put_u32(&mut out, items.len() as u32);
    for it in items {
        put_bytes(&mut out, it);
    }
    out
}

/// 把数字池编码成 `NUM` 段体：`u32 count` + 每项 `f64`。
pub fn encode_num_pool(items: &[f64]) -> Vec<u8> {
    let mut out = Vec::new();
    put_u32(&mut out, items.len() as u32);
    for it in items {
        put_f64(&mut out, *it);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixed_ids() -> SegIds {
        SegIds {
            payload: 7,
            seed: 3,
            proto: 91,
            str_: 12,
            num: 200,
            err: 44,
            pad: 5,
        }
    }

    #[test]
    fn header_is_two_bytes_and_table_is_four_per_seg() {
        let mut b = WireBuilder::new(0x41, fixed_ids());
        b.push(Seg::Payload, vec![1, 2, 3]);
        b.push(Seg::Seed, vec![9; 16]);
        let out = b.finish();
        assert_eq!(out.len(), HEADER_LEN + SEG_ENTRY_LEN * 2 + 3 + 16);
        assert_eq!(out[0], 0x41);
        assert_eq!(out[1], 2);
        // 第一项：类型 7，长度 3
        assert_eq!(&out[2..6], &[7, 3, 0, 0]);
        // 第二项：类型 3，长度 16
        assert_eq!(&out[6..10], &[3, 16, 0, 0]);
    }

    #[test]
    fn roundtrip_all_seg_kinds() {
        let ids = fixed_ids();
        let mut b = WireBuilder::new(0x2A, ids.clone());
        b.push(Seg::Payload, b"cipher".to_vec());
        b.push(Seg::Seed, vec![0xDE, 0xAD]);
        b.push(Seg::Proto, vec![0; 64]);
        b.push(Seg::Str, encode_str_pool(&[b"ab".to_vec(), b"".to_vec()]));
        b.push(Seg::Num, encode_num_pool(&[1.5, -0.0, 3.25]));
        b.push(Seg::Err, b"Kryx".to_vec());
        b.push(Seg::Pad, vec![0xAB; 5]);
        let out = b.finish();

        let (ver, segs) = decode(&out, &ids);
        assert_eq!(ver, 0x2A);
        assert_eq!(segs.len(), 7);
        for s in &segs {
            let body = &out[s.off..s.off + s.len];
            match s.seg {
                Seg::Payload => assert_eq!(body, b"cipher"),
                Seg::Seed => assert_eq!(body, &[0xDE, 0xAD]),
                Seg::Proto => assert_eq!(body.len(), 64),
                Seg::Str => {
                    assert_eq!(&body[0..4], &(2u32).to_le_bytes());
                    assert_eq!(&body[4..8], &(2u32).to_le_bytes());
                    assert_eq!(&body[8..10], b"ab");
                    assert_eq!(&body[10..14], &(0u32).to_le_bytes());
                }
                Seg::Num => {
                    assert_eq!(&body[0..4], &(3u32).to_le_bytes());
                    let mut w = [0u8; 8];
                    w.copy_from_slice(&body[4..12]);
                    assert_eq!(f64::from_le_bytes(w), 1.5);
                }
                Seg::Err => assert_eq!(body, b"Kryx"),
                Seg::Pad => assert_eq!(body, &[0xAB; 5]),
            }
        }
    }

    #[test]
    fn unknown_type_id_is_skipped() {
        let ids = fixed_ids();
        let mut b = WireBuilder::new(1, ids.clone());
        b.push(Seg::Payload, vec![1]);
        let mut out = b.finish();
        // 把类型改成未登记的编号
        out[2] = 222;
        let (_, segs) = decode(&out, &ids);
        assert!(segs.is_empty());
    }

    #[test]
    fn token_is_one_based_so_zero_stays_unused() {
        // Payload 的判别值是 0，记号必须是 1，否则与「找不到 = nil」混淆。
        assert_eq!(SegIds::token(Seg::Payload), 1);
        assert_eq!(SegIds::token(Seg::Pad), 7);
        for seg in Seg::ALL {
            assert_ne!(SegIds::token(seg), 0);
        }
    }

    #[test]
    fn ids_are_stable_per_product() {
        let ids = fixed_ids();
        let mut seen = std::collections::HashSet::new();
        for seg in Seg::ALL {
            assert!(seen.insert(ids.of(seg)), "段编号必须互不相同");
            assert_eq!(ids.seg_of(ids.of(seg)), Some(seg));
        }
    }

    #[test]
    fn deterministic_sample_for_lua_crosscheck() {
        // 这批字节被 /tmp 的 Lua 对拍脚本硬编码，两边必须一致。
        // 改动本测试 = 改动对拍基线，需同步更新脚本。
        let ids = fixed_ids();
        let mut b = WireBuilder::new(0x41, ids);
        b.push(Seg::Payload, vec![0x11, 0x22, 0x33]);
        b.push(Seg::Err, b"Kryx".to_vec());
        let out = b.finish();
        let hex: String = out.iter().map(|x| format!("{:02x}", x)).collect();
        assert_eq!(hex, "4102070300002c040000 112233 4b727978".replace(' ', ""));
    }
}
