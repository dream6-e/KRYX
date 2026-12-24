#!/usr/bin/env python3
"""Phase-1 Lua-side check for prom-uvm (PLAN §15 phase 1 gate).

Mirrors encoder.rs in Python, renders the real in-tree runtime_template.lua
with a fixed test layout, hand-assembles two tiny protos (the same shape the
Rust compiler emits for the loop-sum and global samples), then runs them
with the repo Luau binary. This validates the container format and the VM
body before/without a Rust toolchain; Rust unit tests cover the compiler.

Run:  python3 tests/phase1_lua_check.py     (from the prom-uvm directory)
"""
import os
import random
import re
import struct
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]  # repo root (…/Prometheus-Rust/src/prom-uvm/tests)
LUAU = Path(os.environ.get("LUAU_BIN", ROOT / "环境" / "toolchains" / "bin" / "luau"))
TEMPLATE = (HERE.parent / "src" / "runtime_template.lua").read_text(encoding="utf-8")
TMP = ROOT / ".arena" / "prom-uvm-check"
TMP.mkdir(parents=True, exist_ok=True)

OPS = ["LOADK", "LOADNIL", "LOADBOOL", "MOVE", "ADD", "SUB", "MUL", "DIV",
       "IDIV", "MOD", "POW", "CONCAT", "NEG", "NOT", "LEN", "EQ", "NE",
       "LT", "LE", "GT", "GE", "JMP", "JFALSE", "JTRUE", "RETURN",
       "GETGLOBAL", "SETGLOBAL",
       "CELL", "GETCELL", "SETCELL", "GETUP", "SETUP", "TABLE", "GETTABLE",
       "SETTABLE", "SETLIST", "CLOSURE", "UPVALLOCAL", "UPVALUP", "VARARG",
       "CALL", "TAILCALL"]
_rng = random.Random(1234)
_wire = list(range(1, len(OPS) + 1))
_rng.shuffle(_wire)
WIRE = dict(zip(OPS, _wire))

LAYOUT = {
    "OFF_CHILD": 111111, "OFF_CONST": 222222, "OFF_INSTR": 333333,
    "COL_OP": 1000003, "COL_A": 2000003, "COL_B": 3000003, "COL_C": 4000003,
    "COL_CONSTS": 5000003, "COL_CHILDREN": 6000003, "COL_META": 7000003,
    "MASK_SEED": 2654435769, "STR_SEED": 2246822519, "JUMP_SEED": 3266489917,
    "NUM_SEED": 1234567919,
}
MAGIC = 0x4D565550
VERSION = 6


def _lcg(s):
    return (s * 1664525 + 1013904223) & 0xFFFFFFFF


def _lcg28(x):
    return (772109 * x + 99839573) % 268435456


def _xs29(l):
    l = (l ^ (l << 13)) & 0x1FFFFFFF
    l = (l ^ (l >> 13)) & 0x1FFFFFFF
    l = (l ^ (l << 14)) & 0x1FFFFFFF
    return l


def _mix(seed, idx):
    return (seed ^ ((idx * 2654435761) & 0xFFFFFFFF)) & 0xFFFFFFFF


def _jump_perm(n, seed):
    p = list(range(n))
    s = seed
    for i in range(n - 1, 0, -1):
        s = _lcg(s)
        j = (s * (i + 1)) >> 32
        p[i], p[j] = p[j], p[i]
    return p


def _lrot(x, n):
    return ((x << n) | (x >> (32 - n))) & 0xFFFFFFFF


def _rrot(x, n):
    return ((x >> n) | (x << (32 - n))) & 0xFFFFFFFF


def _str_encrypt(bs, seed):
    data = bs + b"\x00" * ((-len(bs)) % 4)
    words = [struct.unpack_from("<I", data, i)[0] for i in range(0, len(data), 4)]
    words = _cipher_words(words, seed, 6, 7, 5, 3)
    return b"".join(struct.pack("<I", w) for w in words)

