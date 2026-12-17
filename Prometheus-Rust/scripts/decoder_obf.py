#!/usr/bin/env python3
"""Rewrite the bytecode decoder of a Prometheus0x5b artifact into dirty code.

The obfuscator itself is not touched: this script runs leakD-rs, keeps the
whole artifact (runtime, encrypted blobs, call site) and replaces only the
decoder segment (alphabet string .. before ``return((function(``) with a
hand-mangled but semantically identical decoder.

Only presets whose decoder still contains the raw alphabet literal are
supported (Vmify / Cff-only pipelines).  With --verify the plain and the
rewritten artifact are executed with lua5.1 and luau and their stdout and
decoded instruction streams are compared.

Usage:
  python3 decoder_obf.py input.lua --out /tmp/ob.lua --verify
"""

from __future__ import annotations

import argparse
import os
import re
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
BIN = os.path.join(REPO, "Prometheus-Rust", "src", "target", "release", "leakD-rs")
TOOLCHAIN = os.path.join(REPO, "环境", "toolchains", "bin")


def one(pattern: str, text: str, what: str) -> str:
    m = re.search(pattern, text)
    if not m:
        raise SystemExit("cannot locate %s (unsupported artifact shape)" % what)
    return m.group(1)


def decimal_escapes(literal: str) -> str:
    """Encode every alphabet byte as a \\ddd escape."""
    raw = literal.encode("latin-1").decode("unicode_escape").encode("latin-1")
    return "".join("\\%d" % b for b in raw)


def decoder_block(alpha: str, meta: str, code: str, child: str,
                  iline: str, slots: list[str], rebuild: str) -> str:
    """The mangled decoder.

    Same semantics as the stock one: fixed width lanes of 6-bit digits,
    two level loops per prototype / per group, chained state, mixed radix
    field unpacking.  Only the surface was destroyed: everything is on one
    line, names are reused junk, the alphabet is decimal escapes, the
    instruction walk became a while/elseif state machine, every traversal is
    a hand counted while loop (no numeric for anywhere) and several dead
    branches were left in.
    """
    return (
        'local A="' + alpha + '";'
        'local b,c,d={},0,1;'
        'while d<0X41 do local e=A:byte(d);if e and e>-1 then (function()b[e]=d-1 end)();'
        'c=(c+e)%0X100000000;d=d+1 end end;'
        'local k={' + ";".join(slots) + '};'
        'local h=0;'
        'local function g(x)if x==x then h=(h+1)%7 end;'
        'return((x*0X19660D+0X3C6EF35F))%0X100000000 end;'
        'local function y(t,n,z)local r,s={},(((c*0X9E3779B1)%0X100000000+t*0X9E37+n*0X61+z))%0X100000000;'
        'do local i=1;while i<=7 do if (i*i-i)%2==0 then s=g(s);r[i]=s else s=g(s);r[i]=s end;i=i+1 end end;'
        'return{((r[1]%0X40000))*2+1,r[2]%0X40000,r[3]%0X10000,((r[4]%0X40000))*2+1,r[5]%0X400;r[6];r[7]}end;'
        'local function m(P,v)local s,i={P},1;'
        'while i<=#s do local e=s[i];i=i+1;local t=e[' + meta + '];'
        'if t then v[1]=v[1]+#e[' + code + '];v[2]=v[2]+t[1];'
        'local r=e[' + child + '];if r then do local n=1;while n<=#r do s[#s+1]=r[n];n=n+1 end end end end end;'
        'if #s<0 then v[1]=-1 end end;'
        'local function L(P,t,w)local s=P[' + meta + '];if not s then return t end;'
        'local x=P[' + code + '];'
        'local F,D,l,n,U,q,I=s[1],s[3],s[4],s[5],s[6],s[7],s[8];'
        'local Y,J,mo,E,o=w[1],w[2],w[3],w[4],w[5];'
        'local N=((w[6]+t*0X1EEF))%0X100000000;local H=((w[7]+t*0X19919))%0X100000000;'
        'local p,S={},1;local B,z=0,0;'
        'local function Q(u)local t,v,q0={},0,u;'
        'do local R=1;while R<=#I do local s=I[R];local L,F=0,1;'
        'do local u=1;while u<=s[3] do v=v+1;local a,bb=24,4;if u==s[3]then a,bb=s[4],s[5]end;'
        'local cc=2^a;local n=0;do local P=1;while P<=bb do n=n*64+b[x:byte(S)];S=S+1;P=P+1 end end;'
        'local U=((((N*Y+H*J)+q0*mo)+v*o))%0X100000000;'
        'local qq=U%0X4000000;local I=((qq*qq))%0X100000000;'
        'N=(((I+H)+q0))%0X100000000;H=(((U+N)+v))%0X100000000;'
        'L=L+((((n-((N*E+H))%cc))%cc))*F;F=F*0X1000000;u=u+1 end end;'
        'do local P=s[1];while P<=s[2] do local vv=D[P];local R=L%vv;L=((L-R))/vv;t[P]=R;P=P+1 end end;'
        'R=R+1 end end;'
        'local s={};s[1]=t[1]+1;local L,F=t[2],t[3];'
        'do local P=1;while P<=L do local v=t[3+P];local w=k[P];'
        'if F%2==1 then s[w]=U[(v-n[P])+1]else s[w]=v+l[P]end;F=((F-F%2))/2;P=P+1 end end;'
        'local bb=q[u];if bb then s[' + iline + ']=bb end;'
        'return s end;'
        'local st=1;'
        'while true do '
        'if st==1 then B=B+1;if B>F then st=3 else st=2 end;'
        'elseif st==2 then p[B]=Q(B);z=(z+B*0)%7;st=1;'
        'elseif st==3 then P[' + code + ']=p;P[' + meta + ']=nil;st=4;'
        'elseif st==4 then local r=P[' + child + '];'
        'if r and #r>0 then do local n=1;while n<=#r do t=L(r[n],t+1,w);n=n+1 end end end;st=0;'
        'else break end end;'
        'return t end;'
        'local function ' + rebuild + '(P,v,t)local R={};'
        'do local i=1;while i<=v do if (i*i)%2==0 or true then R[i]={}end;i=i+1 end end;'
        'do local i,n=1,#P;while i<=n do local s=P[i];do local j=1;while j<=#s do local e=s[j];local w=e[3];'
        'if e[4]then w=R[w]end;R[e[1]][e[2]]=w;j=j+1 end end;P[i]=nil;i=i+1 end end;'
        'local w=R[t];local F={0,0};m(w[1],F);L(w[1],1,y(F[1],F[2],w[2]));return w end;\n'

    )


