// opcode handler bodies and the binary-search dispatch generator.

use crate::lex::LuaVersion;

use super::layout::Layout;
use super::opcodes::{Op, Weights, ALL};
use super::runtime_calls;

const BODIES: &[(Op, &str)] = &[
    (Op::Load, "R[a] = K[b]"),
    (Op::LoadAlt, "R[b] = K[a]"),
    (Op::Nil, "R[a] = nil"),
    (Op::Move, "R[a] = R[b]"),
    (Op::MoveAlt, "R[b] = R[a]"),
    (Op::Clear, "R[a] = nil"),
    (Op::Cell, "x = R[b]
R[a] = nil
R[a] = { x }"),
    (Op::GetCell, "R[a] = R[b][1]"),
    (Op::SetCell, "R[a][1] = R[b]"),
    (Op::GetUp, "R[a] = U[b][1]"),
    (Op::SetUp, "U[a][1] = R[b]"),
    (Op::Global, "if nativeGetfenv and not F[1] then F[1] = nativeGetfenv(F[2]) end
R[a] = nil
R[a] = F[1][K[b]]"),
    (
        Op::GlobalV,
        "if nativeGetfenv and not F[1] then F[1] = nativeGetfenv(F[2]) end
x = F[1][K[b]]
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
    (Op::SetGlobal, "if nativeGetfenv and not F[1] then F[1] = nativeGetfenv(F[2]) end
F[1][K[a]] = R[b]"),
    (
        Op::IterCheck,
        "x = R[a]
y = type(x)
if y == \"number\" or y == \"string\" or y == \"boolean\" then
    nativeError(\"attempt to iterate over a \" .. y .. \" value\", 2)
end",
    ),
    (
        Op::GetTable,
        "if a ~= b and a ~= c then R[a] = nil end
R[a] = R[b][R[c]]",
    ),
    (
        Op::GetTableAlt,
        "if c ~= a and c ~= b then R[c] = nil end
R[c] = R[a][R[b]]",
    ),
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
    (Op::SetTableAlt, "R[c][R[a]] = R[b]"),
    (Op::Table, "R[a] = nil\nR[a] = {}"),
    (
        Op::Expand,
        "if type(c) == \"table\" then
    for y = 1, #c do
        R[a][b + y - 1] = R[c[y]]
    end
else
    x = R[c]
    for y = 1, x[__COUNT_KEY__] do
        R[a][b + y - 1] = x[y]
    end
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
F[1] = nil; F[2] = nil; F[3] = nil; st.n = base
return nativeUnpack(x, 1, x[__COUNT_KEY__])",
    ),
    (
        Op::Closure,
        "x = (P[__FIELD_children__] or {})[b]
local __c = x[__FIELD_captures__]
y = {}
if __c then
    for d = 1, #__c do
        local cap = __c[d]
        if cap < 0 then y[d] = U[-cap] else y[d] = R[cap] end
    end
end
if nativeGetfenv and not F[1] then F[1] = nativeGetfenv(F[2]) end
R[a] = make(x, y, F[1])",
    ),
    (Op::Jmp, "pc = a"),
    (Op::JFalse, "x = R[a]; R[a] = nil; if not x then pc = b end"),
    (Op::JTrue, "x = R[a]; R[a] = nil; if x then pc = b end"),
    (Op::Add, "R[a] = R[b] + R[c]"),
    (Op::AddAlt, "R[c] = R[a] + R[b]"),
    (Op::AddSub, "R[a] = R[b] + R[c] - R[d]"),
    (Op::MulAdd, "R[a] = R[b] * R[c] + R[d]"),
    (Op::MulSub, "R[a] = R[b] * R[c] - R[d]"),
    (Op::MulSubR, "R[a] = R[d] - R[b] * R[c]"),
    (Op::AddMod, "R[a] = (R[b] + R[c]) % R[d]"),
    (Op::MulMod, "R[a] = R[b] * R[c] % R[d]"),
    (Op::ModAdd, "R[a] = R[b] % R[c] + R[d]"),
    (Op::ModMod, "R[a] = R[b] % R[c] % R[d]"),
    (Op::AddAdd, "R[a] = R[b] + R[c] + R[d]"),
    (Op::SubAdd, "R[a] = R[b] - R[c] + R[d]"),
    (Op::SubSub, "R[a] = R[b] - R[c] - R[d]"),
    (Op::LtJFalse, "x = R[a] < R[b]; R[d] = nil; if not x then pc = c end"),
    (Op::LtJTrue, "x = R[a] < R[b]; R[d] = nil; if x then pc = c end"),
    (Op::LeJFalse, "x = R[a] <= R[b]; R[d] = nil; if not x then pc = c end"),
    (Op::LeJTrue, "x = R[a] <= R[b]; R[d] = nil; if x then pc = c end"),
    (Op::GtJFalse, "x = R[a] > R[b]; R[d] = nil; if not x then pc = c end"),
    (Op::GtJTrue, "x = R[a] > R[b]; R[d] = nil; if x then pc = c end"),
    (Op::GeJFalse, "x = R[a] >= R[b]; R[d] = nil; if not x then pc = c end"),
    (Op::GeJTrue, "x = R[a] >= R[b]; R[d] = nil; if x then pc = c end"),
    (Op::EqJFalse, "x = R[a] == R[b]; R[d] = nil; if not x then pc = c end"),
    (Op::EqJTrue, "x = R[a] == R[b]; R[d] = nil; if x then pc = c end"),
    (Op::NeJFalse, "x = R[a] ~= R[b]; R[d] = nil; if not x then pc = c end"),
    (Op::NeJTrue, "x = R[a] ~= R[b]; R[d] = nil; if x then pc = c end"),
    (Op::MulAddK, "R[a] = R[b] * R[c] + K[d]"),
    (Op::MulSubK, "R[a] = R[b] * R[c] - K[d]"),
    (Op::MulSubRK, "R[a] = K[d] - R[b] * R[c]"),
    (Op::AddModK, "R[a] = (R[b] + R[c]) % K[d]"),
    (Op::MulModK, "R[a] = R[b] * R[c] % K[d]"),
    (Op::ModAddK, "R[a] = R[b] % R[c] + K[d]"),
    (Op::ModModK, "R[a] = R[b] % R[c] % K[d]"),
    (Op::AddAddK, "R[a] = R[b] + R[c] + K[d]"),
    (Op::SubAddK, "R[a] = R[b] - R[c] + K[d]"),
    (Op::SubSubK, "R[a] = R[b] - R[c] - K[d]"),
    (Op::AddSubK, "R[a] = R[b] + R[c] - K[d]"),
    (Op::MulAddKAlt, "R[d] = R[a] * R[b] + K[c]"),
    (Op::MulSubKAlt, "R[d] = R[a] * R[b] - K[c]"),
    (Op::MulSubRKAlt, "R[d] = K[c] - R[a] * R[b]"),
    (Op::AddModKAlt, "R[d] = (R[a] + R[b]) % K[c]"),
    (Op::MulModKAlt, "R[d] = R[a] * R[b] % K[c]"),
    (Op::ModAddKAlt, "R[d] = R[a] % R[b] + K[c]"),
    (Op::ModModKAlt, "R[d] = R[a] % R[b] % K[c]"),
    (Op::AddAddKAlt, "R[d] = R[a] + R[b] + K[c]"),
    (Op::SubAddKAlt, "R[d] = R[a] - R[b] + K[c]"),
    (Op::SubSubKAlt, "R[d] = R[a] - R[b] - K[c]"),
    (Op::AddSubKAlt, "R[d] = R[a] + R[b] - K[c]"),
    (Op::Sub, "R[a] = R[b] - R[c]"),
    (Op::SubAlt, "R[c] = R[a] - R[b]"),
    (Op::Mul, "R[a] = R[b] * R[c]"),
    (Op::MulAlt, "R[c] = R[a] * R[b]"),
    (Op::Div, "R[a] = R[b] / R[c]"),
    (Op::DivAlt, "R[c] = R[a] / R[b]"),
    (Op::IDiv, "R[a] = R[b] // R[c]"),
    (Op::Mod, "R[a] = R[b] % R[c]"),
    (Op::Pow, "R[a] = R[b] ^ R[c]"),
    (Op::Concat, "R[a] = R[b] .. R[c]"),
    (Op::ConcatAlt, "R[c] = R[a] .. R[b]"),
    (Op::Lt, "R[a] = R[b] < R[c]"),
    (Op::LtAlt, "R[c] = R[a] < R[b]"),
    (Op::Le, "R[a] = R[b] <= R[c]"),
    (Op::Gt, "R[a] = R[b] > R[c]"),
    (Op::Ge, "R[a] = R[b] >= R[c]"),
    (Op::Eq, "R[a] = R[b] == R[c]"),
    (Op::EqAlt, "R[c] = R[a] == R[b]"),
    (Op::Ne, "R[a] = R[b] ~= R[c]"),
    (Op::Not, "R[a] = not R[b]"),
    (Op::NotAlt, "R[b] = not R[a]"),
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
    (
        Op::ForNext,
        "if c == 0 then
    x = R[a] + 1
    R[a] = x
    if x <= R[b] then pc = d end
else
    x = R[a] + R[c]
    R[a] = x
    if x ~= x then
    elseif R[c] ~= R[c] then
    elseif R[c] > 0 then
        if x <= R[b] then pc = d end
    else
        if x >= R[b] then pc = d end
    end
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

fn emit_tree(
    entries: &[(i64, String, u64)],
    choice: &[Vec<usize>],
    first: usize,
    last: usize,
    depth: usize,
) -> String {
    let prefix = "    ".repeat(depth);
    if first == last {
        let (id, body, _) = &entries[first];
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
    let middle = choice[first][last];
    let split = entries[middle].0;
    format!(
        "{}if opcode <= {} then\n{}\n{}else\n{}\n{}end",
        prefix,
        split,
        emit_tree(entries, choice, first, middle, depth + 1),
        prefix,
        emit_tree(entries, choice, middle + 1, last, depth + 1),
        prefix
    )
}

fn emit(entries: &[(i64, String, u64)]) -> String {
    let count = entries.len();
    let mut prefix = vec![0u64; count + 1];
    for (i, entry) in entries.iter().enumerate() {
        prefix[i + 1] = prefix[i].saturating_add(entry.2.max(1));
    }
    let mut cost = vec![vec![0u64; count]; count];
    let mut height = vec![vec![0usize; count]; count];
    let mut choice = vec![vec![0usize; count]; count];
    for len in 1..=count {
        for first in 0..=count - len {
            let last = first + len - 1;
            let sum = prefix[last + 1] - prefix[first];
            if first == last {
                cost[first][last] = sum;
                height[first][last] = 1;
                choice[first][last] = first;
                continue;
            }
            let mut best_cost = u64::MAX;
            let mut best_height = usize::MAX;
            let mut best_split = first;
            for split in first..last {
                let c = sum
                    .saturating_add(cost[first][split])
                    .saturating_add(cost[split + 1][last]);
                let h = 1 + height[first][split].max(height[split + 1][last]);
                if c < best_cost || (c == best_cost && h < best_height) {
                    best_cost = c;
                    best_height = h;
                    best_split = split;
                }
            }
            cost[first][last] = best_cost;
            height[first][last] = best_height;
            choice[first][last] = best_split;
        }
    }
    emit_tree(entries, &choice, 0, count - 1, 0)
}

// opcodes that can raise an error or run user code need the exact line state
pub fn line_sensitive(op: Op) -> bool {
    !matches!(
        op,
        Op::Load
            | Op::LoadAlt
            | Op::Nil
            | Op::Move
            | Op::MoveAlt
            | Op::Clear
            | Op::ClearS
            | Op::Jmp
            | Op::JTrue
            | Op::JFalse
            | Op::ForCheck
            | Op::ForNext
            | Op::Vararg
            | Op::Table
            | Op::GetSort
            | Op::Return0
            | Op::Return1
            | Op::Return2
            | Op::Return3
    )
}

// operand slots read by each handler, as bits a=1, b=2, c=4, d=8
fn operand_mask(op: Op) -> u8 {
    match op {
        Op::Load
        | Op::LoadAlt
        | Op::Move
        | Op::MoveAlt
        | Op::Cell
        | Op::GetCell
        | Op::SetCell
        | Op::GetUp
        | Op::SetUp
        | Op::Global
        | Op::GlobalV
        | Op::SetGlobal
        | Op::JFalse
        | Op::JTrue
        | Op::Not
        | Op::NotAlt
        | Op::Neg
        | Op::Len
        | Op::Closure
        | Op::TailCall
        | Op::TailCall1
        | Op::TailCall2
        | Op::TailCall3 => 0b0011,
        Op::Nil
        | Op::Clear
        | Op::IterCheck
        | Op::GetSort
        | Op::Table
        | Op::Vararg
        | Op::Jmp
        | Op::Return
        | Op::ClearS
        | Op::Return1
        | Op::TailCall0 => 0b0001,
        Op::GetTable
        | Op::GetTableAlt
        | Op::CheckMethod
        | Op::SetTable
        | Op::SetTableAlt
        | Op::Expand
        | Op::Args
        | Op::Take
        | Op::Add
        | Op::AddAlt
        | Op::Sub
        | Op::SubAlt
        | Op::Mul
        | Op::MulAlt
        | Op::Div
        | Op::DivAlt
        | Op::IDiv
        | Op::Mod
        | Op::Pow
        | Op::Concat
        | Op::ConcatAlt
        | Op::Lt
        | Op::LtAlt
        | Op::Le
        | Op::Gt
        | Op::Ge
        | Op::Eq
        | Op::EqAlt
        | Op::Ne
        | Op::ForPrep
        | Op::Return3 => 0b0111,
        Op::Call
        | Op::ForCheck
        | Op::ForNext
        | Op::AddSub
        | Op::MulAdd
        | Op::MulSub
        | Op::MulSubR
        | Op::AddMod
        | Op::MulMod
        | Op::ModAdd
        | Op::ModMod
        | Op::AddAdd
        | Op::SubAdd
        | Op::SubSub
        | Op::LtJFalse
        | Op::LtJTrue
        | Op::LeJFalse
        | Op::LeJTrue
        | Op::GtJFalse
        | Op::GtJTrue
        | Op::GeJFalse
        | Op::GeJTrue
        | Op::EqJFalse
        | Op::EqJTrue
        | Op::NeJFalse
        | Op::NeJTrue
        | Op::MulAddK
        | Op::MulSubK
        | Op::MulSubRK
        | Op::AddModK
        | Op::MulModK
        | Op::ModAddK
        | Op::ModModK
        | Op::AddAddK
        | Op::SubAddK
        | Op::SubSubK
        | Op::AddSubK
        | Op::MulAddKAlt
        | Op::MulSubKAlt
        | Op::MulSubRKAlt
        | Op::AddModKAlt
        | Op::MulModKAlt
        | Op::ModAddKAlt
        | Op::ModModKAlt
        | Op::AddAddKAlt
        | Op::SubAddKAlt
        | Op::SubSubKAlt
        | Op::AddSubKAlt
        | Op::Call1
        | Op::Call2
        | Op::Call3
        | Op::IterNext => 0b1111,
        Op::Call0 => 0b1011,
        Op::Return0 => 0,
        Op::Return2 => 0b0011,
    }
}

fn fetch_code(_layout: &Layout, op: Op) -> String {
    // a is fetched for every instruction in the loop; handlers fetch b, c and
    // d only when they actually read them
    let mask = operand_mask(op);
    let names = ["a", "b", "c", "d"];
    let mut used = Vec::new();
    for (i, name) in names.iter().enumerate().take(4).skip(1) {
        if mask & (1 << i) != 0 {
            used.push(format!("{} = c{}[ipc]", name, name));
        }
    }
    if used.is_empty() {
        String::new()
    } else {
        format!(
            "{}
",
            used.join("; ")
        )
    }
}

fn line_code(_layout: &Layout, _op: Op) -> String {
    // Lines travel in their own per-instruction field (`layout.fields.iline`);
    // `loop` refreshes the line state once per step, so handlers stay small.
    String::new()
}

fn is_mutation_variant(op: Op) -> bool {
    matches!(
        op,
        Op::LoadAlt
            | Op::MoveAlt
            | Op::GetTableAlt
            | Op::SetTableAlt
            | Op::AddAlt
            | Op::SubAlt
            | Op::MulAlt
            | Op::DivAlt
            | Op::ConcatAlt
            | Op::LtAlt
            | Op::EqAlt
            | Op::NotAlt
            | Op::MulAddKAlt
            | Op::MulSubKAlt
            | Op::MulSubRKAlt
            | Op::AddModKAlt
            | Op::MulModKAlt
            | Op::ModAddKAlt
            | Op::ModModKAlt
            | Op::AddAddKAlt
            | Op::SubAddKAlt
            | Op::SubSubKAlt
            | Op::AddSubKAlt
    )
}

pub fn build(layout: &Layout, version: LuaVersion, weights: &Weights) -> String {
    let mut entries: Vec<(i64, String, u64)> = Vec::new();
    for op in ALL {
        let weight = weights.get(op as usize).copied().unwrap_or(0);
        // Mutated opcodes absent from this program need no runtime handler. This
        // keeps dispatch depth and generated source size proportional to actual
        // mutations rather than the full set of supported variants. Super
        // opcodes follow the same rule: a fused handler is only emitted when
        // the optimizer actually produced that fusion.
        if weight == 0
            && (is_mutation_variant(op)
                || super::opcodes::is_arith_super(op)
                || super::opcodes::is_cmp_jump(op))
        {
            continue;
        }
        let body = runtime_calls::body(op)
            .or_else(|| static_body(op, version).map(|b| b.to_string()))
            .unwrap_or_else(|| {
                panic!("Missing VM handler for opcode {}", super::opcodes::name(op))
            });
        let full = format!(
            "{}{}{}",
            fetch_code(layout, op),
            line_code(layout, op),
            body
        );
        entries.push((layout.ids[&op], full, weight.max(1)));
    }
    entries.sort_by_key(|(id, _, _)| *id);
    for i in 1..entries.len() {
        assert!(entries[i - 1].0 < entries[i].0, "Duplicate VM opcode ID");
    }
    assert!(!entries.is_empty(), "No VM opcodes registered");
    emit(&entries)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;
    use crate::vm::layout::Layout;

    #[test]
    fn dispatch_emits_random_large_opcode_ids() {
        let layout = Layout::new(&mut Rng::new(42));
        let weights = [1u64; super::super::opcodes::WEIGHT_COUNT];
        let dispatch = build(&layout, LuaVersion::Lua51, &weights);

        assert!(!dispatch.contains("if opcode == 1 then"));
        assert!(!dispatch.contains("if opcode <= 1 then"));
        for op in ALL {
            assert!(dispatch.contains(&format!("if opcode == {} then", layout.ids[&op])));
        }
    }

    #[test]
    fn dispatch_omits_mutation_handlers_not_used_by_the_prototype() {
        let layout = Layout::new(&mut Rng::new(43));
        let mut weights = [1u64; super::super::opcodes::WEIGHT_COUNT];
        weights[Op::LoadAlt as usize] = 0;
        let dispatch = build(&layout, LuaVersion::Lua51, &weights);

        assert!(!dispatch.contains(&format!("if opcode == {} then", layout.ids[&Op::LoadAlt])));
        assert!(dispatch.contains(&format!("if opcode == {} then", layout.ids[&Op::Load])));
    }
}
