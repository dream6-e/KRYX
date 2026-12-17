// scatter the emitted table graph; the runtime rebuilds it once at startup.

use std::collections::{BTreeMap, HashMap};

use crate::lex::escape;
use crate::num;
use crate::rng::Rng;

use super::layout::Layout;
use super::{Arg, Ins, KConst, Proto};

// startup reconstruction plus the instruction decoder. placeholders are filled by
// rebuild() below so the same source works for every layout.
const REBUILD_TEMPLATE: &str = r#"local ALPHA = "__ALPHA__"
local DIGIT = {}
for i = 1, 64 do DIGIT[ALPHA:sub(i, i)] = i - 1 end
local A1, A2, A3 = __A1__, __A2__, __A3__
local SLOTS = { __SLOT1__, __SLOT2__, __SLOT3__, __SLOT4__ }
local function unseal(P)
    local meta = P[__META__]
    if not meta then return end
    local text = P[__CODE__]
    local n, width = meta[1], meta[2]
    local radices, biases, ranges, lists, lines, groups =
        meta[3], meta[4], meta[5], meta[6], meta[7], meta[8]
    local code, pos, pcsq = {}, 1, 0
    for pc = 1, n do
        pcsq = pc * pc
        local f = {}
        for gi = 1, #groups do
            local g = groups[gi]
            local dg = g[3]
            local M = 1
            for k = 1, dg do M = M * 64 end
            local e = 0
            for k = 1, dg do
                e = e * 64 + DIGIT[text:sub(pos, pos)]
                pos = pos + 1
            end
            local seed = gi * 4099 + n * 13 + width * 31 + M % 4096
            local v = (e - (pc * A1 + (pcsq % M) * A2 + gi * A3 + seed) % M) % M
            for fi = g[1], g[2] do
                local r = radices[fi]
                local dv = v % r
                v = (v - dv) / r
                f[fi] = dv
            end
        end
        local I = {}
        I[1] = f[1] + 1
        local na, mask = f[2], f[3]
        for k = 1, na do
            local dv = f[3 + k]
            local slot = SLOTS[k]
            if mask % 2 == 1 then
                I[slot] = lists[dv - ranges[k] + 1]
            else
                I[slot] = dv + biases[k]
            end
            mask = (mask - mask % 2) / 2
        end
        local ln = lines[pc]
        if ln then I[__ILINE__] = ln end
        code[pc] = I
    end
    P[__CODE__] = code
    P[__META__] = nil
    local ch = P[__CHILDREN__]
    if ch then
        for i = 1, #ch do unseal(ch[i]) end
    end
end
local function rebuild(shards, count, root)
    local tables = {}
    for i = 1, count do tables[i] = {} end
    for i = 1, #shards do
        local shard = shards[i]
        for j = 1, #shard do
            local record = shard[j]
            local value = record[3]
            if record[4] then value = tables[value] end
            tables[record[1]][record[2]] = value
        end
        shards[i] = nil
    end
    local top = tables[root]
    unseal(top[1])
    return top
end
"#;

pub fn rebuild(layout: &Layout) -> String {
    let (a1, a2, a3) = layout.seed_coefficients();
    let operands = layout.operands;
    REBUILD_TEMPLATE
        .replace("__ALPHA__", &crate::lex::escape(layout.alpha.as_bytes()))
        .replace("__META__", &layout.fields.meta.to_string())
        .replace("__CODE__", &layout.fields.code.to_string())
        .replace("__ILINE__", &layout.fields.iline.to_string())
        .replace("__CHILDREN__", &layout.fields.children.to_string())
        .replace("__SLOT1__", &operands[0].to_string())
        .replace("__SLOT2__", &operands[1].to_string())
        .replace("__SLOT3__", &operands[2].to_string())
        .replace("__SLOT4__", &operands[3].to_string())
        .replace("__A1__", &a1.to_string())
        .replace("__A2__", &a2.to_string())
        .replace("__A3__", &a3.to_string())
}

#[derive(Clone)]
enum Val {
    Scalar(KConst),
    Ref(usize),
}

