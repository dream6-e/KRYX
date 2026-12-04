// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
//! 阶段 4.1 对拍用的 **Rust 侧参照解码器**。
//!
//! 独立于产物里的 Lua 实现，按 `rewrite_chunk` 的**同一格式**直接解字节流。
//! 迭代版 Lua 解码器必须与它逐字段一致，否则不进阶段 4.2。
//!
//! 格式（与 `Generator.rs:rewrite_chunk` 逐项对应）：
//!
//! ```text
//! chunk := str(n) u32(ld) u32(lld) u8(nups) u8(numparams) u8(is_vararg) u8(maxstack)
//!          u32(inst_count) { 13 字节按列序 }        ← 测试里直接给 4 字段
//!          u32(const_count) { u8(type) 变长载荷 }
//!          u32(proto_count) chunk*                   ← 递归
//!          u32(line_count) u32*line_count
//!          u32(loc_count) { str(name) u32 u32 }
//!          u32(upv_count) { str }
//! ```
//!
//! 本文件只在测试里用，不产出任何代码进产物。

/// 解出来的 proto（只保留对拍关心的字段）。
#[derive(Debug, Clone)]
pub struct Proto {
    pub name: Vec<u8>,
    pub ld: u32,
    pub lld: u32,
    pub nups: u8,
    pub numparams: u8,
    pub is_vararg: u8,
    pub maxstack: u8,
    pub insts: Vec<(u32, u8, u32, u32)>,
    pub consts: Vec<Const>,
    pub protos: Vec<Proto>,
}

#[derive(Debug, Clone)]
pub enum Const {
    Nil,
    Bool(bool),
    Num(u64),
    Str(Vec<u8>),
}

struct Rd<'a> {
    d: &'a [u8],
    p: usize,
}

