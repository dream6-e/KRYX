// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
use crate::VM::VM_Backend::Context::VmContext;
use crate::VM::VM_Backend::Lua_core;
use crate::VM::Opcodes::{self, OpcodeConfig};
use crate::VM::packer::Packer;
use crate::compiler::instructions::{OpCode, OpMode, OpArgMask};
use std::collections::{HashMap, HashSet};
use rand::{rng, Rng, SeedableRng};
use rand::rngs::StdRng;
use super::AntiTamper;

fn chacha_qr(s: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize) {
    s[a] = s[a].wrapping_add(s[b]); s[d] ^= s[a]; s[d] = s[d].rotate_left(16);
    s[c] = s[c].wrapping_add(s[d]); s[b] ^= s[c]; s[b] = s[b].rotate_left(12);
    s[a] = s[a].wrapping_add(s[b]); s[d] ^= s[a]; s[d] = s[d].rotate_left(8);
    s[c] = s[c].wrapping_add(s[d]); s[b] ^= s[c]; s[b] = s[b].rotate_left(7);
}

fn chacha8_block(key: &[u32; 8], nonce: [u32; 3], counter: u32) -> [u8; 64] {
    let mut s: [u32; 16] = [
        0x61707865, 0x3320646e, 0x79622d32, 0x6b206574,
        key[0], key[1], key[2], key[3], key[4], key[5], key[6], key[7],
        counter, nonce[0], nonce[1], nonce[2],
    ];
    let orig = s;
    for _ in 0..4 {
        chacha_qr(&mut s, 0, 4, 8, 12);
        chacha_qr(&mut s, 1, 5, 9, 13);
        chacha_qr(&mut s, 2, 6, 10, 14);
        chacha_qr(&mut s, 3, 7, 11, 15);
        chacha_qr(&mut s, 0, 5, 10, 15);
        chacha_qr(&mut s, 1, 6, 11, 12);
        chacha_qr(&mut s, 2, 7, 8, 13);
        chacha_qr(&mut s, 3, 4, 9, 14);
    }
    for i in 0..16 { s[i] = s[i].wrapping_add(orig[i]); }
    let mut out = [0u8; 64];
    for i in 0..16 { out[i * 4..i * 4 + 4].copy_from_slice(&s[i].to_le_bytes()); }
    out
}

fn chacha8_keystream(key: &[u32; 8], nonce: [u32; 3], n_bytes: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(n_bytes + 64);
    let mut counter = 0u32;
    while out.len() < n_bytes {
        out.extend_from_slice(&chacha8_block(key, nonce, counter));
        counter = counter.wrapping_add(1);
    }
    out.truncate(n_bytes);
    out
}

fn chacha8_xor(key: &[u32; 8], salt: u32, pool_idx: u32, kind: u32, data: &[u8]) -> Vec<u8> {
    let nonce = [salt, pool_idx, kind];
    let ks = chacha8_keystream(key, nonce, data.len());
    data.iter().zip(ks.iter()).map(|(b, k)| b ^ k).collect()
}

pub struct CipherKeys {
    pub grp1: u64,
    pub grp2: u64,
    pub key_bx: u64,
    pub key_ba: u64,
    pub key_add: u64,
    pub key_bs: u64,
    pub key_ba2: u64,
    pub key_bs2: u64,
    pub tbl_p: String,
}

pub struct ControlFlowBuilder;

impl ControlFlowBuilder {
    pub fn format_num(val: i64, rng: &mut GenRng) -> String {
        match rng.range(0, 3) {
            0 => {
                if val < 0 {
                    format!("-0x{:x}", val.unsigned_abs())
                } else {
                    format!("0x{:x}", val)
                }
            }
            1 => val.to_string(),
            _ => {
                let lit = crate::VM::numlit::random_binary_literal(val.unsigned_abs());
                if val < 0 { format!("-{lit}") } else { lit }
            }
        }
    }

    pub fn obfuscate_num_depth(val: i64, depth: usize, keys: &CipherKeys, rng: &mut GenRng) -> String {
        if depth == 0 {
            return Self::format_num(val, rng);
        }

        let style = rng.range(0, 10);
        if style < 4 {
            let huge = rng.range(0x100, 0x2FFF) as i64;
            let offset = val.wrapping_add(huge);
            format!("({}-{})", 
                Self::obfuscate_num_depth(offset, depth - 1, keys, rng), 
                Self::obfuscate_num_depth(huge, depth - 1, keys, rng)
            )
        } else if style < 7 {
            let mask = rng.range(0x10, 0x2FFF) as i64;
            let xor_val = val ^ mask;
            format!("{}[{}][{}]({},{})", 
                keys.tbl_p,
                Self::format_num(keys.grp1 as i64, rng),
                Self::format_num(keys.key_bx as i64, rng),
                Self::obfuscate_num_depth(xor_val, depth - 1, keys, rng), 
                Self::obfuscate_num_depth(mask, depth - 1, keys, rng)
            )
        } else {
            let mask = rng.range(0x10, 0x2FFF) as i64;
            let add_val = val.wrapping_sub(mask);
            format!("{}[{}][{}]({},{})", 
                keys.tbl_p,
                Self::format_num(keys.grp1 as i64, rng),
                Self::format_num(keys.key_add as i64, rng),
                Self::obfuscate_num_depth(add_val, depth - 1, keys, rng), 
                Self::obfuscate_num_depth(mask, depth - 1, keys, rng)
            )
        }
    }

    pub fn generate_opaque_predicate(val: i64, var_name: &str, comp_op: &str, keys: &CipherKeys, rng: &mut GenRng) -> String {
        // opaque predicate 里的 key / 伪常量全部取自复用池，不再每次抽新的大数
        let key = crate::VM::cf_wrap::big_num(rng);
        let mutated_val = val.wrapping_add(key);
        format!("{}[{}][{}]({}<={} and {} or {},{}){}{}", 
            keys.tbl_p,
            Self::format_num(keys.grp1 as i64, rng),
            Self::format_num(keys.key_add as i64, rng),
            var_name, 
            var_name, 
            var_name, 
            Self::format_num(crate::VM::cf_wrap::big_num(rng), rng), 
            Self::format_num(key, rng), 
            comp_op,
            Self::format_num(mutated_val, rng)
        )
    }

