// Constant Array step

use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};

use crate::ast::*;
use crate::lex::LuaVersion;
use crate::names::NameGen;
use crate::num;
use crate::parse::Parser;
use crate::pipeline::StepSpec;
use crate::rng::Rng;
use crate::steps::{Setting, Settings, Step, StepCtx};
use crate::steps::poolcrypto::PoolCrypto;
use crate::visit::{walk, Act, VData, Visitor};
use crate::Error;

const PREFIX_CHARSET: &[u8] =
    b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz!@\xC2\xA3$%^&*()_+-=[]{}|:;<>,./?";

// keeps the original value (so -0 survives) but compares/hashes numbers like
// lua table keys, where -0 and 0 are the same key
#[derive(Clone)]
enum ConstVal {
    Num(f64),
    Str(Vec<u8>),
    Bool(bool),
}

impl PartialEq for ConstVal {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (ConstVal::Num(a), ConstVal::Num(b)) => (a + 0.0).to_bits() == (b + 0.0).to_bits(),
            (ConstVal::Str(a), ConstVal::Str(b)) => a == b,
            (ConstVal::Bool(a), ConstVal::Bool(b)) => a == b,
            _ => false,
        }
    }
}

impl Eq for ConstVal {}

impl Hash for ConstVal {
    fn hash<H: Hasher>(&self, h: &mut H) {
        match self {
            ConstVal::Num(v) => {
                0u8.hash(h);
                (v + 0.0).to_bits().hash(h);
            }
            ConstVal::Str(s) => {
                1u8.hash(h);
                s.hash(h);
            }
            ConstVal::Bool(b) => {
                2u8.hash(h);
                b.hash(h);
            }
        }
    }
}

impl ConstVal {
    fn from_node(ast: &Ast, id: NodeId) -> Option<ConstVal> {
        match &ast.node(id).kind {
            Kind::Str { value } => Some(ConstVal::Str(value.clone())),
            Kind::Bool { value } => Some(ConstVal::Bool(*value)),
            Kind::Number { value } => match value {
                Num::F(v) if !v.is_nan() => Some(ConstVal::Num(*v)),
                Num::Raw(raw) => num::tonumber(raw)
                    .filter(|v| !v.is_nan())
                    .map(ConstVal::Num),
                _ => None,
            },
            _ => None,
        }
    }
}

struct Store {
    constants: Vec<ConstVal>,
    lookup: HashMap<ConstVal, usize>,
}

impl Store {
    fn new() -> Store {
        Store {
            constants: Vec::new(),
            lookup: HashMap::new(),
        }
    }

    fn add(&mut self, v: ConstVal) {
        if self.lookup.contains_key(&v) {
            return;
        }
        self.constants.push(v.clone());
        let idx = self.constants.len();
        self.lookup.insert(v, idx);
    }

    fn get(&mut self, v: ConstVal) -> usize {
        if let Some(i) = self.lookup.get(&v) {
            return *i;
        }
        self.constants.push(v.clone());
        let idx = self.constants.len();
        self.lookup.insert(v, idx);
        idx
    }

    fn reshuffle(&mut self, rng: &mut Rng) {
        rng.shuffle(&mut self.constants);
        self.lookup.clear();
        for (i, v) in self.constants.iter().enumerate() {
            self.lookup.insert(v.clone(), i + 1);
        }
    }
}

fn b64_encode(data: &[u8], chars: &[u8]) -> Vec<u8> {
    let mut bits = Vec::with_capacity(data.len() * 8 + 4);
    for &b in data {
        for i in (0..8).rev() {
            bits.push(if (b >> i) & 1 == 1 { b'1' } else { b'0' });
        }
    }
    bits.extend_from_slice(b"0000");
    let mut out = Vec::new();
    for chunk in bits.chunks(6) {
        if chunk.len() < 6 {
            continue;
        }
        let mut c = 0usize;
        for (i, &d) in chunk.iter().enumerate() {
            if d == b'1' {
                c += 1 << (5 - i);
            }
        }
        out.push(chars[c]);
    }
    match data.len() % 3 {
        0 => {}
        1 => out.extend_from_slice(b"=="),
        _ => out.push(b'='),
    }
    out
}

fn b85_encode(data: &[u8], chars: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    while pos < data.len() {
        let count = (data.len() - pos).min(4);
        let mut buf = [0u8; 4];
        buf[..count].copy_from_slice(&data[pos..pos + count]);
        let mut value = 0u64;
        for &b in &buf {
            value = value * 256 + b as u64;
        }
        let mut digits = [0u8; 5];
        for i in (0..5).rev() {
            digits[i] = chars[(value % 85) as usize];
            value /= 85;
        }
        out.extend_from_slice(&digits[..count + 1]);
        pos += count;
    }
    out
}

