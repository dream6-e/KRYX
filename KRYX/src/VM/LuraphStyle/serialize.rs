// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
//! Luraph 风格密文镜像构建（样例 §3 加密算法复刻）：
//! - 段布局：字符串池（长度前缀）→ 数字池（f64 LE）→ chunk 描述符树（前置序）
//! - 整数：LEB128 变长 + 3 个随机偏置（样例 §3.3，读取后减偏置）；有符号数 zigzag
//! - 常数：%4 kind 分解（M = kind + 4*全局gid，样例 §3.7/5.lua gU）
//! - 载体：base-85（权重 52200625/614125/7225/85/1，减 33 偏置）→ 可打印 ASCII，
//!   全零组压缩为 'z'（解密端 gsub 展开，样例 §3.2），装入 `[==[LPH<变体>…]==]` 长括号
//! - 指令：操作码字节（0x00–0xCB 空间）+ A/B/C 变长流；builtin 名替换与旧管线同语义

use crate::BytecodeCompiler::ir::chunk::{Chunk, Constant};
use crate::rng::StdRng;
use std::collections::HashMap;

pub const BUILTIN_NAMES: &[&str] = crate::VM::Opcodes::builtins::BUILTIN_NAMES;

/// 镜像序列化结果
pub struct BlobImage {
    /// 完整 blob 文本（含 `[==[` / `]==]` 定界与 LPH 前缀）
    pub text: String,
    /// 长括号层级（1 或 2，样例 4.lua 用 level-1，其余 level-2）
    pub level: usize,
    /// LPH 变体字符
    pub variant: char,
    /// 密文（不含前缀与定界）
    pub cipher: String,
    /// 镜像原始字节数
    pub image_len: usize,
}

pub struct SerLayout {
    /// 140 个操作码槽 → 0x00–0xCB 空间字节值（互异）
    pub op_values: Vec<u32>,
    /// builtin 名（BUILTIN_NAMES 下标）→ 字节值
    pub builtin_value: Vec<u32>,
    /// 3 个 varint 偏置（A=池/计数，B=指令流，C=描述符）
    pub biases: [i64; 3],
}

struct Walk<'a> {
    strings: Vec<Vec<u8>>,
    string_idx: HashMap<Vec<u8>, u32>,
    numbers: Vec<u64>,
    number_idx: HashMap<u64, u32>,
    const_gid: u32,
    const_seen: HashMap<(u64, u64), u64>,
    out: Vec<u8>,
    layout: &'a SerLayout,
    targets: Vec<Vec<u8>>,
}

impl<'a> Walk<'a> {
    fn intern_string(&mut self, s: &[u8]) -> u32 {
        if let Some(&i) = self.string_idx.get(s) {
            return i;
        }
        let idx = self.strings.len() as u32;
        self.strings.push(s.to_vec());
        self.string_idx.insert(s.to_vec(), idx);
        idx
    }

    fn intern_number(&mut self, bits: u64) -> u32 {
        if let Some(&i) = self.number_idx.get(&bits) {
            return i;
        }
        let idx = self.numbers.len() as u32;
        self.numbers.push(bits);
        self.number_idx.insert(bits, idx);
        idx
    }
}

fn leb(out: &mut Vec<u8>, mut v: u64) {
    loop {
        let mut b = (v % 128) as u8;
        v /= 128;
        if v > 0 {
            b |= 128;
        }
        out.push(b);
        if v == 0 {
            break;
        }
    }
}

fn uvar(out: &mut Vec<u8>, v: u64, bias: i64) {
    leb(out, (v as i64 + bias) as u64);
}

fn svar(out: &mut Vec<u8>, v: i32, bias: i64) {
    let zz = ((v as u32) << 1) ^ ((v >> 31) as u32);
    leb(out, zz as u64 + bias as u64);
}

