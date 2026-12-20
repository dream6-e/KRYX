"""Statically recover the execution order of a flattened Lua state machine.

Input:  the `--pretty` output of the obfuscator (a Lua file).
Output: for every dispatch function it can recognise, the ordered chain of
        states `entry -> s1 -> s2 -> ... -> exit`, i.e. the original statement
        order that the flattening was supposed to hide.

Method (pure static, the artifact is never executed):
  1. parse the Lua subset that `--pretty` prints into a block/if tree;
  2. a *dispatch function* is a `local function f(p, ...)` whose body contains
     a comparison chain `p <= T[k]` / `T[k] >= p` / `p < T[k]` at the top;
  3. the threshold table T lists the machine's states in ascending order, so
     evaluating the chain for every value of T gives the leaf (case body) that
     serves that state;
  4. each leaf ends with `return <literal>` (the next state) or `return nil`
     (exit); chaining the leaves from the state that nothing returns yields the
     order, and the chain is a permutation with one successor per state.

usage: python3 extract.py artifact.pretty.lua
"""
import re, sys

class Node:
    __slots__ = ('kind', 'cond', 'body', 'els', 'text')
    def __init__(self, kind, cond='', text=''):
        self.kind = kind; self.cond = cond; self.text = text
        self.body = []; self.els = []

def parse(lines):
    root = Node('block'); stack = [root]; els = [None]

    def target():
        return els[-1] if els[-1] is not None else stack[-1].body

    def open_(n):
        target().append(n); stack.append(n); els.append(None)

    for raw in lines:
        line = raw.strip()
        if not line:
            continue
        if line.startswith('if ') and line.endswith(' then'):
            open_(Node('if', cond=line[3:-5].strip()))
        elif line == 'else':
            els[-1] = stack[-1].els
        elif line.startswith('elseif ') and line.endswith(' then'):
            n = stack.pop(); els.pop()
            w = Node('if', cond=line[7:-5].strip())
            n.els.append(w); stack.append(w); els.append(None)
        elif line.startswith('local function ') and line.endswith(')'):
            open_(Node('fn', cond=line[15:]))
        elif line.startswith('function ') and line.endswith(')'):
            open_(Node('fn', cond=line[9:]))
        elif line.startswith('while ') and line.endswith(' do'):
            open_(Node('while', cond=line[6:-3].strip()))
        elif line.startswith('for ') and line.endswith(' do'):
            open_(Node('for', cond=line[4:-3].strip()))
        elif line.startswith('repeat'):
            open_(Node('repeat'))
        elif line in ('end', 'end;') or line.startswith('until'):
            if len(stack) > 1:
                stack.pop(); els.pop()
        else:
            target().append(Node('stmt', text=line))
    return root

def body_of(lines, i):
    """text of the function starting at line i (inclusive)"""
    depth, j, body = 0, i, []
    while j < len(lines):
        s = lines[j].strip()
        if re.match(r'^(local )?function\b', s) or re.match(r'^if .* then$', s) \
           or re.match(r'^while .* do$', s) or re.match(r'^for .* do$', s):
            depth += 1
        elif s in ('end', 'end;'):
            depth -= 1
            if depth == 0:
                break
        body.append(lines[j]); j += 1
    return body

def table_defs(lines):
    """every `local NAME = { ... };` with the line it starts on"""
    defs, cur = {}, None
    for ln, raw in enumerate(lines):
        s = raw.strip()
        m = re.match(r'^local (\w+) = \{$', s)
        if m:
            cur = m.group(1); defs.setdefault(cur, []).append((ln, [])); continue
        if cur:
            d = defs[cur][-1][1]
            if s in ('};', '}'):
                cur = None; continue
            m2 = re.match(r'^(0[xX][0-9a-fA-F]+|\d+),$', s)
            if m2:
                v = m2.group(1)
                d.append(int(v, 16) if v[:2].lower() == '0x' else int(v))
    return defs

def resolve(defs, before):
    """lexical approximation: the last definition at or before `before`"""
    out = {}
    for name, ds in defs.items():
        best = None
        for ln, vals in ds:
            if ln <= before:
                best = vals
        if best is not None:
            out[name] = best
    return out

NUM = re.compile(r'^(0[xX][0-9a-fA-F]+|\d+)$')
def num(s, t):
    s = s.strip()
    if NUM.match(s):
        return int(s, 16) if s[:2].lower() == '0x' else int(s)
    m = re.match(r'^(\w+)\[([^\]]+)\]$', s)
    if m and m.group(1) in t:
        k = num(m.group(2), t)
        if k is not None and 1 <= k <= len(t[m.group(1)]):
            return t[m.group(1)][k - 1]
    return None

CMP = re.compile(r'^(\w+) (<=|>=|<|>) (.+)$')
OPS = {'<=': lambda a, b: a <= b, '>=': lambda a, b: a >= b,
       '<': lambda a, b: a < b, '>': lambda a, b: a > b}
FLIP = {'<=': '>=', '>=': '<=', '<': '>', '>': '<'}

def cmp_parts(cond, t, p):
    """-> (value, op) such that the test is `p <op> value`, or None"""
    m = CMP.match(cond)
    if not m:
        return None
    a, op, b = m.group(1), m.group(2), m.group(3)
    if a == p:
        v = num(b, t)
        return None if v is None else (v, op)
    if b == p:
        v = num(a, t)
        return None if v is None else (v, FLIP[op])
    return None

