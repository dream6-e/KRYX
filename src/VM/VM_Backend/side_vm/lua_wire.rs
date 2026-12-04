// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
//! 副 VM 线格式的 **Lua 侧读取器**（方案 §4）。
//!
//! 与 [`super::wire`] 的 `decode` 逐字节等价。只做定位，不做任何校验。

use crate::VM::VM_Backend::Generator::GenRng;

/// 生成 Lua 侧读取器，返回一段可直接拼进产物的源码。
///
/// 生成的局部函数签名：`function(buf, want) -> off, len`，找不到返回 `nil`。
/// `want` 是 [`super::wire::SegIds::token`] 的记号（1 起）。
///
/// 布局回顾（见 `wire::WireBuilder::finish`）：
/// ```text
/// [0]      版本号
/// [1]      段数 n
/// [2 ..]   段表：n × [类型 1B | 长度 u24]
/// [2+4n ..] 段体，按段表顺序首尾相接
/// ```
/// 注意段体起点是 `2 + 4n`，**不是** 某个表项的 `off + 4`；只有第一项碰巧相同。
pub fn lua_reader(ids_lit: &str, rng: &mut GenRng) -> (String, String) {
    // 先按固定顺序消耗所有名字，保证 rng 轨迹稳定
    let ids = rng.name();
    let f_read = rng.name();
    let v_buf = rng.name();
    let v_want = rng.name();
    let v_n = rng.name();
    let v_tbl = rng.name();
    let v_body = rng.name();
    let v_acc = rng.name();
    let v_i = rng.name();
    let v_id = rng.name();
    let v_len = rng.name();

    let src = format!(
        "local {ids}={ids_lit};\n\
         local function {f_read}({v_buf},{v_want})\n\
         local {v_n}=buffer.readu8({v_buf},{one});\n\
         local {v_tbl}={hdr};\n\
         local {v_body}={hdr}+{four}*{v_n};\n\
         local {v_acc}={zero};\n\
         for {v_i}={one},{v_n} do\n\
         local {v_id}=buffer.readu8({v_buf},{v_tbl});\n\
         local {v_len}=buffer.readu8({v_buf},{v_tbl}+{one})+buffer.readu8({v_buf},{v_tbl}+{two})*{n256}+buffer.readu8({v_buf},{v_tbl}+{three})*{n65536};\n\
         if {ids}[{v_id}]=={v_want} then return {v_body}+{v_acc},{v_len} end;\n\
         {v_acc}={v_acc}+{v_len};\n\
         {v_tbl}={v_tbl}+{four};\n\
         end;\n\
         return nil\n\
         end;\n",
        ids = ids,
        ids_lit = ids_lit,
        f_read = f_read,
        v_buf = v_buf,
        v_want = v_want,
        v_n = v_n,
        v_tbl = v_tbl,
        v_body = v_body,
        v_acc = v_acc,
        v_i = v_i,
        v_id = v_id,
        v_len = v_len,
        zero = rng.format_num(0),
        one = rng.format_num(1),
        two = rng.format_num(2),
        three = rng.format_num(3),
        four = rng.format_num(4),
        hdr = rng.format_num(2),
        n256 = rng.format_num(256),
        n65536 = rng.format_num(65536),
    );
    (f_read, src)
}

/// 段编号 + 读取器一起产出，方便调用方一次拿到。
pub struct LuaWire {
    /// 反查表字面量（`{[线上编号]=记号,...}`）
    pub ids_lit: String,
    /// 读取器源码
    pub reader: String,
    /// 读取器函数名（调用方拼 `fname(buf, want)`）
    pub fname: String,
}

impl LuaWire {
    pub fn build(ids: &super::wire::SegIds, rng: &mut GenRng) -> Self {
        let ids_lit = ids.lua_lookup(rng);
        let (fname, reader) = lua_reader(&ids_lit, rng);
        Self { ids_lit, reader, fname }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::VM::VM_Backend::side_vm::wire::{self, Seg, SegIds, WireBuilder};
    use std::io::Write;
    use std::process::Command;

    fn ids() -> SegIds {
        SegIds::random(&mut GenRng::new(0))
    }

    #[test]
    fn reader_has_no_validation() {
        // 方案 §4：不做完整性校验。
        let mut rng = GenRng::new(0);
        let w = LuaWire::build(&ids(), &mut rng);
        assert!(!w.reader.contains("error("));
        assert!(!w.reader.contains("assert("));
    }

    /// 真正的交叉验证：Rust 编码 → Lua 解码 → 与 Rust 解码结果比对。
    ///
    /// 这一条覆盖了两个曾经真实发生过的 bug：
    /// 1. 段数从偏移 0 读（应为 1，偏移 0 是版本号）
    /// 2. 段体起点用表项 `off+4`（应为 `2+4n`，只有第一项碰巧相同）
    #[test]
    fn lua_reader_matches_rust_decode() {
        let luau = concat!(env!("CARGO_MANIFEST_DIR"), "/toolchains/bin/luau");
        if !std::path::Path::new(luau).exists() {
            eprintln!("跳过：找不到 luau，无法交叉验证");
            return;
        }

        let idmap = ids();
        let mut b = WireBuilder::new(0x41, idmap.clone());
        b.push(Seg::Payload, vec![0x11, 0x22, 0x33]);
        b.push(Seg::Seed, vec![1, 2, 3, 4]);
        b.push(Seg::Proto, vec![0xAA; 40]);
        b.push(Seg::Str, wire::encode_str_pool(&[b"ab".to_vec(), b"".to_vec()]));
        b.push(Seg::Num, wire::encode_num_pool(&[1.5]));
        b.push(Seg::Err, b"Kryx".to_vec());
        b.push(Seg::Pad, vec![0xAB; 7]);
        let bytes = b.finish();

        // Rust 侧解出来作为基准
        let (_, segs) = wire::decode(&bytes, &idmap);
        assert_eq!(segs.len(), 7);

        let mut rng = GenRng::new(0);
        let lw = LuaWire::build(&idmap, &mut rng);

        let hex: String = bytes.iter().map(|x| format!("{:02x}", x)).collect();
        let mut script = String::new();
        script.push_str("local hex=[==[");
        script.push_str(&hex);
        script.push_str("]==]\n");
        script.push_str("local t={} for i=1,#hex,2 do t[#t+1]=tonumber(hex:sub(i,i+1),16) end\n");
        script.push_str("local buf=buffer.fromstring(string.char(table.unpack(t)))\n");
        script.push_str(&lw.reader);
        script.push('\n');

        // 逐个段核对：Lua 读到的 (off,len) 与 Rust 的必须完全一致
        for s in &segs {
            let tok = SegIds::token(s.seg);
            script.push_str(&format!(
                "do local o,l=({})(buf,{}) if o==nil or l==nil then print('MISS',{}) os.exit(1) end \
                 if o~={} or l~={} then print('MISMATCH',{},o,l) os.exit(1) end end\n",
                lw.fname,
                tok,
                tok,
                s.off,
                s.len,
                tok,
            ));
        }
        script.push_str("print('OK')\n");

        let dir = std::env::temp_dir().join("kryx_side_vm_wire");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("cross.lua");
        let mut f = std::fs::File::create(&path).unwrap();
        f.write_all(script.as_bytes()).unwrap();
        drop(f);

        let out = Command::new(luau).arg(&path).output().expect("运行 luau 失败");
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            out.status.success() && stdout.trim() == "OK",
            "Lua 读取器与 Rust 解码不一致\n--- script ---\n{}\n--- stdout ---\n{}\n--- stderr ---\n{}",
            script, stdout, stderr
        );
    }
}
