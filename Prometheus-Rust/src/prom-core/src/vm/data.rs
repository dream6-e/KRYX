// scatter the emitted table graph; the runtime rebuilds it once at startup.

use std::collections::{BTreeMap, HashMap};

use crate::lex::{escape, LuaVersion};
use crate::num;
use crate::rng::Rng;

use super::layout::Layout;
use super::{Arg, KConst, Op, Proto};

// startup reconstruction plus the instruction decoder. placeholders are filled by
// rebuild() below so the same source works for every layout.
const REBUILD_TEMPLATE: &str = r#"local ALPHA = "__ALPHA__"
local BYT = {}
for i = 1, 64 do
    local c = ALPHA:byte(i)
    BYT[c] = i - 1
end
local COLS = { __COL_A__, __COL_B__, __COL_C__, __COL_D__ }
local OPCOL = __COL_OP__
local function mix32(s)
    return (s * 1664525 + 1013904223) % 4294967296
end
local function derive_p(len, ins, noise, nonce)
    local lo = nonce % 4294967296
    local hi = (nonce - lo) / 4294967296
    local s = (noise % 4294967296 + len * 40503 + ins * 97) % 4294967296
    s = mix32((s + lo) % 4294967296)
    s = mix32((s + hi) % 4294967296)
    local k = {}
    for i = 1, 7 do
        s = mix32(s)
        k[i] = s
    end
    return {
        (k[1] % 262144) * 2 + 1,
        k[2] % 262144,
        k[3] % 65536,
        (k[4] % 262144) * 2 + 1,
        k[5] % 1024,
        k[6],
        k[7],
    }
end
local function unseal(P, nonces, noise)
    local meta = P[__META__]
    if not meta then return end
    local K = derive_p(meta[2] * meta[1], meta[1], noise, nonces[P[__BOOT_KEY__]])
    local text = P[__CODE__]
    local n = meta[1]
    local radices, biases, ranges, lists, lines, groups =
        meta[3], meta[4], meta[5], meta[6], meta[7], meta[8]
    local A, B, C, D, E = K[1], K[2], K[3], K[4], K[5]
    local a = K[6]
    local b = K[7]
    local code, pos = {}, 1
    local opc, cols = {}, {}
    code[OPCOL] = opc
    for k = 1, 4 do
        cols[k] = {}
        code[COLS[k]] = cols[k]
    end
    local jump_map = P[__JUMP_MAP__]
    for pc = 1, n do
        local f, l = {}, 0
        for gi = 1, #groups do
            local g = groups[gi]
            local v, scale = 0, 1
            for li = 1, g[3] do
                l = l + 1
                local bits, digits = 24, 4
                if li == g[3] then
                    bits, digits = g[4], g[5]
                end
                local modulus = 2 ^ bits
                local e = 0
                for k = 1, digits do
                    e = e * 64 + BYT[string.byte(text, pos)]
                    pos = pos + 1
                end
                local t = (a * A + b * B + pc * C + l * E) % 4294967296
                local lo = t % 67108864
                local sq = (lo * lo) % 4294967296
                a = (sq + b + pc) % 4294967296
                b = (t + a + l) % 4294967296
                v = v + ((e - (a * D + b) % modulus) % modulus) * scale
                scale = scale * 16777216
            end
            for fi = g[1], g[2] do
                local r = radices[fi]
                local dv = v % r
                v = (v - dv) / r
                f[fi] = dv
            end
        end
        local ln = lines[pc]
        if ln then
            opc[pc] = -(ln * __LINE_BASE__ + f[1] + 1)
        else
            opc[pc] = f[1] + 1
        end
        local na, mask = f[2], f[3]
        for k = 1, na do
            local dv = f[3 + k]
            if mask % 2 == 1 then
                cols[k][pc] = lists[dv - ranges[k] + 1]
            else
                cols[k][pc] = dv + biases[k]
            end
            mask = (mask - mask % 2) / 2
        end
        if jump_map then
            local op = f[1] + 1
            if op == __OP_JMP__ then
                cols[1][pc] = jump_map[cols[1][pc]]
            elseif op == __OP_JFALSE__ or op == __OP_JTRUE__ then
                cols[2][pc] = jump_map[cols[2][pc]]
            elseif op == __OP_LTJFALSE__ or op == __OP_LTJTRUE__ or op == __OP_LEJFALSE__ or op == __OP_LEJTRUE__ or op == __OP_GTJFALSE__ or op == __OP_GTJTRUE__ or op == __OP_GEJFALSE__ or op == __OP_GEJTRUE__ or op == __OP_EQJFALSE__ or op == __OP_EQJTRUE__ or op == __OP_NEJFALSE__ or op == __OP_NEJTRUE__ then
                cols[3][pc] = jump_map[cols[3][pc]]
            elseif op == __OP_FORNEXT__ then
                cols[4][pc] = jump_map[cols[4][pc]]
            elseif op == __OP_ITERNEXT__ then
                local list = cols[4][pc]
                if list then
                    local decoded = {}
                    for i = 1, #list do decoded[i] = list[i] end
                    decoded[1] = jump_map[decoded[1]]
                    if decoded[4] ~= 0 then
                        decoded[4] = jump_map[decoded[4]]
                    end
                    cols[4][pc] = decoded
                end
            end
        end
    end
    P[__CODE__] = code
    P[__META__] = nil
    P[__JUMP_MAP__] = nil
    local ch = P[__CHILDREN__]
    if ch then
        for i = 1, #ch do
            unseal(ch[i], nonces, noise)
        end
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
    unseal(top[1], top[3], top[2])
    return top
