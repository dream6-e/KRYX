// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
//! Luraph 风格命名与常数生成（样例模仿 §7.3-10/15）：
//! - 标识符 1–4 字符 + 大小写混排（样例 `v,u,m,f,K,p,h,J,S2,p2,Q2`）
//! - 槽位键 hex/bin/十进制/下划线混排
//! - 密钥表 9 个大数、3 个 varint 偏置、哨兵、魔数标签、心跳常数
//! 全部决策由全局 rng（init_global 播种）派生 → 同 seed 输出逐字节一致（规则 #4）。

use crate::rng::{rng, StdRng};

/// Lua 关键字 + 运行时依赖的标准库/全局名（生成的局部名绝不能与之冲突）
const BLOCKLIST: &[&str] = &[
    "and", "break", "do", "else", "elseif", "end", "false", "for", "function", "if", "in",
    "local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while", "continue",
    "string", "table", "math", "bit32", "coroutine", "buffer", "select", "type", "error",
    "pcall", "xpcall", "getfenv", "setfenv", "unpack", "next", "pairs", "ipairs", "print",
    "tostring", "tonumber", "setmetatable", "getmetatable", "rawget", "rawset", "rawequal",
    "rawlen", "require", "collectgarbage", "loadstring", "assert", "warn", "tick", "typeof",
    "task", "wait", "spawn", "delay", "game", "workspace", "script", "os", "debug", "utf8",
    "shared", "_G", "Instance", "Enum", "Vector3", "CFrame", "Color3", "UDim2", "Vector2",
    "getgenv", "newproxy", "load", "dofile", "loadfile", "module", "package", "io", "coroutine",
];

pub struct NamePool {
    used: Vec<String>,
    extra_block: Vec<String>,
}

impl NamePool {
    pub fn new() -> Self {
        Self { used: Vec::new(), extra_block: Vec::new() }
    }

    /// 附加屏蔽名（handler 内部字面名 / 前导固定名，避免生成文本碰撞）
    pub fn with_block(extra: &[&str]) -> Self {
        Self { used: Vec::new(), extra_block: extra.iter().map(|s| s.to_string()).collect() }
    }

    fn blocked(&self, s: &str) -> bool {
        BLOCKLIST.contains(&s) || self.extra_block.iter().any(|x| x == s)
    }

    /// 1–3 字符名（部分带数字后缀，样例 `S2/p2/Q2/K2` 风格）
    pub fn next(&mut self) -> String {
        let r = rng();
        let mut r = r;
        loop {
            let len = 1 + r.below(3); // 1..=3
            let mut s = String::new();
            for i in 0..len {
                let c: char = if i == 0 || r.random_bool(0.82) {
                    let idx = r.below(52);
                    if idx < 26 { (b'a' + idx as u8) as char } else { (b'A' + (idx - 26) as u8) as char }
                } else {
                    (b'0' + r.below(10) as u8) as char
                };
                s.push(c);
            }
            if len >= 2 && r.random_bool(0.22) {
                s.push((b'0' + r.below(10) as u8) as char);
            }
            if self.blocked(&s) || s.parse::<f64>().is_ok() {
                continue;
            }
            if !self.used.contains(&s) {
                self.used.push(s.clone());
                return s;
            }
        }
    }

    /// 批量取 n 个互异名字
    pub fn many(&mut self, n: usize) -> Vec<String> {
        (0..n).map(|_| self.next()).collect()
    }

    pub fn is_used(&self, s: &str) -> bool {
        self.used.iter().any(|x| x == s)
    }
}