#[derive(Clone, Default)]
struct Table {
    entries: BTreeMap<i64, Val>,
}

fn num_val(v: i64) -> Val {
    Val::Scalar(KConst::Num(v as f64))
}

fn push_table(tables: &mut Vec<Table>, table: Table) -> usize {
    tables.push(table);
    tables.len() - 1
}

fn list_table(tables: &mut Vec<Table>, regs: &[i64]) -> usize {
    let mut table = Table::default();
    for (i, reg) in regs.iter().enumerate() {
        table.entries.insert(i as i64 + 1, num_val(*reg));
    }
    push_table(tables, table)
}

fn pair_table(tables: &mut Vec<Table>, first: i64, second: Val) -> usize {
    let mut table = Table::default();
    table.entries.insert(1, num_val(first));
    table.entries.insert(2, second);
    push_table(tables, table)
}


// ---- packed + masked instruction text -------------------------------------
//
// every instruction becomes seven fields (opcode id, arity, list mask, four
// operands) packed into base 64 digits, split into groups small enough that the
// arithmetic stays exact in doubles, then masked with an index dependent stream
// and written with a permuted digit alphabet.

struct Group {
    first: usize,
    last: usize,
    digits: usize,
}

struct CodeImage {
    text: String,
    n: usize,
    width: usize,
    groups: Vec<Group>,
    radices: Vec<i64>,
    biases: Vec<i64>,
    ranges: Vec<i64>,
    lists: Vec<Vec<i64>>,
    lines: Vec<(usize, i64)>,
}

enum SlotVal {
    Num(i64),
    List(usize),
}

fn pow64(digits: usize) -> i64 {
    let mut m = 1i64;
    for _ in 0..digits {
        m *= 64;
    }
    m
}

fn field_bits(radix: i64) -> f64 {
    if radix <= 1 {
        0.0
    } else {
        (radix as f64).log2().ceil()
    }
}

fn code_image(code: &[Ins], layout: &Layout) -> CodeImage {
    let n = code.len();
    let mut lists: Vec<Vec<i64>> = Vec::new();
    let mut list_ids: HashMap<Vec<i64>, usize> = HashMap::new();
    let mut rows: Vec<Vec<SlotVal>> = Vec::new();
    let mut mins = [i64::MAX; 4];
    let mut maxs = [i64::MIN; 4];
    for ins in code {
        let mut row = Vec::new();
        for (k, arg) in ins.args.iter().enumerate().take(4) {
            match arg {
                Arg::N(v) => {
                    mins[k] = mins[k].min(*v);
                    maxs[k] = maxs[k].max(*v);
                    row.push(SlotVal::Num(*v));
                }
                Arg::L(regs) => {
                    let idx = match list_ids.get(regs) {
                        Some(i) => *i,
                        None => {
                            lists.push(regs.clone());
                            let i = lists.len() - 1;
                            list_ids.insert(regs.clone(), i);
                            i
                        }
                    };
                    row.push(SlotVal::List(idx));
                }
            }
        }
        rows.push(row);
    }
    let list_count = lists.len() as i64;
    let mut radices = vec![62i64, 5, if lists.is_empty() { 1 } else { 16 }, 1, 1, 1, 1];
    let mut biases = vec![0i64; 4];
    let mut ranges = vec![0i64; 4];
    for k in 0..4 {
        if mins[k] <= maxs[k] {
            biases[k] = mins[k];
            ranges[k] = maxs[k] - mins[k] + 1;
        }
        radices[3 + k] = (ranges[k] + list_count).max(1);
    }
    let mut groups: Vec<Group> = Vec::new();
    let mut start = 0usize;
    while start < 7 {
        let mut end = start;
        let mut bits = 0.0f64;
        while end < 7 {
            let b = field_bits(radices[end]);
            if end > start && bits + b > 48.0 {
                break;
            }
            bits += b;
            end += 1;
        }
        let digits = ((bits / 6.0).ceil() as usize).max(1);
        assert!(digits <= 8, "vm: instruction group is too wide");
        groups.push(Group {
            first: start,
            last: end,
            digits,
        });
        start = end;
    }
    let width: usize = groups.iter().map(|g| g.digits).sum();
    let (a1, a2, a3) = layout.seed_coefficients();
    let alpha = layout.alpha.as_bytes();
    let mut text = String::new();
    for (index, row) in rows.iter().enumerate() {
        let pc = index as i64 + 1;
        let mut f = [0i64; 7];
        f[0] = layout.ids[&code[index].op] - 1;
        f[1] = row.len() as i64;
        let mut mask = 0i64;
        for (k, slot) in row.iter().enumerate() {
            match slot {
                SlotVal::Num(v) => f[3 + k] = v - biases[k],
                SlotVal::List(i) => {
                    f[3 + k] = ranges[k] + *i as i64;
                    mask += 1i64 << k;
                }
            }
        }
        f[2] = mask;
        for (gi, group) in groups.iter().enumerate() {
            let mut v = 0i64;
            for i in (group.first..group.last).rev() {
                v = f[i] + radices[i] * v;
            }
            let m = pow64(group.digits);
            let seed = (gi as i64 + 1) * 4099 + n as i64 * 13 + width as i64 * 31 + m % 4096;
            let key = (pc * a1 + (pc * pc % m) * a2 + (gi as i64 + 1) * a3 + seed) % m;
            let e = (v + key) % m;
            let mut scale = pow64(group.digits - 1);
            for _ in 0..group.digits {
                let d = e / scale % 64;
                text.push(alpha[d as usize] as char);
                scale /= 64;
            }
        }
    }
    let mut lines: Vec<(usize, i64)> = Vec::new();
    let mut last = 0u32;
    for (i, ins) in code.iter().enumerate() {
        if ins.line != 0 && ins.line != last {
            lines.push((i + 1, ins.line as i64));
            last = ins.line;
        }
    }
    CodeImage {
        text,
        n,
        width,
        groups,
        radices,
        biases,
        ranges,
        lists,
        lines,
    }
}

