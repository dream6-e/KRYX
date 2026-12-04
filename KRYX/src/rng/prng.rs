// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
// src/rng/prng.rs —— 自研确定性 PRNG（SplitMix64），替代外部 rand 库。
// 规则依据：混淆器要求 #1（纯 rust、不要外部库）与 #4（输出可由 文件名+随机数 的哈希复现）。
// 类型名与 API 尽量与旧 rand 用法同名（StdRng::seed_from_u64 / random / random_range /
// gen_range / random_bool / shuffle），让 13 处调用点只需改 import 即可编译。

/// SplitMix64 变体的确定性伪随机数发生器。
/// 同一 seed 必然产生同一序列 —— 这是"可复现混淆输出"的基础。
#[derive(Clone, Copy, Debug)]
pub struct StdRng {
    state: u64,
}

impl StdRng {
    /// 与旧 `SeedableRng::seed_from_u64` 同名的构造入口。
    pub fn seed_from_u64(seed: u64) -> Self {
        let mut p = StdRng { state: seed };
        // 预热两轮，消除初始状态与 seed 的相关性
        p.next_u64();
        p.next_u64();
        p
    }

    /// 核心 64 位输出（splitmix64 混合函数）
    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }

    /// 32 位输出（取高 32 位，避免相邻输出相关性）
    #[inline]
    pub fn next_u32(&mut self) -> u32 {
        (self.next_u64() >> 32) as u32
    }

    /// 无偏取 [0, n)：拒绝采样消除模偏差
    #[inline]
    pub fn below(&mut self, n: usize) -> usize {
        if n <= 1 {
            return 0;
        }
        let limit = usize::MAX - (usize::MAX % n);
        loop {
            let r = self.next_u64() as usize;
            if r < limit {
                return r % n;
            }
        }
    }

    /// [lo, hi) usize
    pub fn range_usize(&mut self, lo: usize, hi: usize) -> usize {
        if lo >= hi {
            return lo;
        }
        lo + self.below(hi - lo)
    }

    /// [lo, hi] usize（含两端）
    pub fn range_incl_usize(&mut self, lo: usize, hi: usize) -> usize {
        if lo > hi {
            return hi;
        }
        lo + self.below(hi - lo + 1)
    }

    /// 随机布尔，p 为 true 的概率（与旧 `random_bool(0.5)` 同语义）
    pub fn random_bool(&mut self, p: f64) -> bool {
        let x = (self.next_u64() >> 11) as f64 / ((1u64 << 53) as f64);
        x < p
    }

    /// 通用随机值（u8/u16/u32/u64/usize/i64/bool/[u8;4] 等）
    #[inline]
    pub fn random<T: RandValue>(&mut self) -> T {
        T::rand_value(self)
    }

    /// 与旧 `random_range(range)` 同名：range 为半开或闭区间
    #[inline]
    pub fn random_range<R: SampleRange>(&mut self, range: R) -> R::Output {
        range.sample(self)
    }

    /// 与旧 `gen_range(range)` 同名（AntiTamper/Sandbox/convert 使用）
    #[inline]
    pub fn gen_range<R: SampleRange>(&mut self, range: R) -> R::Output {
        range.sample(self)
    }
}

/// 可被 `random::<T>()` 抽取的值类型
pub trait RandValue {
    fn rand_value(rng: &mut StdRng) -> Self;
}

impl RandValue for u8 {
    #[inline]
    fn rand_value(rng: &mut StdRng) -> Self {
        rng.next_u64() as u8
    }
}
impl RandValue for u16 {
    #[inline]
    fn rand_value(rng: &mut StdRng) -> Self {
        rng.next_u64() as u16
    }
}
impl RandValue for u32 {
    #[inline]
    fn rand_value(rng: &mut StdRng) -> Self {
        rng.next_u32()
    }
}
impl RandValue for u64 {
    #[inline]
    fn rand_value(rng: &mut StdRng) -> Self {
        rng.next_u64()
    }
}
impl RandValue for usize {
    #[inline]
    fn rand_value(rng: &mut StdRng) -> Self {
        rng.next_u64() as usize
    }
}
impl RandValue for i64 {
    #[inline]
    fn rand_value(rng: &mut StdRng) -> Self {
        rng.next_u64() as i64
    }
}
impl RandValue for bool {
    #[inline]
    fn rand_value(rng: &mut StdRng) -> Self {
        rng.next_u64() & 1 == 1
    }
}
impl RandValue for [u8; 4] {
    #[inline]
    fn rand_value(rng: &mut StdRng) -> Self {
        rng.next_u32().to_le_bytes()
    }
}

/// 可采样区间（`Range` 半开 / `RangeInclusive` 闭区间）。
/// Output 为区间元素类型；sample 返回 [start, end) 或 [start, end] 内均匀值。
pub trait SampleRange {
    type Output;
    fn sample(self, rng: &mut StdRng) -> Self::Output;
}

macro_rules! impl_sample {
    ($t:ty, $u:ty) => {
        impl SampleRange for std::ops::Range<$t> {
            type Output = $t;
            fn sample(self, rng: &mut StdRng) -> $t {
                let lo = self.start as $u;
                let hi = self.end as $u;
                if lo >= hi {
                    self.start
                } else {
                    let r = (rng.next_u64() as $u) % (hi - lo);
                    (lo + r) as $t
                }
            }
        }
        impl SampleRange for std::ops::RangeInclusive<$t> {
            type Output = $t;
            fn sample(self, rng: &mut StdRng) -> $t {
                let lo = *self.start() as $u;
                let hi = *self.end() as $u;
                if lo > hi {
                    *self.end()
                } else {
                    let r = (rng.next_u64() as $u) % (hi - lo + 1);
                    (lo + r) as $t
                }
            }
        }
    };
}

impl_sample!(usize, u64);
impl_sample!(isize, u64);
impl_sample!(u8, u16);
impl_sample!(u16, u32);
impl_sample!(u32, u64);
impl_sample!(u64, u64);
impl_sample!(i32, u64);
impl_sample!(i64, u64);

/// 与旧 `SliceRandom::shuffle` 同形的洗牌 trait：`slice.shuffle(&mut rng)`
pub trait Shuffle {
    fn shuffle(&mut self, rng: &mut StdRng);
}

impl<T> Shuffle for [T] {
    fn shuffle(&mut self, rng: &mut StdRng) {
        // Fisher-Yates，逆序填充
        for i in (1..self.len()).rev() {
            let j = rng.below(i + 1);
            self.swap(i, j);
        }
    }
}
