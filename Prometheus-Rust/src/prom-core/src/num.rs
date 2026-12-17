// lua number formatting/parsing. the reference runs on lua 5.1, so tostring is "%.14g".
// printf rounds the exact decimal expansion, not rust's shortest repr, so we do it
// by hand. msvcrt (windows lua builds) pads exponents to 3 digits and rounds ties
// away from zero; glibc pads to 2 and rounds ties to even.

const LIMB: u64 = 1_000_000_000;

struct Big {
    // base 1e9, little endian
    l: Vec<u64>,
}

impl Big {
    fn from_u64(mut v: u64) -> Big {
        let mut l = Vec::new();
        while v > 0 {
            l.push(v % LIMB);
            v /= LIMB;
        }
        Big { l }
    }

    fn mul(&mut self, m: u64) {
        let mut carry = 0u64;
        for x in self.l.iter_mut() {
            let v = *x * m + carry;
            *x = v % LIMB;
            carry = v / LIMB;
        }
        while carry > 0 {
            self.l.push(carry % LIMB);
            carry /= LIMB;
        }
    }

    fn digits(&self) -> String {
        let mut s = String::new();
        if self.l.is_empty() {
            return "0".into();
        }
        s.push_str(&self.l[self.l.len() - 1].to_string());
        for i in (0..self.l.len() - 1).rev() {
            s.push_str(&format!("{:09}", self.l[i]));
        }
        s
    }
}

// exact decimal digits of v (positive), plus the scientific exponent
fn exact(v: f64) -> (Vec<u8>, i32) {
    let bits = v.to_bits();
    let bexp = ((bits >> 52) & 0x7ff) as i32;
    let frac = bits & ((1u64 << 52) - 1);
    let (m, e2) = if bexp == 0 {
        (frac, -1074)
    } else {
        (frac | (1u64 << 52), bexp - 1075)
    };
    let mut b = Big::from_u64(m);
    let e10 = if e2 >= 0 {
        for _ in 0..e2 {
            b.mul(2);
        }
        0
    } else {
        for _ in 0..(-e2) {
            b.mul(5);
        }
        e2
    };
    let d = b.digits();
    let mut digits: Vec<u8> = d.into_bytes();
    // drop leading zeros (cannot happen for nonzero m, but stay safe)
    while digits.len() > 1 && digits[0] == b'0' {
        digits.remove(0);
    }
    let exp = digits.len() as i32 - 1 + e10;
    (digits, exp)
}

pub fn format_g(v: f64, prec: usize) -> String {
    if v.is_nan() {
        return "nan".into();
    }
    if v.is_infinite() {
        return if v < 0.0 { "-inf".into() } else { "inf".into() };
    }
    let neg = v.is_sign_negative();
    if v == 0.0 {
        return if neg { "-0".into() } else { "0".into() };
    }
    let (mut d, mut exp) = exact(v.abs());
    if d.len() > prec {
        let next = d[prec];
        d.truncate(prec);
        let up = if cfg!(windows) {
            next >= b'5'
        } else {
            next > b'5' || (next == b'5' && d[prec - 1] % 2 == 1)
        };
        if up {
            let mut i = prec;
            loop {
                if i == 0 {
                    d.insert(0, b'1');
                    d.pop();
                    exp += 1;
                    break;
                }
                i -= 1;
                if d[i] == b'9' {
                    d[i] = b'0';
                } else {
                    d[i] += 1;
                    break;
                }
            }
        }
    }
    while d.len() > 1 && *d.last().unwrap() == b'0' {
        d.pop();
    }
    let mut s = String::new();
    if neg {
        s.push('-');
    }
    if exp < -4 || exp >= prec as i32 {
        s.push(d[0] as char);
        if d.len() > 1 {
            s.push('.');
            s.push_str(std::str::from_utf8(&d[1..]).unwrap());
        }
        let sign = if exp < 0 { '-' } else { '+' };
        let a = exp.abs();
        let width = if cfg!(windows) { 3 } else { 2 };
        s.push('e');
        s.push(sign);
        s.push_str(&format!("{:0width$}", a, width = width));
    } else if exp >= 0 {
        let ip = exp as usize + 1;
        for i in 0..ip {
            s.push(if i < d.len() { d[i] as char } else { '0' });
        }
        if d.len() > ip {
            s.push('.');
            s.push_str(std::str::from_utf8(&d[ip..]).unwrap());
        }
    } else {
        s.push_str("0.");
        for _ in 0..(-exp - 1) {
            s.push('0');
        }
        s.push_str(std::str::from_utf8(&d).unwrap());
    }
    s
}

pub fn tostring_num(v: f64) -> String {
    format_g(v, 14)
}

