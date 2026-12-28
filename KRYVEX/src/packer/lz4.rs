// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
pub fn compress(input: &[u8]) -> Vec<u8> {
    const MIN_MATCH: usize = 4;
    const HASH_BITS: usize = 16;
    const HASH_SIZE: usize = 1 << HASH_BITS;
    let n = input.len();
    if n == 0 { return vec![0]; }
    let mut head = vec![-1i32; HASH_SIZE];
    let mut prev = vec![-1i32; n];
    let key = |p: usize| -> usize {
        let v = u32::from_le_bytes([input[p], input[p + 1], input[p + 2], input[p + 3]]);
        (v.wrapping_mul(2_654_435_761) >> 16) as usize
    };

    let mut out = Vec::with_capacity(n / 2);
    let mut anchor = 0usize;
    let mut i = 0usize;
    while i + MIN_MATCH <= n {
        let h = key(i);
        let mut cand = head[h];
        let mut best_len = 0usize;
        let mut best_pos = 0usize;
        let mut tries = 0usize;
        while cand >= 0 && tries < 64 {
            let p = cand as usize;
            if i - p <= 65_535 && (best_len < MIN_MATCH || (best_len < n - i && input[p + best_len] == input[i + best_len])) {
                let mut len = 0usize;
                while i + len < n && input[p + len] == input[i + len] { len += 1; }
                if len > best_len { best_len = len; best_pos = p; }
            }
            cand = prev[p];
            tries += 1;
        }
        prev[i] = head[h];
        head[h] = i as i32;

        if best_len >= MIN_MATCH {
            let lit = i - anchor;
            let ti = out.len();
            out.push(0);
            let ml = best_len - MIN_MATCH;
            out[ti] = ((lit.min(15) as u8) << 4) | (ml.min(15) as u8);
            if lit >= 15 {
                let mut r = lit - 15;
                while r >= 255 { out.push(255); r -= 255; }
                out.push(r as u8);
            }
            out.extend_from_slice(&input[anchor..i]);
            let off = i - best_pos;
            out.push((off & 255) as u8);
            out.push((off >> 8) as u8);
            if ml >= 15 {
                let mut r = ml - 15;
                while r >= 255 { out.push(255); r -= 255; }
                out.push(r as u8);
            }
            let limit = (i + best_len).min(n.saturating_sub(MIN_MATCH));
            for p in (i + 1)..limit {
                let hh = key(p);
                prev[p] = head[hh];
                head[hh] = p as i32;
            }
            i += best_len;
            anchor = i;
        } else {
            i += 1;
        }
    }

    let lit = n - anchor;
    out.push((lit.min(15) as u8) << 4);
    if lit >= 15 {
        let mut r = lit - 15;
        while r >= 255 { out.push(255); r -= 255; }
        out.push(r as u8);
    }
    out.extend_from_slice(&input[anchor..n]);
    out
}

#[cfg(test)]
fn decompress(data: &[u8], expected: usize) -> Vec<u8> {
    let mut out = vec![0u8; expected];
    let (mut i, mut n) = (0usize, 0usize);
    while i < data.len() && n < expected {
        let token = data[i]; i += 1;
        let mut ll = (token >> 4) as usize;
        if ll == 15 { loop { let b = data[i]; i += 1; ll += b as usize; if b < 255 { break; } } }
        out[n..n + ll].copy_from_slice(&data[i..i + ll]); i += ll; n += ll;
        if i < data.len() && n < expected {
            let off = data[i] as usize + data[i + 1] as usize * 256; i += 2;
            let mc = (token & 15) as usize;
            let mut ml = mc + 4;
            if mc == 15 { loop { let b = data[i]; i += 1; ml += b as usize; if b < 255 { break; } } }
            let src = n - off;
            for j in 0..ml { out[n + j] = out[src + j]; }
            n += ml;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrips_overlap_tail_and_incompressible_data() {
        for len in [0usize, 1, 2, 3, 4, 15, 16, 255, 4096, 70000] {
            let mut a = vec![0u8; len];
            for (i, b) in a.iter_mut().enumerate() { *b = ((i * i + i * 7) % 23) as u8; }
            assert_eq!(decompress(&compress(&a), len), a);
            let mut x: u32 = 0x12345678;
            let mut raw = vec![0u8; len];
            for b in &mut raw { x = x.wrapping_mul(1664525).wrapping_add(1013904223); *b = (x >> 24) as u8; }
            assert_eq!(decompress(&compress(&raw), len), raw);
        }
    }
}
