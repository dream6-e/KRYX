import sys

OUT = '/home/user/KRYX/.scratch/dispatch/'

ID = 'local ID = {[0]=0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15}\n'

def helper(name='H'):
    return (f'local function {name}(v) local r, sh = 0, 1 '
            'for i = 1, 8 do local d = v % 16 r = r + ID[d % 16] * sh '
            'v = (v - d) / 16 sh = sh * 16 end return r end')

INLINE = ('s <= (function(v) local r, sh = 0, 1 for i = 1, 8 do local d = v % 16 '
          'r = r + ID[d % 16] * sh v = (v - d) / 16 sh = sh * 16 end return r end)(@)')

def body(i):
    return f'x = x + {i % 7 + 1}; y = (y + x) % 1000; z = (z + y) % 97'

def nxt(i, N):
    return 0 if i == N else i + 1

def tree(lo, hi, N, cond):
    if hi - lo == 1:
        i = lo + 1
        return f'if s == {i} then {body(i)}; s = {nxt(i, N)} end'
    mid = lo + (hi - lo) // 2
    return f'if {cond.replace("@", str(mid))} then {tree(lo, mid, N, cond)} else {tree(mid, hi, N, cond)} end'

def tree_noleaf(lo, hi, N):
    if hi - lo == 1:
        i = lo + 1
        return f'{body(i)}; s = {nxt(i, N)}'
    mid = lo + (hi - lo) // 2
    return (f'if s <= H({mid}) then {tree_noleaf(lo, mid, N)} '
            f'else {tree_noleaf(mid, hi, N)} end')

def tree_flat(lo, hi, N):
    if hi - lo == 1:
        i = lo + 1
        return f'{body(i)}; s = {nxt(i, N)}'
    mid = lo + (hi - lo) // 2
    return (f'if s <= BD[{mid}] then {tree_flat(lo, mid, N)} '
            f'else {tree_flat(mid, hi, N)} end')

def loop_shape(N):
    chain = []
    for i in range(1, N + 1):
        chain.append(('if' if i == 1 else 'elseif') + f' k == {i} then {body(i)}; s = {nxt(i, N)}')
    return ('local lo, hi = 1, ' + str(N) + '\n'
            'while lo < hi do\n'
            '  local t = lo + hi\n'
            '  k = H((t - t % 2) / 2)\n'
            '  if s <= k then hi = k else lo = k + 1 end\n'
            'end\n'
            'k = lo\n' + ' '.join(chain) + ' end')

def build(N):
    pre = 'local s, x, y, z, k = 1, 0, 1, 2, 0\n' + ID
    tail = ('for rep = 1, REPS do s = 1 while s ~= 0 do @D@ end end\n'
            'print("ok", s, x, y, z, k)\n')
    return {
        'A_inline.lua': pre + (tail.replace('@D@', tree(0, N, N, INLINE))),
        'B_hoist.lua':  pre + helper() + '\n' + (tail.replace('@D@', tree(0, N, N, 's <= H(@)'))),
        'C_loop.lua':   pre + helper() + '\n' + (tail.replace('@D@', loop_shape(N))),
        'D_plain.lua':  pre + (tail.replace('@D@', tree(0, N, N, 's <= @'))),
        'E_noleaf.lua': pre + helper() + '\n' + (tail.replace('@D@', tree_noleaf(0, N, N))),
        'F_flat.lua':   pre + 'local BD = {}\nfor i = 1, %d do BD[i] = i end\n' % N
                        + (tail.replace('@D@', tree_flat(0, N, N))),
    }

N = int(sys.argv[1]) if len(sys.argv) > 1 else 64
REPS = int(sys.argv[2]) if len(sys.argv) > 2 else 200
for name, src in build(N).items():
    src = src.replace('REPS', str(REPS))
    open(OUT + name, 'w').write(src)
    print(f'{name:14s} {len(src):7d} B')
