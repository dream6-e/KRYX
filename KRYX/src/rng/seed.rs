// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
// src/rng/seed.rs —— 运行种子派生与持久化随机数（.kryvex-nonce）管理。
// 从 src/rng/mod.rs 拆出（规则：单个 .rs 文件不得超过 45 KB），逻辑逐字保留：
//   * fnv1a64  —— FNV-1a 64 位哈希（纯 std，无外部库）；
//   * hash_seed(parts) —— 由若干片段派生运行种子，主用法 hash_seed(&[文件名, 随机数])，
//     即混淆器要求 #4「用文件名+随机数字的哈希值，用来复现」；
//   * load_or_create_nonce(path) —— 读取持久化随机数；不存在则用系统熵生成并写入，
//     保证同一 nonce 下同一文件必然复现同一输出；换 nonce 即得新结构。

/// FNV-1a 64 位哈希（纯 std 实现，无外部库）
pub fn fnv1a64(data: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in data {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

/// 由若干字符串片段派生运行种子：hash(片段1, 片段2, ...)
/// 主用法：hash_seed(&[文件名, 随机数]) —— 即规则要求的"文件名+随机数字的哈希值"
pub fn hash_seed(parts: &[&str]) -> u64 {
    let mut h = fnv1a64(b"kryvex-seed-v1");
    for p in parts {
        let a = fnv1a64(p.as_bytes());
        let b = fnv1a64(&h.to_le_bytes());
        h = (a ^ b).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        h ^= h >> 31;
        h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        h ^= h >> 29;
    }
    h | 1 // 保证非零
}

/// 读取持久化随机数；不存在则用系统熵生成一个并写入（保证跨次运行可复现）
pub fn load_or_create_nonce(path: &str) -> u64 {
    if let Ok(s) = std::fs::read_to_string(path) {
        if let Ok(v) = s.trim().parse::<u64>() {
            return v;
        }
    }
    let mut buf = [0u8; 8];
    let got = std::fs::File::open("/dev/urandom")
        .and_then(|mut f| std::io::Read::read_exact(&mut f, &mut buf).map(|_| ()));
    let nonce = match got {
        Ok(()) => u64::from_le_bytes(buf),
        Err(_) => {
            // 熵源不可用时的兜底：时间纳秒 ^ pid
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(0);
            nanos ^ ((std::process::id() as u64) << 32)
        }
    };
    let _ = std::fs::write(path, nonce.to_string());
    nonce
}