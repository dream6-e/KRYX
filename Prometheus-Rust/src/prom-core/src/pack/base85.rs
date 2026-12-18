// Ascii85 (5 chars -> 4 bytes, big endian) with the usual `z` shorthand for a
// group of four zero bytes.  The loader in `template.lua` decodes it with plain
// arithmetic, so no `string.pack` / bit library is required.

pub fn encode(data: &[u8]) -> String {
    let mut out = String::new();
    let mut i = 0;
    let group = |v: u32, out: &mut String| {
        let mut buf = [0u8; 5];
        let mut v = v;
        let mut k = 4i32;
        while k >= 0 {
            buf[k as usize] = (v % 85) as u8 + 33;
            v /= 85;
            k -= 1;
        }
        out.push_str(std::str::from_utf8(&buf).unwrap());
    };
    while i + 4 <= data.len() {
        let v = u32::from_be_bytes([data[i], data[i + 1], data[i + 2], data[i + 3]]);
        if v == 0 {
            out.push('z');
        } else {
            group(v, &mut out);
        }
        i += 4;
    }
    if i < data.len() {
        let mut tail = [0u8; 4];
        tail[..data.len() - i].copy_from_slice(&data[i..]);
        group(u32::from_be_bytes(tail), &mut out);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_groups_collapse() {
        assert_eq!(encode(&[0, 0, 0, 0]), "z");
        assert_eq!(encode(&[0, 0, 0, 0, 0, 0, 0, 0]), "zz");
    }

    #[test]
    fn every_group_is_five_chars() {
        let s = encode(b"Prometheus0x5b!");
        assert_eq!(s.len(), 20);
        assert!(s.bytes().all(|b| (33..=117).contains(&b)));
    }
}