    pub fn build_fast_router(
        var_pc: &str,
        var_insts: &str,
        var_inst: &str,
        var_handlers: &str,
        var_r_flg: &str,
        var_r_vals: &str,
        var_r_len: &str,
        var_tamper: &str,
        var_tail_flg: &str,
        var_unpack: &str,
        rng: &mut GenRng,
    ) -> String {
        let keys = CipherKeys {
            grp1: rng.range(0x10, 0x7F) as u64,
            grp2: rng.range(0x10, 0x7F) as u64,
            key_bx: rng.range(0x10, 0x7F) as u64,
            key_ba: rng.range(0x10, 0x7F) as u64,
            key_add: rng.range(0x10, 0x7F) as u64,
            key_bs: rng.range(0x10, 0x7F) as u64,
            key_ba2: rng.range(0x10, 0x7F) as u64,
            key_bs2: rng.range(0x10, 0x7F) as u64,
            tbl_p: rng.name(),
        };

        let s_state = rng.name();
        let t_shadow = rng.name();
        let q_route = rng.name();
        let d_junk = rng.name();
        let f_tmp = rng.name();
        let var_t = rng.name();

        let fn_bx = "_BX";
        let fn_ba = "_BA";
        let fn_bs = "_BS";

        let num_routes = rng.range(16, 28) as i64;
        let mut junk_limit = rng.range(5, 12);

        let mut out = String::new();

        out.push_str(&format!("local {}=bxor_fn;local {}=band_fn;local {}=rshift_fn;", fn_bx, fn_ba, fn_bs));
        
        let tbl_def = format!(
            "local {p}={{}};{p}[{g1}]={{}};{p}[{g1}][{bx}]={fbx};{p}[{g1}][{add}]=function(a_,b_)return a_+b_ end;{p}[{g1}][{ba}]={fba};{p}[{g2}]={{}};{p}[{g2}][{ba2}]=function(a_)return {fba}(a_,{max_u32})end;{p}[{g2}][{bs2}]=function(a_)return {fbs}(a_,{one})end;",
            p = keys.tbl_p,
            g1 = Self::format_num(keys.grp1 as i64, rng),
            g2 = Self::format_num(keys.grp2 as i64, rng),
            bx = Self::format_num(keys.key_bx as i64, rng),
            add = Self::format_num(keys.key_add as i64, rng),
            ba = Self::format_num(keys.key_ba as i64, rng),
            ba2 = Self::format_num(keys.key_ba2 as i64, rng),
            bs2 = Self::format_num(keys.key_bs2 as i64, rng),
            fbx = fn_bx,
            fba = fn_ba,
            fbs = fn_bs,
            max_u32 = Self::format_num(4294967295i64, rng),
            one = Self::format_num(1i64, rng)
        );
        out.push_str(&tbl_def);

        out.push_str(&format!("local {},{},{},{},{},{};", s_state, t_shadow, d_junk, q_route, f_tmp, var_t));
        
        let fetch_state = rng.range(0x1000, 0x2FFF) as i64;
        let init_val1 = rng.range(10, 1000) as i64;
        let init_val2 = rng.range(1, 1000) as i64;
        
        out.push_str(&format!("{},{},{},{}={},{},{},{};", 
            s_state, t_shadow, d_junk, var_t, 
            Self::format_num(init_val1, rng), 
            Self::format_num(0, rng), 
            Self::format_num(init_val2, rng), 
            Self::obfuscate_num_depth(fetch_state, 1, &keys, rng)
        ));

        out.push_str("while true do ");
        
        out.push_str(&format!("if {}=={} then ", var_t, Self::obfuscate_num_depth(fetch_state, 1, &keys, rng)));
        out.push_str(&format!("if {}>#{} then return end;", var_pc, var_insts));
        out.push_str(&format!("{},{}={}[{}],{}+{};", var_inst, var_pc, var_insts, var_pc, var_pc, Self::obfuscate_num_depth(1, 1, &keys, rng)));
        
        let q_route_expr = format!("{}[{}][{}]({}[{}][{}]({}[{}],{}),{})", 
            keys.tbl_p, Self::format_num(keys.grp1 as i64, rng), Self::format_num(keys.key_ba as i64, rng),
            keys.tbl_p, Self::format_num(keys.grp1 as i64, rng), Self::format_num(keys.key_add as i64, rng),
            var_inst, Self::format_num(1, rng), s_state,
            Self::format_num(num_routes, rng)
        );
        out.push_str(&format!("{}={};", q_route, q_route_expr));
        
        let dispatch_state = rng.range(0x1000, 0x2FFF) as i64;
        out.push_str(&format!("{}={};", var_t, Self::obfuscate_num_depth(dispatch_state, 1, &keys, rng)));
        
        out.push_str("elseif ");
        out.push_str(&format!("{}=={} then ", var_t, Self::obfuscate_num_depth(dispatch_state, 1, &keys, rng)));
        out.push_str(&Self::generate_recursive_tree(
            0,
            num_routes as usize - 1,
            &q_route,
            var_inst,
            var_handlers,
            var_tamper,
            &s_state,
            &d_junk,
            &f_tmp,
            &var_t,
            fetch_state,
            &mut junk_limit,
            &keys,
            rng
        ));
        
        out.push_str("else ");
        out.push_str(&format!("if {} then if {} then {},{}=false,false;{}={};else return {}({},{},{})end else {}={};end ", 
            var_r_flg, var_tail_flg, var_tail_flg, var_r_flg, var_t, Self::obfuscate_num_depth(fetch_state, 1, &keys, rng), var_unpack, var_r_vals, Self::format_num(1, rng), var_r_len, var_t, Self::obfuscate_num_depth(fetch_state, 1, &keys, rng)
        ));

        out.push_str("end ");
        out
    }

    pub fn generate_leaf_node(
        var_inst: &str,
        var_handlers: &str,
        var_tamper: &str,
        s_state: &str,
        d_junk: &str,
        f_tmp: &str,
        var_t: &str,
        _fetch_state: i64,
        keys: &CipherKeys,
        rng: &mut GenRng,
    ) -> String {
        let next_s = rng.range(0, 512) as i64;
        let next_s_obf = Self::obfuscate_num_depth(next_s, 1, keys, rng);
        let else_state = 0i64;
        let state_transition = format!("{}={};", var_t, Self::obfuscate_num_depth(else_state, 1, keys, rng));
        let leaf_type = rng.range(0, 5);
        let mut node = String::new();
        let idx_1 = Self::format_num(1, rng);

        match leaf_type {
            0 => {
                node.push_str(&format!("{}={}+{};{}={}[{}[{}]+{}];{}({});{}={};{}", 
                    d_junk, d_junk, Self::format_num(1, rng), f_tmp, var_handlers, var_inst, idx_1, var_tamper, f_tmp, var_inst, s_state, next_s_obf, state_transition));
            }
            1 => {
                node.push_str(&format!("repeat {}={}[{}[{}]+{}];{}({});{}={};{}break until false;", 
                    f_tmp, var_handlers, var_inst, idx_1, var_tamper, f_tmp, var_inst, s_state, next_s_obf, state_transition));
            }
            2 => {
                node.push_str(&format!("for _={},{} do {}={}[{}[{}]+{}];{}({});end {}={};{}", 
                    Self::format_num(1, rng), Self::format_num(1, rng), f_tmp, var_handlers, var_inst, idx_1, var_tamper, f_tmp, var_inst, s_state, next_s_obf, state_transition));
            }
            3 => {
                node.push_str(&format!("if {}~={} then {}={}[{}[{}]+{}];{}({});{}={};{}end ", 
                    d_junk, Self::format_num(4294967295i64, rng), f_tmp, var_handlers, var_inst, idx_1, var_tamper, f_tmp, var_inst, s_state, next_s_obf, state_transition));
            }
            _ => {
                node.push_str(&format!("{}={}[{}[{}]+{}];{}({});{}={};{}", 
                    f_tmp, var_handlers, var_inst, idx_1, var_tamper, f_tmp, var_inst, s_state, next_s_obf, state_transition));
            }
        }
        node
    }

