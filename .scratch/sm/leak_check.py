"""Measure how much of a generated state machine is readable *in source order*.

Nothing is executed; the artifact (a --pretty Lua file) is only scanned.

Three shapes are measured:

  A. equality dispatch   `if S == 1 then ... if S == 2 then ...`
     -> are the ids contiguous and ascending, i.e. does reading the chain
        top-to-bottom enumerate the states in their natural order?
  B. linear pc           `local Q = x; x = x + 1`  (fetch by increment)
     -> a sequential program counter: the instruction stream is read in order.
  C. arithmetic states   a threshold table whose values form an increasing
     sequence (legacy emitter: v += rng.range(3, 71))
     -> tree position = state rank = source order.

usage: python3 leak_check.py artifact.pretty.lua [...]
"""
import re, sys

NUM = r'(0[xX][0-9a-fA-F]+|\d+)'
EQ = re.compile(rf'^\s*(?:if|elseif)\s+(\w+)\s*==\s*{NUM}\s+then\s*$')
TBL = re.compile(r'^\s*local (\w+) = \{\s*$')
ENTRY = re.compile(rf'^\s*({NUM}),\s*$')
PC = re.compile(r'^\s*local (\w+) = (\w+);\s*$')

def check(path):
    lines = open(path).read().split('\n')
    eq, pc, tables = {}, 0, []

    cur = None
    for i, raw in enumerate(lines):
        s = raw.strip()
        m = TBL.match(raw)
        if m:
            cur = (i + 1, m.group(1), [])
            tables.append(cur)
            continue
        if cur:
            e = ENTRY.match(raw)
            if e:
                cur[2].append(int(e.group(1), 0)); continue
            if s in ('};', '}'):
                cur = None
        m = EQ.match(s)
        if m:
            eq.setdefault(m.group(1), []).append((i + 1, int(m.group(2), 0)))
        m = PC.match(s)
        if m and i + 1 < len(lines):
            nxt = lines[i + 1].strip()
            if nxt == f'{m.group(2)} = {m.group(2)} + 1;':
                pc += 1

    print(f'== {path}')
    print(f'   B linear pc  (x = x + 1 fetch): {pc} site(s)')

    lens = [(v, s) for v, s in eq.items() if len(s) >= 4]
    for var, items in sorted(lens, key=lambda kv: -len(kv[1])):
        ids = [x for _, x in items]
        contiguous = ids == list(range(ids[0], ids[0] + len(ids)))
        asc = ids == sorted(ids)
        print(f'   A eq-dispatch {var}: {len(ids)} leaves, ids {ids[:10]}'
              f'{"..." if len(ids) > 10 else ""} contiguous={contiguous} ascending={asc}')

    for ln, name, vals in tables:
        if len(vals) < 4:
            continue
        steps = {b - a for a, b in zip(vals, vals[1:])}
        inc = vals == sorted(vals) and len(set(vals)) == len(vals)
        if inc and len(steps) <= 2:
            print(f'   C table {name} @line {ln}: {len(vals)} values, increasing '
                  f'steps={sorted(steps)} -> position = rank = source order')

for p in sys.argv[1:]:
    check(p)
