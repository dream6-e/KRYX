// source map v3, ported from sourcemap.lua. mappings are line based, columns are 0.

use std::collections::BTreeMap;

use crate::ast::{Ast, Span};
use crate::json::{self, Json};
use crate::Error;

const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn vlq(v: i64) -> String {
    let mut n = v.unsigned_abs() * 2 + u64::from(v < 0);
    let mut out = String::new();
    loop {
        let mut d = (n % 32) as usize;
        n /= 32;
        if n > 0 {
            d += 32;
        }
        out.push(ALPHABET[d] as char);
        if n == 0 {
            break;
        }
    }
    out
}

fn digit(c: u8) -> Option<i64> {
    ALPHABET.iter().position(|x| *x == c).map(|p| p as i64)
}

fn decode_segment(seg: &[u8]) -> Result<Vec<i64>, Error> {
    let mut vals = Vec::new();
    let mut value: u64 = 0;
    let mut shift = 0;
    for &c in seg {
        let d = digit(c)
            .ok_or_else(|| Error::General("Invalid source map: invalid Base64 VLQ digit".into()))?
            as u64;
        value += (d % 32) << shift;
        if value > 4294967295 || shift > 30 {
            return Err(Error::General("Invalid source map: VLQ overflow".into()));
        }
        if d < 32 {
            let neg = value % 2 == 1;
            let v = (value / 2) as i64;
            vals.push(if neg { -v } else { v });
            value = 0;
            shift = 0;
        } else {
            shift += 5;
        }
    }
    if shift != 0 {
        return Err(Error::General("Invalid source map: incomplete VLQ".into()));
    }
    if !(vals.len() == 1 || vals.len() == 4 || vals.len() == 5) {
        return Err(Error::General(
            "Invalid source map: segment must have 1, 4 or 5 fields".into(),
        ));
    }
    Ok(vals)
}

#[derive(Clone, Debug)]
pub struct Location {
    pub source: String,
    pub line: u32,
    pub content: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct SourceMap {
    pub sources: Vec<String>,
    pub names: Vec<String>,
    pub mappings: String,
    pub file: Option<String>,
    pub source_root: Option<String>,
    // Some => field present; None entries are json null
    pub sources_content: Option<Vec<Option<String>>>,
    pub lookup: Vec<Option<Location>>,
    // build-time warnings (invalid utf-8 source text), not part of the json
    pub build_warnings: Vec<String>,
}

impl SourceMap {
    pub fn build(
        ast: &Ast,
        origins: &[Option<Span>],
        count: usize,
        include_sources: bool,
    ) -> SourceMap {
        let mut map = SourceMap {
            sources: Vec::new(),
            names: Vec::new(),
            mappings: String::new(),
            file: None,
            source_root: None,
            sources_content: if include_sources {
                Some(Vec::new())
            } else {
                None
            },
            lookup: Vec::new(),
            build_warnings: Vec::new(),
        };
        let mut ids: std::collections::HashMap<u32, usize> = std::collections::HashMap::new();
        let mut last_source: i64 = 0;
        let mut last_line: i64 = 0;
        let mut lines: Vec<String> = Vec::with_capacity(count);
        for i in 1..=count {
            match origins.get(i).and_then(|x| *x) {
                Some(o) => {
                    let id = match ids.get(&o.source) {
                        Some(id) => *id,
                        None => {
                            let id = map.sources.len() + 1;
                            ids.insert(o.source, id);
                            let rec = &ast.sources[o.source as usize];
                            map.sources.push(rec.path.clone());
                            if let Some(content) = &mut map.sources_content {
                                let valid = rec
                                    .content
                                    .as_ref()
                                    .map(|c| json::is_valid_utf8(c))
                                    .unwrap_or(true);
                                if !valid {
                                    map.build_warnings.push(format!(
                                        "Omitting embedded source content for {}: invalid UTF-8",
                                        rec.path
                                    ));
                                    content.push(None);
                                } else {
                                    content.push(
                                        rec.content
                                            .as_ref()
                                            .map(|c| String::from_utf8_lossy(c).into_owned()),
                                    );
                                }
                            }
                            id
                        }
                    };
                    let original_line = o.start_line as i64 - 1;
                    lines.push(format!(
                        "A{}{}A",
                        vlq(id as i64 - 1 - last_source),
                        vlq(original_line - last_line)
                    ));
                    last_source = id as i64 - 1;
                    last_line = original_line;
                }
                None => lines.push(String::new()),
            }
        }
        map.mappings = lines.join(";");
        let _ = map.build_lookup();
        map
    }

    pub fn encode(&self) -> String {
        let mut obj: BTreeMap<String, Json> = BTreeMap::new();
        obj.insert("version".into(), Json::Num(3.0));
        obj.insert(
            "sources".into(),
            Json::Arr(self.sources.iter().map(|s| Json::Str(s.clone())).collect()),
        );
        obj.insert(
            "names".into(),
            Json::Arr(self.names.iter().map(|s| Json::Str(s.clone())).collect()),
        );
        obj.insert("mappings".into(), Json::Str(self.mappings.clone()));
        if let Some(f) = &self.file {
            obj.insert("file".into(), Json::Str(f.clone()));
        }
        if let Some(r) = &self.source_root {
            obj.insert("sourceRoot".into(), Json::Str(r.clone()));
        }
        if let Some(sc) = &self.sources_content {
            obj.insert(
                "sourcesContent".into(),
                Json::Arr(
                    sc.iter()
                        .map(|x| match x {
                            Some(s) => Json::Str(s.clone()),
                            None => Json::Null,
                        })
                        .collect(),
                ),
            );
        }
        json::encode(&Json::Obj(obj))
    }