fn num_table(tables: &mut Vec<Table>, values: &[i64]) -> usize {
    let mut table = Table::default();
    for (i, v) in values.iter().enumerate() {
        table.entries.insert(i as i64 + 1, num_val(*v));
    }
    push_table(tables, table)
}

fn meta_table(tables: &mut Vec<Table>, image: &CodeImage) -> usize {
    let radices = num_table(tables, &image.radices);
    let biases = num_table(tables, &image.biases);
    let ranges = num_table(tables, &image.ranges);
    let mut lists = Table::default();
    for (i, list) in image.lists.iter().enumerate() {
        let idx = list_table(tables, list);
        lists.entries.insert(i as i64 + 1, Val::Ref(idx));
    }
    let lists = push_table(tables, lists);
    let mut lines = Table::default();
    for (pc, line) in &image.lines {
        lines.entries.insert(*pc as i64, num_val(*line));
    }
    let lines = push_table(tables, lines);
    let mut groups = Table::default();
    for (i, group) in image.groups.iter().enumerate() {
        let mut g = Table::default();
        g.entries.insert(1, num_val(group.first as i64 + 1));
        g.entries.insert(2, num_val(group.last as i64));
        g.entries.insert(3, num_val(group.digits as i64));
        let idx = push_table(tables, g);
        groups.entries.insert(i as i64 + 1, Val::Ref(idx));
    }
    let groups = push_table(tables, groups);
    let mut meta = Table::default();
    meta.entries.insert(1, num_val(image.n as i64));
    meta.entries.insert(2, num_val(image.width as i64));
    meta.entries.insert(3, Val::Ref(radices));
    meta.entries.insert(4, Val::Ref(biases));
    meta.entries.insert(5, Val::Ref(ranges));
    meta.entries.insert(6, Val::Ref(lists));
    meta.entries.insert(7, Val::Ref(lines));
    meta.entries.insert(8, Val::Ref(groups));
    push_table(tables, meta)
}