/// 第一阶段：全局收集 SetGlobal 目标名（与旧管线 scan_setglobal_targets 同语义：仅 op 7）
fn collect_targets(chunk: &Chunk, targets: &mut Vec<Vec<u8>>) {
    for inst in &chunk.instructions {
        if inst.opcode as u8 == 7 {
            let b = inst.b;
            if b >= 0 && (b as usize) < chunk.constants.len() {
                if let Constant::String(s) = &chunk.constants[b as usize] {
                    targets.push(s.clone());
                }
            }
        }
    }
    for p in &chunk.protos {
        collect_targets(p, targets);
    }
}

fn is_target(targets: &[Vec<u8>], s: &[u8]) -> bool {
    targets.iter().any(|t| t == s)
}

/// 第二阶段：序列化 chunk 树
fn walk_chunk(w: &mut Walk, chunk: &Chunk) {
    let bias_a = w.layout.biases[0];
    let bias_b = w.layout.biases[1];
    let bias_c = w.layout.biases[2];

    // ---- 头部描述符 ----
    let name_idx = w.intern_string(chunk.name.as_bytes());
    uvar(&mut w.out, name_idx as u64, bias_c);
    svar(&mut w.out, chunk.line_defined, bias_c);
    svar(&mut w.out, chunk.last_line_defined, bias_c);
    uvar(&mut w.out, chunk.upvalue_count as u64, 0);
    uvar(&mut w.out, chunk.param_count as u64, 0);
    w.out.push(chunk.is_vararg);
    uvar(&mut w.out, chunk.max_stack as u64, 0);

    // ---- builtin 替换预判（与旧 rewrite_chunk 同语义）----
    let consts = &chunk.constants;
    let insts = &chunk.instructions;
    let n = insts.len();
    // 每 chunk 一张替换表：inst 下标 → (builtin_value)
    let mut rewrite: HashMap<usize, u32> = HashMap::new();
    for (i, inst) in insts.iter().enumerate() {
        let op = inst.opcode as u8;
        if op == 5 || op == 56 {
            let b = inst.b;
            if b >= 0 && (b as usize) < consts.len() {
                if let Constant::String(s) = &consts[b as usize] {
                    if let Some(pos) = BUILTIN_NAMES.iter().position(|n| n.as_bytes() == s.as_slice()) {
                        if !is_target(&w.targets, s) {
                            rewrite.insert(i, w.layout.builtin_value[pos]);
                        }
                    }
                }
            }
        }
    }

    // ---- 指令流 ----
    uvar(&mut w.out, n as u64, bias_b);
    for (i, inst) in insts.iter().enumerate() {
        if let Some(&bv) = rewrite.get(&i) {
            w.out.push(bv as u8);
            uvar(&mut w.out, inst.a as u64, bias_b);
            leb(&mut w.out, 0 + bias_b as u64);
            leb(&mut w.out, 0 + bias_b as u64);
            continue;
        }
        w.out.push(w.layout.op_values[inst.opcode as usize] as u8);
        uvar(&mut w.out, inst.a as u64, bias_b);
        svar(&mut w.out, inst.b, bias_b);
        svar(&mut w.out, inst.c, bias_b);
    }

    // ---- 行号流（块名流：错误路径 "Luraph Script:<块>:" 定位；条数由 n_insts 派生，无独立计数）----
    for inst in insts {
        svar(&mut w.out, inst.line, bias_c);
    }

    // ---- 常数（%4 kind 分解 + 全局 gid 缓存键；重复常数只发 M，命中记忆化缓存）----
    uvar(&mut w.out, consts.len() as u64, 0);
    for c in consts {
        let (kind, payload, dkey): (u64, Vec<u8>, (u64, u64)) = match c {
            Constant::Nil => (0, Vec::new(), (99, 99)),
            Constant::Boolean(b) => (1, vec![if *b { 1 } else { 0 }], (1, (*b as u8) as u64)),
            Constant::Number(x) => {
                let idx = w.intern_number(x.to_bits());
                (2, leb_bytes(idx as u64, 0), (2, idx as u64))
            }
            Constant::String(s) => {
                let idx = w.intern_string(s);
                (3, leb_bytes(idx as u64, 0), (3, idx as u64))
            }
        };
        if kind == 0 {
            // nil 不可缓存（与"缺失"不可区分）：每次都发 M，无 payload
            leb(&mut w.out, (4 * w.const_gid) as u64);
            w.const_gid += 1;
            continue;
        }
        if let Some(&m_val) = w.const_seen.get(&dkey) {
            leb(&mut w.out, m_val);
            continue;
        }
        let gid = w.const_gid;
        w.const_gid += 1;
        let m_val = kind + 4 * gid as u64;
        w.const_seen.insert(dkey, m_val);
        leb(&mut w.out, m_val);
        w.out.extend_from_slice(&payload);
    }

    // ---- 子 proto（前置序递归）----
    uvar(&mut w.out, chunk.protos.len() as u64, bias_c);
    for p in &chunk.protos {
        walk_chunk(w, p);
    }
    let _ = bias_a;
}

