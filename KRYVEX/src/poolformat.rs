// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
use rand::{thread_rng, Rng};
use regex::Regex;

fn mask_literals_and_comments(code: &str) -> Vec<u8> {
    let b = code.as_bytes();
    let mut out = b.to_vec();
    let mut i = 0usize;
    while i < b.len() {
        if i + 1 < b.len() && b[i] == b'-' && b[i + 1] == b'-' {
            let start = i;
            i += 2;
            let mut long = None;
            if i < b.len() && b[i] == b'[' {
                let mut j = i + 1;
                while j < b.len() && b[j] == b'=' { j += 1; }
                if j < b.len() && b[j] == b'[' {
                    let mut close = vec![b']'];
                    close.extend(std::iter::repeat(b'=').take(j - i - 1));
                    close.push(b']');
                    long = Some((j + 1 - i, close));
                }
            }
            if let Some((open_len, close)) = long {
                let mut end = i + open_len;
                while end + close.len() <= b.len() && &b[end..end + close.len()] != close.as_slice() { end += 1; }
                let stop = if end + close.len() <= b.len() { end + close.len() } else { b.len() };
                for k in start..stop { if out[k] != b'\n' { out[k] = b' '; } }
                i = stop;
            } else {
                while i < b.len() && b[i] != b'\n' { i += 1; }
                for k in start..i { out[k] = b' '; }
            }
            continue;
        }
        if b[i] == b'\'' || b[i] == b'"' {
            let quote = b[i];
            let start = i;
            i += 1;
            while i < b.len() {
                if b[i] == b'\\' { i = (i + 2).min(b.len()); continue; }
                i += 1;
                if b[i - 1] == quote { break; }
            }
            for k in start..i.min(b.len()) { if out[k] != b'\n' { out[k] = b' '; } }
            continue;
        }
        if b[i] == b'[' {
            let mut j = i + 1;
            while j < b.len() && b[j] == b'=' { j += 1; }
            if j < b.len() && b[j] == b'[' {
                let mut close = vec![b']'];
                close.extend(std::iter::repeat(b'=').take(j - i - 1));
                close.push(b']');
                let start = i;
                let open_len = j + 1 - i;
                let mut end = i + open_len;
                while end + close.len() <= b.len() && &b[end..end + close.len()] != close.as_slice() { end += 1; }
                let stop = if end + close.len() <= b.len() { end + close.len() } else { b.len() };
                for k in start..stop { if out[k] != b'\n' { out[k] = b' '; } }
                i = stop;
                continue;
            }
        }
        i += 1;
    }
    out
}

fn parse_token(text: &str) -> Option<u64> {
    let clean = text.replace('_', "");
    if let Some(v) = clean.strip_prefix("0x").or_else(|| clean.strip_prefix("0X")) {
        u64::from_str_radix(v, 16).ok()
    } else if let Some(v) = clean.strip_prefix("0b").or_else(|| clean.strip_prefix("0B")) {
        u64::from_str_radix(v, 2).ok()
    } else {
        clean.parse().ok()
    }
}

pub fn normalize_pool_numbers(code: &str) -> String {
    let masked = mask_literals_and_comments(code);
    let key_re = Regex::new(r"\[(?:0[xX][0-9A-Fa-f_]+|0[bB][01_]+|[0-9]+)\]\s*=\s*\{").unwrap();
    let num_re = Regex::new(r"0[xX][0-9A-Fa-f_]+|0[bB][01_]+|[0-9]+").unwrap();

    let mut entries: Vec<(usize, usize)> = Vec::new();
    for m in key_re.find_iter(std::str::from_utf8(&masked).unwrap()) {
        let open = m.end() - 1;
        let mut depth = 0usize;
        let mut pos = open;
        while pos < masked.len() {
            if masked[pos] == b'{' { depth += 1; }
            if masked[pos] == b'}' {
                depth -= 1;
                if depth == 0 { pos += 1; break; }
            }
            pos += 1;
        }
        if depth == 0 { entries.push((m.start(), pos)); }
    }

    let mut groups: Vec<(usize, usize)> = Vec::new();
    let mut current: Vec<(usize, usize)> = Vec::new();
    for entry in entries {
        if let Some(last) = current.last() {
            let between = &masked[last.1..entry.0];
            if !between.iter().all(|b| b.is_ascii_whitespace() || *b == b',') {
                if current.len() > 10 { groups.push((current[0].0, current.last().unwrap().1)); }
                current.clear();
            }
        }
        current.push(entry);
    }
    if current.len() > 10 { groups.push((current[0].0, current.last().unwrap().1)); }
    if groups.is_empty() { return code.to_string(); }

    let mut replacements: Vec<(usize, usize, String)> = Vec::new();
    let mut rng = thread_rng();
    for (start, end) in groups {
        let slice = std::str::from_utf8(&masked[start..end]).unwrap();
        for m in num_re.find_iter(slice) {
            let token = &code[start + m.start()..start + m.end()];
            if let Some(value) = parse_token(token) {
                let formatted = if rng.random_bool(0.5) { format!("0x{:X}", value) } else { value.to_string() };
                replacements.push((start + m.start(), start + m.end(), formatted));
            }
        }
    }
    replacements.sort_by_key(|r| r.0);
    replacements.reverse();
    let mut result = code.to_string();
    for (a, b, text) in replacements { result.replace_range(a..b, &text); }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pool_numbers_use_only_clean_decimal_or_hex() {
        let mut entries = String::new();
        for i in 0..16 { entries.push_str(&format!("[0x{:08X}_1]={{0x00{:X},0b1010_{},}} ,", i + 1, i + 2, i)); }
        let code = format!("local p={{{entries}}}; local s=\"[9]={{0b111}}\"; local outside=0x000A_F");
        let out = normalize_pool_numbers(&code);
        assert!(out.contains("local s=\"[9]={{0b111}}\"") || out.contains("local s=\"[9]={0b111}\""));
        assert!(out.contains("local outside=0x000A_F"));
        let pool_end = out.find("}; local s").unwrap();
        let pool = &out[..pool_end];
        assert!(!pool.contains("0b") && !pool.contains('_'));
        for m in Regex::new(r"0[xX][0-9A-Fa-f_]+|0[bB][01_]+|[0-9]+").unwrap().find_iter(pool) {
            let t = &pool[m.start()..m.end()];
            if let Some(rest) = t.strip_prefix("0x") { assert!(!rest.starts_with('0') || rest == "0"); }
        }
    }
}
