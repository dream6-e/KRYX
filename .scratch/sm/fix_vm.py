"""Prototype of the fix for `vm/runtime_dispatch.rs::emit_tree`.

The VM dispatcher is a bisect whose leaves read `if opcode == 1 / 2 / 3 ...`
with the opcode numbers in ascending order, so reading the dispatch top-down
enumerates the opcode table in its natural order.

Fix: dispatch on a permuted coordinate `K = P[opcode]`, build the tree over the
sorted images `P[1..n]`, and test the leaves with `K == P[id]`.  One extra table
lookup per instruction, no change to the bytecode encoding, identical results.

This file generates both dispatchers with the same algorithm emit_tree uses,
runs them over every opcode and compares, then leak_check.py measures the leak.
"""
import random, subprocess

N = 64
P = list(range(1, N + 1))

def body(k):
    return f'    acc = acc * 3 + {k};'

def tree(entries, lo, hi):
    """emit_tree: bisect over entries (id, body), leaves carry `== id`"""
    if hi - lo == 1:
        i, b = entries[lo]
        return f'  if opcode == {i} then\n{b}\n  else\n    error("badop")\n  end'
    mid = (lo + hi) // 2
    split = entries[mid - 1][0]
    return (f'  if opcode <= {split} then\n{tree(entries, lo, mid)}\n'
            f'  else\n{tree(entries, mid, hi)}\n  end')

def tree_p(entries, lo, hi):
    """fixed: bisect over the permuted coordinate K"""
    if hi - lo == 1:
        i, b = entries[lo]
        return f'  if K == P[{i}] then\n{b}\n  else\n    error("badop")\n  end'
    mid = (lo + hi) // 2
    split = P[entries[mid - 1][0] - 1]
    return (f'  if K <= {split} then\n{tree_p(entries, lo, mid)}\n'
            f'  else\n{tree_p(entries, mid, hi)}\n  end')

def program(dispatch, permute):
    pre = ''
    if permute:
        pre = ('local P = {' + ','.join(str(P[i - 1]) for i in range(1, N + 1)) + '}; '
               'local K = P[opcode];\n')
    return f'''local function step(opcode, acc)
{pre}{dispatch}
  return acc;
end;
local out = {{}};
for op = 1, {N} do out[op] = step(op, 1); end;
print(table.concat(out, ","));
'''

def main():
    rng = random.Random(7)
    order = list(range(1, N + 1))
    rng.shuffle(order)
    for k in range(N):
        P[k] = order[k]

    entries = [(k, body(k)) for k in range(1, N + 1)]        # sorted by id
    before = program(tree(entries, 0, len(entries)), False)

    fixed_entries = sorted(entries, key=lambda e: P[e[0] - 1])  # sort by image
    after = program(tree_p(fixed_entries, 0, len(fixed_entries)), True)

    open('/tmp/vm_before.lua', 'w').write(before)
    open('/tmp/vm_after.lua', 'w').write(after)
    a = subprocess.run(['lua5.1', '/tmp/vm_before.lua'], capture_output=True, text=True)
    b = subprocess.run(['lua5.1', '/tmp/vm_after.lua'], capture_output=True, text=True)
    print('before:', a.returncode, a.stdout.strip()[:48])
    print('after :', b.returncode, b.stdout.strip()[:48])
    print('identical results:', a.stdout == b.stdout)
    print('permutation:', P[:12], '...')

if __name__ == '__main__':
    main()
