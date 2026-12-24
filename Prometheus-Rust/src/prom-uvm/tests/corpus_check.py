#!/usr/bin/env python3
"""Differential corpus for prom-uvm compiler+runtime (PLAN §15 phase 2 gate).

Each case is a small Luau program covering one feature area. It is run
natively and compiled+run through prom-uvm (debug or release binary); the
stdout must match (error location prefixes are normalized away: the VM has
no debug info, so `error()` messages carry the runtime chunk name/line
instead of the source file/line -- an inherent, accepted difference).

Requires a built prom-uvm binary and the repo Luau. Run from anywhere:

    python3 tests/corpus_check.py [seed] [name-filter]

Defaults: seed 42, all cases. LUAU_BIN env var overrides the Luau path.
"""
import os
import pathlib, subprocess, sys, tempfile

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[3]  # repo root (…/Prometheus-Rust/src/prom-uvm/tests)
LUAU = pathlib.Path(os.environ.get("LUAU_BIN", ROOT / "环境" / "toolchains" / "bin" / "luau"))
BIN = next((ROOT / "Prometheus-Rust/src/target" / prof / "prom-uvm"
            for prof in ("release", "debug")
            if (ROOT / "Prometheus-Rust/src/target" / prof / "prom-uvm").exists()),
           ROOT / "Prometheus-Rust/src/target/release/prom-uvm")
SEED = int(sys.argv[1]) if len(sys.argv) > 1 else 42
ONLY = sys.argv[2] if len(sys.argv) > 2 else None

CASES = {}

def case(name, src):
    CASES[name] = src

case("negconst", """
print(-3, -1, 0 - 5, 2 * -7)
local a = -9223372036854775807
print(a > 0, a < 0)
print(32546768720824 % 1000)
print(-32546768720824 % 1000)
local t = {[-1] = "neg1", [-42] = "neg42", [32546768720824] = "big"}
print(t[-1], t[-42], t[32546768720824])
""")

case("numfor_more", """
for i = 1, 5 do if i == 3 then continue end print(i) end
local s = 0
for i = 5, 1, -2 do s += i end
print(s)
for i = 0, 1, 0.25 do print(i) end
local c = 0
for i = 10, 1, -3 do i = 999 c += 1 end
print(c)
for i = 1, 3 do for j = 1, 3 do if j == 2 then break end print(i, j) end end
""")

case("genfor", """
local t = {10, 20, 30}
for i, v in ipairs(t) do print(i, v) end
for k, v in pairs({a=1, b=2}) do print(k, v) end
local function iter(state, ctl)
  ctl += 1
  if ctl > 3 then return nil end
  return ctl, ctl * 100
end
for i, v in iter, nil, 0 do print("gen", i, v) end
for i, v in ipairs(t) do if i == 2 then continue end print("skip", i) end
local n = 0
for k in pairs({x=1}) do n += 1 end
print("n", n)
""")

case("repeat_until", """
local i = 0
repeat
  i += 1
  local done = i >= 3
until done
print(i)
local j = 0
repeat
  j += 1
  if j < 3 then continue end
  print("rep", j)
until j >= 4
local out = "unset"
repeat
  local x = 5
  out = x
until x == 5
print(out)
""")

case("while_continue", """
local i = 0 local s = 0
while i < 10 do
  i += 1
  if i % 2 == 0 then continue end
  s += i
  if s > 20 then break end
end
print(i, s)
""")

case("ifexpr", """
local function classify(x)
  return if x < 0 then "neg" elseif x == 0 then "zero" else "pos"
end
print(classify(-1), classify(0), classify(9))
local function may(cb) return if cb() then 111 else 222 end
print(may(function() return true end), may(function() return false end))
""")

case("compound", """
local t = {n = 10}
t.n += 5 print(t.n)
t.n *= 2 print(t.n)
local g = 1
g -= 3 print(g)
t["n"] //= 7 print(t.n)
local s = "a"
s ..= "b" print(s)
local arr = {3}
arr[1] += 4 print(arr[1])
""")

case("multiassign", """
local a, b, c = 1, 2
print(a, b, c)
local function f0() end
local function f1() return 10 end
local function f3() return 1, 2, 3 end
local w, x, y, z = f3()
print(w, x, y, z)
local p, q = f1(), f3()
print(p, q)
local r, s2 = f0(), 99
print(r, s2)
a, b = b, a
print(a, b)
g1, g2 = f3()
print(g1, g2)
""")

case("callargs", """
local function cat(...)
  local parts = {...}
  return table.concat(parts, ",")
end
local function two() return "x", "y" end
print(cat(two()))
print(cat(two(), "z"))
print(cat("a", two()))
print(cat())
local function id(v) return v end
print(id(id(id(42))))
local t = {m = function(self, a, b) return self.tag .. a .. b end, tag = "T:"}
print(t:m("!", "?"))
print(cat(two(), two()))
""")