    pub fn decode(text: &[u8]) -> Result<SourceMap, Error> {
        let v = json::decode(text)?;
        let obj = match v {
            Json::Obj(o) => o,
            _ => {
                return Err(Error::General(
                    "Invalid source map: expected an object".into(),
                ))
            }
        };
        let version = match obj.get("version") {
            Some(Json::Num(n)) if *n == 3.0 => 3,
            _ => {
                return Err(Error::General(
                    "Invalid source map: expected version 3".into(),
                ))
            }
        };
        let _ = version;
        let sources = str_array(obj.get("sources"), "sources")?;
        let names = str_array(obj.get("names"), "names")?;
        let mappings = match obj.get("mappings") {
            Some(Json::Str(s)) => s.clone(),
            _ => {
                return Err(Error::General(
                    "Invalid source map: expected sources, names and mappings".into(),
                ))
            }
        };
        let file = match obj.get("file") {
            Some(Json::Str(s)) => Some(s.clone()),
            Some(_) => {
                return Err(Error::General(
                    "Invalid source map: file must be a string".into(),
                ))
            }
            None => None,
        };
        let source_root = match obj.get("sourceRoot") {
            Some(Json::Str(s)) => Some(s.clone()),
            Some(_) => {
                return Err(Error::General(
                    "Invalid source map: sourceRoot must be a string".into(),
                ))
            }
            None => None,
        };
        let sources_content = match obj.get("sourcesContent") {
            None => None,
            Some(Json::Arr(a)) => {
                if a.len() != sources.len() {
                    return Err(Error::General(
                        "Invalid source map: sourcesContent must match sources".into(),
                    ));
                }
                let mut out = Vec::new();
                for x in a {
                    match x {
                        Json::Null => out.push(None),
                        Json::Str(s) => out.push(Some(s.clone())),
                        _ => {
                            return Err(Error::General(
                                "Invalid source map: invalid sourcesContent entry".into(),
                            ))
                        }
                    }
                }
                Some(out)
            }
            Some(_) => {
                return Err(Error::General(
                    "Invalid source map: sourcesContent must be an array".into(),
                ))
            }
        };
        let mut map = SourceMap {
            sources,
            names,
            mappings,
            file,
            source_root,
            sources_content,
            lookup: Vec::new(),
            build_warnings: Vec::new(),
        };
        map.build_lookup()?;
        Ok(map)
    }

    fn build_lookup(&mut self) -> Result<(), Error> {
        let mut result: Vec<Option<Location>> = vec![None];
        let mut source_index: i64 = 0;
        let mut original_line: i64 = 0;
        let mut original_column: i64 = 0;
        let mut name_index: i64 = 0;
        for (li, line) in self.mappings.split(';').enumerate() {
            let line_no = li + 1;
            if !line.is_empty() {
                for seg in line.split(',') {
                    if seg.is_empty() {
                        continue;
                    }
                    let fields = decode_segment(seg.as_bytes())?;
                    if fields[0] < 0 {
                        return Err(Error::General(
                            "Invalid source map: generated columns must be ordered".into(),
                        ));
                    }
                    if fields.len() > 1 {
                        source_index += fields[1];
                        original_line += fields[2];
                        original_column += fields[3];
                        if source_index < 0
                            || source_index >= self.sources.len() as i64
                            || original_line < 0
                            || original_column < 0
                        {
                            return Err(Error::General(
                                "Invalid source map: mapping references invalid source or position"
                                    .into(),
                            ));
                        }
                        if fields.len() == 5 {
                            name_index += fields[4];
                            if name_index < 0 || name_index >= self.names.len() as i64 {
                                return Err(Error::General(
                                    "Invalid source map: invalid name index".into(),
                                ));
                            }
                        }
                        if result.len() <= line_no {
                            result.resize(line_no + 1, None);
                        }
                        if result[line_no].is_none() {
                            let content = self
                                .sources_content
                                .as_ref()
                                .and_then(|c| c.get(source_index as usize).cloned().flatten());
                            result[line_no] = Some(Location {
                                source: self.sources[source_index as usize].clone(),
                                line: original_line as u32 + 1,
                                content,
                            });
                        }
                    }
                }
            }
            if result.len() <= line_no {
                result.push(None);
            }
        }
        self.lookup = result;
        Ok(())
    }

    pub fn lookup(&self, generated_line: u32) -> Option<&Location> {
        self.lookup
            .get(generated_line as usize)
            .and_then(|x| x.as_ref())
    }
}

fn str_array(v: Option<&Json>, label: &str) -> Result<Vec<String>, Error> {
    match v {
        Some(Json::Arr(a)) => {
            let mut out = Vec::new();
            for x in a {
                match x {
                    Json::Str(s) => out.push(s.clone()),
                    _ => {
                        return Err(Error::General(format!(
                            "Invalid source map: invalid {} entry",
                            label
                        )))
                    }
                }
            }
            Ok(out)
        }
        _ => Err(Error::General(format!(
            "Invalid source map: {} must be an array",
            label
        ))),
    }
}
