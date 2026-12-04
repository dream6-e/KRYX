// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
// src/rng/mod.rs —— 全局种子管理与哈希工具。
// 规则依据：混淆器要求 #4「每次生成混淆文件要有随机性……用文件名+随机数字的哈希值，用来复现」。
// 机制：
//   1. 进程启动时 main 读取/生成 .kryvex-nonce（随机数字，持久化以可复现）；
//   2. run_seed = hash(文件名 + nonce)（FNV-1a 64 派生）；
//   3. init_global(run_seed) 后，所有 rng()/thread_rng() 都从该种子派生的
//      线程内计数器流取数 —— 同一文件同一 nonce 必然复现同一输出；
//   4. 不同文件（或更换 nonce）得到不同结构 —— 满足"不能生成文件结构差不多"。

pub mod prng;

pub use prng::{RandValue, SampleRange, Shuffle, StdRng};

use std::cell::Cell;
use std::sync::atomic::{AtomicU64, Ordering};

/// 全局运行种子（由 init_global 设置；0 表示尚未初始化）
static GLOBAL_SEED: AtomicU64 = AtomicU64::new(0);

/// 线程内 rng() 调用计数器：让同一进程内多次 rng() 取到互不相同但确定的流
thread_local! {
    static CALL_COUNTER: Cell<u64> = const { Cell::new(0) };
}

/// 设置全局运行种子（main 在处理输入文件前调用一次）
pub fn init_global(seed: u64) {
    GLOBAL_SEED.store(seed, Ordering::Relaxed);
}

/// 读取当前全局运行种子
pub fn global_seed() -> u64 {
    GLOBAL_SEED.load(Ordering::Relaxed)
}

/// 与旧 `rand::rng()` 同名的全局发生器入口（确定性：由全局种子+调用序号派生）
pub fn rng() -> StdRng {
    let n = CALL_COUNTER.with(|c| {
        let v = c.get();
        c.set(v.wrapping_add(1));
        v
    });
    let g = global_seed();
    StdRng::seed_from_u64(
        g.wrapping_mul(0x9E37_79B9_7F4A_7C15)
            .wrapping_add(n.wrapping_mul(0xD1B5_4A32_D192_ED03))
            .wrapping_add(0x0123_4567_8ABC_DEF0),
    )
}

/// 与旧 `rand::thread_rng()` 同名（本项目单线程使用 rng，保证可复现）
pub fn thread_rng() -> StdRng {
    rng()
}

// fnv1a64 / hash_seed / load_or_create_nonce 已拆分至 src/rng/seed.rs（45 KB 规则）
pub mod seed;
pub use seed::{fnv1a64, hash_seed, load_or_create_nonce};
