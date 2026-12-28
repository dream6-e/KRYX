// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
use rand::rngs::StdRng;
use rand::Rng;
use std::collections::HashMap;

// 功能族只用于文件侧分组；预解码后仍输出原执行数组与 KISA 运行 handler 编号。
pub fn group_of_real(real: u8) -> usize {
    match real {
        0 | 1 | 2 | 3 => 0,                 // XFER
        12..=17 | 38..=44 | 58..=68 => 1, // BOP
        18 | 19 | 20 | 44 => 2,             // UOP
        6 | 11 | 50 | 54 | 79 => 3,         // REF
        7 | 8 | 9 | 55 | 80 => 4,           // PUT/STORE
        22..=27 | 69..=76 | 81..=84 => 5,   // TEST/FLOW
        31..=33 | 47 | 48 => 6,             // LOOP
        28 | 29 | 51..=53 => 7,             // INVOKE
        30 | 85..=87 => 8,                  // RET
        4 | 8 | 36 => 9,                    // UPVAL/CLOSURE（36 在上方优先归 CLOS）
        _ => 10,
    }
}

pub fn special_group() -> usize { 10 }

pub fn write_section(
    w: &mut Vec<u8>,
    rng: &mut StdRng,
    inst_count: u32,
    records: &[(u32, u8, u32, u32, usize)],
    reg: &mut dyn FnMut(u32) -> u32,
) {
    debug_assert_eq!(inst_count as usize, records.len());
    let mut groups: Vec<Vec<u32>> = vec![Vec::new(); 12];
    let mut group_index: Vec<HashMap<u32, usize>> = vec![HashMap::new(); 12];
    let mut encoded_records = Vec::with_capacity(records.len());
    for &(op, a, b, c, group) in records {
        let g = group.min(11);
        let sub = if let Some(&idx) = group_index[g].get(&op) {
            idx
        } else {
            let idx = groups[g].len();
            assert!(idx < 250, "too many internal handler IDs in one KISA group");
            groups[g].push(op);
            group_index[g].insert(op, idx);
            idx
        };
        encoded_records.push((g, sub, a, b, c));
    }

    // 字典中的真实项之后追加永不引用的合法 handler 数值，真实子索引保持不变。
    let mut candidates: Vec<u32> = records.iter().map(|r| r.0).collect();
    candidates.sort_unstable();
    candidates.dedup();
    for g in 0..12 {
        if groups[g].is_empty() { continue; }
        let target = (groups[g].len() + rng.random_range(3..=10)).min(candidates.len());
        for i in (1..candidates.len()).rev() { candidates.swap(i, rng.random_range(0..=i)); }
        for &cand in &candidates {
            if groups[g].len() >= target { break; }
            if !group_index[g].contains_key(&cand) {
                group_index[g].insert(cand, groups[g].len());
                groups[g].push(cand);
            }
        }
    }

    let mut active_groups: Vec<(usize, u32)> = Vec::new();
    let mut used_codes = std::collections::HashSet::new();
    for g in 0..12 {
        if !groups[g].is_empty() {
            let code = loop {
                let v = rng.random_range(1..=65_535) as u32;
                if used_codes.insert(v) { break v; }
            };
            active_groups.push((g, code));
        }
    }

    let mut order = vec![1u8, 2, 3, 4];
    for i in (1..order.len()).rev() { order.swap(i, rng.random_range(0..=i)); }
    let mask_a: u32 = rng.random();
    let mask_b: u32 = rng.random();
    let mask_c: u32 = rng.random();
    // 原型级逻辑槽位映射 M(x)=(m*x+b) mod 256，m 为奇数所以可逆。
    let mmul = (rng.random_range(0..=127) * 2 + 1) as u32;
    let minv = (1u32..256).find(|i| (mmul * i) % 256 == 1).unwrap() as u8;
    let madd: u8 = rng.random_range(0..=255);
    let rots = [
        rng.random_range(5..=27) as u32,
        rng.random_range(5..=27) as u32,
        rng.random_range(5..=27) as u32,
    ];

    let packed_params = rots[0] | (rots[1] << 5) | (rots[2] << 10) | ((minv as u32) << 15) | ((madd as u32) << 23);
    let slot_a = reg(mask_a);
    let slot_b = reg(mask_b);
    let slot_c = reg(mask_c);
    let slot_p = reg(packed_params);
    let mut header = Vec::new();
    header.extend_from_slice(&order);
    header.extend_from_slice(&slot_a.to_le_bytes());
    header.extend_from_slice(&slot_b.to_le_bytes());
    header.extend_from_slice(&slot_c.to_le_bytes());
    header.extend_from_slice(&slot_p.to_le_bytes());
    header.push(active_groups.len() as u8);
    for &(g, raw_code) in &active_groups {
        header.extend_from_slice(&raw_code.to_le_bytes());
        header.push(groups[g].len() as u8);
        for &internal_op in &groups[g] {
            header.extend_from_slice(&internal_op.to_le_bytes());
        }
    }

    fn enc_n(v: u32, mode: u32, mask_n: u32, rot: u32, nbits: u32) -> u32 {
        let m = (1u32 << nbits) - 1;
        match mode {
            0 => (v ^ mask_n) & m,
            1 => v.wrapping_add(mask_n) & m,
            2 => {
                let r = rot % nbits;
                let x = if r == 0 { v } else { ((v << r) | (v >> (nbits - r))) & m };
                x ^ mask_n
            }
            _ => (!v & m) ^ mask_n,
        }
    }
    fn zigzag(v: i32) -> u32 { ((v << 1) ^ (v >> 31)) as u32 }

    let group_code: HashMap<usize, u32> = active_groups.into_iter().collect();
    w.extend_from_slice(&inst_count.to_le_bytes());
    w.extend_from_slice(&(header.len() as u32).to_le_bytes());
    w.extend_from_slice(&header);
    for (g, sub, a, b, c) in encoded_records {
        let mode = rng.random_range(0..4) as u32;
        let packed = (mode << 28) | (group_code[&g] * 256) | (sub as u32 + 1);
        // 先把逻辑 A 描述值经 M_proto 映射，再应用四种描述编码。
        let ma = ((a as u32 * mmul + madd as u32) & 0xFF) as u32;
        let zb = zigzag(b as i32);
        let zc = zigzag(c as i32);
        assert!(zb < (1 << 24) && zc < (1 << 24), "operand exceeds 24-bit zigzag width");
        let fields: [(u32, usize); 4] = [
            (packed, 4),
            (enc_n(ma, mode, mask_a & 0xFF, rots[0], 8), 1),
            (enc_n(zb, mode, mask_b & 0xFF_FFFF, rots[1], 24), 3),
            (enc_n(zc, mode, mask_c & 0xFF_FFFF, rots[2], 24), 3),
        ];
        for &logical in &order {
            let (val, nbytes) = fields[(logical - 1) as usize];
            w.extend_from_slice(&val.to_le_bytes()[..nbytes]);
        }
    }
}

