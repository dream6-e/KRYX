// Encrypt Strings step

use std::collections::HashSet;

use crate::ast::*;
use crate::lex::LuaVersion;
use crate::parse::Parser;
use crate::pipeline::StepSpec;
use crate::rng::Rng;
use crate::steps::{Setting, Settings, Step, StepCtx};
use crate::visit::{walk, Act, VData, Visitor};
use crate::Error;

const P45: f64 = 35184372088832.0;

fn primitive_root_257(idx: i64) -> i64 {
    let mut g = 1i64;
    let mut m = 128f64;
    let mut d = (2 * idx + 1) as f64;
    loop {
        let mul = if d >= m { 3 } else { 1 };
        let nd = d % m;
        g = (g * g * mul) % 257;
        let nm = m / 2.0;
        d = nd;
        m = nm;
        if m < 1.0 {
            break;
        }
    }
    g
}

struct Service<'a> {
    rng: &'a mut Rng,
    used_seeds: HashSet<i64>,
    secret_key_8: i64,
    param_mul_8: i64,
    param_mul_45: i64,
    param_add_45: i64,
    state_45: i64,
    state_8: i64,
    prev: Vec<u8>,
}

impl<'a> Service<'a> {
    fn new(rng: &'a mut Rng) -> Service<'a> {
        let secret_key_6 = rng.range(0, 63);
        let secret_key_7 = rng.range(0, 127);
        let secret_key_44 = rng.range(0, 17592186044415);
        let secret_key_8 = rng.range(0, 255);
        Service {
            rng,
            used_seeds: HashSet::new(),
            secret_key_8,
            param_mul_8: primitive_root_257(secret_key_7),
            param_mul_45: secret_key_6 * 4 + 1,
            param_add_45: secret_key_44 * 2 + 1,
            state_45: 0,
            state_8: 2,
            prev: Vec::new(),
        }
    }

    fn gen_seed(&mut self) -> i64 {
        loop {
            let seed = self.rng.range(0, 35184372088832);
            if self.used_seeds.insert(seed) {
                return seed;
            }
        }
    }

    fn set_seed(&mut self, seed: i64) {
        self.state_45 = seed % 35184372088832;
        self.state_8 = seed % 255 + 2;
        self.prev.clear();
    }

    fn get_random_32(&mut self) -> u32 {
        self.state_45 = ((self.state_45 as f64 * self.param_mul_45 as f64
            + self.param_add_45 as f64)
            % P45) as i64;
        loop {
            self.state_8 = self.state_8 * self.param_mul_8 % 257;
            if self.state_8 != 1 {
                break;
            }
        }
        let r = self.state_8 % 32;
        let shift = 13 - (self.state_8 - r) / 32;
        let n = (self.state_45 as f64 / 2f64.powi(shift as i32)).floor() % 4294967296.0
            / 2f64.powi(r as i32);
        let v = (n % 1.0 * 4294967296.0).floor() + n.floor();
        v as u32
    }

    fn next_byte(&mut self) -> u8 {
        if self.prev.is_empty() {
            let rnd = self.get_random_32() as i64;
            let low = rnd % 65536;
            let high = (rnd - low) / 65536;
            let b1 = low % 256;
            let b2 = (low - b1) / 256;
            let b3 = high % 256;
            let b4 = (high - b3) / 256;
            self.prev = vec![b1 as u8, b2 as u8, b3 as u8, b4 as u8];
        }
        self.prev.pop().unwrap()
    }

    fn encrypt(&mut self, data: &[u8]) -> (Vec<u8>, i64) {
        let seed = self.gen_seed();
        self.set_seed(seed);
        let mut out = Vec::with_capacity(data.len());
        let mut prev_val = self.secret_key_8;
        for &b in data {
            let r = self.next_byte() as i64;
            let v = ((b as i64) - (r + prev_val)).rem_euclid(256);
            out.push(v as u8);
            prev_val = b as i64;
        }
        (out, seed)
    }

    #[cfg(test)]
    fn decrypt(&mut self, data: &[u8], seed: i64) -> Vec<u8> {
        self.set_seed(seed);
        let mut out = Vec::with_capacity(data.len());
        let mut prev_val = self.secret_key_8;
        for &c in data {
            prev_val = ((c as i64) + self.next_byte() as i64 + prev_val).rem_euclid(256);
            out.push(prev_val as u8);
        }
        out
    }

    fn gen_code(&mut self, luau: bool) -> String {
        let mut lines = vec![
            "local floor = math.floor",
            "local char = string.char",
            "local state_45 = 0",
            "local state_8 = 2",
            "local charmap = setmetatable({}, { __index = function(t, k) local v = string.char(k - 1); t[k] = v; return v end })",
        ];
        self.rng.shuffle(&mut lines);
        let mut code = String::from("do\n");
        code.push_str(&lines.join("\n"));
        code.push('\n');
        code.push_str(if luau { DECRYPT_TEMPLATE_LUAU } else { DECRYPT_TEMPLATE });
        code.replace("MUL45", &crate::num::tostring_num(self.param_mul_45 as f64))
            .replace("ADD45", &crate::num::tostring_num(self.param_add_45 as f64))
            .replace("MUL8", &crate::num::tostring_num(self.param_mul_8 as f64))
            .replace(
                "SECRET8",
                &crate::num::tostring_num(self.secret_key_8 as f64),
            )
    }
}

const DECRYPT_TEMPLATE: &str = r#"local prev_values = {}
local function get_next_pseudo_random_byte()
	if #prev_values == 0 then
		state_45 = (state_45 * MUL45 + ADD45) % 35184372088832
		repeat
			state_8 = state_8 * MUL8 % 257
		until state_8 ~= 1
		local r = state_8 % 32
		local shift = 13 - (state_8 - r) / 32
		local n = floor(state_45 / 2 ^ shift) % 4294967296 / 2 ^ r
		local rnd = floor(n % 1 * 4294967296) + floor(n)
		local low_16 = rnd % 65536
		local high_16 = (rnd - low_16) / 65536
		prev_values = { low_16 % 256, (low_16 - low_16 % 256) / 256, high_16 % 256, (high_16 - high_16 % 256) / 256 }
	end