case("vararg_more", """
local function show(...)
  print(select("#", ...), ...)
  local a, b = ...
  print(a, b)
  return ...
end
print(show(1, 2, 3))
print(show())
local function wrap(...)
  return show(0, ...)
end
print(wrap(7, 8))
local function mid(...)
  print(1, ..., 3)
end
mid(2)
mid(2, 2.5)
""")

case("tablector", """
local function two() return 8, 9 end
local t = {two(), 99}
print(t[1], t[2], t[3])
local t2 = {1, two()}
print(t2[1], t2[2], t2[3], t2[4])
local t3 = {a = 1, 10, b = 2, 20}
print(t3.a, t3[1], t3.b, t3[2])
local function v(...)
  return {...}
end
local t4 = v(1, 2, 3)
print(t4[1], t4[3])
local t5 = {v(4, 5)}
print(t5[1][2])
local key = "dyn"
local t6 = {[key] = 77, [1 + 1] = "two"}
print(t6.dyn, t6[2])
local nested = {{1, 2}, {3}}
print(nested[1][2], nested[2][1])
print(#{})
""")

case("closures_loop", """
local fns = {}
for i = 1, 3 do fns[i] = function() return i end end
print(fns[1](), fns[2](), fns[3]())
local gfns = {}
for j, v in ipairs({"a", "b"}) do gfns[j] = function() return v end end
print(gfns[1](), gfns[2]())
local counter = function()
  local n = 0
  return function() n += 1 return n end
end
local c1, c2 = counter(), counter()
print(c1(), c1(), c2())
local function outer(a)
  return function()
    return function() return a end
  end
end
print(outer(55)()())
""")

case("closures_mutual", """
local function isEven(n)
  if n == 0 then return true end
  return isOdd(n - 1)
end
local function isOdd(n)
  if n == 0 then return false end
  return isEven(n - 1)
end
print(isEven(10), isOdd(7))
local fib
fib = function(n)
  if n < 2 then return n end
  return fib(n - 1) + fib(n - 2)
end
print(fib(12))
local shared
do
  local secret = 1
  local inc = function() secret += 1 end
  local get = function() return secret end
  shared = {inc, get}
end
shared[1]() shared[1]()
print(shared[2]())
""")

case("env_wrap", """
local E = {}
local function a(c)
  return function(F)
    setfenv(c, setmetatable(F, {__index = _G}))
    return function(...) return c(...) end
  end
end
local big = function(...)
  local helper = function() return w.unpack end
  return helper() ~= nil and SL ~= nil and T == select
end
local wrapped = a(big)({w = table, SL = unpack, T = select})
print(wrapped())
local g = function() return myglob end
setfenv(g, setmetatable({}, {__index = _G}))
print(g())
myglob = 123
print(g())
print(getfenv(0).myglob)
""")

case("pcall_cases", """
local function boom() error("kaboom") end
print(pcall(boom))
print(pcall(function() return 5 end))
local function errt() error({code = 7}) end
local ok, e = pcall(errt)
print(ok, e.code, type(e))
local ok2, e2 = xpcall(boom, function(m) return "handled:" .. tostring(m) end)
print(ok2, e2)
print(xpcall(function(a, b) return a + b end, function() return -1 end, 20, 3))
local function deep() return boom() end
print(pcall(deep))
""")

case("strings", """
print("a" .. "b" .. 1 .. 2.5)
print(#"hello")
local x, y = "wor", "ld"
print("hello {x} {y}!")
print(string.format("%d-%s", 42, "z"))
local s = "abc"
s ..= string.rep(s, 2)
print(s, #s)
print(("x"):rep(3))
""")

case("shortcircuit", """
local log = {}
local function t(name, v) log[#log + 1] = name return v end
local r = t("a", false) or t("b", true) and t("c", false) or t("d", true)
print(table.concat(log, ","), r)
log = {}
local r2 = not t("x", nil) and t("y", 0)
print(table.concat(log, ","), r2)
print(nil or false or 0 or "last")
print(1 and 2 and nil and 3)
""")

case("index_chains", """
local t = {a = {b = {c = 42}}, f = function(x) return x + 1 end}
print(t.a.b.c)
t.a.b.c += 8
print(t.a.b.c)
print(t.f(10))
local tt = {}
tt[t.f(1)] = "two"
print(tt[2])
local methods = {sub = {run = function(self, v) return self.base + v end, base = 100}}
print(methods.sub:run(23))
print(t["a"]["b"]["c"])
""")