/// 数字/槽键的样例风格格式化：十进制、0x/0X、0b/0B、内部分组下划线、尾下划线、负回绕
pub fn fmt_num(r: &mut StdRng, v: i64) -> String {
    // 值精确：返回的文本必须等于 v（读写两端/状态机比较依赖此不变量）。
    // 负号只来自 v<0；禁止随机变号或回绕变换（曾致 b-{hundred28} 生成 `--` 注释）。
    let neg = v < 0;
    let uv = v.unsigned_abs() as u64;
    let body = match r.below(10) {
        0 | 1 => format!("{}", uv),
        2 | 3 => format!("0X{}", mix_underscores(r, &format!("{:X}", uv))),
        4 | 5 => format!("0x{}", mix_underscores(r, &format!("{:x}", uv))),
        6 | 7 => format!("0B{}", mix_underscores(r, &format!("{:b}", uv))),
        8 => format!("0X{:X}_", uv),
        _ => format!("0X{}__", mix_underscores(r, &format!("{:X}", uv))),
    };
    if neg { format!("-{}", body) } else { body }
}

fn mix_underscores(r: &mut StdRng, hex: &str) -> String {
    if hex.len() < 3 || !r.random_bool(0.4) {
        return hex.to_string();
    }
    let mut out = String::new();
    let cs: Vec<char> = hex.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        let g = 1 + r.below(3);
        for _ in 0..g {
            if i >= cs.len() { break; }
            out.push(cs[i]);
            i += 1;
        }
        if i < cs.len() {
            if r.random_bool(0.3) { out.push_str("__"); } else { out.push('_'); }
        }
    }
    out
}

/// 密钥表：9 个大数（样例 `q={19629, 885834035, 3196659159, ...}` 风格）
pub fn key_table(r: &mut StdRng) -> Vec<u64> {
    let mut q = Vec::with_capacity(9);
    q.push(10000 + r.random::<u32>() as u64 % 90000);
    for _ in 0..3 {
        q.push(10000000 + r.random::<u32>() as u64 % 900000000);
    }
    for _ in 0..4 {
        q.push(1000000000 + r.random::<u32>() as u64 % 3000000000);
    }
    q
}

/// 3 个 varint 偏置（样例每文件 3 个不同偏置：-61322 / -18746 / -1968）
pub fn biases(r: &mut StdRng) -> [i64; 3] {
    [
        1000 + r.random::<u32>() as i64 % 98000,
        1000 + r.random::<u32>() as i64 % 98000,
        1000 + r.random::<u32>() as i64 % 98000,
    ]
}

/// 魔数标签池（builder 状态机返回值 / 一次性比较常数，样例 37524、61693、0xe446…）
pub fn magic_tags(r: &mut StdRng, n: usize) -> Vec<i64> {
    let mut v = Vec::with_capacity(n);
    let mut guard = 0;
    while v.len() < n && guard < n * 40 {
        guard += 1;
        let t = match r.below(4) {
            0 => r.random::<u32>() as i64 % 65536,
            1 => 1000 + r.random::<u32>() as i64 % 64000,
            2 => -(1 + r.random::<u32>() as i64 % 65535),
            _ => r.random::<u32>() as i64 % 131072,
        };
        if t != 0 && !v.contains(&t) {
            v.push(t);
        }
    }
    while v.len() < n {
        v.push(30000 + v.len() as i64 * 7919);
    }
    v
}

/// 记忆化缓存槽键（样例大索引 18714/25685/0x491A… 十进制与 hex 混用）
pub fn memo_keys(r: &mut StdRng, n: usize) -> Vec<u64> {
    let mut v = Vec::with_capacity(n);
    let mut guard = 0;
    while v.len() < n && guard < n * 40 {
        guard += 1;
        let k = 500 + r.random::<u32>() as u64 % 40000;
        if !v.contains(&k) {
            v.push(k);
        }
    }
    while v.len() < n {
        v.push(20000 + v.len() as u64 * 104729);
    }
    v
}

/// 垃圾心跳常数（样例 227293/9187475/486413…，`R=R*y; R=R%16777216` 搅动）
pub fn heartbeat_consts(r: &mut StdRng) -> Vec<u64> {
    (0..8).map(|_| 100000 + r.random::<u32>() as u64 % 20000000).collect()
}

/// 一次性比较常数池（junk 块 `if SENT==0xEC` 变体比较，样例 5.lua 上百个）
pub fn compare_consts(r: &mut StdRng, n: usize) -> Vec<u64> {
    let mut v = Vec::with_capacity(n);
    for _ in 0..n {
        v.push(1 + r.random::<u32>() as u64 % 255);
    }
    v
}