def _cipher_words(words, seed, rounds, ra, rb, rc):
    s = seed
    keys = []
    for _ in range(rounds):
        s = _lcg(s)
        rk1 = (s ^ _lrot(s, 11)) & 0xFFFFFFFF
        s = _lcg(s)
        rk2 = (s ^ _rrot(s, 7)) & 0xFFFFFFFF
        s = _lcg(s)
        keys.append((rk1, rk2, s))
    words = list(words)
    for r in range(rounds):
        chain = keys[r][0]
        for i in range(len(words)):
            x = words[i] ^ chain
            x = _lrot(x, (ra * r + rb * i + rc) % 31 + 1)
            if r % 2 == 1:
                x = struct.unpack("<I", struct.pack(">I", x))[0]
            x = (x + keys[r][2]) & 0xFFFFFFFF
            x ^= keys[r][1]
            words[i] = x
            chain = x
    return words


def _tseed(ci, domain):
    return _mix(LAYOUT["NUM_SEED"], ci * 16 + domain)


def rk_reg(r):
    return r


def rk_const(k):
    return -k - 1


def render_runtime():
    src = TEMPLATE
    src = src.replace("%%MAGIC%%", str(MAGIC)).replace("%%VERSION%%", str(VERSION))
    for k, v in LAYOUT.items():
        src = src.replace(f"%%{k}%%", str(v))
    for op in OPS:
        src = src.replace(f"%%WIRE_{op}%%", str(WIRE[op]))
    seen = []
    for m in re.finditer(r"%%F_[A-Za-z0-9_]+%%", src):
        if m.group(0) not in seen:
            seen.append(m.group(0))
    alpha = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"
    used = set()
    idx = 0
    for tok in seen:
        while True:
            name = alpha[idx // 52] + alpha[idx % 52]
            idx += 1
            if name in ("do", "if", "in", "or") or name in used:
                continue
            break
        used.add(name)
        src = src.replace(tok, name)
    assert "%%" not in src, "unsubstituted token remains"
    return src


def encode_proto(consts, code, max_regs, children=(), params=0, vararg=1, _counter=None):
    if _counter is None:
        _counter = [0]
    my = _counter[0]
    _counter[0] += 1
    out = struct.pack("<I", len(children) + LAYOUT["OFF_CHILD"])
    out += struct.pack("<I", len(consts) + LAYOUT["OFF_CONST"])
    out += struct.pack("<I", len(code) + LAYOUT["OFF_INSTR"])
    out += struct.pack("<I", max_regs)
    out += bytes([params, vararg]) + struct.pack("<H", 0)
    for ci, c in enumerate(consts):
        if c is None:
            out += b"\x00" + struct.pack("<I", _cipher_words([0x4E], _tseed(ci, 4), 6, 13, 0, 11)[0])
        elif isinstance(c, bool):
            out += bytes([1]) + struct.pack("<I", _cipher_words([1 if c else 0], _tseed(ci, 3), 5, 13, 0, 3)[0])
        elif isinstance(c, int):
            bits = c & 0xFFFFFFFFFFFFFFFF
            lo, hi = _cipher_words([bits & 0xFFFFFFFF, bits >> 32], _tseed(ci, 1), 8, 11, 7, 5)
            out += b"\x02" + struct.pack("<II", lo, hi)
        elif isinstance(c, float):
            bits = struct.unpack("<Q", struct.pack("<d", c))[0]
            lo, hi = _cipher_words([bits & 0xFFFFFFFF, bits >> 32], _tseed(ci, 2), 9, 5, 13, 9)
            out += b"\x03" + struct.pack("<II", lo, hi)
        else:
            b = c.encode()
            out += b"\x04" + struct.pack("<I", len(b)) + _str_encrypt(b, _mix(LAYOUT["STR_SEED"], ci))
    perm = _jump_perm(len(code), _mix(LAYOUT["JUMP_SEED"], my))
    m28 = _lcg28(_mix(LAYOUT["MASK_SEED"], my) & 0x0FFFFFFF)
    kf = (m28 ^ ((m28 >> 29) & 7)) & 0x1FFFFFFF
    L = 0
    for i, (op, a, b, c) in enumerate(code):
        ap = perm[a] if op in ("JMP", "JFALSE", "JTRUE") else a
        stored = [WIRE[op], ap & 0xFFFFFFFF, b & 0xFFFFFFFF, c & 0xFFFFFFFF]
        if i == 0:
            L = stored[0]
            stored[0] ^= kf
            L = _xs29(L)
            stored[1] ^= (L >> 0) & 127
            stored[2] ^= (L >> 7) & 127
            stored[3] ^= (L >> 21) & 127
        else:
            L = _xs29(L)
            stored[0] ^= (L >> 14) & 127
            stored[1] ^= (L >> 0) & 127
            stored[2] ^= (L >> 7) & 127
            stored[3] ^= (L >> 21) & 127
        for w in stored:
            out += struct.pack("<I", w)
    for ch in children:
        out += encode_proto(*ch, _counter=_counter)
    return out


def encode_container(proto_bytes):
    return struct.pack("<I", MAGIC) + bytes([VERSION, 0]) + struct.pack("<H", 0) + proto_bytes


def esc_bytes(bs):
    return "".join("\\%03d" % b for b in bs)


def make_bench(name, container, driver):
    src = (
        f'local runtimeSrc = "{esc_bytes(render_runtime().encode())}"\n'
        f'local containerStr = "{esc_bytes(container)}"\n'
        + driver
    )
    path = TMP / f"{name}.lua"
    path.write_text(src, encoding="utf-8")
    return path


def run_luau(path):
    return subprocess.run([str(LUAU), str(path)], capture_output=True, text=True, timeout=30)


def check(name, cond, detail=""):
    status = "ok  " if cond else "FAIL"
    print(f"{status} {name} {detail}")
    if not cond:
        raise SystemExit(1)


def main():
    if not LUAU.exists():
        print(f"luau binary not found at {LUAU} (set LUAU_BIN)")
        return 1

    # Case 1: while-loop sum 1..10 == 55 (LoadK/Le/JFalse/Add/Jmp/Move/Return, RK consts)
    consts1 = [0, 1, 10]
    code1 = [
        ("LOADK", 0, rk_const(0), 0),    # s = 0
        ("LOADK", 1, rk_const(1), 0),    # i = 1
        ("LE", 2, rk_reg(1), rk_const(2)),  # i <= 10
        ("JFALSE", 7, rk_reg(2), 0),
        ("ADD", 0, rk_reg(0), rk_reg(1)),   # s = s + i
        ("ADD", 1, rk_reg(1), rk_const(1)),  # i = i + 1
        ("JMP", 2, 0, 0),
        ("MOVE", 2, rk_reg(0), 0),
        ("RETURN", 2, 1, 0),
    ]
    cont1 = encode_container(encode_proto(consts1, code1, max_regs=3))
    bench1 = make_bench("sum", cont1, """
local vmChunk = assert((load or loadstring)(runtimeSrc, "prom-uvm runtime"))
local closure = vmChunk(buffer.fromstring(containerStr))
local function pack(...) return { n = select("#", ...), ... } end
local res = pack(closure())
print("RESULT " .. tostring(res[1]))
print("COUNT " .. tostring(res.n))
print("SECOND " .. tostring(closure()))
""")
    r = run_luau(bench1)
    check("loop-sum runs", r.returncode == 0, r.stderr.strip())
    check("loop-sum == 55", "RESULT 55" in r.stdout, repr(r.stdout))
    check("loop-sum count == 1", "COUNT 1" in r.stdout)
    check("closure second call resets state (== 55)", "SECOND 55" in r.stdout, repr(r.stdout))

    # Case 2: globals round-trip (SetGlobal/GetGlobal) -> 42 + 8 == 50, _G.answer == 42
    consts2 = [42, "answer", 8]
    code2 = [
        ("LOADK", 0, rk_const(0), 0),
        ("SETGLOBAL", 0, rk_const(1), 0),
        ("GETGLOBAL", 1, rk_const(1), 0),
        ("ADD", 2, rk_reg(1), rk_const(2)),
        ("RETURN", 2, 1, 0),
    ]
    cont2 = encode_container(encode_proto(consts2, code2, max_regs=3))
    bench2 = make_bench("global", cont2, """
local vmChunk = assert((load or loadstring)(runtimeSrc, "prom-uvm runtime"))
local closure = vmChunk(buffer.fromstring(containerStr))
print("RESULT " .. tostring(closure()))
print("ANSWER " .. tostring(answer))
""")
    r = run_luau(bench2)
    check("global runs", r.returncode == 0, r.stderr.strip())
    check("global result == 50", "RESULT 50" in r.stdout, repr(r.stdout))
    check("global written == 42", "ANSWER 42" in r.stdout, repr(r.stdout))

    # Case 3: string container (not buffer) must be rejected at interface one
    bench3 = make_bench("badtype", cont1, """
local vmChunk = assert((load or loadstring)(runtimeSrc, "prom-uvm runtime"))
local closure = vmChunk(containerStr)
print("RESULT " .. tostring(closure()))
""")
    r = run_luau(bench3)
    check("string container rejected", r.returncode != 0,
          (r.stderr + r.stdout).strip()[:120])

    # Case 4: truncated container must error, not silently run
    bench4 = make_bench("truncated", cont1[:-3], """
local vmChunk = assert((load or loadstring)(runtimeSrc, "prom-uvm runtime"))
local closure = vmChunk(buffer.fromstring(containerStr))
print("RESULT " .. tostring(closure()))
""")
    r = run_luau(bench4)
    check("truncated container errors", r.returncode != 0, (r.stderr + r.stdout).strip()[:120])


    # Case 5: closures capture a shared cell (counter) -> RESULT 3
    child5 = ([1], [
        ("GETUP", 1, 0, 0),
        ("LOADK", 2, rk_const(0), 0),
        ("ADD", 0, 1, 2),
        ("SETUP", 0, 0, 0),
        ("GETUP", 0, 0, 0),
        ("RETURN", 0, 1, 0),
    ], 3)
    code5 = [
        ("LOADK", 0, rk_const(0), 0),
        ("CELL", 0, 0, 0),
        ("SETCELL", 0, 0, 0),
        ("CELL", 1, 0, 0),
        ("CLOSURE", 0, 0, 1),
        ("UPVALLOCAL", 0, 0, 0),
        ("SETCELL", 1, 0, 0),
        ("GETCELL", 0, 1, 0),
        ("CALL", 0, 0, 0),
        ("GETCELL", 0, 1, 0),
        ("CALL", 0, 0, 0),
        ("GETCELL", 0, 1, 0),
        ("TAILCALL", 0, 0, 0),
        ("RETURN", 0, 0, 0),
    ]
    cont5 = encode_container(encode_proto([0], code5, max_regs=2, children=[child5]))
    bench5 = make_bench("counter", cont5, """
local vmChunk = assert((load or loadstring)(runtimeSrc, "prom-uvm runtime"))
local closure = vmChunk(buffer.fromstring(containerStr))
print("RESULT " .. tostring(closure()))
""")
    r = run_luau(bench5)
    check("counter runs", r.returncode == 0, r.stderr.strip())
    check("counter == 3", "RESULT 3" in r.stdout, repr(r.stdout))

    # Case 6a: numeric for (sum 1..5) -> RESULT 15
    code6 = [
        ("LOADK", 0, rk_const(0), 0),   # s = 0
        ("CELL", 0, 0, 0),
        ("SETCELL", 0, 0, 0),
        ("LOADK", 0, rk_const(1), 0),   # init = 1 (r0), fin r1, step r2
        ("LOADK", 1, rk_const(2), 0),
        ("LOADK", 2, rk_const(1), 0),
    ]
    loop6 = len(code6)
    code6.append(("CELL", 1, 0, 0))       # i cell (fresh each iteration)
    code6.append(("SETCELL", 1, 0, 0))
    code6.append(("LT", 3, 2, rk_const(0)))
    jfneg = len(code6); code6.append(("JFALSE", 0, 3, 0))
    code6.append(("GE", 3, 0, 1))
    jmptest = len(code6); code6.append(("JMP", 0, 0, 0))
    code6[jfneg] = ("JFALSE", len(code6), 3, 0)
    pos6 = len(code6)
    code6.append(("LE", 3, 0, 1))
    jfend = len(code6); code6.append(("JFALSE", 0, 3, 0))
    code6[jmptest] = ("JMP", len(code6), 0, 0)
    code6.append(("GETCELL", 4, 0, 0))    # s = s + i
    code6.append(("GETCELL", 5, 1, 0))
    code6.append(("ADD", 3, 4, 5))
    code6.append(("SETCELL", 0, 3, 0))
    code6.append(("ADD", 0, 0, 2))
    code6.append(("JMP", loop6, 0, 0))
    code6[jfend] = ("JFALSE", len(code6), 3, 0)
    code6.append(("GETCELL", 0, 0, 0))
    code6.append(("RETURN", 0, 1, 0))
    cont6 = encode_container(encode_proto([0, 1, 5], code6, max_regs=6))
    bench6 = make_bench("numfor", cont6, bench5_driver := """
local vmChunk = assert((load or loadstring)(runtimeSrc, "prom-uvm runtime"))
local closure = vmChunk(buffer.fromstring(containerStr))
print("RESULT " .. tostring(closure()))
""")
    r = run_luau(bench6)
    check("numeric-for runs", r.returncode == 0, r.stderr.strip())
    check("numeric-for == 15", "RESULT 15" in r.stdout, repr(r.stdout))

    # Case 6b: tail recursion depth 100000 via trampoline -> RESULT 42
    child6b = ([0, 42, 1], [
        ("CELL", 0, 0, 0),
        ("SETCELL", 0, 0, 0),
        ("GETCELL", 1, 0, 0),
        ("LOADK", 2, rk_const(0), 0),
        ("EQ", 0, 1, 2),
        ("JFALSE", 8, 0, 0),
        ("LOADK", 0, rk_const(1), 0),
        ("RETURN", 0, 1, 0),
        ("GETUP", 0, 0, 0),
        ("GETCELL", 2, 0, 0),
        ("LOADK", 3, rk_const(2), 0),
        ("SUB", 1, 2, 3),
        ("TAILCALL", 0, 1, 0),
        ("RETURN", 0, 0, 0),
    ], 4, (), 1, 1)
    code6b = [
        ("CELL", 0, 0, 0),
        ("CLOSURE", 0, 0, 1),
        ("UPVALLOCAL", 0, 0, 0),
        ("SETCELL", 0, 0, 0),
        ("GETCELL", 0, 0, 0),
        ("LOADK", 1, rk_const(0), 0),
        ("TAILCALL", 0, 1, 0),
        ("RETURN", 0, 0, 0),
    ]
    cont6b = encode_container(encode_proto([100000], code6b, max_regs=2, children=[child6b]))
    bench6b = make_bench("tailrec", cont6b, bench5_driver)
    r = run_luau(bench6b)
    check("tail-recursion runs", r.returncode == 0, r.stderr.strip())
    check("tail-recursion == 42", "RESULT 42" in r.stdout, repr(r.stdout))

    # Case 7: table ctor + method call + generic for (ipairs) -> RESULT 36
    child7 = (["x"], [
        ("CELL", 0, 0, 0),
        ("SETCELL", 0, 0, 0),
        ("CELL", 1, 0, 0),
        ("SETCELL", 1, 1, 0),
        ("GETCELL", 0, 0, 0),
        ("LOADK", 1, rk_const(0), 0),
        ("GETTABLE", 0, 0, 1),
        ("GETCELL", 2, 1, 0),
        ("ADD", 0, 0, 2),
        ("RETURN", 0, 1, 0),
    ], 3, (), 2, 1)
    consts7 = [10, 20, 5, "x", "addx", 0, "ipairs", 1, 2, None]
    code7 = [
        ("CELL", 0, 0, 0),
        ("TABLE", 0, 2, 0),
        ("LOADK", 1, rk_const(0), 0), ("LOADK", 2, rk_const(7), 0), ("SETTABLE", 0, 2, 1),
        ("LOADK", 1, rk_const(1), 0), ("LOADK", 2, rk_const(8), 0), ("SETTABLE", 0, 2, 1),
        ("LOADK", 1, rk_const(3), 0), ("LOADK", 2, rk_const(2), 0), ("SETTABLE", 0, 1, 2),
        ("SETCELL", 0, 0, 0),
        ("CELL", 2, 0, 0),
        ("CLOSURE", 0, 0, 0),
        ("GETCELL", 1, 0, 0),
        ("SETTABLE", 1, rk_const(4), 0),
        ("SETCELL", 2, 0, 0),
        ("CELL", 1, 0, 0),
        ("LOADK", 0, rk_const(5), 0),
        ("SETCELL", 1, 0, 0),
        ("GETGLOBAL", 8, rk_const(6), 0),
        ("GETCELL", 9, 0, 0),
        ("CALL", 8, 1, 3),
        ("MOVE", 5, 8, 0), ("MOVE", 6, 9, 0), ("MOVE", 7, 10, 0),
    ]
    loop7 = len(code7)
    code7 += [
        ("CELL", 3, 0, 0),
        ("MOVE", 8, 5, 0), ("MOVE", 9, 6, 0), ("MOVE", 10, 7, 0),
        ("CALL", 8, 2, 2),
        ("EQ", 11, 8, rk_const(9)),
    ]
    jexit7 = len(code7); code7.append(("JTRUE", 0, 11, 0))
    code7 += [
        ("MOVE", 7, 8, 0),
        ("SETCELL", 3, 9, 0),
        ("GETCELL", 11, 1, 0),
        ("GETCELL", 12, 3, 0),
        ("ADD", 11, 11, 12),
        ("SETCELL", 1, 11, 0),
        ("JMP", loop7, 0, 0),
    ]
    code7[jexit7] = ("JTRUE", len(code7), 11, 0)
    code7 += [
        ("GETCELL", 1, 0, 0),
        ("GETTABLE", 0, 1, rk_const(4)),
        ("LOADK", 2, rk_const(7), 0),
        ("CALL", 0, 2, 1),
        ("GETCELL", 2, 1, 0),
        ("ADD", 0, 2, 0),
        ("RETURN", 0, 1, 0),
    ]
    cont7 = encode_container(encode_proto(consts7, code7, max_regs=13, children=[child7]))
    bench7 = make_bench("tablefor", cont7, bench5_driver)
    r = run_luau(bench7)
    check("table/method/generic-for runs", r.returncode == 0, r.stderr.strip())
    check("table/method/generic-for == 36", "RESULT 36" in r.stdout, repr(r.stdout))

    # Case: non-string consts (float/bool/nil/int) via v6 unified cipher
    constsT = [2.5, True, None, -7]
    codeT = [
        ("LOADK", 0, rk_const(0), 0),
        ("LOADK", 1, rk_const(1), 0),
        ("LOADK", 2, rk_const(2), 0),
        ("LOADK", 3, rk_const(3), 0),
        ("RETURN", 0, 4, 0),
    ]
    contT = encode_container(encode_proto(constsT, codeT, max_regs=4))
    benchT = make_bench("consttypes", contT, """
local vmChunk = assert((load or loadstring)(runtimeSrc, "prom-uvm runtime"))
local closure = vmChunk(buffer.fromstring(containerStr))
local function pack(...) return { n = select("#", ...), ... } end
local res = pack(closure())
print("RESULT " .. tostring(res[1]))
print("BOOL " .. tostring(res[2]))
print("NILV " .. tostring(res[3]))
print("INTV " .. tostring(res[4]))
print("COUNT " .. tostring(res.n))
""")
    rT = run_luau(benchT)
    check("const-types runs", rT.returncode == 0 and "RESULT 2.5" in rT.stdout, rT.stdout[:120])
    check("const-types values", "BOOL true" in rT.stdout and "NILV nil" in rT.stdout and "INTV -7" in rT.stdout and "COUNT 4" in rT.stdout, rT.stdout[:160])

    print("phase1_lua_check: all ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