end
"#;

pub fn rebuild(layout: &Layout, version: LuaVersion) -> String {
    // LuaU: 文本先一次性转 buffer, 逐字节读走 buffer.readu8; Lua51 模板不变。
    let owned;
    let template: &str = if version == LuaVersion::LuaU {
        owned = REBUILD_TEMPLATE
            .replace(
                "local text = P[__CODE__]",
                "local text = P[__CODE__]\n    local bufFs, bufRu\n    for _, bf in pairs(buffer) do\n        local pok, pr = pcall(bf, \"\\1\")\n        if pok and pr ~= nil then bufFs = bf; break end\n    end\n    local probe200 = bufFs(\"\\200\\1\")\n    for _, bf in pairs(buffer) do\n        if bf ~= bufFs then\n            local pok, pr = pcall(bf, probe200, 0)\n            if pok and pr == 200 then bufRu = bf; break end\n        end\n    end\n    local textbuf = bufFs(text)",
            )
            .replace("BYT[string.byte(text, pos)]", "BYT[bufRu(textbuf, pos - 1)]");
        &owned
    } else {
        REBUILD_TEMPLATE
    };
    template
        .replace("__ALPHA__", &crate::lex::escape(layout.alpha.as_bytes()))
        .replace("__META__", &layout.fields.meta.to_string())
        .replace("__BOOT_KEY__", &BOOT_KEY.to_string())
        .replace("__CODE__", &layout.fields.code.to_string())
        .replace("__LINE_BASE__", &layout.line_base.to_string())
        .replace("__CHILDREN__", &layout.fields.children.to_string())
        .replace("__COL_OP__", &layout.columns[0].to_string())
        .replace("__COL_A__", &layout.columns[1].to_string())
        .replace("__COL_B__", &layout.columns[2].to_string())
        .replace("__COL_C__", &layout.columns[3].to_string())
        .replace("__COL_D__", &layout.columns[4].to_string())
        .replace("__JUMP_MAP__", &layout.fields.jump_map.to_string())
        .replace("__OP_JMP__", &layout.ids[&Op::Jmp].to_string())
        .replace("__OP_JFALSE__", &layout.ids[&Op::JFalse].to_string())
        .replace("__OP_JTRUE__", &layout.ids[&Op::JTrue].to_string())
        .replace("__OP_LTJFALSE__", &layout.ids[&Op::LtJFalse].to_string())
        .replace("__OP_LTJTRUE__", &layout.ids[&Op::LtJTrue].to_string())
        .replace("__OP_LEJFALSE__", &layout.ids[&Op::LeJFalse].to_string())
        .replace("__OP_LEJTRUE__", &layout.ids[&Op::LeJTrue].to_string())
        .replace("__OP_GTJFALSE__", &layout.ids[&Op::GtJFalse].to_string())
        .replace("__OP_GTJTRUE__", &layout.ids[&Op::GtJTrue].to_string())
        .replace("__OP_GEJFALSE__", &layout.ids[&Op::GeJFalse].to_string())
        .replace("__OP_GEJTRUE__", &layout.ids[&Op::GeJTrue].to_string())
        .replace("__OP_EQJFALSE__", &layout.ids[&Op::EqJFalse].to_string())
        .replace("__OP_EQJTRUE__", &layout.ids[&Op::EqJTrue].to_string())
        .replace("__OP_NEJFALSE__", &layout.ids[&Op::NeJFalse].to_string())
        .replace("__OP_NEJTRUE__", &layout.ids[&Op::NeJTrue].to_string())
        .replace("__OP_FORNEXT__", &layout.ids[&Op::ForNext].to_string())
        .replace("__OP_ITERNEXT__", &layout.ids[&Op::IterNext].to_string())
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

// ---- packed + masked instruction text -------------------------------------
//
// every instruction becomes seven fields (opcode id, arity, list mask, four
// operands) packed into base 64 digits, split into groups of at most 48 bits so
// every step stays exact in doubles, then masked lane by lane with a chained 64
// bit state. the update squares a 26 bit slice, which makes the mask non linear
// in the position, and each mask only exposes 24 of the 64 state bits.

/// Reserved key on each stored prototype table holding its 1-based index
/// into the root nonce array. 0 cannot collide with field keys (>= 1024)
/// or with the positional keys used by every other stored table.
const BOOT_KEY: i64 = 0;
/// Domain tag folded into per-prototype nonce derivation ("ENC1").
const ENC_DOMAIN: u64 = 0x454e_4331;

const STATE: i64 = 4294967296; // 2^32
const LANE: i64 = 16777216; // 2^24
const SQUARE: i64 = 67108864; // 2^26

struct Group {
    first: usize,
    last: usize,
    // full 24 bit lanes plus a shorter tail lane; digits per lane is 4 except
    // for the tail, which only keeps the bits it needs
    lanes: usize,
    rest_bits: i64,
    rest_digits: usize,
}

enum SlotVal {
    Num(i64),
    List(usize),
}

struct Plan {
    n: usize,
    width: usize,
    groups: Vec<Group>,
    radices: Vec<i64>,
    biases: Vec<i64>,
    ranges: Vec<i64>,
    lists: Vec<Vec<i64>>,
    lines: Vec<(usize, i64)>,
    // one lane value per (instruction, group, lane), still in the clear
    values: Vec<i64>,
    text: String,
    children: Vec<Plan>,
    // per-prototype encryption nonce and its 1-based slot in the root
    // nonce array; both assigned by assign_nonces before encryption
    nonce: i64,
    desc_idx: i64,
}

fn field_bits(radix: i64) -> f64 {
    if radix <= 1 {
        0.0
    } else {
        (radix as f64).log2().ceil()
    }
}

fn plan_proto(proto: &Proto, layout: &Layout) -> Plan {
    let code = &proto.code;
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
    // opcode field: `ids[op] - 1`; line_base is above the largest generated ID.
    let op_radix = layout.line_base;
    let mut radices = vec![
        op_radix,
        5,
        if lists.is_empty() { 1 } else { 16 },
        1,
        1,
        1,
        1,
    ];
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
        let width = (bits.ceil() as usize).max(1);
        let lanes = (width + 23) / 24;
        assert!(lanes <= 2, "vm: instruction group is too wide");
        let rest_bits = (width - (lanes - 1) * 24) as i64;
        let rest_digits = ((rest_bits as usize) + 5) / 6;
        groups.push(Group {
            first: start,
            last: end,
            lanes,
            rest_bits,
            rest_digits,
        });
        start = end;
    }
    let width: usize = groups
        .iter()
        .map(|g| (g.lanes - 1) * 4 + g.rest_digits)
        .sum();
    let mut values: Vec<i64> = Vec::new();
    for (index, row) in rows.iter().enumerate() {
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
        for group in &groups {
            let mut v = 0i64;
            for i in (group.first..group.last).rev() {
                v = f[i] + radices[i] * v;
            }
            let mut shift = 1i64;
            for lane in 0..group.lanes {
                let bits = if lane + 1 == group.lanes {
                    group.rest_bits
                } else {
                    24
                };
                let modulus = 1i64 << bits;
                values.push(v / shift % modulus);
                shift *= LANE;
            }
        }
    }
    let mut lines: Vec<(usize, i64)> = Vec::new();
    let mut last_line = 0u32;
    for (i, ins) in code.iter().enumerate() {
        if ins.line != 0 && ins.line != last_line {
            lines.push((i + 1, ins.line as i64));
            last_line = ins.line;
        }
    }
    Plan {
        n,
        width,
        groups,
        radices,
        biases,
        ranges,
        lists,
        lines,
        values,
        text: String::new(),
        nonce: 0,
        desc_idx: 0,
        children: proto
            .children
            .iter()
            .map(|child| plan_proto(child, layout))
            .collect(),
    }
}