fn leb_bytes(v: u64, bias: i64) -> Vec<u8> {
    let mut o = Vec::new();
    uvar(&mut o, v, bias);
    o
}

/// base-85 编码：4 字节组（LE）→ 5 个可打印字符（33..117）
fn base85_encode(image: &[u8]) -> String {
    let mut out = String::with_capacity(image.len() / 4 * 5 + 5);
    let mut chunks = image.chunks(4);
    let mut last = chunks.next();
    loop {
        let g = match last.take() {
            Some(g) => g,
            None => break,
        };
        let mut buf = [0u8; 4];
        buf[..g.len()].copy_from_slice(g);
        let word = u32::from_le_bytes(buf);
        let d1 = (word % 85) as u8;
        let d2 = ((word / 85) % 85) as u8;
        let d3 = ((word / 7225) % 85) as u8;
        let d4 = ((word / 614125) % 85) as u8;
        let d5 = ((word / 52200625) % 85) as u8;
        for d in [d1, d2, d3, d4, d5] {
            out.push((33 + d) as char);
        }
        last = chunks.next();
        if last.is_none() && g.len() < 4 {
            break;
        }
        if last.is_none() {
            break;
        }
    }
    out
}

/// 全零组 "!!!!!" → 'z' 压缩（解密端 gsub 展开回 5 个零数字字符）
fn z_compress(cipher: &str) -> String {
    let bytes = cipher.as_bytes();
    let mut out = String::with_capacity(cipher.len());
    let mut i = 0;
    while i < bytes.len() {
        if i + 5 <= bytes.len() && &bytes[i..i + 5] == b"!!!!!" {
            out.push('z');
            i += 5;
        } else {
            let b = bytes[i];
            // base85 字母表（33..127）含反斜杠/引号/括号等；装入长括号前必须转义
            // 反斜杠（luau 长括号内 \ 为字面量，解密端 gsub 前需还原）与 ]（防提前闭合）
            out.push(b as char);
            i += 1;
        }
    }
    out
}

/// 长括号定界：index = level-2（level 1 单独处理）
const CLOSES: [&str; 5] = ["]==]", "]===]", "]====]", "]=====]", "]======]"];
const OPENS: [&str; 5] = ["[==[", "[===[", "[====[", "[=====[", "[======["];

/// 选择不会与密文内容冲突的长括号层级（样例以 level-2 为主、4.lua level-1）
/// 内容中出现开启序列无害，只需闭合序列不出现。
fn pick_level(cipher: &str, r: &mut StdRng) -> usize {
    let mut level = if r.random_bool(0.15) { 1 } else { 2 };
    for _ in 0..8 {
        let close = if level == 1 { "]=]" } else { CLOSES[level - 2] };
        if !cipher.contains(close) {
            return level;
        }
        level = if level >= 6 { 2 } else { level + 1 };
    }
    level
}

pub fn bracket_for(level: usize) -> (String, String) {
    if level == 1 {
        ("[=[".to_string(), "]=]".to_string())
    } else {
        (OPENS[level - 2].to_string(), CLOSES[level - 2].to_string())
    }
}