    pub fn generate_recursive_tree(
        min: usize,
        max: usize,
        q_route: &str,
        var_inst: &str,
        var_handlers: &str,
        var_tamper: &str,
        s_state: &str,
        d_junk: &str,
        f_tmp: &str,
        var_t: &str,
        fetch_state: i64,
        junk_limit: &mut usize,
        keys: &CipherKeys,
        rng: &mut GenRng,
    ) -> String {
        if min == max {
            let real_leaf = Self::generate_leaf_node(var_inst, var_handlers, var_tamper, s_state, d_junk, f_tmp, var_t, fetch_state, keys, rng);
            if *junk_limit > 0 && rng.range(0, 5) == 0 {
                *junk_limit -= 1;
                let junk_leaf = Self::generate_leaf_node(var_inst, var_handlers, var_tamper, s_state, d_junk, f_tmp, var_t, fetch_state, keys, rng);
                let fake_cond = Self::format_num(rng.range(0x1000, 0x2FFF) as i64, rng);
                return format!("if {}=={} then {} else {} end ", d_junk, fake_cond, junk_leaf, real_leaf);
            }
            return real_leaf;
        }

        let mid = (min + max) / 2;
        let mut branch = String::new();
        let direction = rng.range(0, 2) == 0;

        let comp_expr = Self::generate_opaque_predicate(mid as i64, q_route, "<=", keys, rng);

        if direction {
            branch.push_str(&format!("if {} then ", comp_expr));
            branch.push_str(&Self::generate_recursive_tree(min, mid, q_route, var_inst, var_handlers, var_tamper, s_state, d_junk, f_tmp, var_t, fetch_state, junk_limit, keys, rng));
            
            if *junk_limit > 0 && rng.range(0, 4) == 0 {
                *junk_limit -= 1;
                let junk_leaf = Self::generate_leaf_node(var_inst, var_handlers, var_tamper, s_state, d_junk, f_tmp, var_t, fetch_state, keys, rng);
                let fake_cond = Self::format_num(rng.range(0x1000, 0x2FFF) as i64, rng);
                branch.push_str(&format!("elseif {}=={} then {} ", d_junk, fake_cond, junk_leaf));
            }

            branch.push_str("else ");
            branch.push_str(&Self::generate_recursive_tree(mid + 1, max, q_route, var_inst, var_handlers, var_tamper, s_state, d_junk, f_tmp, var_t, fetch_state, junk_limit, keys, rng));
            branch.push_str("end ");
        } else {
            let rev_comp = Self::generate_opaque_predicate(mid as i64, q_route, ">", keys, rng);

            branch.push_str(&format!("if {} then ", rev_comp));
            branch.push_str(&Self::generate_recursive_tree(mid + 1, max, q_route, var_inst, var_handlers, var_tamper, s_state, d_junk, f_tmp, var_t, fetch_state, junk_limit, keys, rng));
            
            if *junk_limit > 0 && rng.range(0, 4) == 0 {
                *junk_limit -= 1;
                let junk_leaf = Self::generate_leaf_node(var_inst, var_handlers, var_tamper, s_state, d_junk, f_tmp, var_t, fetch_state, keys, rng);
                let fake_cond = Self::format_num(rng.range(0x1000, 0x2FFF) as i64, rng);
                branch.push_str(&format!("elseif {}=={} then {} ", d_junk, fake_cond, junk_leaf));
            }

            branch.push_str("else ");
            branch.push_str(&Self::generate_recursive_tree(min, mid, q_route, var_inst, var_handlers, var_tamper, s_state, d_junk, f_tmp, var_t, fetch_state, junk_limit, keys, rng));
            branch.push_str("end ");
        }
        branch
    }
}

struct PayloadReader<'a> { data: &'a [u8], pos: usize }

impl<'a> PayloadReader<'a> {
    fn read_u8(&mut self) -> u8 { let b = self.data[self.pos]; self.pos += 1; b }
    fn read_u32(&mut self) -> u32 { let b = &self.data[self.pos..self.pos+4]; self.pos += 4; u32::from_le_bytes([b[0], b[1], b[2], b[3]]) }
    fn read_u64(&mut self) -> u64 { let b = &self.data[self.pos..self.pos+8]; self.pos += 8; u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]) }
    fn read_bytes(&mut self, len: usize) -> &'a [u8] { let b = &self.data[self.pos..self.pos+len]; self.pos += len; b }
    fn read_string(&mut self) -> &'a [u8] { let len = self.read_u32(); self.read_bytes(len as usize) }
    fn peek_u8(&self) -> u8 { self.data[self.pos] }
}

fn write_string(w: &mut Vec<u8>, s: &[u8]) { w.extend_from_slice(&(s.len() as u32).to_le_bytes()); w.extend_from_slice(s); }

fn scan_used_opcodes(r: &mut PayloadReader, used_ops: &mut HashSet<u8>) {
    let name_len = r.read_u32();
    r.read_bytes(name_len as usize);
    r.read_u32(); r.read_u32(); r.read_u8(); r.read_u8(); r.read_u8(); r.read_u8();
    let inst_count = r.read_u32();
    for _ in 0..inst_count {
        used_ops.insert(r.read_u8());
        r.read_u8(); r.read_u32(); r.read_u32();
    }
    let const_count = r.read_u32();
    for _ in 0..const_count {
        let c_type = r.read_u8();
        match c_type {
            0 => {}
            1 => { r.read_u8(); }
            2 => { r.read_u64(); }
            3 => { let s_len = r.read_u32(); r.read_bytes(s_len as usize); }
            _ => panic!(),
        }
    }
    let p_count = r.read_u32();
    for _ in 0..p_count { scan_used_opcodes(r, used_ops); }
    let l_count = r.read_u32();
    r.read_bytes((l_count * 4) as usize);
    let loc_count = r.read_u32();
    for _ in 0..loc_count { let s_len = r.read_u32(); r.read_bytes(s_len as usize); r.read_u32(); r.read_u32(); }
    let upv_count = r.read_u32();
    for _ in 0..upv_count { let s_len = r.read_u32(); r.read_bytes(s_len as usize); }
}

// Phase 3：全局槽位化上下文（跨所有 chunk 共享，重写时填充，启动期消费）
pub(crate) struct GlobalSlotInfo {
    pub aliases: Vec<u64>,
    pub refcount: u32,
}

pub(crate) struct GlobalSlotCtx {
    pub refcounts: HashMap<Vec<u8>, u32>,   // 预扫描得到的编译期全局引用次数
    pub by_name: HashMap<Vec<u8>, GlobalSlotInfo>, // 槽位化的全局名 → 别名表
    pub used_slots: HashSet<u64>,           // 已分配槽位（48 位，避免与 Lua 小整数混淆）
    pub getglobal_op: u8,
    pub getglobalstr_op: u8,
    pub setglobal_op: u8,
    pub setglobalstr_op: u8,
}

fn alloc_slot(used: &mut HashSet<u64>, rng: &mut StdRng) -> u64 {
    // 槽位限制为 30 位：f64 精确表示，且启动期混淆的 bxor 路径（32 位）不会截断高位
    loop {
        let v = 0x4000_0000 + (rng.random::<u64>() & 0x3FFF_FFFF);
        if used.insert(v) { return v; }
    }
}

fn scan_setglobal_targets(r: &mut PayloadReader, targets: &mut HashSet<Vec<u8>>, setglobal_op: u8) {
    r.read_string();
    r.read_u32(); r.read_u32();
    r.read_u8(); r.read_u8(); r.read_u8(); r.read_u8();
    let inst_count = r.read_u32();
    let mut raw_insts: Vec<(u8, u8, u32, u32)> = Vec::with_capacity(inst_count as usize);
    for _ in 0..inst_count {
        let op = r.read_u8(); let a = r.read_u8(); let b = r.read_u32(); let c = r.read_u32();
        raw_insts.push((op, a, b, c));
    }
    let const_count = r.read_u32();
    let mut local_consts: Vec<Option<Vec<u8>>> = Vec::with_capacity(const_count as usize);
    for _ in 0..const_count {
        let c_type = r.read_u8();
        match c_type {
            0 => local_consts.push(None),
            1 => { r.read_u8(); local_consts.push(None); }
            2 => { r.read_u64(); local_consts.push(None); }
            3 => { local_consts.push(Some(r.read_string().to_vec())); }
            _ => panic!(),
        }
    }
    for (op, _a, b, _c) in &raw_insts {
        if *op == setglobal_op {
            if let Some(Some(s)) = local_consts.get(*b as usize) {
                targets.insert(s.clone());
            }
        }
    }
    let p_count = r.read_u32();
    for _ in 0..p_count { scan_setglobal_targets(r, targets, setglobal_op); }
    let l_count = r.read_u32();
    r.read_bytes((l_count * 4) as usize);
    let loc_count = r.read_u32();
    for _ in 0..loc_count { r.read_string(); r.read_u32(); r.read_u32(); }
    let upv_count = r.read_u32();
    for _ in 0..upv_count { r.read_string(); }
}