/// Derive one prototype's encryption key from the build-wide noise and
/// that prototype's own nonce. Mirrored exactly by `derive_p` in
/// REBUILD_TEMPLATE; keep the two implementations in lock-step (the
/// golden vectors in the tests pin the contract). All intermediates
/// stay below 2^53 so Lua doubles represent them exactly: the nonce is
/// split into low/high 32-bit halves rather than multiplied whole.
pub fn derive_key_p(len: i64, ins: i64, noise: i64, nonce: i64) -> [i64; 7] {
    fn mix(s: i64) -> i64 {
        (s * 1664525 + 1013904223) % STATE
    }
    let lo = nonce % STATE;
    let hi = (nonce - lo) / STATE;
    let mut s = (noise % STATE + len * 40503 + ins * 97) % STATE;
    s = mix((s + lo) % STATE);
    s = mix((s + hi) % STATE);
    let mut k = [0i64; 7];
    for slot in k.iter_mut() {
        s = mix(s);
        *slot = s;
    }
    [
        (k[0] % 262144) * 2 + 1,
        k[1] % 262144,
        k[2] % 65536,
        (k[3] % 262144) * 2 + 1,
        k[4] % 1024,
        k[5],
        k[6],
    ]
}

/// SplitMix64-style spawn: one prototype's nonce from the build master
/// and its structural uid. Distinct uids give uncorrelated nonces, so
/// one prototype's key schedule says nothing about its siblings'.
fn spawn_nonce(master: u64, uid: u64) -> i64 {
    let mut x = master ^ uid.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ ENC_DOMAIN;
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^= x >> 31;
    // 53 bits: exactly representable as a Lua number.
    (x >> 11) as i64
}