impl<'a> Rd<'a> {
    fn new(d: &'a [u8]) -> Self { Self { d, p: 0 } }
    fn u8(&mut self) -> u8 {
        let v = self.d[self.p];
        self.p += 1;
        v
    }
    fn u32(&mut self) -> u32 {
        let v = u32::from_le_bytes(self.d[self.p..self.p + 4].try_into().unwrap());
        self.p += 4;
        v
    }
    fn bytes(&mut self, n: usize) -> Vec<u8> {
        let v = self.d[self.p..self.p + n].to_vec();
        self.p += n;
        v
    }
    fn string(&mut self) -> Vec<u8> {
        let n = self.u32() as usize;
        self.bytes(n)
    }
}

/// 每个 chunk 的列序：`perm[k]` 表示第 k 个落盘位置放哪一列（0=op,1=a,2=b,3=c）。
fn decode_inst(raw: &[u8], perm: [u8; 4]) -> (u32, u8, u32, u32) {
    let mut op = 0u32;
    let mut a = 0u8;
    let mut b = 0u32;
    let mut c = 0u32;
    let mut at = 0usize;
    for slot in 0..4 {
        match perm[slot] {
            0 => { op = u32::from_le_bytes(raw[at..at + 4].try_into().unwrap()); at += 4; }
            1 => { a = raw[at]; at += 1; }
            2 => { b = u32::from_le_bytes(raw[at..at + 4].try_into().unwrap()); at += 4; }
            _ => { c = u32::from_le_bytes(raw[at..at + 4].try_into().unwrap()); at += 4; }
        }
    }
    (op, a, b, c)
}

fn decode_chunk(r: &mut Rd, perms: &[[u8; 4]], pi: &mut usize) -> Proto {
    let name = r.string();
    let ld = r.u32();
    let lld = r.u32();
    let nups = r.u8();
    let numparams = r.u8();
    let is_vararg = r.u8();
    let maxstack = r.u8();

    let perm = perms[*pi % perms.len()];
    *pi += 1;

    let inst_count = r.u32();
    let mut insts = Vec::with_capacity(inst_count as usize);
    for _ in 0..inst_count {
        let raw = r.bytes(13);
        insts.push(decode_inst(&raw, perm));
    }

    let const_count = r.u32();
    let mut consts = Vec::with_capacity(const_count as usize);
    for _ in 0..const_count {
        let t = r.u8();
        match t {
            0 => consts.push(Const::Nil),
            1 => { let b = r.u8(); consts.push(Const::Bool(b != 0)); }
            2 => { let n = r.u32(); consts.push(Const::Num(n as u64)); }
            3 => { let idx = r.u32(); consts.push(Const::Str(format!("str:{}", idx).into_bytes())); }
            _ => consts.push(Const::Nil),
        }
    }

    let p_count = r.u32();
    let mut protos = Vec::with_capacity(p_count as usize);
    for _ in 0..p_count {
        protos.push(decode_chunk(r, perms, pi));
    }

    let l_count = r.u32();
    let _ = r.bytes((l_count * 4) as usize);

    let loc_count = r.u32();
    for _ in 0..loc_count {
        let _ = r.string();
        let _ = r.u32();
        let _ = r.u32();
    }

    let upv_count = r.u32();
    for _ in 0..upv_count {
        let _ = r.string();
    }

    Proto { name, ld, lld, nups, numparams, is_vararg, maxstack, insts, consts, protos }
}

/// 规范化成一行字符串（与 Lua 侧 `canon` 的输出格式一致）。
pub fn canonical(stream: &[u8]) -> String {
    // 测试用的固定列序表，必须与 Lua 侧 `PERM` 一致
    let perms: [[u8; 4]; 3] = [[0, 1, 2, 3], [1, 0, 3, 2], [2, 3, 0, 1]];
    let mut r = Rd::new(stream);
    let mut pi = 0usize;
    let p = decode_chunk(&mut r, &perms, &mut pi);
    let mut s = String::new();
    canon_into(&p, &mut s);
    s
}

/// 常量段在规范化输出里的标签。
///
/// - 4.1 的递归版叫 `consts`（惰性解密后的值）
/// - 4.2 的 IR 版只存 `desc`（未解密的描述，元表留主 VM）
///
/// 两侧都统一成 `desc=`，这样「读到的描述」可以直接逐项对比。
const DESC_TAG: &str = "desc";

fn canon_into(p: &Proto, o: &mut String) {
    let name = String::from_utf8_lossy(&p.name).to_string();
    o.push_str(&format!(
        "n={},ld={},lld={},nups={},np={},va={},ms={}",
        name, p.ld, p.lld, p.nups, p.numparams, p.is_vararg, p.maxstack
    ));
    let insts: Vec<String> = p.insts.iter()
        .map(|(op, a, b, c)| format!("{}/{}/{}/{}", op, a, b, c))
        .collect();
    o.push_str(&format!(",insts=[{}]", insts.join(";")));
    // Lua 侧只取常量前 6 项
    let mut cs: Vec<String> = p.consts.iter().take(6).map(|c| match c {
        Const::Nil => "nil".to_string(),
        Const::Bool(b) => b.to_string(),
        Const::Num(n) => format!("num:N{}", n + 1),
        Const::Str(s) => String::from_utf8_lossy(s).to_string(),
    }).collect();
    while cs.len() < 6 { cs.push("nil".to_string()); }
    o.push_str(&format!(",{}=[{}]", DESC_TAG, cs.join(";")));
    for (i, sub) in p.protos.iter().enumerate() {
        o.push_str(&format!(",P{}{{", i + 1));
        canon_into(sub, o);
        o.push('}');
    }
}

/// 构造一段覆盖「根有 2 个子节点、第 1 个还有 1 个孙子」的合成字节流。
///
/// 特意让三层结构各不相同，这样「protos 收满才读 debug」「子节点计数在进入时读」
/// 这两条一旦写错，对拍立刻失败。
pub fn build_sample_stream() -> Vec<u8> {
    let mut out = Vec::new();

    // ---- chunk 1（根）：2 个子节点 ----
    write_string(&mut out, b"root");
    out.extend_from_slice(&10u32.to_le_bytes());   // ld
    out.extend_from_slice(&20u32.to_le_bytes());   // lld
    out.push(1);                                    // nups
    out.push(0);                                    // numparams
    out.push(0);                                    // is_vararg
    out.push(4);                                    // maxstack
    // 指令：2 条
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&pack_inst([0, 1, 2, 3], 111, 7, 222, 333));
    out.extend_from_slice(&pack_inst([0, 1, 2, 3], 112, 8, 444, 555));
    // 常量：3 条
    out.extend_from_slice(&3u32.to_le_bytes());
    out.push(0);                                    // Nil
    out.push(1); out.push(1);                       // Bool true
    out.push(2); out.extend_from_slice(&777u32.to_le_bytes());  // Num
    // 子节点：2 个
    out.extend_from_slice(&2u32.to_le_bytes());
    // 行号：2 条
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&100u32.to_le_bytes());
    out.extend_from_slice(&200u32.to_le_bytes());
    // 局部变量：1 条
    out.extend_from_slice(&1u32.to_le_bytes());
    write_string(&mut out, b"loc1");
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&2u32.to_le_bytes());
    // 上值：1 条
    out.extend_from_slice(&1u32.to_le_bytes());
    write_string(&mut out, b"up1");
    // ⚠️ 根的子节点实际写在下面，但格式上 protos 段在 debug 段**之前**。
    out = rebuild_with_subtree(out);
    out
}

