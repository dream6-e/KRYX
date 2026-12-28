// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
use rand::{Rng, SeedableRng, random, rngs::StdRng};
use std::time::SystemTime;

use crate::VM::VM_Backend::Generator::GenRng;
use crate::VM::VM_Backend::Sandbox::generate_sandbox;
use crate::VM::cf_wrap;

struct SimpleRng {
    rng: StdRng,
}

impl SimpleRng {
    fn new(seed: u32) -> Self {
        let seed_val = if seed == 0 {
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(0)
        } else {
            let t = SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(0);
            t ^ (seed as u64)
        };

        Self {
            rng: StdRng::seed_from_u64(seed_val),
        }
    }

    fn next(&mut self) -> u32 {
        self.rng.random()
    }

    fn next_range(&mut self, min: usize, max: usize) -> usize {
        if min >= max {
            return min;
        }
        self.rng.random_range(min..max)
    }
}

pub struct Packer;

impl Packer {
    pub fn pack(input: &[u8], vm_rng: &mut GenRng) -> (String, String, String, usize) {
        let seed = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u32)
            .unwrap_or(0xDEADBEEF);
        let mut rng = SimpleRng::new(seed);
        let mut keys = Vec::new();
        for _ in 0..16 {
            keys.push((rng.next() & 0xFF) as u8);
        }
        let sandbox = generate_sandbox("kryvex");
        let compressed_sb = Self::encode_stream(sandbox.payload.as_bytes());
        let encrypted_sb = Self::xor_stream_with_keys(&compressed_sb, &keys);
        let b85_sb = Self::base85_encode_mixed(&encrypted_sb);

        let lz4_main = Self::encode_stream(input);
        let compressed_main = if lz4_main.len() + 5 >= input.len() {
            let mut w = Vec::with_capacity(input.len() + 5);
            w.push(0u8);
            w.extend_from_slice(&(input.len() as u32).to_le_bytes());
            w.extend_from_slice(input);
            w
        } else {
            let mut w = Vec::with_capacity(lz4_main.len() + 1);
            w.push(1u8);
            w.extend_from_slice(&lz4_main);
            w
        };
        let encrypted_main = Self::xor_stream_with_keys(&compressed_main, &keys);
        let b85_main = Self::base85_encode_mixed(&encrypted_main);

        let lua_payload = format!("{}~{}", b85_sb, b85_main);
        // 长括号 padding 选择：载荷字母表为 0x21..0x75（含 ']'(0x5D) 与 '='(0x3D)），
        // 可能含 `]={k}]` 破坏长括号；选最小 k≥1 使终止符不出现，形态随载荷自适应。
        let mut pad = 1usize;
        while lua_payload.contains(&format!("]{}]", "=".repeat(pad))) {
            pad += 1;
        }

