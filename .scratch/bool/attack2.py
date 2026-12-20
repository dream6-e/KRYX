import re, sys, subprocess
BASE, JUNK = sys.argv[1], sys.argv[2]
KW = {'and', 'or', 'not', 'true', 'false', 'nil', 'then', 'end'}

def conditions(s):
    out, i = [], 0
    while True:
        i = s.find('if ', i)
        if i < 0: return out
        j, depth = i + 3, 0
        while j < len(s):
            c = s[j]
            if c == '(': depth += 1
            elif c == ')': depth -= 1
            elif depth == 0 and s.startswith('then', j) \
                 and not (s[j-1].isalnum() or s[j-1] == '_') \
                 and not (s[j+4].isalnum() or s[j+4] == '_'):
                out.append(s[i+3:j].strip()); i = j; break
            j += 1
        else:
            return out

base, junk = conditions(open(BASE).read()), conditions(open(JUNK).read())
assert len(base) == len(junk), (len(base), len(junk))
sites = [i for i in range(len(base)) if base[i] != junk[i]]

P1 = re.compile(r'^([A-Za-z_]\w*)(<=|>=|<|>)(\d+(?:\.\d+)?)$')
P2 = re.compile(r'^(\d+(?:\.\d+)?)(<=|>=|<|>)([A-Za-z_]\w*)$')
def naive(c):
    t = c.replace(' ', '')
    m = P1.match(t)
    if m: return f'{m.group(1)} {m.group(2)} {float(m.group(3)):g}'
    m = P2.match(t)
    if m: return f'{m.group(3)} {m.group(2)} {float(m.group(1)):g}'
    return None

TOK = re.compile(r'\s*(\d+(?:\.\d+)?|==|~=|<=|>=|[A-Za-z_]\w*|[()<>,*/%+\-^])')
def parse(s):
    toks, i = [], 0
    while i < len(s):
        m = TOK.match(s, i)
        if not m: raise ValueError(s[max(0, i-15):i+15])
        toks.append(m.group(1)); i = m.end()
    pos = [0]
    def peek(): return toks[pos[0]] if pos[0] < len(toks) else None
    def eat(t=None):
        v = peek()
        if t and v != t: raise ValueError(f'want {t} got {v}')
        pos[0] += 1; return v
    def atom():
        t = eat()
        if t == '(':
            e = expr(); eat(')'); return e
        if t == 'not': return ('not', atom())
        if re.match(r'^\d', t): return ('num', float(t))
        if t in ('true', 'false'): return ('bool', t == 'true')
        if t in ('and', 'or', ')', 'then'): raise ValueError(t)
        return ('var', t)
    def unary():
        if peek() == '-': eat(); return ('neg', atom())
        return atom()
    def mul():
        a = unary()
        while peek() in ('*', '/', '%'):
            op = eat(); a = ('bin', op, a, unary())
        return a
    def add():
        a = mul()
        while peek() in ('+', '-'):
            op = eat(); a = ('bin', op, a, mul())
        return a
    def cmp():
        a = add()
        while peek() in ('==', '~=', '<', '>', '<=', '>='):
            op = eat(); a = ('cmp', op, a, atom())
        return a
    def expr():
        a = cmp()
        while peek() == 'and': eat(); a = ('and', a, cmp())
        while peek() == 'or':  eat(); a = ('or',  a, cmp())
        return a
    return expr()

def simp(e):
    k = e[0]
    if k in ('num', 'bool', 'var'): return e
    if k == 'not':
        a = simp(e[1])
        if a[0] == 'bool': return ('bool', not a[1])
        if a[0] == 'not': return a[1]                      # not not P
        return ('not', a)
    if k == 'neg':
        a = simp(e[1]); return ('num', -a[1]) if a[0] == 'num' else ('neg', a)
    if k == 'bin':
        op, a, b = e[1], simp(e[2]), simp(e[3])
        if a[0] == 'num' and b[0] == 'num':
            x, y = a[1], b[1]
            v = {'*': x*y, '/': (x/y) if y else None, '%': (x % y) if y else None, '+': x+y, '-': x-y, '^': x**y}[op]
            if v is None: return ('bin', op, a, b)
            return ('num', float(v))
        return ('bin', op, a, b)
    if k == 'cmp':
        op, a, b = e[1], simp(e[2]), simp(e[3])
        if a == b: return ('bool', op in ('==', '<=', '>='))
        if a[0] == 'bool' and b[0] != 'num' and op in ('==', '~='):
            want = (op == '==') == a[1]
            return b if want else simp(('not', b))
        if b[0] == 'bool' and a[0] != 'num' and op in ('==', '~='):
            want = (op == '==') == b[1]
            return a if want else simp(('not', a))
        if a[0] == 'num' and b[0] == 'num':
            x, y = a[1], b[1]
            return ('bool', {'<': x < y, '>': x > y, '<=': x <= y, '>=': x >= y, '==': x == y, '~=': x != y}[op])
        return ('cmp', op, a, b)
    a, b = simp(e[1]), simp(e[2])
    if k == 'and':
        if a[0] == 'bool': return b if a[1] else ('bool', False)
        if b[0] == 'bool': return a if b[1] else ('bool', False)
    else:
        if a[0] == 'bool': return ('bool', True) if a[1] else b
        if b[0] == 'bool': return ('bool', True) if b[1] else a
    return (k, a, b)

