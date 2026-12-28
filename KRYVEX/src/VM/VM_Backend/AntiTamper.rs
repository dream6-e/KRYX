// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
use rand::{Rng, thread_rng};
use std::collections::{HashMap, HashSet};

pub struct AntiTamperResult {
    pub setup: String,
    pub guards: Vec<String>,
    pub trigger: String,
    pub expected_final: i64,
    pub dec_fn: String,
    pub res_fn: String,
    pub keys: HashMap<String, u32>,
}

fn rand_var() -> String {
    let mut rng = thread_rng();
    let len = rng.gen_range(7..=12);
    let chars: Vec<char> = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"
        .chars()
        .collect();
    (0..len)
        .map(|_| chars[rng.gen_range(0..chars.len())])
        .collect()
}

fn random_string() -> String {
    let mut rng = thread_rng();
    let len = rng.gen_range(8..=16);
    let chars: Vec<char> = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"
        .chars()
        .collect();
    (0..len)
        .map(|_| chars[rng.gen_range(0..chars.len())])
        .collect()
}


fn poly_hash(s: &str) -> u32 {
    let mut h: u32 = 5381;
    for b in s.bytes() { h = h.wrapping_mul(33).wrapping_add(b as u32); }
    h
}

fn rol32(x: u32, n: u32) -> u32 { x.rotate_left(n) }

fn pool_step(st: &mut [u32; 4], g: u32, r1: u32, r2: u32) -> u32 {
    let a = rol32(st[0] ^ st[2], r1).wrapping_add(g);
    let b = st[1].wrapping_add(a).rotate_left(r2);
    let c = st[2] ^ b.wrapping_add(0x9E3779B9);
    let d = st[3].wrapping_add(c).rotate_left(5);
    st[0] = a;
    st[1] = b;
    st[2] = c;
    st[3] = d;
    a ^ c ^ d
}

fn shuffle_vec(vec: &mut Vec<usize>) {
    let mut rng = thread_rng();
    for i in (1..vec.len()).rev() {
        let j = rng.gen_range(0..=i);
        vec.swap(i, j);
    }
}

pub fn generate_split(use_debug: bool, key_var: &str) -> AntiTamperResult {
    generate_split_with_extra(use_debug, key_var, &[])
}