fn proto_table(tables: &mut Vec<Table>, proto: &Proto, layout: &Layout) -> usize {
    let image = code_image(&proto.code, layout);
    let meta = meta_table(tables, &image);

    let mut children_entries: Vec<usize> = Vec::new();
    for child in &proto.children {
        children_entries.push(proto_table(tables, child, layout));
    }
    let children = if children_entries.is_empty() {
        None
    } else {
        let mut children_table = Table::default();
        for (i, idx) in children_entries.iter().enumerate() {
            children_table.entries.insert(i as i64 + 1, Val::Ref(*idx));
        }
        Some(push_table(tables, children_table))
    };

    let constants = if proto.constants.is_empty() {
        None
    } else {
        let mut constants_table = Table::default();
        for (i, constant) in proto.constants.iter().enumerate() {
            constants_table
                .entries
                .insert(i as i64 + 1, Val::Scalar(constant.clone()));
        }
        Some(push_table(tables, constants_table))
    };

    let mut captures_entries: Vec<usize> = Vec::new();
    for (kind, index) in &proto.captures {
        captures_entries.push(pair_table(tables, *kind as i64, num_val(*index as i64)));
    }
    let captures = if captures_entries.is_empty() {
        None
    } else {
        let mut captures_table = Table::default();
        for (i, idx) in captures_entries.iter().enumerate() {
            captures_table.entries.insert(i as i64 + 1, Val::Ref(*idx));
        }
        Some(push_table(tables, captures_table))
    };

    let mut params_entries: Vec<usize> = Vec::new();
    for (register, captured) in &proto.params {
        params_entries.push(pair_table(
            tables,
            *register as i64,
            Val::Scalar(KConst::Bool(*captured)),
        ));
    }
    let params = if params_entries.is_empty() {
        None
    } else {
        let mut params_table = Table::default();
        for (i, idx) in params_entries.iter().enumerate() {
            params_table.entries.insert(i as i64 + 1, Val::Ref(*idx));
        }
        Some(push_table(tables, params_table))
    };

    let mut table = Table::default();
    table.entries.insert(
        layout.fields.code,
        Val::Scalar(KConst::Str(image.text.clone().into_bytes())),
    );
    table.entries.insert(layout.fields.meta, Val::Ref(meta));
    if let Some(children) = children {
        table
            .entries
            .insert(layout.fields.children, Val::Ref(children));
    }
    if let Some(constants) = constants {
        table
            .entries
            .insert(layout.fields.constants, Val::Ref(constants));
    }
    if let Some(captures) = captures {
        table
            .entries
            .insert(layout.fields.captures, Val::Ref(captures));
    }
    if let Some(params) = params {
        table.entries.insert(layout.fields.params, Val::Ref(params));
    }
    if proto.vararg {
        table
            .entries
            .insert(layout.fields.vararg, Val::Scalar(KConst::Bool(true)));
    }
    table.entries.insert(
        layout.fields.max_register,
        Val::Scalar(KConst::Num(proto.max_register as f64)),
    );
    if let Some(name) = &proto.name {
        table.entries.insert(
            layout.fields.name,
            Val::Scalar(KConst::Str(name.as_bytes().to_vec())),
        );
    }
    table.entries.insert(
        layout.fields.line,
        Val::Scalar(KConst::Num(proto.line as f64)),
    );
    push_table(tables, table)
}

fn collect(
    index: usize,
    tables: &[Table],
    order: &mut Vec<usize>,
    positions: &mut HashMap<usize, usize>,
) {
    if positions.contains_key(&index) {
        return;
    }
    order.push(index);
    positions.insert(index, order.len());
    let refs: Vec<usize> = tables[index]
        .entries
        .values()
        .filter_map(|v| match v {
            Val::Ref(r) => Some(*r),
            _ => None,
        })
        .collect();
    for r in refs {
        collect(r, tables, order, positions);
    }
}

fn number_literal(value: f64) -> String {
    if value.is_nan() {
        return "(0/0)".into();
    }
    if value.is_infinite() {
        return if value > 0.0 {
            "2e1024".into()
        } else {
            "-2e1024".into()
        };
    }
    let mut s = num::tostring_num(value);
    if num::parse_num(s.as_bytes()) != Some(value) {
        s = num::format_g(value, 17);
    }
    if s.starts_with("0.") {
        s = s[1..].to_string();
    }
    s
}

