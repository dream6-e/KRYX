// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
// 自有 1～4 字节 Varint：首字节高 2 位保存（长度-1），低 6 位保存最高组数据；
// 后续每字节 8 位大端拼接。编码前再做 30 位实例随机 XOR，避免直接暴露长度和固定格式。

pub fn encode(value: u32, mask: u32, out: &mut Vec<u8>) {
    assert!(value < (1u32 << 30));
    let (tag, bits) = if value <= 0x3f { (0u8, 6u32) } else if value <= 0x3fff { (1, 14) } else if value <= 0x3f_ffff { (2, 22) } else { (3, 30) };
    // 只在当前宽度容量内混入掩码，宽度仍由原值决定。
    let t = value ^ (mask & ((1u32 << bits) - 1));
    match tag {
        0 => out.push(t as u8),
        1 => { out.push(0x40 | ((t >> 8) as u8)); out.push(t as u8); }
        2 => { out.push(0x80 | ((t >> 16) as u8)); out.push((t >> 8) as u8); out.push(t as u8); }
        _ => { out.push(0xc0 | ((t >> 24) as u8)); out.push((t >> 16) as u8); out.push((t >> 8) as u8); out.push(t as u8); }
    }
}

pub fn lua_decoder(
    fn_name: &str,
    read_fn: &str,
    mask_expr: &str,
    codes: &[String; 5],
    fn_order: &[usize; 5],
    branch_order: &[usize; 5],
) -> String {
    // 五个子状态只负责计算并 return (下一状态码, tag, 累加值)。
    // 外层 while 只负责根据状态码调用子状态；结束状态返回 nil 作为终止信号。
    let defs = [
        format!("local function {fn_name}a() local b_={read_fn}(); local tag_=math_floor(b_/64); local acc_=b_%64; if tag_==0 then return c4_,tag_,acc_ else return c1_,tag_,acc_ end end;"),
        format!("local function {fn_name}b(tag_,acc_) acc_=acc_*256+{read_fn}(); if tag_==1 then return c4_,tag_,acc_ else return c2_,tag_,acc_ end end;"),
        format!("local function {fn_name}c(tag_,acc_) acc_=acc_*256+{read_fn}(); if tag_==2 then return c4_,tag_,acc_ else return c3_,tag_,acc_ end end;"),
        format!("local function {fn_name}d(tag_,acc_) acc_=acc_*256+{read_fn}(); return c4_,tag_,acc_ end;"),
        format!("local function {fn_name}e(tag_,acc_) local bits_=tag_==0 and 6 or (tag_==1 and 14 or (tag_==2 and 22 or 30)); return nil,tag_,bit32.bxor(acc_,{mask_expr}%2^bits_) end;"),
    ];
    let branches = [
        format!("if st_==c0_ then st_,tag_,acc_={fn_name}a() end;"),
        format!("if st_==c1_ then st_,tag_,acc_={fn_name}b(tag_,acc_) end;"),
        format!("if st_==c2_ then st_,tag_,acc_={fn_name}c(tag_,acc_) end;"),
        format!("if st_==c3_ then st_,tag_,acc_={fn_name}d(tag_,acc_) end;"),
        format!("if st_==c4_ then st_,tag_,acc_={fn_name}e(tag_,acc_) end;"),
    ];
    let mut body = String::new();
    for &i in fn_order { body.push_str(&defs[i]); }
    body.push_str(&format!(
        "local function {fn_name}() local st_,tag_,acc_=c0_,0,0; while st_ do {} end; return acc_ end; ",
        branch_order.iter().map(|&i| branches[i].as_str()).collect::<String>()
    ));
    format!(
        "local c0_={}; local c1_={}; local c2_={}; local c3_={}; local c4_={}; {}",
        codes[0], codes[1], codes[2], codes[3], codes[4], body,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_four_widths_and_random_masks() {
        let cases = [
            (0u32, 1usize), (63, 1), (64, 2), (16_383, 2), (16_384, 3),
            (4_194_303, 3), (4_194_304, 4), ((1 << 30) - 1, 4),
        ];
        for mask in [0u32, 0x1555_5555, 0x3abc_def1, 0x3fff_ffff] {
            for (value, width) in cases {
                let mut bytes = Vec::new();
                encode(value, mask, &mut bytes);
                assert_eq!(bytes.len(), width, "value={value}, mask={mask}");
                let first = bytes[0];
                let tag = (first >> 6) as usize;
                assert_eq!(tag + 1, width);
                let mut t = (first & 63) as u32;
                for b in &bytes[1..] { t = t * 256 + (*b as u32); }
                let bits = if tag == 0 { 6 } else if tag == 1 { 14 } else if tag == 2 { 22 } else { 30 };
                assert_eq!(t ^ (mask & ((1u32 << bits) - 1)), value);
            }
        }
    }
}