FLIP = {'<': '>', '>': '<', '<=': '>=', '>=': '<=', '==': '==', '~=': '~='}
def fold(c):
    try: e = simp(parse(c))
    except Exception: return None
    if e[0] != 'cmp': return None
    op, a, b = e[1], e[2], e[3]
    if a[0] == 'var' and b[0] == 'num': return f'{a[1]} {op} {b[1]:g}'
    if a[0] == 'num' and b[0] == 'var': return f'{b[1]} {FLIP[op]} {a[1]:g}'
    return None

# black-box probe of every kept condition
names = [{t for t in re.findall(r'[A-Za-z_]\w*', c) if t not in KW} for c in junk]
siteset = set(sites)
lua = ['local fs, n = {}, 0']
for i in sites:
    ns = names[i]
    if len(ns) != 1:
        continue
    v = list(ns)[0]
    lua.append('n = n + 1; fs[n] = function(v) return (%s) end' % re.sub(r'\b%s\b' % re.escape(v), 'v', junk[i]))
lua += ['local out = {}',
        'local LO, HI, GRID = -5, 300000, 512',
        'local step = (HI - LO) / GRID',
        'for k = 1, n do',
        '  local f = fs[k]',
        '  local ok, r = pcall(f, LO)',
        '  if not ok then out[k] = "?" else',
        '    local prev, at, changes = (r and 1 or 0), nil, 0',
        '    for g = 1, GRID do',
        '      local ok2, r2 = pcall(f, LO + g * step)',
        '      if not ok2 then changes = 99; break end',
        '      local b = r2 and 1 or 0',
        '      if b ~= prev then changes = changes + 1; at = g; prev = b end',
        '    end',
        '    if changes == 1 then',
        '      local a, c = LO + (at - 1) * step, LO + at * step',
        '      while c - a > 1 do',
        '        local m = math.floor((a + c) / 2)',
        '        local okm, rm = pcall(f, m)',
        '        if not okm then break end',
        '        if (rm and 1 or 0) == prev then c = m else a = m end',
        '      end',
        '      out[k] = string.format("%d", c)',
        '    else out[k] = "-" end',
        '  end',
        'end',
        'print(table.concat(out, ","))']
open('/tmp/probe.lua', 'w').write('\n'.join(lua))
res = subprocess.run(['lua5.1', '/tmp/probe.lua'], capture_output=True, text=True)
rec = res.stdout.strip().split(',') if res.stdout.strip() else []

probe_map = {}
k = 0
for i in sites:
    if len(names[i]) == 1:
        k += 1
        probe_map[i] = k

def probe_normal(i):
    if i not in probe_map: return None
    r = rec[probe_map[i] - 1]
    if r in ('?', '-'): return None
    x = int(r)
    # transition at x: true below, false from x on (or reversed)
    return x  # raw flip point, compared below

nv = nf = np_ = 0
miss = []
for i in sites:
    b = fold(base[i]) or naive(base[i])
    if naive(junk[i]): nv += 1
    f = fold(junk[i])
    if f and b and f == b: nf += 1
    r = probe_normal(i)
    if r is not None and b:
        x = r
        # normalize: junk predicate true for v<x, false for v>=x  ->  v <= x-1
        m = re.match(r'^(\S+) (<=|>=|<|>|==|~=) (\S+)$', b)
        if m and m.group(1) != m.group(3):
            var, op, lit = m.group(1), m.group(2), float(m.group(3))
            prov = {  '<=': var + ' <= ' + ('%g' % (x - 1)), '>=': var + ' >= ' + ('%g' % x),
                      '<':  var + ' < '  + ('%g' % x),     '>':  var + ' > '  + ('%g' % (x - 1)) }[op]
            if prov == b: np_ += 1
            elif len(miss) < 5: miss.append((b, prov))
print(f'conditions in artifact:        {len(base)}')
print(f'rewritten by junk wrapper:     {len(sites)}')
print(f'  naive regex still reads it:  {nv}')
print(f'  constant folding recovers:   {nf}')
print(f'  black-box probing recovers:  {np_}')
print('  probe mismatches:', miss)