fn encode_str(
    data: &[u8],
    encoding: &str,
    b64: &[u8],
    b85: &[u8],
    p0: u8,
    p1: u8,
    rng: &mut Rng,
    crypto: Option<&PoolCrypto>,
) -> Vec<u8> {
    // encrypted entries carry a 3-char salt prefix (in the entry alphabet)
    // after the optional mixed-mode marker; the salt selects this entry's
    // independent key stream, position-independent across shuffle/rotate.
    if let Some(pc) = crypto {
        let use85 = match encoding {
            "base85" => true,
            "base64" => false,
            _ => rng.f() >= 0.5,
        };
        let salt = if use85 {
            rng.range(0, 614124) as u64
        } else {
            rng.range(0, 262143) as u64
        };
        let cipher = pc.encrypt(salt, data);
        let mut out = Vec::new();
        if encoding == "mixed" {
            out.push(if use85 { p1 } else { p0 });
        }
        if use85 {
            out.push(b85[(salt / 7225) as usize]);
            out.push(b85[((salt / 85) % 85) as usize]);
            out.push(b85[(salt % 85) as usize]);
            out.extend(b85_encode(&cipher, b85));
        } else {
            out.push(b64[(salt / 4096) as usize]);
            out.push(b64[((salt / 64) % 64) as usize]);
            out.push(b64[(salt % 64) as usize]);
            out.extend(b64_encode(&cipher, b64));
        }
        return out;
    }
    match encoding {
        "base64" => b64_encode(data, b64),
        "base85" => b85_encode(data, b85),
        "mixed" => {
            if rng.f() < 0.5 {
                let mut out = vec![p0];
                out.extend(b64_encode(data, b64));
                out
            } else {
                let mut out = vec![p1];
                out.extend(b85_encode(data, b85));
                out
            }
        }
        _ => data.to_vec(),
    }
}

struct Extract<'a> {
    marked: HashSet<NodeId>,
    store: Store,
    threshold: f64,
    strings_only: bool,
    rng: &'a mut Rng,
}

impl Visitor for Extract<'_> {
    fn post(&mut self, ast: &mut Ast, id: NodeId, _d: &mut VData) -> Option<Vec<NodeId>> {
        if self.rng.f() > self.threshold {
            return None;
        }
        if ast.node(id).locked {
            return None;
        }
        self.marked.insert(id);
        if let Kind::Str { value } = &ast.node(id).kind {
            self.store.add(ConstVal::Str(value.clone()));
        } else if !self.strings_only && ast.node(id).is_const {
            if let Some(v) = ConstVal::from_node(ast, id) {
                self.store.add(v);
            }
        }
        None
    }
}

#[derive(Clone)]
struct Wrapper {
    name: String,
    offset: i64,
    arg: i64,
}

struct Wrappers {
    sym: SymId,
    entries: Vec<Wrapper>,
}

struct Frame {
    fn_block: bool,
    wrappers: Option<Wrappers>,
    used: bool,
}

struct Fix<'a> {
    store: &'a mut Store,
    marked: &'a HashSet<NodeId>,
    frames: Vec<Frame>,
    rng: &'a mut Rng,
    gen: &'a NameGen,
    span: Span,
    wrapper: SymId,
    wrapper_offset: i64,
    local_count: i64,
    local_threshold: f64,
    arg_count: i64,
    max_offset: i64,
    strings_only: bool,
}

impl Fix<'_> {
    fn mark_used(&mut self) {
        if let Some(i) = self.frames.iter().rposition(|f| f.fn_block) {
            self.frames[i].used = true;
        }
    }

    fn current_wrappers(&mut self) -> Option<(SymId, Wrapper)> {
        let fi = self.frames.iter().rposition(|f| f.fn_block)?;
        let len = self
            .frames
            .get(fi)
            .and_then(|f| f.wrappers.as_ref())
            .map(|w| w.entries.len())?;
        if len == 0 {
            return None;
        }
        let k = self.rng.below(len);
        let frame = self.frames.get(fi)?;
        let w = frame.wrappers.as_ref()?;
        Some((w.sym, w.entries[k].clone()))
    }

    fn indexing(&mut self, ast: &mut Ast, index: i64) -> NodeId {
        if self.local_count > 0 {
            if let Some((sym, wrapper)) = self.current_wrappers() {
                let ofs = index - self.wrapper_offset - wrapper.offset;
                let mut args = Vec::new();
                for i in 1..=self.arg_count {
                    let v = if i == wrapper.arg {
                        ofs
                    } else {
                        self.rng.range(ofs - 1024, ofs + 1024)
                    };
                    args.push(ast.num(v as f64));
                }
                let base = ast.var(sym);
                let key = ast.string(wrapper.name.into_bytes());
                let target = ast.index(base, key);
                return ast.call(target, args);
            }
        }
        let base = ast.var(self.wrapper);
        let arg = ast.num((index - self.wrapper_offset) as f64);
        ast.call(base, vec![arg])
    }

    fn get_constant(&mut self, ast: &mut Ast, value: ConstVal) -> NodeId {
        let idx = self.store.get(value);
        self.indexing(ast, idx as i64)
    }

    fn declare_wrappers(&mut self, ast: &mut Ast, id: NodeId) {
        let data = self.frames.last().and_then(|f| {
            if !f.used {
                return None;
            }
            f.wrappers.as_ref().map(|w| (w.sym, w.entries.clone()))
        });
        let Some((sym, entries)) = data else {
            return;
        };
        let mut elems = Vec::new();
        for wrapper in entries {
            let mut args = Vec::new();
            let mut arg_sym = 0;
            for i in 1..=self.arg_count {
                let s = ast.fresh_sym();
                if i == wrapper.arg {
                    arg_sym = s;
                }
                args.push(ast.var(s));
            }
            let var = ast.var(arg_sym);
            let amount = ast.num(if wrapper.offset < 0 {
                (-wrapper.offset) as f64
            } else {
                wrapper.offset as f64
            });
            let add_sub = if wrapper.offset < 0 {
                ast.add(Kind::Sub {
                    lhs: var,
                    rhs: amount,
                })
            } else {
                ast.add(Kind::Add {
                    lhs: var,
                    rhs: amount,
                })
            };
            let base = ast.var(self.wrapper);
            let call = ast.call(base, vec![add_sub]);
            let ret = ast.add(Kind::Return { args: vec![call] });
            let body = ast.block(vec![ret]);
            let lit = ast.add(Kind::FuncLit { args, body });
            let key = ast.string(wrapper.name.into_bytes());
            elems.push(ast.add(Kind::KeyedEntry { key, value: lit }));
        }
        let tb = ast.add(Kind::Table { entries: elems });
        let decl = ast.add(Kind::LocalDecl {
            syms: vec![sym],
            exprs: vec![tb],
            ids: Vec::new(),
        });
        ast.fill(decl, Some(self.span));
        if let Kind::Block { stmts } = &mut ast.node_mut(id).kind {
            stmts.insert(0, decl);
        }
    }
}

