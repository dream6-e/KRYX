// AntiTamper step

use crate::ast::*;
use crate::lex::LuaVersion;
use crate::parse::Parser;
use crate::pipeline::StepSpec;
use crate::random;
use crate::rng::Rng;
use crate::steps::{Setting, Settings, Step, StepCtx};
use crate::Error;

pub struct AntiTamper {
    use_debug: bool,
}

impl AntiTamper {
    pub fn new(spec: &StepSpec) -> Result<AntiTamper, Error> {
        let d = [Setting::boolean("UseDebug", true)];
        let s = Settings::parse(spec, "Anti Tamper", &d)?;
        Ok(AntiTamper {
            use_debug: s.boolean("UseDebug"),
        })
    }
}

fn tf(v: bool) -> &'static str {
    if v {
        "true"
    } else {
        "false"
    }
}

fn random_text(rng: &mut Rng) -> String {
    String::from_utf8(random::random_string(rng, None)).unwrap()
}

// The base check divides by a random string to raise an error and read the line
// number out of its message. Lua coerces numeric strings, so an all-digit draw
// succeeds instead of raising, the message has no line to parse, and the whole
// program then dies in tonumber(nil). The probe strings therefore always carry
// a letter, which no numeric coercion accepts.
fn probe_text(rng: &mut Rng) -> String {
    let mut s = random_text(rng);
    if s.bytes().all(|b| b.is_ascii_digit()) {
        s.push('q');
    }
    s
}

fn sanity_check(rng: &mut Rng) -> String {
    let passes = rng.range(1, 10);
    let mut answers = Vec::new();
    for _ in 0..passes {
        answers.push(rng.range(1, 1 << 24) % 2 == 1);
    }
    let primary = random_text(rng);

    let mut s = String::new();
    s.push_str(&format!("do local valid = '{}';", primary));
    s.push_str(&format!("for i = 0, {} do\n", passes));
    for i in 0..=passes {
        if i == 0 {
            s.push_str("        if i == 0 then\n");
            s.push_str(&format!("            if valid ~= '{}' then\n", primary));
            s.push_str(
                "                local function f() pcall(f); pcall(f) end; pcall(f)\n",
            );
            s.push_str("            end\n");
            s.push_str(&format!("            valid = {};\n", tf(answers[0])));
        } else if i == 1 {
            s.push_str("        elseif i == 1 then\n");
            s.push_str(&format!(
                "            if valid == {} then\n",
                tf(answers[0])
            ));
            s.push_str("            end\n");
        } else {
            s.push_str(&format!("        elseif i == {} then\n", i));
            if i % 2 == 0 {
                let index = i.min(passes);
                s.push_str(&format!(
                    "            valid = {};\n",
                    tf(answers[index as usize - 1])
                ));
            } else {
                let index = (i - 1).min(passes);
                s.push_str(&format!(
                    "            if valid == {} then\n",
                    tf(answers[index as usize - 1])
                ));
                s.push_str("            else\n");
                s.push_str(
                    "                local function f() pcall(f); pcall(f) end; pcall(f)\n",
                );
                s.push_str("            end\n");
            }
        }
    }
    s.push_str("        end\n");
    s.push_str("    end\n");
    s.push_str("do valid = true end\n");
    s
}

const DEBUG_TEMPLATE: &str = r#"
            -- Anti Beautify
			local sethook = debug and debug.sethook or function() end;
			local allowedLine = nil;
			local called = 0;
			sethook(function(s, line)
				if not line then
					return
				end
				called = called + 1;
				if allowedLine then
					if allowedLine ~= line then
						sethook(error, "l", 5);
					end
				else
					allowedLine = line;
				end
			end, "l", 5);
			(function() end)();
			(function() end)();
			sethook();
			if called < 2 then
				valid = false;
			end
            if called < 2 then
                valid = false;
            end

            -- Anti Function Hook
            local funcs = {pcall, string.char, debug.getinfo, string.dump}
            for i = 1, #funcs do
                if debug.getinfo(funcs[i]).what ~= "C" then
                    valid = false;
                end

                if debug.getupvalue(funcs[i], 1) then
                    valid = false;
                end

                if pcall(string.dump, funcs[i]) then
                    valid = false;
                end
            end

            -- Anti Beautify
            local function getTraceback()
                local str = (function(arg)
                    return debug.traceback(arg)
                end)("@S@");
                return str;
            end

            local traceback = getTraceback();
            valid = valid and traceback:sub(1, traceback:find("\n") - 1) == "@S@";
            local iter = traceback:gmatch(":(%d*):");
            local v, c = iter(), 1;
            for i in iter do
                valid = valid and i == v;
                c = c + 1;
            end
            valid = valid and c >= 2;
