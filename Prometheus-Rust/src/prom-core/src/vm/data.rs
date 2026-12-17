// scatter the emitted table graph; the runtime rebuilds it once at startup.

use std::collections::{BTreeMap, HashMap};

use crate::lex::escape;
use crate::num;
use crate::rng::Rng;

use super::layout::Layout;
use super::{Arg, KConst, Proto};

pub const REBUILD: &str = r#"local function rebuild(shards, count, root)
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
    return tables[root]
end
"#;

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

fn proto_table(tables: &mut Vec<Table>, proto: &Proto, layout: &Layout) -> usize {
    let mut code_entries: Vec<usize> = Vec::new();
    let mut last_line = 0u32;
    for ins in &proto.code {
        let mut encoded = Table::default();
        if ins.line != 0 && ins.line != last_line {
            encoded
                .entries
                .insert(layout.fields.iline, num_val(ins.line as i64));
            last_line = ins.line;
        }
        for (slot, arg) in layout.encode(ins) {
            let value = match arg {
                Arg::N(v) => num_val(v),
                Arg::L(regs) => {
                    let idx = list_table(tables, &regs);
                    Val::Ref(idx)
                }
            };
            encoded.entries.insert(slot as i64, value);
        }
        let idx = push_table(tables, encoded);
        code_entries.push(idx);
    }
    let mut code_table = Table::default();
    for (i, idx) in code_entries.iter().enumerate() {
        code_table.entries.insert(i as i64 + 1, Val::Ref(*idx));
    }
    let code = push_table(tables, code_table);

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
    table.entries.insert(layout.fields.code, Val::Ref(code));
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