// lua's tonumber(). accepts surrounding space, signs, decimal, 0x hex, .5 and 5.
pub fn tonumber(s: &[u8]) -> Option<f64> {
    let t = trim_ascii(s);
    if t.is_empty() {
        return None;
    }
    parse_num(t)
}

pub fn parse_num(t: &[u8]) -> Option<f64> {
    if t.is_empty() {
        return None;
    }
    let mut i = 0;
    let mut neg = false;
    if i < t.len() && (t[i] == b'+' || t[i] == b'-') {
        neg = t[i] == b'-';
        i += 1;
    }
    if i + 1 < t.len() && t[i] == b'0' && (t[i + 1] | 32) == b'x' {
        let mut v = 0f64;
        let mut any = false;
        i += 2;
        while i < t.len() {
            let d = hex_digit(t[i])?;
            v = v * 16.0 + d as f64;
            any = true;
            i += 1;
        }
        if !any {
            return None;
        }
        return Some(if neg { -v } else { v });
    }
    let mut seen_digit = false;
    let mut seen_dot = false;
    while i < t.len() {
        let c = t[i];
        if c.is_ascii_digit() {
            seen_digit = true;
            i += 1;
        } else if c == b'.' && !seen_dot {
            seen_dot = true;
            i += 1;
        } else {
            break;
        }
    }
    if !seen_digit {
        return None;
    }
    if i < t.len() && (t[i] | 32) == b'e' {
        i += 1;
        if i < t.len() && (t[i] == b'+' || t[i] == b'-') {
            i += 1;
        }
        let mut any = false;
        while i < t.len() && t[i].is_ascii_digit() {
            any = true;
            i += 1;
        }
        if !any {
            return None;
        }
    }
    if i != t.len() {
        return None;
    }
    let s = std::str::from_utf8(t).ok()?;
    s.parse::<f64>().ok().map(|v| if neg { -v } else { v })
}

pub fn hex_digit(c: u8) -> Option<u32> {
    match c {
        b'0'..=b'9' => Some((c - b'0') as u32),
        b'a'..=b'f' => Some((c - b'a' + 10) as u32),
        b'A'..=b'F' => Some((c - b'A' + 10) as u32),
        _ => None,
    }
}

pub fn trim_ascii(s: &[u8]) -> &[u8] {
    let mut a = 0;
    let mut b = s.len();
    while a < b && is_space(s[a]) {
        a += 1;
    }
    while b > a && is_space(s[b - 1]) {
        b -= 1;
    }
    &s[a..b]
}

pub fn is_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
}

// integer parse with base, mirroring tonumber(x, base) in the tokenizer
pub fn tonumber_base(s: &[u8], base: u32) -> Option<f64> {
    if s.is_empty() {
        return None;
    }
    let mut v = 0f64;
    for &c in s {
        let d = match c {
            b'0'..=b'9' => (c - b'0') as u32,
            b'a'..=b'z' => (c - b'a' + 10) as u32,
            b'A'..=b'Z' => (c - b'A' + 10) as u32,
            _ => return None,
        };
        if d >= base {
            return None;
        }
        v = v * base as f64 + d as f64;
    }
    Some(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    // ground truth from the local lua5.1 (msvcrt)
    #[allow(clippy::approx_constant)]
    #[test]
    fn g_format_basics() {
        assert_eq!(tostring_num(1.0), "1");
        assert_eq!(tostring_num(1.5), "1.5");
        assert_eq!(tostring_num(-0.0), "-0");
        assert_eq!(tostring_num(0.1 + 0.2), "0.3");
        assert_eq!(tostring_num(1.0 / 3.0), "0.33333333333333");
        assert_eq!(tostring_num(123456789012345.0), "1.2345678901235e+014");
        assert_eq!(tostring_num(3.14159265358979), "3.1415926535898");
        assert_eq!(tostring_num(1.2345678901234567), "1.2345678901235");
        assert_eq!(tostring_num(1e100), "1e+100");
        assert_eq!(tostring_num(-1e-100), "-1e-100");
        assert_eq!(tostring_num(0.000123456789012345), "0.00012345678901234");
        assert_eq!(tostring_num(2f64.powi(53)), "9.007199254741e+015");
        assert_eq!(format_g(0.1, 17), "0.10000000000000001");
        assert_eq!(format_g(1.0, 17), "1");
    }

    #[test]
    fn parses_lua_numbers() {
        assert_eq!(tonumber(b" 12 "), Some(12.0));
        assert_eq!(tonumber(b"0x10"), Some(16.0));
        assert_eq!(tonumber(b".5"), Some(0.5));
        assert_eq!(tonumber(b"5."), Some(5.0));
        assert_eq!(tonumber(b"1e3"), Some(1000.0));
        assert_eq!(tonumber(b"1e"), None);
        assert_eq!(tonumber(b"0b1"), None);
    }
}