"#;

const BASE_TEMPLATE: &str = r#"
    local gmatch = string.gmatch;
    local err = function() error("Tamper Detected!") end;

    local pcallIntact2 = false;
    local pcallIntact = pcall(function()
        pcallIntact2 = true;
    end) and pcallIntact2;

    local random = math.random;
    local tblconcat = table.concat;
    local unpkg = table and table.unpack or unpack;
    local n = random(3, 65);
    local acc1 = 0;
    local acc2 = 0;
    local pcallRet = {pcall(function() local a = @N1@ - "@S1@" ^ @N2@ return "@S2@" / a; end)};
    local origMsg = pcallRet[2];
    local line = tonumber(gmatch(tostring(origMsg), ':(%d*):')());
    for i = 1, n do
        local len = math.random(1, 100);
        local n2 = random(0, 255);
        local pos = random(1, len);
        local shouldErr = random(1, 2) == 1;
        local msg = origMsg:gsub(':(%d*):', ':' .. tostring(random(0, 10000)) .. ':');
        local arr = {pcall(function()
            if random(1, 2) == 1 or i == n then
                local line2 = tonumber(gmatch(tostring(({pcall(function() local a = @N3@ - "@S3@" ^ @N4@ return "@S4@" / a; end)})[2]), ':(%d*):')());
                valid = valid and line == line2;
            end
            if shouldErr then
                error(msg, 0);
            end
            local arr = {};
            for i = 1, len do
                arr[i] = random(0, 255);
            end
            arr[pos] = n2;
            return unpkg(arr);
        end)};
        if shouldErr then
            valid = valid and arr[1] == false and arr[2] == msg;
        else
            valid = valid and arr[1];
            acc1 = (acc1 + arr[pos + 1]) % 256;
            acc2 = (acc2 + n2) % 256;
        end
    end
    valid = valid and acc1 == acc2;

    if valid then else
        local l1, l2;
        repeat
            return (function()
                while true do
                    l1, l2 = l2, l1;
                    err();
                end
            end)();
        until true;
        while true do
            l2 = random(1, 6);
            if l2 > 2 then
                l2 = tostring(l1);
            else
                l1 = l2;
            end
        end
        return;
    end
end

    -- Anti Function Arg Hook
    local obj = setmetatable({}, {
        __tostring = err,
    });
    obj[math.random(1, 100)] = obj;
    (function() end)(obj);

    repeat until valid;
"#;

fn base_code(rng: &mut Rng) -> String {
    let n1 = rng.range(1, 1 << 24).to_string();
    let s1 = probe_text(rng);
    let n2 = rng.range(1, 1 << 24).to_string();
    let s2 = probe_text(rng);
    let n3 = rng.range(1, 1 << 24).to_string();
    let s3 = probe_text(rng);
    let n4 = rng.range(1, 1 << 24).to_string();
    let s4 = probe_text(rng);
    BASE_TEMPLATE
        .replace("@N1@", &n1)
        .replace("@S1@", &s1)
        .replace("@N2@", &n2)
        .replace("@S2@", &s2)
        .replace("@N3@", &n3)
        .replace("@S3@", &s3)
        .replace("@N4@", &n4)
        .replace("@S4@", &s4)
}


/// Lua expression producing `lit` without leaving it (or any long
/// substring of it) as a plaintext literal in the output: either a
/// `string.char(...)` code list or mixed short fragments joined by `..`
/// (literal fragments at most 3 bytes, so no 4-byte anchor survives).
fn lit_expr(rng: &mut Rng, lit: &[u8]) -> String {
    fn codes(bytes: &[u8]) -> String {
        bytes
            .iter()
            .map(|b| b.to_string())
            .collect::<Vec<_>>()
            .join(",")
    }
    fn quoted(bytes: &[u8]) -> String {
        let mut out = String::from("\"");
        for &b in bytes {
            match b {
                b'"' => out.push_str("\\\""),
                b'\\' => out.push_str("\\\\"),
                32..=126 => out.push(b as char),
                _ => out.push_str(&format!("\\{:03}", b)),
            }
        }
        out.push('"');
        out
    }
    if rng.below(2) == 0 || lit.len() <= 3 {
        return format!("string.char({})", codes(lit));
    }
    let mut parts: Vec<String> = Vec::new();
    let mut i = 0;
    while i < lit.len() {
        let char_frag = rng.below(2) == 1;
        let max = if char_frag { 6 } else { 3 };
        let len = (2 + rng.below(max - 1)).min(lit.len() - i);
        let frag = &lit[i..i + len];
        if char_frag {
            parts.push(format!("string.char({})", codes(frag)));
        } else {
            parts.push(quoted(frag));
        }
        i += len;
    }
    parts.join("..")
}

