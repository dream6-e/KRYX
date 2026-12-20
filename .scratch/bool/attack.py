import re, sys, subprocess

ART = sys.argv[1]
src = open(ART).read()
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

conds = conditions(src)

# ---- naive text attack ------------------------------------------------------
P1 = re.compile(r'^([A-Za-z_]\w*)(<=|>=|<|>)(\d+(?:\.\d+)?)$')
P2 = re.compile(r'^(\d+(?:\.\d+)?)(<=|>=|<|>)([A-Za-z_]\w*)$')
naive = sum(1 for c in conds if P1.match(c.replace(' ', '')) or P2.match(c.replace(' ', '')))

# ---- static attack: constant folding + boolean identities --------------------
TOK = re.compile(r'\s*(\d+(?:\.\d+)?|==|~=|<=|>=|[A-Za-z_]\w*|[()<>,])')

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
        if t in ('and', 'or', ')'): raise ValueError(t)
        return ('var', t)
    def cmp():
        a = atom()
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
        a = simp(e[1]); return ('bool', not a[1]) if a[0] == 'bool' else ('not', a)
    if k == 'cmp':
        op, a, b = e[1], simp(e[2]), simp(e[3])
        if a == b: return ('bool', op in ('==', '<=', '>='))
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

def static_bound(c):
    try: e = simp(parse(c))
    except Exception: return None
    if e[0] != 'cmp': return None
    op, a, b = e[1], e[2], e[3]
    if a[0] == 'var' and b[0] == 'num': return f'{a[1]} {op} {b[1]:g}'
    if a[0] == 'num' and b[0] == 'var': return f'{b[1]} {FLIP[op]} {a[1]:g}'
    return None

bounds = [static_bound(c) for c in conds]
n_static = sum(1 for b in bounds if b)

# ---- black-box attack -------------------------------------------------------
names = [{t for t in re.findall(r'[A-Za-z_]\w*', c) if t not in KW} for c in conds]
lua = ['local fs = {}']
for i, c in enumerate(conds):
    ns = names[i]
    if len(ns) != 1: lua.append(f'fs[{i+1}] = nil'); continue
    v = list(ns)[0]
    lua.append('fs[%d] = function(v) return (%s) end' % (i+1, re.sub(r'\b%s\b' % re.escape(v), 'v', c)))
lua += [
 'local out = {}',
 'for i, f in ipairs(fs) do',
 '  if not f then out[#out+1] = "?" ',
 '  else',
 '    local t, n, x = -1, 0, -1',
 '    for v = -5, 3000 do',
 '      local ok, r = pcall(f, v)',
 '      if not ok then break end',
 '      local b = r and 1 or 0',
 '      if t == -1 then t = b elseif b ~= t then n = n + 1; x = v; t = b end',
 '    end',
 '    out[#out+1] = (n == 1) and tostring(x) or ((n == 0) and "const" or "-")',
 '  end',
 'end',
 'print(table.concat(out, ","))']
open('/tmp/probe.lua', 'w').write('\n'.join(lua))
res = subprocess.run(['lua5.1', '/tmp/probe.lua'], capture_output=True, text=True)
rec = res.stdout.strip().split(',') if res.stdout.strip() else []
probed = sum(1 for r in rec if r not in ('?', '-'))

print(f'if-conditions in artifact:  {len(conds)}')
print(f'naive regex reads bound:    {naive}')
print(f'plain constant folding:     {n_static}')
print(f'black-box probing:          {probed}')
if bounds and bounds[0]: print('  e.g.', ' | '.join(b for b in bounds[:3] if b))