impl Visitor for Fix<'_> {
    fn pre(&mut self, ast: &mut Ast, id: NodeId, _d: &mut VData) -> Act {
        if let Kind::Block { .. } = ast.node(id).kind {
            let fn_block = ast.node(id).fn_block;
            let mut frame = Frame {
                fn_block,
                wrappers: None,
                used: false,
            };
            if fn_block && self.local_count > 0 && self.rng.f() <= self.local_threshold {
                let sym = ast.fresh_sym();
                let mut entries = Vec::new();
                let mut names: HashSet<String> = HashSet::new();
                for _ in 0..self.local_count {
                    let name = loop {
                        let n = self.rng.range(1, self.arg_count * 16);
                        let cand = self.gen.generate(n as usize);
                        if names.insert(cand.clone()) {
                            break cand;
                        }
                    };
                    let offset = self.rng.range(-self.max_offset, self.max_offset);
                    let arg = self.rng.range(1, self.arg_count);
                    entries.push(Wrapper { name, offset, arg });
                }
                frame.wrappers = Some(Wrappers { sym, entries });
            }
            self.frames.push(frame);
        }
        if self.marked.contains(&id) {
            self.mark_used();
        }
        Act::Continue
    }

    fn post(&mut self, ast: &mut Ast, id: NodeId, _d: &mut VData) -> Option<Vec<NodeId>> {
        if self.marked.contains(&id) {
            let value = match &ast.node(id).kind {
                Kind::Str { value } => Some(ConstVal::Str(value.clone())),
                _ if !self.strings_only && ast.node(id).is_const => ConstVal::from_node(ast, id),
                _ => None,
            };
            if let Some(v) = value {
                let n = self.get_constant(ast, v);
                ast.inherit(n, id);
                let kind = ast.node(n).kind.clone();
                ast.node_mut(id).kind = kind;
            }
        }
        if let Kind::Block { .. } = ast.node(id).kind {
            if ast.node(id).fn_block {
                self.declare_wrappers(ast, id);
            }
            self.frames.pop();
        }
        None
    }
}

struct Patch {
    arr: SymId,
    tables: Vec<(String, NodeId)>,
}

impl Visitor for Patch {
    fn pre(&mut self, ast: &mut Ast, id: NodeId, _d: &mut VData) -> Act {
        match ast.node(id).kind.clone() {
            Kind::Global { name } if name == "ARR" => {
                ast.node_mut(id).kind = Kind::Var { sym: self.arr };
            }
            Kind::AssignGlobal { name } if name == "ARR" => {
                ast.node_mut(id).kind = Kind::AssignVar { sym: self.arr };
            }
            Kind::Global { name } => {
                if let Some((_, t)) = self.tables.iter().find(|(n, _)| *n == name) {
                    let kind = ast.node(*t).kind.clone();
                    ast.node_mut(id).kind = kind;
                }
            }
            _ => {}
        }
        Act::Continue
    }
}

fn parse_and_insert(
    ast: &mut Ast,
    label: &str,
    code: &[u8],
    patch: &mut Patch,
) -> Result<(), Error> {
    let src = ast.source_internal(label, code.to_vec());
    let saved = ast.root;
    let top = Parser::parse_fragment(ast, code, src, LuaVersion::Lua51)?;
    walk(ast, patch);
    ast.root = saved;
    let body = match ast.node(top).kind {
        Kind::Top { body } => body,
        _ => return Ok(()),
    };
    let stmt = match ast.node(body).kind {
        Kind::Block { ref stmts } => stmts.first().copied(),
        _ => None,
    };
    let Some(stmt) = stmt else {
        return Ok(());
    };
    let root_body = match ast.node(ast.root).kind {
        Kind::Top { body } => body,
        _ => return Ok(()),
    };
    if let Kind::Block { stmts } = &mut ast.node_mut(root_body).kind {
        stmts.insert(0, stmt);
    }
    Ok(())
}