/// Assign each plan its nonce and 1-based slot in the root nonce array,
/// in preorder (parent before children, children in order). The slot
/// is stored on the prototype table itself (BOOT_KEY), so the Lua side
/// needs no traversal-order assumption to find a prototype's nonce.
fn assign_nonces(plan: &mut Plan, master: u64, uid: &mut u64, nonces: &mut Vec<i64>) {
    plan.nonce = spawn_nonce(master, *uid);
    *uid += 1;
    plan.desc_idx = nonces.len() as i64 + 1;
    nonces.push(plan.nonce);
    for child in &mut plan.children {
        assign_nonces(child, master, uid, nonces);
    }
}

fn encrypt_plan(plan: &mut Plan, noise: i64, alpha: &[u8]) {
    let key = derive_key_p(
        (plan.width * plan.n) as i64,
        plan.n as i64,
        noise,
        plan.nonce,
    );
    let mut a = key[5];
    let mut b = key[6];
    let mut text = String::with_capacity(plan.width * plan.n);
    let mut cursor = 0usize;
    for pc in 1..=plan.n as i64 {
        let mut lane = 0i64;
        for group in &plan.groups {
            for index in 0..group.lanes {
                lane += 1;
                let v = plan.values[cursor];
                cursor += 1;
                let (bits, digits) = if index + 1 == group.lanes {
                    (group.rest_bits, group.rest_digits)
                } else {
                    (24, 4)
                };
                let modulus = 1i64 << bits;
                let t = (a * key[0] + b * key[1] + pc * key[2] + lane * key[4]) % STATE;
                let lo = t % SQUARE;
                let sq = (lo * lo) % STATE;
                a = (sq + b + pc) % STATE;
                b = (t + a + lane) % STATE;
                let mask = (a * key[3] + b) % modulus;
                let e = (v + mask) % modulus;
                let mut scale = 1i64;
                for _ in 1..digits {
                    scale *= 64;
                }
                for _ in 0..digits {
                    text.push(alpha[(e / scale % 64) as usize] as char);
                    scale /= 64;
                }
            }
        }
    }
    plan.text = text;
    plan.values = Vec::new();
    for child in &mut plan.children {
        encrypt_plan(child, noise, alpha);
    }
}

