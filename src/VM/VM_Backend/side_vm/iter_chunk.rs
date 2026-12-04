// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
//! 阶段 4.1 前置：**迭代版** `dec_chunk`（方案 §3.1）。
//!
//! 现状 `dec_chunk` 递归：`protos` 状态里对每个子节点再调一次自己。
//! 递归**不能**带进副 VM —— 字节码是线性指令序列，没有「函数调用自身」，
//! 固定栈会被深嵌套撑爆，还会迫使分派器依赖 Lua 递归（反而更好定位）。
//!
//! 本模块先给出**纯 Lua 的迭代版**，与递归版逐字段对拍通过后，
//! 才翻译成 IR（方案 §6 阶段 4.2 的硬性前置）。
//!
//! ## 为什么工作栈不是「简单前序」
//!
//! 递归版每个 chunk 的读取顺序是：
//!
//! ```text
//! 头部(n/ld/lld/nups/numparams/is_vararg/maxstack)
//! → 指令(列序表 + 4 列变长)
//! → 常量(类型 + 下标)
//! → 子节点个数 a5()  →  [对每个子节点：整个流程再来一遍]  ← 递归点
//! → 调试(行号 / 局部变量 / 上值)
//! ```
//!
//! 关键在**子节点个数是在进入 protos 阶段才 a5() 读出来的**，不是进入前就知道。
//! 所以工作栈项必须是 `{c = proto, n = 还没收的子节点数}`，
//! 且 **debug 必须在子节点全部收完之后才读** —— 这一点搞错会让字节流整体错位。

use crate::VM::VM_Backend::Generator::GenRng;

/// chunk 的字段名（全部由 rng 随机生成，与递归版共用同一批）。
pub struct ChunkFields {
    pub n: String,
    pub ld: String,
    pub lld: String,
    pub nups: String,
    pub numparams: String,
    pub is_vararg: String,
    pub maxstack: String,
    pub opcodes: String,
    pub a_arr: String,
    pub b_arr: String,
    pub c_arr: String,
    pub consts: String,
    pub protos: String,
}

/// 迭代版自己的临时变量名。
pub struct IterNames {
    pub stack: String,
    pub root: String,
    pub cur: String,
    pub pc: String,
    pub item: String,
    pub top: String,
    pub perm_idx: String,
    pub pt: String,
    pub p0: String,
    pub p1: String,
    pub p2: String,
    pub p3: String,
    pub vop: String,
    pub va: String,
    pub vb: String,
    pub vc: String,
    pub t: String,
    pub enc_c: String,
    pub desc: String,
    pub cache: String,
    pub cache_n: String,
    pub mt: String,
    pub e: String,
    pub dv: String,
    pub dk: String,
    pub di: String,
    pub val: String,
}

impl IterNames {
    pub fn random(rng: &mut GenRng) -> Self {
        Self {
            stack: rng.name(), root: rng.name(), cur: rng.name(), pc: rng.name(),
            item: rng.name(), top: rng.name(), perm_idx: rng.name(), pt: rng.name(),
            p0: rng.name(), p1: rng.name(), p2: rng.name(), p3: rng.name(),
            vop: rng.name(), va: rng.name(), vb: rng.name(), vc: rng.name(),
            t: rng.name(), enc_c: rng.name(), desc: rng.name(), cache: rng.name(),
            cache_n: rng.name(), mt: rng.name(), e: rng.name(), dv: rng.name(),
            dk: rng.name(), di: rng.name(), val: rng.name(),
        }
    }
}

/// 迭代版需要的宿主侧参数。
pub struct IterHost<'a> {
    pub read_string: &'a str,
    pub a3: &'a str,
    pub a5: &'a str,
    pub a10: &'a str,
    pub perm_tbl: &'a str,
    pub perm_idx_init: &'a str,
    pub one: &'a str,
    pub two: &'a str,
    pub three: &'a str,
    pub zero: &'a str,
    pub desc_p: &'a str,
    pub cache_limit: &'a str,
    pub state_flag: &'a str,
    pub global_numbers: &'a str,
    pub global_strings: &'a str,
    pub dec_num: &'a str,
    pub dec_str: &'a str,
    pub math_floor: &'a str,
    pub setmetatable: &'a str,
}