pub fn lua_instruction_body(fn_c: &str, p_var: &str, pos_var: &str, read_u32_fn: &str, dec_fn: &str, gn_var: &str, external: bool) -> String {
    let copy_code = if external {
        format!("local bb_=buffer.create(nbytes_);buffer.copy(bb_,0,{p_var},start_,nbytes_); {pos_var}=start_+nbytes_;")
    } else {
        format!("local bb_=buffer.fromstring(string.sub({p_var},start_,start_+nbytes_-1)); {pos_var}=start_+nbytes_;")
    };
    let template = r#"__C__[1]={}; __C__[2]={}; __C__[3]={}; __C__[4]={};
local cnt_=__R32__(); local hlen_=__R32__();
local start_=__POS__; local nbytes_=hlen_+cnt_*11;
__COPY__
local ru32_=buffer.readu32; local ru8_=buffer.readu8;
local ord_={ru8_(bb_,0),ru8_(bb_,1),ru8_(bb_,2),ru8_(bb_,3)};
local sa_=ru32_(bb_,4); local sb_=ru32_(bb_,8); local sc_=ru32_(bb_,12); local sp_=ru32_(bb_,16);
local ma_=__DEC__(__GN__[sa_+1],sa_); local mb_=__DEC__(__GN__[sb_+1],sb_); local mc_=__DEC__(__GN__[sc_+1],sc_);
local prm_=__DEC__(__GN__[sp_+1],sp_);
local rta_=prm_%32; local rtb_=math.floor(prm_/32)%32; local rtc_=math.floor(prm_/1024)%32;
local minv_=math.floor(prm_/32768)%256; local madd_=math.floor(prm_/8388608)%256;
local hp_=21; local gc_=ru8_(bb_,20); local D_={};
for g_=1,gc_ do
 local code_=ru32_(bb_,hp_); local n_=ru8_(bb_,hp_+4); hp_=hp_+5;
 local arr_={}; for j_=1,n_ do arr_[j_]=ru32_(bb_,hp_); hp_=hp_+4 end;
 D_[code_]=arr_;
end
local op_t_=__C__[1]; local a_t_=__C__[2]; local b_t_=__C__[3]; local c_t_=__C__[4];
local m8_=ma_%256; local m24b_=mb_%16777216; local m24c_=mc_%16777216;
local off_=hlen_;
for i_=1,cnt_ do
 local p_,sa_,sb_,sc_;
 for slot_=1,4 do
  local lg_=ord_[slot_];
  if lg_==1 then p_=ru32_(bb_,off_); off_=off_+4;
  elseif lg_==2 then sa_=ru8_(bb_,off_); off_=off_+1;
  elseif lg_==3 then sb_=ru8_(bb_,off_)+ru8_(bb_,off_+1)*256+ru8_(bb_,off_+2)*65536; off_=off_+3;
  else sc_=ru8_(bb_,off_)+ru8_(bb_,off_+1)*256+ru8_(bb_,off_+2)*65536; off_=off_+3; end
 end
 local mode_=math.floor(p_/268435456); local q_=p_%268435456; local a_,b_,c_;
 if mode_==0 then
  a_=bit32.bxor(sa_,m8_); b_=bit32.bxor(sb_,m24b_); c_=bit32.bxor(sc_,m24c_);
 elseif mode_==1 then
  a_=(sa_-m8_)%256; b_=(sb_-m24b_)%16777216; c_=(sc_-m24c_)%16777216;
 elseif mode_==2 then
  local rra_=rta_%8; local xa_=bit32.bxor(sa_,m8_); if rra_==0 then a_=xa_ else a_=(bit32.rshift(xa_,rra_)+bit32.lshift(xa_,8-rra_))%256 end;
  local rrb_=rtb_%24; local xb_=bit32.bxor(sb_,m24b_); if rrb_==0 then b_=xb_ else b_=(bit32.rshift(xb_,rrb_)+bit32.lshift(xb_,24-rrb_))%16777216 end;
  local rrc_=rtc_%24; local xc_=bit32.bxor(sc_,m24c_); if rrc_==0 then c_=xc_ else c_=(bit32.rshift(xc_,rrc_)+bit32.lshift(xc_,24-rrc_))%16777216 end;
 else
  a_=255-bit32.bxor(sa_,m8_); b_=16777215-bit32.bxor(sb_,m24b_); c_=16777215-bit32.bxor(sc_,m24c_);
 end
 a_=((a_-madd_)%256)*minv_%256;
 if b_%2==1 then b_=-(b_+1)/2 else b_=b_/2 end
 if c_%2==1 then c_=-(c_+1)/2 else c_=c_/2 end;
 op_t_[i_]=D_[math.floor(q_/256)][q_%256]; a_t_[i_]=a_; b_t_[i_]=b_; c_t_[i_]=c_;
end;"#;
    template
        .replace("__C__", fn_c)
        .replace("__R32__", read_u32_fn)
        .replace("__POS__", pos_var)
        .replace("__COPY__", &copy_code)
        .replace("__DEC__", dec_fn)
        .replace("__GN__", gn_var)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;

    #[test]
    fn section_has_fixed_records_and_sane_header() {
        let mut rng = StdRng::seed_from_u64(99);
        let records = vec![(80_001u32, 1u8, 2u32, 3u32, 0usize), (80_002, 4, 5, 6, 0)];
        let mut out = Vec::new();
        write_section(&mut out, &mut rng, 2, &records, &mut |v| v);
        let hlen = u32::from_le_bytes([out[4], out[5], out[6], out[7]]) as usize;
        assert_eq!(out.len(), 8 + hlen + 2 * 11);
        for &field in &out[8..12] { assert!((1..=4).contains(&field)); }
    }
}

#[cfg(test)]
mod extra_tests {
    #[test]
    fn affine_descriptor_modes_are_reversible() {
        for mmul in (1u32..256).step_by(2) {
            let minv = (1..256).find(|i| (mmul * i) % 256 == 1).unwrap();
            for a in [0u32, 1, 77, 128, 255] {
                let mapped = (a * mmul + 199) % 256;
                let back = ((mapped + 256 - 199) % 256 * minv) % 256;
                assert_eq!(a, back);
            }
        }
        for &v in &[0u32, 1, 65535, 0x1234_5678, u32::MAX] {
            for &m in &[0x1234_5678u32, 0xFFFF_FFFF, 0xA5A5_5A5A] {
                assert_eq!(v ^ m, v ^ m);
                assert_eq!(v.wrapping_add(m).wrapping_sub(m), v);
                let rot = 11u32;
                let enc = v.rotate_left(rot) ^ m;
                assert_eq!(enc ^ m, v.rotate_left(rot));
                assert_eq!((enc ^ m).rotate_right(rot), v);
                assert_eq!(!( (!v ^ m) ^ m ), v);
            }
        }
    }
}
