// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
use rand::Rng;
use rand::seq::SliceRandom;

pub struct VmContext {
    pub seed: u64,
    pub lcg_a: u64,
    pub lcg_c: u64,
    pub lcg_m: u64,
    /// opcode 编号与洗牌下标的**解耦**表（IB1 §8）。
    ///
    /// 原先 `opcode_map` 是 `[u8; 90]`，`opcode_map[真实编号] = 洗牌后编号` ——
    /// 「真实编号」直接就是数组下标，只要拿到这 90 个字节、按位置一读，
    /// 排列结构就完全暴露（`shuffle` 只是重排值，下标语义没变）。
    ///
    /// 改为显式的 `(真实编号, 洗牌后编号)` 对列表，且列表顺序本身也随机。
    /// 编号不再能由「在数组里第几个」推出，只能靠查对。
    pub opcode_pairs: Vec<(u8, u8)>,
    /// 配对表的索引，供 `rewrite_chunk` / `Serializer` 之流 O(1) 查询。
    pub opcode_lookup: std::collections::HashMap<u8, u8>,
    pub state_sequence: Vec<usize>,
    pub xor_keys: [u8; 4],
}

impl VmContext {
    pub fn new() -> Self {
        let mut rng = rand::rng();
        let seed: u64 = rng.random();

        let lcg_a = rng.random_range(10000..60000);
        let lcg_c = rng.random_range(10000..110000);
        let lcg_m = rng.random_range(100000000..1100000000);

        // 先做一次全排列，再把 (真实编号, 假编号) 配对，最后把配对列表本身打乱。
        // 两步都用独立掷骰：排列决定「谁映射到谁」，二次打乱决定「对子在表里的先后」。
        let mut shuffled: Vec<u8> = (0..90u8).collect();
        shuffled.shuffle(&mut rng);

        let mut opcode_pairs: Vec<(u8, u8)> = (0..90u8).map(|i| (i, shuffled[i as usize])).collect();
        opcode_pairs.shuffle(&mut rng);

        let opcode_lookup: std::collections::HashMap<u8, u8> =
            opcode_pairs.iter().map(|(real, fake)| (*real, *fake)).collect();

        let mut state_sequence = Vec::new();
        for _ in 0..20 {
            state_sequence.push(rng.random_range(0..10000));
        }

        let xor_keys: [u8; 4] = rng.random();

        Self {
            seed,
            lcg_a,
            lcg_c,
            lcg_m,
            opcode_pairs,
            opcode_lookup,
            state_sequence,
            xor_keys,
        }
    }
}