	local prevValuesLen = #prev_values;
	local removed = prev_values[prevValuesLen];
	prev_values[prevValuesLen] = nil;
	return removed;
end

local realStrings = {};
STRINGS = setmetatable({}, {
	__index = realStrings;
	__metatable = nil;
});
function DECRYPT(str, seed)
	local realStringsLocal = realStrings;
	if(realStringsLocal[seed]) then return seed; else
		prev_values = {};
		local chars = charmap;
		state_45 = seed % 35184372088832
		state_8 = seed % 255 + 2
		local len = #str;
		local out = {};
		local prevVal = SECRET8;
		local byte = string.byte;
		for i=1, len, 1 do
			prevVal = (byte(str, i) + get_next_pseudo_random_byte() + prevVal) % 256
			out[i] = chars[prevVal + 1];
		end
		realStringsLocal[seed] = table.concat(out);
	end
	return seed;
end
end
"#;

const DECRYPT_TEMPLATE_LUAU: &str = r#"local realStrings = {};
STRINGS = setmetatable({}, {
	__index = realStrings;
	__metatable = nil;
});
function DECRYPT(str, seed)
	local realStringsLocal = realStrings;
	if(realStringsLocal[seed]) then return seed; else
		local pv = {};
		state_45 = seed % 35184372088832
		state_8 = seed % 255 + 2
		local len = #str;
		local src = buffer.fromstring(str);
		local dst = buffer.create(len);
		local prevVal = SECRET8;
		for i=1, len, 1 do
			if #pv == 0 then
				state_45 = (state_45 * MUL45 + ADD45) % 35184372088832
				repeat
					state_8 = state_8 * MUL8 % 257
				until state_8 ~= 1
				local r = state_8 % 32
				local shift = 13 - (state_8 - r) / 32
				local n = floor(state_45 / 2 ^ shift) % 4294967296 / 2 ^ r
				local rnd = floor(n % 1 * 4294967296) + floor(n)
				local low_16 = rnd % 65536
				local high_16 = (rnd - low_16) / 65536
				pv = { low_16 % 256, (low_16 - low_16 % 256) / 256, high_16 % 256, (high_16 - high_16 % 256) / 256 }
			end
			local pvlen = #pv;
			local rv = pv[pvlen];
			pv[pvlen] = nil;
			prevVal = (buffer.readu8(src, i - 1) + rv + prevVal) % 256
			buffer.writeu8(dst, i - 1, prevVal);
		end
		realStringsLocal[seed] = buffer.tostring(dst);
	end
	return seed;
end
end
"#;

struct Patch {
    decrypt: SymId,
    strings: SymId,
}

impl Visitor for Patch {
    fn pre(&mut self, ast: &mut Ast, id: NodeId, _d: &mut VData) -> Act {
        match ast.node(id).kind.clone() {
            Kind::FuncDecl {
                sym: None,
                name: Some(name),
                indices,
                args,
                body,
            } if name == "DECRYPT" => {
                ast.node_mut(id).kind = Kind::FuncDecl {
                    sym: Some(self.decrypt),
                    name: None,
                    indices,
                    args,
                    body,
                };
            }
            Kind::Global { name } if name == "STRINGS" => {
                ast.node_mut(id).kind = Kind::Var { sym: self.strings };
            }
            Kind::AssignGlobal { name } if name == "STRINGS" => {
                ast.node_mut(id).kind = Kind::AssignVar { sym: self.strings };
            }
            _ => {}
        }
        Act::Continue
    }
}

struct Encrypt<'a, 'r> {
    service: &'a mut Service<'r>,
    decrypt: SymId,
    strings: SymId,
}

impl Visitor for Encrypt<'_, '_> {
    fn post(&mut self, ast: &mut Ast, id: NodeId, _d: &mut VData) -> Option<Vec<NodeId>> {
        if ast.node(id).locked {
            return None;
        }
        let value = match &ast.node(id).kind {
            Kind::Str { value } => value.clone(),
            _ => return None,
        };
        let (encrypted, seed) = self.service.encrypt(&value);
        let s = ast.string(encrypted);
        let n = ast.num(seed as f64);
        let callee = ast.var(self.decrypt);
        let call = ast.call(callee, vec![s, n]);
        let base = ast.var(self.strings);
        let index = ast.index(base, call);
        ast.inherit(index, id);
        let kind = ast.node(index).kind.clone();
        ast.node_mut(id).kind = kind;
        None
    }
}

pub struct EncryptStrings {
    hoist_vm_strings: bool,
}

impl EncryptStrings {
    pub fn new(spec: &StepSpec) -> Result<EncryptStrings, Error> {
        let d = [Setting::boolean("HoistVmStrings", false)];
        let s = Settings::parse(spec, "Encrypt Strings", &d)?;
        Ok(EncryptStrings {
            hoist_vm_strings: s.boolean("HoistVmStrings"),
        })
    }
}

impl Step for EncryptStrings {
    fn name(&self) -> &'static str {
        "EncryptStrings"
    }