case("deep_exprs", """
local function two() return 3, 4 end
local a, b = two()
local t = {[a + b] = "sum", f = function(x) return x * 2 end}
print(t.f(t[a + b] == "sum" and 21 or 0))
print((1 + 2) * (3 + 4) - 5 % 3 ^ 2)
print(#tostring(12345))
local s = ""
for i = 1, 3 do s ..= i end
print(s)
print(- -5, not not nil, #"")
""")

case("funcdecl_forms", """
local t = {v = 1}
function t.get() return t.v end
function t:add(x) return self.v + x end
print(t.get(), t:add(41))
local outer = {}
outer.inner = {}
function outer.inner.deep() return "deep" end
print(outer.inner.deep())
function globalfn() return "g" end
print(globalfn())
local function fact(n) if n <= 1 then return 1 end return n * fact(n - 1) end
print(fact(6))
""")

case("returns_more", """
local function two() return 5, 6 end
local function ret2() return two(), 99 end
print(ret2())
local function ret3() return 99, two() end
print(ret3())
local function ret4() return two(), two() end
print(ret4())
local function id(...) return ... end
print(id(1, 2, 3))
local function tail(n)
  if n == 0 then return "done" end
  return tail(n - 1)
end
print(tail(5000))
""")

case("decrypt_like", """
local Y = string
local F = {}
local names = {"byte", "char", "rep", "len"}
for i, nm in ipairs(names) do F[i * 10] = nm end
local function c(n) return n * 10 end
local function v(...) return ... end
local d = {}
d[65] = 1
local function getfn(k) return Y[F[v(c(k))]] end
print(getfn(1)("A", 2))
print(getfn(3)("ab", 3))
print(d[Y[F[v(c(2))] ]("Z")])
local pack = function(...) return {n = select("#", ...), ...} end
local function calldyn(k, ...)
  local p = pack(...)
  return Y[F[k]](table.unpack(p, 1, p.n))
end
print(calldyn(c(4), "hello"))
""")

case("pack_unpack", """
local function pack(...)
  return {n = select("#", ...), ...}
end
local function apply(f, p)
  return f(table.unpack(p, 1, p.n))
end
local sum = function(a, b, c) return (a or 0) + (b or 0) + (c or 0) end
print(apply(sum, pack(1, 2, 3)))
print(apply(sum, pack(9)))
local function mid(...)
  return 0, ..., 99
end
print(mid())
print(mid(1, 2))
local p = pack(mid(5))
print(p.n, p[1], p[2], p[3])
""")

case("coroutine_basic", """
local co = coroutine.create(function(a)
  local b = coroutine.yield(a + 1)
  return b * 2
end)
print(coroutine.resume(co, 10))
print(coroutine.resume(co, 21))
print(coroutine.status(co))
local wf = coroutine.wrap(function(x) coroutine.yield(x) return x + 5 end)
print(wf(1))
print(wf())
""")

case("nested_calls_eval", """
local log = {}
local function mk(name)
  log[#log + 1] = "mk:" .. name
  return function(...) log[#log + 1] = "call:" .. name return ... end
end
local r = mk("f")(mk("g")("x"), mk("h")("y"))
print(table.concat(log, " "))
print(r)
local t = {[{1}] = "k"}
print(t[1])
""")

case("big_table_keys", """
local F = {}
for i = 1, 50 do F[i * 1000003] = "v" .. i end
local s = 0
for i = 1, 50 do if F[i * 1000003] then s += 1 end end
print(s)
local G = {[32546768720824] = "bigkey", [-987654321] = "negkey"}
print(G[32546768720824], G[-987654321])
local total = 0
for k, v in pairs(F) do total += 1 end
print(total)
""")

case("string_build_loop", """
local pieces = {}
for i = 1, 5 do pieces[i] = string.char(96 + i) end
print(table.concat(pieces))
local acc = ""
for i = 1, 100 do acc ..= "x" end
print(#acc)
local function chr(n) return string.char(n) end
print(chr(65) .. chr(66) .. chr(67))
""")

case("method_self_table", """
local Vec = {}
Vec.__index = Vec
function Vec.new(x, y) return setmetatable({x = x, y = y}, Vec) end
function Vec:sum() return self.x + self.y end
function Vec:scale(k) self.x *= k self.y *= k return self end
local v = Vec.new(3, 4)
print(v:sum())
print(v:scale(10):sum())
print(v.x, v.y)
print(getmetatable(v) == Vec)
""")

case("error_values", """
local function try(f)
  local ok, e = pcall(f)
  return ok, type(e), tostring(e):len() > 0
end
print(try(function() error("msg") end))
print(try(function() error(42) end))
print(try(function() local t = nil return t.x end))
print(try(function() return "fine" end))
print(pcall(string.byte, nil))
""")