/// 上面的写法把根头部 + 指令 + 常量 + 子节点数写完后，子节点体必须紧跟其后。
/// 这里重新组织一遍，避免上面注释与顺序打架。
fn rebuild_with_subtree(_ignored: Vec<u8>) -> Vec<u8> {
    let mut out = Vec::new();

    // ---- 根 ----
    write_string(&mut out, b"root");
    out.extend_from_slice(&10u32.to_le_bytes());
    out.extend_from_slice(&20u32.to_le_bytes());
    out.push(1); out.push(0); out.push(0); out.push(4);
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&pack_inst([0, 1, 2, 3], 111, 7, 222, 333));
    out.extend_from_slice(&pack_inst([0, 1, 2, 3], 112, 8, 444, 555));
    out.extend_from_slice(&3u32.to_le_bytes());
    out.push(0);
    out.push(1); out.push(1);
    out.push(2); out.extend_from_slice(&777u32.to_le_bytes());

    // protos 段：2 个子节点，紧跟其后
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&child_a());
    out.extend_from_slice(&child_b());

    // 根的 debug 段
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&100u32.to_le_bytes());
    out.extend_from_slice(&200u32.to_le_bytes());
    out.extend_from_slice(&1u32.to_le_bytes());
    write_string(&mut out, b"loc1");
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&1u32.to_le_bytes());
    write_string(&mut out, b"up1");

    out
}

/// 子节点 A：自己还有 1 个孙子。
fn child_a() -> Vec<u8> {
    let mut out = Vec::new();
    write_string(&mut out, b"childA");
    out.extend_from_slice(&11u32.to_le_bytes());
    out.extend_from_slice(&21u32.to_le_bytes());
    out.push(0); out.push(1); out.push(1); out.push(3);
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&pack_inst([1, 0, 3, 2], 222, 9, 888, 999));
    out.extend_from_slice(&1u32.to_le_bytes());
    out.push(3); out.extend_from_slice(&5u32.to_le_bytes());   // 池下标

    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&grandchild());
    // childA 的 debug
    out.extend_from_slice(&0u32.to_le_bytes());   // 行号 0 条
    out.extend_from_slice(&1u32.to_le_bytes());   // 局部 1 条
    write_string(&mut out, b"la");
    out.extend_from_slice(&3u32.to_le_bytes());
    out.extend_from_slice(&7u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());   // 上值 0 条
    out
}

