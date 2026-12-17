// path helpers used by the cli for source map rebasing, ported from cli.lua

use crate::sourcemap::SourceMap;
use crate::Error;

fn path_info(path: &str) -> (String, Vec<String>, bool) {
    let p = path.replace('\\', "/");
    let mut root = String::new();
    let mut rest = p.clone();
    let mut absolute = false;
    let bytes = p.as_bytes();
    if p.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && bytes[2] == b'/' {
        root = format!("{}/", &p[..2]);
        rest = p[3..].to_string();
        absolute = true;
    } else if p.starts_with('/') {
        root = "/".into();
        rest = p.strip_prefix('/').unwrap_or(&p).to_string();
        absolute = true;
    }
    let mut parts: Vec<String> = Vec::new();
    for part in rest.split('/') {
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".." {
            if parts.last().map(|x| x != "..").unwrap_or(false) {
                parts.pop();
            } else if !absolute {
                parts.push(part.to_string());
            }
        } else {
            parts.push(part.to_string());
        }
    }
    (root, parts, absolute)
}

pub fn normalize_path(path: &str) -> String {
    let (root, parts, absolute) = path_info(path);
    let value = format!("{}{}", root, parts.join("/"));
    if value.is_empty() {
        return ".".into();
    }
    if absolute && parts.is_empty() {
        return root;
    }
    value
}

fn path_directory(path: &str) -> String {
    let n = normalize_path(path);
    match n.rfind('/') {
        None => ".".into(),
        Some(i) => {
            let d = &n[..i];
            if d.is_empty() {
                "/".into()
            } else if d.len() == 2 && d.as_bytes()[1] == b':' {
                format!("{}/", d)
            } else {
                d.to_string()
            }
        }
    }
}

fn is_absolute(path: &str) -> bool {
    let p = path.replace('\\', "/");
    p.starts_with('/')
        || (p.len() >= 3
            && p.as_bytes()[0].is_ascii_alphabetic()
            && p.as_bytes()[1] == b':'
            && p.as_bytes()[2] == b'/')
}

fn current_dir() -> Option<String> {
    let d = std::env::current_dir().ok()?;
    Some(normalize_path(&d.to_string_lossy()))
}

fn leading_parents(path: &str) -> usize {
    let (_, parts, absolute) = path_info(path);
    if absolute {
        return 0;
    }
    parts.iter().take_while(|p| p.as_str() == "..").count()
}

fn relative_path(from: &str, target: &str) -> String {
    let (fr, fp, fa) = path_info(from);
    let (tr, tp, ta) = path_info(target);
    let drive = fr.len() == 3 && fr.as_bytes()[1] == b':';
    if fa != ta || fr.to_lowercase() != tr.to_lowercase() {
        return normalize_path(target);
    }
    let mut common = 0;
    while common < fp.len() && common < tp.len() {
        let a = &fp[common];
        let b = &tp[common];
        let same = if drive {
            a.to_lowercase() == b.to_lowercase()
        } else {
            a == b
        };
        if !same {
            break;
        }
        common += 1;
    }
    let mut out: Vec<&str> = Vec::new();
    out.extend(std::iter::repeat_n("..", fp.len() - common));
    for p in &tp[common..] {
        out.push(p);
    }
    if out.is_empty() {
        ".".into()
    } else {
        out.join("/")
    }
}

pub fn paths_equal(a: &str, b: &str) -> Result<bool, Error> {
    let mut a = normalize_path(a);
    let mut b = normalize_path(b);
    if is_absolute(&a) != is_absolute(&b) {
        let cwd = current_dir().ok_or_else(|| {
            Error::General("Could not determine the current directory to compare file paths".into())
        })?;
        if !is_absolute(&a) {
            a = normalize_path(&format!("{}/{}", cwd, a));
        }
        if !is_absolute(&b) {
            b = normalize_path(&format!("{}/{}", cwd, b));
        }
    }
    #[cfg(windows)]
    {
        Ok(a.to_lowercase() == b.to_lowercase())
    }
    #[cfg(not(windows))]
    {
        Ok(a == b)
    }
}

fn scheme(s: &str) -> bool {
    let b = s.as_bytes();
    if b.is_empty() || !b[0].is_ascii_alphabetic() {
        return false;
    }
    let mut i = 1;
    while i < b.len() && (b[i].is_ascii_alphanumeric() || matches!(b[i], b'+' | b'.' | b'-')) {
        i += 1;
    }
    s[i..].starts_with("://")
}

pub fn rebase_map_sources(map: &mut SourceMap, map_path: &str) -> Result<(), Error> {
    let dir = path_directory(map_path);
    let mut cwd: Option<String> = None;
    for i in 0..map.sources.len() {
        let src = map.sources[i].clone();
        if scheme(&src) || is_absolute(&src) {
            continue;
        }
        let normalized = normalize_path(&src);
        let needs_cwd = is_absolute(&dir) || leading_parents(&dir) != leading_parents(&normalized);
        if needs_cwd {
            if cwd.is_none() {
                cwd = Some(current_dir().ok_or_else(|| {
                    Error::General(
                        "Could not determine the current directory to rebase source paths".into(),
                    )
                })?);
            }
            let absolute = normalize_path(&format!("{}/{}", cwd.as_ref().unwrap(), normalized));
            map.sources[i] = relative_path(&dir, &absolute);
        } else {
            map.sources[i] = relative_path(&dir, &normalized);
        }
    }
    Ok(())
}

pub fn check_map_paths(map_path: &str, input: &str, output: &str) -> Result<(), Error> {
    if paths_equal(map_path, output)? {
        return Err(Error::General(
            "The source map path must differ from the generated output path".into(),
        ));
    }
    if paths_equal(map_path, input)? {
        return Err(Error::General(
            "The source map path must differ from the input source path".into(),
        ));
    }
    Ok(())
}

// used by trace to resolve source map entries
pub fn map_directory(path: &str) -> String {
    path_directory(path)
}

pub fn trace_is_absolute(path: &str) -> bool {
    is_absolute(path)
}

pub fn trace_normalize(path: &str) -> String {
    // traceback normalization is simpler: backslashes to slashes, collapse runs
    let s = path.replace('\\', "/");
    let mut out = String::new();
    let mut prev = false;
    for c in s.chars() {
        if c == '/' {
            if !prev {
                out.push('/');
            }
            prev = true;
        } else {
            out.push(c);
            prev = false;
        }
    }
    out
}
