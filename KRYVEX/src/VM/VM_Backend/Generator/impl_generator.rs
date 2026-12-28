// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
use super::*;
use crate::VM::VM_Backend::RollingCrypt::RollingConfig;
use crate::VM::VM_Backend::CustomVarint;
use crate::VM::VM_Backend::StateScheduler;
use crate::VM::VM_Backend::EnvGate;
use crate::VM::VM_Backend::Fusion;
use crate::VM::VM_Backend::Kisa;
// 常量惰性解密缓存上限：达到后整体清空明文缓存，强制下次重新解密（Phase 1 需求）
const CONST_CACHE_LIMIT: i64=32;
impl Generator {
pub fn new(ctx: VmContext) -> Self { Self { ctx } }
pub fn build_with_gate(&self, payload: &[u8], pcall_fail: bool) -> String {
self.build_internal(payload, pcall_fail, false).0
}
pub fn build_split_vm(&self, payload: &[u8], pcall_fail: bool) -> (String, Vec<u8>) {
self.build_internal(payload, pcall_fail, true)
}
fn build_internal(&self, payload: &[u8], pcall_fail: bool, external: bool) -> (String, Vec<u8>) {
let mut rng=GenRng::new(self.ctx.seed);
let ticket_a=rng.range(100_000, 900_000) as u32;
let ticket_b=rng.range(100_000, 900_000) as u32;
let boot_payload=EnvGate::compile_detection(ticket_a, ticket_b, &self.ctx);
let var_l=rng.name();
let key_seed_var=rng.name();
let mut used_ops=HashSet::new();
for data in [payload, boot_payload.as_slice()] { let mut scan_reader=PayloadReader { data, pos: 0 }; scan_used_opcodes(&mut scan_reader, &mut used_ops); }
let mut setglobal_targets: HashSet<Vec<u8>>=HashSet::new();
let setglobal_op=self.ctx.opcode_map[7];
let getglobal_op=self.ctx.opcode_map[5];
let getglobalstr_op=self.ctx.opcode_map[56];
let mut inverse_opcode_map=[0u8; 90];
for i in 0..90 { inverse_opcode_map[self.ctx.opcode_map[i] as usize]=i as u8; }
let builtin_slot_perm=Opcodes::builtins::slot_permutation(self.ctx.seed);
for data in [payload, boot_payload.as_slice()] { let mut sg_reader=PayloadReader { data, pos: 0 }; scan_setglobal_targets(&mut sg_reader, &mut setglobal_targets, setglobal_op); }
let setglobalstr_op=self.ctx.opcode_map[57];
let mut global_refcounts: std::collections::HashMap<Vec<u8>, u32>=std::collections::HashMap::new();
for data in [payload, boot_payload.as_slice()] { let mut gr_reader=PayloadReader { data, pos: 0 }; scan_global_refs(&mut gr_reader, &mut global_refcounts, [getglobal_op, getglobalstr_op, setglobal_op, setglobalstr_op]); }
let mut global_ctx=GlobalSlotCtx { refcounts: global_refcounts, by_name: std::collections::HashMap::new(), used_slots: std::collections::HashSet::new(), getglobal_op, getglobalstr_op, setglobal_op, setglobalstr_op };
let mut mapped_opcodes: [Vec<u32>; Opcodes::builtins::TOTAL_OPCODES]=std::array::from_fn(|_| Vec::new());
let mut transpile_map: [Vec<u32>; 90]=std::array::from_fn(|_| Vec::new());
{
let mut map_rng=StdRng::seed_from_u64(self.ctx.seed);
let mut used=std::collections::HashSet::new();
for i in 0..90 {
let shuffled_val=self.ctx.opcode_map[i];
let count=if used_ops.contains(&shuffled_val) { map_rng.random_range(3..=6) } else { 1 };
for _ in 0..count {
loop {
let val=map_rng.random_range(80000..99999);
if used.insert(val) { mapped_opcodes[i].push(val); transpile_map[shuffled_val as usize].push(val); break; }
}
}
}
for i in 90..Opcodes::builtins::TOTAL_OPCODES {
let count=map_rng.random_range(3..=6);
for _ in 0..count {
loop {
let val=map_rng.random_range(80000..99999);
if used.insert(val) { mapped_opcodes[i].push(val); break; }
}
}
}
}
let mut strings=Vec::new(); let mut numbers=Vec::new(); let mut rewritten_chunks=Vec::new();
let mut tv=Vec::new();while tv.len()<4{let v=rng.range(4,255)as u8;if !tv.contains(&v){tv.push(v);}}let const_tags=[tv[0],tv[1],tv[2],tv[3]];
let fusion_plan=Fusion::FusionPlan::random(&mut rng);let no_fusion=Fusion::FusionPlan::disabled();
let mut kisa_handler_map:HashMap<u32,u32>=HashMap::new();let mut kisa_handler_samples:Vec<(u32,u32)>=Vec::new();let mut kisa_id_used:HashSet<u32>=HashSet::new();for row in &mapped_opcodes{for &v in row{kisa_id_used.insert(v);}}
let probe_cfg=Opcodes::OpcodeConfig{pc:"x".into(),stk:"x".into(),consts:"x".into(),top:"x".into(),insts:"x".into(),inst:"x".into(),upvals:"x".into(),env:"x".into(),protos:"x".into(),handlers:"x".into(),varargs:"x".into(),varargs_len:"x".into(),virtual_closures:"x".into(),builtin_reg:"x".into(),global_get:"x".into(),global_set:"x".into(),op_arr:"x".into(),a_arr:"x".into(),b_arr:"x".into(),c_arr:"x".into(),pc_cur:"x".into(),open_ups:"x".into(),venv:"x".into(),envstk:"x".into(),vexec:"x".into(),bootchunk:"x".into(),bootset:"x".into()};
let probe_handlers=Opcodes::generate_handlers(&mapped_opcodes,&probe_cfg,self.ctx.seed);
for base in 0..90{if base==0||base==88{continue;}
    if mapped_opcodes[base].is_empty(){continue;}
    for &old_id in &mapped_opcodes[base]{if !probe_handlers.contains(&format!("op == {}",old_id)){continue;}let new_id=loop{let v=rng.range(80_000,100_000)as u32;if kisa_id_used.insert(v){break v;}};kisa_handler_samples.push((new_id,old_id));kisa_handler_map.insert(old_id,new_id);}
}
let mut rewrite_rng = StdRng::seed_from_u64(self.ctx.seed + 1);
{ let mut reader = PayloadReader { data: payload, pos: 0 }; rewrite_chunk(&mut reader, &mut rewritten_chunks, &mut strings, &mut numbers, &transpile_map, &mapped_opcodes, &setglobal_targets, &mut global_ctx, &inverse_opcode_map, &builtin_slot_perm, const_tags, &fusion_plan, &kisa_handler_map, &mut rewrite_rng); }
{ let mut boot_reader = PayloadReader { data: boot_payload.as_slice(), pos: 0 }; rewrite_chunk(&mut boot_reader, &mut rewritten_chunks, &mut strings, &mut numbers, &transpile_map, &mapped_opcodes, &setglobal_targets, &mut global_ctx, &inverse_opcode_map, &builtin_slot_perm, const_tags, &no_fusion, &HashMap::new(), &mut rewrite_rng); }
let mut builtin_pool_indices: Vec<usize> = Vec::with_capacity(Opcodes::builtins::BUILTIN_NAMES.len());
for name in Opcodes::builtins::BUILTIN_NAMES.iter() {
let nb = name.as_bytes().to_vec();
let pos = strings.iter().position(|x| x == &nb).unwrap_or_else(|| { strings.push(nb); strings.len() - 1 });
builtin_pool_indices.push(pos);
}
let mut global_boot: Vec<(usize, Vec<u64>)> = Vec::with_capacity(global_ctx.by_name.len());//(raw pool 索引, 别名槽位)
{
let mut v: Vec<(&Vec<u8>, &GlobalSlotInfo)> = global_ctx.by_name.iter().collect();
v.sort_by(|a, b| a.0.cmp(b.0));
for (name, info) in v {
let nb = name.clone();
let pos = strings.iter().position(|x| x == &nb).unwrap_or_else(|| { strings.push(nb.clone()); strings.len() - 1 });
global_boot.push((pos, info.aliases.clone()));
}
}
// 随机 30 位槽位、getter/setter 闭包），槽位不被字节码引用、数字池混入死条目，
// 破解者无法区分真假条目，频次/引用分析被打乱。
// D = max(4, 真实条目数 + 2) + 随机 0~2，封顶 16。
let mut decoy_entries: Vec<(usize, Vec<u64>)> = Vec::new();
{
let mut used_slots: std::collections::HashSet<u64> = std::collections::HashSet::new();
for (_, aliases) in &global_boot { for a in aliases { used_slots.insert(*a); } }
let real_n = global_boot.len();
let decoy_count = (real_n.max(2) + 2 + rng.range(0, 3)).max(4).min(16);
let mut used_names: std::collections::HashSet<Vec<u8>> = strings.iter().cloned().collect();
for n in Opcodes::builtins::BUILTIN_NAMES { used_names.insert(n.as_bytes().to_vec()); }
for _ in 0..decoy_count {
// 假名：形态合法的标识符乱码
let name_bytes = loop {
let len = rng.range(5, 12);
let mut b = Vec::with_capacity(len);
for i in 0..len {
let cls = rng.range(0, 3);
let ch = if i == 0 || cls == 0 {
b'a' + rng.range(0, 26) as u8
} else if cls == 1 {
b'A' + rng.range(0, 26) as u8
} else {
b'0' + rng.range(0, 10) as u8
};
b.push(ch);
}
if used_names.insert(b.clone()) { break b; }
};
// 假槽位：同 30 位空间，唯一；以 f64 位模式写入数字池（死条目）
let slot = loop {
let v = 0x4000_0000 + rng.range(0, 0x4000_0000) as u64;
if used_slots.insert(v) { numbers.push((v as f64).to_bits()); break v; }
};
let pos = strings.len();
strings.push(name_bytes);
decoy_entries.push((pos, vec![slot]));
}
}
// 最外层 return ({ ... }) 壳：库函数与库表作为 wai 形参，由内部调用在末尾实参位置传入，
// wai 函数体直接使用这些形参，不直接声明全局库别名。
// 环境探测（getgenv/getfenv/_ENV/_G）按约定保留原样。
let var_shell = rng.name();
let chacha_key: [u32; 8] = std::array::from_fn(|_| rng.next());
let chacha_salt: u32 = rng.next();
let chacha_profile = ChaChaProfile::random(&mut rng);
let key_shares: Vec<(u32,u32)> = (0..8).map(|i| { let a = rng.next(); (a, chacha_key[i] ^ a) }).collect();
let mut value_texts:HashMap<u64,String>=HashMap::new();let mut extra_hex_strings=Vec::new();
let mut register_value=|v:u64|->String{if let Some(t)=value_texts.get(&v){return t.clone();}let t=format!("{:X}",v);value_texts.insert(v,t.clone());extra_hex_strings.push(t.clone());t};
let s_sigma=[register_value(chacha_profile.sigma[0]as u64),register_value(chacha_profile.sigma[1]as u64),register_value(chacha_profile.sigma[2]as u64),register_value(chacha_profile.sigma[3]as u64)];
let s_rots=[register_value(chacha_profile.rotations[0]as u64),register_value(chacha_profile.rotations[1]as u64),register_value(chacha_profile.rotations[2]as u64),register_value(chacha_profile.rotations[3]as u64)];
let s_mod=register_value(4294967296);let s_rounds=register_value(chacha_profile.double_rounds as u64);let s_salt=register_value(chacha_salt as u64);
let s_domains=[register_value(chacha_profile.domains[0]as u64),register_value(chacha_profile.domains[1]as u64)];
let share_texts:Vec<_>=(0..8).map(|i|(register_value(key_shares[i].0 as u64),register_value(key_shares[i].1 as u64))).collect();drop(register_value);
let at=AntiTamper::generate_split_with_extra(true,&key_seed_var,&extra_hex_strings);let pool_id=|t:&str|*at.keys.get(t).unwrap();
let h_sigma=s_sigma.map(|t|pool_id(&t));let h_rots=s_rots.map(|t|pool_id(&t));let h_mod=pool_id(&s_mod);let h_rounds=pool_id(&s_rounds);let h_salt=pool_id(&s_salt);let h_domains=s_domains.map(|t|pool_id(&t));
let h_shares:[(u32,u32);8]=std::array::from_fn(|i|(pool_id(&share_texts[i].0),pool_id(&share_texts[i].1)));
let var_debug_info = rng.name();
let debug_info_pool_expr = format!("({})({})[({})({})]", at.res_fn, pool_id("debug"), at.dec_fn, pool_id("info"));
let gate_string_defs=[("__STR_NUMBER__","number"),("__STR_STRING__","string"),("__STR_TABLE__","table"),("__STR_PROBE__","KX_NOT_NUMBER"),("__STR_LINE_PATTERN__",":(%d+):"),("__STR_LINE_L__","l"),("__STR_FUNCTION__","function")];
let mut gate_string_indices=Vec::new();for (_,value) in &gate_string_defs{gate_string_indices.push(strings.len());strings.push(value.as_bytes().to_vec());}
let mut pool_bytes = Vec::new();
let varint_mask = rng.next() & 0x3fff_ffff;
CustomVarint::encode(strings.len() as u32, varint_mask, &mut pool_bytes);
let mut used_nonces=HashSet::new();
for s in strings.iter(){let n=loop{let v=rng.next();if used_nonces.insert(v){break v;}};pool_bytes.extend_from_slice(&n.to_le_bytes());let e=chacha8_xor(&chacha_profile,&chacha_key,chacha_salt,n,0,s);CustomVarint::encode(e.len() as u32,varint_mask,&mut pool_bytes);pool_bytes.extend_from_slice(&e);}
CustomVarint::encode(numbers.len() as u32,varint_mask,&mut pool_bytes);
for x in numbers.iter(){let n=loop{let v=rng.next();if used_nonces.insert(v){break v;}};pool_bytes.extend_from_slice(&n.to_le_bytes());pool_bytes.extend_from_slice(&chacha8_xor(&chacha_profile,&chacha_key,chacha_salt,n,1,&x.to_le_bytes()));}
let mut combined_payload = Vec::new();
let (mut k1, mut k2, mut k3, mut k4) = ((rng.next() & 0xFF) as u8, (rng.next() & 0xFF) as u8, (rng.next() & 0xFF) as u8, (rng.next() & 0xFF) as u8);
combined_payload.push(k1); combined_payload.push(k2); combined_payload.push(k3); combined_payload.push(k4);
for b in pool_bytes.iter_mut() {
let orig = *b;
*b = orig ^ k1; *b = b.wrapping_sub(k2); *b = b.rotate_left((k3 % 8) as u32); *b = *b ^ k4; *b = b.wrapping_add(0x42);
k1 = k1.wrapping_add(orig).rotate_left(1).wrapping_add(0x1B);
k2 = k2.wrapping_mul(3).wrapping_add(*b).rotate_right(2);
k3 = k3 ^ k1.wrapping_sub(k4);
k4 = k4.wrapping_add(k2).rotate_left(3);
}
combined_payload.extend(pool_bytes); combined_payload.extend(rewritten_chunks);
for _ in 0..rng.range(128,768){combined_payload.push((rng.next()&0xFF)as u8);}
let external_payload = combined_payload.clone();
// ChaCha8 池加密与原有载荷变换保持不变，在最外层追加运行时滚动密钥表 XOR。
let rolling_cfg = RollingConfig::new(
rng.range(100_003, 1_900_000) as u32, rng.next(),
rng.range(3, 197) as u32, rng.range(3, 197) as u32,
rng.range(5, 28) as u32, rng.range(1_009, 99_991) as u32,
);
let rolling_seeds: [u32; 4] = std::array::from_fn(|_| rng.next());
let rolling_salts: [u32; 4] = std::array::from_fn(|_| rng.next());
combined_payload = rolling_cfg.apply(
&combined_payload,
rolling_seeds.iter().fold(0u32, |a, &b| a ^ b),
rolling_salts.iter().fold(0u32, |a, &b| a ^ b),
);
let var_s = rng.name(); let fn_N_ = rng.name(); let var_L = rng.name(); let var_get_count = rng.name();
let hex_select_idx = format!("{:#x}", rng.range(10, 255));
let var_state_flag = rng.name();
let wai = rng.name();
let mut library_formals_v = vec!["math_floor","string_char","string_sub","string_byte","table_concat","math_random","setmetatable","type","pairs","pcall","bxor_fn","band_fn","bor_fn","lshift_fn","rshift_fn","bnot_fn","select","unpack","next","tonumber","error"];
let mut library_arguments_v = vec!["math.floor","string.char","string.sub","string.byte","table.concat","math.random","setmetatable","type","pairs","pcall","bit32.bxor","bit32.band","bit32.bor","bit32.lshift","bit32.rshift","bit32.bnot","select","table.unpack","next","tonumber","error"];
let mut library_rewrites: Vec<(String,String)> = vec![
    ("math.floor".into(),"math_floor".into()),("string.char".into(),"string_char".into()),
    ("string.sub".into(),"string_sub".into()),("string.byte".into(),"string_byte".into()),
    ("table.concat".into(),"table_concat".into()),("math.random".into(),"math_random".into()),
    ("bit32.bxor".into(),"bxor_fn".into()),("bit32.band".into(),"band_fn".into()),
    ("bit32.bor".into(),"bor_fn".into()),("bit32.lshift".into(),"lshift_fn".into()),
    ("bit32.rshift".into(),"rshift_fn".into()),("bit32.bnot".into(),"bnot_fn".into()),
    ("table.unpack".into(),"unpack".into()),
];
let extra_library_functions = [
    "bit32.lrotate",
    "buffer.create","buffer.fromstring","buffer.readf64","buffer.readu32","buffer.readu8","buffer.tostring","buffer.writeu32","buffer.writeu8",
    "string.format","string.gmatch","string.match","string.pack","string.rep","string.reverse","string.unpack",
    "math.min","table.insert","table.remove",
];
for canonical in extra_library_functions {
    let formal = rng.name();
    library_formals_v.push(Box::leak(formal.into_boxed_str()));
    library_arguments_v.push(canonical);
    library_rewrites.push((canonical.to_string(), library_formals_v.last().unwrap().to_string()));
}
let library_formals = library_formals_v.join(",");
let library_arguments = library_arguments_v.join(",");
let mut header_block = String::new();
header_block.push_str(&format!("return ({{ {} = function({},{}, ...)\n", wai, var_shell, library_formals));
header_block.push_str(&format!("local {} = {{}};local {} = false;", var_s, var_state_flag));
header_block.push_str(&format!("local {} = function(q, s, M, C) s[{}] = M;end;", fn_N_, hex_select_idx));
header_block.push_str(&format!("{}(nil, {}, select, nil);", fn_N_, var_s));
let mut key_slots:Vec<u64>=(0x10..=0x7F).collect(); rng.shuffle(&mut key_slots);
let keys = CipherKeys { grp1:key_slots[0], grp2:key_slots[1], key_bx:key_slots[2], key_ba:key_slots[3], key_add:key_slots[4], key_nx:key_slots[9], key_bs:key_slots[5], key_ba2:key_slots[6], key_bs2:key_slots[7], tbl_p:rng.name() };
let fn_bx = rng.name();
let fn_ba = rng.name();
let fn_bs = rng.name();
let mut block_p_def = String::new();
block_p_def.push_str(&format!("local {fn_bx}=bxor_fn;local {fn_ba}=band_fn;local {fn_bs}=rshift_fn;"));
let tbl_def = format!(
"local {p}={{}};{p}[{g1}]={{}};{p}[{g1}][{bx}]={fbx};{p}[{g1}][{add}]=function(a_,b_)return a_+b_ end;{p}[{g1}][{bs}]=function(a_,b_)return bit32.lrotate(a_,b_)end;{p}[{g1}][{nx}]=function(a_,b_)return bit32.bnot(bit32.bxor(a_,b_))end;{p}[{g1}][{ba}]={fba};{p}[{g2}]={{}};{p}[{g2}][{ba2}]=function(a_)return {fba}(a_,{max_u32})end;{p}[{g2}][{bs2}]=function(a_)return {fbs}(a_,{one})end;",
p = keys.tbl_p,
g1 = rng.format_num(keys.grp1 as i64),
g2 = rng.format_num(keys.grp2 as i64),
bx = rng.format_num(keys.key_bx as i64),
add = rng.format_num(keys.key_add as i64),
bs = rng.format_num(keys.key_bs as i64),
nx = rng.format_num(keys.key_nx as i64),
ba = rng.format_num(keys.key_ba as i64),
ba2 = rng.format_num(keys.key_ba2 as i64),
bs2 = rng.format_num(keys.key_bs2 as i64),
fbx = fn_bx,
fba = fn_ba,
fbs = fn_bs,
max_u32 = rng.format_num(4294967295i64),
one = rng.format_num(1i64)
);
block_p_def.push_str(&tbl_def);
let block_vm_core = Lua_core::build_vm_core().replace("\n", " ");
let (payload_str, decoder_script, entry_func, payload_pad) = if external { (String::new(), String::new(), String::new(), 1) } else { Packer::pack(&combined_payload, &mut rng) };
let payload_open = format!("[{}[", "=".repeat(payload_pad));
let payload_close = format!("]{}]", "=".repeat(payload_pad));
let var_junk = rng.name(); let var_vc = rng.name(); let var_builtin_reg = rng.name(); let var_gate_delta = rng.name();
let gget = rng.name(); let gset = rng.name();
let var_venv = rng.name(); let var_envstk = rng.name(); let var_vexec = rng.name(); let var_bootchunk = rng.name(); let var_bootset = rng.name();
let block_packer_vars = format!("local {}, {}, {}, {}, {}, {}, {}, {}, {}, {};local {}=0;", var_junk, var_vc, var_builtin_reg, gget, gset, var_venv, var_envstk, var_vexec, var_bootchunk, var_bootset, var_gate_delta);
let fn_execute = "execute"; let info_bridge=rng.name();
let var_pc = rng.name();
let var_stk = rng.name();
let var_top = rng.name();
let var_inst = rng.name();
let var_varargs = rng.name();
let var_varargs_len = rng.name();
let var_insts = rng.name();
let var_opcodes = rng.name();
let var_a_arr = rng.name();
let var_b_arr = rng.name();
let var_c_arr = rng.name();
let var_pc_cur = rng.name();
let var_open_ups = rng.name();
let mut block_execute_def = String::new();
block_execute_def.push_str(&format!("local {}={};local {}=function(l,...) local r={}(l+4,...); return r end; local function {}(chunk, env, upvals, ...) ", var_debug_info, debug_info_pool_expr, info_bridge, var_debug_info, fn_execute));
block_execute_def.push_str(&format!("local {} = function(...) return {}[{}]('#', ...) end;", var_get_count, var_s, hex_select_idx));
block_execute_def.push_str(&format!("local {} = {}(...);", var_L, var_get_count));
block_execute_def.push_str(&format!("local zm = function(...) return {{n={}(...),...}} end;", var_get_count));
block_execute_def.push_str(&format!("local {}, {}, {}, {}, {}, {}, {} = chunk[1], chunk[2], chunk[3], chunk[4], 1, {{}}, 0;local {} = nil;", var_opcodes, var_a_arr, var_b_arr, var_c_arr, var_pc, var_stk, var_top, var_open_ups));
block_execute_def.push_str(&format!("for _=1,chunk[8] do {}[_-1] = {}[{}](_,...) end;", var_stk, var_s, hex_select_idx));
block_execute_def.push_str(&format!("local {} = {} - chunk[8];local {} = {{{}[{}](chunk[8] + 1, ...)}};", var_varargs_len, var_L, var_varargs, var_s, hex_select_idx));
block_execute_def.push_str("while true do ");
block_execute_def.push_str(&format!("{} = true;", var_state_flag));
block_execute_def.push_str(&format!("local op = {}[{}];local {} = {};", var_opcodes, var_pc, var_pc_cur, var_pc));
block_execute_def.push_str(&format!("{} = {} + 1;", var_pc, var_pc));
let cfg = OpcodeConfig { pc: var_pc.clone(), stk: var_stk.clone(), consts: "chunk[5]".to_string(), top: var_top.clone(), insts: var_insts.clone(), inst: var_inst.clone(), upvals: "upvals".to_string(), env: "env".to_string(), protos: "chunk[6]".to_string(), handlers: String::new(), varargs: var_varargs.clone(), varargs_len: var_varargs_len.clone(), virtual_closures: var_vc.clone(), builtin_reg: var_builtin_reg.clone(), global_get: gget.clone(), global_set: gset.clone(), op_arr: var_opcodes.clone(), a_arr: var_a_arr.clone(), b_arr: var_b_arr.clone(), c_arr: var_c_arr.clone(), pc_cur: var_pc_cur.clone(), open_ups: var_open_ups.clone(), venv: var_venv.clone(), envstk: var_envstk.clone(), vexec: var_vexec.clone(), bootchunk: var_bootchunk.clone(), bootset: var_bootset.clone() };
let mut raw_handlers = Opcodes::generate_handlers(&mapped_opcodes, &cfg, self.ctx.seed).replace("execute(", &format!("{}(", fn_execute)).replace("__VM_INFO_BRIDGE__", &info_bridge).replace("__VM_DEBUG_INFO__", &var_debug_info);
// 从首个 if 开始解析，保留第一个 handler。
let mut handlers_list:Vec<(u32,String)>=Vec::new();
let mut remaining=&raw_handlers[raw_handlers.find("if op").unwrap_or(0)..];
let mut ops:Vec<u32>=Vec::new(); let mut code=String::new();
let parse=|s:&str| s.split(|c:char| !c.is_numeric()).filter_map(|x|x.parse::<u32>().ok()).collect::<Vec<_>>();
if let Some(t)=remaining.find("then") { ops=parse(&remaining[..t]); remaining=&remaining[t+4..]; }
while let Some(i)=remaining.find("elseif op") {
if !ops.is_empty() { code.push_str(&remaining[..i]); let text=code.trim().to_string(); for &op in &ops { handlers_list.push((op,text.clone())); } code.clear(); }
remaining=&remaining[i+9..];
if let Some(t)=remaining.find("then") { let next=parse(&remaining[..t]); if !next.is_empty() { ops=next; remaining=&remaining[t+4..]; } else { code.push_str("elseif op"); code.push_str(&remaining[..t]); code.push_str("then"); remaining=&remaining[t+4..]; } }
}
if !ops.is_empty() { code.push_str(remaining); let text=code.trim().to_string(); for &op in &ops { handlers_list.push((op,text.clone())); } }
Fusion::expand_handlers(&mut handlers_list,&cfg,&fusion_plan,&mut rng);
let mut original_bodies:HashMap<u32,String>=HashMap::new();for (code,body) in &handlers_list{original_bodies.entry(*code).or_insert_with(||body.clone());}
for (new_id,sample) in &kisa_handler_samples{handlers_list.push((*new_id,original_bodies.get(sample).expect("probed KISA sample handler missing").clone()));}
{let mut seen=HashSet::new();handlers_list.retain(|h|seen.insert(h.0));}handlers_list.sort_by_key(|h| h.0);
if !handlers_list.is_empty() { 
block_execute_def.push_str(&build_opcode_tree(&handlers_list, "op", &keys, &mut rng));
block_execute_def.push_str(&format!(" end;{} = false;end;", var_state_flag)); 
} else { 
let mut f = raw_handlers.replacen("elseif", "if", 1); 
f.push_str(" end "); 
block_execute_def.push_str(&f); 
block_execute_def.push_str(&format!(" {} = false;end;", var_state_flag)); 
}
let block_decoder_script = decoder_script.replace("\n", " ");
let var_idx = rng.name(); let var_b = rng.name(); let var_tamper = rng.name(); let fn_s_byte = rng.name(); let fn_s_sub = rng.name(); let var_raw_p = rng.name(); let var_chk = rng.name(); let var_p = rng.name(); let var_a2 = rng.name(); let fn_a3 = rng.name(); let x = rng.name(); let var__a = rng.name(); let var__b = rng.name(); let fn_read_dec = rng.name(); let fn_bxor = rng.name(); let fn_b_rotr = rng.name(); let fn_a5 = rng.name(); let fn_read_string = rng.name(); let fn_a10 = rng.name(); let fn_dec_num = rng.name(); let fn_dec_str = rng.name(); let global_strings = rng.name(); let global_numbers = rng.name(); let global_str_nonces = rng.name(); let global_num_nonces = rng.name(); let fn_decode_chunk = rng.name(); let fn_u32_dec = rng.name(); let l = rng.name(); let s_t = rng.name(); let v = rng.name(); let v_sign = rng.name(); let v_exp = rng.name(); let v_mant = rng.name(); let t = rng.name(); let fn_c = rng.name();
let var_boot_env = rng.name(); let var_bname = rng.name();
let fn_cwords = rng.name();
let fn_read_bytes_str = rng.name();
let var_f64_scratch = rng.name();
let kind_str_obf = rng.obfuscate_num(0i64, 1, &keys);
let kind_num_obf = rng.obfuscate_num(1i64, 1, &keys);
let fn_rolling_dec = rng.name();
let var_pb = rng.name(); let var_rb = rng.name();
let rolling_seed_lua: [String; 4] = std::array::from_fn(|i| rng.obfuscate_num(rolling_seeds[i] as i64, 2, &keys));
let rolling_salt_lua: [String; 4] = std::array::from_fn(|i| rng.obfuscate_num(rolling_salts[i] as i64, 2, &keys));
let block_rolling_setup = rolling_cfg.lua_decoder(&fn_rolling_dec, &rolling_seed_lua, &rolling_salt_lua);
let fn_varint_dec = rng.name();
let varint_mask_lua = rng.obfuscate_num(varint_mask as i64, 2, &keys);
let varint_state_base = rng.range64(100_000, 500_000_000);
let varint_state_step = rng.range64(1_000, 100_000);
let varint_state_codes: [String; 5] = std::array::from_fn(|i| rng.obfuscate_num(varint_state_base + (i as i64) * varint_state_step, 2, &keys));
let mut varint_fn_order = [0usize, 1, 2, 3, 4];
let mut varint_branch_order = [0usize, 1, 2, 3, 4];
rng.shuffle(&mut varint_fn_order);
rng.shuffle(&mut varint_branch_order);
let block_varint_setup = CustomVarint::lua_decoder(&fn_varint_dec, &fn_read_dec, &varint_mask_lua, &varint_state_codes, &varint_fn_order, &varint_branch_order);
let hex_pool_expr = |h: u32| -> String { format!("tonumber({}({}),16)", at.dec_fn, h) };
let mut layout: Vec<usize> = (0..16).collect();
rng.shuffle(&mut layout);
let mut key_positions: Vec<usize> = (1..=8).collect();
rng.shuffle(&mut key_positions);
let state_vars: Vec<String> = (0..16).map(|_| rng.name()).collect();
let c1_lua = rng.obfuscate_num(0x9E3779B9i64, 1, &keys);
let c2_lua = rng.obfuscate_num(0x045D9F3Bi64, 1, &keys);
let c3_lua = rng.obfuscate_num(0x27D4EB2Di64, 1, &keys);
let derive_name = rng.name();
let key_s_name = rng.name();
let key_n_name = rng.name();
let tmp_s_name = rng.name();
let tmp_n_name = rng.name();
let base_key_name = rng.name();
let mut block_chacha_setup = String::new();
block_chacha_setup.push_str("local sg0,sg1,sg2,sg3,r1_,r2_,r3_,r4_,mm,csalt,dtS,dtN,rounds_;");
for (i, h) in h_sigma.iter().enumerate() { block_chacha_setup.push_str(&format!("sg{}={};", i, hex_pool_expr(*h))); }
for (i, h) in h_rots.iter().enumerate() { block_chacha_setup.push_str(&format!("r{}_={};", i + 1, hex_pool_expr(*h))); }
block_chacha_setup.push_str(&format!("mm={};csalt={};dtS={};dtN={};rounds_={};", hex_pool_expr(h_mod), hex_pool_expr(h_salt), hex_pool_expr(h_domains[0]), hex_pool_expr(h_domains[1]), hex_pool_expr(h_rounds)));
block_chacha_setup.push_str(&format!("local function {derive_name}(K,salt,kind,dt) local o={{}};for i=1,8 do local j=i-1;local t=bit32.bxor(K[i],(salt+dt)%mm,kind*({c1})%mm,(j*({c2}))%mm);o[i]=(bit32.lrotate(t,(j*3)%13+3)+bit32.bxor(dt,(j*({c3}))%mm))%mm end;return o end;", derive_name = derive_name, c1 = c1_lua, c2 = c2_lua, c3 = c3_lua));
let base_key_terms: Vec<String> = h_shares.iter().map(|(ha, hb)| format!("bit32.bxor({},{})", hex_pool_expr(*ha), hex_pool_expr(*hb))).collect();
block_chacha_setup.push_str(&format!("local {base_key_name}={{{terms}}};local {tmp_s_name}={derive_name}({base_key_name},csalt,({kind_s}),dtS);local {tmp_n_name}={derive_name}({base_key_name},csalt,({kind_n}),dtN);local {key_s_name}, {key_n_name}={{}},{{}};",
    base_key_name = base_key_name, terms = base_key_terms.join(","), derive_name = derive_name, kind_s = kind_str_obf, kind_n = kind_num_obf, tmp_s_name = tmp_s_name, tmp_n_name = tmp_n_name, key_s_name = key_s_name, key_n_name = key_n_name));
block_chacha_setup.push_str(&format!("{base_key_name}=nil;"));
for i in 0..8 {
    block_chacha_setup.push_str(&format!("{key_s_name}[{}]={tmp_s_name}[{}];{key_n_name}[{}]={tmp_n_name}[{}];", key_positions[i], i + 1, key_positions[i], i + 1, key_s_name = key_s_name, key_n_name = key_n_name, tmp_s_name = tmp_s_name, tmp_n_name = tmp_n_name));
}
block_chacha_setup.push_str(&format!("local function {fn_cwords}(p_idx,knd,ctr,kw) local K=if knd==({kind_str}) then {key_s_name} else {key_n_name};", fn_cwords = fn_cwords, kind_str = kind_str_obf, key_s_name = key_s_name, key_n_name = key_n_name));
let orig_vars: Vec<String> = (0..16).map(|_| rng.name()).collect();
let mut logical_expr = Vec::new();
for i in 0..4 { logical_expr.push(format!("sg{}", i)); }
for i in 0..8 { logical_expr.push(format!("K[{}]", key_positions[i])); }
logical_expr.push("ctr".to_string()); logical_expr.push("csalt".to_string()); logical_expr.push("p_idx".to_string()); logical_expr.push("knd".to_string());
block_chacha_setup.push_str(&format!("local {}={};", orig_vars.join(","), logical_expr.join(",")));
let mut phys_orig_names = vec![String::new(); 16];
for logical in 0..16 { phys_orig_names[layout[logical]] = orig_vars[logical].clone(); }
block_chacha_setup.push_str(&format!("local {}={};", state_vars.join(","), phys_orig_names.join(",")));
let qr_helper = rng.name();
let qr_method = rng.name();
block_chacha_setup.push_str(&format!(
    "local {helper}={{}};{helper}.{method}=function(self,a_,b_,c_,d_)a_=a_+b_;d_=bit32.bxor(d_,a_);d_=bit32.lrotate(d_,r1_);c_=c_+d_;b_=bit32.bxor(b_,c_);b_=bit32.lrotate(b_,r2_);a_=a_+b_;d_=bit32.bxor(d_,a_);d_=bit32.lrotate(d_,r3_);c_=c_+d_;b_=bit32.bxor(b_,c_);b_=bit32.lrotate(b_,r4_);return a_,b_,c_,d_ end;",
    helper = qr_helper, method = qr_method
));
let rounds_columns = [(0,4,8,12),(1,5,9,13),(2,6,10,14),(3,7,11,15)];
let rounds_diagonal = [(0,5,10,15),(1,6,11,12),(2,7,8,13),(3,4,9,14)];
let mut helper_calls = String::new();
for &(a,b,c,d) in rounds_columns.iter().chain(rounds_diagonal.iter()) {
    let va = &state_vars[layout[a]]; let vb = &state_vars[layout[b]];
    let vc = &state_vars[layout[c]]; let vd = &state_vars[layout[d]];
    helper_calls.push_str(&format!("{va},{vb},{vc},{vd}={helper}:{method}({va},{vb},{vc},{vd});", helper = qr_helper, method = qr_method));
}
block_chacha_setup.push_str(&format!("for _=1,rounds_ do {} end;", helper_calls));
let out_lhs: Vec<String> = (1..=16).map(|i| format!("kw[{}]", i)).collect();
let mut out_rhs = Vec::new();
for l in 0..16 {
    let sv = &state_vars[layout[l]];
    out_rhs.push(format!("({sv}+{})%mm", orig_vars[l]));
}
block_chacha_setup.push_str(&format!("{}={};", out_lhs.join(","), out_rhs.join(",")));
block_chacha_setup.push_str("return kw end;");
let block_dec_header = if external { format!("local {var_p}={var_l};local {var_a2}=0;local mt_vc={{}};mt_vc[\"__\"..\"mode\"]='k';{var_vc}=setmetatable({{}},mt_vc);local function {fn_a3}() local {x}=buffer.readu8({var_p},{var_a2});{var_a2}={var_a2}+1;return {x} end;local k1,k2,k3,k4={fn_a3}(),{fn_a3}(),{fn_a3}(),{fn_a3}();") } else { format!("local {}, {} = {}, {};local {} = ({payload_open}KRYVEX{payload_str}{payload_close});local {}, {}, {} = {}, {}, {};local {}=buffer.fromstring({});repeat local {}=buffer.readu8({},{}-{});{}={}+{};{}={}+{};{}={}+({}%{});until {}>={};{} = ({}-{}) + ({}-{});{}={}+(type({})=='function' and 0 or {});local mt_vc={{}};mt_vc[\"__\"..\"mode\"]='k';{} = setmetatable({{}}, mt_vc);local {}, {} = {}({}({},{}+{}*{})), {};{rolling_assign}local {}=buffer.fromstring({});local function {}() local {}=buffer.readu8({},{}-{});{}={}+{};return {} end;local k1,k2,k3,k4 = {}(),{}(),{}(),{}();", fn_s_byte, fn_s_sub, "string_byte", "string_sub", var_raw_p, var_chk, var_idx, var_junk, rng.obfuscate_num(0i64, 1, &keys), rng.obfuscate_num(1i64, 1, &keys), rng.obfuscate_num(0i64, 1, &keys), var_rb, var_raw_p, var_b, var_rb, var_idx, rng.obfuscate_num(1i64, 1, &keys), var_chk, var_chk, var_b, var_idx, var_idx, rng.obfuscate_num(1i64, 1, &keys), var_junk, var_junk, var_b, rng.obfuscate_num(2i64, 1, &keys), var_idx, rng.obfuscate_num(7i64, 1, &keys), var_tamper, var_chk, var_chk, var_junk, var_junk, var_tamper, var_tamper, fn_s_byte, rng.obfuscate_num(73i64, 1, &keys), var_vc, var_p, var_a2, entry_func, fn_s_sub, var_raw_p, var_idx, var_tamper, rng.obfuscate_num(1337i64, 2, &keys), rng.obfuscate_num(1i64, 1, &keys), var_pb, var_p, fn_a3, x, var_pb, var_a2, rng.obfuscate_num(1i64, 1, &keys), var_a2, var_a2, rng.obfuscate_num(1i64, 1, &keys), x, fn_a3, fn_a3, fn_a3, fn_a3, rolling_assign = format!("{var_p}={fn_rolling_dec}({var_p});")) };
let dec_contexts: Vec<String> = ["enc_", "dec_", "orig_", "res_"].iter().map(|s| s.to_string()).collect();
let dec_init = vec!["0".to_string(), "0".to_string(), "0".to_string(), "0".to_string()];
let read_dec_sched = StateScheduler::linear(&fn_read_dec, &dec_contexts, &dec_init, vec![
(format!("enc_={fn_a3}();dec_=(enc_-66+256)%256;"), None),
(format!("dec_={fn_bxor}(dec_,k4);dec_={fn_b_rotr}(dec_,k3%8);"), None),
(format!("dec_=(dec_+k2)%256;dec_={fn_bxor}(dec_,k1);orig_=dec_;"), None),
(format!("k1=(k1+orig_)%256;k1=((k1*2)%256)+math_floor(k1/128);k1=(k1+27)%256;"), None),
(format!("k2=(k2*3+enc_)%256;k2=((k2*64)%256)+math_floor(k2/4);"), None),
(format!("k3={fn_bxor}(k3,(k1-k4+256)%256);k4=(k4+k2)%256;k4=((k4*8)%256)+math_floor(k4/32);"), None),
(String::new(), Some("dec_".to_string())),
], &StateScheduler::random_codes(&mut rng, &keys, 7), &mut rng);
let rotr_codes = StateScheduler::random_codes(&mut rng, &keys, 2);
let mut rotr_defs = [
format!("local function {fn_b_rotr}a(n_,x_,res_) if n_==0 then return nil,n_,x_,x_ else return c1_,n_,x_,res_ end end;"),
format!("local function {fn_b_rotr}b(n_,x_,res_) res_=((x_*(2^(8-n_)))%256)+math_floor(x_/(2^n_));return nil,n_,x_,res_ end;"),
];
let mut rotr_branches = [
format!("if st_==c0_ then st_,n_,x_,res_={fn_b_rotr}a(n_,x_,res_) end;"),
format!("if st_==c1_ then st_,n_,x_,res_={fn_b_rotr}b(n_,x_,res_) end;"),
];
rng.shuffle(&mut rotr_defs); rng.shuffle(&mut rotr_branches);
let rotr_sched = format!(
"local c0_={};local c1_={};{} local function {fn_b_rotr}(x,n) local st_,n_,x_,res_=c0_,n,x,0;while st_ do {} end;return res_ end;",
rotr_codes[0], rotr_codes[1], rotr_defs.concat(), rotr_branches.concat(),
);
let block_dec_helpers = format!(
"local {fn_bxor}=bxor_fn;{rotr_sched} {read_dec_sched} local function {fn_read_bytes_str}(n_,rd_fn) if n_==0 then return '' end;local b_=buffer.create(n_);for i_=0,n_-1 do buffer.writeu8(b_,i_,rd_fn()) end;return buffer.tostring(b_) end;",
fn_bxor = fn_bxor, rotr_sched = rotr_sched, read_dec_sched = read_dec_sched,
fn_read_bytes_str = fn_read_bytes_str
);
let block_dec_readers = format!(
"local function {fn_u32_dec}() local {var_a}={{}};for i=1,4 do {var_a}[i]={fn_read_dec}() end;return {var_a}[1]+({var_a}[2]*256)+({var_a}[3]*65536)+({var_a}[4]*16777216) end;local function {fn_a5}() local {var_a}={{}};for i=1,4 do {var_a}[i]={fn_a3}() end;return {var_a}[1]+({var_a}[2]*{c256})+({var_a}[3]*{c65536})+({var_a}[4]*{c16777216}) end;",
fn_u32_dec = fn_u32_dec, var_a = var__a, fn_read_dec = fn_read_dec,
fn_a5 = fn_a5, fn_a3 = fn_a3,
c256 = rng.obfuscate_num(256i64, 1, &keys), c65536 = rng.obfuscate_num(65536i64, 1, &keys), c16777216 = rng.obfuscate_num(16777216i64, 1, &keys),
);
let len_contexts = vec!["len_".to_string(), "res_".to_string()];
let read_string_sched = StateScheduler::linear(
&fn_read_string, &len_contexts, &["0".to_string(), "0".to_string()],
vec![(format!("len_={fn_a5}();"), None), (String::new(), Some(format!("{fn_read_bytes_str}(len_,{fn_a3})")))],
&StateScheduler::random_codes(&mut rng, &keys, 2), &mut rng,
);
let a10_contexts = vec!["v_".to_string(), "res_".to_string()];
let a10_sched = StateScheduler::linear(
&fn_a10, &a10_contexts, &["0".to_string(), "0".to_string()],
vec![(format!("v_={fn_a5}();"), None), (String::new(), Some("if v_>=2^31 then v_-2^32 else v_".to_string()))],
&StateScheduler::random_codes(&mut rng, &keys, 2), &mut rng,
);
let mut f64_parts = vec![format!("({}[7]%16)*2^48", var__b), format!("({}[6]*2^40)", var__b), format!("({}[5]*2^32)", var__b), format!("({}[4]*2^24)", var__b), format!("({}[3]*2^16)", var__b), format!("({}[2]*2^8)", var__b), format!("{}[1]", var__b)];
rng.shuffle(&mut f64_parts);
let block_dec_numbers = format!(
"local {global_num_nonces}={{}};local {global_str_nonces}={{}};local {scratch}=buffer.create(8);local kw_num_={{}};local function {fn_dec_num}(v_enc,pool_idx) for i_=1,8 do buffer.writeu8({scratch},i_-1,v_enc[i_]) end;local n_={global_num_nonces}[pool_idx+1];local ks={fn_cwords}(n_,{kind_num},0,kw_num_);buffer.writeu32({scratch},0,bit32.bxor(buffer.readu32({scratch},0),ks[1]));buffer.writeu32({scratch},4,bit32.bxor(buffer.readu32({scratch},4),ks[2]));return buffer.readf64({scratch},0) end;",
scratch = var_f64_scratch, fn_dec_num = fn_dec_num, fn_cwords = fn_cwords, kind_num = kind_num_obf
);
let block_dec_strings = format!(
"local function {fn_dec_str}(enc_s,pool_idx) pool_idx=pool_idx+{gate_delta};local n_={global_str_nonces}[pool_idx+1];local len_=#enc_s;if len_==0 then return '' end;local kind_={kind_str};local src_=buffer.fromstring(enc_s);local dst_=buffer.create(len_);local kw_={{}};local full_=math_floor(len_/4);local ctr_=0;local pos_=0;while pos_<full_ do local kws_={fn_cwords}(n_,kind_,ctr_,kw_);local lim_=math.min(16,full_-pos_);for j_=1,lim_ do local off_=(pos_+j_-1)*4;buffer.writeu32(dst_,off_,bit32.bxor(buffer.readu32(src_,off_),kws_[j_])) end;pos_=pos_+lim_;ctr_=ctr_+1 end;local tail_=len_-full_*4;if tail_>0 then local tw_={fn_cwords}(n_,kind_,math_floor(full_/16),kw_)[(full_%16)+1];for r_=0,tail_-1 do local off_=full_*4+r_;buffer.writeu8(dst_,off_,bit32.bxor(buffer.readu8(src_,off_),bit32.rshift(tw_,r_*8)%256)) end end;return buffer.tostring(dst_) end;",
fn_dec_str = fn_dec_str, kind_str = kind_str_obf, fn_cwords = fn_cwords, gate_delta = var_gate_delta
);
let block_pools_init_strings = format!("local {gs}={{}};local str_count={vint}();for i_=1,str_count do local n_={u32}();local len_={vint}();{gs}[i_]={helper}(len_,{rd});{ns}[i_]=n_ end;",
gs = global_strings, ns = global_str_nonces, u32 = fn_u32_dec, vint = fn_varint_dec, helper = fn_read_bytes_str, rd = fn_read_dec);
let block_pools_init_numbers = format!("local {gn}={{}};local num_count={vint}();for i=1,num_count do local n_={u32}();local v={{}};for j=1,8 do v[j]={rd}();end;{gn}[i]=v;{ns}[i]=n_;end;",
gn = global_numbers, ns = global_num_nonces, u32 = fn_u32_dec, vint = fn_varint_dec, rd = fn_read_dec);
let var_enc_c = rng.name();
let var_tbl = rng.name();
let var_idx_chunk = rng.name();
let var_e = rng.name();
let var_cache = rng.name();
let var_cache_n = rng.name();
let cache_limit_obf = rng.obfuscate_num(CONST_CACHE_LIMIT, 1, &keys);
let var_state = rng.name();
let s_init = rng.range(0x100, 0xFFF) as i64;
let s_insts = rng.range(0x1000, 0x1FFF) as i64;
let s_consts = rng.range(0x2000, 0x2FFF) as i64;
let s_protos = rng.range(0x3000, 0x3FFF) as i64;
let s_debug = rng.range(0x4000, 0x4FFF) as i64;
let s_ret = rng.range(0x5000, 0x5FFF) as i64;
let obf_s_init = rng.format_num(s_init);
let obf_s_insts = rng.format_num(s_insts);
let obf_s_consts = rng.format_num(s_consts);
let obf_s_protos = rng.format_num(s_protos);
let obf_s_debug = rng.format_num(s_debug);
let obf_s_ret = rng.format_num(s_ret);
let tag_bool_obf=rng.obfuscate_num(const_tags[1] as i64,2,&keys);let tag_num_obf=rng.obfuscate_num(const_tags[2] as i64,2,&keys);let tag_str_obf=rng.obfuscate_num(const_tags[3] as i64,2,&keys);let fn_skip_pad=rng.name();
let kisa_inst_body = Kisa::lua_instruction_body(&fn_c,&var_p,&var_a2,&fn_a5,&fn_dec_num,&global_numbers,external);
let mut block_dec_chunk = format!(
"local function {fn_skip_pad}() local n_={fn_a3}();for i_=1,n_ do {fn_a3}() end end;local function {fn_dec_chunk}() \
local {fn_c}, {t}, {var_state} = {{}}, nil, {obf_s_init}; \
while true do \
if {var_state} == {obf_s_init} then \
{fn_c}[11]={fn_read_string}(); \
{fn_c}[12]={fn_a5}(); \
{fn_c}[13]={fn_a5}(); \
{fn_c}[7]={fn_a3}(); \
{fn_c}[8]={fn_a3}(); \
{fn_c}[14]={fn_a3}(); \
{fn_c}[15]={fn_a3}(); \
{fn_skip_pad}(); \
{var_state} = {obf_s_insts}; \
elseif {var_state} == {obf_s_insts} then \
{fn_c}[1]={{}}; \
{fn_c}[2]={{}}; \
{fn_c}[3]={{}}; \
{kisa_inst_body} \
{fn_skip_pad}(); \
{var_state} = {obf_s_consts}; \
elseif {var_state} == {obf_s_consts} then \
local {var_enc_c}={{}}; \
local {var_cache}={{}}; \
local {var_cache_n}={zero_obf2}; \
local mt_consts={{}}; \
mt_consts[\"__\"..\"index\"]=function({var_tbl},{var_idx_chunk}) \
if not {var_state_flag} then \
return \"KryvexObf_\"..{var_idx_chunk} \
end; \
local cached={var_cache}[{var_idx_chunk}]; \
if cached~=nil then \
return cached \
end; \
local {var_e}={var_enc_c}[{var_idx_chunk}]; \
if not {var_e} then \
return nil \
end; \
local val; \
if {var_e}[1]=={one_obf} then \
val={var_e}[2] \
elseif {var_e}[1]=={two_obf} then \
val={fn_dec_num}({var_e}[2],{var_e}[3]) \
elseif {var_e}[1]=={three_obf} then \
val={fn_dec_str}({var_e}[2],{var_e}[3]) \
end; \
{var_cache}[{var_idx_chunk}]=val; \
{var_cache_n}={var_cache_n}+{one_obf}; \
if {var_cache_n}>=({cache_limit_obf}) then \
{var_cache}={{}}; \
{var_cache_n}={zero_obf2}; \
end; \
return val \
end; \
{fn_c}[5]=setmetatable({{}},mt_consts); \
for _={one_obf},{fn_a5}() do \
{t}={fn_a3}(); \
if {t}=={tag_bool_obf} then \
{var_enc_c}[_]={{1,{fn_a3}()~={zero_obf}}} \
elseif {t}=={tag_num_obf} then \
local raw_idx={fn_a5}(); \
local idx=raw_idx+1; \
{var_enc_c}[_]={{2,{global_numbers}[idx],raw_idx}} \
elseif {t}=={tag_str_obf} then \
local raw_idx={fn_a5}(); \
local idx=raw_idx+1; \
{var_enc_c}[_]={{3,{global_strings}[idx],raw_idx}} \
end \
end; \
{fn_skip_pad}(); \
{var_state} = {obf_s_protos}; \
elseif {var_state} == {obf_s_protos} then \
{fn_c}[6]={{}}; \
for _={one_obf},{fn_a5}() do \
{fn_c}[6][_]={fn_dec_chunk}() \
end; \
{var_state} = {obf_s_debug}; \
elseif {var_state} == {obf_s_debug} then \
for _={one_obf},{fn_a5}() do \
{fn_a5}() \
end; \
for _={one_obf},{fn_a5}() do \
{fn_read_string}();{fn_a5}();{fn_a5}() \
end; \
for _={one_obf},{fn_a5}() do \
{fn_read_string}() \
end; \
{fn_skip_pad}(); \
{var_state} = {obf_s_ret}; \
elseif {var_state} == {obf_s_ret} then \
return {fn_c} \
end \
end \
end; ",
fn_dec_chunk = fn_decode_chunk,
fn_c = fn_c,
t = t,
var_state = var_state,
obf_s_init = obf_s_init,
obf_s_insts = obf_s_insts,
obf_s_consts = obf_s_consts,
obf_s_protos = obf_s_protos,
obf_s_debug = obf_s_debug,
obf_s_ret = obf_s_ret,
fn_read_string = fn_read_string,
fn_a5 = fn_a5,
fn_a3 = fn_a3, fn_skip_pad = fn_skip_pad, kisa_inst_body = kisa_inst_body, tag_bool_obf = tag_bool_obf, tag_num_obf = tag_num_obf, tag_str_obf = tag_str_obf,
one_obf = rng.obfuscate_num(1i64, 1, &keys),
var_enc_c = var_enc_c,
var_cache = var_cache,
var_cache_n = var_cache_n,
zero_obf2 = rng.format_num(0),
cache_limit_obf = cache_limit_obf,
var_tbl = var_tbl,
var_idx_chunk = var_idx_chunk,
var_state_flag = var_state_flag,
var_e = var_e,
fn_dec_num = fn_dec_num,
fn_dec_str = fn_dec_str,
zero_obf = rng.obfuscate_num(0i64, 1, &keys),
two_obf = rng.obfuscate_num(2i64, 1, &keys),
three_obf = rng.obfuscate_num(3i64, 1, &keys),
global_numbers = global_numbers,
global_strings = global_strings
);
let mut parts = vec![
block_p_def,
block_vm_core,
block_packer_vars,
block_execute_def,
block_decoder_script,
block_rolling_setup,
block_dec_header,
format!("{fn_rolling_dec}=nil;"),
block_dec_helpers,
block_dec_readers,
read_string_sched,
a10_sched,
block_varint_setup,
block_chacha_setup,
block_dec_numbers,
block_dec_strings,
block_pools_init_strings,
block_pools_init_numbers,
block_dec_chunk,
];
if external { parts.remove(7); parts.remove(5); parts.remove(4); }
let mut shuffled_guards = at.guards.clone();
rng.shuffle(&mut shuffled_guards);
for guard in shuffled_guards {
let gap_idx = rng.range(0, parts.len() + 1);
parts.insert(gap_idx, guard);
}
let mut out = String::new();
out.push_str(&format!("local {} = ...;\n", var_l));
out.push_str(&header_block);
out.push_str(&at.setup);
out.push_str(&format!(" local {} = 0; ", key_seed_var));
out.push_str(" ");
for part in parts {
out.push_str(&part);
out.push_str(" ");
}
let boot_chunk_var=var_bootchunk.clone();out.push_str(&format!("local main_chunk={}(); {}={}(); ", fn_decode_chunk, boot_chunk_var, fn_decode_chunk));
out.push_str(&at.trigger);
out.push_str(&format!(" {} = {{}}; local {} = (getfenv and getfenv() or _ENV or _G); local {}; ", var_builtin_reg, var_boot_env, var_bname));
let var_vpack = rng.name(); let var_vsel = rng.name(); let var_rsf = rng.name(); let var_rgf = rng.name(); let var_vsf = rng.name(); let var_vgf = rng.name();
out.push_str(&format!(" {}={{}}; {}={{{}}}; {}={{}}; ", var_venv, var_envstk, var_boot_env, var_bootset));
out.push_str(&format!("local {}={}[\"select\"] or select; local {}=function(...) return {{n={}('#',...),...}} end; {}=function(p_,e_,uv_,...) return {}(execute(p_,e_,uv_,...)) end; ", var_vsel, var_boot_env, var_vpack, var_vsel, var_vexec, var_vpack));
out.push_str(&format!("local {}={}[\"setfenv\"]; local {}={}[\"getfenv\"]; ", var_rsf, var_boot_env, var_rgf, var_boot_env));
out.push_str(&format!("local {}={} and function(f,t) if type(f)==\"function\" and {}[f]~=nil then if type(t)==\"table\" then {}[f]=t; return f end; return {}(f,t) end; if type(f)==\"number\" and f>=1 then local i_= #{}-f+1; if {}[i_]~=nil then {}[i_]=t; return f end; return f end; return {}(f,t) end; ", var_vsf, var_rsf, var_venv, var_venv, var_rsf, var_envstk, var_envstk, var_envstk, var_rsf));
out.push_str(&format!("local {}={} and function(f) if f==nil then f=1 end; if type(f)==\"number\" then if f==0 then return {}(0) end; return {}[#{}-f+1] end; if type(f)==\"function\" and {}[f]~=nil then return {}[f] end; return {}(f) end; ", var_vgf, var_rgf, var_rgf, var_envstk, var_envstk, var_venv, var_venv, var_rgf));
out.push_str(&format!("if {} then {}[\"setfenv\"]={} end; if {} then {}[\"getfenv\"]={} end; ", var_vsf, var_venv, var_vsf, var_vgf, var_venv, var_vgf));
let builtin_helper = rng.name();
let builtin_helper_method = rng.name();
let builtin_getter_method = rng.name();
let builtin_setter_method = rng.name();
out.push_str(&format!(
    "local {h}={{t={reg},e={benv},d={dec},s={gs}}};{h}.{method}=function(self,slot_,li_,ri_)local n_=self.d(self.s[li_],ri_);local v_=self.e[n_];if v_==nil and getgenv then v_=getgenv()[n_] end;self.t[slot_]=v_ end;{h}.{gmethod}=function(self,nm) return function(e) local v=e[nm]; if v==nil and getgenv then v=getgenv()[nm] end; return v end end;{h}.{smethod}=function(self,nm) return function(e,val) e[nm]=val; if getgenv then getgenv()[nm]=val end end end;",
    h = builtin_helper, method = builtin_helper_method, gmethod = builtin_getter_method, smethod = builtin_setter_method, reg = var_builtin_reg, benv = var_boot_env, dec = fn_dec_str, gs = global_strings
));
for (i, _name) in Opcodes::builtins::BUILTIN_NAMES.iter().enumerate() {
    let slot = builtin_slot_perm[i];
    let raw_idx = builtin_pool_indices[i];
    let lua_idx = raw_idx + 1;
    out.push_str(&format!("{}:{}({},{},{});", builtin_helper, builtin_helper_method, slot + 1, lua_idx, raw_idx));
}
let n_real = global_boot.len();
let n_decoy = decoy_entries.len();
let mut emission = std::mem::take(&mut global_boot);
emission.extend(decoy_entries);
rng.shuffle(&mut emission);
if !emission.is_empty() {
out.push_str(&format!(" {} = {{}}; {} = {{}}; ", gget, gset));
for (raw_idx, aliases) in &emission {
let lua_idx = raw_idx + 1;
out.push_str(&format!(
"{}={}({}[{}],{}); ",
var_bname, fn_dec_str, global_strings, lua_idx, raw_idx
));
for slot in aliases {
let alias_obf = rng.obfuscate_num(*slot as i64, 1, &keys);
out.push_str(&format!(
"{}[{}]={}:{}({}); ",
gget, alias_obf, builtin_helper, builtin_getter_method, var_bname
));
out.push_str(&format!(
"{}[{}]={}:{}({}); ",
gset, alias_obf, builtin_helper, builtin_setter_method, var_bname
));
}
}
}
let fu = rng.name();
out.push_str(" ");
let gate_ta=rng.obfuscate_num(ticket_a as i64,2,&keys);let gate_tb=rng.obfuscate_num(ticket_b as i64,2,&keys);
let mut gate_string_exprs=Vec::new();for(i,(token,_))in gate_string_defs.iter().enumerate(){let idx=gate_string_indices[i];let expr=format!("{}({}[{}],{})",fn_dec_str,global_strings,idx+1,idx);gate_string_exprs.push((token.to_string(),expr));}gate_string_exprs.push(("__DEBUG_INFO__".to_string(),var_debug_info.clone()));
let gate_source=EnvGate::host_source(&var_gate_delta,&fn_execute,&var_boot_env,&var_l,&boot_chunk_var,&gate_string_exprs,&gate_ta,&gate_tb,pcall_fail,external);
out.push_str(&gate_source);
out = rewrite_library_tokens(&out, &library_rewrites);
out.push_str(&format!(" end,{}=function(x) {}x:{}({}) end",fu,if external { "return " } else { "" },wai,library_arguments));
out.push_str(&format!(" }}):{}()", fu));
(out, external_payload)
}
}