fn grandchild() -> Vec<u8> {
    let mut out = Vec::new();
    write_string(&mut out, b"gc");
    out.extend_from_slice(&12u32.to_le_bytes());
    out.extend_from_slice(&22u32.to_le_bytes());
    out.push(0); out.push(0); out.push(0); out.push(2);
    out.extend_from_slice(&0u32.to_le_bytes());   // 指令 0 条
    out.extend_from_slice(&0u32.to_le_bytes());   // 常量 0 条
    out.extend_from_slice(&0u32.to_le_bytes());   // 子节点 0 个
    out.extend_from_slice(&1u32.to_le_bytes());   // 行号 1 条
    out.extend_from_slice(&42u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out
}

/// 子节点 B：叶子。
fn child_b() -> Vec<u8> {
    let mut out = Vec::new();
    write_string(&mut out, b"childB");
    out.extend_from_slice(&13u32.to_le_bytes());
    out.extend_from_slice(&23u32.to_le_bytes());
    out.push(2); out.push(2); out.push(0); out.push(5);
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&pack_inst([2, 3, 0, 1], 333, 10, 1111, 1222));
    out.extend_from_slice(&2u32.to_le_bytes());
    out.push(3); out.extend_from_slice(&6u32.to_le_bytes());
    out.push(3); out.extend_from_slice(&7u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());   // 子节点 0 个
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&1u32.to_le_bytes());   // 上值 1 条
    write_string(&mut out, b"upB");
    out
}

fn write_string(out: &mut Vec<u8>, s: &[u8]) {
    out.extend_from_slice(&(s.len() as u32).to_le_bytes());
    out.extend_from_slice(s);
}

fn pack_inst(perm: [u8; 4], op: u32, a: u8, b: u32, c: u32) -> [u8; 13] {
    let mut out = [0u8; 13];
    let mut at = 0usize;
    for slot in 0..4 {
        match perm[slot] {
            0 => { out[at..at + 4].copy_from_slice(&op.to_le_bytes()); at += 4; }
            1 => { out[at] = a; at += 1; }
            2 => { out[at..at + 4].copy_from_slice(&b.to_le_bytes()); at += 4; }
            _ => { out[at..at + 4].copy_from_slice(&c.to_le_bytes()); at += 4; }
        }
    }
    out
}

/// 构造一条深度为 `depth` 的单链：chunk0 → chunk1 → ... → chunkN。
///
/// 用于验证迭代版**不会随深度爆栈**（递归版在 depth 上千时会栈溢出，
/// 而真实产物里嵌套通常只有几十层，这条用例是给将来留的安全边界）。
pub fn build_deep_stream(depth: usize) -> Vec<u8> {
    let mut out = Vec::new();
    for i in 0..depth {
        write_string(&mut out, format!("d{}", i).as_bytes());
        out.extend_from_slice(&(i as u32).to_le_bytes());
        out.extend_from_slice(&(i as u32 + 1).to_le_bytes());
        out.push(0); out.push(0); out.push(0); out.push(2);
        out.extend_from_slice(&0u32.to_le_bytes());   // 指令 0 条
        out.extend_from_slice(&0u32.to_le_bytes());   // 常量 0 条
        let kids = if i + 1 < depth { 1u32 } else { 0 };
        out.extend_from_slice(&kids.to_le_bytes());
    }
    // 从最内层往外补 debug 段
    for _ in 0..depth {
        out.extend_from_slice(&0u32.to_le_bytes());   // 行号 0
        out.extend_from_slice(&0u32.to_le_bytes());   // 局部 0
        out.extend_from_slice(&0u32.to_le_bytes());   // 上值 0
    }
    out
}

/// 单 chunk，debug 段非空（1 个局部变量、1 个上值、2 个行号）。
/// 用来隔离「debug 段的读取顺序/次数」是否正确。
pub fn build_debug_stream() -> Vec<u8> {
    let mut out = Vec::new();
    write_string(&mut out, b"dbg");
    out.extend_from_slice(&7u32.to_le_bytes());
    out.extend_from_slice(&9u32.to_le_bytes());
    out.push(2); out.push(1); out.push(0); out.push(3);
    out.extend_from_slice(&0u32.to_le_bytes());     // 指令 0
    out.extend_from_slice(&0u32.to_le_bytes());     // 常量 0
    out.extend_from_slice(&0u32.to_le_bytes());     // 子节点 0
    out.extend_from_slice(&2u32.to_le_bytes());     // 行号 2
    out.extend_from_slice(&100u32.to_le_bytes());
    out.extend_from_slice(&200u32.to_le_bytes());
    out.extend_from_slice(&1u32.to_le_bytes());     // 局部 1
    write_string(&mut out, b"loc1");
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&1u32.to_le_bytes());     // 上值 1
    write_string(&mut out, b"up1");
    out
}