fn create_lookup(ast: &mut Ast, chars: &[u8], span: Span, rng: &mut Rng) -> NodeId {
    let mut pairs: Vec<(u8, usize)> = chars.iter().enumerate().map(|(i, &c)| (c, i)).collect();
    rng.shuffle(&mut pairs);
    let mut entries = Vec::new();
    for (c, i) in pairs {
        let key = ast.string(vec![c]);
        let value = ast.num(i as f64);
        entries.push(ast.add(Kind::KeyedEntry { key, value }));
    }
    let t = ast.add(Kind::Table { entries });
    ast.fill(t, Some(span));
    t
}

#[allow(clippy::too_many_arguments)]
fn create_array(
    ast: &mut Ast,
    store: &Store,
    encoding: &str,
    b64: &[u8],
    b85: &[u8],
    p0: u8,
    p1: u8,
    span: Span,
    rng: &mut Rng,
    crypto: Option<&PoolCrypto>,
) -> NodeId {
    let mut entries = Vec::new();
    for c in &store.constants {
        let value = match c {
            ConstVal::Str(s) => {
                let e = encode_str(s, encoding, b64, b85, p0, p1, rng, crypto);
                ast.string(e)
            }
            ConstVal::Num(v) => ast.num(*v),
            ConstVal::Bool(b) => ast.boolean(*b),
        };
        entries.push(ast.add(Kind::TableEntry { value }));
    }
    let t = ast.add(Kind::Table { entries });
    ast.fill(t, Some(span));
    t
}

fn replace_token(data: Vec<u8>, token: &[u8], rep: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len());
    let mut i = 0;
    while i < data.len() {
        if data[i..].starts_with(token) {
            out.extend_from_slice(rep);
            i += token.len();
        } else {
            out.push(data[i]);
            i += 1;
        }
    }
    out
}

const B64_BODY: &str = r#"
for i = 1, #arr do
	local data = arr[i];
	if type(data) == "string" then
		local length = len(data)
		local parts = {}
		local index = 1
		local value = 0
		local count = 0
		while index <= length do
			local char = sub(data, index, index)
			local code = lookup[char]
			if code then
				value = value + code * (64 ^ (3 - count))
				count = count + 1
				if count == 4 then
					count = 0
					local c1 = floor(value / 65536)
					local c2 = floor(value % 65536 / 256)
					local c3 = value % 256
					insert(parts, strchar(c1, c2, c3))
					value = 0
				end
			elseif char == "=" then
				insert(parts, strchar(floor(value / 65536)));
				if index >= length or sub(data, index + 1, index + 1) ~= "=" then
					insert(parts, strchar(floor(value % 65536 / 256)));
				end
				break
			end
			index = index + 1
		end
		arr[i] = concat(parts)
	end
end
"#;

const B85_BODY: &str = r#"
for i = 1, #arr do
	local data = arr[i];
	if type(data) == "string" then
		local length = len(data)
		local parts = {}
		local index = 1
		while index <= length do
			local remain = length - index + 1
			local count = remain >= 5 and 5 or remain
			local value = 0
			local valid = count > 1

			for j = 0, 4 do
				local code
				if j < count then
					local ch = sub(data, index + j, index + j)
					code = lookup[ch]
					if not code then
						valid = false
						break
					end
				else
					code = 84
				end
				value = value * 85 + code
			end

			if valid then
				local b1 = floor(value / 16777216) % 256
				local b2 = floor(value / 65536) % 256
				local b3 = floor(value / 256) % 256
				local b4 = value % 256
				if count == 5 then
					insert(parts, strchar(b1, b2, b3, b4))
				elseif count == 4 then
					insert(parts, strchar(b1, b2, b3))
				elseif count == 3 then
					insert(parts, strchar(b1, b2))
				elseif count == 2 then
					insert(parts, strchar(b1))
				end
			end

			index = index + count
		end
		arr[i] = concat(parts)
	end
end
"#;

const MIXED_BODY: &str = r#"
for i = 1, #arr do
	local data = arr[i];
	if type(data) == "string" then
		local first = sub(data, 1, 1)
		if first == "@P0@" then
			data = sub(data, 2)
			local length = len(data)
			local parts = {}
			local index = 1
			local value = 0
			local count = 0
			while index <= length do
				local char = sub(data, index, index)
				local code = lookup64[char]
				if code then
					value = value + code * (64 ^ (3 - count))
					count = count + 1
					if count == 4 then
						count = 0
						local c1 = floor(value / 65536)
						local c2 = floor(value % 65536 / 256)
						local c3 = value % 256
						insert(parts, strchar(c1, c2, c3))
						value = 0
					end
				elseif char == "=" then
					insert(parts, strchar(floor(value / 65536)));
					if index >= length or sub(data, index + 1, index + 1) ~= "=" then
						insert(parts, strchar(floor(value % 65536 / 256)));
					end
					break
				end
				index = index + 1
			end
			arr[i] = concat(parts)
		elseif first == "@P1@" then
			data = sub(data, 2)
			local length = len(data)
			local parts = {}
			local idx = 1
			while idx <= length do
				local remain = length - idx + 1
				local count = remain >= 5 and 5 or remain
				local value = 0
				local valid = count > 1

				for j = 0, 4 do
					local code
					if j < count then
						local ch = sub(data, idx + j, idx + j)
						code = lookup85[ch]
						if not code then
							valid = false
							break
						end
					else
						code = 84
					end
					value = value * 85 + code
				end

				if valid then
					local b1 = floor(value / 16777216) % 256
					local b2 = floor(value / 65536) % 256
					local b3 = floor(value / 256) % 256
					local b4 = value % 256
					if count == 5 then
						insert(parts, strchar(b1, b2, b3, b4))
					elseif count == 4 then
						insert(parts, strchar(b1, b2, b3))
					elseif count == 3 then
						insert(parts, strchar(b1, b2))
					elseif count == 2 then
						insert(parts, strchar(b1))
					end
				end

				idx = idx + count
			end
			arr[i] = concat(parts)
		end
	end
