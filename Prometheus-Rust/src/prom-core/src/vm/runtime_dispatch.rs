// opcode handler bodies and the binary-search dispatch generator.

use crate::lex::LuaVersion;

use super::layout::Layout;
use super::opcodes::{Op, ALL};
use super::runtime_calls;

const BODIES: &[(Op, &str)] = &[
    (Op::Load, "R[a] = K[b]"),
    (Op::Nil, "R[a] = nil"),
    (Op::Move, "R[a] = R[b]"),
    (Op::Clear, "R[a] = nil"),
    (Op::Cell, "x = R[b]; R[a] = { x }"),
    (Op::GetCell, "R[a] = R[b][1]"),
    (Op::SetCell, "R[a][1] = R[b]"),
    (Op::GetUp, "R[a] = U[b][1]"),
    (Op::SetUp, "U[a][1] = R[b]"),
    (Op::Global, "R[a] = F.env[K[b]]"),
    (
        Op::GlobalV,
        "x = F.env[K[b]]
if x == nativeGetfenv then x = S.getfenv
elseif x == nativeSetfenv then x = S.setfenv
elseif x == nativeLoadstring then x = S.loadstring
elseif x == nativeDebug then x = S.debug
elseif x == nativePcall then x = S.pcall
elseif x == nativeXpcall then x = S.xpcall
elseif x == nativeError then x = S.error
elseif x == nativeAssert then x = S.assert
end
R[a] = x",
    ),
    (Op::SetGlobal, "F.env[K[a]] = R[b]"),
    (
        Op::IterCheck,
        "x = R[a]
y = type(x)
if y == \"number\" or y == \"string\" or y == \"boolean\" then
    nativeError(\"attempt to iterate over a \" .. y .. \" value\", 2)
end",
    ),
    (Op::GetTable, "R[a] = R[b][R[c]]"),
    (Op::GetSort, "R[a] = S.sort"),
    (
        Op::CheckMethod,
        "x = R[a]
if x == nil then
    y = R[b]
    z = R[c]
    if type(y) == \"table\" or type(y) == \"string\" or type(y) == \"userdata\" then
        nativeError(\"attempt to call missing method '\" .. z .. \"' of \" .. type(y), 2)
    end
end",
    ),
    (Op::SetTable, "R[a][R[b]] = R[c]"),
    (Op::Table, "R[a] = {}"),
    (
        Op::Expand,
        "x = R[c]
for y = 1, x[__COUNT_KEY__] do
    R[a][b + y - 1] = x[y]
end",
    ),
    (
        Op::Args,
        "x = { [__COUNT_KEY__] = 0 }
for _, y in nativeIpairs(b) do
    x[__COUNT_KEY__] = x[__COUNT_KEY__] + 1
    x[x[__COUNT_KEY__]] = R[y]
end
if c ~= 0 then
    y = R[c]
    for d = 1, y[__COUNT_KEY__] do
        x[__COUNT_KEY__] = x[__COUNT_KEY__] + 1
        x[x[__COUNT_KEY__]] = y[d]
    end
end
R[a] = x",
    ),
    (Op::Take, "R[a] = R[b][c]"),
    (Op::Vararg, "R[a] = V"),
    (
        Op::Return,
        "x = R[a]
return nativeUnpack(x, 1, x[__COUNT_KEY__])",
    ),
    (
        Op::Closure,
        "x = (P[__FIELD_children__] or {})[b]
y = {}
for d = 1, #(x[__FIELD_captures__] or {}) do
    local capture = (x[__FIELD_captures__] or {})[d]
    if capture[1] == 0 then
        y[d] = R[capture[2]]
    else
        y[d] = U[capture[2]]
    end
end
R[a] = make(x, y, F.env)",
    ),
    (Op::Jmp, "pc = a"),
    (Op::JFalse, "x = R[a]; R[a] = nil; if not x then pc = b end"),
    (Op::JTrue, "x = R[a]; R[a] = nil; if x then pc = b end"),
    (Op::Add, "R[a] = R[b] + R[c]"),
    (Op::Sub, "R[a] = R[b] - R[c]"),
    (Op::Mul, "R[a] = R[b] * R[c]"),
    (Op::Div, "R[a] = R[b] / R[c]"),
    (Op::IDiv, "R[a] = R[b] // R[c]"),
    (Op::Mod, "R[a] = R[b] % R[c]"),
    (Op::Pow, "R[a] = R[b] ^ R[c]"),
    (Op::Concat, "R[a] = R[b] .. R[c]"),
    (Op::Lt, "R[a] = R[b] < R[c]"),
    (Op::Le, "R[a] = R[b] <= R[c]"),
    (Op::Gt, "R[a] = R[b] > R[c]"),
    (Op::Ge, "R[a] = R[b] >= R[c]"),
    (Op::Eq, "R[a] = R[b] == R[c]"),
    (Op::Ne, "R[a] = R[b] ~= R[c]"),
    (Op::Not, "R[a] = not R[b]"),
    (Op::Neg, "R[a] = -R[b]"),
    (Op::Len, "R[a] = #R[b]"),
    (
        Op::ForPrep,
        "x = nativeTonumber(R[a])
if x == nil then nativeError(\"invalid 'for' initial value (number expected, got \" .. type(R[a]) .. \")\", 0) end
R[a] = x
x = nativeTonumber(R[b])
if x == nil then nativeError(\"invalid 'for' limit (number expected, got \" .. type(R[b]) .. \")\", 0) end
R[b] = x
x = nativeTonumber(R[c])
if x == nil then nativeError(\"invalid 'for' step (number expected, got \" .. type(R[c]) .. \")\", 0) end
R[c] = x",
    ),
    (
        Op::ForCheck,
        "if R[d] ~= R[d] then
    R[a] = false
elseif R[d] > 0 then
    R[a] = R[b] <= R[c]
else
    R[a] = R[b] >= R[c]
end",
    ),
];

fn static_body(op: Op, version: LuaVersion) -> Option<&'static str> {
    if op == Op::IDiv && version == LuaVersion::Lua51 {
        return Some("R[a] = nil");
    }
    BODIES.iter().find(|(o, _)| *o == op).map(|(_, b)| *b)
}

fn indent(source: &str, prefix: &str) -> String {
    format!(
        "{}{}",
        prefix,
        source.replace('\n', &format!("\n{}", prefix))
    )
}

fn emit(entries: &[(i64, String)], first: usize, last: usize, depth: usize) -> String {
    let prefix = "    ".repeat(depth);
    if first == last {
        let (id, body) = &entries[first - 1];
        return format!(
            "{}if opcode == {} then\n{}\n{}else\n{}    badop(opcode)\n{}end",
            prefix,
            id,
            indent(body, &format!("{}    ", prefix)),
            prefix,
            prefix,
            prefix
        );
    }
    let middle = (first + last) / 2;
    let split = entries[middle - 1].0;
    format!(
        "{}if opcode <= {} then\n{}\n{}else\n{}\n{}end",
        prefix,
        split,
        emit(entries, first, middle, depth + 1),
        prefix,
        emit(entries, middle + 1, last, depth + 1),
        prefix
    )
}

pub fn build(layout: &Layout, version: LuaVersion) -> String {
    let mut entries: Vec<(i64, String)> = Vec::new();
    for op in ALL {
        let body = runtime_calls::body(op)
            .or_else(|| static_body(op, version).map(|b| b.to_string()))
            .unwrap_or_else(|| {
                panic!("Missing VM handler for opcode {}", super::opcodes::name(op))
            });
        entries.push((layout.ids[&op], body));
    }
    entries.sort_by_key(|(id, _)| *id);
    for i in 1..entries.len() {
        assert!(entries[i - 1].0 < entries[i].0, "Duplicate VM opcode ID");
    }
    assert!(!entries.is_empty(), "No VM opcodes registered");
    emit(&entries, 1, entries.len(), 0)
}