pub fn literal(value: &KConst) -> String {
    match value {
        KConst::Nil => "nil".into(),
        KConst::Bool(true) => "true".into(),
        KConst::Bool(false) => "false".into(),
        KConst::Num(v) => number_literal(*v),
        KConst::Str(s) => format!("\"{}\"", escape(s)),
    }
}

// returns (data table source, table count, root id)
pub fn encode(proto: &Proto, layout: &Layout, rng: &mut Rng) -> (String, i64, i64) {
    let mut tables: Vec<Table> = Vec::new();
    let proto_index = proto_table(&mut tables, proto, layout);
    let mut root_table = Table::default();
    root_table.entries.insert(1, Val::Ref(proto_index));
    let root = push_table(&mut tables, root_table);

    let mut order: Vec<usize> = Vec::new();
    let mut positions: HashMap<usize, usize> = HashMap::new();
    collect(root, &tables, &mut order, &mut positions);

    let mut ids: Vec<i64> = (1..=order.len() as i64).collect();
    rng.shuffle(&mut ids);

    let mut records: Vec<String> = Vec::new();
    for (i, index) in order.iter().enumerate() {
        for (key, value) in &tables[*index].entries {
            let (value_literal, reference) = match value {
                Val::Scalar(v) => (literal(v), String::new()),
                Val::Ref(r) => (ids[positions[r] - 1].to_string(), ",1".to_string()),
            };
            records.push(format!(
                "{{{},{},{}{}}}",
                ids[i], key, value_literal, reference
            ));
        }
    }
    rng.shuffle(&mut records);

    let count = rng.range(3, 5) as usize;
    let mut shards: Vec<Vec<String>> = vec![Vec::new(); count];
    for (i, record) in records.into_iter().enumerate() {
        shards[i % count].push(record);
    }
    let shard_sources: Vec<String> = shards
        .iter()
        .map(|shard| format!("{{{}}}", shard.join(",")))
        .collect();
    let source = format!("{{{}}}", shard_sources.join(","));
    (source, order.len() as i64, ids[positions[&root] - 1])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::Ast;
    use crate::lex::LuaVersion;
    use crate::parse::Parser;
    use crate::rng::Rng;
    use crate::vm::opcodes::Op;
    use crate::vm::{n, Ins};

    #[test]
    fn encoded_data_parses() {
        let proto = Proto {
            code: vec![
                Ins::new(Op::Load, vec![n(1), n(1)]),
                Ins::new(Op::ClearS, vec![Arg::L(vec![1])]),
                Ins::new(Op::Return0, vec![]),
            ],
            constants: vec![KConst::Str(b"hi\n".to_vec()), KConst::Num(-0.0)],
            max_register: 1,
            ..Default::default()
        };
        let layout = Layout::new(&mut Rng::new(11));
        let (data, count, root) = encode(&proto, &layout, &mut Rng::new(12));
        assert!(count >= 3);
        assert!(root >= 1 && root <= count);
        let source = format!("return {}", data);
        let mut ast = Ast::new();
        let sid = ast.source_internal("data-test", source.clone().into_bytes());
        let top = Parser::parse_fragment(&mut ast, source.as_bytes(), sid, LuaVersion::Lua51)
            .expect("data literal parses");
        assert!(matches!(ast.node(top).kind, crate::ast::Kind::Top { .. }));
    }

    #[test]
    fn literals_are_valid_lua() {
        assert_eq!(literal(&KConst::Nil), "nil");
        assert_eq!(literal(&KConst::Bool(true)), "true");
        assert_eq!(literal(&KConst::Num(1.5)), "1.5");
        assert_eq!(literal(&KConst::Num(f64::NAN)), "(0/0)");
        assert_eq!(literal(&KConst::Num(f64::INFINITY)), "2e1024");
        assert_eq!(literal(&KConst::Str(b"a\"b".to_vec())), "\"a\\\"b\"");
    }
}