/// 两层：根有 1 个子节点，孙节点为叶子。全部无指令/无常量。
/// 用来隔离工作栈（递归 → 显式栈）的正确性。
pub fn build_two_level_stream() -> Vec<u8> {
    let mut out = Vec::new();
    // 根
    write_string(&mut out, b"r");
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.push(0); out.push(0); out.push(0); out.push(2);
    out.extend_from_slice(&0u32.to_le_bytes());     // 指令 0
    out.extend_from_slice(&0u32.to_le_bytes());     // 常量 0
    out.extend_from_slice(&1u32.to_le_bytes());     // 子节点 1
    // 子节点（叶子）
    write_string(&mut out, b"k");
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.push(0); out.push(0); out.push(0); out.push(2);
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());     // 子节点 0
    // 子的 debug
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    // 根的 debug
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out
}

/// 单 chunk，1 个常量（字符串类型）。
pub fn build_const_stream() -> Vec<u8> {
    let mut out = Vec::new();
    write_string(&mut out, b"cst");
    out.extend_from_slice(&7u32.to_le_bytes());
    out.extend_from_slice(&9u32.to_le_bytes());
    out.push(0); out.push(0); out.push(0); out.push(2);
    out.extend_from_slice(&0u32.to_le_bytes());     // 指令 0
    out.extend_from_slice(&1u32.to_le_bytes());     // 常量 1
    out.push(3); out.extend_from_slice(&5u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());     // 子节点 0
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out
}

/// 最小 chunk：无指令、无常量、无子节点、无 debug。
/// 用来单独验证「读字节链 + 字段解析」是否正确（把工作栈问题隔离开）。
pub fn build_minimal_stream() -> Vec<u8> {
    let mut out = Vec::new();
    write_string(&mut out, b"abc");
    out.extend_from_slice(&7u32.to_le_bytes());    // ld
    out.extend_from_slice(&9u32.to_le_bytes());    // lld
    out.push(2);                                    // nups
    out.push(1);                                    // numparams
    out.push(0);                                    // is_vararg
    out.push(3);                                    // maxstack
    out.extend_from_slice(&0u32.to_le_bytes());     // 指令 0 条
    out.extend_from_slice(&0u32.to_le_bytes());     // 常量 0 条
    out.extend_from_slice(&0u32.to_le_bytes());     // 子节点 0 个
    out.extend_from_slice(&0u32.to_le_bytes());     // 行号 0
    out.extend_from_slice(&0u32.to_le_bytes());     // 局部 0
    out.extend_from_slice(&0u32.to_le_bytes());     // 上值 0
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 参照解码器必须恰好读完整个字节流（不能多读也不能少读）。
    ///
    /// 这条测试保护的是**参照解码器自身**：如果 `build_sample_stream`
    /// 少写了几个字节（本工程踩过：手算与代码不一致，导致副 VM 读越界），
    /// 这里的 `p == d.len()` 会失败。
    #[test]
    fn oracle_consumes_entire_stream() {
        for (name, stream) in [
            ("minimal", build_minimal_stream()),
            ("debug", build_debug_stream()),
            ("const", build_const_stream()),
            ("two_level", build_two_level_stream()),
            ("sample", build_sample_stream()),
            ("deep300", build_deep_stream(300)),
        ] {
            let perms: [[u8; 4]; 3] = [[0, 1, 2, 3], [1, 0, 3, 2], [2, 3, 0, 1]];
            let mut r = Rd::new(&stream);
            let mut pi = 0usize;
            let _ = decode_chunk(&mut r, &perms, &mut pi);
            assert_eq!(r.p, stream.len(), "{}: 参照解码器读了 {} 字节，流长 {}",
                name, r.p, stream.len());
        }
    }
}
