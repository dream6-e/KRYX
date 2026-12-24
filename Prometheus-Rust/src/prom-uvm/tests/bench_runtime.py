#!/usr/bin/env python3
"""Runtime baseline bench for prom-uvm (PLAN §9.6 / §13).

Times container decode and closure execution separately on the repo Luau
binary, using the same hand-assembled loop-sum proto as phase1_lua_check
(loop bound 2000). Absolute numbers are machine-dependent; track the
min-of-3 trend across changes. The A/B comparison that shaped the current
template (table columns + inline RK vs pure buffer fetch) is recorded in
PLAN §9.6.

Run:  python3 tests/bench_runtime.py     (from the prom-uvm directory)
"""
import importlib.util
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("chk", HERE / "phase1_lua_check.py")
chk = importlib.util.module_from_spec(spec)
spec.loader.exec_module(chk)

BOUND = 2000
ITERS = 300


def main():
    consts = [0, 1, BOUND]
    code = [
        ("LOADK", 0, chk.rk_const(0), 0), ("LOADK", 1, chk.rk_const(1), 0),
        ("LE", 2, chk.rk_reg(1), chk.rk_const(2)), ("JFALSE", 7, chk.rk_reg(2), 0),
        ("ADD", 0, chk.rk_reg(0), chk.rk_reg(1)), ("ADD", 1, chk.rk_reg(1), chk.rk_const(1)),
        ("JMP", 2, 0, 0), ("MOVE", 2, chk.rk_reg(0), 0), ("RETURN", 2, 1, 0),
    ]
    cont = chk.encode_container(chk.encode_proto(consts, code, max_regs=3))
    driver = f"""
local vmChunk = assert((loadstring)(runtimeSrc, "prom-uvm runtime"))
local t0 = os.clock(); local acc = 0
for i = 1, {ITERS} do acc += vmChunk(buffer.fromstring(containerStr))() end
print("decode+exec", os.clock() - t0, acc)
local clos = vmChunk(buffer.fromstring(containerStr))
local t1 = os.clock(); local acc2 = 0
for i = 1, {ITERS} do acc2 += clos() end
print("exec", os.clock() - t1, acc2)
local t2 = os.clock(); local sink = nil
for i = 1, 3000 do sink = vmChunk(buffer.fromstring(containerStr)) end
print("decode3000", os.clock() - t2)
"""
    src = (f'local runtimeSrc = "{chk.esc_bytes(chk.render_runtime().encode())}"\n'
           f'local containerStr = "{chk.esc_bytes(cont)}"\n' + driver)
    f = chk.TMP / "bench_runtime.lua"
    f.parent.mkdir(parents=True, exist_ok=True)
    f.write_text(src, encoding="utf-8")

    expected = BOUND * (BOUND + 1) // 2 * ITERS
    best = {}
    for _ in range(3):
        r = subprocess.run([str(chk.LUAU), str(f)], capture_output=True, text=True, timeout=120)
        if r.returncode != 0:
            print(r.stderr)
            return 1
        for line in r.stdout.strip().splitlines():
            parts = line.split()
            name, t = parts[0], parts[1]
            if len(parts) == 3:
                assert int(parts[2]) == expected, (line, expected)
            best[name] = min(best.get(name, 1e9), float(t))
    for name in ("decode+exec", "exec", "decode3000"):
        print(f"{name:<12} {best[name]:.4f}s (min of 3, loop bound {BOUND}, correctness ok)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