end
"#;


// Encrypted variants: entries carry a 3-char salt prefix (after the mixed
// marker when present); __D decrypts the decoded cipher bytes in place.
const B64_BODY_E: &str = r#"
for i = 1, #arr do
	local data = arr[i];
	if type(data) == "string" then
		local salt = lookup[sub(data, 1, 1)] * 4096 + lookup[sub(data, 2, 2)] * 64 + lookup[sub(data, 3, 3)];
		local length = len(data)
		local parts = {}
		local index = 4
		local value = 0
		local count = 0
		while index <= length do
			local char = sub(data, index, index)
			local code = lookup[char]
			if code then
				value = value + code * (64 ^ (3 - count))
				count = count + 1
				if count == 4 then
					count = 0
					local c1 = floor(value / 65536)
					local c2 = floor(value % 65536 / 256)
					local c3 = value % 256
					insert(parts, strchar(c1, c2, c3))
					value = 0
				end
			elseif char == "=" then
				insert(parts, strchar(floor(value / 65536)));
				if index >= length or sub(data, index + 1, index + 1) ~= "=" then
					insert(parts, strchar(floor(value % 65536 / 256)));
				end
				break
			end
			index = index + 1
		end
		arr[i] = __D(concat(parts), salt)
	end
end
"#;

const B85_BODY_E: &str = r#"
for i = 1, #arr do
	local data = arr[i];
	if type(data) == "string" then
		local salt = lookup[sub(data, 1, 1)] * 7225 + lookup[sub(data, 2, 2)] * 85 + lookup[sub(data, 3, 3)];
		local length = len(data)
		local parts = {}
		local index = 4
		while index <= length do
			local remain = length - index + 1
			local count = remain >= 5 and 5 or remain
			local value = 0
			local valid = count > 1

			for j = 0, 4 do
				local code
				if j < count then
					local ch = sub(data, index + j, index + j)
					code = lookup[ch]
					if not code then
						valid = false
						break
					end
				else
					code = 84
				end
				value = value * 85 + code
			end

			if valid then
				local b1 = floor(value / 16777216) % 256
				local b2 = floor(value / 65536) % 256
				local b3 = floor(value / 256) % 256
				local b4 = value % 256
				if count == 5 then
					insert(parts, strchar(b1, b2, b3, b4))
				elseif count == 4 then
					insert(parts, strchar(b1, b2, b3))
				elseif count == 3 then
					insert(parts, strchar(b1, b2))
				elseif count == 2 then
					insert(parts, strchar(b1))
				end
			end

			index = index + count
		end
		arr[i] = __D(concat(parts), salt)
	end
end
"#;

const MIXED_BODY_E: &str = r#"
for i = 1, #arr do
	local data = arr[i];
	if type(data) == "string" then
		local first = sub(data, 1, 1)
		if first == "@P0@" then
			data = sub(data, 2)
			local salt = lookup64[sub(data, 1, 1)] * 4096 + lookup64[sub(data, 2, 2)] * 64 + lookup64[sub(data, 3, 3)];
			local length = len(data)
			local parts = {}
			local index = 4
			local value = 0
			local count = 0
			while index <= length do
				local char = sub(data, index, index)
				local code = lookup64[char]
				if code then
					value = value + code * (64 ^ (3 - count))
					count = count + 1
					if count == 4 then
						count = 0
						local c1 = floor(value / 65536)
						local c2 = floor(value % 65536 / 256)
						local c3 = value % 256
						insert(parts, strchar(c1, c2, c3))
						value = 0
					end
				elseif char == "=" then
					insert(parts, strchar(floor(value / 65536)));
					if index >= length or sub(data, index + 1, index + 1) ~= "=" then
						insert(parts, strchar(floor(value % 65536 / 256)));
					end
					break
				end
				index = index + 1
			end
			arr[i] = __D(concat(parts), salt)
		elseif first == "@P1@" then
			data = sub(data, 2)
			local salt = lookup85[sub(data, 1, 1)] * 7225 + lookup85[sub(data, 2, 2)] * 85 + lookup85[sub(data, 3, 3)];
			local length = len(data)
			local parts = {}
			local index = 4
			while index <= length do
				local remain = length - index + 1
				local count = remain >= 5 and 5 or remain
				local value = 0
				local valid = count > 1

				for j = 0, 4 do
					local code
					if j < count then
						local ch = sub(data, index + j, index + j)
						code = lookup85[ch]
						if not code then
							valid = false
							break
						end
					else
						code = 84
					end
					value = value * 85 + code
				end

				if valid then
					local b1 = floor(value / 16777216) % 256
					local b2 = floor(value / 65536) % 256
					local b3 = floor(value / 256) % 256
					local b4 = value % 256
					if count == 5 then
						insert(parts, strchar(b1, b2, b3, b4))
					elseif count == 4 then
						insert(parts, strchar(b1, b2, b3))
					elseif count == 3 then
						insert(parts, strchar(b1, b2))
					elseif count == 2 then
						insert(parts, strchar(b1))
					end
				end

				index = index + count
			end
			arr[i] = __D(concat(parts), salt)
		end
	end