pub fn generate_split_with_extra(use_debug: bool, key_var: &str, extra: &[String]) -> AntiTamperResult {
    let mut rng = thread_rng();

    let v_env = rand_var();
    let v_net = rand_var();
    let v_crash = rand_var();
    let v_dec = rand_var();
    let v_res = rand_var();
    let v_pool = rand_var();

    const ARX_C: u32 = 0x9E3779B9;
    let secret_a: u32 = rng.gen_range(1..=u32::MAX);
    let secret_b: u32 = rng.gen_range(1..=u32::MAX);
    let r1: u32 = rng.gen_range(5..=13);
    let r2: u32 = rng.gen_range(11..=21);

    // 每个表项独立的 ARX 流加密 + 掩码头，池值保存为普通 u32 数字数组
    let strings = vec![
        "debug", "pcall", "sethook", "gethook", "getinfo", "C", "string", "dump", "error", "info",
        "math", "traceback", "profilebegin", "profileend", "getlocal", "setlocal", "getupvalue",
        "setupvalue", "upvalueid", "upvaluejoin", "getmetatable", "setmetatable", "getregistry",
        "getfenv", "setfenv",
    ];
    let mut pool_entries = Vec::new();
    let rand_str = random_string();
    let mut all_plain: Vec<String> = strings.iter().map(|x| (*x).to_string()).collect();
    all_plain.push(rand_str.clone());
    all_plain.extend(extra.iter().cloned());
    let mut seen = HashSet::new();
    all_plain.retain(|s| seen.insert(s.clone()));
    let mut keys = HashMap::new();
    let mut used_ids = HashSet::new();
    for plain in &all_plain {
        let id = loop { let v: u32 = rng.gen_range(1..=u32::MAX); if used_ids.insert(v) { break v; } };
        keys.insert(plain.clone(), id);
        let hash = id;
        let sa: u32 = rng.gen_range(1..=u32::MAX);
        let mut sb: u32 = rng.gen_range(1..=u32::MAX);
        let nonce: u32 = rng.gen_range(1..=u32::MAX);
        if sa == sb { sb = sb.wrapping_add(ARX_C); }
        let bytes = plain.as_bytes();
        let mut nums = vec![
            (sa ^ secret_a).to_string(),
            (sb ^ secret_b).to_string(),
            nonce.to_string(),
            (bytes.len() as u32).to_string(),
        ];
        let mut st = [
            sa ^ nonce ^ 0x243F6A88,
            sb ^ hash ^ 0x85A308D3,
            sa.wrapping_add(nonce) ^ 0x13198A2E,
            sb.wrapping_add(hash) ^ 0x03707344,
        ];
        let mut pos = 0usize;
        let mut step: u32 = 0;
        while pos + 4 <= bytes.len() {
            let w = u32::from_le_bytes([bytes[pos], bytes[pos+1], bytes[pos+2], bytes[pos+3]]);
            nums.push((w ^ pool_step(&mut st, step, r1, r2)).to_string());
            pos += 4;
            step = step.wrapping_add(1);
        }
        if pos < bytes.len() {
            let mut tail = [0u8; 4];
            tail[..bytes.len()-pos].copy_from_slice(&bytes[pos..]);
            let w = u32::from_le_bytes(tail) ^ pool_step(&mut st, step, r1, r2);
            nums.push(w.to_string());
        }
        pool_entries.push(format!("[{}]={{{}}}", id, nums.join(",")));
    }
    let pool_data = pool_entries.join(",");

    let mut setup = String::new();
    // 使用 getgenv() 完美适配 Roblox 执行器全局环境
    setup.push_str(&format!(
        "local {} = getgenv and getgenv() or getfenv and getfenv() or _ENV or _G or {{}};\n",
        v_env
    ));

    // 纯物理爆栈导致卡死，无视 Roblox 的 string.rep / 内存上限等沙盒过滤
    setup.push_str(&format!(
    "local function {}() \
        local j,s,k,v=_ENV,false;local t={{}};local p=type;if not k then v=s end;if p(t)~=\"table\" then p=j end;repeat p={{}} until v; \
         local function f() pcall(f) pcall(f) end; \
         pcall(f); \
     local function we(x) return not x end;local gd if we(gd) then while we(s) do end;end \
     end;\n",
    v_crash
));
    setup.push_str(&format!("local {} = {{{}}};\n", v_pool, pool_data));
    let v_cache = rand_var();
    setup.push_str(&format!("local {}={{}};\n", v_cache));
    setup.push_str(&format!(
        "local function {}(h) \
            local cv_={}[h]; if cv_ then return cv_ end; \
            local e_={}[h]; if not e_ then return nil end; \
            local M_=4294967296; \
            local function rol_(x_,n_) return bit32.bor(bit32.lshift(x_,n_),bit32.rshift(x_,32-n_)) end; \
            local h0_,h1_,n_,ln_=e_[1],e_[2],e_[3],e_[4]; \
            local a0_=bit32.bxor(h0_,{}); local b0_=bit32.bxor(h1_,{}); \
            local s0_=bit32.bxor(bit32.bxor(a0_,n_),0x243F6A88); \
            local s1_=bit32.bxor(bit32.bxor(b0_,h),0x85A308D3); \
            local s2_=bit32.bxor((a0_+n_)%M_,0x13198A2E); \
            local s3_=bit32.bxor((b0_+h)%M_,0x03707344); \
            local function g_(k_) \
                local a_=(rol_(bit32.bxor(s0_,s2_),{})+k_)%M_; \
                local b_=rol_((s1_+a_)%M_,{}); \
                local c_=bit32.bxor(s2_,(b_+{})%M_); \
                local d_=rol_((s3_+c_)%M_,5); \
                s0_,s1_,s2_,s3_=a_,b_,c_,d_; \
                return bit32.bxor(bit32.bxor(a_,c_),d_); \
            end; \
            local out_={{}}; \
            for j_=5,#e_ do \
                local dw_=bit32.bxor(e_[j_],g_(j_-5)); \
                out_[#out_+1]=string.pack('<I4',dw_); \
            end; \
            local res_=string.sub(table.concat(out_),1,ln_); {}[h]=res_; return res_; \
         end;\n",
        v_dec, v_cache, v_pool, secret_a, secret_b, r1, r2, ARX_C, v_cache
    ));
    setup.push_str(&format!(
        "local function {}(h) \
            local xc,yu=true;local s = {}(h); if not s then return yu end; \
             return xc and {}[s]; \
         end;\n",
        v_res, v_dec, v_env
    ));
    setup.push_str(&format!("local {}={{}};\n", v_net));

    let mut current_expected: i64 = rng.gen_range(1000..9999);
    let initial_token = current_expected;

    let mut guards_indices = vec![0, 1, 2, 3, 4, 5, 7];
    shuffle_vec(&mut guards_indices);
    guards_indices.push(6);
    shuffle_vec(&mut guards_indices);

    let mut guards_code = Vec::new();

    let key_of = |name: &str| *keys.get(name).unwrap();
    let rand_key = key_of(&rand_str);
    for i in 0..guards_indices.len() {
        let delta = rng.gen_range(10..99);
        let guard_type = guards_indices[i];

        let next_good = if i == guards_indices.len() - 1 {
            format!("return k+{}", delta)
        } else {
            format!("return {}[{}](k+{})", v_net, i + 1, delta)
        };

        let next_bad = if i == guards_indices.len() - 1 {
            format!("return k-{}", rng.gen_range(100..999))
        } else {
            format!("return {}[{}](k-{})", v_net, i + 1, rng.gen_range(100..999))
        };

        let mut check_code = String::new();
        match guard_type {
            0 => {
                let fnv_pcall = key_of("pcall");
                let fnv_string = key_of("string");
                let fnv_math = key_of("math");
                // 用哈希组精确取值校验，避免受 pairs 迭代 __index 失效的影响
                check_code = format!(
                    "local sc_val = 0; \
                     local chk = {{{}, {}, {}}}; \
                     for idx = 1, 3 do \
                         if type({}(chk[idx])) ~= 'nil' then sc_val = sc_val + 1 end \
                     end; \
                     if sc_val ~= 3 then {} else {} end\n",
                    fnv_pcall, fnv_string, fnv_math, v_res, next_bad, next_good
                );
            }
            1 => {
                let hash_pcall = key_of("pcall");
                check_code = format!(
                    "local z = setmetatable({{}}, {{ \
                        [\"__\"..\"add\"]=function(a_)return a_ end, \
                        [\"__\"..\"sub\"]=function(a_)return a_ end, \
                        [\"__\"..\"mul\"]=function(a_)return a_ end, \
                        [\"__\"..\"call\"]=function(...)return ... end \
                     }}); \
                     local p={}({}); if not p then {} else \
                     local st,r=p(function() local x=z+z-z*z; local y=z(z); return x==z and y==z end); \
                     if not st or not r then {} else {} end end\n",
                    v_res, hash_pcall, next_bad, next_bad, next_good
                );
            }
            2 => {
                if use_debug {
                    let hash_debug = key_of("debug");
                    let hash_pcall = key_of("pcall");
                    let hash_sethook = key_of("sethook");
                    let hash_gethook = key_of("gethook");
                    let hash_info = key_of("info");
                    // Luau Roblox 自适应：如果没有 sethook，探测 info（Luau特征），符合则放行
                    check_code = format!(
                        "local d_={}({}); local p={}({}); \
                         if not (d_ and p) then {} else \
                         local sh = d_[{}({})]; local gh = d_[{}({})]; \
                         if not (sh and gh) then \
                             if d_[{}({})] then {} else {} end \
                         else \
                             local ok, h = p(gh); \
                             if not ok then {} else \
                             local c_ = 0; local ok2 = p(sh, function() c_=c_+1 end, string_char(99)); \
                             if not ok2 then {} else \
                             local function tmp() end; tmp(); p(sh); \
                             if c_ < 1 then {} else {} end end end end end\n",
                        v_res,
                        hash_debug,
                        v_res,
                        hash_pcall,
                        next_bad,
                        v_dec,
                        hash_sethook,
                        v_dec,
                        hash_gethook,
                        v_dec,
                        hash_info,
                        next_good,
                        next_bad,
                        next_bad,
                        next_bad,
                        next_bad,
                        next_good
                    );
                } else {
                    check_code = format!("{}\n", next_good);
                }
            }
            3 => {
                if use_debug {
                    let hash_debug = key_of("debug");
                    let hash_pcall = key_of("pcall");
                    let hash_getinfo = key_of("getinfo");
                    let hash_info = key_of("info");
                    let hash_C = poly_hash("C");
                    check_code = format!(
                        "local d_={}({}); local p={}({}); \
                         if not (d_ and p) then {} else \
                         local gi = d_[{}({})]; \
                         if not gi then \
                             if d_[{}({})] then {} else {} end \
                         else \
                             local ok, inf = p(gi, p); \
                             if not ok or type(inf)~='table' then {} else \
                             local w=inf.what; local h=5381; \
                             for idx=1,#w do h=(h*33+string_byte(w,idx))%4294967296 end; \
                             if h~={} then {} else {} end end end end\n",
                        v_res,
                        hash_debug,
                        v_res,
                        hash_pcall,
                        next_bad,
                        v_dec,
                        hash_getinfo,
                        v_dec,
                        hash_info,
                        next_good,
                        next_bad,
                        next_bad,
                        hash_C,
                        next_bad,
                        next_good
                    );
                } else {
                    check_code = format!("{}\n", next_good);
                }
            }
            4 => {
                let hash_pcall = key_of("pcall");
                let hash_error = key_of("error");
                check_code = format!(
                    "local p={}({}); local e={}({}); \
                     if not p or not e then {} else \
                     local st, r = p(function() e(1) end); \
                     if st then {} else {} end end\n",
                    v_res, hash_pcall, v_res, hash_error, next_bad, next_bad, next_good
                );
            }
            5 => {
                let hash_string = key_of("string");
                let hash_pcall = key_of("pcall");
                let hash_dump = key_of("dump");
                let hash_debug = key_of("debug");
                let hash_info = key_of("info");
                check_code = format!(
                    "local s={}({}); local p={}({}); local d_={}({}); \
                     if not (s and p) then {} else \
                     local du=s[{}({})]; \
                     if not du then \
                         if d_ and d_[{}({})] then {} else {} end \
                     else \
                         local st = p(du, function() end); \
                         if not st then \
                             if d_ and d_[{}({})] then {} else {} end \
                         else \
                             {} \
                         end \
                     end end\n",
                    v_res,
                    hash_string,
                    v_res,
                    hash_pcall,
                    v_res,
                    hash_debug,
                    next_bad,
                    v_dec,
                    hash_dump,
                    v_dec,
                    hash_info,
                    next_good,
                    next_bad,
                    v_dec,
                    hash_info,
                    next_good,
                    next_bad,
                    next_good
                );
            }
            6 => {
                check_code = format!(
                    "local t=false; local v1=1; local o={}; \
                     t = o and o==v1; \
                     if t then {} else {} end\n",
                    rng.gen_range(100..999),
                    next_bad,
                    next_good
                );
            }
            7 => {
                check_code = format!(
                    "local e={}; \
                     if type(e)~='table' then {} else \
                     local p=setmetatable({{}}, {{ \
                        [\"__\"..\"tostring\"]={}, \
                        [\"__\"..\"index\"]={}, \
                        [\"__\"..\"newindex\"]={}, \
                        [\"__\"..\"call\"]={} \
                     }}); \
                     pcall(function() e[{}({})]=p end); \
                     {} end\n",
                    v_env,
                    next_bad,
                    v_crash,
                    v_crash,
                    v_crash,
                    v_crash,
                    v_dec,
                    rand_key,
                    next_good
                );
            }
            _ => {
                check_code = format!("{}\n", next_good);
            }
        }

        current_expected += delta;
        let single_guard_raw = format!("{}[{}]=function(k)\n{}end;\n", v_net, i, check_code);
        let minified_guard = minify_lua(&single_guard_raw);
        guards_code.push(minified_guard);
    }

    let v_jump = rand_var();
    let mut trigger = String::new();
    trigger.push_str(&format!("{}={}[0]({});\n", key_var, v_net, initial_token));
    trigger.push_str(&format!(
        "local {} = setmetatable({{}}, {{ [\"__\"..\"index\"] = function() return {} end }});\n",
        v_jump, v_crash
    ));
    trigger.push_str(&format!(
        "{}[{}] = function() end;\n",
        v_jump, current_expected
    ));
    trigger.push_str(&format!("{}[{}]();\n", v_jump, key_var));

    AntiTamperResult {
        setup: minify_lua(&setup),
        guards: guards_code,
        trigger: minify_lua(&trigger),
        expected_final: current_expected,
        dec_fn: v_dec,
        res_fn: v_res,
        keys,
    }
}

fn minify_lua(code: &str) -> String {
    code.lines()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .collect::<Vec<&str>>()
        .join(" ")
        .replace("= ", "=")
        .replace(" =", "=")
        .replace(" + ", "+")
        .replace(" - ", "-")
        .replace(" == ", "==")
        .replace(" ~= ", "~=")
}
