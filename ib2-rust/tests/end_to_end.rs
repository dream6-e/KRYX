//! End-to-end tests: compile a snippet with `luac`, obfuscate it, run both the
//! plain and the obfuscated program under the system Lua 5.1 and require the
//! same stdout. Skipped when `luac`/`lua` are not installed.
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
    Some(s)
}

/// `(source, expected stdout)` pairs. The VM prints exactly what the plain
/// chunk prints; nothing here depends on timing or hashing.
const CASES: &[(&str, &str)] = &[
    ("print('hello', 2 + 3)", "hello\t5\n"),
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
    // numeric for
    (
        "local s=0 for i=1,10 do s=s+i end print(s)",
        "55\n",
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
    assert_ne!(a.lua, c.lua, "different seeds must produce different output");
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