end
"#;

pub struct ConstantArray {
    threshold: f64,
    strings_only: bool,
    shuffle: bool,
    rotate: bool,
    local_wrapper_threshold: f64,
    local_wrapper_count: i64,
    local_wrapper_arg_count: i64,
    max_wrapper_offset: i64,
    encoding: String,
    encrypt: bool,
}

impl ConstantArray {
    pub fn new(spec: &StepSpec) -> Result<ConstantArray, Error> {
        let d = [
            Setting::num("Threshold", 1.0)
                .min(0.0)
                .max(1.0)
                .alias("Treshold"),
            Setting::boolean("StringsOnly", false),
            Setting::boolean("Shuffle", true),
            Setting::boolean("Rotate", true),
            Setting::num("LocalWrapperThreshold", 1.0)
                .min(0.0)
                .max(1.0)
                .alias("LocalWrapperTreshold"),
            Setting::num("LocalWrapperCount", 0.0).min(0.0).max(512.0),
            Setting::num("LocalWrapperArgCount", 10.0)
                .min(1.0)
                .max(200.0),
            Setting::num("MaxWrapperOffset", 65535.0).min(0.0),
            Setting::enumeration("Encoding", "mixed", &["none", "base64", "base85", "mixed"]),
            Setting::boolean("Encrypt", true),
        ];
        let s = Settings::parse(spec, "Constant Array", &d)?;
        Ok(ConstantArray {
            threshold: s.num("Threshold"),
            strings_only: s.boolean("StringsOnly"),
            shuffle: s.boolean("Shuffle"),
            rotate: s.boolean("Rotate"),
            local_wrapper_threshold: s.num("LocalWrapperThreshold"),
            local_wrapper_count: s.num("LocalWrapperCount") as i64,
            local_wrapper_arg_count: s.num("LocalWrapperArgCount") as i64,
            max_wrapper_offset: s.num("MaxWrapperOffset") as i64,
            encoding: s.string("Encoding").to_string(),
            encrypt: s.boolean("Encrypt"),
        })
    }
}

