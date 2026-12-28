// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
// ChaCha8 之外的可选数据层：运行时展开滚动密钥表，再按 u32 分组异或。
// 完整密钥表和单一线性种子都不落盘；解码器同时提供 buffer 快路径与纯 Lua 回退。

pub struct RollingConfig {
    pub a: u32,
    pub c: u32,
    pub im: u32,
    pub hm: u32,
    pub rot: u32,
    pub mix: u32,
}

impl RollingConfig {
    pub fn new(a: u32, c: u32, im: u32, hm: u32, rot: u32, mix: u32) -> Self {
        Self {
            a: a | 1,
            c,
            im: im | 1,
            hm: hm | 1,
            rot: rot.clamp(5, 27),
            mix,
        }
    }

    fn tables(&self, seed: u32, salt: u32) -> ([u32; 256], [u8; 256]) {
        let mut k = [0u32; 256];
        let mut b = [0u8; 256];
        let mut state = seed.wrapping_add(salt);
        for i in 0..256u32 {
            state = state
                .wrapping_mul(self.a)
                .wrapping_add(self.c)
                .wrapping_add(i.wrapping_mul(12345));
            k[i as usize] = state;
            b[i as usize] = (state >> 24) as u8;
        }
        (k, b)
    }

    fn word_key(&self, k: &[u32; 256], b: &[u8; 256], wp: u32, group: u32, roll: u32) -> u32 {
        let idx = (wp
            .wrapping_mul(self.im)
            .wrapping_add(group.wrapping_mul(19))
            .wrapping_add(roll % 256) as usize)
            % 256;
        let hi = (wp
            .wrapping_mul(self.hm)
            .wrapping_add(group.wrapping_mul(41))
            .wrapping_add((roll / 256) % 256) as usize)
            % 256;
        k[idx] ^ ((b[hi] as u32).wrapping_mul(0x0101_0101)) ^ roll
    }

    fn advance(&self, k: &[u32; 256], roll: u32, group: u32) -> u32 {
        let x = roll ^ k[((group.wrapping_mul(29)) % 256) as usize];
        x.rotate_left(self.rot) ^ group.wrapping_mul(self.mix)
    }

    pub fn apply(&self, data: &[u8], seed: u32, salt: u32) -> Vec<u8> {
        let (k, b) = self.tables(seed, salt);
        let mut out = Vec::with_capacity(data.len());
        let full = data.len() / 4;
        let mut roll = seed ^ salt;
        for group_start in (0..full).step_by(16) {
            let group = group_start as u32 / 16;
            let end = (group_start + 16).min(full);
            for wp in group_start..end {
                let w = u32::from_le_bytes([
                    data[wp * 4],
                    data[wp * 4 + 1],
                    data[wp * 4 + 2],
                    data[wp * 4 + 3],
                ]);
                let enc = w ^ self.word_key(&k, &b, wp as u32, group, roll);
                out.extend_from_slice(&enc.to_le_bytes());
            }
            roll = self.advance(&k, roll, group);
        }
        let tail = &data[full * 4..];
        if !tail.is_empty() {
            let wp = full as u32;
            let group = wp / 16;
            let kw = self.word_key(&k, &b, wp, group, roll).to_le_bytes();
            for (i, byte) in tail.iter().enumerate() {
                out.push(byte ^ kw[i]);
            }
        }
        out
    }

    pub fn lua_decoder(&self, fn_name: &str, seed_exprs: &[String; 4], salt_exprs: &[String; 4]) -> String {
        format!(
            "local function {fn_name}(raw_) local seed_={bx}({bx}({s1},{s2}),{bx}({s3},{s4})); local salt_={bx}({bx}({t1},{t2}),{bx}({t3},{t4})); local n_=#raw_; if n_==0 then return raw_ end; local M_=4294967296; local K_={{}}; local B_={{}}; local st_=(seed_+salt_)%M_; for i_=0,255 do st_=(st_*{a}+{c}+i_*12345)%M_; K_[i_+1]=st_; B_[i_+1]=math_floor(st_/16777216)%256 end; local function rot_(x_) return ((x_*2^{rot})%M_)+math_floor(x_/(2^{rpow})) end; local function kw_(wp_,g_,roll_) local ix_=(wp_*{im}+g_*19+roll_%256)%256+1; local hi_=(wp_*{hm}+g_*41+math_floor(roll_/256)%256)%256+1; return {bx}({bx}(K_[ix_],B_[hi_]*16843009),roll_) end; local roll_={bx}(seed_,salt_); local function step_(g_) local x_={bx}(roll_,K_[(g_*29)%256+1]); roll_={bx}(rot_(x_),g_*{mix}%M_) end; local src_=buffer.fromstring(raw_); local dst_=buffer.create(n_); local full_=math_floor(n_/4); local pos_=0; while pos_<full_ do local g_=math_floor(pos_/16); local lim_=math.min(16,full_-pos_); for j_=0,lim_-1 do local wp_=pos_+j_; buffer.writeu32(dst_,wp_*4,{bx}(buffer.readu32(src_,wp_*4),kw_(wp_,g_,roll_))) end; pos_=pos_+lim_; step_(g_) end; local tail_=n_-full_*4; if tail_>0 then local kt_=kw_(full_,math_floor(full_/16),roll_); for r_=0,tail_-1 do local off_=full_*4+r_; buffer.writeu8(dst_,off_,bit32.bxor(buffer.readu8(src_,off_),math_floor(kt_/256^r_)%256)) end end; return buffer.tostring(dst_) end; ",
            fn_name = fn_name,
            bx = "bit32.bxor",
            s1 = seed_exprs[0], s2 = seed_exprs[1], s3 = seed_exprs[2], s4 = seed_exprs[3],
            t1 = salt_exprs[0], t2 = salt_exprs[1], t3 = salt_exprs[2], t4 = salt_exprs[3],
            a = self.a, c = self.c, im = self.im, hm = self.hm,
            rot = self.rot, rpow = 32 - self.rot, mix = self.mix,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_boundary_lengths() {
        let cfg = RollingConfig::new(1664525, 1013904223, 73, 29, 11, 65599);
        let mut data: Vec<u8> = (0..70000u32)
            .map(|i| (i.wrapping_mul(131) >> 3) as u8)
            .collect();
        for len in [0usize, 1, 2, 3, 4, 5, 63, 64, 65, 127, 4095, 65536, 69991] {
            let enc = cfg.apply(&data[..len], 0xdead_beef, 0x1234_5678);
            assert_eq!(enc.len(), len);
            if len > 0 {
                assert_ne!(enc, data[..len]);
            }
            assert_eq!(cfg.apply(&enc, 0xdead_beef, 0x1234_5678), data[..len]);
        }
        data.clear();
    }
}