        let (decoder_script, entry_func) = Self::build_decoder(&keys, vm_rng);
        (lua_payload, decoder_script, entry_func, pad)
    }

    fn encode_stream(input: &[u8]) -> Vec<u8> {
        // LZ4 block format: token(litlen<<4 | matchcode) + litlen ext + literals
        // + offset u16le + matchlen ext; sequence ends with literals only.
        // min match 4 (2B offset beats 4 literal bytes); literals buffered into runs
        // so incompressible data pays ~1 token byte per run instead of per-byte flags.
        // Parsing is lazy (1-step) with a deeper chain for small inputs (sandbox).
        let len = input.len();
        if len == 0 {
            return Vec::new();
        }
        const HASH_BITS: u32 = 16;
        const MIN_MATCH: usize = 4;
        let max_chain: usize = if len <= 16384 { 256 } else { 64 };
        let mut head: Vec<i32> = vec![-1; 1 << HASH_BITS];
        let mut prev: Vec<i32> = vec![-1; len];
        let hash_at = |i: usize| -> usize {
            let v = u32::from_le_bytes([input[i], input[i + 1], input[i + 2], input[i + 3]]);
            (v.wrapping_mul(0x9E37_79B1) >> (32 - HASH_BITS)) as usize
        };
        fn find_best(
            input: &[u8],
            head: &[i32],
            prev: &[i32],
            i: usize,
            max_chain: usize,
        ) -> (usize, usize) {
            const HASH_BITS: u32 = 16;
            let hash = |p: usize| -> usize {
                let v = u32::from_le_bytes([input[p], input[p + 1], input[p + 2], input[p + 3]]);
                (v.wrapping_mul(0x9E37_79B1) >> (32 - HASH_BITS)) as usize
            };
            let mut best_len = 0usize;
            let mut best_off = 0usize;
            let max_span = input.len() - i;
            let mut cand = head[hash(i)];
            let mut chain = 0usize;
            while cand >= 0 && chain < max_chain {
                let c = cand as usize;
                let off = i - c;
                if off > 65535 {
                    break;
                }
                if input[c + best_len] == input[i + best_len] {
                    let mut l = 0usize;
                    while l < max_span && input[c + l] == input[i + l] {
                        l += 1;
                    }
                    if l > best_len {
                        best_len = l;
                        best_off = off;
                        if l >= max_span {
                            break;
                        }
                    }
                }
                cand = prev[c];
                chain += 1;
            }
            (best_len, best_off)
        }
        fn push_ext(output: &mut Vec<u8>, mut rem: usize) {
            while rem >= 255 {
                output.push(255);
                rem -= 255;
            }
            output.push(rem as u8);
        }
        let mut output: Vec<u8> = Vec::with_capacity(len + len / 16 + 16);
        let mut anchor = 0usize;
        let mut i = 0usize;
        while i + MIN_MATCH <= len {
            let (best_len, best_off) = find_best(input, &head, &prev, i, max_chain);
            {
                let h = hash_at(i);
                prev[i] = head[h];
                head[h] = i as i32;
            }
            if best_len >= MIN_MATCH {
                // lazy evaluation: a longer match starting at i+1 wins over emitting here
                let mut deferred = false;
                if i + 1 + MIN_MATCH <= len {
                    let (nlen, _) = find_best(input, &head, &prev, i + 1, max_chain);
                    if nlen > best_len {
                        deferred = true;
                    }
                }
                if deferred {
                    i += 1;
                    continue;
                }
                let litlen = i - anchor;
                let ml_code = best_len - MIN_MATCH;
                let mut token = (std::cmp::min(litlen, 15) << 4) as u8;
                if ml_code < 15 {
                    token |= ml_code as u8;
                }
                output.push(token);
                if litlen >= 15 {
                    push_ext(&mut output, litlen - 15);
                }
                output.extend_from_slice(&input[anchor..i]);
                output.extend_from_slice(&(best_off as u16).to_le_bytes());
                if ml_code >= 15 {
                    push_ext(&mut output, ml_code - 15);
                }
                let end = i + best_len;
                let mut pp = i + 1;
                while pp < end && pp + 3 < len {
                    let h = hash_at(pp);
                    prev[pp] = head[h];
                    head[h] = pp as i32;
                    pp += 1;
                }
                i = end;
                anchor = i;
            } else {
                i += 1;
            }
        }
        let litlen = len - anchor;
        if litlen > 0 || output.is_empty() {
            output.push((std::cmp::min(litlen, 15) << 4) as u8);
            if litlen >= 15 {
                push_ext(&mut output, litlen - 15);
            }
            output.extend_from_slice(&input[anchor..]);
        }
        output
    }

    fn xor_stream_with_keys(input: &[u8], keys: &[u8]) -> Vec<u8> {
        let mut output = Vec::new();
        for (i, &b) in input.iter().enumerate() {
            output.push(b ^ keys[i % 16]);
        }
        output
    }

    /// sample2 风格的自研混合进制编码（Ascii85 形态）：
    /// 每 4 字节 -> 5 个字符，字符 = 0x21 + 数字（'!'..'u'，跳过容器不允许的字符并不可能，
    /// 因为 0x21..0x75 全部可直接置于长括号内；长括号 padding 由 pack() 自适应选择）。
    /// 解码侧直接 byte - 0x21 做混合进制还原：v = b1 + b2*85 + b3*85^2 + b4*85^3 + b5*85^4，
    /// 输出小端字节序。余数：3 字节 -> 4 字符、2 字节 -> 3 字符、1 字节 -> 2 字符。
    fn base85_encode_mixed(input: &[u8]) -> String {
        let mut encoded = String::with_capacity(input.len() / 4 * 5 + 8);
        let mut i = 0;
        while i + 4 <= input.len() {
            let v = ((input[i] as u32) << 24)
                | ((input[i + 1] as u32) << 16)
                | ((input[i + 2] as u32) << 8)
                | (input[i + 3] as u32);
            // 小端数字序（低权重先行）：c1=v%85, c2=(v/85)%85, ..., c5=v/85^4
            let mut rem = v;
            for _ in 0..5 {
                encoded.push((0x21 + (rem % 85) as u8) as char);
                rem /= 85;
            }
            i += 4;
        }
        let rem = input.len() - i;
        if rem == 3 {
            let v =
                ((input[i] as u32) << 16) | ((input[i + 1] as u32) << 8) | (input[i + 2] as u32);
            let mut rem2 = v;
            for _ in 0..4 {
                encoded.push((0x21 + (rem2 % 85) as u8) as char);
                rem2 /= 85;
            }
        } else if rem == 2 {
            let v = ((input[i] as u32) << 8) | (input[i + 1] as u32);
            let mut rem2 = v;
            for _ in 0..3 {
                encoded.push((0x21 + (rem2 % 85) as u8) as char);
                rem2 /= 85;
            }
        } else if rem == 1 {
            let v = input[i] as u32;
            encoded.push((0x21 + (v % 85) as u8) as char);
            encoded.push((0x21 + (v / 85) as u8) as char);
        }
        encoded
    }

    fn build_decoder(keys: &[u8], rng: &mut GenRng) -> (String, String) {
        // entry 常量：严格降序、两两间距 ≥100（a>b>c>d），供 cf_wrap 判断条件推算真假
        let vd = rng.range(1, 1500) as i64;
        let vc = vd + rng.range(100, 1500) as i64;
        let vb = vc + rng.range(100, 1500) as i64;
        let va = vb + rng.range(100, 1500) as i64;
        cf_wrap::set_constants(va, vb, vc, vd);
        let f_entry = rng.name();
        let v_data = rng.name();

        let m_bxor = rng.name();
        let m_next = rng.name();
        let m_fast = rng.name();
        let m_init_map = rng.name();
        let m_init_handlers = rng.name();
        let m_run = rng.name();
        let m_main = rng.name();

        // 壳字段：全部内建函数/位运算兜底作为 return ({...}) 壳的字段携带，
        // 正文只通过壳（q）引用，不直接出现 unpack/math.floor 等全局引用。
        let k_un = rng.name();
        let k_ch = rng.name();
        let k_by = rng.name();
        let k_fl = rng.name();
        let k_ins = rng.name();
        let k_cat = rng.name();
        let k_rem = rng.name();
        let k_rev = rng.name();
        let k_lf = rng.name();
        let k_gm = rng.name();

        // 内部状态表字段名：全部随机化。
        // compressor 的重命名门禁（len>4 且非保留成员）会跳过 len<=4 的短字段名
        // 与内建库同名字段，产物中会出现语义变量（map/idx/len/...），因此在模板层
        // 先把这些内部字段名全部替换为随机名；词法扫描在 format! 之后统一做整词替换。
        let f_data = rng.name();
        let f_idx = rng.name();
        let f_kidx = rng.name();
        let f_buf = rng.name();
        let f_res = rng.name();
        let f_bc = rng.name();
        let f_f = rng.name();
        let f_p1 = rng.name();
        let f_p2 = rng.name();
        let f_w = rng.name();
        let f_u = rng.name();
        let f_ptr = rng.name();
        let f_k = rng.name();
        let f_memo = rng.name();
        let f_len = rng.name();
        let f_handlers = rng.name();
        let f_r_flg = rng.name();
        let f_r_vals = rng.name();
        let f_r_len = rng.name();
        let f_tail_flg = rng.name();
        let f_unpack = rng.name();
        let f_char = rng.name();
        let f_byte = rng.name();
        let f_floor = rng.name();
        let f_insert = rng.name();
        let f_concat = rng.name();
        let f_remove = rng.name();
        let f_reverse = rng.name();
        let f_db = rng.name();
        let f_kbuf = rng.name();


        // 每个 handler 的所有功能语句都被包进随机控制流（cf_wrap）
        // 蹦床式状态机：handler 直接返回下一状态号（1..10），0 表示结束（回传 s.r_vals[1]）。
        let mut handlers_init = Vec::new();
        let finish_wrap = |rng: &mut GenRng| {
            cf_wrap::wrap_all(
                &[
                    "s.r_flg = true;".into(),
                    "s.r_vals = {s.concat(s.res)};".into(),
                    "s.r_len = 1;".into(),
                ],
                rng,
            )
        };
        handlers_init.push(format!(
            "s.handlers[1] = function(inst) {} return 2; end;",
            cf_wrap::wrap_all(&["s.res = {};".into()], rng)
        ));
        handlers_init.push(format!(
            "s.handlers[2] = function(inst) {} if not s.tk then {} return 0; end; {} if s.ll == 15 then return 11; end; return 4; end;",
            cf_wrap::wrap_all(&[format!("s.tk = q:{}(s);", m_next)], rng),
            finish_wrap(rng),
            cf_wrap::wrap_all(&["s.ll = s.floor(s.tk / 16);".into()], rng),
        ));
        handlers_init.push(format!(
            "s.handlers[11] = function(inst) {} if not s.e then {} return 0; end; {} if s.e == 255 then return 11; end; return 4; end;",
            cf_wrap::wrap_all(&[format!("s.e = q:{}(s);", m_next)], rng),
            finish_wrap(rng),
            cf_wrap::wrap_all(&["s.ll = s.ll + s.e;".into()], rng),
        ));
        handlers_init.push(format!(
            "s.handlers[4] = function(inst) if s.ll > 0 then {} if not s.u then {} return 0; end; {} return 4; end; return 5; end;",
            cf_wrap::wrap_all(&[format!("s.u = q:{}(s);", m_next)], rng),
            finish_wrap(rng),
            cf_wrap::wrap_all(
                &[
                    "s.res[#s.res+1] = s.char(s.u);".into(),
                    "s.ll = s.ll - 1;".into(),
                ],
                rng
            ),
        ));
        handlers_init.push(format!(
            "s.handlers[5] = function(inst) {} if not s.ol then {} return 0; end; return 6; end;",
            cf_wrap::wrap_all(&[format!("s.ol = q:{}(s);", m_next)], rng),
            finish_wrap(rng),
        ));
        handlers_init.push(format!(
            "s.handlers[6] = function(inst) {} if not s.oh then {} return 0; end; {} if (s.tk % 16) == 15 then return 12; end; return 9; end;",
            cf_wrap::wrap_all(&[format!("s.oh = q:{}(s);", m_next)], rng),
            finish_wrap(rng),
            cf_wrap::wrap_all(&["s.ml = (s.tk % 16) + 4;".into()], rng),
        ));
        handlers_init.push(format!(
            "s.handlers[12] = function(inst) {} if not s.e then {} return 0; end; {} if s.e == 255 then return 12; end; return 9; end;",
            cf_wrap::wrap_all(&[format!("s.e = q:{}(s);", m_next)], rng),
            finish_wrap(rng),
            cf_wrap::wrap_all(&["s.ml = s.ml + s.e;".into()], rng),
        ));
        handlers_init.push(format!(
            "s.handlers[9] = function(inst, iter) {} {} while {} do if iter >= s.ml then break end; {} {} end; return 2; end;",
            cf_wrap::wrap_all(&["s.ptr = #s.res - (s.oh * 256 + s.ol) + 1;".into()], rng),
            cf_wrap::wrap_all(&["iter = 0;".into()], rng),
            cf_wrap::const_true(rng),
            cf_wrap::wrap_all(&["s.res[#s.res+1] = s.res[s.ptr + iter];".into()], rng),
            cf_wrap::wrap_all(&["iter = iter + 1;".into()], rng),
        ));

        let n_handlers = handlers_init.len();
        let mut handlers_states: Vec<usize> = (1..=n_handlers + 1).collect();
        for i in (1..handlers_states.len()).rev() {
            let j = rng.range(0, i + 1);
            handlers_states.swap(i, j);
        }

        let mut init_handlers_loop = String::new();
        init_handlers_loop.push_str(&format!(
            "st={};while {} do ",
            handlers_states[0],
            cf_wrap::const_true(rng)
        ));
        for (i, h) in handlers_init.iter().enumerate() {
            let curr_st = handlers_states[i];
            let next_st = handlers_states[i + 1];
            // 每个状态分支用独立的 if...end，避免 elseif 链中间插入 st=Y; 语句导致语法错误
            init_handlers_loop.push_str(&format!(
                "if st=={} then {}st={}; end;",
                curr_st, h, next_st
            ));
        }
        init_handlers_loop.push_str("break; end;");

        // 蹦床驱动：整数状态在 handlers 数组间跳转，handler 返回下一状态号（0=结束）。
        let router_code = "local st__ = 1; while st__ > 0 do st__ = s.handlers[st__](0); end; return s.r_vals[1];".to_string();

        let num_key_parts = rng.range(3, 7);
        let mut key_boundaries = Vec::new();
        for _ in 0..num_key_parts.saturating_sub(1) {
            key_boundaries.push(rng.range(1, keys.len()));
        }
        key_boundaries.sort_unstable();
        key_boundaries.dedup();
        let mut kb = vec![0];
        kb.extend(key_boundaries);
        if *kb.last().unwrap() != keys.len() {
            kb.push(keys.len());
        }

        let mut key_parts_exprs = Vec::new();
        let num_actual_key_parts = kb.len() - 1;
        for i in 0..num_actual_key_parts {
            let start = kb[i];
            let end = kb[i + 1];
            let part_bytes = &keys[start..end];
            let method = rng.range(0, 2);
            let expr = match method {
                0 => {
                    let mut char_args = String::new();
                    for (idx, b) in part_bytes.iter().enumerate() {
                        if idx > 0 {
                            char_args.push(',');
                        }
                        char_args.push_str(&b.to_string());
                    }
                    format!("s.char({})", char_args)
                }
                _ => {
                    let mut escaped = String::new();
                    for b in part_bytes {
                        escaped.push_str(&format!("\\{:03}", b));
                    }
                    format!("\"{}\"", escaped)
                }
            };
            key_parts_exprs.push(expr);
        }
        let combined_key_expr = key_parts_exprs.join(",");

        // ===== 解码器函数体：所有功能语句都包进随机控制流（cf_wrap） =====
        let mut sb = String::with_capacity(32768);
        sb.push_str(&format!(
            "\nlocal function {f_entry}({v_data})\n    local _;\n    return ({{\n"
        ));
        // ---------- m_bxor ----------
        sb.push_str(&format!(
            "        {m_bxor} = function(q, s, a_, b_, ra, rb, p, c_, rra, rrb, k_bxor)\n"
        ));
        sb.push_str(&format!(
            "            {}\n",
            cf_wrap::wrap_stmt("c_ = bit32.bxor(a_, b_);", rng)
        ));
        sb.push_str("            local function hg(dr, ...) repeat return c_ or nil until dr end;local df=hg(true)\n");
        sb.push_str("            return df;\n        end,\n");
        // ---------- m_next ----------
        sb.push_str(&format!(
            "        {m_next} = function(q, s, r, c_, e, v, x, y, z, i, d_, b_, k, B, F)\n"
        ));
        sb.push_str(&format!(
            "    {}\n",
            cf_wrap::wrap_stmt("B, F = s.byte, s.floor;", rng)
        ));
        sb.push_str(&format!(
            "    {}\n",
            cf_wrap::wrap_stmt("i, d_, b_, k = s.idx, s.db, s.buf, s.kidx;", rng)
        ));
        sb.push_str("    if #b_ > 0 then\n");
        sb.push_str(&format!(
            "        {}\n",
            cf_wrap::wrap_stmt("r = s.remove(b_, 1);", rng)
        ));
        sb.push_str(&format!(
            "        {}\n",
            cf_wrap::wrap_stmt(&format!("c_ = q:{m_bxor}(s, r, buffer.readu8(s.kbuf, k));"), rng)
        ));
        sb.push_str(&format!(
            "        {}\n",
            cf_wrap::wrap_stmt("s.kidx = (k + 1) % 16;", rng)
        ));
        sb.push_str("        return c_;\n    end;\n");
        sb.push_str("    if i > s.len then return nil end;\n");
        sb.push_str(&format!(
            "    {}\n",
            cf_wrap::wrap_stmt("e = s.len - i + 1;", rng)
        ));
        sb.push_str("    if e >= 5 then\n");
        sb.push_str(&format!("        {}\n", cf_wrap::wrap_stmt("v = (buffer.readu8(d_, i-1)-33) + (buffer.readu8(d_, i)-33)*85 + (buffer.readu8(d_, i+1)-33)*7225 + (buffer.readu8(d_, i+2)-33)*614125 + (buffer.readu8(d_, i+3)-33)*52200625;", rng)));
        sb.push_str(&format!(
            "        {}\n",
            cf_wrap::wrap_stmt(
                "z, y, x = v % 256, F(v / 256) % 256, F(v / 65536) % 256;",
                rng
            )
        ));
        sb.push_str(&format!(
            "        {}\n",
            cf_wrap::wrap_stmt("v = F(v / 16777216);", rng)
        ));
        sb.push_str(&format!(
            "        {}\n",
            cf_wrap::wrap_stmt("b_[1], b_[2], b_[3], b_[4] = v, x, y, z;", rng)
        ));
        sb.push_str(&format!(
            "        {}\n",
            cf_wrap::wrap_stmt("i = i + 5;", rng)
        ));
        sb.push_str("    elseif e >= 4 then\n");
        sb.push_str(&format!("        {}\n", cf_wrap::wrap_stmt("v = (buffer.readu8(d_, i-1)-33) + (buffer.readu8(d_, i)-33)*85 + (buffer.readu8(d_, i+1)-33)*7225 + (buffer.readu8(d_, i+2)-33)*614125;", rng)));
        sb.push_str(&format!(
            "        {}\n",
            cf_wrap::wrap_stmt("y, x = v % 256, F(v / 256) % 256;", rng)
        ));
        sb.push_str(&format!(
            "        {}\n",
            cf_wrap::wrap_stmt("v = F(v / 65536);", rng)
        ));
        sb.push_str(&format!(
            "        {}\n",
            cf_wrap::wrap_stmt("b_[1], b_[2], b_[3] = v, x, y;", rng)
        ));
        sb.push_str(&format!(
            "        {}\n",
            cf_wrap::wrap_stmt("i = i + 4;", rng)
        ));
        sb.push_str("    elseif e >= 3 then\n");
        sb.push_str(&format!(
            "        {}\n",
            cf_wrap::wrap_stmt(
                "v = (buffer.readu8(d_, i-1)-33) + (buffer.readu8(d_, i)-33)*85 + (buffer.readu8(d_, i+1)-33)*7225;",
                rng
            )
        ));
        sb.push_str(&format!(
            "        {}\n",
            cf_wrap::wrap_stmt("x = v % 256;", rng)
        ));
        sb.push_str(&format!(
            "        {}\n",
            cf_wrap::wrap_stmt("v = F(v / 256);", rng)
        ));
        sb.push_str(&format!(
            "        {}\n",
            cf_wrap::wrap_stmt("b_[1], b_[2] = v, x;", rng)
        ));
        sb.push_str(&format!(
            "        {}\n",
            cf_wrap::wrap_stmt("i = i + 3;", rng)
        ));
        sb.push_str("    elseif e >= 2 then\n");
        sb.push_str(&format!(
            "        {}\n",
            cf_wrap::wrap_stmt("v = (buffer.readu8(d_, i-1)-33) + (buffer.readu8(d_, i)-33)*85;", rng)
        ));
        sb.push_str(&format!(
            "        {}\n",
            cf_wrap::wrap_stmt("b_[1] = v;", rng)
        ));
        sb.push_str(&format!(
            "        {}\n",
            cf_wrap::wrap_stmt("i = i + 2;", rng)
        ));
        sb.push_str("    else\n");
        sb.push_str(&format!(
            "        {}\n",
            cf_wrap::wrap_stmt("i = i + 1;", rng)
        ));
        sb.push_str("    end;\n");
        sb.push_str(&format!("    {}\n", cf_wrap::wrap_stmt("s.idx = i;", rng)));
        sb.push_str(&format!(
            "    {}\n",
            cf_wrap::wrap_stmt(&format!("return q:{m_next}(s);"), rng)
        ));
        sb.push_str("        end,\n");
        // ---------- m_fast (direct-buffer Base85+XOR drain + LZ4/stored decode) ----------
        sb.push_str(&format!(r#"        {m_fast} = function(q, s)
            local db = s.db; local n_ = s.len; local kb = s.kbuf;
            local raw = buffer.create(n_ + 8);
            local rp = 0; local kk = 0; local i = 1;
            while i <= n_ do
                local e = n_ - i + 1;
                if e >= 5 then
                    local v = (buffer.readu8(db,i-1)-33) + (buffer.readu8(db,i)-33)*85 + (buffer.readu8(db,i+1)-33)*7225 + (buffer.readu8(db,i+2)-33)*614125 + (buffer.readu8(db,i+3)-33)*52200625;
                    local b0 = v % 256; local b1 = s.floor(v/256) % 256; local b2 = s.floor(v/65536) % 256; local b3 = s.floor(v/16777216);
                    buffer.writeu8(raw, rp, bit32.bxor(b3, buffer.readu8(kb,kk))); kk = (kk+1) % 16; rp = rp + 1;
                    buffer.writeu8(raw, rp, bit32.bxor(b2, buffer.readu8(kb,kk))); kk = (kk+1) % 16; rp = rp + 1;
                    buffer.writeu8(raw, rp, bit32.bxor(b1, buffer.readu8(kb,kk))); kk = (kk+1) % 16; rp = rp + 1;
                    buffer.writeu8(raw, rp, bit32.bxor(b0, buffer.readu8(kb,kk))); kk = (kk+1) % 16; rp = rp + 1;
                    i = i + 5;
                elseif e >= 4 then
                    local v = (buffer.readu8(db,i-1)-33) + (buffer.readu8(db,i)-33)*85 + (buffer.readu8(db,i+1)-33)*7225 + (buffer.readu8(db,i+2)-33)*614125;
                    local b0 = v % 256; local b1 = s.floor(v/256) % 256; local b2 = s.floor(v/65536) % 256;
                    buffer.writeu8(raw, rp, bit32.bxor(b2, buffer.readu8(kb,kk))); kk = (kk+1) % 16; rp = rp + 1;
                    buffer.writeu8(raw, rp, bit32.bxor(b1, buffer.readu8(kb,kk))); kk = (kk+1) % 16; rp = rp + 1;
                    buffer.writeu8(raw, rp, bit32.bxor(b0, buffer.readu8(kb,kk))); kk = (kk+1) % 16; rp = rp + 1;
                    i = i + 4;
                elseif e >= 3 then
                    local v = (buffer.readu8(db,i-1)-33) + (buffer.readu8(db,i)-33)*85 + (buffer.readu8(db,i+1)-33)*7225;
                    local b0 = v % 256; local b1 = s.floor(v/256) % 256;
                    buffer.writeu8(raw, rp, bit32.bxor(b1, buffer.readu8(kb,kk))); kk = (kk+1) % 16; rp = rp + 1;
                    buffer.writeu8(raw, rp, bit32.bxor(b0, buffer.readu8(kb,kk))); kk = (kk+1) % 16; rp = rp + 1;
                    i = i + 3;
                elseif e >= 2 then
                    local v = (buffer.readu8(db,i-1)-33) + (buffer.readu8(db,i)-33)*85;
                    buffer.writeu8(raw, rp, bit32.bxor(v, buffer.readu8(kb,kk))); kk = (kk+1) % 16; rp = rp + 1;
                    i = i + 2;
                else
                    i = i + 1;
                end;
            end;
            local mode = buffer.readu8(raw, 0);
            if mode == 0 then
                local olen = buffer.readu8(raw,1) + buffer.readu8(raw,2)*256 + buffer.readu8(raw,3)*65536 + buffer.readu8(raw,4)*16777216;
                local out = buffer.create(olen);
                buffer.copy(out, 0, raw, 5, olen);
                s.r_vals[1] = buffer.tostring(out);
                return;
            end;
            local ipos = 1; local outlen = 0;
            while ipos < rp do
                local tok = buffer.readu8(raw, ipos); ipos = ipos + 1;
                local ll = s.floor(tok/16); local ml = (tok % 16) + 4;
                if ll == 15 then
                    local e2 = buffer.readu8(raw, ipos); ipos = ipos + 1; ll = ll + e2;
                    while e2 == 255 do e2 = buffer.readu8(raw, ipos); ipos = ipos + 1; ll = ll + e2; end;
                end;
                outlen = outlen + ll; ipos = ipos + ll;
                if ipos >= rp then break end;
                ipos = ipos + 2;
                if (tok % 16) == 15 then
                    local e3 = buffer.readu8(raw, ipos); ipos = ipos + 1; ml = ml + e3;
                    while e3 == 255 do e3 = buffer.readu8(raw, ipos); ipos = ipos + 1; ml = ml + e3; end;
                end;
                outlen = outlen + ml;
            end;
            local out = buffer.create(outlen);
            ipos = 1; local opos = 0;
            while ipos < rp do
                local tok = buffer.readu8(raw, ipos); ipos = ipos + 1;
                local ll = s.floor(tok/16); local ml = (tok % 16) + 4;
                if ll == 15 then
                    local e2 = buffer.readu8(raw, ipos); ipos = ipos + 1; ll = ll + e2;
                    while e2 == 255 do e2 = buffer.readu8(raw, ipos); ipos = ipos + 1; ll = ll + e2; end;
                end;
                buffer.copy(out, opos, raw, ipos, ll); ipos = ipos + ll; opos = opos + ll;
                if ipos >= rp then break end;
                local off = buffer.readu8(raw, ipos) + buffer.readu8(raw, ipos+1)*256; ipos = ipos + 2;
                if (tok % 16) == 15 then
                    local e3 = buffer.readu8(raw, ipos); ipos = ipos + 1; ml = ml + e3;
                    while e3 == 255 do e3 = buffer.readu8(raw, ipos); ipos = ipos + 1; ml = ml + e3; end;
                end;
                if off >= ml then
                    buffer.copy(out, opos, out, opos-off, ml);
                else
                    for j = 0, ml-1 do buffer.writeu8(out, opos+j, buffer.readu8(out, opos-off+j)); end;
                end;
                opos = opos + ml;
            end;
            s.r_vals[1] = buffer.tostring(out);
        end,
"#));
        // ---------- m_init_map ----------
        sb.push_str(&format!(
            "        {m_init_map} = function(q, s, parts, i, kparts, kstr)\n"
        ));
        sb.push_str(&format!(
            "            {}\n",
            cf_wrap::wrap_stmt(&format!("kparts = {{{combined_key_expr}}};"), rng)
        ));
        sb.push_str(&format!(
            "            {}\n",
            cf_wrap::wrap_stmt("kstr = \"\";", rng)
        ));
        sb.push_str(&format!(
            "            {}\n",
            cf_wrap::wrap_stmt("i = 1;", rng)
        ));
        sb.push_str(&format!(
            "            while {} do\n",
            cf_wrap::const_true(rng)
        ));
        sb.push_str(&format!(
            "                if i > {num_actual_key_parts} then break end;\n"
        ));
        sb.push_str(&format!(
            "                {}\n",
            cf_wrap::wrap_stmt("kstr = kstr .. kparts[i];", rng)
        ));
        sb.push_str(&format!(
            "                {}\n",
            cf_wrap::wrap_stmt("i = i + 1;", rng)
        ));
        sb.push_str("            end;\n");
        sb.push_str(&format!(
            "            {}\n",
            cf_wrap::wrap_stmt("i = 1;", rng)
        ));
        sb.push_str(&format!(
            "            while {} do\n",
            cf_wrap::const_true(rng)
        ));
        sb.push_str("                if i > #kstr then break end;\n");
        sb.push_str(&format!(
            "                {}\n",
            cf_wrap::wrap_stmt("s.k[i] = s.byte(kstr, i);", rng)
        ));
        sb.push_str(&format!(
            "                {}\n",
            cf_wrap::wrap_stmt("i = i + 1;", rng)
        ));
        sb.push_str("            end\n");
        sb.push_str(&format!(
            "            {}\n",
            cf_wrap::wrap_stmt("s.kbuf = buffer.fromstring(kstr);", rng)
        ));
        sb.push_str("        end,\n");
        // ---------- m_init_handlers ----------
        sb.push_str(&format!("        {m_init_handlers} = function(q, s, st)\n            {init_handlers_loop}        end,\n"));
        // ---------- m_run ----------
        sb.push_str(&format!(
            "        {m_run} = function(q, s)\n            {}\n        end,\n",
            cf_wrap::wrap_stmt(&router_code, rng)
        ));
        // ---------- m_main ----------
        sb.push_str(&format!("        {m_main} = function(q, data)\n"));
        sb.push_str(&format!(
            "            local insert, load_func, gmatch = q.{k_ins}, q.{k_lf}, q.{k_gm};\n"
        ));
        sb.push_str("            return (function(s)\n");
        sb.push_str(&format!(
            "                {}\n",
            cf_wrap::wrap_stmt(&format!("q:{m_init_map}(s);"), rng)
        ));
        sb.push_str(&format!(
            "                {}\n",
            cf_wrap::wrap_stmt(&format!("q:{m_init_handlers}(s);"), rng)
        ));
        sb.push_str("                local parts = {}\n");
        sb.push_str("                for part in gmatch(s.data, \"[^~]+\") do\n");
        sb.push_str(&format!(
            "                    {}\n",
            cf_wrap::wrap_stmt("insert(parts, part)", rng)
        ));
        sb.push_str("                end\n");
        sb.push_str(&format!(
            "                {}\n",
            cf_wrap::wrap_stmt("s.data = parts[1];", rng)
        ));
        sb.push_str(&format!(
            "                {}\n",
            cf_wrap::wrap_stmt("s.len = #s.data;", rng)
        ));
        sb.push_str(&format!(
            "                {}\n",
            cf_wrap::wrap_stmt("s.db = buffer.fromstring(s.data);", rng)
        ));
        sb.push_str("                local sb_expr = false;\n");
        sb.push_str(&format!(
            "                {}\n",
            cf_wrap::wrap_stmt(&format!("sb_expr = q:{m_run}(s);"), rng)
        ));
        sb.push_str("                local get_sb_code = false;\n");
        sb.push_str(&format!(
            "                {}\n",
            cf_wrap::wrap_stmt("get_sb_code = load_func(\"return \" .. sb_expr);", rng)
        ));
        sb.push_str("                local sb_code = false;\n");
        sb.push_str(&format!(
            "                {}\n",
            cf_wrap::wrap_stmt("sb_code = get_sb_code and get_sb_code() or \"\";", rng)
        ));
        sb.push_str("                local env_maker_chunk = false;\n");
        sb.push_str(&format!(
            "                {}\n",
            cf_wrap::wrap_stmt(
                "env_maker_chunk = load_func(sb_code, \"<I1I1I1I1I1\");",
                rng
            )
        ));
        sb.push_str("                local stage2 = function()\n");
        sb.push_str(&format!(
            "                    {}\n",
            cf_wrap::wrap_stmt("s.data = parts[2];", rng)
        ));
        sb.push_str(&format!(
            "                    {}\n",
            cf_wrap::wrap_stmt("s.len = #s.data;", rng)
        ));
        sb.push_str(&format!(
            "                    {}\n",
            cf_wrap::wrap_stmt("s.db = buffer.fromstring(s.data);", rng)
        ));
        sb.push_str(&format!(
            "                    {}\n",
            cf_wrap::wrap_stmt("s.idx = 1; s.kidx = 0;", rng)
        ));
        sb.push_str(&format!(
            "                    {}\n",
            cf_wrap::wrap_stmt("s.buf = {}; s.res = {};", rng)
        ));
        sb.push_str(&format!("                    {}\n", cf_wrap::wrap_stmt("s.bc = 0; s.f = 0; s.p1 = 0; s.p2 = 0; s.w = 0; s.u = 0; s.ptr = 0;", rng)));
        sb.push_str(&format!(
            "                    {}\n",
            cf_wrap::wrap_stmt(
                "s.r_flg = false; s.r_vals = {}; s.r_len = 0; s.tail_flg = false;",
                rng
            )
        ));
        sb.push_str(&format!("                    {} return s.r_vals[1];\n", cf_wrap::wrap_stmt(&format!("q:{m_fast}(s)"), rng)));
        sb.push_str("                end\n");
        sb.push_str("                local env_maker = false;\n");
        sb.push_str(&format!(
            "                {}\n",
            cf_wrap::wrap_stmt(
                "env_maker = env_maker_chunk and env_maker_chunk(stage2) or stage2;",
                rng
            )
        ));
        sb.push_str("                return env_maker();\n            end)({\n");
        sb.push_str(&format!("                data = data, handlers = {{}},\n"));
        sb.push_str("                r_flg = false, r_vals = {}, r_len = 0, tail_flg = false,\n");
        sb.push_str(
            "                idx = 1, len = #data, k = {}, kidx = 0, buf = {}, memo = {},\n",
        );
        sb.push_str(&format!("                unpack = q.{k_un}, char = q.{k_ch}, byte = q.{k_by}, floor = q.{k_fl}, insert = q.{k_ins}, concat = q.{k_cat}, remove = q.{k_rem}, reverse = q.{k_rev},\n"));
        sb.push_str(
            "                bc = 0, res = {}, f = 0, p1 = 0, p2 = 0, w = 0, u = 0, ptr = 0\n",
        );
        sb.push_str("            });\n        end\n");
        sb.push_str(&format!("    , {k_un} = unpack or table.unpack, {k_ch} = string.char, {k_by} = string.byte, {k_fl} = math.floor, {k_ins} = table.insert, {k_cat} = table.concat, {k_rem} = table.remove, {k_rev} = string.reverse, {k_lf} = loadstring or load, {k_gm} = string.gmatch\n    }}):{m_main}({v_data});\nend\n"));
        let script = sb;
        let post_pairs: Vec<(&str, &str)> = vec![
            ("data", f_data.as_str()),
            ("idx", f_idx.as_str()),
            ("kidx", f_kidx.as_str()),
            ("buf", f_buf.as_str()),
            ("res", f_res.as_str()),
            ("bc", f_bc.as_str()),
            ("f", f_f.as_str()),
            ("p1", f_p1.as_str()),
            ("p2", f_p2.as_str()),
            ("w", f_w.as_str()),
            ("u", f_u.as_str()),
            ("ptr", f_ptr.as_str()),
            ("k", f_k.as_str()),
            ("memo", f_memo.as_str()),
            ("len", f_len.as_str()),
            ("handlers", f_handlers.as_str()),
            ("r_flg", f_r_flg.as_str()),
            ("r_vals", f_r_vals.as_str()),
            ("r_len", f_r_len.as_str()),
            ("tail_flg", f_tail_flg.as_str()),
            ("unpack", f_unpack.as_str()),
            ("char", f_char.as_str()),
            ("byte", f_byte.as_str()),
            ("floor", f_floor.as_str()),
            ("insert", f_insert.as_str()),
            ("concat", f_concat.as_str()),
            ("remove", f_remove.as_str()),
            ("reverse", f_reverse.as_str()),
            ("db", f_db.as_str()),
            ("kbuf", f_kbuf.as_str()),
        ];
        let script = Self::rename_lua_idents(&script, &post_pairs);
        // 2) 常量局部变量注入（消毒之后插入，字面量保留）
        let script = script.replacen(
            "\n    local _;\n",
            &format!(
                "\n    local _;\n    local a, b, c, d = {}, {}, {}, {};\n",
                va, vb, vc, vd
            ),
            1,
        );
        (script, f_entry)
    }

    fn itoa(mut n: usize) -> String {
        let mut s = vec![];
        loop {
            s.push((b'0' + (n % 10) as u8) as char);
            n /= 10;
            if n == 0 {
                break;
            }
        }
        s.reverse();
        s.into_iter().collect()
    }

    // 内部状态表字段名的整词替换：跳过字符串字面量（支持 \ 转义），先把壳里
    // 引用全局库函数的表达式打成占位符（保护 unpack or table.unpack / string.char
    // 等全局引用，避免被整词替换误伤），替换完成后再恢复占位符。
    fn rename_lua_idents(code: &str, pairs: &[(&str, &str)]) -> String {
        use std::collections::HashMap;

        // 壳中引用的全局库函数（按长度从长到短，避免短串先匹配占用长串前缀）
        const PROTECT: &[&str] = &[
            "unpack or table.unpack",
            "string.reverse",
            "string.gmatch",
            "loadstring or load",
            "table.unpack",
            "string.char",
            "string.byte",
            "math.floor",
            "table.insert",
            "table.concat",
            "table.remove",
        ];

        let bytes = code.as_bytes();
        let mut buf = bytes.to_vec();
        for (idx, pat) in PROTECT.iter().enumerate() {
            let pat_bytes = pat.as_bytes();
            let mut new_buf: Vec<u8> = Vec::with_capacity(buf.len() + 8);
            let mut i = 0usize;
            while i < buf.len() {
                if buf[i..].starts_with(pat_bytes) {
                    new_buf.push(0x01);
                    new_buf.extend_from_slice(Self::itoa(idx).as_bytes());
                    new_buf.push(0x01);
                    i += pat_bytes.len();
                } else {
                    new_buf.push(buf[i]);
                    i += 1;
                }
            }
            buf = new_buf;
        }

        let mut map: HashMap<&[u8], &str> = HashMap::with_capacity(pairs.len());
        for (from, to) in pairs {
            map.insert(from.as_bytes(), to);
        }

        let is_ident_start = |c: u8| c.is_ascii_alphabetic() || c == b'_';
        let is_ident_char = |c: u8| c.is_ascii_alphanumeric() || c == b'_';

        let mut out: Vec<u8> = Vec::with_capacity(buf.len() + pairs.len() * 8);
        let mut i = 0usize;
        while i < buf.len() {
            let c = buf[i];
            if c == b'"' || c == b'\'' {
                let quote = c;
                let start = i;
                i += 1;
                while i < buf.len() {
                    let d = buf[i];
                    if d == b'\\' {
                        i += 2;
                        continue;
                    }
                    i += 1;
                    if d == quote {
                        break;
                    }
                }
                out.extend_from_slice(&buf[start..i]);
                continue;
            }
            if is_ident_start(c) {
                let start = i;
                i += 1;
                while i < buf.len() && is_ident_char(buf[i]) {
                    i += 1;
                }
                let word = &buf[start..i];
                if let Some(rep) = map.get(word) {
                    out.extend_from_slice(rep.as_bytes());
                } else {
                    out.extend_from_slice(word);
                }
                continue;
            }
            out.push(c);
            i += 1;
        }
        let mut out_str = String::from_utf8(out).expect("非 UTF-8 输出");
        for (idx, pat) in PROTECT.iter().enumerate() {
            let placeholder = format!("\u{1}{}\u{1}", Self::itoa(idx));
            out_str = out_str.replace(&placeholder, pat);
        }
        out_str
    }
}