fn scan_global_refs(r: &mut PayloadReader, counts: &mut HashMap<Vec<u8>, u32>, global_ops: [u8; 4]) {
    r.read_string();
    r.read_u32(); r.read_u32();
    r.read_u8(); r.read_u8(); r.read_u8(); r.read_u8();
    let inst_count = r.read_u32();
    let mut raw_insts: Vec<(u8, u8, u32, u32)> = Vec::with_capacity(inst_count as usize);
    for _ in 0..inst_count {
        let op = r.read_u8(); let a = r.read_u8(); let b = r.read_u32(); let c = r.read_u32();
        raw_insts.push((op, a, b, c));
    }
    let const_count = r.read_u32();
    let mut local_consts: Vec<Option<Vec<u8>>> = Vec::with_capacity(const_count as usize);
    for _ in 0..const_count {
        let c_type = r.read_u8();
        match c_type {
            0 => local_consts.push(None),
            1 => { r.read_u8(); local_consts.push(None); }
            2 => { r.read_u64(); local_consts.push(None); }
            3 => { local_consts.push(Some(r.read_string().to_vec())); }
            _ => panic!(),
        }
    }
    for (op, _a, b, _c) in &raw_insts {
        if global_ops.contains(op) {
            if let Some(Some(s)) = local_consts.get(*b as usize) {
                *counts.entry(s.clone()).or_insert(0) += 1;
            }
        }
    }
    let p_count = r.read_u32();
    for _ in 0..p_count { scan_global_refs(r, counts, global_ops); }
    let l_count = r.read_u32();
    r.read_bytes((l_count * 4) as usize);
    let loc_count = r.read_u32();
    for _ in 0..loc_count { r.read_string(); r.read_u32(); r.read_u32(); }
    let upv_count = r.read_u32();
    for _ in 0..upv_count { r.read_string(); }
}

/// 常量索引重映射：预扫描阶段用。
///
/// 做三件事：
/// 1. 记录每个常量是否被 `IABx` 之外的路径（RK 编码 `b>=128`）引用 —— 这类**不重映射**，
///    保持 identity 最安全；
/// 2. 为 chunk 生成一条**真实索引 → 物理下标**的随机排列（含假条目占位）；
/// 3. 假条目与真实条目混排，静态无法靠位置或类型分布区分。
fn scan_const_remap_all(r: &mut PayloadReader, rng: &mut StdRng, inverse_opcode_map: &[u8; 90]) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    scan_const_remap_inner(r, rng, inverse_opcode_map, &mut out);
    out
}

fn scan_const_remap_inner(r: &mut PayloadReader, rng: &mut StdRng, inverse_opcode_map: &[u8; 90], out: &mut Vec<Vec<u8>>) {
    r.read_string();
    r.read_u32(); r.read_u32();
    r.read_u8(); r.read_u8(); r.read_u8(); r.read_u8();
    let inst_count = r.read_u32();
    let mut raw_insts: Vec<(u8, u8, u32, u32)> = Vec::with_capacity(inst_count as usize);
    for _ in 0..inst_count {
        let op = r.read_u8(); let a = r.read_u8(); let b = r.read_u32(); let c = r.read_u32();
        raw_insts.push((op, a, b, c));
    }
    let const_count = r.read_u32() as usize;
    for _ in 0..const_count {
        match r.peek_u8() {
            0 => { r.read_u8(); }
            1 => { r.read_u8(); r.read_u8(); }
            2 => { r.read_u8(); r.read_u64(); }
            3 => { r.read_u8(); r.read_string(); }
            _ => panic!(),
        }
    }

    // RK 引用的常量不参与重映射（identity）
    let mut pinned: HashSet<usize> = HashSet::new();
    for (op, _a, b, c) in &raw_insts {
        if let Some(real_op) = OpCode::from_u8(inverse_opcode_map[*op as usize]) {
            if !matches!(real_op.mode(), OpMode::IABx) {
                if real_op.b_mode() == OpArgMask::K && *b >= 128 { pinned.insert((*b - 128) as usize); }
                if real_op.c_mode() == OpArgMask::K && *c >= 128 { pinned.insert((*c - 128) as usize); }
            }
        }
    }

    let mut map: Vec<u8> = Vec::with_capacity(const_count);
    for i in 0..const_count { map.push(i as u8); }
    let free: Vec<usize> = (0..const_count).filter(|i| !pinned.contains(i)).collect();
    let mut slots: Vec<usize> = free.clone();
    for i in (1..slots.len()).rev() {
        slots.swap(i, rng.random_range(0..=i));
    }
    for (orig, phys) in free.iter().zip(slots.iter()) {
        map[*orig] = *phys as u8;
    }
    out.push(map);

    // protos
    let p_count = r.read_u32();
    for _ in 0..p_count { scan_const_remap_inner(r, rng, inverse_opcode_map, out); }
    // debug 段：行数 / 每行(字符串,u32,u32) / upvalue 名 / 最后一个字符串
    let l_count = r.read_u32();
    r.read_bytes((l_count * 4) as usize);
    let loc_count = r.read_u32();
    for _ in 0..loc_count { r.read_string(); r.read_u32(); r.read_u32(); }
    let upv_count = r.read_u32();
    for _ in 0..upv_count { r.read_string(); }
}

/// 列语义位置随机（IB1 §5）。
///
/// 指令的四段物理布局原本固定为 `op(4B) a(1B) b(4B) c(4B)`，
/// 谁是哪一列一读便知。这里让**每个 chunk 各自**持有一个 4 元素排列 `perm`，
/// `perm[k]` 表示「第 k 个落盘的段是语义上的哪一列」（0=op 1=a 2=b 3=c）。
///
/// perm 不写进产物：它体现在字节的**实际位置**上，由 `wrap_entry` 里
/// 一段生成的解码逻辑按同一顺序切分。静态看产物只有一堆字节，
/// 没有哪一列有固定偏移。
#[derive(Clone, Copy)]
struct ColPerm([u8; 4]);

impl ColPerm {
    /// 随机排列四个列。用 Fisher-Yates，全 24 种等概率。
    fn random(rng: &mut StdRng) -> Self {
        let mut p = [0u8, 1, 2, 3];
        for i in (1..4).rev() {
            p.swap(i, rng.random_range(0..=i));
        }
        // p[k] = 第 k 个落盘位置放哪一列；同时算出 inverse 供写入用
        ColPerm(p)
    }

