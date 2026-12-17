// traceback rewriting through a source map, ported from traceback.lua

use crate::paths::{map_directory, trace_is_absolute, trace_normalize};
use crate::sourcemap::{Location, SourceMap};
use crate::Error;

fn trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace())
}

fn basename(path: &str) -> String {
    let p = trace_normalize(path);
    p.rsplit('/').next().unwrap_or(&p).to_string()
}

fn strip_at(s: &str) -> &str {
    s.strip_prefix('@').unwrap_or(s)
}

fn map_file_matches(filename: &str, map_file: &str) -> bool {
    let filename = strip_at(trim(filename));
    let map_file = trim(map_file);
    if filename.is_empty() || map_file.is_empty() {
        return false;
    }
    let nf = trace_normalize(filename);
    let nf_file = trace_normalize(map_file);
    if nf == nf_file || basename(&nf) == basename(&nf_file) {
        return true;
    }
    if let Some(suffix) = nf.strip_prefix("...") {
        return suffix.len() >= 32 && nf_file.ends_with(suffix);
    }
    false
}

// Some(wrapper prefix) when the candidate line prefix names the generated file
fn source_match(candidate: &str, map_file: &str) -> Option<String> {
    let candidate = trim(candidate);
    let normalized = trace_normalize(strip_at(candidate));
    let target = trace_normalize(trim(map_file));
    if normalized == target {
        return Some(String::new());
    }
    // runtime prefixes like "lua: " or "lua5.1: "
    let bytes = candidate.as_bytes();
    if bytes
        .first()
        .map(|c| c.is_ascii_alphabetic())
        .unwrap_or(false)
    {
        let mut i = 0;
        while i < bytes.len()
            && (bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b'_' | b'.' | b'-'))
        {
            i += 1;
        }
        if i > 0 && bytes.get(i) == Some(&b':') {
            let mut j = i + 1;
            while j < bytes.len() && bytes[j] == b' ' {
                j += 1;
            }
            if j > i + 1 {
                let rest = &candidate[j..];
                if map_file_matches(rest, map_file) {
                    return Some(candidate[..j].to_string());
                }
            }
        }
    }
    if map_file_matches(candidate, map_file) {
        return Some(String::new());
    }
    None
}

struct LuaLoc {
    start: usize,
    line: u32,
    wrapper: String,
}

fn find_lua_location(line: &str, map_file: &str) -> Option<LuaLoc> {
    let b = line.as_bytes();
    let mut i = 0usize;
    let mut selected: Option<LuaLoc> = None;
    while i < b.len() {
        if b[i] == b':' {
            let mut j = i + 1;
            while j < b.len() && b[j].is_ascii_digit() {
                j += 1;
            }
            if j > i + 1 && j < b.len() && b[j] == b':' {
                let candidate = &line[..i];
                if let Some(wrapper) = source_match(candidate, map_file) {
                    let num: u32 = line[i + 1..j].parse().unwrap_or(0);
                    selected = Some(LuaLoc {
                        start: i,
                        line: num,
                        wrapper,
                    });
                }
                i = j + 1;
                continue;
            }
        }
        i += 1;
    }
    selected
}

struct LuauLoc {
    prefix: String,
    separator: String,
    line: u32,
    suffix: String,
}

fn find_luau_location(line: &str, map_file: &str) -> Option<LuauLoc> {
    let indent: String = line.chars().take_while(|c| c.is_whitespace()).collect();
    let body = &line[indent.len()..];
    let b = body.as_bytes();
    if !body.starts_with("Script") {
        return None;
    }
    let mut i = 6;
    if i >= b.len() || b[i] != b' ' {
        return None;
    }
    while i < b.len() && b[i] == b' ' {
        i += 1;
    }
    if i >= b.len() || (b[i] != 0x22 && b[i] != 0x27) {
        return None;
    }
    let quote = b[i];
    i += 1;
    let fname_start = i;
    while i < b.len() && b[i] != quote {
        i += 1;
    }
    if i >= b.len() {
        return None;
    }
    let filename = &body[fname_start..i];
    i += 1;
    // , spaces Line spaces digits
    if b.get(i) != Some(&b',') {
        return None;
    }
    let sep_start = i.saturating_sub(1);
    i += 1;
    while i < b.len() && b[i] == b' ' {
        i += 1;
    }
    if !body[i..].starts_with("Line") {
        return None;
    }
    i += 4;
    if i >= b.len() || b[i] != b' ' {
        return None;
    }
    while i < b.len() && b[i] == b' ' {
        i += 1;
    }
    let num_start = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i == num_start {
        return None;
    }
    source_match(filename, map_file)?;
    Some(LuauLoc {
        prefix: body[..fname_start].to_string(),
        separator: body[sep_start..num_start].to_string(),
        line: body[num_start..i].parse().unwrap_or(0),
        suffix: body[i..].to_string(),
    })
}

fn split_lines(value: &[u8]) -> (Vec<&[u8]>, bool) {
    let mut lines = Vec::new();
    let mut start = 0usize;
    loop {
        match value[start..].iter().position(|c| *c == 10) {
            None => {
                if start < value.len() {
                    let mut end = value.len();
                    if value[end - 1] == 13 {
                        end -= 1;
                    }
                    lines.push(&value[start..end]);
                }
                break;
            }
            Some(p) => {
                let nl = start + p;
                lines.push(&value[start..nl]);
                start = nl + 1;
                if start >= value.len() {
                    break;
                }
            }
        }
    }
    (lines, value.last() == Some(&10))
}