case("and_or_values", """
print(0 and "zero-truthy")
print(false or "fallback")
print(nil and error("no"))
print("" and "empty-truthy")
local a = nil or nil or nil
print(a)
print((1 == 1) and (2 ~= 3) or "no")
print(not 0, not nil, not false, not "")
""")

case("loop_closure_capture_cell", """
local fs = {}
for i = 1, 3 do
  local captured = i * 10
  fs[i] = function() return captured end
end
print(fs[1](), fs[2](), fs[3]())
local gs = {}
local i = 0
while i < 3 do
  i += 1
  local c = i
  gs[i] = function() c += 100 return c end
end
print(gs[1](), gs[2]())
print(gs[1]())
""")

case("empty_and_nil", """
local a, b, c
print(a, b, c)
local t = {}
print(t.missing, t[1])
local function noret() end
local x, y = noret(), 5
print(x, y)
if noret() then print("bad") else print("ok") end
print(#t)
local arr = {nil, nil, 3}
print(arr[3], #arr)
""")

case("comparison_ops", """
print(1 < 2, 2 <= 2, 3 > 4, 4 >= 4, 5 == 5, 5 ~= 6)
print("a" < "b", "abc" == "abc")
print(1 == 1.0, 0.1 + 0.2 == 0.3)
local x = 5
print(x < 10 and x > 1)
print(nil == nil, nil == false)
print(2^53, 2^53 + 1 == 2^53)
""")

case("arith_ops", """
print(7 // 2, 7 % 2, -7 // 2, -7 % 2)
print(2^10, 9^0.5)
print(1e3, 1.5e-3)
print(10 - 2 - 3, 2 * 3 % 4)
print(-(3 + 4), #{1,2,3})
print(100 / 7)
""")

case("vararg_in_ctor_and_call", """
local function collect(...)
  local t = {...}
  local u = {0, ...}
  return #t, t[1], u[1], u[2], u[3]
end
print(collect(7, 8))
print(collect())
local function passthrough(...)
  return collect(...)
end
print(passthrough(1, 2, 3))
""")

case("deep_tail", """
local function loop(n, acc)
  if n == 0 then return acc end
  return loop(n - 1, acc + n)
end
print(loop(10000, 0))
local function even(n) if n == 0 then return true end return odd(n - 1) end
local function odd(n) if n == 0 then return false end return even(n - 1) end
print(even(10001))
""")

import re
LOC_RE = re.compile(r'(?:LuaVM::<script>|\[string "[^"]*"\]|[\w./-]+\.lua):\d+:')
def norm(out):
    # Error location prefixes differ inherently (VM has no debug info;
    # native errors carry the temp file path).
    out = LOC_RE.sub('<loc>:', out)
    return re.sub(r'(?:<loc>:\s*)+', '<loc>:', out)

def run_one(name, src, seed):
    with tempfile.TemporaryDirectory() as td:
        td = pathlib.Path(td)
        srcf = td / "case.lua"
        benchf = td / "bench.lua"
        srcf.write_text(src)
        cp = subprocess.run([str(BIN), "--from-luau", "--seed", str(seed),
                             "--out-bench", str(benchf), str(srcf)],
                            capture_output=True, text=True)
        if cp.returncode != 0:
            return (f"COMPILE FAIL: {cp.stderr.strip()[:200]}", None, None)
        try:
            nat = subprocess.run([str(LUAU), str(srcf)], capture_output=True, text=True, timeout=6)
            nat_out = nat.stdout
        except subprocess.TimeoutExpired:
            return ("NATIVE TIMEOUT", None, None)
        try:
            comp = subprocess.run([str(LUAU), str(benchf)], capture_output=True, text=True, timeout=6)
            comp_out = "\n".join(l for l in comp.stdout.splitlines()
                                  if not l.startswith("RESULT") and not l.startswith("COUNT"))
            if comp_out and nat_out.endswith("\n"):
                comp_out += "\n"
        except subprocess.TimeoutExpired:
            return ("COMPILED TIMEOUT", nat_out, "")
        return (None, nat_out, comp_out if comp_out else nat_out if False else comp_out)

def main():
    failed = 0
    for name in sorted(CASES):
        if ONLY and ONLY not in name:
            continue
        err, nat, comp = run_one(name, CASES[name], SEED)
        if err:
            print(f"FAIL {name}: {err}")
            failed += 1
            continue
        if norm(nat) == norm(comp):
            print(f"ok   {name}")
        else:
            failed += 1
            print(f"FAIL {name} (seed {SEED})")
            print(f"  native:   {nat[:300]!r}")
            print(f"  compiled: {comp[:300]!r}")
    print(f"{len(CASES)-failed if not ONLY else ''} corpus seed={SEED}: {'ALL OK' if failed==0 else str(failed)+' FAILED'}")
    return 1 if failed else 0

if __name__ == "__main__":
    sys.exit(main())