/// 转义噪声字符串字面量：随机混用 \ddd / \xHH / \u{} / 明文 / \z 跨行（样例 §6.3 三种混用）
/// 仅用于引号字符串内部内容（不含引号本身）。
pub fn esc_literal(r: &mut StdRng, s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = String::from("\"");
    let mut prev_was_decimal_escape = false;
    for (i, &b) in bytes.iter().enumerate() {
        let c = b as char;
        // \z 插入：18% 随机；前为十进制转义且当前为数字时强制插入（防止 \ddd 与数字连读成 >255 的畸形转义）
        if i > 0 && (r.random_bool(0.18) || (prev_was_decimal_escape && c.is_ascii_digit())) {
            // \z 后必须紧跟空白（luau 语义）：统一插入一个空格，
            // 若下一段以数字转义/字母开头，空格本身即消歧（\z 吃掉该空白）
            out.push_str("\\z ");
        }
        prev_was_decimal_escape = false;
        let style = r.below(10);
        if b == 34 {
            out.push_str("\\\"");
        } else if b == 92 {
            out.push_str("\\\\");
        } else if b == 10 {
            out.push_str("\\n");
        } else if b == 13 {
            out.push_str("\\r");
        } else if style <= 3 && b > 32 && b < 127 {
            out.push_str(&format!("\\{}", b));
            prev_was_decimal_escape = true;
        } else if style <= 5 && b > 32 && b < 127 {
            out.push_str(&format!("\\x{:02X}", b));
        } else if style <= 6 && b > 32 && b < 127 {
            out.push_str(&format!("\\u{{{:04X}}}", b));
        } else if b > 32 && b < 127 {
            out.push(c);
        } else {
            out.push_str(&format!("\\{}", b));
            prev_was_decimal_escape = true;
        }
    }
    out.push('"');
    out
}

/// 单引号版本（样例里 ' 与 " 混用）
pub fn esc_literal_single(r: &mut StdRng, s: &str) -> String {
    let dbl = esc_literal(r, s);
    let inner = &dbl[1..dbl.len() - 1];
    format!("'{}'", inner.replace('\\', "\\"))
}

/// 从 seed 派生的确定性名字池（兼容旧调用习惯）
pub fn seeded_names(_seed: u64, n: usize) -> Vec<String> {
    let mut pool = NamePool::new();
    pool.many(n)
}
/// 纯十进制（算术上下文，如 +1）
pub fn num(v: i64) -> String {
    format!("{}", v)
}

/// 1–3 字符标识符（确定性：消费传入 rng；用于局部函数名等需字符串名的场合）
pub fn ident(r: &mut StdRng) -> String {
    let mut s = String::new();
    let len = 1 + r.below(3);
    for i in 0..len {
        let c: char = if i == 0 || r.random_bool(0.82) {
            let idx = r.below(52);
            if idx < 26 { (b'a' + idx as u8) as char } else { (b'A' + (idx - 26) as u8) as char }
        } else {
            (b'0' + r.below(10) as u8) as char
        };
        s.push(c);
    }
    s
}

/// esc_literal 简写
pub fn esc(r: &mut StdRng, s: &str) -> String {
    esc_literal(r, s)
}

/// handler 内部字面名 + 新前导固定名（生成标识符必须避开）
pub const HANDLER_INTERNALS: &[&str] = &[
    "b", "bit", "c", "clean_from", "clean_to", "idx", "k", "limit", "mv2_t1", "offset",
    "old_top", "p", "r1", "r2", "r3", "r4", "r5", "r6", "reg", "res", "rk1", "rk2", "step",
    "uv", "uv_inst", "uv_obj", "v", "j", "op", "inst_A", "inst_B", "inst_C",
    // 新前导固定名
    "F", "a", "top", "x", "D", "L", "q", "N", "P", "A", "y", "unpack", "zm", "SEL",
    "Y", "S", "W", "Z", "Ln", "II", "I4", "h", "K", "f", "m", "u", "E", "T",
];
