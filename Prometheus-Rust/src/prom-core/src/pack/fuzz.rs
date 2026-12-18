//! Round-trip checks for the packer.
//!
//! The encoder is validated against an independent implementation (`xz`), the
//! Lua side against the real interpreters, so a bug cannot cancel itself out.

#![cfg(test)]

use crate::pack::{lzma, pack_source};
use std::io::Write;
use std::process::Command;

fn xz_decode(bytes: &[u8]) -> Option<Vec<u8>> {
    let dir = std::env::temp_dir().join("prom-pack-fuzz");
    std::fs::create_dir_all(&dir).ok()?;
    let path = dir.join("s.lzma");
    std::fs::File::create(&path).ok()?.write_all(bytes).ok()?;
    let out = Command::new("xz")
        .args(["-d", "-c", "--format=raw", "--lzma1=lc=3,lp=0,pb=0"])
        .arg(&path)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(out.stdout)
}

struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) as u32
    }
    fn below(&mut self, n: u32) -> u32 {
        self.next() % n
    }
}

/// Payloads that walk every corner of the format: empty, single bytes, random
/// noise, long repeats (length 273 ceiling), far references (pos slot >= 14)
/// and zero runs (Ascii85 `z`).
fn corpus() -> Vec<Vec<u8>> {
    let mut out: Vec<Vec<u8>> = vec![
        Vec::new(),
        b"a".to_vec(),
        b"ab".to_vec(),
        b"aaa".to_vec(),
        vec![0u8; 4096],
        b"Prometheus0x5b".to_vec(),
    ];
    let mut rnd = Lcg(0x5b5b_5b5b);
    // pseudo random noise
    for &n in &[7usize, 63, 1024, 5000] {
        let mut v = Vec::with_capacity(n);
        for _ in 0..n {
            v.push((rnd.next() >> 11) as u8);
        }
        out.push(v);
    }
    // long runs: force matches up to the 273 byte ceiling
    let mut runs = Vec::new();
    for i in 0..300 {
        runs.extend(std::iter::repeat(((i % 251) as u8) | 0x20).take(273 + i % 17));
    }
    out.push(runs);
    // far matches: random blocks repeated after a gap
    let mut far = Vec::new();
    for k in 0..40 {
        let mut block = Vec::new();
        for _ in 0..(200 + k * 37) {
            block.push((rnd.next() >> 13) as u8);
        }
        far.extend_from_slice(&block);
        far.extend(std::iter::repeat(b'.').take(k * 11));
        far.extend_from_slice(&block);
    }
    out.push(far);
    // lua source shaped text
    let mut src = String::new();
    for i in 0..400 {
        src.push_str(&format!("local v{} = {{ {} }}\nprint(v{}, #v{})\n", i, i * 7, i, i));
    }
    out.push(src.into_bytes());
    out
}

#[test]
fn fuzz_encoder_matches_xz() {
    let mut checked = 0;
    for data in corpus() {
        let comp = lzma::compress(&data);
        let back = xz_decode(&comp).expect("xz must be able to decode our stream");
        assert_eq!(back, data, "xz mismatch on {} bytes", data.len());
        checked += 1;
        // and the ratio must never be catastrophic
        assert!(comp.len() <= data.len() + data.len() / 20 + 64, "expanded {} -> {}", data.len(), comp.len());
    }
    assert!(checked >= 12);
}

fn interpreter(name: &str) -> Option<String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../环境/toolchains/bin")
        .join(name);
    if root.exists() {
        return Some(root.to_string_lossy().into_owned());
    }
    if Command::new(name).arg("-v").output().is_ok() {
        return Some(name.to_string());
    }
    None
}

fn run(exe: &str, file: &std::path::Path) -> Option<String> {
    let out = Command::new(exe).arg(file).output().ok()?;
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

#[test]
fn loader_runs_on_both_interpreters() {
    let mut programs = vec![
        "print('pack ok')".to_string(),
        "local t={} for i=1,300 do t[i]=i*i end print(#t, t[300])".to_string(),
        "local s='' for i=1,200 do s=s..tostring(i%10) end print(#s, s:sub(1,10))".to_string(),
        "print(('abcdefghij'):rep(500):len())".to_string(),
        "local a={} for i=1,20 do a[i]={} for j=1,20 do a[i][j]=i*j end end print(a[20][20])"
            .to_string(),
    ];
    let long = "local big = '".to_string() + &"x".repeat(8000) + "' print(#big)";
    programs.push(long);
    let mixed = "local q = {}\n".to_string()
        + &(0..200)
            .map(|i| format!("q[{}] = 'v{}\\t{}'\n", i, i % 7, i * 3))
            .collect::<String>()
        + "print(#q, q[199])";
    programs.push(mixed);

    let dir = std::env::temp_dir().join("prom-pack-loader");
    std::fs::create_dir_all(&dir).unwrap();
    let mut ran = 0;
    for (i, src) in programs.iter().enumerate() {
        let plain = dir.join(format!("p{}.lua", i));
        let packed = dir.join(format!("k{}.lua", i));
        std::fs::write(&plain, src).unwrap();
        std::fs::write(&packed, pack_source(src)).unwrap();
        for name in ["lua5.1", "luau"] {
            let Some(exe) = interpreter(name) else { continue };
            let want = run(&exe, &plain).expect("plain run");
            let got = run(&exe, &packed).expect("packed run");
            assert_eq!(want, got, "{} disagreed on program {}", name, i);
            ran += 1;
        }
    }
    assert!(ran > 0, "no interpreter available");
}
