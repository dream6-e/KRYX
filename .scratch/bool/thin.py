import re, sys
src, dst = sys.argv[1], sys.argv[2]
PAT = re.compile(r'if\s+([A-Za-z_]\w*)\s*(<=|>=|<|>)\s*(\d+(?:\.\d+)?)\s+then')
def sub(m):
    x, op, n = m.group(1), m.group(2), m.group(3)
    lit = int(float(n)) if float(n) == int(float(n)) else n
    return f'if ({x} {op} (({lit})*2/2)) ~= false then'
s = PAT.sub(sub, open(src).read())
open(dst, 'w').write(s)
print(f'thin: {len(src)} -> {len(s)} bytes')
