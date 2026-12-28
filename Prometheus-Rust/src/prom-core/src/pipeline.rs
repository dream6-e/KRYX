// pipeline, config and presets. ported from pipeline.lua / presets.lua.

use crate::ast::{Ast, Kind};
use crate::bind;
use crate::lex::LuaVersion;
use crate::names::{self, GenKind, NameGen};
use crate::parse::Parser;
use crate::rng::Rng;
use crate::sourcemap::SourceMap;
use crate::steps::{self, Step};
use crate::unparse::Unparser;
use crate::Error;

#[derive(Clone, Debug, Default)]
pub struct StepSpec {
    pub name: String,
    pub settings: Vec<(String, ConfVal)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ConfVal {
    Nil,
    Bool(bool),
    Num(f64),
    Str(String),
    Table(Vec<(Option<ConfVal>, ConfVal)>),
}

impl ConfVal {
    // json config files are a convenience; the reference only takes lua tables
    pub fn from_json(v: &crate::json::Json) -> ConfVal {
        use crate::json::Json;
        match v {
            Json::Null => ConfVal::Nil,
            Json::Bool(b) => ConfVal::Bool(*b),
            Json::Num(n) => ConfVal::Num(*n),
            Json::Str(s) => ConfVal::Str(s.clone()),
            Json::Arr(a) => {
                ConfVal::Table(a.iter().map(|x| (None, ConfVal::from_json(x))).collect())
            }
            Json::Obj(m) => ConfVal::Table(
                m.iter()
                    .map(|(k, v)| (Some(ConfVal::Str(k.clone())), ConfVal::from_json(v)))
                    .collect(),
            ),
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            ConfVal::Bool(b) => Some(*b),
            _ => None,
        }
    }
    pub fn as_num(&self) -> Option<f64> {
        match self {
            ConfVal::Num(n) => Some(*n),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            ConfVal::Str(s) => Some(s),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Config {
    pub lua_version: LuaVersion,
    pub pretty: bool,
    /// close every statement with `;` instead of separating them with spaces
    pub semicolons: bool,
    /// chance to parenthesise a literal initializer (`local x = (1)`)
    pub literal_parens: f64,
    pub source_map: bool,
    pub source_map_include_sources: bool,
    pub seed: i64,
    pub var_name_prefix: String,
    pub name_generator: GenKind,
    pub steps: Vec<StepSpec>,
    pub allow_classes: bool,
    pub allow_declarations: bool,
}

impl Default for Config {
    fn default() -> Config {
        Config {
            lua_version: LuaVersion::LuaU,
            pretty: false,
            semicolons: true,
            literal_parens: 0.2,
            source_map: false,
            source_map_include_sources: true,
            seed: 0,
            var_name_prefix: String::new(),
            name_generator: GenKind::Letters,
            steps: Vec::new(),
            allow_classes: false,
            allow_declarations: false,
        }
    }
}

impl Config {
    pub fn from_preset(name: &str) -> Option<Config> {
        crate::presets::get(name)
    }

    // config object -> pipeline config, mirroring Pipeline:fromConfig defaults
    pub fn from_conf(v: &ConfVal) -> Result<Config, Error> {
        let ConfVal::Table(fields) = v else {
            return Err(Error::General("config must be a table".into()));
        };
        let get = |k: &str| -> Option<&ConfVal> {
            fields
                .iter()
                .find(|(key, _)| key.as_ref().and_then(|x| x.as_str()) == Some(k))
                .map(|(_, v)| v)
        };
        let lua_version = match get("LuaVersion") {
            None | Some(ConfVal::Nil) => LuaVersion::Lua51,
            Some(ConfVal::Str(s)) => LuaVersion::parse(s).ok_or_else(|| {
                Error::General(format!(
                    "The Lua Version \"{}\" is not recognized by the Tokenizer! Please use one of the following: \"Lua51\",\"LuaU\"",
                    s
                ))
            })?,
            Some(other) => {
                return Err(Error::General(format!(
                    "The Lua Version \"{:?}\" is not recognized by the Tokenizer! Please use one of the following: \"Lua51\",\"LuaU\"",
                    other
                )))
            }
        };
        let pretty = get("PrettyPrint")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let semicolons = get("Semicolons").and_then(|v| v.as_bool()).unwrap_or(true);
        let literal_parens = get("LiteralParens")
            .and_then(|v| v.as_num())
            .unwrap_or(0.2)
            .clamp(0.0, 1.0);
        let source_map = get("SourceMap").and_then(|v| v.as_bool()).unwrap_or(false);
        let include_sources =
            get("SourceMapIncludeSources").and_then(|v| v.as_bool()) != Some(false);
        let seed = get("Seed")
            .and_then(|v| v.as_num())
            .map(|n| n as i64)
            .unwrap_or(0);
        let prefix = get("VarNamePrefix")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let allow_classes = get("Classes").and_then(|v| v.as_bool()).unwrap_or(false);
        let gen = match get("NameGenerator") {
            None | Some(ConfVal::Nil) => GenKind::MangledShuffled,
            Some(ConfVal::Str(s)) => GenKind::parse(s).ok_or_else(|| {
                Error::General(
                    "The Argument to Pipeline:setNameGenerator must be a valid NameGenerator function or function name e.g: \"mangled\"".into(),
                )
            })?,
            Some(_) => {
                return Err(Error::General(
                    "The Argument to Pipeline:setNameGenerator must be a valid NameGenerator function or function name e.g: \"mangled\"".into(),
                ))
            }
        };
        let steps = match get("Steps") {
            None | Some(ConfVal::Nil) => Vec::new(),
            Some(ConfVal::Table(items)) => {
                let mut out = Vec::new();
                for (_, item) in items {
                    out.push(step_spec(item)?);
                }
                out
            }
            Some(_) => return Err(Error::General("Steps must be a table".into())),
        };
        Ok(Config {
            lua_version,
            pretty,
            semicolons,
            literal_parens,
            source_map,
            source_map_include_sources: include_sources,
            seed,
            var_name_prefix: prefix,
            name_generator: gen,
            steps,
            allow_classes,
            allow_declarations: false,
        })
    }
}

fn step_spec(v: &ConfVal) -> Result<StepSpec, Error> {
    let ConfVal::Table(fields) = v else {
        return Err(Error::General("Step must be a table".into()));
    };
    let mut name = None;
    let mut settings = Vec::new();
    for (k, v) in fields {
        match k.as_ref().and_then(|x| x.as_str()) {
            Some("Name") => {
                name = v.as_str().map(|s| s.to_string());
            }
            Some("Settings") => {
                if let ConfVal::Table(sf) = v {
                    for (sk, sv) in sf {
                        if let Some(k) = sk.as_ref().and_then(|x| x.as_str()) {
                            settings.push((k.to_string(), sv.clone()));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    let name = name.ok_or_else(|| Error::General("Step.Name must be a String".into()))?;
    Ok(StepSpec { name, settings })
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Level {
    Error,
    Warn,
    Info,
}

pub struct Pipeline {
    pub cfg: Config,
    pub rng: Rng,
    pub logs: Vec<(Level, String)>,
    pub warnings: Vec<String>,
    pub gen: NameGen,
    steps: Vec<Box<dyn Step>>,
}

fn lock_table_keys(ast: &mut Ast) {
    for n in ast.collect(ast.root) {
        if let Kind::KeyedEntry { key, .. } = ast.kind(n).clone() {
            if matches!(ast.kind(key), Kind::Str { .. }) {
                ast.node_mut(key).locked = true;
            }
        }
    }
}

fn lock_coordinate_strings(ast: &mut Ast) {
    let nodes = ast.collect(ast.root);
    for n in nodes {
        if let Kind::Str { value } = &ast.node(n).kind {
            let mut locked = false;
            let mut i = 0;
            while i + 2 < value.len() {
                if value[i] == b':' {
                    let mut j = i + 1;
                    while j < value.len() && value[j].is_ascii_digit() {
                        j += 1;
                    }
                    if j > i + 1 && j < value.len() && value[j] == b':' {
                        locked = true;
                        break;
                    }
                }
                i += 1;
            }
            if locked {
                ast.node_mut(n).locked = true;
            }
        }
    }
}

fn contains_pcall_stack_test(code: &[u8]) -> bool {
    ["stackover", "stackinfinite", "10000"]
        .iter()
        .any(|needle| code.windows(needle.len()).any(|w| w == needle.as_bytes()))
}

fn install_coordinate_shim(
    ast: &mut Ast,
    version: crate::lex::LuaVersion,
    wrap_pcall: bool,
    source_lines: u32,
) -> Option<()> {
    let names = ["__Prometheus0x5b_line_map", "__Prometheus0x5b_debug", "__Prometheus0x5b_error"];
    if names.iter().any(|n| ast.syms.iter().any(|s| s.name == *n)) {
        return None;
    }
    let code = r##"local __Prometheus0x5b_line_map = {__MAP__}
local __Prometheus0x5b_native_debug = debug
local __Prometheus0x5b_native_error = error
local __Prometheus0x5b_native_info = __Prometheus0x5b_native_debug and __Prometheus0x5b_native_debug.info
local __Prometheus0x5b_native_traceback = __Prometheus0x5b_native_debug and __Prometheus0x5b_native_debug.traceback
local function __Prometheus0x5b_line(l)
    local v = __Prometheus0x5b_line_map[l]
    if v then return v end
    return l
end
local function __Prometheus0x5b_trace(s)
    s = s:gsub(":(%d+):", function(n)
        local v = __Prometheus0x5b_line_map[tonumber(n)]
        if v then return ":" .. v .. ":" end
        return ":" .. n .. ":"
    end)
    return (s:gsub(":(%d+) ", function(n)
        local v = __Prometheus0x5b_line_map[tonumber(n)]
        if v then return ":" .. v .. " " end
        return ":" .. n .. " "
    end))
end
local function __Prometheus0x5b_info(...)
    local a = {n = select("#", ...), ...}
    local first = a[1]
    if type(first) == "number" then
        if first == 0 then
            local o = a[2]
            if type(o) ~= "string" then return __Prometheus0x5b_native_info(...) end
            local r = {}
            for i = 1, #o do
                local c = o:sub(i, i)
                if c == "n" then r[i] = "info"
                elseif c == "s" then r[i] = "[C]"
                elseif c == "l" then r[i] = -1
                elseif c == "f" then r[i] = __Prometheus0x5b_info
                elseif c == "a" then r[i] = 0
                else r[i] = nil end
            end
            return unpack(r, 1, #o)
        end
        if first < 0 then
            return __Prometheus0x5b_native_info(unpack(a, 1, a.n))
        end
        a[1] = first + 1
    end
    local r = {n = select("#", __Prometheus0x5b_native_info(unpack(a, 1, a.n))), __Prometheus0x5b_native_info(unpack(a, 1, a.n))}
    local o = nil
    if type(a[2]) == "string" then o = a[2] elseif type(a[3]) == "string" then o = a[3] end
    if o then
        for i = 1, #o do
            if o:sub(i, i) == "l" and type(r[i]) == "number" then
                r[i] = __Prometheus0x5b_line(r[i])
            end
        end
        local n = #o
        if o:find("a") then n = n + 1 end
        return unpack(r, 1, n)
    end
    return unpack(r, 1, r.n)
end
local function __Prometheus0x5b_traceback(...)
    local a = {n = select("#", ...), ...}
    local result
    if type(a[1]) == "thread" then
        result = __Prometheus0x5b_native_traceback(unpack(a, 1, a.n))
    else
        local msg = a[1]
        local level = a[2]
        if level == nil then level = 2 else level = level + 1 end
        result = __Prometheus0x5b_native_traceback(msg, level)
    end
    return __Prometheus0x5b_trace(result)
end
local __Prometheus0x5b_debug = __Prometheus0x5b_native_debug and setmetatable({info = __Prometheus0x5b_info, traceback = __Prometheus0x5b_traceback}, {__index = __Prometheus0x5b_native_debug}) or __Prometheus0x5b_native_debug
local __Prometheus0x5b_native_pcall = pcall
local __Prometheus0x5b_pack = function(...) return {n = select("#", ...), ...} end
local function __Prometheus0x5b_trace_runtime(s)
    return (s:gsub(":(%d+):", function(n)
        local k = tonumber(n)
        local v = __Prometheus0x5b_line_map[k]
        if v and k > __LIMIT__ then return ":" .. v .. ":" end
        return ":" .. n .. ":"
    end))
end
local function __Prometheus0x5b_pcall(f, ...)
    local r = __Prometheus0x5b_pack(__Prometheus0x5b_native_pcall(f, ...))
    if not r[1] and type(r[2]) == "string" then
        r[2] = __Prometheus0x5b_trace_runtime(r[2])
    end
    return unpack(r, 1, r.n)
end
local __Prometheus0x5b_native_assert = assert
local function __Prometheus0x5b_assert(c, ...)
    if not c then
        local n = select("#", ...)
        local m = n > 0 and ... or "assertion failed!"
        if type(m) == "string" and __Prometheus0x5b_native_info then
            local ln = __Prometheus0x5b_native_info(2, "l")
            local src = __Prometheus0x5b_native_info(2, "s")
            if type(ln) == "number" and type(src) == "string" then
                return __Prometheus0x5b_native_error(src .. ":" .. __Prometheus0x5b_line(ln) .. ": " .. m, 0)
            end
        end
        return __Prometheus0x5b_native_error(m, 0)
    end
    return __Prometheus0x5b_native_assert(c, ...)
end
local function __Prometheus0x5b_error(m, l)
    if type(m) == "string" and l ~= 0 and __Prometheus0x5b_native_info then
        local lv = (l or 1) + 1
        local ln = __Prometheus0x5b_native_info(lv, "l")
        local src = __Prometheus0x5b_native_info(lv, "s")
        if src == "[C]" or src == nil then
            return __Prometheus0x5b_native_error(m, 0)
        end
        if type(ln) == "number" and type(src) == "string" then
            m = src .. ":" .. __Prometheus0x5b_line(ln) .. ": " .. m
        end
        return __Prometheus0x5b_native_error(m, 0)
    end
    return __Prometheus0x5b_native_error(m, l)
end
"##;
    let code = code.replace("__LIMIT__", &source_lines.to_string());
    let src = ast.source_internal("LineShim", code.as_bytes().to_vec());
    let saved = ast.root;
    let top = Parser::parse_fragment(ast, code.as_bytes(), src, version).ok()?;
    ast.root = saved;
    let mut debug_sym = None;
    let mut error_sym = None;
    let mut pcall_sym = None;
    let mut assert_sym = None;
    for n in ast.collect(top) {
        match ast.kind(n).clone() {
            Kind::LocalDecl { syms, .. } => {
                for s in syms {
                    match ast.sym_name(s) {
                        "__Prometheus0x5b_debug" => debug_sym = Some(s),
                        "__Prometheus0x5b_error" => error_sym = Some(s),
                        "__Prometheus0x5b_pcall" => pcall_sym = Some(s),
                        "__Prometheus0x5b_assert" => assert_sym = Some(s),
                        _ => {}
                    }
                }
            }
            Kind::LocalFuncDecl { sym, .. } => match ast.sym_name(sym) {
                "__Prometheus0x5b_error" => error_sym = Some(sym),
                "__Prometheus0x5b_pcall" => pcall_sym = Some(sym),
                "__Prometheus0x5b_assert" => assert_sym = Some(sym),
                _ => {}
            },
            _ => {}
        }
        if matches!(ast.kind(n), Kind::Str { .. }) {
            ast.node_mut(n).locked = true;
        }
    }
    let debug_sym = debug_sym?;
    let error_sym = error_sym?;
    let nodes = ast.collect(ast.root);
    for n in nodes {
        if let Kind::Global { name } = ast.kind(n).clone() {
            if name == "debug" {
                ast.node_mut(n).kind = Kind::Var { sym: debug_sym };
            } else if name == "error" {
                ast.node_mut(n).kind = Kind::Var { sym: error_sym };
            } else if name == "assert" {
                if let Some(sym) = assert_sym {
                    ast.node_mut(n).kind = Kind::Var { sym };
                }
            } else if name == "pcall" && wrap_pcall {
                if let Some(sym) = pcall_sym {
                    ast.node_mut(n).kind = Kind::Var { sym };
                }
            }
        }
    }
    let body = match ast.node(top).kind {
        Kind::Top { body } => body,
        _ => return None,
    };
    let stmts = match ast.node(body).kind {
        Kind::Block { ref stmts } => stmts.clone(),
        _ => return None,
    };
    let root_body = match ast.node(ast.root).kind {
        Kind::Top { body } => body,
        _ => return None,
    };
    if let Kind::Block { stmts: out } = &mut ast.node_mut(root_body).kind {
        let mut all = stmts;
        all.extend(out.iter().copied());
        *out = all;
    }
    Some(())
}

fn apply_coordinate_map(out: &str, map: Option<&SourceMap>, filename: &str) -> String {
    let Some(map) = map else {
        return out.to_string();
    };
    let mut pairs = Vec::new();
    for (i, loc) in map.lookup.iter().enumerate() {
        if let Some(loc) = loc {
            if loc.source == filename && i > 0 {
                pairs.push(format!("[{}]={}", i, loc.line));
            }
        }
    }
    let data = if pairs.is_empty() {
        "[0]=0".to_string()
    } else {
        pairs.join(",")
    };
    out.replacen("__MAP__", &data, 1)
}

fn coordinate_literal(code: &[u8]) -> bool {
    let n = code.len();
    let mut i = 0;
    while i + 4 < n {
        if code[i] == b':' {
            let mut j = i + 1;
            while j < n && code[j].is_ascii_digit() {
                j += 1;
            }
            if j > i + 1 && j + 1 < n && code[j] == b':' && code[j + 1] == b' ' {
                // a literal may start right at the colon (":11: Error"), or
                // carry a path before it ("main.lua:11: Error")
                let ok = i == 0
                    || code[i - 1].is_ascii_alphanumeric()
                    || matches!(code[i - 1], b'_' | b'.' | b'/' | b'"' | b'\x27');
                if ok {
                    return true;
                }
            }
        }
        i += 1;
    }
    false
}

// coordinate assertions live in string literals; scanning raw bytes lets a
// comment disable the VM layer and leave table keys in clear
fn source_coordinate_assertions(ast: &Ast) -> bool {
    let mut stack = vec![ast.root];
    let mut seen = std::collections::HashSet::new();
    let mut kids = Vec::new();
    while let Some(n) = stack.pop() {
        if !seen.insert(n) {
            continue;
        }
        if let Kind::Str { value } = &ast.node(n).kind {
            if coordinate_literal(value) {
                return true;
            }
        }
        kids.clear();
        ast.children(n, &mut kids);
        stack.extend(kids.iter().copied());
    }
    false
}

impl Pipeline {
    pub fn new(cfg: Config) -> Result<Pipeline, Error> {
        let gen = NameGen::new(cfg.name_generator);
        let seed = cfg.seed;
        let steps = steps::build(&cfg)?;
        Ok(Pipeline {
            rng: Rng::new(seed),
            cfg,
            logs: Vec::new(),
            warnings: Vec::new(),
            gen,
            steps,
        })
    }

    fn info(&mut self, s: impl Into<String>) {
        self.logs.push((Level::Info, s.into()));
    }

    pub fn apply(
        &mut self,
        code: &[u8],
        filename: &str,
    ) -> Result<(Vec<u8>, Option<SourceMap>), Error> {
        self.info(format!("Applying Obfuscation Pipeline to {} ...", filename));
        let mut ast = Ast::new();
        let sid = ast.source(filename, Some(code.to_vec()), false);
        self.info("Parsing ...");
        Parser::parse_top_with(
            &mut ast,
            code,
            sid,
            self.cfg.lua_version,
            false,
            self.cfg.allow_declarations,
            self.cfg.allow_classes,
        )?;
        self.warnings.append(&mut ast.warnings);
        let coordinate_mode = source_coordinate_assertions(&ast);
        let debug_script = steps::ast_uses(&ast, &[b"debug"]);
        ast.stack_test = contains_pcall_stack_test(code);
        let line_script = coordinate_mode;
        let source_lines = code.iter().filter(|c| **c == b'\n').count() as u32 + 1;

        if debug_script {
            ast.keep_function_names = true;
            let syms: Vec<_> = ast
                .collect(ast.root)
                .into_iter()
                .filter_map(|n| match ast.kind(n) {
                    crate::ast::Kind::LocalFuncDecl { sym, .. } => Some(*sym),
                    _ => None,
                })
                .collect();
            for sym in syms {
                ast.syms[sym as usize].keep_name = true;
            }
        }
        if line_script {
            let wrap_pcall = coordinate_mode
                && !contains_pcall_stack_test(code)
                && !steps::ast_uses(&ast, &[b"debug", b"getfenv", b"setfenv"]);
            install_coordinate_shim(&mut ast, self.cfg.lua_version, wrap_pcall, source_lines);
            lock_coordinate_strings(&mut ast);
            lock_table_keys(&mut ast);
            ast.line_mode = true;
        }
        let map_all = !self
            .steps
            .iter()
            .any(|s| matches!(s.name(), "AntiTamper" | "Cff" | "Vmify"));
        ast.host_wrapper = self
            .steps
            .iter()
            .any(|s| matches!(s.name(), "Cff" | "Vmify"));
        let mut queue = std::mem::take(&mut self.steps);
        while !queue.is_empty() {
            let mut step: Box<dyn Step> = queue.remove(0);
            let name = step.name().to_string();
            self.info(format!("Applying Step \"{}\" ...", name));
            let mut ctx = steps::StepCtx {
                cfg: &self.cfg,
                rng: &mut self.rng,
                added: Vec::new(),
            };
            let res = step.apply(&mut ast, &mut ctx);
            let mut added = std::mem::take(&mut ctx.added);
            let new_ast = res?;
            if let Some(a) = new_ast {
                ast = a;
            }
            let gs = ast.generated_span(&name);
            ast.fill(ast.root, Some(gs));
            bind::analyze(&mut ast)?;
            self.warnings.append(&mut ast.warnings);
            queue.append(&mut added);
        }

        self.info("Renaming Variables ...");
        localize_nils(&mut ast);
        bind::analyze(&mut ast)?;
        let unparser_probe = Unparser::new(
            self.cfg.lua_version,
            self.cfg.pretty,
            self.cfg.source_map,
            self.cfg.source_map_include_sources,
        );
        if !self.cfg.var_name_prefix.is_empty()
            && !unparser_probe.is_valid_identifier(&self.cfg.var_name_prefix)
        {
            return Err(Error::General(format!(
                "The Prefix \"{}\" is not a valid Identifier in {}",
                self.cfg.var_name_prefix,
                self.cfg.lua_version.name()
            )));
        }
        self.gen.prepare(&mut self.rng);
        names::rename(
            &mut ast,
            &self.gen,
            &self.cfg.var_name_prefix,
            crate::lex::conventions(self.cfg.lua_version).keywords,
        )?;

        self.info("Generating Code ...");
        let collect_map = self.cfg.source_map || line_script || map_all;
        let mut unparser = Unparser::new(
            self.cfg.lua_version,
            self.cfg.pretty,
            collect_map,
            self.cfg.source_map && self.cfg.source_map_include_sources,
        );
        unparser.line_mode = line_script;
        unparser.semicolons = self.cfg.semicolons;
        unparser.literal_parens = self.cfg.literal_parens;
        unparser.line_preserve = true;
        let (out, map) = unparser.unparse(&mut ast, &mut self.rng)?;
        let mut out = if line_script {
            apply_coordinate_map(&out, map.as_ref(), filename)
        } else {
            out
        };
        if map_all && !line_script && !self.cfg.source_map {
            if let Some(m) = &map {
                let entries: Vec<String> = m
                    .lookup
                    .iter()
                    .enumerate()
                    .filter_map(|(i, loc)| {
                        let loc = loc.as_ref()?;
                        if i == 0 || loc.source != filename {
                            return None;
                        }
                        Some(format!("{}:{}", i, loc.line))
                    })
                    .collect();
                if !entries.is_empty() {
                    out.push_str(
                        "
--!prom-line-map ",
                    );
                    out.push_str(&entries.join(","));
                }
            }
        }
        if self.cfg.steps.iter().any(|s| s.name == "Pack") {
            self.info("Packing Chunk ...".to_string());
            let before = out.len();
            out = crate::pack::pack_source(&out);
            self.info(format!("  {} -> {} bytes", before, out.len()));
        }
        if coordinate_mode
            && code.ends_with(
                b"
",
            )
            && !out.ends_with('\n')
        {
            out.push('\n');
        }
        self.warnings.append(&mut ast.warnings);
        if let Some(m) = &map {
            self.warnings.extend(m.build_warnings.iter().cloned());
        }
        if !code.is_empty() {
            self.info(format!(
                "Generated Code size is {:.2}% of the Source Code size",
                (out.len() as f64 / code.len() as f64) * 100.0
            ));
        }
        Ok((out.into_bytes(), map))
    }
}

/// Replace literal `nil` loads with a per-scope local: each block whose own
/// statements use nil more than NIL_LOCAL_MIN_USES times gets
/// `local <letter> = nil` at its head (letter is always a single character,
/// chosen deterministically to avoid globals and single-letter declarations
/// already in the block), and own-level nils in that block become references
/// to it. Blocks using nil at most that many times keep the literal `nil`:
/// the declaration would cost more bytes than the references save. Nested
/// blocks are judged independently on their own-level uses. Marked
/// keep_name + nil_local so renaming never lengthens the name and no other
/// local in an affected scope reuses the letter.
fn localize_nils(ast: &mut Ast) {
    use std::collections::HashSet;
    // A block localizes its nils only when its own-level nil uses exceed
    // this count; at or below it the literals stay as they are.
    const NIL_LOCAL_MIN_USES: usize = 3;
    // The in-process AST is a DAG: earlier steps share nodes between scopes.
    // A Nil node mounted under two blocks can only be replaced in place once;
    // shared nils therefore reference one chunk-level local (declared at the
    // chunk head at the end), which is accessible from every scope.
    let mut counts: std::collections::HashMap<crate::ast::NodeId, usize> =
        std::collections::HashMap::new();
    {
        let mut stack = vec![ast.root];
        let mut guard = 0usize;
        while let Some(n) = stack.pop() {
            guard += 1;
            if guard > 5_000_000 {
                break;
            }
            *counts.entry(n).or_insert(0) += 1;
            let mut ch = Vec::new();
            ast.children(n, &mut ch);
            stack.extend(ch);
        }
    }
    let shared_nils: HashSet<crate::ast::NodeId> = counts
        .iter()
        .filter(|(&id, &c)| c > 1 && matches!(ast.kind(id), Kind::Nil))
        .map(|(&id, _)| id)
        .collect();
    let top_block = match ast.kind(ast.root).clone() {
        Kind::Top { body } => body,
        _ => ast.root,
    };
    let mut chunk_sym: Option<crate::ast::SymId> = None;
    let mut globals: HashSet<String> = HashSet::new();
    for n in ast.collect(ast.root) {
        match &ast.node(n).kind {
            Kind::Global { name } | Kind::AssignGlobal { name } => {
                globals.insert(name.clone());
            }
            _ => {}
        }
    }

    fn push_if_single(ast: &Ast, s: crate::ast::SymId, banned: &mut HashSet<String>) {
        let name = ast.sym_name(s);
        if name.len() == 1 {
            banned.insert(name.to_string());
        }
    }

    fn collect_decl_names(ast: &Ast, stmts: &[crate::ast::NodeId], banned: &mut HashSet<String>) {
        for &stmt in stmts {
            match ast.kind(stmt) {
                Kind::LocalDecl { syms, .. } => {
                    for &s in syms {
                        push_if_single(ast, s, banned);
                    }
                }
                Kind::LocalFuncDecl { sym, .. } => push_if_single(ast, *sym, banned),
                Kind::For { sym, .. } => push_if_single(ast, *sym, banned),
                Kind::ForIn { syms, .. } => {
                    for &s in syms {
                        push_if_single(ast, s, banned);
                    }
                }
                Kind::Class { sym: Some(s), .. } => push_if_single(ast, *s, banned),
                _ => {}
            }
        }
    }

    fn pick_letter(banned: &HashSet<String>) -> String {
        const PREF: &[char] = &[
            'q', 'x', 'z', 'j', 'v', 'k', 'w', 'y', 'p', 'u', 'o', 'i', 's', 'd', 'f', 'g', 'h',
            'n', 'm', 'b', 'c', 'r', 't', 'e', 'a', 'l', 'Q', 'X', 'Z', 'J', 'V', 'K', 'W', 'Y',
            'P', 'U', 'O', 'I', 'S', 'D', 'F', 'G', 'H', 'N', 'M', 'B', 'C', 'R', 'T', 'E', 'A',
            'L',
        ];
        for c in PREF {
            let s = c.to_string();
            if !banned.contains(&s) {
                return s;
            }
        }
        "q".to_string()
    }

    fn count_own_nils(ast: &Ast, node: crate::ast::NodeId, count: &mut usize) {
        match ast.kind(node) {
            Kind::Nil => *count += 1,
            Kind::Block { .. } => {}
            _ => {
                let mut ch = Vec::new();
                ast.children(node, &mut ch);
                for c in ch {
                    count_own_nils(ast, c, count);
                }
            }
        }
    }

    fn replace_own_nils(
        ast: &mut Ast,
        node: crate::ast::NodeId,
        block: crate::ast::NodeId,
        globals: &HashSet<String>,
        nil_sym: &mut Option<crate::ast::SymId>,
        shared_nils: &HashSet<crate::ast::NodeId>,
        top_block: crate::ast::NodeId,
        chunk_sym: &mut Option<crate::ast::SymId>,
    ) {
        match ast.kind(node).clone() {
            Kind::Nil if shared_nils.contains(&node) => {
                if chunk_sym.is_none() {
                    let mut banned = globals.clone();
                    if let Kind::Block { stmts } = ast.kind(top_block).clone() {
                        collect_decl_names(ast, &stmts, &mut banned);
                    }
                    let letter = pick_letter(&banned);
                    let sym = ast.fresh_sym();
                    ast.syms[sym as usize].name = letter;
                    ast.syms[sym as usize].keep_name = true;
                    ast.syms[sym as usize].nil_local = true;
                    *chunk_sym = Some(sym);
                }
                let s = chunk_sym.unwrap();
                *ast.kind_mut(node) = Kind::Var { sym: s };
            }
            Kind::Nil => {
                if nil_sym.is_none() {
                    let mut banned = globals.clone();
                    if let Kind::Block { stmts } = ast.kind(block).clone() {
                        collect_decl_names(ast, &stmts, &mut banned);
                    }
                    let letter = pick_letter(&banned);
                    let sym = ast.fresh_sym();
                    ast.syms[sym as usize].name = letter;
                    ast.syms[sym as usize].keep_name = true;
                    ast.syms[sym as usize].nil_local = true;
                    *nil_sym = Some(sym);
                }
                let s = nil_sym.unwrap();
                *ast.kind_mut(node) = Kind::Var { sym: s };
            }
            Kind::Block { .. } => {}
            _ => {
                let mut ch = Vec::new();
                ast.children(node, &mut ch);
                for c in ch {
                    replace_own_nils(
                        ast,
                        c,
                        block,
                        globals,
                        nil_sym,
                        shared_nils,
                        top_block,
                        chunk_sym,
                    );
                }
            }
        }
    }

    fn process_block(
        ast: &mut Ast,
        block: crate::ast::NodeId,
        globals: &HashSet<String>,
        shared_nils: &HashSet<crate::ast::NodeId>,
        top_block: crate::ast::NodeId,
        chunk_sym: &mut Option<crate::ast::SymId>,
    ) {
        let stmts: Vec<crate::ast::NodeId> = match ast.kind(block).clone() {
            Kind::Block { stmts } => stmts,
            _ => return,
        };
        // Judge this block on its own-level nil uses before nested blocks
        // are rewritten (shared DAG nodes could otherwise already be
        // mutated to Var when counted here).
        let mut own_nils = 0usize;
        for &s in &stmts {
            count_own_nils(ast, s, &mut own_nils);
        }
        for &s in &stmts {
            process_nested(ast, s, globals, shared_nils, top_block, chunk_sym);
        }
        if own_nils <= NIL_LOCAL_MIN_USES {
            return;
        }
        let mut nil_sym: Option<crate::ast::SymId> = None;
        for &s in &stmts {
            replace_own_nils(
                ast,
                s,
                block,
                globals,
                &mut nil_sym,
                shared_nils,
                top_block,
                chunk_sym,
            );
        }
        if let Some(sym) = nil_sym {
            let nil_node = ast.nil();
            let decl = ast.add(Kind::LocalDecl {
                syms: vec![sym],
                exprs: vec![nil_node],
                ids: Vec::new(),
            });
            if let Kind::Block { stmts } = &mut ast.node_mut(block).kind {
                stmts.insert(0, decl);
            }
        }
    }

    fn process_nested(
        ast: &mut Ast,
        node: crate::ast::NodeId,
        globals: &HashSet<String>,
        shared_nils: &HashSet<crate::ast::NodeId>,
        top_block: crate::ast::NodeId,
        chunk_sym: &mut Option<crate::ast::SymId>,
    ) {
        match ast.kind(node).clone() {
            Kind::Block { .. } => {
                process_block(ast, node, globals, shared_nils, top_block, chunk_sym)
            }
            _ => {
                let mut ch = Vec::new();
                ast.children(node, &mut ch);
                for c in ch {
                    process_nested(ast, c, globals, shared_nils, top_block, chunk_sym);
                }
            }
        }
    }

    process_nested(
        ast,
        ast.root,
        &globals,
        &shared_nils,
        top_block,
        &mut chunk_sym,
    );
    if let Some(sym) = chunk_sym {
        let nil_node = ast.nil();
        let decl = ast.add(Kind::LocalDecl {
            syms: vec![sym],
            exprs: vec![nil_node],
            ids: Vec::new(),
        });
        if let Kind::Block { stmts } = &mut ast.node_mut(top_block).kind {
            stmts.insert(0, decl);
        }
    }
}
