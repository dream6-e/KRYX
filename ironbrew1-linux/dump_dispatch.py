#!/usr/bin/env python3
"""Pull the dispatch tree out of a built product and print it as an indented tree.

The tree is the nested if/else chain that follows the opcode fetch in the VM's
main loop.  In the minified product it is one very long line, so it is shown two
ways: the literal bytes, and an indentation-reconstructed view.

Usage: python3 dump_dispatch.py <product.lua>
"""
import re
import sys


def find_loop(s):
    """Locate the main dispatch loop: `while true do <pc>=<ip> <enum>=<col>[<pc>]`."""
    for m in re.finditer(r"while true do (?P<body>.{0,60})", s):
        body = m.group("body")
        # fetch-then-branch shape: an indexed read immediately followed by if
        if re.match(r"[\w]+=[\w]+ [\w]+=[\w]+\[[\w]+\]if", body):
            return m.start(), m.end()
    return None, None


def extract_tree(s, start):
    """Walk forward from `if`, tracking nesting, until the chain closes."""
    i = s.index("if", start)
    depth = 0
    j = i
    n = len(s)
    while j < n:
        if s.startswith("if", j) and not s[j - 1].isalnum():
            # `end` may not appear before this `if` closes; count via then/end
            depth += 1
            j += 2
            continue
        if s.startswith("end", j) and not s[j + 3 : j + 4].isalnum():
            depth -= 1
            j += 3
            if depth == 0:
                return s[i:j]
            continue
        j += 1
    return s[i : i + 20000]


def indented(tree):
    """Reinsert line breaks at then/else/end so the nesting is visible."""
    out = []
    depth = 0
    i = 0
    tokens = re.compile(r"\b(then|else|end)\b")
    last = 0
    for m in tokens.finditer(tree):
        out.append(tree[last : m.start()])
        kw = m.group(1)
        if kw == "then":
            out.append(" then\n" + "    " * (depth + 1))
            depth += 1
        elif kw == "else":
            out.append("\n" + "    " * depth + "else ")
        else:  # end
            depth -= 1
            out.append("\n" + "    " * depth + "end")
        last = m.end()
    out.append(tree[last:])
    return "".join(out)


def stats(tree, s):
    leaves = re.findall(r"if\s+\w+\s*==\s*(\d+)", tree)
    pivots = re.findall(r"if\s+\w+\s*<=\s*(\d+)", tree)
    print(f"  size            : {len(tree)} chars")
    print(f"  == comparisons  : {len(leaves)}   (one per opcode)")
    print(f"  <= comparisons  : {len(pivots)}   (binary-search pivots)")
    print(f"  distinct opcodes: {len(set(leaves))}")
    print(f"  opcode range    : {min(int(x) for x in leaves)} .. "
          f"{max(int(x) for x in leaves)}")
    print()


def main():
    path = sys.argv[1] if len(sys.argv) > 1 else "/tmp/fib.obf.lua"
    s = open(path, encoding="utf-8", errors="replace").read()
    start, after = find_loop(s)
    if start is None:
        print("dispatch loop not found")
        return 1

    header = s[start:after]
    print("=" * 72)
    print("MAIN LOOP (verbatim, as it appears in the product)")
    print("=" * 72)
    print(header.strip())
    print()

    tree = extract_tree(s, after)
    print("=" * 72)
    print("STATS")
    print("=" * 72)
    stats(tree, s)

    print("=" * 72)
    print("FIRST 1200 CHARS, VERBATIM")
    print("=" * 72)
    print(tree[:1200])
    print()

    print("=" * 72)
    print("RECONSTRUCTED (indentation only -- same bytes, no rewriting)")
    print("=" * 72)
    print(indented(tree)[:3000])
    return 0


if __name__ == "__main__":
    sys.exit(main())