/// f64 → 最短可往返十进制字符串；补 ".0" 确保 Luau tonumber 还原为 float（inf/nan 原样）。
fn format_f64_dec(f: f64) -> String {
    if f.is_nan() {
        return "nan".to_string();
    }
    if f.is_infinite() {
        return if f > 0.0 { "inf".to_string() } else { "-inf".to_string() };
    }
    let mut s = format!("{}", f);
    if !s.contains('.') && !s.contains('e') && !s.contains('E') && !s.contains("inf") && !s.contains("nan") {
        s.push_str(".0");
    }
    s
}

pub fn build_blob_image(chunk: &Chunk, layout: &SerLayout, r: &mut StdRng) -> BlobImage {
    let mut targets = Vec::new();
    collect_targets(chunk, &mut targets);

    let mut w = Walk {
        strings: Vec::new(),
        string_idx: HashMap::new(),
        numbers: Vec::new(),
        number_idx: HashMap::new(),
        const_gid: 0,
        const_seen: HashMap::new(),
        out: Vec::new(),
        layout,
        targets,
    };

    // 两遍法：第一遍 intern（确定池内容与顺序），第二遍正式输出
    let bias_a = layout.biases[0];
    {
        let mut w2 = Walk {
            strings: Vec::new(),
            string_idx: HashMap::new(),
            numbers: Vec::new(),
            number_idx: HashMap::new(),
            const_gid: 0,
            const_seen: HashMap::new(),
            out: Vec::new(),
            layout,
            targets: std::mem::take(&mut w.targets),
        };
        intern_pass(&mut w2, chunk);
        w.strings = w2.strings;
        w.numbers = w2.numbers;
        w.targets = std::mem::take(&mut w2.targets);
        w.string_idx = build_idx(&w.strings);
        w.number_idx = build_nidx(&w.numbers);
    }

    // 第二遍：正式输出
    uvar(&mut w.out, w.strings.len() as u64, bias_a);
    for s in &w.strings {
        uvar(&mut w.out, s.len() as u64, bias_a);
        w.out.extend_from_slice(s);
    }
    // 数字池：十进制字符串（长度前缀），与字符串池同构；reader 端 rstr+tonumber 精确还原，
    // 绕开 buffer.readf64 的端序不确定性。补 ".0" 确保 Luau tonumber 还原为 float。
    uvar(&mut w.out, w.numbers.len() as u64, bias_a);
    for bits in &w.numbers {
        let f = f64::from_bits(*bits);
        let dec = format_f64_dec(f);
        let db = dec.as_bytes();
        uvar(&mut w.out, db.len() as u64, bias_a);
        w.out.extend_from_slice(db);
    }
    walk_chunk(&mut w, chunk);

    // base85 + z 压缩 + 定界
    let cipher_full = base85_encode(&w.out);
    let cipher = z_compress(&cipher_full);
    let level = pick_level(&cipher, r);
    let variant = "@>!O*#%".chars().nth(r.below(7)).unwrap_or('@');
    let (open, close) = bracket_for(level);
    let text = format!("{}LPH{}{}{}", open, variant, cipher, close);
    BlobImage {
        text,
        level,
        variant,
        cipher,
        image_len: w.out.len(),
    }
}

fn build_idx(strings: &[Vec<u8>]) -> HashMap<Vec<u8>, u32> {
    strings.iter().enumerate().map(|(i, s)| (s.clone(), i as u32)).collect()
}

fn build_nidx(numbers: &[u64]) -> HashMap<u64, u32> {
    numbers.iter().enumerate().map(|(i, n)| (*n, i as u32)).collect()
}

/// 第一遍：仅 intern 字符串/数字（不输出），确定池内容与顺序
fn intern_pass(w: &mut Walk, chunk: &Chunk) {
    let _ = w.intern_string(chunk.name.as_bytes());
    for c in &chunk.constants {
        match c {
            Constant::Number(x) => {
                w.intern_number(x.to_bits());
            }
            Constant::String(s) => {
                w.intern_string(s);
            }
            _ => {}
        }
    }
    for p in &chunk.protos {
        intern_pass(w, p);
    }
}