    fn apply(&mut self, ast: &mut Ast, ctx: &mut StepCtx) -> Result<Option<Ast>, Error> {
        if self.hoist_vm_strings {
            crate::vm::hoist_strings(ast);
        }
        let span = ast.generated_span("EncryptStrings");
        let decrypt_sym = ast.sym("_decrypt");
        let strings_sym = ast.sym("_strings");
        let mut service = Service::new(&mut *ctx.rng);
        let code = service.gen_code(ctx.cfg.lua_version == LuaVersion::LuaU);

        let src = ast.source_internal("EncryptStrings.Decryptor", code.clone().into_bytes());
        let saved = ast.root;
        let top = Parser::parse_fragment(ast, code.as_bytes(), src, LuaVersion::Lua51)?;
        {
            let mut patch = Patch {
                decrypt: decrypt_sym,
                strings: strings_sym,
            };
            walk(ast, &mut patch);
        }
        ast.root = saved;
        let body = match ast.node(top).kind {
            Kind::Top { body } => body,
            _ => return Ok(None),
        };
        let stmt = match ast.node(body).kind {
            Kind::Block { ref stmts } => stmts.first().copied(),
            _ => None,
        };
        let Some(do_stmt) = stmt else {
            return Ok(None);
        };

        {
            let mut enc = Encrypt {
                service: &mut service,
                decrypt: decrypt_sym,
                strings: strings_sym,
            };
            walk(ast, &mut enc);
        }
        drop(service);

        let mut decl_syms = vec![decrypt_sym, strings_sym];
        ctx.rng.shuffle(&mut decl_syms);
        let decl = ast.add(Kind::LocalDecl {
            syms: decl_syms,
            exprs: Vec::new(),
            ids: Vec::new(),
        });
        ast.fill(decl, Some(span));

        let root_body = match ast.node(ast.root).kind {
            Kind::Top { body } => body,
            _ => return Ok(None),
        };
        if let Kind::Block { stmts } = &mut ast.node_mut(root_body).kind {
            stmts.insert(0, do_stmt);
            stmts.insert(0, decl);
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypt_round_trip() {
        let mut rng = Rng::new(99);
        let cases: Vec<Vec<u8>> = vec![
            Vec::new(),
            b"a".to_vec(),
            b"hello world".to_vec(),
            (0..=255u8).collect(),
            b"the quick brown fox jumps over the lazy dog".to_vec(),
        ];
        let mut svc = Service::new(&mut rng);
        let mut pairs = Vec::new();
        for c in &cases {
            let (enc, seed) = svc.encrypt(c);
            pairs.push((c.clone(), enc, seed));
        }
        for (plain, enc, seed) in pairs {
            let out = svc.decrypt(&enc, seed);
            assert_eq!(out, plain, "seed {}", seed);
        }
    }

    #[test]
    fn different_seeds_per_string() {
        let mut rng = Rng::new(5);
        let mut svc = Service::new(&mut rng);
        let (a, s1) = svc.encrypt(b"same");
        let (b, s2) = svc.encrypt(b"same");
        assert_ne!(s1, s2);
        assert_ne!(a, b);
        assert_eq!(svc.decrypt(&a, s1), b"same");
        assert_eq!(svc.decrypt(&b, s2), b"same");
    }
}