fn num_table(tables: &mut Vec<Table>, values: &[i64]) -> usize {
    let mut table = Table::default();
    for (i, v) in values.iter().enumerate() {
        table.entries.insert(i as i64 + 1, num_val(*v));
    }
    push_table(tables, table)
}

fn emit_proto(tables: &mut Vec<Table>, proto: &Proto, plan: &Plan, layout: &Layout) -> usize {
    let mut child_entries: Vec<usize> = Vec::new();
    for (i, child) in proto.children.iter().enumerate() {
        child_entries.push(emit_proto(tables, child, &plan.children[i], layout));
    }
    let children = if child_entries.is_empty() {
        None
    } else {
        let mut table = Table::default();
        for (i, idx) in child_entries.iter().enumerate() {
            table.entries.insert(i as i64 + 1, Val::Ref(*idx));
        }
        Some(push_table(tables, table))
    };
    let radices = num_table(tables, &plan.radices);
    let biases = num_table(tables, &plan.biases);
    let ranges = num_table(tables, &plan.ranges);
    let mut lists = Table::default();
    for (i, list) in plan.lists.iter().enumerate() {
        let idx = list_table(tables, list);
        lists.entries.insert(i as i64 + 1, Val::Ref(idx));
    }
    let lists = push_table(tables, lists);
    let mut lines = Table::default();
    for (pc, line) in &plan.lines {
        lines.entries.insert(*pc as i64, num_val(*line));
    }
    let lines = push_table(tables, lines);
    let mut groups = Table::default();
    for (i, group) in plan.groups.iter().enumerate() {
        let mut g = Table::default();
        g.entries.insert(1, num_val(group.first as i64 + 1));
        g.entries.insert(2, num_val(group.last as i64));
        g.entries.insert(3, num_val(group.lanes as i64));
        g.entries.insert(4, num_val(group.rest_bits));
        g.entries.insert(5, num_val(group.rest_digits as i64));
        let idx = push_table(tables, g);
        groups.entries.insert(i as i64 + 1, Val::Ref(idx));
    }
    let groups = push_table(tables, groups);
    let mut meta = Table::default();
    meta.entries.insert(1, num_val(plan.n as i64));
    meta.entries.insert(2, num_val(plan.width as i64));
    meta.entries.insert(3, Val::Ref(radices));
    meta.entries.insert(4, Val::Ref(biases));
    meta.entries.insert(5, Val::Ref(ranges));
    meta.entries.insert(6, Val::Ref(lists));
    meta.entries.insert(7, Val::Ref(lines));
    meta.entries.insert(8, Val::Ref(groups));
    let meta = push_table(tables, meta);

    let jump_map = if proto.jump_map.is_empty() {
        None
    } else {
        let mut map = Table::default();
        for (token, pc) in &proto.jump_map {
            map.entries.insert(*token, num_val(*pc));
        }
        Some(push_table(tables, map))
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
    // flat tables: positive = local/free register, negative = upvalue/captured
    let captures = if proto.captures.is_empty() {
        None
    } else {
        let mut captures_table = Table::default();
        for (i, (kind, index)) in proto.captures.iter().enumerate() {
            debug_assert!(*index > 0, "capture index must be positive");
            let value = if *kind == 0 {
                *index as i64
            } else {
                -(*index as i64)
            };
            captures_table.entries.insert(i as i64 + 1, num_val(value));
        }
        Some(push_table(tables, captures_table))
    };
    let params = if proto.params.is_empty() {
        None
    } else {
        let mut params_table = Table::default();
        for (i, (register, captured)) in proto.params.iter().enumerate() {
            debug_assert!(*register > 0, "parameter register must be positive");
            let value = if *captured {
                -(*register as i64)
            } else {
                *register as i64
            };
            params_table.entries.insert(i as i64 + 1, num_val(value));
        }
        Some(push_table(tables, params_table))
    };

    let mut table = Table::default();
    table.entries.insert(BOOT_KEY, num_val(plan.desc_idx));
    table.entries.insert(
        layout.fields.code,
        Val::Scalar(KConst::Str(plan.text.clone().into_bytes())),
    );
    table.entries.insert(layout.fields.meta, Val::Ref(meta));
    if let Some(jump_map) = jump_map {
        table
            .entries
            .insert(layout.fields.jump_map, Val::Ref(jump_map));
    }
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
    let mut image = plan_proto(proto, layout);
    let master = rng.next_u64();
    let noise = rng.range(1, 16777215);
    let mut nonces: Vec<i64> = Vec::new();
    let mut uid = 0u64;
    assign_nonces(&mut image, master, &mut uid, &mut nonces);
    encrypt_plan(&mut image, noise, layout.alpha.as_bytes());

    let mut tables: Vec<Table> = Vec::new();
    let proto_index = emit_proto(&mut tables, proto, &image, layout);
    let mut root_table = Table::default();
    root_table.entries.insert(1, Val::Ref(proto_index));
    root_table.entries.insert(2, num_val(noise));
    let nonce_index = num_table(&mut tables, &nonces);
    root_table.entries.insert(3, Val::Ref(nonce_index));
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
        let plan = plan_proto(&proto, &layout);
        assert_eq!(plan.radices[0], layout.line_base);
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
    fn derive_key_p_matches_golden_vectors() {
        assert_eq!(
            derive_key_p(12345, 678, 9012345, 123456789012345),
            [395689, 174627, 35110, 400539, 840, 2294826503, 3509603258]
        );
        assert_eq!(
            derive_key_p(100, 3, 42, 7),
            [322547, 75524, 34451, 46509, 61, 2032207992, 1614033271]
        );
    }

    #[test]
    fn derive_key_p_is_nonce_sensitive() {
        let a = derive_key_p(100, 3, 42, 7);
        assert_ne!(a, derive_key_p(100, 3, 42, 8));
        // the high half of the nonce must matter too, not just the low 32 bits
        assert_ne!(a, derive_key_p(100, 3, 42, 7 + 4294967296));
    }

    #[test]
    fn spawn_nonce_is_distinct_and_lua_exact() {
        let master = 0x1234_5678_9abc_def0;
        let mut seen = std::collections::HashSet::new();
        for uid in 0..64u64 {
            let nonce = spawn_nonce(master, uid);
            assert!((0..(1i64 << 53)).contains(&nonce));
            assert!(seen.insert(nonce), "nonce collision at uid {uid}");
        }
        assert_eq!(spawn_nonce(master, 3), spawn_nonce(master, 3));
    }

    #[test]
    fn assign_nonces_gives_each_prototype_its_own_slot() {
        let child = Proto {
            code: vec![Ins::new(Op::Return0, vec![])],
            ..Default::default()
        };
        let proto = Proto {
            code: vec![Ins::new(Op::Return0, vec![])],
            children: vec![child],
            ..Default::default()
        };
        let layout = Layout::new(&mut Rng::new(11));
        let mut plan = plan_proto(&proto, &layout);
        let mut nonces = Vec::new();
        let mut uid = 0u64;
        assign_nonces(&mut plan, 0xdead_beef, &mut uid, &mut nonces);
        assert_eq!(nonces.len(), 2);
        assert_ne!(nonces[0], nonces[1]);
        assert_eq!(plan.desc_idx, 1);
        assert_eq!(plan.nonce, nonces[0]);
        assert_eq!(plan.children[0].desc_idx, 2);
        assert_eq!(plan.children[0].nonce, nonces[1]);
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
