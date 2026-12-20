"""Direct-simplification attack: try to recover the case order without running code.

For each artifact it reports
  leaves        : case bodies found in the dispatch tree
  resolved      : leaves whose successor is a number that can be read off the
                  source (a literal, or an index into a table written literally)
  chain         : length of the longest successor chain that can be followed
                  without evaluating anything

usage: python3 attack.py /tmp/adv_literal.lua /tmp/adv_table.lua /tmp/adv_hidden.lua
"""
import re, sys
sys.path.insert(0, '.scratch/sm')
import extract as E

RET = re.compile(r'^return\s+(\w+\[[^\]]+\]|0[xX][0-9a-fA-F]+|\d+)')
TBL = re.compile(r'^local (\w+) = \{(.*)\};?$')


def literal_tables(lines):
    out = {}
    for raw in lines:
        s = raw.strip()
        m = TBL.match(s)
        if m and m.group(2).strip():
            vals = [int(v.strip(), 0) for v in m.group(2).split(',') if v.strip()]
            out[m.group(1)] = vals
    return out


def resolve(tok, tabs):
    tok = tok.strip()
    if re.match(r'^(0[xX][0-9a-fA-F]+|\d+)$', tok):
        return int(tok, 0)
    m = re.match(r'^(\w+)\[(.+)\]$', tok)
    if m and m.group(1) in tabs:
        idx = resolve(m.group(2), tabs)
        if idx is not None and 1 <= idx <= len(tabs[m.group(1)]):
            return tabs[m.group(1)][idx - 1]
    return None


def is_split(n):
    return n.kind == 'if' and re.match(r'^\w+ <= ', n.cond)


def walk_block(block, out):
    for n in block:
        if is_split(n):
            walk_if(n, out)
            return
    out.append(block)


def walk_if(node, out):
    walk_block(node.body, out)
    if node.els:
        walk_block(node.els, out)


def main():
    for path in sys.argv[1:]:
        lines = open(path).read().split('\n')
        tabs = literal_tables(lines)
        root = None
        for i, raw in enumerate(lines):
            if re.match(r'^\s*local function step\(', raw):
                body = E.parse(E.body_of(lines, i)[1:])
                for n in body.body:
                    if n.kind == 'if' and re.match(r'^\w+ <= ', n.cond):
                        root = n; break
                break
        if root is None:
            print(f'{path}: no dispatch tree found')
            continue
        out = []
        walk_if(root, out)
        res = 0
        succ = []
        for block in out:
            stmts = []
            for n in block:
                E.flat(n, stmts)
            s = None
            for t in stmts:
                m = RET.match(t)
                if m:
                    s = resolve(m.group(1), tabs)
            succ.append(s)
            if s is not None:
                res += 1
        # how far can a chain be followed with only the numbers found above
        known = {i: succ[i] for i in range(len(succ)) if succ[i] is not None}
        best = 0
        for start in known:
            seen, cur, n = set(), start, 0
            while cur in known and cur not in seen:
                seen.add(cur); n += 1
                cur = known[cur]
            best = max(best, n)
        print(f'{path}: leaves={len(out)} successors_readable={res} '
              f'({100 * res // max(1, len(out))}%) chain_without_execution={best}')


if __name__ == '__main__':
    main()
