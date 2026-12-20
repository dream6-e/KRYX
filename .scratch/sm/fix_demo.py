"""Prototype of the fix for the sequential `if state == 1 / 2 / 3 ...` dispatcher.

Builds two artifacts of the same shape as the generated ones:

  before : state ids 1..n, dispatch laid out by ascending id   (current output)
  after  : state ids 1..n mapped through a random permutation and dispatched
           as a bisect over the *permuted* ids, i.e. the chain is laid out in
           permuted order and reads as noise               (the proposed fix)

Both are then run over every state and must agree, which is the point: the fix
is a compile time renumbering, zero runtime cost, no semantic change.
"""
import random, subprocess, sys, os

N = 42
BODIES = [f'i = i + {k}' for k in range(1, N + 1)]   # 42 distinct cases
FIXED = 'i = i * 2'                                  # join body

def leaf(k):
    return f'    {BODIES[k - 1]};\n    S = 0;'

def chain(ids):
    """flat `if S == id then` chain, one branch per id, in the given order"""
    out = []
    for j, k in enumerate(ids):
        head = 'if' if j == 0 else 'elseif'
        out.append(f'  {head} S == {k} then\n{leaf(k)}')
    out.append('  else error("bad state") end;')
    return '\n'.join(out)

def bisect(ids, lo, hi):
    """balanced tree over a *sorted* id list (what a threshold dispatcher does)"""
    if hi - lo == 1:
        k = ids[lo]
        return f'    {BODIES[k - 1]};\n    S = 0;'
    mid = (lo + hi) // 2
    l = bisect(ids, lo, mid)
    r = bisect(ids, mid, hi)
    return (f'    if S <= {ids[mid - 1]} then\n{l}\n    else\n{r}\n    end;')

def program(disp, order):
    return f'''local function step(S, i)
{disp}
  return S, i;
end;
local function run(state)
  local S, i = state, 0;
  while S ~= 0 do S, i = step(S, i); end;
  return i;
end;
local t = {{}};
for k = 1, {N} do t[k] = run(k); end;
print(table.concat(t, ","));
'''

def main():
    rng = random.Random(42)
    before = program(chain(list(range(1, N + 1))), None)

    # the fix: keep the flat `if S == id` chain, but lay the ids out in a
    # random order (each branch still guards its own id, so this is free)
    perm = list(range(1, N + 1))
    rng.shuffle(perm)
    after = program(chain(perm), None)

    open('/tmp/fix_before.lua', 'w').write(before)
    open('/tmp/fix_after.lua', 'w').write(after)
    for name in ('before', 'after'):
        r = subprocess.run(['lua5.1', f'/tmp/fix_{name}.lua'], capture_output=True, text=True)
        print(f'{name}: exit={r.returncode} {r.stdout.strip()[:70]}{"..." if len(r.stdout) > 70 else ""}')
        if r.returncode:
            print(r.stderr[:400])
    a = subprocess.run(['lua5.1', '/tmp/fix_before.lua'], capture_output=True, text=True).stdout
    b = subprocess.run(['lua5.1', '/tmp/fix_after.lua'], capture_output=True, text=True).stdout
    print('same result:', a == b)

if __name__ == '__main__':
    main()