/// Replace fixed template literals (error message, line pattern) with
/// generated expressions so no semantic anchor string survives into the
/// generated code, whatever step order the preset uses.
fn deanchor_literals(code: &str, rng: &mut Rng) -> String {
    let mut targets: Vec<(&str, &[u8])> = vec![
        ("\"Tamper Detected!\"", b"Tamper Detected!"),
        ("\":(%d*):\"", b":(%d*):"),
        ("':(%d*):'", b":(%d*):"),
    ];
    let mut out = code.to_string();
    for (needle, lit) in targets.drain(..) {
        while let Some(pos) = out.find(needle) {
            let expr = lit_expr(rng, lit);
            out.replace_range(pos..pos + needle.len(), &expr);
        }
    }
    out
}

impl Step for AntiTamper {
    fn name(&self) -> &'static str {
        "AntiTamper"
    }

    fn apply(&mut self, ast: &mut Ast, ctx: &mut StepCtx) -> Result<Option<Ast>, Error> {
        if ctx.cfg.pretty || ctx.cfg.source_map {
            let reason = if ctx.cfg.pretty {
                "PrettyPrint"
            } else {
                "SourceMap"
            };
            ast.warnings.push(format!(
                "\"Anti Tamper\" cannot be used with {}, ignoring \"Anti Tamper\"",
                reason
            ));
            return Ok(None);
        }

        let mut code = sanity_check(ctx.rng);
        if self.use_debug {
            let s = random_text(ctx.rng);
            code.push_str(&DEBUG_TEMPLATE.replace("@S@", &s));
        }
        if ast.line_mode {
            code.push_str(
                "local __pcall_ok2=false; local __pcall_ok=pcall(function() __pcall_ok2=true end) and __pcall_ok2; if not __pcall_ok then error(\"Tamper Detected!\") end;
end
",
            );
        } else {
            code.push_str(&base_code(ctx.rng));
        }

        let code = deanchor_literals(&code, ctx.rng);
        let src = ast.source_internal("AntiTamper", code.clone().into_bytes());
        let saved = ast.root;
        let top = Parser::parse_fragment(ast, code.as_bytes(), src, LuaVersion::Lua51)?;
        ast.root = saved;
        let body = match ast.node(top).kind {
            Kind::Top { body } => body,
            _ => return Ok(None),
        };
        let first = match ast.node(body).kind {
            Kind::Block { ref stmts } => stmts.first().copied(),
            _ => None,
        };
        let Some(stmt) = first else {
            return Ok(None);
        };
        let root_body = match ast.node(ast.root).kind {
            Kind::Top { body } => body,
            _ => return Ok(None),
        };
        if let Kind::Block { stmts } = &mut ast.node_mut(root_body).kind {
            stmts.insert(0, stmt);
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The probe divides by a random string to force an error and read a line
    // number. An all-digit string is coerced by Lua, so it must never be
    // emitted as a probe operand.
    #[test]
    fn probe_text_never_coerces_to_a_number() {
        let mut rng = Rng::new(1);
        for _ in 0..20_000 {
            let s = probe_text(&mut rng);
            assert!(
                !s.bytes().all(|b| b.is_ascii_digit()),
                "probe string is all digits: {}",
                s
            );
            assert!(!s.is_empty());
        }
    }

    #[test]
    fn all_digit_draws_get_a_letter_appended() {
        // A draw of only digits would be coerced by Lua; probe_text must fix it.
        let mut rng = Rng::new(7);
        let t = probe_text(&mut rng);
        assert!(!t.bytes().all(|b| b.is_ascii_digit()));
    }
}