/// 用 `@token@` 占位符替换（避开 `format!` 的花括号转义 —— 本工程踩过多次）。
fn fill(tpl: &str, pairs: &[(&str, &str)]) -> String {
    let mut out = tpl.to_string();
    for (k, v) in pairs {
        out = out.replace(&format!("@{}@", k), v);
    }
    out
}

/// 生成 `local <fn_name> = function() ... end` 形式的迭代版解码器。
pub fn build_iterative_dec_chunk(
    fn_name: &str,
    kf: &ChunkFields,
    n: &IterNames,
    h: &IterHost,
) -> String {
    let tpl = r#"local @fn@ = function()
  local @stack@ = {}
  local @root@ = nil
  local @permidx@ = @permidx_init@

  -- 解析一个 chunk 的「非子节点」部分，返回 (proto, 子节点个数)。
  -- 常量走惰性解密的元表，和递归版逐句对应。
  local function @parseone@()
    local @c@ = {}
    @c@.@kf_n@ = @read_string@()
    @c@.@kf_ld@ = @a5@(); @c@.@kf_lld@ = @a5@()
    @c@.@kf_nups@ = @a3@(); @c@.@kf_np@ = @a3@()
    @c@.@kf_va@ = @a3@(); @c@.@kf_ms@ = @a3@()

    @c@.@kf_op@ = {}; @c@.@kf_a@ = {}; @c@.@kf_b@ = {}; @c@.@kf_cc@ = {}
    local @pt@ = @perm_tbl@[@permidx@]
    @permidx@ = @permidx@ + @one@
    local @p0@, @p1@, @p2@, @p3@ = @pt@ % 4, @math_floor@(@pt@ / 4) % 4, @math_floor@(@pt@ / 16) % 4, @math_floor@(@pt@ / 64) % 4
    local @vop@ = { @p0@, @p1@, @p2@, @p3@ }
    for _ = @one@, @a5@() do
      for @va@ = @one@, 4 do
        local @vc@ = @vop@[@va@]
        local @vb@
        if @vc@ == @zero@ then @vb@ = @a5@()
        elseif @vc@ == @one@ then @vb@ = @a3@()
        else @vb@ = @a10@() end
        if @vc@ == @zero@ then @c@.@kf_op@[_] = @vb@
        elseif @vc@ == @one@ then @c@.@kf_a@[_] = @vb@
        elseif @vc@ == @two@ then @c@.@kf_b@[_] = @vb@
        else @c@.@kf_cc@[_] = @vb@ end
      end
    end

    local @enc@ = {}
    local @desc@ = {}
    local @cache@ = {}
    local @cachen@ = @zero@
    local @mt@ = {}
    @mt@["__" .. "index"] = function(J, I)
      if not @state_flag@ then return "KryvexObf_" .. I end
      local cached = @cache@[I]
      if cached ~= nil then return cached end
      local @e@ = @enc@[I]
      if not @e@ then
        local @dv@ = @desc@[I]
        if @dv@ then
          @desc@[I] = nil
          local @dk@ = @math_floor@(@dv@ / @desc_p@)
          local @di@ = @dv@ - @dk@ * @desc_p@
          if @dk@ == @one@ then @e@ = { @one@, @di@ ~= @zero@ }
          elseif @dk@ == @two@ then @e@ = { @two@, @global_numbers@[@di@ + @one@], @di@ }
          else @e@ = { @three@, @global_strings@[@di@ + @one@], @di@ } end
          @enc@[I] = @e@
        end
      end
      if not @e@ then return nil end
      local @val@
      if @e@[1] == @one@ then @val@ = @e@[2]
      elseif @e@[1] == @two@ then @val@ = @dec_num@(@e@[2], @e@[3])
      elseif @e@[1] == @three@ then @val@ = @dec_str@(@e@[2], @e@[3]) end
      @cache@[I] = @val@
      @cachen@ = @cachen@ + @one@
      if @cachen@ >= (@cache_limit@) then @cache@ = {}; @cachen@ = @zero@ end
      return @val@
    end
    @c@.@kf_consts@ = @setmetatable@({}, @mt@)
    for _ = @one@, @a5@() do
      local @t@ = @a3@()
      if @t@ == @one@ then @desc@[_] = @one@ * @desc_p@ + @a3@()
      elseif @t@ == @two@ then @desc@[_] = @two@ * @desc_p@ + @a5@()
      elseif @t@ == @three@ then @desc@[_] = @three@ * @desc_p@ + @a5@() end
    end

    @c@.@kf_protos@ = {}
    local @pc@ = @a5@()
    return @c@, @pc@
  end

  -- 调试段：行号 / 局部变量 / 上值。必须在子节点全部收完之后读。
  local function @readdebug@(J)
    for _ = @one@, @a5@() do @a5@() end
    for _ = @one@, @a5@() do @read_string@(); @a5@(); @a5@() end
    for _ = @one@, @a5@() do @read_string@() end
  end

  local @cur@, @pc@ = @parseone@()
  while true do
    if @pc@ > 0 then
      @stack@[#@stack@ + 1] = { c = @cur@, n = @pc@ }
      @cur@, @pc@ = @parseone@()
    else
      @readdebug@(@cur@)
      while true do
        local @top@ = @stack@[#@stack@]
        if not @top@ then @root@ = @cur@; break end
        @stack@[#@stack@] = nil
        @top@.n = @top@.n - 1
        @top@.c.@kf_protos@[#@top@.c.@kf_protos@ + 1] = @cur@
        if @top@.n > 0 then
          @stack@[#@stack@ + 1] = @top@
          break
        end
        @cur@ = @top@.c
        @readdebug@(@cur@)
      end
      if @root@ then break end
      @cur@, @pc@ = @parseone@()
    end
  end
  return @root@
end"#;

    fill(tpl, &[
        ("fn", fn_name),
        ("stack", &n.stack), ("root", &n.root), ("cur", &n.cur), ("pc", &n.pc),
        ("item", &n.item), ("top", &n.top),
        ("permidx", &n.perm_idx), ("permidx_init", h.perm_idx_init),
        ("pt", &n.pt), ("p0", &n.p0), ("p1", &n.p1), ("p2", &n.p2), ("p3", &n.p3),
        ("vop", &n.vop), ("va", &n.va), ("vb", &n.vb), ("vc", &n.vc),
        ("t", &n.t), ("enc", &n.enc_c), ("desc", &n.desc), ("cache", &n.cache),
        ("cachen", &n.cache_n), ("mt", &n.mt), ("e", &n.e),
        ("dv", &n.dv), ("dk", &n.dk), ("di", &n.di), ("val", &n.val),
        ("parseone", "parse_one"), ("readdebug", "read_debug"), ("c", &n.cur),
        ("kf_n", &kf.n), ("kf_ld", &kf.ld), ("kf_lld", &kf.lld),
        ("kf_nups", &kf.nups), ("kf_np", &kf.numparams), ("kf_va", &kf.is_vararg),
        ("kf_ms", &kf.maxstack), ("kf_op", &kf.opcodes),
        ("kf_a", &kf.a_arr), ("kf_b", &kf.b_arr), ("kf_cc", &kf.c_arr),
        ("kf_consts", &kf.consts), ("kf_protos", &kf.protos),
        ("read_string", h.read_string), ("a3", h.a3), ("a5", h.a5), ("a10", h.a10),
        ("perm_tbl", h.perm_tbl),
        ("one", h.one), ("two", h.two), ("three", h.three), ("zero", h.zero),
        ("desc_p", h.desc_p), ("cache_limit", h.cache_limit),
        ("state_flag", h.state_flag),
        ("global_numbers", h.global_numbers), ("global_strings", h.global_strings),
        ("dec_num", h.dec_num), ("dec_str", h.dec_str),
        ("math_floor", h.math_floor), ("setmetatable", h.setmetatable),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::process::Command;

    fn run_lua(tag: &str, script: &str) -> (bool, String, String) {
        let luau = concat!(env!("CARGO_MANIFEST_DIR"), "/toolchains/bin/luau");
        let dir = std::env::temp_dir().join("kryx_iter_chunk");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(format!("{}.lua", tag));
        let mut f = std::fs::File::create(&path).unwrap();
        f.write_all(script.as_bytes()).unwrap();
        drop(f);
        let out = Command::new(luau).arg(&path).output().expect("运行 luau 失败");
        (
            out.status.success(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    }

    /// 把一棵 proto 树规范化成一行字符串，用于对拍。
    fn canonical_lua_fn() -> &'static str {
        r#"
local function canon(c)
  local o = {}
  o[#o+1] = 'n=' .. tostring(c.n)
  o[#o+1] = 'ld=' .. tostring(c.ld)
  o[#o+1] = 'lld=' .. tostring(c.lld)
  o[#o+1] = 'nups=' .. tostring(c.nups)
  o[#o+1] = 'np=' .. tostring(c.np)
  o[#o+1] = 'va=' .. tostring(c.va)
  o[#o+1] = 'ms=' .. tostring(c.ms)
  local insts = {}
  for i = 1, #c.op do insts[#insts+1] = c.op[i]..'/'..c.a[i]..'/'..c.b[i]..'/'..c.cc[i] end
  o[#o+1] = 'insts=[' .. table.concat(insts, ';') .. ']'
  local cs = {}
  for i = 1, 6 do
    cs[#cs+1] = tostring(c.consts[i])
  end
  o[#o+1] = 'consts=[' .. table.concat(cs, ';') .. ']'
  for i = 1, #c.protos do
    o[#o+1] = 'P' .. i .. '{' .. canon(c.protos[i]) .. '}'
  end
  return table.concat(o, ',')
end
"#
    }


    fn fixture_names() -> IterNames {
        IterNames {
            stack: "ST".into(), root: "RO".into(), cur: "CU".into(), pc: "PC".into(),
            item: "IT".into(), top: "TP".into(), perm_idx: "PI".into(), pt: "PT".into(),
            p0: "A0".into(), p1: "A1".into(), p2: "A2".into(), p3: "A3".into(),
            vop: "VO".into(), va: "VA".into(), vb: "VB".into(), vc: "VC".into(),
            t: "TT".into(), enc_c: "EC".into(), desc: "DS".into(), cache: "CA".into(),
            cache_n: "CN".into(), mt: "MT".into(), e: "EE".into(), dv: "DV".into(),
            dk: "DK".into(), di: "DI".into(), val: "VL".into(),
        }
    }

    fn fixture_fields() -> ChunkFields {
        ChunkFields {
            n: "n".into(), ld: "ld".into(), lld: "lld".into(), nups: "nups".into(),
            numparams: "np".into(), is_vararg: "va".into(), maxstack: "ms".into(),
            opcodes: "op".into(), a_arr: "a".into(), b_arr: "b".into(),
            c_arr: "cc".into(), consts: "consts".into(), protos: "protos".into(),
        }
    }

    fn fixture_host() -> IterHost<'static> {
        IterHost {
            read_string: "rd_s", a3: "rd_3", a5: "rd_5", a10: "rd_10",
            perm_tbl: "PERM", perm_idx_init: "1",
            one: "1", two: "2", three: "3", zero: "0",
            desc_p: "4294967296", cache_limit: "32",
            state_flag: "SF",
            global_numbers: "GN", global_strings: "GS",
            dec_num: "dc_num", dec_str: "dc_str",
            math_floor: "math.floor", setmetatable: "setmetatable",
        }
    }

    /// 把字节流 + 迭代版拼成一份可跑的 Luau 脚本。
    fn build_script(stream: &[u8], body: &str) -> String {
        build_script_n(stream, body, 4)
    }

    /// `perm_n` = 列序表项数。真实产物里每个 chunk 一项，测试按 chunk 数给。
    fn build_script_n(stream: &[u8], body: &str, perm_n: usize) -> String {
        let hex: String = stream.iter().map(|b| format!("{:02x}", b)).collect();
        let perm_items: Vec<&str> = (0..perm_n).map(|i| match i % 3 {
            0 => "0+1*4+2*16+3*64",
            1 => "1+0*4+3*16+2*64",
            _ => "2+3*4+0*16+1*64",
        }).collect();
        let perm_lit = perm_items.join(", ");
        format!(
            r#"
local function unhex(h) local t={{}} for i=1,#h,2 do t[#t+1]=string.char(tonumber(h:sub(i,i+1),16)) end return table.concat(t) end
local BUF = unhex([==[{hex}]==])
local POS = 1
local function rd_3() local v = string.byte(BUF, POS) POS = POS + 1 return v end
local function rd_5() local a,b,c,d = rd_3(),rd_3(),rd_3(),rd_3() return a + b*256 + c*65536 + d*16777216 end
local function rd_10() local v = rd_5() if v >= 2^31 then return v - 2^32 end return v end
local function rd_s() local l = rd_5() if l == 0 then return '' end local t = {{}} for i=1,l do t[i] = string.char(rd_3()) end return table.concat(t) end
local PERM = {{ {perm_lit} }}
local PERM_I = 1
local SF = true
local function poolmt(tag) return setmetatable({{}}, {{__index = function(_, k) return tag .. k end}}) end
local GN, GS = poolmt('N'), poolmt('S')
local function dc_num(a, b) return 'num:' .. tostring(a) end
local function dc_str(a, b) return 'str:' .. tostring(b) end
{canon_fn}
{body}
local tree = dec_iter()
print('CANON', canon(tree))
"#,
            hex = hex,
            perm_lit = perm_lit,
            canon_fn = canonical_lua_fn(),
            body = body,
        )
    }

    fn run_script(tag: &str, script: &str) -> (bool, String, String) {
        run_lua(tag, script)
    }

    /// 深链（300 层）不爆栈，且与 Rust 参照一致 —— 这是迭代版相对递归版的核心收益。
    #[test]
    fn iterative_handles_deep_nesting() {
        let stream = crate::VM::VM_Backend::side_vm::chunk_oracle::build_deep_stream(300);
        let expected = crate::VM::VM_Backend::side_vm::chunk_oracle::canonical(&stream);
        assert_eq!(expected.matches("{n=d").count() + 1, 300, "Rust 参照解出的层数不对");

        let body = build_iterative_dec_chunk("dec_iter", &fixture_fields(), &fixture_names(), &fixture_host());
        let script = build_script_n(&stream, &body, 300);
        let (ok, out, err) = run_script("iter_deep", &script);
        assert!(ok, "luau 失败:\n{}\n{}", out, err);
        let line = out.lines().find(|l| l.starts_with("CANON")).expect("没有 CANON 输出");
        let got = line.trim_start_matches("CANON").trim();
        assert_eq!(got, expected.trim(), "深链迭代版与 Rust 参照不一致");
    }

    /// 迭代版与 Rust 侧参照解码器对同一段字节流得到同样的树。
    #[test]
    fn iterative_matches_rust_oracle() {
        let stream = crate::VM::VM_Backend::side_vm::chunk_oracle::build_sample_stream();
        let expected = crate::VM::VM_Backend::side_vm::chunk_oracle::canonical(&stream);

        let body = build_iterative_dec_chunk("dec_iter", &fixture_fields(), &fixture_names(), &fixture_host());
        let script = build_script(&stream, &body);

        let (ok, out, err) = run_script("iter_vs_oracle", &script);
        assert!(ok, "luau 失败:\n{}\n{}", out, err);
        let line = out.lines().find(|l| l.starts_with("CANON")).expect("没有 CANON 输出");
        let got = line.trim_start_matches("CANON").trim();
        assert_eq!(got, expected.trim(), "\n迭代版与 Rust 参照不一致\n--- Lua ---\n{}\n--- Rust ---\n{}", got, expected);
    }
}