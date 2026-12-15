//! End-to-end tests: compile snippets with both the reference `luac` and the
//! in-tree Lua 5.1 front-end, obfuscate them, then compare execution under Lua
//! 5.1. The tests are skipped when their required external tools are absent.
//!
//! These are the acceptance tests for the port: every one of them failed at
//! some point during development and names the bug it caught.

use ib2::chunk;
use ib2::obfuscator::Obfuscator;
use ib2::settings::ObfuscationSettings;

fn have_tool(name: &str) -> bool {
    std::process::Command::new(name)
        .arg("-v")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn compile(src: &str) -> Option<chunk::Proto> {
    // a fresh directory per call: `luac` writes `t.luac` and the previous
    // test's chunk would otherwise be picked up when this one fails to compile
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("ib2-test-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&dir).ok()?;
    let lua = dir.join("t.lua");
    let luac = dir.join("t.luac");
    std::fs::write(&lua, src).ok()?;
    let mut ok = false;
    for bin in ["luac5.1", "luac"] {
        if let Ok(out) = std::process::Command::new(bin)
            .arg("-o")
            .arg(&luac)
            .arg(&lua)
            .output()
        {
            if out.status.success() {
                ok = true;
                break;
            }
        }
    }
    if !ok {
        return None;
    }
    let data = std::fs::read(&luac).ok()?;
    chunk::read_chunk(&data).ok()
}

fn compile_frontend(src: &str) -> Result<chunk::Proto, String> {
    let program = ib2::frontend::compile(src.as_bytes(), "=e2e")?;
    ib2::ircompile::lower_program(&program)
}

fn run_proto(proto: &chunk::Proto) -> Option<String> {
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("ib2-bin-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&dir).ok()?;
    let f = dir.join("r.luac");
    std::fs::write(&f, chunk::write_chunk(proto)).ok()?;
    let out = std::process::Command::new("lua").arg(&f).output().ok()?;
    let mut s = String::from_utf8_lossy(&out.stdout).into_owned();
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    if !err.is_empty() {
        s.push_str("--stderr--");
        s.push_str(&err);
    }
    if let Some(k) = s.find("--stderr--") {
        let (head, tail) = s.split_at(k);
        let tail = tail.replace(&f.to_string_lossy().into_owned(), "FILE");
        s = format!("{head}{tail}");
    }
    Some(s)
}

fn run(src: &str) -> Option<String> {
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("ib2-run-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&dir).ok()?;
    let f = dir.join("r.lua");
    std::fs::write(&f, src).ok()?;
    let out = std::process::Command::new("lua").arg(&f).output().ok()?;
    let mut s = String::from_utf8_lossy(&out.stdout).into_owned();
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    if !err.is_empty() {
        s.push_str("--stderr--");
        s.push_str(&err);
    }
    // a traceback embeds the temp file's path, which differs per call
    if let Some(k) = s.find("--stderr--") {
        let (head, tail) = s.split_at(k);
        let tail = tail.replace(&f.to_string_lossy().into_owned(), "FILE");
        s = format!("{head}{tail}");
    }
    Some(s)
}

/// `(source, expected stdout)` pairs. The VM prints exactly what the plain
/// chunk prints; nothing here depends on timing or hashing.
const CASES: &[(&str, &str)] = &[
    ("print('hello', 2 + 3)", "hello\t5\n"),
    (
        "local a,b=17,5 print(a+b,a-b,a*b,a/b==3.4,a%b,a^b) \
         print(a+2,2-a,a*2,2/a==2/17,2%a,2^a) \
         local mt={} mt.__add=function(x,y)return {v=x.v+y.v}end \
         mt.__sub=function(x,y)return {v=x.v-y.v}end \
         mt.__mul=function(x,y)return {v=x.v*y.v}end \
         mt.__div=function(x,y)return {v=x.v/y.v}end \
         mt.__mod=function(x,y)return {v=x.v%y.v}end \
         mt.__pow=function(x,y)return {v=x.v^y.v}end \
         local x=setmetatable({v=17},mt) local y=setmetatable({v=5},mt) \
         print((x+y).v,(x-y).v,(x*y).v,(x/y).v==3.4,(x%y).v,(x^y).v)",
        "22\t12\t85\ttrue\t2\t1419857\n19\t-15\t34\ttrue\t2\t131072\n22\t12\t85\ttrue\t2\t1419857\n",
    ),
    (
        "local t={1,2,3} print(#t, t[1], t[3])",
        "3\t1\t3\n",
    ),
    // upvalues: CLOSURE pseudo-instructions must keep the *base* Move vindex
    (
        "local function c() local n=0 return function() n=n+1 return n end end \
         local f=c() print(f(), f(), f())",
        "1\t2\t3\n",
    ),
    // nested closures capturing two levels
    (
        "local x=1 local function f() local y=2 return function() x=x+y return x end end \
         local h=f() print(h()) print(h())",
        "3\n5\n",
    ),
    // varargs and select('#')
    (
        "local function v(...) return select('#',...), ... end print(v(1,nil,3))",
        "3\t1\tnil\t3\n",
    ),
    // comparison polarity: `>`/`>=` are LT/LE with A != 0
    (
        "local a,b=1,2 print(a<b, a<=b, a>b, a>=b, a==b, a~=b)",
        "true\ttrue\tfalse\tfalse\tfalse\ttrue\n",
    ),
    // SETLIST with holes: `#` must stay 6 (upstream turned this into 1)
    ("print(#{1,nil,3,4,nil,6})", "6\n"),
    // Array fields preceding record fields still need a final SETLIST flush.
    (
        "local l={} l.t={} l.t.a={1,2,3,4,['asd']=5} pcall(function() table.insert(l.t.a,1) end) print(l.t.a[1],l.t.a[2],l.t.a.asd)",
        "1\t2\t5\n",
    ),
    // Short-circuit operators return operands, not normalised booleans.
    (
        "print(nil or 7, false and 1, 3 and 4, false or 5, not 0)",
        "7\tfalse\t4\t5\tfalse\n",
    ),
    // Initialisers see the previous binding; assignment evaluates RHS first.
    (
        "local x=8 do local x=x+1 print(x) end local a,b=1,2 a,b=b,a print(a,b)",
        "9\n2\t1\n",
    ),
    // numeric for
    (
        "local s=0 for i=1,10 do s=s+i end print(s)",
        "55\n",
    ),
    (
        "local function f(n,bits) local high=0 local floor=math.floor local function bit_or(a,b) return a+b end for i=1,bits do n=n/2 n=bit_or(floor(n),high) end return floor(n) end print(f(1024,3))",
        "128\n",
    ),
    // generic for over ipairs/pairs
    (
        "local t={10,20,30} local s=0 for i,v in ipairs(t) do s=s+v end print(s)",
        "60\n",
    ),
    // table.insert through the SETLIST path plus method calls (SELF)
    (
        "local o={n=0} function o:inc() self.n=self.n+1 return self.n end \
         print(o:inc(), o:inc())",
        "1\t2\n",
    ),
    // multiple returns, tail calls
    (
        "local function f() return 1,2,3 end local function g() return f() end print(g())",
        "1\t2\t3\n",
    ),
    // A multireturn call in the final slot must preserve earlier return values.
    (
        "local function f() return 11,22,33,44 end local function g() return -1,2,f() end print(g())",
        "-1\t2\t11\t22\t33\t44\n",
    ),
    // Multi-assignment must consume a distinct RHS register for each field.
    (
        "local t={} t.a,t.b,t.c=11,22,33 print(t.a,t.b,t.c)",
        "11\t22\t33\n",
    ),
    // string ops / concat / length
    (
        "local s='a'..'b'..'c' print(s, #s, s:upper())",
        "abc\t3\tABC\n",
    ),
    // repeat/until and while
    (
        "local i=0 repeat i=i+1 until i==5 local j=10 while j>7 do j=j-1 end print(i,j)",
        "5\t7\n",
    ),
];

#[test]
fn obfuscated_programs_match_the_reference_output() {
    if !have_tool("lua") || !have_tool("luac") {
        eprintln!("skipping: lua/luac not available");
        return;
    }
    let settings = ObfuscationSettings::default();
    for (src, expected) in CASES {
        let plain = run(src).expect("run reference");
        assert_eq!(&plain, expected, "reference output drifted for {src:?}");

        let proto = match compile(src) {
            Some(p) => p,
            None => return,
        };
        let obf = Obfuscator::new(settings.clone(), 7)
            .run_chunk(&proto)
            .expect("obfuscate");
        let got = run(&obf.lua).expect("run obfuscated");
        assert_eq!(got, plain, "obfuscated output differs for {src:?}");
    }
}

#[test]
fn raw_bytecode_mode_keeps_the_arithmetic_semantic_tags() {
    if !have_tool("lua") {
        eprintln!("skipping: lua not available");
        return;
    }
    let src = "local a,b=17,5 print(a+2,2-a,a*b,a/b==3.4,a%b,a^b)";
    let plain = run(src).expect("run reference");
    let proto = compile_frontend(src).expect("compile frontend");
    let mut settings = ObfuscationSettings::default();
    settings.bytecode_compress = false;
    for seed in [7, 42] {
        let obf = Obfuscator::new(settings.clone(), seed)
            .run_chunk(&proto)
            .expect("obfuscate raw bytecode");
        assert_eq!(run(&obf.lua).unwrap(), plain, "raw bytecode seed {seed}");
    }
}

#[test]
fn custom_frontend_hash_corpus_chunks_match_the_reference() {
    if !have_tool("lua") {
        eprintln!("skipping: lua not available");
        return;
    }
    for name in ["md5", "sha"] {
        let path = format!("{}/tests/corpus/{name}.lua", env!("CARGO_MANIFEST_DIR"));
        let src = std::fs::read_to_string(&path).unwrap();
        let plain = run(&src).expect("run reference");
        let proto = compile_frontend(&src).unwrap_or_else(|e| panic!("compile {name}: {e}"));
        let compiled = run_proto(&proto).expect("run lowered chunk");
        assert_eq!(compiled, plain, "lowered {name} chunk differs from source");
    }
}

#[test]
fn custom_frontend_programs_match_the_reference_output() {
    if !have_tool("lua") {
        eprintln!("skipping: lua not available");
        return;
    }
    let settings = ObfuscationSettings::default();
    for (src, expected) in CASES {
        let plain = run(src).expect("run reference");
        assert_eq!(&plain, expected, "reference output drifted for {src:?}");
        let proto =
            compile_frontend(src).unwrap_or_else(|e| panic!("compile failed for {src:?}: {e}"));
        let compiled = run_proto(&proto).expect("run lowered chunk");
        if compiled != plain {
            let module = ib2::ir::Module::from_proto(&proto);
            eprintln!(
                "lowered chunk:\n{}",
                ib2::ir::disassemble(&module, module.root)
            );
        }
        assert_eq!(
            compiled, plain,
            "lowered frontend chunk differs for {src:?}"
        );
        let obf = Obfuscator::new(settings.clone(), 7)
            .run_chunk(&proto)
            .unwrap_or_else(|e| panic!("obfuscate failed for {src:?}: {e}"));
        let got = run(&obf.lua).expect("run obfuscated");
        assert_eq!(got, plain, "custom frontend output differs for {src:?}");
    }
}

/// Regression for the control-flow passes: the marker scan used to treat
/// `IB_MAX_CFLOW_END` as a new `START` (the constant name contains the other
/// one), which recursed forever, and `TestSpam` used to rewrite the operand
/// register of comparisons. Both made this file either hang the obfuscator or
/// produce a chunk that throws.
#[test]
fn control_flow_markers_are_safe() {
    if !have_tool("lua") || !have_tool("luac") {
        eprintln!("skipping: lua/luac not available");
        return;
    }
    let src = "local function noop() end\n               IB_MAX_CFLOW_START, IB_MAX_CFLOW_END = noop, noop\n               IB_MAX_CFLOW_START()\n               local t = {3,1,4,1,5,9,2,6}\n               local n = 0\n               for round = 1, 5 do\n                 for i = 1, #t do\n                   for j = 1, #t do\n                     if t[i] < t[j] then n = n + 1 end\n                     if t[i] <= t[j] then n = n + 1 end\n                     if t[i] ~= t[j] then n = n + 1 end\n                   end\n                 end\n               end\n               IB_MAX_CFLOW_END()\n               print(n)\n";
    let plain = run(src).expect("run reference");
    let proto = match compile(src) {
        Some(p) => p,
        None => return,
    };
    // several seeds: the junk targets are random, so one seed is not enough
    for seed in [1, 7, 11, 99] {
        let obf = Obfuscator::new(ObfuscationSettings::default(), seed)
            .run_chunk(&proto)
            .expect("obfuscate");
        assert!(
            obf.stats.cflow.spammed > 0,
            "TestSpam did not run for seed {seed}"
        );
        let got = run(&obf.lua).expect("run obfuscated");
        assert_eq!(got, plain, "control flow broke the program (seed {seed})");
    }
}

#[test]
fn mode_partitioned_dispatch_preserves_nested_closures_across_seeds() {
    if !have_tool("lua") {
        eprintln!("skipping: lua not available");
        return;
    }
    let src = "local function make(x) return function(d) x=x+d if x>5 then return x,x*2 end return x,x-1 end end \
               local a,b=make(2),make(7) local p,q=a(1) local r,s=a(3) local t,u=b(-2) \
               print(p,q,r,s,t,u)";
    let plain = run(src).expect("run reference");
    let proto = compile_frontend(src).expect("compile mode test source");
    assert!(ib2::ir::Module::from_proto(&proto).protos.len() > 1);

    for (seed, bytecode_compress) in [(1, true), (7, false), (42, true), (99, false)] {
        let mut settings = ObfuscationSettings::default();
        settings.bytecode_compress = bytecode_compress;
        let obf = Obfuscator::new(settings, seed)
            .run_chunk(&proto)
            .expect("obfuscate mode-partitioned chunk");
        assert_eq!(
            run(&obf.lua).unwrap(),
            plain,
            "mode-partitioned output differs for seed {seed}, compress={bytecode_compress}"
        );
    }
}

#[test]
fn block_mode_dispatch_handles_branches_and_loops_across_seeds() {
    if !have_tool("lua") {
        eprintln!("skipping: lua not available");
        return;
    }
    let src = "local total=0 \
               for i=1,8 do if i%2==0 then total=total+i*3 else total=total-i end end \
               local n=0 while n<4 do if n==2 then total=total+7 else total=total+1 end n=n+1 end \
               print(total)";
    let plain = run(src).expect("run reference");
    let proto = compile_frontend(src).expect("compile block-mode test source");

    for (seed, bytecode_compress) in [(3, true), (13, false), (37, true), (88, false)] {
        let mut settings = ObfuscationSettings::default();
        settings.bytecode_compress = bytecode_compress;
        let obf = Obfuscator::new(settings, seed)
            .run_chunk(&proto)
            .expect("obfuscate block-mode control flow");
        assert_eq!(
            run(&obf.lua).unwrap(),
            plain,
            "block-mode output differs for seed {seed}, compress={bytecode_compress}"
        );
    }
}

#[test]
fn obfuscation_is_deterministic_for_a_seed() {
    let proto = match compile("local t={1,2,3} print(#t)") {
        Some(p) => p,
        None => return,
    };
    let a = Obfuscator::new(ObfuscationSettings::default(), 42)
        .run_chunk(&proto)
        .unwrap();
    let b = Obfuscator::new(ObfuscationSettings::default(), 42)
        .run_chunk(&proto)
        .unwrap();
    assert_eq!(a.lua, b.lua);

    let c = Obfuscator::new(ObfuscationSettings::default(), 43)
        .run_chunk(&proto)
        .unwrap();
    assert_ne!(
        a.lua, c.lua,
        "different seeds must produce different output"
    );
}

#[test]
fn every_virtual_opcode_is_reachable() {
    // A chunk that uses most of the opcode space; the generated VM must only
    // dispatch to snippets that actually exist and parse.
    let src = "local t={} for i=1,3 do t[i]=i*2 end \
               local s=0 for k,v in pairs(t) do s=s+v end \
               local function f(a,...) return a+select('#',...), ... end \
               local x,y=f(1,'q') print(s, x, y, #t, t[1] < t[2])";
    let proto = match compile(src) {
        Some(p) => p,
        None => return,
    };
    let res = Obfuscator::new(ObfuscationSettings::default(), 1)
        .run_chunk(&proto)
        .unwrap();
    assert!(res.stats.virtual_opcodes > 10);
    // the emitted Lua must at least be syntactically valid
    for snippet in [&res.lua] {
        let dir = std::env::temp_dir().join(format!("ib2-syn-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("s.lua");
        std::fs::write(&f, snippet).unwrap();
        let out = std::process::Command::new("luac")
            .arg("-p")
            .arg(&f)
            .output()
            .expect("luac");
        assert!(
            out.status.success(),
            "generated Lua does not parse: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

// ---------------------------------------------------------------------------
// Source minifier
// ---------------------------------------------------------------------------

/// Programs that exercise the scoping rules the renamer has to get right:
/// shadowing, the two `local f = function` behaviours, `repeat`'s condition,
/// `for` control variables, methods and their implicit `self`, and varargs.
const MINIFY_CASES: &[&str] = &[
    "local a = 1 do local a = 2 print(a) end print(a)",
    // NB: in Lua 5.1 `local f = function` does *not* see the new `f`, so both
    // the source and the minified output raise the same error here — which is
    // exactly the rule the renamer has to reproduce.
    "local f; f = function(n) if n <= 0 then return 1 end return n * f(n - 1) end print(f(5))",
    // the other half of the rule: the initialiser sees the *previous* `f`
    "local f = print local f = function() f('outer') end f()",
    // and the previous binding can be a plain value, not just a function
    "local g = 1 local g = function() return type(g) end print(g())",
    "local a = 1 local b = (function() return a end)() print(a, b)",
    "local i = 0 repeat local x = i i = i + 1 until x >= 3 print(i)",
    "local i = 3 for i = i, 5 do print(i) end print(i)",
    "local t = {10, 20} for k, v in ipairs(t) do print(k, v) end",
    "local o = {n = 0} function o:inc() self.n = self.n + 1 return self.n end print(o:inc(), o:inc())",
    "local function v(...) return select('#', ...), ... end print(v(1, nil, 3))",
    "local mt = {} mt.__index = function(_, k) return k end \
     local o = setmetatable({}, mt) print(o:abc, o:def())",
    "function fact(n) if n < 2 then return 1 end return n * fact(n - 1) end print(fact(6))",
    "local function outer() local up = 7 return function() up = up + 1 return up end end \
     local f = outer() print(f(), f())",
    // an unused local whose initialiser is a call must keep the call
    "local unused = tostring(42) print('kept')",
    // a local that is only ever assigned later is still used
    "local x x = 5 print(x)",
    // `;` is optional in Lua 5.1 but a removed statement can glue two together
    "local f, g = print, print f() local dead = 1; (g)('ok')",
    "print('multi' .. 'line' .. [[\nraw]])",
    "local n = 0 while n < 3 do n = n + 1 end print(n)",
    "local s = '' for i = 1, 3 do s = s .. i end print(s, #s)",
];

#[test]
fn minified_programs_match_the_reference_output() {
    if !have_tool("lua") || !have_tool("luac") {
        eprintln!("skipping: lua/luac not available");
        return;
    }
    for src in MINIFY_CASES {
        let plain = run(src).expect("run source");
        let out = match ib2::minify::minify(src, &ib2::minify::Options::default()) {
            Ok(o) => o,
            Err(e) => panic!("minify failed for {src:?}: {e}"),
        };
        assert!(
            !out.text.contains('\n') || out.text.contains("[[") || out.text.contains("[=["),
            "output is not a single line: {:?}",
            out.text
        );
        let got = run(&out.text).expect("run minified");
        assert_eq!(got, plain, "\n  source:   {src}\n  minified: {}", out.text);
    }
}

#[test]
fn minified_names_are_one_or_two_letters() {
    let src = "local counter = 0 local accumulator = 0 \
               for index = 1, 10 do counter = counter + index accumulator = accumulator + counter end \
               print(counter, accumulator)";
    let out = ib2::minify::minify(src, &ib2::minify::Options::default()).unwrap();
    // every identifier in the output is either a short local or `print`
    for word in out
        .text
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
    {
        if word.is_empty() || word.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        if ib2::minify::lexer::is_keyword(word) || word == "print" {
            continue;
        }
        assert!(
            word.len() <= 2 && word.chars().all(|c| c.is_ascii_alphabetic()),
            "identifier {word:?} is not 1-2 letters: {}",
            out.text
        );
    }
    assert_eq!(
        out.text,
        "local a=0 local b=0 for c=1,10 do a=a+c b=b+a end print(a,b)"
    );
}

#[test]
fn length_operator_does_not_desync_the_renamer() {
    // `#x` is a unary operator just like `-x`. When `simple_expr` forgot it,
    // the expression walk stopped before the operand, the enclosing function
    // never left its scope, and the `:s()` at the end of the program picked up
    // the function's parameter binding -- renaming the method call and turning
    // the whole file into a runtime error. The minifier must leave `:s` alone.
    let cases = [
        "return({s=function(s)end,Yh=function(s) for q=1,#x do end end}):s();",
        "return({s=function(s)end,Yh=function(s) local y=#x end}):s();",
        "local t={1,2,3} local function f(a) return #a, #t end print(f(t))",
        "local s='abc' print(#s, -#s)",
    ];
    for src in cases {
        let out = ib2::minify::minify(src, &ib2::minify::Options::default()).unwrap();
        if src.starts_with("return({s=") {
            assert!(
                out.text.ends_with("}):s();") || out.text.contains("}):s()"),
                "the method call was renamed: {}",
                out.text
            );
        }
    }
    // and the programs still run to the same answer
    let plain = run("local t={1,2,3} local function f(a) return #a, #t end print(f(t))")
        .expect("reference run");
    let out = ib2::minify::minify(
        "local t={1,2,3} local function f(a) return #a, #t end print(f(t))",
        &ib2::minify::Options::default(),
    )
    .unwrap();
    assert_eq!(run(&out.text).expect("minified run"), plain);
}

#[test]
fn generated_vm_names_are_one_or_two_characters() {
    // Section keys and the shared fields on `s` are drawn from `ident()`. A
    // three-character name stands out in a file where every other identifier
    // is one or two characters, so the generator must never produce one.
    let proto = match compile("print('hi')\n") {
        Some(p) => p,
        None => return,
    };
    for seed in [1, 7, 42, 99] {
        let mut ob = Obfuscator::new(ObfuscationSettings::default(), seed);
        ob.minify_output = false;
        let res = ob.run_chunk(&proto).unwrap();
        // fields assigned on the shared table: `s.<name> =`
        // The payload is a long-bracket string full of punctuation, including
        // `.name=`-looking runs; it holds no identifiers at all, so blank it
        // out before scanning.
        let mut text = String::new();
        let mut rest = res.lua.as_str();
        while let Some(i) = rest.find("([=[") {
            text.push_str(&rest[..i]);
            match rest[i..].find("]=])") {
                Some(e) => {
                    text.push_str("[[BLOB]]");
                    rest = &rest[i + e + 4..];
                }
                None => {
                    text.push_str(&rest[i..]);
                    rest = "";
                }
            }
        }
        text.push_str(rest);
        let mut names: Vec<String> = Vec::new();
        let mut i = 0;
        let t = text.as_bytes();
        while i + 3 < t.len() {
            if t[i] == b'.' && (t[i - 1].is_ascii_alphanumeric() || t[i - 1] == b'_') {
                let mut j = i + 1;
                while j < t.len() && (t[j].is_ascii_alphanumeric() || t[j] == b'_') {
                    j += 1;
                }
                // `s.name =` (the LHS of a field assignment)
                let mut k = j;
                while k < t.len() && t[k] == b' ' {
                    k += 1;
                }
                if k < t.len() && t[k] == b'=' && (k + 1 >= t.len() || t[k + 1] != b'=') {
                    let name = &text[i + 1..j];
                    // library lookups are `math.ldexp` style paths, skip them
                    let before = &text[i.saturating_sub(6)..i];
                    if !before.contains("math")
                        && !before.contains("string")
                        && !before.contains("table")
                    {
                        names.push(name.to_string());
                    }
                }
                i = j;
            } else {
                i += 1;
            }
        }
        assert!(!names.is_empty(), "no field assignments found");
        for n in &names {
            if n == "__index" || n == "__newindex" {
                continue; // Lua metatable keys, not generated names
            }
            assert!(
                n.len() <= 2,
                "seed {seed}: generated name {n:?} is {} characters: {}",
                n.len(),
                res.lua
            );
        }
    }
}

#[test]
fn unused_locals_and_functions_disappear() {
    let src = "local unused = 1 local kept = 2 \
               function never_called(a) return a end \
               local function also_never(x) return x end \
               print(kept)";
    let out = ib2::minify::minify(src, &ib2::minify::Options::default()).unwrap();
    assert_eq!(out.text, "local a=2 print(a)");
    // `unused` and `local function also_never` are locals; the latter is
    // counted here too (its name is a local) and as a dropped statement
    assert_eq!(out.stats.dropped_locals, 2);
    // the global function only; `local function also_never` is a local
    assert_eq!(out.stats.dropped_functions, 1);
}

#[test]
fn minified_chunk_runs_with_the_original_register_file() {
    if !have_tool("lua") || !have_tool("luac") {
        eprintln!("skipping: lua/luac not available");
        return;
    }
    let src = "local unused = {1, 2, 3}\n\
               local used = 7\n\
               print(used)\n";
    let original = compile(src).expect("compile");
    let out = ib2::minify::minify(src, &ib2::minify::Options::default()).unwrap();
    let (proto, _stats) = ib2::minify::recompile_keeping_registers(&out.text, &original, |s| {
        compile(s).ok_or_else(|| "luac failed".to_string())
    })
    .expect("recompile");
    // the register file is preserved, the dead store is gone
    assert_eq!(proto.max_stack, original.max_stack);
    assert!(proto.code.len() <= original.code.len());
    let data = chunk::write_chunk(&proto);
    let dir = std::env::temp_dir().join(format!("ib2-minchunk-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("m.luac");
    std::fs::write(&f, &data).unwrap();
    let got = std::process::Command::new("lua")
        .arg(&f)
        .output()
        .expect("lua");
    assert_eq!(String::from_utf8_lossy(&got.stdout), "7\n");
}

#[test]
fn stripping_a_chunk_keeps_it_running() {
    if !have_tool("lua") || !have_tool("luac") {
        eprintln!("skipping: lua/luac not available");
        return;
    }
    let proto = match compile("local unused = 1 local v = 5 print(v)") {
        Some(p) => p,
        None => return,
    };
    let data = chunk::write_chunk(&proto);
    let (stripped, stats) = ib2::minify::strip_chunk(&data).unwrap();
    assert!(stats.removed >= 1, "nothing was removed");
    let dir = std::env::temp_dir().join(format!("ib2-strip-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("s.luac");
    std::fs::write(&f, &stripped).unwrap();
    let got = std::process::Command::new("lua")
        .arg(&f)
        .output()
        .expect("lua");
    assert_eq!(String::from_utf8_lossy(&got.stdout), "5\n");
}

/// The source with every string literal blanked out, so a `--` that happens to
/// fall inside generated data is not mistaken for a comment.
fn unquoted(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let b: Vec<char> = src.chars().collect();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c == '\'' || c == '"' {
            let q = c;
            out.push(' ');
            i += 1;
            while i < b.len() {
                if b[i] == '\\' {
                    i += 2;
                    continue;
                }
                if b[i] == q {
                    i += 1;
                    break;
                }
                i += 1;
            }
            out.push(' ');
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

#[test]
fn obfuscated_output_is_always_minified() {
    if !have_tool("lua") || !have_tool("luac") {
        eprintln!("skipping: lua/luac not available");
        return;
    }
    let src = "local t = {1, 2, 3}\n-- a comment that must not survive\n\
               local function sum(a) local s = 0 for i = 1, #a do s = s + a[i] end return s end\n\
               print(sum(t), #t)\n";
    let proto = match compile(src) {
        Some(p) => p,
        None => return,
    };
    let res = Obfuscator::new(ObfuscationSettings::default(), 7)
        .run_chunk(&proto)
        .unwrap();

    // one line, no comments, no blank lines — this is the last stage of every
    // obfuscation, not an optional extra
    assert!(!res.lua.contains('\n'), "obfuscated output is not one line");
    // `--` on its own is not a comment: the base-86 payload is arbitrary text
    // drawn from an alphabet that contains `-`, so `--` shows up inside string
    // literals by chance. Strip the literals before looking for comments.
    assert!(
        !unquoted(&res.lua).contains("--"),
        "a comment survived the last stage"
    );
    assert!(
        !unquoted(&res.lua).contains("--[["),
        "a block comment survived"
    );
    assert!(res.stats.lua_before_minify > res.stats.lua_after_minify);
    assert_eq!(res.lua.len(), res.stats.lua_after_minify);

    // and it still runs
    assert_eq!(run(&res.lua).expect("run obfuscated"), "6\t3\n");
}

#[test]
fn disabling_the_last_stage_keeps_the_watermark() {
    let proto = match compile("print(1)") {
        Some(p) => p,
        None => return,
    };
    let mut opts = Obfuscator::new(ObfuscationSettings::default(), 7);
    opts.minify_output = false;
    let res = opts.run_chunk(&proto).unwrap();
    assert!(res.lua.contains("IronBrew:tm:"));
    assert!(res.lua.contains('\n'));
}

#[test]
fn bytecode_payload_is_printable_and_escape_free() {
    if !have_tool("lua") || !have_tool("luac") {
        eprintln!("skipping: lua/luac not available");
        return;
    }
    let src = "local function f(a, b)\n  local t = {}\n  for i = 1, 10 do t[i] = (a * i + b) % 7 end\n  return t\nend\n\
               local s = 0\nfor _, v in ipairs(f(3, 5)) do s = s + v end\nprint(s)\n";
    let proto = match compile(src) {
        Some(p) => p,
        None => return,
    };
    for seed in [1, 7, 42] {
        let res = Obfuscator::new(ObfuscationSettings::default(), seed)
            .run_chunk(&proto)
            .unwrap();
        // a padded payload is never larger as base-86 text, so the layer runs
        assert!(res.stats.base86, "seed {seed}: base86 layer did not run");
        // no `\ddd` escapes anywhere: payload and compression alphabet are both
        // carried as base-86 text
        assert!(
            !res.lua.contains('\\'),
            "seed {seed}: escape sequence in the output"
        );
        assert!(
            res.lua.is_ascii(),
            "seed {seed}: non-ASCII byte in the output"
        );
        assert_eq!(
            res.stats.base86_alphabet.len(),
            86,
            "seed {seed}: alphabet is not 86 symbols"
        );
        assert_eq!(
            res.stats
                .base86_alphabet
                .chars()
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            86,
            "seed {seed}: alphabet has a repeated symbol"
        );
        // No window of the emitted file may be a set of 86 distinct symbols:
        // that used to be the signature of "concatenate the alphabet in front
        // of the payload", and it is the one feature a stranger can spot
        // without knowing anything about the format.
        let bytes = res.lua.as_bytes();
        let widest = (0..bytes.len().saturating_sub(85))
            .map(|i| {
                bytes[i..i + 86]
                    .iter()
                    .copied()
                    .collect::<std::collections::BTreeSet<u8>>()
                    .len()
            })
            .max()
            .unwrap_or(0);
        assert!(
            widest < 86,
            "seed {seed}: an 86-symbol window is a giveaway alphabet header"
        );
        // (3*i + 5) % 7 over i = 1..10 sums to 26
        assert_eq!(run(&res.lua).expect("run obfuscated"), "26\n");
    }
}

#[test]
fn the_result_is_one_table_with_numbered_libraries() {
    // The program is a single table literal: every library function is stored
    // under a random number key beside one `[letter]=function(s)` per section. The two
    // kinds of field are shuffled together -- the libraries are not a block at
    // the front -- and one call at the end starts the entry section.
    let src = "print('hi')\n";
    let proto = match compile(src) {
        Some(p) => p,
        None => return,
    };
    // parse the pre-minify layout: the minified file is one line, but the
    // fields are the same, and this is a test about how the table is shaped
    let mut ob = Obfuscator::new(ObfuscationSettings::default(), 7);
    ob.minify_output = false;
    let res = ob.run_chunk(&proto).unwrap();
    assert!(
        res.lua.starts_with("return({"),
        "not a table: {}",
        &res.lua[..60.min(res.lua.len())]
    );
    assert!(res.lua.contains("}):"), "no entry call after the table");
    // The old flat form is gone: library functions are not copied into local
    // aliases such as `local Byte=string.byte` or `local Unpack=...`.
    for gone in [
        "local Byte=",
        "local Char=",
        "local Sub=",
        "local Concat=",
        "local Floor=",
        "local PCall",
        "local Unpack",
        "local Select",
        "local Setmetatable",
        "local GetFEnv",
        "local ToNumber",
        "Unpack(",
    ] {
        assert!(!res.lua.contains(gone), "{gone} survived");
    }

    let lit = res.lua.strip_prefix("return({").unwrap();
    let fields: Vec<&str> = lit.split(",\n").collect();
    let library_count = ib2::vmgen::LIBS.len();
    assert_eq!(
        fields.len(),
        library_count + 4,
        "expected {library_count} libraries + 4 sections"
    );
    let mut keys: Vec<u32> = Vec::new();
    let mut kinds: Vec<bool> = Vec::new();
    for f in &fields {
        let head = f
            .lines()
            .map(str::trim)
            .find(|l| !l.is_empty())
            .unwrap_or("");
        if let Some(rest) = head.strip_prefix('[') {
            let rb = rest.find("]=").expect("library field");
            keys.push(rest[..rb].parse().unwrap());
            kinds.push(true);
        } else {
            assert!(
                head.contains("=function(s)"),
                "unexpected field head: {head}"
            );
            kinds.push(false);
        }
    }
    assert_eq!(
        keys.len(),
        library_count,
        "expected {library_count} library keys, got {keys:?}"
    );
    let contiguous: Vec<u32> = (1..=library_count as u32).collect();
    assert_ne!(
        keys, contiguous,
        "library keys are still contiguous in order"
    );
    // the libraries are interleaved with the sections, not parked in a block:
    // at least one section must sit between two library entries, which means
    // the libraries form more than one run of adjacent fields
    let runs = kinds
        .split(|&is_lib| !is_lib)
        .filter(|run| !run.is_empty())
        .count();
    assert!(
        runs >= 2,
        "library entries are still one contiguous block: {kinds:?}"
    );
    assert!(
        kinds.iter().any(|&is_lib| is_lib) && kinds.iter().any(|&is_lib| !is_lib),
        "expected both libraries and sections: {kinds:?}"
    );
    // Each library path is present in the table literal, while the VM invokes
    // functions only through numeric slots (never through a local alias).
    for (_, lib) in ib2::vmgen::LIBS {
        assert!(res.lua.contains(lib), "no {lib} in the library table");
        for line in res
            .lua
            .lines()
            .filter(|line| line.trim_start().starts_with("local "))
        {
            assert!(
                !line.contains(lib),
                "library {lib} was copied to a local alias: {line}"
            );
        }
    }
    for direct_call in [
        "string.byte(",
        "string.char(",
        "string.sub(",
        "string.gsub(",
        "table.concat(",
        "table.insert(",
        "table.unpack(",
        "math.floor(",
        "math.ldexp(",
        "getfenv(",
        "setmetatable(",
        "select(",
        "unpack(",
        "tonumber(",
        "pcall(",
        "ipairs(",
        "error(",
        "bit.bxor(",
        ":sub(",
        ":gsub(",
    ] {
        assert!(
            !res.lua.contains(direct_call),
            "direct library call {direct_call} escaped the numeric table"
        );
    }
    // no leftover template placeholders
    for bad in ["[KEY", "[F_", "[S0]", "[S1]", "[S2]", "[S3]"] {
        assert!(!res.lua.contains(bad), "placeholder {bad} survived");
    }
}

#[test]
fn the_library_entries_are_not_in_a_fixed_slot_order() {
    // Random number keys are not enough on their own: if the library entries
    // keep coming out in the same sequence every run, a reader can rebuild the
    // map by counting. Draw several seeds and require both the order of the
    // entry values and the position of the first library field to vary.
    let proto = match compile("print('hi')\n") {
        Some(p) => p,
        None => return,
    };
    let mut orders: Vec<Vec<String>> = Vec::new();
    let mut first_positions: Vec<usize> = Vec::new();
    for seed in 1..=12 {
        let mut ob = Obfuscator::new(ObfuscationSettings::default(), seed);
        ob.minify_output = false;
        let res = ob.run_chunk(&proto).unwrap();
        let lit = res.lua.strip_prefix("return({").unwrap();
        let fields: Vec<&str> = lit.split(",\n").collect();
        let mut order = Vec::new();
        let mut first = usize::MAX;
        for (i, f) in fields.iter().enumerate() {
            let head = f
                .lines()
                .map(str::trim)
                .find(|l| !l.is_empty())
                .unwrap_or("");
            if let Some(rest) = head.strip_prefix('[') {
                if let Some(rb) = rest.find("]=") {
                    if rest[..rb].parse::<u32>().is_ok() {
                        if first == usize::MAX {
                            first = i;
                        }
                        let val = &rest[rb + 2..];
                        let end = val.find('}').unwrap_or(val.len());
                        order.push(val[..end].to_string());
                    }
                }
            }
        }
        assert_eq!(
            order.len(),
            ib2::vmgen::LIBS.len(),
            "seed {seed}: {order:?}"
        );
        orders.push(order);
        first_positions.push(first);
    }
    let firsts: std::collections::HashSet<&str> = orders.iter().map(|o| o[0].as_str()).collect();
    assert!(
        firsts.len() > 1,
        "the first library slot is the same every seed: {:?}",
        orders.iter().map(|o| &o[0]).collect::<Vec<_>>()
    );
    let distinct: std::collections::HashSet<&Vec<String>> = orders.iter().collect();
    assert!(
        distinct.len() > 1,
        "every seed produced the same slot order"
    );
    // where the first library entry lands must move too
    let min_start = *first_positions.iter().min().unwrap();
    let max_start = *first_positions.iter().max().unwrap();
    assert!(
        max_start > min_start,
        "the first library entry is always field {min_start}"
    );
}

#[test]
fn the_decoder_never_raises() {
    // An `error()` inside the decoder is a free oracle for anyone poking at the
    // file: flip a symbol, and the decoder tells you whether you landed on
    // something meaningful. Nothing in the emitted file may validate itself.
    let src = "print('hello')\n";
    let proto = match compile(src) {
        Some(p) => p,
        None => return,
    };
    for seed in [1, 7, 42, 99] {
        let res = Obfuscator::new(ObfuscationSettings::default(), seed)
            .run_chunk(&proto)
            .unwrap();
        // the only `error` left is the VM's own trap for program-level
        // exceptions, which carries the script's message and nothing else
        assert!(
            !res.lua.contains("error('e')") && !res.lua.contains("error(\"e\")"),
            "seed {seed}: the decoder has a validation trap"
        );
    }
}

#[test]
fn base86_alphabet_changes_with_the_seed() {
    let mut seen = std::collections::BTreeSet::new();
    for seed in [1, 2, 3, 7, 99] {
        let mut rng = ib2::rng::DotNetRandom::new(seed);
        let al = ib2::compress::Base86::random(&mut rng);
        let text: String = al.symbols.iter().map(|b| *b as char).collect();
        assert!(seen.insert(text), "seed {seed} reused an alphabet");
    }
}