def build(src: str, preset: str, seed: int, out: str, verify: bool) -> None:
    plain = tempfile.NamedTemporaryFile("r", suffix=".lua", delete=False)
    plain.close()
    subprocess.run([BIN, "--preset", preset, "--seed", str(seed), "--nocolors",
                    "--Lua51", "--out", plain.name, src],
                   check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    text = open(plain.name, encoding="latin-1").read()

    m = re.search(r'local \w+="', text)
    if not m or text.find("return((function(") < 0:
        raise SystemExit("decoder layout not recognised; use a Vmify style preset")
    pos = m.end()
    while pos < len(text):
        if text[pos] == "\\":
            pos += 2
            continue
        if text[pos] == '"':
            break
        pos += 1
    alpha_lit = text[m.end():pos]
    if not re.match(r';local \w+=\{\};', text[pos + 1:]):
        raise SystemExit("alphabet is not a literal here (EncryptStrings/Cff?) - "
                         "only Vmify style artifacts are supported")

    tail = text[text.index('return((function('):]
    meta = one(r'\[(\d{6,9})\];if not \w+ then return end;', text, "meta key")
    code = one(r'local \w+=\w+\[(\d{6,9})\];local \w+=\w+\[1\]', text, "code key")
    child = one(r'local \w+=\w+\[(\d{6,9})\];if \w+ then for \w+=1,#\w+,1 do', text, "children key")
    iline = one(r'\[(\d{6,9})\]=(\w+) end', text, "line key")
    slots = list(re.search(r'local \w+=\{(\d+);(\d+);(\d+);(\d+)\};', text).groups())
    rebuild = one(r'\)\)\((\w+)\(\{\{\{', tail, "rebuild entry point")

    block = decoder_block(decimal_escapes(alpha_lit), meta, code, child,
                          iline, slots, rebuild)
    result = text[:m.start()] + block + tail
    open(out, "w", encoding="latin-1").write(result)
    print("decoder %d -> %d bytes, artifact %d -> %d bytes (preset %s)"
          % (len(text) - len(tail) - m.start(), len(block),
             len(text), len(result), preset))

    if verify:
        run_verify(plain.name, out, meta, code, child)


DUMPER = """
local function __d(P,f)local c=P[%(code)s]local i=1
while c[i] do local e,k=c[i],{} for q,v in pairs(e) do k[#k+1]=q.."="..tostring(v) end
table.sort(k)f:write(table.concat(k," "),"\\n")i=i+1 end
f:write("--\\n")local ch=P[%(child)s]
if ch then for j=1,#ch do __d(ch[j],f)end end end
local __h=assert(io.open("%(out)s","w"))
local __w=function(...)local r=%(rebuild)s(...)__d(r[1],__h)__h:close()return r end
"""


def dump_streams(path: str, meta: str, code: str, child: str) -> str | None:
    """Run the artifact with a hook that prints every decoded instruction."""
    exe = interpreter("lua5.1")
    if not exe:
        return None
    text = open(path, encoding="latin-1").read()
    tail_at = text.index("return((function(")
    rebuild = one(r'\)\)\((\w+)\(\{\{\{', text[tail_at:], "rebuild entry point")
    out = tempfile.NamedTemporaryFile("r", suffix=".txt", delete=False)
    out.close()
    hook = DUMPER % {"code": code, "child": child, "out": out.name,
                     "rebuild": rebuild}
    patched = text[:tail_at] + hook + text[tail_at:]
    patched = patched.replace("))(%s({{{" % rebuild, "))(__w({{{", 1)
    run = tempfile.NamedTemporaryFile("w", suffix=".lua", delete=False,
                                      encoding="latin-1")
    run.write(patched)
    run.close()
    subprocess.run([exe, run.name], stdout=subprocess.DEVNULL,
                   stderr=subprocess.DEVNULL, timeout=900)
    data = open(out.name, encoding="latin-1").read()
    return re.sub(r"table: 0x[0-9a-f]+", "table", data) if data else None


def interpreter(name: str) -> str | None:
    for cand in (os.path.join(TOOLCHAIN, name), name):
        try:
            subprocess.run([cand, "-v"], stdout=subprocess.DEVNULL,
                           stderr=subprocess.DEVNULL, timeout=20)
            return cand
        except (OSError, subprocess.SubprocessError):
            continue
    return None


def run_verify(plain: str, obf: str, meta: str, code: str, child: str) -> None:
    ok = True
    for name in ("lua5.1", "luau"):
        exe = interpreter(name)
        if not exe:
            print("  %-7s skipped (not installed)" % name)
            continue
        a = subprocess.run([exe, plain], capture_output=True, timeout=900)
        b = subprocess.run([exe, obf], capture_output=True, timeout=900)
        same = a.stdout == b.stdout and b.returncode == 0
        ok = ok and same
        print("  %-7s %s  stdout=%r" % (name,
                                        "identical" if same else "MISMATCH",
                                        b.stdout.decode(errors="replace")[:60]))
    da = dump_streams(plain, meta, code, child)
    db = dump_streams(obf, meta, code, child)
    if da is None or db is None:
        print("  streams not compared (lua5.1 missing or dump failed)")
    else:
        same = da == db
        ok = ok and same
        print("  streams %s  (%d records, %d bytes)"
              % ("identical" if same else "MISMATCH", da.count("\n"), len(da)))
    if not ok:
        raise SystemExit("verification failed")


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("input")
    ap.add_argument("--out", required=True)
    ap.add_argument("--preset", default="Vmify")
    ap.add_argument("--seed", type=int, default=42)
    ap.add_argument("--verify", action="store_true")
    a = ap.parse_args()
    build(a.input, a.preset, a.seed, a.out, a.verify)


if __name__ == "__main__":
    main()