    /// 把 (op, a, b, c) 按 perm 顺序序列化成 13 字节。
    fn pack(&self, op: u32, a: u8, b: u32, c: u32) -> [u8; 13] {
        let mut out = [0u8; 13];
        let mut at = 0usize;
        for slot in 0..4 {
            match self.0[slot] {
                0 => { out[at..at + 4].copy_from_slice(&op.to_le_bytes()); at += 4; }
                1 => { out[at] = a; at += 1; }
                2 => { out[at..at + 4].copy_from_slice(&b.to_le_bytes()); at += 4; }
                _ => { out[at..at + 4].copy_from_slice(&c.to_le_bytes()); at += 4; }
            }
        }
        debug_assert_eq!(at, 13);
        out
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 字节码层控制流：死代码块插入（方案 A）
//
// 设计原则（用户 2026-11-18 明确要求）：
//   **死块必须和真实代码一样，不能一眼看出不会执行。**
//
// 具体做法：
//   1. 死块内容**复制自本 chunk 的真实指令**，只改寄存器号（+偏移避开活跃区间），
//      不凭空编造。这样指令类型分布、操作数形态、常量引用方式与真代码同源。
//   2. 死块**不以 JMP 收尾**。真实代码里极少有「块尾一条无条件 JMP」这种形态，
//      那是教科书式的死块特征。改为：死块执行时会自然递进到下一条真指令
//      （物理相邻），因此**根本不需要跳回**。
//   3. 死块里可以包含会改 pc 的指令，但**目标仍在死块内部**，不会逃逸。
//   4. 整个死块通过「把前一条指令的跳转目标绕过它」来隔离 —— 即
//      在插入点前若存在跳转，把它的目标改成跳过死块；其余流程自然不经过。
//
// 关键约束：FORPREP..FORLOOP 区间内禁止插入（循环体必须物理连续）。
// ─────────────────────────────────────────────────────────────────────────────

/// 识别循环体区间 [start, end]，这些位置不允许插入死块。
/// Lua 的 for 循环编译成 FORPREP(跳转到 FORLOOP) ... FORLOOP(跳回体首)。
fn find_loop_ranges(insts: &[(u8, u8, u32, u32)], inv: &[u8; 90]) -> Vec<(usize, usize)> {
    const FORPREP: u8 = 32;
    const FORLOOP: u8 = 31;
    const TFORPREP: u8 = 48;
    const TFORLOOP: u8 = 33;

    let mut ranges = Vec::new();
    for (i, (op, _a, b, _c)) in insts.iter().enumerate() {
        let real = inv[*op as usize];
        // FORPREP 的 C 是「跳过循环体到 FORLOOP」的偏移
        // FORPREP(32) 跳过循环体到 FORLOOP(31)；偏移在 **B 字段**（signed）。
        if real == FORPREP {
            let off = *b as i32 as i64;
            let target = i as i64 + 1 + off;
            if target >= 0 && (target as usize) < insts.len() {
                ranges.push((i, target as usize));
            }
        }
        // TFORPREP(48) 跳到 TFORLOOP(33)，同样在 B
        if real == TFORPREP {
            let off = *b as i32 as i64;
            let target = i as i64 + 1 + off;
            if target >= 0 && (target as usize) < insts.len() {
                ranges.push((i, target as usize));
            }
        }
        let _ = (FORLOOP, TFORLOOP);
    }
    ranges
}

/// 某个位置是否落在任一循环区间内（含边界）。
fn in_loop_range(ranges: &[(usize, usize)], pos: usize) -> bool {
    ranges.iter().any(|(s, e)| pos >= *s && pos <= *e)
}

/// 找一个合法的死块插入点。
///
/// **死块能成立的前提**：它前面的指令必须保证执行不会「流进」死块。
/// 只认两种位置：
///   - 前一条是 JMP（无条件跳转，永远不递进）
///   - 前一条是 RETURN / RETURN0 / RETURN1（函数已退出）
///
/// 死块**不需要 JMP 收尾**：它物理后面接的是原下一条真指令，
/// 顺序执行「看起来」会自然流下去，这是最像真代码的形态。
/// 但它其实永远到不了 —— 唯一入口（前一条）已经切断了。
fn find_dead_slots(insts: &[(u8, u8, u32, u32)], inv: &[u8; 90], loops: &[(usize, usize)]) -> Vec<usize> {
    let mut slots = Vec::new();
    for i in 1..insts.len() {
        // 插入点 i 表示「插在 i-1 与 i 之间」
        let real = inv[insts[i - 1].0 as usize];
        // 只认 RETURN 家族（30=RETURN 85/86/87=RETURN0/1/2）与 TAILCALL(29)。
        // 这两类指令执行后函数已经退出，紧随其后的字节永远不会被走到。
        //
        // **JMP 不能用作插入点**：实测本 chunk 里的 JMP 多为 `C=-1`（u32 下溢），
        // 那是 repeat/until 的自循环回边，落点就在 JMP 自己身上；
        // 在它后面插死块会打乱回边结构。
        if matches!(real, 29 | 30 | 85 | 86 | 87) && !in_loop_range(loops, i - 1) && !in_loop_range(loops, i) {
            slots.push(i);
        }
    }
    slots
}

/// 从真实指令构造一个「像真代码」的死块。
///
/// 用户要求：**必须和真实运行的代码一样，不能一眼看出不会执行。**
/// 因此：
///   1. 指令从本 chunk 真实指令里复制，只改寄存器号（+shift 避开活跃区间）
///   2. 指令类型限定为纯数据流（MOVE/LOADBOOL/LOADK/算术），不含任何跳转
///   3. 让块内后一条指令引用前一条的产物，形成真实数据依赖链
///   4. **不加 JMP 收尾** —— 死块末尾自然衔接下一条真指令
fn build_dead_block(
    src: &[(u8, u8, u32, u32)],
    inv: &[u8; 90],
    rng: &mut StdRng,
    len: usize,
    base_reg: u8,
) -> Vec<(u8, u8, u32, u32)> {
    // 只收**绝对不改 pc** 的指令。
    // 特别注意 LOADBOOL(2)：C 非零时会 pc+1 跳过下一条，必须排除。
    // 也排除 CONCAT(21) 之外任何可能触发的 meta 方法调用链（保持纯算术/装载）。
    let safe: Vec<&(u8, u8, u32, u32)> = src.iter().filter(|(op, _a, _b, c)| {
        let real = inv[*op as usize];
        match real {
            // MOVE / LOADK / 算术运算：不碰 pc
            0 | 3 | 12..=20 => true,
            // LOADBOOL 仅在 C==0 时才不跳
            2 => *c == 0,
            _ => false,
        }
    }).collect();
    if safe.is_empty() { return Vec::new(); }

    let mut out = Vec::with_capacity(len);
    let mut produced: Vec<u8> = Vec::new();
    for step in 0..len {
        let (op, a, b, c) = *safe[rng.random_range(0..safe.len())];
        let real = inv[op as usize];
        // 死块只使用 [base_reg, base_reg+7] 这个小窗口，且**不复用任何原寄存器编号**。
        // 该窗口取在 maxstack 之上，正常执行永远不会碰，死块真被执行也不会污染活跃数据。
        let na = base_reg + (a % 8);
        let mut nb = if b < 128 { (base_reg + (b as u8 % 8)) as u32 } else { b };
        let mut nc = if c < 128 { (base_reg + (c as u8 % 8)) as u32 } else { c };
        // 双保险：LOADBOOL 的 C 必须为 0，否则它会 pc+1 跳出死块
        if real == 2 { nc = 0; }
        // 让 B 引用块内前驱产物：真实的「算完再用」链
        if !produced.is_empty() && matches!(real, 12..=19) && rng.random_range(0..2) == 0 {
            nb = produced[rng.random_range(0..produced.len())] as u32;
        }
        // 死块内第一条指令强制用 LOADK 打底：把窗口寄存器填成数字，
        // 后续算术指令无论引用哪个窗口槽位都不会读到 nil。
        // 这一步是「死块能被安全执行」的前提 —— 即使它真被执行也不崩。
        if step == 0 && real != 3 {
            // 3 = LOADK
            let any_loadk = src.iter().find(|(o, ..)| inv[*o as usize] == 3).copied();
            if let Some((lk_op, _la, lb, lc)) = any_loadk {
                // 把窗口内 8 个槽位都打底，代价只有 1 条指令（复用原常量）
                out.push((lk_op, na, lb, lc));
            }
        }
        if matches!(real, 0 | 3 | 12..=20) { produced.push(na); }
        out.push((op, na, nb, nc));
    }
    out
}

fn rewrite_chunk(r: &mut PayloadReader, w: &mut Vec<u8>, strings: &mut Vec<Vec<u8>>, numbers: &mut Vec<u64>, mapped_opcodes: &[Vec<u32>; 90], builtin_map: &[Vec<u32>], setglobal_targets: &HashSet<Vec<u8>>, global_ctx: &mut GlobalSlotCtx, inverse_opcode_map: &[u8; 90], slot_perm: &[usize], rng: &mut StdRng, remaps: &[Vec<u8>], chunk_cursor: &mut usize, perms: &mut Vec<[u8; 4]>) {
    let remap: &[u8] = {
        let m = remaps.get(*chunk_cursor).map(|v| v.as_slice()).unwrap_or(&[]);
        *chunk_cursor += 1;
        m
    };
    write_string(w, r.read_string());
    w.extend_from_slice(&r.read_u32().to_le_bytes().to_vec()); w.extend_from_slice(&r.read_u32().to_le_bytes().to_vec());
    w.push(r.read_u8()); w.push(r.read_u8()); w.push(r.read_u8()); w.push(r.read_u8());
    // 头部四字节依次是 nups / numparams / is_vararg / maxstack，第 4 个是 maxstack
    let maxstack = r.data[r.pos - 1];
    // 本 chunk 的列序排列（IB1 §5）：每个 chunk 独立掷骰，解码侧按同一顺序切分。
    let colperm = ColPerm::random(rng);
    perms.push(colperm.0);
    let inst_count = r.read_u32();
    let mut raw_insts: Vec<(u8, u8, u32, u32)> = Vec::with_capacity(inst_count as usize);
    for _ in 0..inst_count {
        let op = r.read_u8(); let a = r.read_u8(); let b = r.read_u32(); let c = r.read_u32();
        raw_insts.push((op, a, b, c));
    }
    let const_count = r.read_u32();
    let mut local_consts: Vec<(u8, Vec<u8>)> = Vec::with_capacity(const_count as usize);
    for _ in 0..const_count {
        let c_type = r.read_u8();
        match c_type {
            0 => local_consts.push((0, Vec::new())),
            1 => { let b = r.read_u8(); local_consts.push((1, vec![b])); }
            2 => { let n = r.read_u64(); local_consts.push((2, n.to_le_bytes().to_vec())); }
            3 => { let s = r.read_string().to_vec(); local_consts.push((3, s)); }
            _ => panic!(),
        }
    }

    let global_ops = [global_ctx.getglobal_op, global_ctx.getglobalstr_op, global_ctx.setglobal_op, global_ctx.setglobalstr_op];

    const BITRK: u32 = 128;
    let mut referenced_elsewhere: HashSet<usize> = HashSet::new();
    for (op, _a, b, c) in &raw_insts {
        if global_ops.contains(op) { continue; }
        if let Some(real_op) = OpCode::from_u8(inverse_opcode_map[*op as usize]) {
            let is_bx = matches!(real_op.mode(), OpMode::IABx);
            if is_bx {
                if real_op.b_mode() == OpArgMask::K && (*b as usize) < local_consts.len() {
                    referenced_elsewhere.insert(*b as usize);
                }
            } else {
                if real_op.b_mode() == OpArgMask::K && *b >= BITRK {
                    referenced_elsewhere.insert((*b - BITRK) as usize);
                }
                if real_op.c_mode() == OpArgMask::K && *c >= BITRK {
                    referenced_elsewhere.insert((*c - BITRK) as usize);
                }
            }
        }
    }

    let mut builtin_rewrite: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
    let mut omit_const: HashSet<usize> = HashSet::new();
    for (idx, (ctype, bytes)) in local_consts.iter().enumerate() {
        if *ctype == 3 {
            if let Some(slot) = crate::VM::Opcodes::builtins::BUILTIN_NAMES.iter().position(|n| n.as_bytes() == bytes.as_slice()) {
                if !setglobal_targets.contains(bytes) {
                    builtin_rewrite.insert(idx, slot);
                    if !referenced_elsewhere.contains(&idx) {
                        omit_const.insert(idx);
                    }
                }
            }
        }
    }

    // Phase 3：全局槽位化——仅被全局读/写指令引用的字符串常量（且非 builtin 改写）槽位化为数字槽位。
    // 编译期引用计数（预扫描）≥3 的"热"全局分配 2~3 个别名槽位，每次引用随机选取别名，
    // 破解者无法按槽位编号做频次分析。别名以普通 u64 数字常量进 numbers 池（48 位，超出 Lua 小整数范围）。
    let mut global_alias: HashMap<usize, Vec<u64>> = HashMap::new();
    for (idx, (ctype, bytes)) in local_consts.iter().enumerate() {
        if *ctype != 3 { continue; }
        if referenced_elsewhere.contains(&idx) { continue; }
        if builtin_rewrite.contains_key(&idx) { continue; }
        let used_by_global = raw_insts.iter().any(|(op, _a, b, _c)| global_ops.contains(op) && *b as usize == idx);
        if !used_by_global { continue; }
        let name = bytes.clone();
        let refcount = global_ctx.refcounts.get(name.as_slice()).copied().unwrap_or(1);
        let alias_count = if refcount >= 3 { 2 + (refcount % 2) as usize } else { 1 };
        let entry = global_ctx.by_name.entry(name).or_insert_with(|| GlobalSlotInfo { aliases: Vec::new(), refcount });
        while entry.aliases.len() < alias_count {
            entry.aliases.push(alloc_slot(&mut global_ctx.used_slots, rng));
        }
        global_alias.insert(idx, entry.aliases.clone());
        omit_const.insert(idx);
    }
    let mut alias_const_idx: HashMap<u64, u32> = HashMap::new(); // 别名 → 本 chunk 内追加的数字常量索引

    // ── 死代码块插入（方案 A）──────────────────────────────────────────────
    // 在「前一条是 JMP/RETURN」的位置插入死块，并把跨过插入点的所有跳转偏移 +delta。
    // 死块内容复制自本 chunk 真实指令，不加 JMP 收尾，形态与真代码同源。
    let loops = find_loop_ranges(&raw_insts, inverse_opcode_map);
    let dead_slots = find_dead_slots(&raw_insts, inverse_opcode_map, &loops);
    // 抽样：目标死块体积约占总指令数的 9%（块长 3~6，均值 4.5）。
    //   want = inst_count/50 → 4.5*want/inst_count ≈ 9%
    // 小 chunk（<12 条）不插：占比过大会让体积增长不划算；
    // 上限 8 个，避免大 chunk 体积失控。
    let want = if inst_count < 12 { 0 } else { ((inst_count as usize) / 50).clamp(1, 8) };
    let mut chosen: Vec<usize> = Vec::new();
    if !dead_slots.is_empty() && want > 0 {
        let mut pool = dead_slots.clone();
        for i in (1..pool.len()).rev() { let j = rng.random_range(0..=i); pool.swap(i, j); }
        chosen = pool.into_iter().take(want.min(dead_slots.len())).collect();
        chosen.sort_unstable();
    }
    // 每个插入点 -> (死块指令, 死块长度)
    let mut dead_blocks: HashMap<usize, Vec<(u8, u8, u32, u32)>> = HashMap::new();
    for &slot in &chosen {
        let blen = rng.random_range(3..=6);
        // 死块寄存器窗口放在 maxstack 之上，绝不与活跃槽位重叠
        let base = maxstack.saturating_add(8);
        let blk = build_dead_block(&raw_insts, inverse_opcode_map, rng, blen, base);
        if !blk.is_empty() {
            dead_blocks.insert(slot, blk);
        }
    }
    // 插入点 -> 该点之前累计增加了多少条指令
    let mut delta_at: Vec<(usize, usize)> = Vec::new();
    {
        let mut acc = 0usize;
        for &slot in &chosen {
            if let Some(b) = dead_blocks.get(&slot) { acc += b.len(); delta_at.push((slot, acc)); }
        }
    }
    let delta_for = |pos: usize| -> usize {
        // 位置 pos 之后（含 pos 边界）累计的 delta
        let mut d = 0usize;
        for &(slot, acc) in &delta_at { if slot <= pos { d = acc; } }
        d
    };

    // 修正跨过插入点的跳转：先把 raw_insts 里会改 pc 的指令 C/B 字段按新布局重算。
    // 相对偏移的语义是「从下一条指令再走 C」，插入点若落在 (i, i+C] 之间就要补 delta。
    let mut raw_insts = raw_insts;
    if !dead_blocks.is_empty() {
        const JMP: u8 = 22;
        for i in 0..raw_insts.len() {
            let real = inverse_opcode_map[raw_insts[i].0 as usize];
            let (op, a, b, c) = raw_insts[i];
            match real {
                // 会改 pc 且带偏移的指令。**偏移一律在 B 字段**（raw_inst(3)），
                // 这一点已对照 Opcodes/control_flow.rs 逐条核实：
                //   22=JMP  31=FORLOOP  32=FORPREP  33=TFORLOOP
                //   48=TFORPREP  81=JMPIF  82=JMPIFNOT  83=JMPEQ  84=JMPNE
                // B 是 u32，负偏移用补码（-1 == 4294967295）。
                22 | 31 | 32 | 33 | 48 | 81 | 82 | 83 | 84 => {
                    let b_signed = b as i32 as i64;
                    // VM 里是 pc = pc + B，而此时 pc 已自增，故落点 = i + 1 + B
                    let land = i as i64 + 1 + b_signed;
                    if land > i as i64 {
                        let hi = land.min(raw_insts.len() as i64).max(0) as usize;
                        let extra = delta_for(hi) - delta_for(i);
                        raw_insts[i] = (op, a, (b_signed + extra as i64) as i32 as u32, c);
                    } else if land < i as i64 {
                        let lo = land.max(0) as usize;
                        let extra = delta_for(i) - delta_for(lo);
                        raw_insts[i] = (op, a, (b_signed - extra as i64) as i32 as u32, c);
                    }
                }
                _ => {}
            }
        }
    }

    let total_inst = raw_insts.len() + dead_blocks.values().map(|v| v.len()).sum::<usize>();
    w.extend_from_slice(&(total_inst as u32).to_le_bytes());
    for (idx, (op, a, b, c)) in raw_insts.iter().enumerate() {
        // 到达插入点时，先把死块写出去。
        // 死块里的指令沿用同样的 opcode 映射与常量重映射路径，
        // 所以它与真指令在任何静态特征上完全一致。
        if let Some(blk) = dead_blocks.get(&idx) {
            for (dop, da, db, dc) in blk {
                let mapped_vals = mapped_opcodes.get(*dop as usize).map(|v| v.as_slice()).unwrap_or(&[]);
                let sel = if !mapped_vals.is_empty() { mapped_vals[rng.random_range(0..mapped_vals.len())] } else { *dop as u32 };
                let db_out = if let Some(real_op) = OpCode::from_u8(inverse_opcode_map[*dop as usize]) {
                    if matches!(real_op.mode(), OpMode::IABx) && real_op.b_mode() == OpArgMask::K && (*db as usize) < remap.len() {
                        remap[*db as usize] as u32
                    } else { *db }
                } else { *db };
                w.extend_from_slice(&colperm.pack(sel, *da, db_out, *dc));
            }
        }
        let (op, a, b, c) = (op, a, b, c);
        if global_ops.contains(op) {
            if let Some(aliases) = global_alias.get(&(*b as usize)) {
                let alias = aliases[rng.random_range(0..aliases.len())];
                // 注意：VM 的数字常量池以 IEEE754 双精度位模式存储（不是 u64 整数），
                // 槽位是 48 位整数，可被 f64 精确表示，这里存 f64 比特以便解码后密钥一致
                let new_idx = *alias_const_idx.entry(alias).or_insert_with(|| {
                    local_consts.push((2, (alias as f64).to_le_bytes().to_vec()));
                    (local_consts.len() - 1) as u32
                });
                let is_get = *op == global_ctx.getglobal_op || *op == global_ctx.getglobalstr_op;
                let base = crate::VM::Opcodes::builtins::GLOBAL_SLOT_OP_BASE + if is_get { 0 } else { 1 };
                let vals = builtin_map.get(base).map(|v| v.as_slice()).unwrap_or(&[]);
                let selected_op = if !vals.is_empty() { vals[rng.random_range(0..vals.len())] } else { base as u32 };
                w.extend_from_slice(&colperm.pack(selected_op, *a, new_idx, 0));
                continue;
            }
        }
        if *op == global_ctx.getglobal_op || *op == global_ctx.getglobalstr_op {
            if let Some(slot) = builtin_rewrite.get(&(*b as usize)) {
                let op_index = crate::VM::Opcodes::builtins::BUILTIN_OP_BASE + slot_perm[*slot];
                let mapped_vals = builtin_map.get(op_index).map(|v| v.as_slice()).unwrap_or(&[]);
                let selected_op = if !mapped_vals.is_empty() { mapped_vals[rng.random_range(0..mapped_vals.len())] } else { op_index as u32 };
                w.extend_from_slice(&colperm.pack(selected_op, *a, 0, 0));
                continue;
            }
        }
        let mapped_vals = mapped_opcodes.get(*op as usize).map(|v| v.as_slice()).unwrap_or(&[]);
        let selected_op = if !mapped_vals.is_empty() { mapped_vals[rng.random_range(0..mapped_vals.len())] } else { *op as u32 };
        // IABx 模式的常量引用走重映射（RK 编码的 b>=128 / c>=128 保持原样）
        let mut b_out = *b;
        if let Some(real_op) = OpCode::from_u8(inverse_opcode_map[*op as usize]) {
            if matches!(real_op.mode(), OpMode::IABx)
                && real_op.b_mode() == OpArgMask::K
                && (*b as usize) < remap.len()
            {
                b_out = remap[*b as usize] as u32;
            }
        }
        w.extend_from_slice(&colperm.pack(selected_op, *a, b_out, *c));
    }

    // 常量表按 remap 重排：物理槽位 p 放的是「原始索引 = map 的逆[p]」那条常量。
    // omit（被 builtin/global 槽位化吃掉）的槽位一律写成类型 0 的占位 —— 与真实空常量同形，
    // 静态无法靠「类型 0 的分布」反推哪些位置是假的。
    // 幽灵条目：物理槽位比真实常量多出 ghost_n 个，全部填「与本 chunk 真条目统计形状一致」
    // 的假数据（数字条目就从本 chunk 已用数字里挑一个非零值换低位，字符串条目就用真字符串）。
    // 这些槽位没有任何指令引用，但和真条目在类型/池引用形态上完全同源，
    // 静态无法靠「类型分布 / 池下标范围」把它们筛掉。
    let ghost_n = if local_consts.is_empty() { 0 } else { rng.random_range(2..=5) };
    let num_src: Vec<u64> = local_consts.iter().filter(|(t, _)| *t == 2)
        .map(|(_, b)| u64::from_le_bytes(b.as_slice().try_into().unwrap())).collect();
    let str_src: Vec<Vec<u8>> = local_consts.iter().filter(|(t, _)| *t == 3)
        .map(|(_, b)| b.clone()).collect();
    let mut ghosts: Vec<(u8, Vec<u8>, Option<u32>, Option<Vec<u8>>)> = Vec::with_capacity(ghost_n);
    for i in 0..ghost_n {
        // 假条目按真条目里出现最多的类型来造，保证类型分布不被拉开
        let pick_num = if num_src.is_empty() { false }
            else if str_src.is_empty() { true }
            else { rng.random_range(0..2) == 0 };
        if pick_num {
            let base = num_src[rng.random_range(0..num_src.len())];
            // 只动低位，保持数值量级/位模式形态与真条目一致
            let v = base ^ ((rng.random_range(1..=0xFFu64)) << 8);
            ghosts.push((2, v.to_le_bytes().to_vec(), None, None));
        } else {
            let base = str_src[rng.random_range(0..str_src.len())].clone();
            // 同位追加一个字符：长度量级一致，但内容是新字符串，不会撞上真条目
            let mut nb = base;
            nb.push(b'a' + rng.random_range(0..26) as u8);
            ghosts.push((3, nb.clone(), None, Some(nb)));
        }
        let _ = i;
    }
    let total_slots = local_consts.len() + ghosts.len();

    let const_count = total_slots as u32;
    w.extend_from_slice(&const_count.to_le_bytes());
    // remap 只覆盖「指令循环开始前就存在的」常量；循环中为全局槽位追加的别名常量
    // 永远排在 remap.len() 之后并保持原位（identity）。
    // 否则它们会被 inverse_remap 的默认值 0 吞掉，常量表里根本不出现 → 全局槽位取到错值。
    //
    // 幽灵槽位追加在全部真实槽位之后，但它们的位置本身不泄露信息 ——
    // 因为真实条目已经按 remap 随机打散过了。
    let mut inverse_remap: Vec<Option<usize>> = vec![None; total_slots];
    for (orig, phys) in remap.iter().enumerate() {
        inverse_remap[*phys as usize] = Some(orig);
    }
    for i in remap.len()..local_consts.len() {
        inverse_remap[i] = Some(i);
    }
    for phys in 0..total_slots {
        let idx = match inverse_remap[phys] {
            Some(i) => i,
            None => {
                // 幽灵槽位
                let g = &ghosts[phys - local_consts.len()];
                w.push(g.0);
                match g.0 {
                    2 => {
                        let n = u64::from_le_bytes(g.1.as_slice().try_into().unwrap());
                        let pos = numbers.iter().position(|&x| x == n).unwrap_or_else(|| { numbers.push(n); numbers.len() - 1 });
                        w.extend_from_slice(&(pos as u32).to_le_bytes());
                    }
                    _ => {
                        let sb = g.3.as_ref().unwrap();
                        let pos = strings.iter().position(|x| x == sb).unwrap_or_else(|| { strings.push(sb.clone()); strings.len() - 1 });
                        w.extend_from_slice(&(pos as u32).to_le_bytes());
                    }
                }
                continue;
            }
        };
        let (c_type, bytes) = &local_consts[idx];
        if omit_const.contains(&idx) {
            w.push(0);
            continue;
        }
        w.push(*c_type);
        match c_type {
            0 => {}
            1 => w.push(bytes[0]),
            2 => {
                let n = u64::from_le_bytes(bytes.as_slice().try_into().unwrap());
                let pos = numbers.iter().position(|&x| x == n).unwrap_or_else(|| { numbers.push(n); numbers.len() - 1 });
                w.extend_from_slice(&(pos as u32).to_le_bytes());
            }
            3 => {
                let pos = strings.iter().position(|x| x == bytes).unwrap_or_else(|| { strings.push(bytes.clone()); strings.len() - 1 });
                w.extend_from_slice(&(pos as u32).to_le_bytes());
            }
            _ => panic!(),
        }
    }

    let p_count = r.read_u32();
    w.extend_from_slice(&p_count.to_le_bytes());
    for _ in 0..p_count { rewrite_chunk(r, w, strings, numbers, mapped_opcodes, builtin_map, setglobal_targets, global_ctx, inverse_opcode_map, slot_perm, rng, remaps, chunk_cursor, perms); }
    let l_count = r.read_u32();
    w.extend_from_slice(&l_count.to_le_bytes());
    r.read_bytes((l_count * 4) as usize);
    let loc_count = r.read_u32();
    w.extend_from_slice(&loc_count.to_le_bytes());
    for _ in 0..loc_count { write_string(w, r.read_string()); w.extend_from_slice(&r.read_u32().to_le_bytes()); w.extend_from_slice(&r.read_u32().to_le_bytes()); }
    let upv_count = r.read_u32();
    w.extend_from_slice(&upv_count.to_le_bytes());
    for _ in 0..upv_count { write_string(w, r.read_string()); }
}

pub struct Generator { ctx: VmContext }

pub struct GenRng { used: HashSet<String> }

impl GenRng {
    pub fn new(_seed: u64) -> Self { Self { used: HashSet::new() } }
    pub fn next(&mut self) -> u32 { rng().random::<u32>() }
    pub fn range(&mut self, min: usize, max: usize) -> usize { rng().random_range(min..max) }
    pub fn range64(&mut self, min: i64, max: i64) -> i64 { rng().random_range(min..max) }
    pub fn name(&mut self) -> String {
        let chars: Vec<char> = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ".chars().collect();
        let keywords = ["and", "break", "do", "else", "elseif", "end", "false", "for", "function", "if", "in", "local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while"];
        loop {
            let len = self.range(7, 14);
            let s: String = (0..len).map(|_| chars[self.range(0, chars.len())]).collect();
            if !self.used.contains(&s) && !keywords.contains(&s.as_str()) {
                self.used.insert(s.clone());
                crate::VM::Names::register(&s);
                if std::env::var("KRYX_DEBUG_NAMES").is_ok() {
                    eprintln!("[names] gen {:?}", s);
                }
                return s;
            }
        }
    }
    pub fn shuffle<T>(&mut self, slice: &mut [T]) {
        let mut r = rng();
        for i in (1..slice.len()).rev() { slice.swap(i, r.random_range(0..=i)); }
    }
    pub fn format_num(&mut self, val: i64) -> String {
        match self.range(0, 3) {
            0 => { if val < 0 { format!("-0x{:x}", val.unsigned_abs()) } else { format!("0x{:x}", val) } }
            1 => val.to_string(),
            _ => { let lit = crate::VM::numlit::random_binary_literal(val.unsigned_abs()); if val < 0 { format!("-{lit}") } else { lit } }
        }
    }
    pub fn obfuscate_num(&mut self, val: i64, depth: usize, keys: &CipherKeys) -> String {
        if depth == 0 { return self.format_num(val); }
        let style = self.range(0, 10);
        if style < 4 {
            let huge = crate::VM::cf_wrap::big_num(self);
            format!("({}-{})", self.obfuscate_num(val.wrapping_add(huge), depth - 1, keys), self.obfuscate_num(huge, depth - 1, keys))
        } else if style < 7 {
            let mask = crate::VM::cf_wrap::big_num(self);
            format!("{}[{}][{}]({},{})", keys.tbl_p, self.format_num(keys.grp1 as i64), self.format_num(keys.key_bx as i64), self.obfuscate_num(val ^ mask, depth - 1, keys), self.obfuscate_num(mask, depth - 1, keys))
        } else {
            let mask = crate::VM::cf_wrap::big_num(self);
            format!("{}[{}][{}]({},{})", keys.tbl_p, self.format_num(keys.grp1 as i64), self.format_num(keys.key_add as i64), self.obfuscate_num(val.wrapping_sub(mask), depth - 1, keys), self.obfuscate_num(mask, depth - 1, keys))
        }
    }
}

fn build_opcode_tree(handlers: &[(u32, String)], min_idx: usize, max_idx: usize, var_op: &str, keys: &CipherKeys, rng: &mut GenRng) -> String {
    if min_idx == max_idx { return handlers[min_idx].1.clone(); }
    let mid = (min_idx + max_idx) / 2;
    let left = build_opcode_tree(handlers, min_idx, mid, var_op, keys, rng);
    let right = build_opcode_tree(handlers, mid + 1, max_idx, var_op, keys, rng);
    let direction = rng.range(0, 2) == 0;
    if direction {
        let cond = ControlFlowBuilder::generate_opaque_predicate(handlers[mid].0 as i64, var_op, "<=", keys, rng);
        format!("if {} then {} else {} end ", cond, left, right)
    } else {
        let cond = ControlFlowBuilder::generate_opaque_predicate(handlers[mid].0 as i64, var_op, ">", keys, rng);
        format!("if {} then {} else {} end ", cond, right, left)
    }
}


mod impl_generator;
mod data_fields;
// pub：`decoder.rs` / `stub_generator.rs` 生成 isNative 判定代码时也要用
// 这里的 `escaped_literal_q`，把 `"lo".."adstring"`、`"de".."bug"` 这类
// 敏感词字面量渲染成与报错改写同款的多转义混用形态。
pub mod entry_wrap;
