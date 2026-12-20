"""Prototype + benchmark: keep the hot path cheap, hide the graph from static folding.

Three artifacts, identical case sequence, same number of states:

  literal.lua  today's shape   : dispatch on random 5-digit states, threshold tree
                                 over literal numbers, leaf `return <state literal>`
                                 -> the whole graph is readable as text
  table.lua    naive hidng     : same, but the successor is `J[i]` with J written
                                 out literally  -> one read per step, graph still
                                 readable (just one indirection)
  hidden.lua   proposed        : dispatch on ranks 1..n (literal thresholds, so no
                                 table read in the comparison), case bodies placed
                                 at shuffled ranks, successor `J[i]` where J is
                                 *synthesised at load* by a Fisher-Yates pass over
                                 an LCG seed -> nothing to fold: the graph only
                                 exists after the init code runs

usage: python3 adv_dispatch.py   -> /tmp/adv_{literal,table,hidden}.lua
"""
import random

N = 128
ROUNDS = 5000
LIMIT = 400
M = 2147483647

def lcg(seed):
    x = seed % M
    while True:
        x = (x * 48271) % M
        yield x

def permutation(seed, n):
    """same Fisher-Yates the emitted Lua performs, so both sides agree"""
    g = lcg(seed)
    p = list(range(n))
    for i in range(n - 1, 0, -1):
        j = next(g) % (i + 1)
        p[i], p[j] = p[j], p[i]
    return p

def indent(text, pad):
    return '\n'.join(pad + '  ' + line for line in text.split('\n'))

def emit(kind, ids, seed):
    n = N
    p = permutation(seed, n)            # case k sits at rank p[k]
    rank_of_case = p
    body_of_rank = [0] * n
    for k in range(n):
        body_of_rank[p[k]] = k
    nxt = [rank_of_case[(k + 1) % n] for k in range(n)]   # successor rank per rank

    jtab = [0] * n                       # rank -> rank of the next case
    for r in range(n):
        jtab[r] = rank_of_case[(body_of_rank[r] + 1) % n]

    def leaf(k, rank):
        if kind == 'literal':
            succ = str(ids[(k + 1) % n])
        else:
            succ = f'J[{rank + 1}]'
        return (f'a = (a * 33 + {k + 1}) % 1000003;\n'
                f'c = c + 1;\n'
                f'if c >= LIMIT then\nreturn nil, a, c;\nend;\n'
                f'return {succ}, a, c;')

    def rec(lo, hi, depth):
        if hi - lo == 1:
            return leaf(order[lo], lo) if kind == 'literal' else leaf(body_of_rank[lo], lo)
        mid = lo + (hi - lo) // 2
        thr = str(ids[order[mid - 1]]) if kind == 'literal' else str(mid)
        pad = '  ' * (depth + 1)
        return (f'{pad}if S <= {thr} then\n'
                f'{indent(rec(lo, mid, depth + 1), pad)}\n'
                f'{pad}else\n'
                f'{indent(rec(mid, hi, depth + 1), pad)}\n'
                f'{pad}end;')

    order = sorted(range(n), key=lambda k: ids[k]) if kind == 'literal' else list(range(n))

    prelude = ''
    if kind == 'table':
        prelude = ('local J = {' + ','.join(str(x + 1) for x in jtab) + '};\n')
        start = str(rank_of_case[0] + 1)
    elif kind == 'hidden':
        prelude = f'''local J, T = {{}}, {{}};
do
  local x = {seed % 2147483647};
  for i = 0, {n - 1} do T[i] = i; end;
  for i = {n - 1}, 1, -1 do
    x = (x * 48271) % 2147483647;
    local j = x % (i + 1);
    T[i], T[j] = T[j], T[i];
  end;
  -- T[k] is the rank of case k; J maps a rank to the rank of the next case
  for k = 0, {n - 1} do J[T[k] + 1] = T[(k + 1) % {n}] + 1; end;
end;
'''
        start = str(rank_of_case[0] + 1)
    else:
        start = str(ids[0])

    return f'''{prelude}local LIMIT = {LIMIT};
local function step(S, a, c)
  {rec(0, n, 0)}
  return nil, a, c;
end;
local a, c = 1, 0;
local t0 = os.clock();
for r = 1, {ROUNDS} do
  local S = {start};
  c = 0;
  while S do S, a, c = step(S, a, c); end;
end;
local dt = os.clock() - t0;
print(string.format("{kind:7s} %.3f ms  %.1f ns/step  checksum %d",
      dt * 1000, dt * 1e9 / ({ROUNDS} * {LIMIT}), a % 1000003));
'''

def main():
    rng = random.Random(42)
    ids = rng.sample(range(1024, 99999), N)
    seed = 20251217
    for kind in ('literal', 'table', 'hidden'):
        src = emit(kind, ids, seed)
        path = f'/tmp/adv_{kind}.lua'
        open(path, 'w').write(src)
        print(f'{path}: {len(src)} bytes')

if __name__ == '__main__':
    main()
