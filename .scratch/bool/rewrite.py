import re, sys, random

SRC, DST = sys.argv[1], sys.argv[2]
src = open(SRC).read()

# if <var> <op> <literal> then   -- the legacy CFF dispatcher tree (also hits loops etc.)
PAT = re.compile(r'if\s+([A-Za-z_]\w*)\s*(<=|>=|<|>)\s*(\d+(?:\.\d+)?)\s+then')

FLIP = {'<=': '>=', '>=': '<=', '<': '>', '>': '<'}

def base(i, x, op, n):
    """x op n, exactly, with the constant arithmetically mangled and the sides
    swapped for half the sites (both are identities over the reals)"""
    lit = int(n) if n == int(n) else n
    m = f'((({lit})*2)/2)' if lit == int(lit) else f'({lit})'
    if i % 2 == 0:
        return f'{x} {op} {m}'
    return f'{m} {FLIP[op]} {x}'

def wrap(i, x, B):
    T = [
        f'({x}~={x} or ({B})) and ({x}=={x} or ({B}))',
        f'not ({x}~={x} or not ({B}))',
        f'(({B}) and {x}=={x}) or ({x}~={x} and ({B}))',
        f'(({B}) or {x}~={x}) == true',
        f'{x}<{x} or ({B}) or {x}~={x}',
        f'({B}) ~= false',
    ]
    return T[i % len(T)]

sites = []
i = 0
def sub(m):
    global i
    x, op, n = m.group(1), m.group(2), float(m.group(3))
    B = base(i, x, op, n)
    W = wrap(i, x, B)
    sites.append((x, op, n, W))
    i += 1
    return f'if {W} then'

out = PAT.sub(sub, src)
open(DST, 'w').write(out)
print(f'sites rewritten: {len(sites)}')
print(f'bytes: {len(src)} -> {len(out)}  (+{len(out)-len(src)}, {(len(out)/len(src)-1)*100:.1f}%)')
left = PAT.findall(out)
print(f'unrewritten if-comparisons left: {len(left)}')
open('sites.txt', 'w').write('\n'.join(f'{x}\t{op}\t{n}\t{W}' for x, op, n, W in sites))