fn resolve_source_path(source: &str, source_root: Option<&str>, map_path: &str) -> String {
    let norm = trace_normalize(source);
    if trace_is_absolute(&norm) {
        return norm;
    }
    let mut root = trace_normalize(source_root.unwrap_or(""));
    if !root.is_empty() && !trace_is_absolute(&root) {
        root = format!("{}/{}", map_directory(map_path), root);
    } else if root.is_empty() {
        root = map_directory(map_path);
    }
    trace_normalize(&format!("{}/{}", root, norm))
}

fn read_source(
    source: &str,
    source_root: Option<&str>,
    map_path: &str,
) -> (Option<Vec<u8>>, String) {
    let path = resolve_source_path(source, source_root, map_path);
    match std::fs::read(&path) {
        Ok(c) => (Some(c), path),
        Err(_) => (None, path),
    }
}

fn excerpt_lines(content: &[u8]) -> Vec<&[u8]> {
    let mut lines = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    while i < content.len() {
        if content[i] == b'\r' || content[i] == b'\n' {
            lines.push(&content[start..i]);
            let paired = i + 1 < content.len()
                && ((content[i] == b'\r' && content[i + 1] == b'\n')
                    || (content[i] == b'\n' && content[i + 1] == b'\r'));
            i += if paired { 2 } else { 1 };
            start = i;
        } else {
            i += 1;
        }
    }
    lines.push(&content[start..]);
    lines
}

fn loc_content(loc: &Location, map: &SourceMap, map_path: &str) -> (Option<Vec<u8>>, String) {
    if let Some(c) = &loc.content {
        return (Some(c.as_bytes().to_vec()), String::new());
    }
    read_source(&loc.source, map.source_root.as_deref(), map_path)
}

pub fn format(traceback: &[u8], map: &SourceMap, map_path: &str) -> Result<Vec<u8>, Error> {
    let (lines, had_trailing) = split_lines(traceback);
    let map_file = map.file.as_deref().unwrap_or("");
    let mut rewritten: Vec<Vec<u8>> = Vec::new();
    let mut locations: Vec<Location> = Vec::new();
    for raw in lines {
        let line = String::from_utf8_lossy(raw).into_owned();
        if let Some(luau) = find_luau_location(&line, map_file) {
            if let Some(loc) = map.lookup(luau.line) {
                let indent: String = line.chars().take_while(|c| c.is_whitespace()).collect();
                let new_line = format!(
                    "{}{}{}{}{}{}",
                    indent, luau.prefix, loc.source, luau.separator, loc.line, luau.suffix
                );
                rewritten.push(new_line.into_bytes());
                locations.push(loc.clone());
                continue;
            }
        }
        if let Some(loc) = find_lua_location(&line, map_file) {
            if let Some(mapped) = map.lookup(loc.line) {
                let prefix: String = line.chars().take_while(|c| c.is_whitespace()).collect();
                let num = loc.line.to_string();
                let suffix = &line[loc.start + num.len() + 1..];
                let new_line = format!(
                    "{}{}{}:{}{}",
                    prefix, loc.wrapper, mapped.source, mapped.line, suffix
                );
                rewritten.push(new_line.into_bytes());
                locations.push(mapped.clone());
                continue;
            }
        }
        rewritten.push(raw.to_vec());
    }
    if !locations.is_empty() {
        let mut blocks: Vec<Vec<u8>> = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for loc in &locations {
            let key = format!("{}:{}", loc.source, loc.line);
            if !seen.insert(key) {
                continue;
            }
            let (content, source_path) = loc_content(loc, map, map_path);
            let mut block: Vec<u8> = Vec::new();
            block.extend_from_slice(format!("  {}:{}\n", loc.source, loc.line).as_bytes());
            match content {
                None => block.extend_from_slice(
                    format!(
                        "    (source excerpt unavailable: could not read {})",
                        source_path
                    )
                    .as_bytes(),
                ),
                Some(c) => {
                    let src_lines = excerpt_lines(&c);
                    if src_lines.is_empty() {
                        block.extend_from_slice(
                            b"    (source excerpt unavailable: source is empty)",
                        );
                    } else {
                        let first = loc.line.saturating_sub(2).max(1) as usize;
                        let last = (loc.line as usize + 2).min(src_lines.len());
                        for n in first..=last {
                            let marker = if n == loc.line as usize { ">" } else { " " };
                            block.extend_from_slice(format!("    {} {} | ", marker, n).as_bytes());
                            block.extend_from_slice(src_lines[n - 1]);
                            block.push(b'\n');
                        }
                        block.pop();
                    }
                }
            }
            blocks.push(block);
        }
        rewritten.push(Vec::new());
        rewritten.push(b"Source excerpts:".to_vec());
        rewritten.extend(blocks);
    }
    let mut out: Vec<u8> = Vec::new();
    for (i, l) in rewritten.iter().enumerate() {
        if i > 0 {
            out.push(b'\n');
        }
        out.extend_from_slice(l);
    }
    if had_trailing {
        out.push(b'\n');
    }
    Ok(out)
}