def eval_cond(cond, t, p, state):
    cp = cmp_parts(cond, t, p)
    if cp is None:
        return None
    v, op = cp
    return OPS[op](state, v)

def flat(node, out):
    if node.kind == 'stmt':
        out.append(node.text)
    for c in node.body:
        flat(c, out)
    for c in node.els:
        flat(c, out)
    return out

def descend_block(block, t, p, state):
    for n in block:
        if n.kind == 'if' and eval_cond(n.cond, t, p, state) is not None:
            return descend(n, t, p, state)
    out = []
    for n in block:
        flat(n, out)
    return out

def descend(node, t, p, state):
    r = eval_cond(node.cond, t, p, state)
    return descend_block(node.body if r else node.els, t, p, state)

def find_root(nodes, t, p):
    for n in nodes:
        if n.kind == 'if' and cmp_parts(n.cond, t, p):
            return n
        r = find_root(n.body, t, p) or find_root(n.els, t, p)
        if r:
            return r
    return None

def bound_table(nodes, p):
    """name of the table the dispatch chain splits on"""
    for n in nodes:
        if n.kind == 'if':
            m = re.match(r'^(\w+) (?:<=|>=|<|>) (\w+)\[', n.cond)
            if m and (m.group(1) == p or m.group(2) == p):
                return m.group(2) if m.group(1) == p else m.group(1)
            r = bound_table(n.body, p) or bound_table(n.els, p)
            if r:
                return r
    return None

def successor(stmts):
    """the leaf's own tail return (`return <next>` / `return nil`), not a nested guard"""
    stmts = [x for x in stmts if x.startswith('return')]
    if stmts:
        stmts = [stmts[-1]]
    for s in stmts:
        m = re.match(r'^return (0[xX][0-9a-fA-F]+|\d+)', s)
        if m:
            return int(m.group(1), 16) if m.group(1)[:2].lower() == '0x' else int(m.group(1))
        if s.startswith('return nil'):
            return 'exit'
        if s.startswith('return'):
            return 'other'
    return None


def recover(root, lt, p, values):
    """map state -> leaf -> successor, closing over successors the table misses"""
    served, leaf_of, todo = {}, {}, list(values)
    while todo:
        v = todo.pop()
        if v in served:
            continue
        stmts = descend(root, lt, p, v)
        key = tuple(stmts)
        if key in leaf_of:
            continue
        leaf_of[key] = v
        served[v] = stmts
        s = successor(stmts)
        if isinstance(s, int) and s not in served:
            todo.append(s)
    if len(served) < 2:
        return None
    nxt = {v: successor(st) for v, st in served.items()}
    produced = {x for x in nxt.values() if isinstance(x, int)}
    heads = [v for v in served if v not in produced]
    return served, nxt, heads

def main(path, verbose=True):
    lines = open(path).read().split('\n')
    defs = table_defs(lines)
    print(f'lines: {len(lines)}, table definitions: '
          f'{sum(len(v) for v in defs.values())} over {len(defs)} names')

    machines, full, cases = [], 0, 0
    for i, line in enumerate(lines):
        m = re.match(r'^\s*local function (\w+)\(([^)]*)\)', line)
        if not m:
            continue
        params = [x.strip() for x in m.group(2).split(',') if x.strip()]
        if not params:
            continue
        p = params[0]
        body = body_of(lines, i)
        root = find_root(parse(body[1:]).body, resolve(defs, i + len(body)), p)
        if root is None:
            continue
        tb = bound_table([root], p)
        if tb not in defs:
            continue
        best = None
        for cand in defs[tb]:
            lt = resolve(defs, i - 1)
            lt[tb] = cand[1]
            got = recover(root, lt, p, cand[1])
            if got is None:
                continue
            served, nxt, heads = got
            order, cur, seen = [], (heads[0] if len(heads) == 1 else None), set()
            while isinstance(cur, int) and cur in served and cur not in seen:
                seen.add(cur)
                order.append((cur, nxt[cur],
                              [x for x in served[cur] if not x.startswith('return')]))
                cur = nxt[cur]
            ok = len(order) == len(served) and len(heads) == 1
            score = (ok, len(order))
            if best is None or score > best[0]:
                best = (score, len(served), heads, order, len(cand[1]))
        if best is None:
            continue
        (ok, _), nstates, heads, order, tlen = best
        full += bool(ok)
        cases += len(order)
        machines.append((i + 1, m.group(1), p, tb, tlen, nstates, heads, order, ok))

    for ln, name, p, tb, tlen, nstates, heads, order, ok in machines:
        print(f'  line {ln:5d} {name}({p}) threshold {tb}[{tlen}]: {nstates} states, '
              f'entry {heads[0] if len(heads) == 1 else "?"}, '
              f'chain {len(order)}/{nstates}{"" if ok else "  <-- incomplete"}')
        if verbose:
            for k, (st, nx, b) in enumerate(order[:3]):
                print(f'      [{k}] {st} -> {nx}   {(b[0] if b else "")[:56]}')
            if order:
                print(f'      [{len(order)-1}] {order[-1][0]} -> {order[-1][1]}')
    print(f'dispatch machines: {len(machines)}, fully linear: {full}, '
          f'cases recovered: {cases}')

if __name__ == '__main__':
    main(sys.argv[1])