impl Step for ConstantArray {
    fn name(&self) -> &'static str {
        "ConstantArray"
    }

    fn apply(&mut self, ast: &mut Ast, ctx: &mut StepCtx) -> Result<Option<Ast>, Error> {
        let span = ast.generated_span("ConstantArray");
        let gen = NameGen::new(ctx.cfg.name_generator);
        let rng = &mut *ctx.rng;

        let (prefix_0, prefix_1) = loop {
            let a = PREFIX_CHARSET[rng.below(PREFIX_CHARSET.len())];
            let b = PREFIX_CHARSET[rng.below(PREFIX_CHARSET.len())];
            if a != b {
                break (a, b);
            }
        };

        let mut b64 = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/".to_vec();
        rng.shuffle(&mut b64);
        let mut b85 =
            b"!\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstu"
                .to_vec();
        rng.shuffle(&mut b85);

        let mut extract = Extract {
            marked: HashSet::new(),
            store: Store::new(),
            threshold: self.threshold,
            strings_only: self.strings_only,
            rng,
        };
        walk(ast, &mut extract);
        let Extract {
            marked, mut store, ..
        } = extract;
        if self.shuffle {
            store.reshuffle(rng);
        }

        let wrapper_offset = rng.range(-self.max_wrapper_offset, self.max_wrapper_offset);
        let wrapper_sym = ast.fresh_sym();
        let arr_sym = ast.fresh_sym();

        {
            let mut fix = Fix {
                store: &mut store,
                marked: &marked,
                frames: Vec::new(),
                rng,
                gen: &gen,
                span,
                wrapper: wrapper_sym,
                wrapper_offset,
                local_count: self.local_wrapper_count,
                local_threshold: self.local_wrapper_threshold,
                arg_count: self.local_wrapper_arg_count,
                max_offset: self.max_wrapper_offset,
                strings_only: self.strings_only,
            };
            walk(ast, &mut fix);
        }

        let crypto: Option<(PoolCrypto, String)> =
            if self.encrypt && self.encoding != "none" {
                let (pc, master_code) = PoolCrypto::new(rng);
                Some((pc, master_code))
            } else {
                None
            };

        if self.encoding != "none" {
            let mut lines: Vec<&str> = match self.encoding.as_str() {
                "base64" => vec![
                    "local lookup = LOOKUP_TABLE;",
                    "local len = string.len;",
                    "local sub = string.sub;",
                    "local floor = math.floor;",
                    "local strchar = string.char;",
                    "local insert = table.insert;",
                    "local concat = table.concat;",
                    "local type = type;",
                    "local arr = ARR;",
                ],
                "base85" => vec![
                    "local lookup = LOOKUP_TABLE;",
                    "local len = string.len;",
                    "local sub = string.sub;",
                    "local floor = math.floor;",
                    "local strchar = string.char;",
                    "local insert = table.insert;",
                    "local concat = table.concat;",
                    "local type = type;",
                    "local arr = ARR;",
                ],
                _ => vec![
                    "local lookup64 = LOOKUP_TABLE_64;",
                    "local lookup85 = LOOKUP_TABLE_85;",
                    "local len = string.len;",
                    "local sub = string.sub;",
                    "local floor = math.floor;",
                    "local strchar = string.char;",
                    "local insert = table.insert;",
                    "local concat = table.concat;",
                    "local type = type;",
                    "local arr = ARR;",
                ],
            };
            rng.shuffle(&mut lines);
            let mut code = b"do\n".to_vec();
            code.extend_from_slice(lines.join("\n").as_bytes());
            if let Some((pc, master_code)) = &crypto {
                // master assembly + decryptor as one trailing blob: defined
                // after the shuffled alias lines so `floor` is in scope.
                code.extend_from_slice(b"\n");
                code.extend_from_slice(master_code.as_bytes());
                code.extend_from_slice(b";");
                code.extend_from_slice(pc.decrypt_fn_lua().as_bytes());
                code.extend_from_slice(b"\n");
            }
            let tables = match self.encoding.as_str() {
                "base64" => {
                    let t = create_lookup(ast, &b64, span, rng);
                    code.extend_from_slice(if crypto.is_some() {
                        B64_BODY_E.as_bytes()
                    } else {
                        B64_BODY.as_bytes()
                    });
                    vec![("LOOKUP_TABLE".to_string(), t)]
                }
                "base85" => {
                    let t = create_lookup(ast, &b85, span, rng);
                    code.extend_from_slice(if crypto.is_some() {
                        B85_BODY_E.as_bytes()
                    } else {
                        B85_BODY.as_bytes()
                    });
                    vec![("LOOKUP_TABLE".to_string(), t)]
                }
                _ => {
                    let t64 = create_lookup(ast, &b64, span, rng);
                    let t85 = create_lookup(ast, &b85, span, rng);
                    let mut mixed = if crypto.is_some() {
                        MIXED_BODY_E.as_bytes().to_vec()
                    } else {
                        MIXED_BODY.as_bytes().to_vec()
                    };
                    mixed = replace_token(mixed, b"@P0@", &[prefix_0]);
                    mixed = replace_token(mixed, b"@P1@", &[prefix_1]);
                    code.extend_from_slice(&mixed);
                    vec![
                        ("LOOKUP_TABLE_64".to_string(), t64),
                        ("LOOKUP_TABLE_85".to_string(), t85),
                    ]
                }
            };
            code.extend_from_slice(b"\nend\n");
            let label = match self.encoding.as_str() {
                "base64" => "ConstantArray.Base64Decoder",
                "base85" => "ConstantArray.Base85Decoder",
                _ => "ConstantArray.MixedDecoder",
            };
            let mut patch = Patch {
                arr: arr_sym,
                tables,
            };
            parse_and_insert(ast, label, &code, &mut patch)?;
        }

        let mut steps = [0u8, 1];
        rng.shuffle(&mut steps);
        for step in steps {
            if step == 0 {
                let arg_sym = ast.fresh_sym();
                let var = ast.var(arg_sym);
                let amount = ast.num(if wrapper_offset < 0 {
                    (-wrapper_offset) as f64
                } else {
                    wrapper_offset as f64
                });
                let add_sub = if wrapper_offset < 0 {
                    ast.add(Kind::Sub {
                        lhs: var,
                        rhs: amount,
                    })
                } else {
                    ast.add(Kind::Add {
                        lhs: var,
                        rhs: amount,
                    })
                };
                let base = ast.var(arr_sym);
                let target = ast.index(base, add_sub);
                let ret = ast.add(Kind::Return { args: vec![target] });
                let body = ast.block(vec![ret]);
                let arg = ast.var(arg_sym);
                let stmt = ast.add(Kind::LocalFuncDecl {
                    sym: wrapper_sym,
                    args: vec![arg],
                    body,
                });
                ast.fill(stmt, Some(span));
                let root_body = match ast.node(ast.root).kind {
                    Kind::Top { body } => body,
                    _ => return Ok(None),
                };
                if let Kind::Block { stmts } = &mut ast.node_mut(root_body).kind {
                    stmts.insert(0, stmt);
                }
            } else if self.rotate && store.constants.len() > 1 {
                let shift = rng.range(1, store.constants.len() as i64 - 1) as usize;
                store.constants.rotate_left(shift);
                let s1 = shift + 1;
                let len = store.constants.len();
                let code = format!(
                    "for i, v in ipairs({{{{1, {len}}}, {{1, {shift}}}, {{{s1}, {len}}}}}) do\n    while v[1] < v[2] do\n        ARR[v[1]], ARR[v[2]], v[1], v[2] = ARR[v[2]], ARR[v[1]], v[1] + 1, v[2] - 1\n    end\nend\n"
                );
                let mut patch = Patch {
                    arr: arr_sym,
                    tables: Vec::new(),
                };
                parse_and_insert(ast, "ConstantArray.Rotate", code.as_bytes(), &mut patch)?;
            }
        }

        let table = create_array(
            ast,
            &store,
            &self.encoding,
            &b64,
            &b85,
            prefix_0,
            prefix_1,
            span,
            rng,
            crypto.as_ref().map(|(pc, _)| pc),
        );
        let decl = ast.add(Kind::LocalDecl {
            syms: vec![arr_sym],
            exprs: vec![table],
            ids: Vec::new(),
        });
        ast.fill(decl, Some(span));
        let root_body = match ast.node(ast.root).kind {
            Kind::Top { body } => body,
            _ => return Ok(None),
        };
        if let Kind::Block { stmts } = &mut ast.node_mut(root_body).kind {
            stmts.insert(0, decl);
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b64_decode(data: &[u8], chars: &[u8]) -> Vec<u8> {
        let mut map = [i32::MIN; 256];
        for (i, &c) in chars.iter().enumerate() {
            map[c as usize] = i as i32;
        }
        let mut parts = Vec::new();
        let mut value = 0u64;
        let mut count = 0u32;
        let mut index = 0usize;
        while index < data.len() {
            let ch = data[index];
            let code = map[ch as usize];
            if code >= 0 {
                value += code as u64 * 64u64.pow(3 - count);
                count += 1;
                if count == 4 {
                    count = 0;
                    parts.push((value / 65536) as u8);
                    parts.push((value % 65536 / 256) as u8);
                    parts.push((value % 256) as u8);
                    value = 0;
                }
            } else if ch == b'=' {
                parts.push((value / 65536) as u8);
                if index + 1 >= data.len() || data[index + 1] != b'=' {
                    parts.push((value % 65536 / 256) as u8);
                }
                break;
            }
            index += 1;
        }
        parts
    }

    fn b85_decode(data: &[u8], chars: &[u8]) -> Vec<u8> {
        let mut map = [i32::MIN; 256];
        for (i, &c) in chars.iter().enumerate() {
            map[c as usize] = i as i32;
        }
        let mut parts = Vec::new();
        let mut index = 0usize;
        while index < data.len() {
            let remain = data.len() - index;
            let count = remain.min(5);
            let mut value = 0u64;
            let mut valid = count > 1;
            for j in 0..5 {
                let code = if j < count {
                    let c = data[index + j];
                    let v = map[c as usize];
                    if v < 0 {
                        valid = false;
                        break;
                    }
                    v as u64
                } else {
                    84
                };
                value = value * 85 + code;
            }
            if valid {
                let b1 = (value / 16777216) % 256;
                let b2 = (value / 65536) % 256;
                let b3 = (value / 256) % 256;
                let b4 = value % 256;
                match count {
                    5 => parts.extend_from_slice(&[b1 as u8, b2 as u8, b3 as u8, b4 as u8]),
                    4 => parts.extend_from_slice(&[b1 as u8, b2 as u8, b3 as u8]),
                    3 => parts.extend_from_slice(&[b1 as u8, b2 as u8]),
                    2 => parts.push(b1 as u8),
                    _ => {}
                }
            }
            index += count;
        }
        parts
    }

    fn sample_data() -> Vec<Vec<u8>> {
        let mut all = vec![Vec::new(), b"a".to_vec(), b"ab".to_vec(), b"abc".to_vec()];
        all.push(b"abcd".to_vec());
        all.push(b"hello, world!".to_vec());
        all.push((0..=255u8).collect());
        all.push(vec![0u8; 13]);
        all
    }

    fn permuted(chars: &[u8], step: usize) -> Vec<u8> {
        let n = chars.len();
        (0..n).map(|i| chars[(i * step + 3) % n]).collect()
    }

    #[test]
    fn base64_round_trip() {
        let chars = permuted(
            b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/",
            7,
        );
        for data in sample_data() {
            let enc = b64_encode(&data, &chars);
            assert_eq!(b64_decode(&enc, &chars), data, "len {}", data.len());
        }
    }

    #[test]
    fn base85_round_trip() {
        let chars = permuted(
            b"!\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstu",
            13,
        );
        assert_eq!(chars.len(), 85);
        for data in sample_data() {
            let enc = b85_encode(&data, &chars);
            assert_eq!(b85_decode(&enc, &chars), data, "len {}", data.len());
        }
    }

    #[test]
    fn prefixes_differ() {
        let mut rng = Rng::new(3);
        let (a, b) = loop {
            let x = PREFIX_CHARSET[rng.below(PREFIX_CHARSET.len())];
            let y = PREFIX_CHARSET[rng.below(PREFIX_CHARSET.len())];
            if x != y {
                break (x, y);
            }
        };
        assert_ne!(a, b);
    }

    #[test]
    fn negative_zero_survives_dedup() {
        let mut s = Store::new();
        s.add(ConstVal::Num(-0.0));
        s.add(ConstVal::Num(0.0));
        assert_eq!(s.constants.len(), 1);
        assert_eq!(s.get(ConstVal::Num(0.0)), 1);
        assert_eq!(s.constants.len(), 1);
        match s.constants[0] {
            ConstVal::Num(v) => assert!(v.is_sign_negative()),
            _ => panic!("expected number"),
        }
    }
}
