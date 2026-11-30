#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
给 IronBrew1 产物加「水印即密钥」标记。

原理
----
产物里的滚动密码解密循环长这样（变量名每次随机构建都不同）：

    for ei=1,m do
        local ej
        ...
        n[ei]=((ej-dm)%256)              -- 明文 = 密文 - 状态
        ...
        ej=j[ei+1]                       -- 取密文字节
        ...
        dm=((((dm*bu+cf)+ej))%256)       -- 状态 = (状态*乘数 + 加数 + 密文) % 256
        ...
        if(dm==0)then dm=z end           -- 状态为 0 时重置
    end

本工具做三件事：

1. 在 Base85 数据流最前面放全角 ＫＹＸ
   （UTF-8 = EF BC AB / EF BC B9 / EF BC B8，9 个字节全部 > 117）。
   Base85 解码器只认 33..117，所以整段被跳过——和现有的 Ж 噪声符同理，
   不影响解码算术。

2. 解码函数的扫描循环起点从 1 改成 10，并在函数体开头插入水印校验：

       local _wm={239,188,171,239,188,185,239,188,184}
       for _wi=1,9 do if bf(p,_wi)~=_wm[_wi] then return {} end end

   水印从这里开始被真正「消费」，不再是可剥离的装饰。

3. 滚动密码的状态重置值加一份由水印字节算出的偏移：

       读： st = (st + ADJUST) % 256    ADJUST = (239*3+188*11+171*7) % 256 = 142
       写： new_seed = (orig_seed - ADJUST) % 256

   两者自洽，所以产物本身照常运行。

效果
----
  · 产物里一眼能看到 ＫＹＸ
  · 删掉水印 / 改任意一个字节 / 换成半角 KYX
      → 水印校验直接失败 return {}
      → 后续 decodeChunkSealed 拿到空表 → IBP 校验失败
      → 触发反篡改炸弹（静默 OOM，无任何报错）
  · 不能简单删除了事，必须同时改校验和状态

为什么不能直接用 ASCII "KYX"
---------------------------
K=75, Y=89, X=88 都落在 33..117 内，会被当成 3 个合法 base85 数字，
导致每 5 个数字一组整体错位，整条流报废。

用法
----
  python3 ironbrew1-linux/tools/watermark.py out.lua           # 打水印（备份 .orig）
  python3 ironbrew1-linux/tools/watermark.py out.lua --check   # 检查
  python3 ironbrew1-linux/tools/watermark.py out.lua --strip   # 还原
"""
import argparse
import random
import re
import shutil
import sys

MARK_TEXT = "ＫＹＸ"
MARK_BYTES = MARK_TEXT.encode("utf-8")
assert len(MARK_BYTES) == 9 and all(b > 117 for b in MARK_BYTES), MARK_BYTES

W0, W1, W2 = 3, 11, 7
ADJUST = (MARK_BYTES[0] * W0 + MARK_BYTES[1] * W1 + MARK_BYTES[2] * W2) % 256
SEP = "Ж"

# ---------------------------------------------------------------- 锚点
# 解密循环：n[ei]=((ej-dm)%256)  +  dm=((((dm*bu+cf)+ej))%256)  +  if(dm==0)then dm=z end
# 解密语句：dst[idx] = (... ct - st ...) % 256 ；括号数不定，用贪婪但不跨越分隔符的方式
DEC_RE = re.compile(
    r"(?P<dst>\w+)\[(?P<idx>\w+)\]=\(*\(\s*(?P<ct>\w+)\s*-\s*(?P<st>\w+)\s*\)"
    r"\)*\s*%\s*256"
)
# 实际形态: fr=((fr*bz+ck)+gg)%256
# 形态 A: st=((st*M)+A+ct)%256     形态 B: st=((st*M+A)+ct)%256
# 状态更新：先宽松定位 "X=...X*M...%256"，再校验 X 是否自引用
UPD_RE = re.compile(
    r"(?P<st>\w+)=[^,;]{0,40}?%256"
)
SEED_READ_TMPL = r"(?P<st>{ST})=(?P<buf>\w+)\[1\]"

# Base85 调用点 X=fn([===[...]===])
# The long-bracket level is generated at 3, but raised automatically when the
# Base85 body happens to contain the closing delimiter, so accept 1..9.
CALL_RE = re.compile(
    r"(?P<lhs>\b\w+)=(?P<fn>\w+)\(\[(?P<eq>={1,9})\[(?P<blob>.*?)\](?P=eq)\]\)", re.S
)
# 扫描循环 for cb=1,n do local l=d(l,cb)if ((l==33 or l>33)and l<=117)then
# 实际形态（变量名随机、条件顺序也可能变）：
#   for fu=1,i do local fu=d(b,fu)if ((fu>33 or fu==33)and fu<=117)then
# 扫描循环: for <i>=1,<n> do local <b>=<fn>(<src>,<i>) if <含 33 和 117 的条件> then
_LOOP_HEAD = re.compile(
    r"for\s+(?P<i>\w+)=(?P<lo>\d+),(?P<n>\w+)\s+do\s+local\s+(?P<b>\w+)="
    r"(?P<byte>\w+)\((?P<src>\w+),(?P=i)\)\s*if\s*"
)

class PatchError(Exception):
    pass


GUARD_RE = re.compile(
    "local _wraw=\\w+ local _wm=\\{239,188,171,239,188,185,239,188,184\\} "
    "local _sb=string\\.byte "
    "local _wo=\\(function\\(\\) for _wi=1,9 do if _sb\\(_wraw,_wi\\)~=_wm\\[_wi\\] "
    "then return false end end return true end\\)\\(\\)"
    "if _wo~=true then return \\{\\} end "
)


def _find_loop(src, start_at_10):
    """结构化查找 base85 扫描循环；start_at_10 决定匹配起点 1 还是 10。"""
    want = 10 if start_at_10 else 1
    for m in _LOOP_HEAD.finditer(src):
        if int(m.group("lo")) != want:
            continue
        rest = src[m.end():m.end() + 200]
        k = rest.find("then")
        if k < 0:
            continue
        tail = rest[:k]
        if "33" in tail and "117" in tail:
            info = {
                "i": m.group("i"), "n": m.group("n"), "b": m.group("b"),
                "byte": m.group("byte"), "src": m.group("src"),
            }
            info["cond"] = "if " + tail
            info["end"] = m.end() + k + 4   # 跳过 "then"
            info["start"] = m.start()
            return info
    return None


# ---------------------------------------------------------------- Base85
def b85_encode(data, noise=True, rng=None):
    rng = rng or random.Random()
    out = []
    st = {"n": rng.randint(24, 55) if noise else 10 ** 9, "c": 0}

    def emit(d):
        ch = chr(33 + d % 85)
        if out and (
            (out[-1] == "[" and ch == "[")
            or (out[-1] == "]" and ch == "=")
            or (len(out) >= 2 and out[-2] == "I" and out[-1] == "B" and ch == "X")
        ):
            out.append(SEP)
            st["c"] = 0
        out.append(ch)
        st["c"] += 1
        if noise and st["c"] >= st["n"]:
            out.append(SEP)
            st["c"] = 0
            st["n"] = rng.randint(24, 55)

    pos, n = 0, len(data)
    while pos + 4 <= n:
        val = int.from_bytes(data[pos:pos + 4], "big")
        d4 = val % 85; val //= 85
        d3 = val % 85; val //= 85
        d2 = val % 85; val //= 85
        d1 = val % 85; val //= 85
        d0 = val % 85
        for d in (d0, d1, d2, d3, d4):
            emit(d)
        pos += 4
    rem = n - pos
    if rem > 0:
        val = 0
        for i in range(rem):
            val |= data[pos + i] << (24 - 8 * i)
        digits = [0] * 5
        for i in range(4, -1, -1):
            digits[i] = val % 85
            val //= 85
        for i in range(rem + 1):
            emit(digits[i])
    return "".join(out)


def b85_decode(s):
    digits = [b - 33 for b in s.encode("utf-8") if 33 <= b <= 117]
    out = bytearray()
    acc = g = 0
    for v in digits:
        acc = acc * 85 + v
        g += 1
        if g == 5:
            out += (acc & 0xFFFFFFFF).to_bytes(4, "big")
            acc = g = 0
    if g >= 2:
        for _ in range(g + 1, 6):
            acc = acc * 85 + 84
        out.append((acc >> 24) & 255)
        if g >= 3:
            out.append((acc >> 16) & 255)
        if g >= 4:
            out.append((acc >> 8) & 255)
    return bytes(out)


# ---------------------------------------------------------------- patch
def _analyze_fn(src, fn, p, body_start, body_end):
    """Decide whether `fn(p)` is the rolling-cipher decoder, and locate its anchors.

    The flattener reuses variable names dozens of times inside one proto, so
    "the seed variable is also the decrypt variable" is not a safe assumption.
    Instead: find the decrypt statement first, then look for a state update and a
    reset *for that same variable*, in either order, anywhere in the body.  The
    seed read is then `state = <something>[1]`, allowing a plain `buf[1]` or the
    patched `(buf[1]+142)%256` form.
    """
    body = src[body_start:body_end]

    # 1) decrypt: dst[idx] = ((ct - st)) % 256
    dec = None
    for cand in DEC_RE.finditer(body):
        st = cand.group("st")
        # a real state variable is both multiplied and reset somewhere in the body
        if not re.search(rf"\b{re.escape(st)}\*\w+", body):
            continue
        if not re.search(
            r"if\s*(?:\(?\s*" + re.escape(st) + r"\s*==\s*0\s*\)?"
            r"|not\s*\(\s*" + re.escape(st) + r"\s*~=\s*0\s*\))", body):
            continue
        dec = cand
        break
    if not dec:
        return None
    st = dec.group("st")

    # 2) seed read for st: st = buf[1]  or  st = (buf[1] + ADJUST) % 256
    seed = re.search(
        r"(?<![\w,])(?P<st>" + re.escape(st) + r")\s*=\s*\(?\s*"
        r"(?P<buf>\w+)\[1\]\s*(?:\+\s*" + str(ADJUST) + r"\s*\)%256)?",
        body)
    patched = bool(seed and ")" in seed.group(0) and "+" in seed.group(0))

    # 3) state update: st = (st*M + A + ct) % 256, any bracket nesting
    upd = None
    for m in re.finditer(r"[^,;]{0,70}%256", body):
        t = m.group(0)
        if (re.search(rf"\b{re.escape(st)}\*\w+", t) and t.count(st) >= 2
                and re.search(rf"\b{re.escape(st)}\s*=", t)):
            upd = m
            break

    # 4) reset: if st == 0 then st = z end
    rst = re.search(
        r"if\s*(?:\(?\s*" + re.escape(st) + r"\s*==\s*0\s*\)?"
        r"|not\s*\(\s*" + re.escape(st) + r"\s*~=\s*0\s*\))"
        r"\s*then\s*" + re.escape(st) + r"\s*=\s*(?P<z>[^\s;]+)\s*end",
        body)

    return {
        "fn": fn, "param": p, "body_start": body_start, "body_end": body_end,
        "seed": seed, "st": st, "dec": dec, "upd": upd, "rst": rst,
        "patched": patched,
    }


def _strip_sites(src):
    """Locate the anchors a *patched* product needs to be reverted.

    Deliberately independent of _analyze_fn: the rolling-cipher state variable is
    reused dozens of times per proto by the flattener, so "seed var == decrypt
    var" does not reliably identify it.  What is reliable is the exact shape this
    tool wrote, which no other code in the product can produce.
    """
    call = CALL_RE.search(src)
    if not call:
        raise PatchError("找不到 Base85 调用点")

    seed = re.search(r"(?<![\w,])(?P<st>\w+)=\((?P<buf>\w+)\[1\]\+" + str(ADJUST)
                     + r"\)%256", src)
    if not seed:
        raise PatchError("找不到已打补丁的种子读取  st=(buf[1]+142)%256")

    return {"call": call, "blob": call.group("blob"), "param": None,
            "seed": seed, "st": seed.group("st"), "buf": seed.group("buf")}


def _sites(src):
    """扫描全部 function 定义，挑出唯一同时具备四个特征的滚动密码解码器。"""
    call = CALL_RE.search(src)
    if not call:
        raise PatchError("找不到 Base85 调用点  X=fn([===[...]===])")

    found = []
    for m in re.finditer(r"(\w+)=function\((\w+)\)", src):
        fn, p = m.group(1), m.group(2)
        be = _match_function_end(src, m.end())
        r = _analyze_fn(src, fn, p, m.end(), be)
        if r:
            r["def_start"] = m.start()
            found.append(r)

    if not found:
        raise PatchError("找不到滚动密码解码器（种子/解密/更新/重置 四特征不全）")
    if len(found) > 1:
        # 判据 1：就是 Base85 调用点上的函数
        same = [r for r in found if r["fn"] == call.group("fn")]
        if len(same) == 1:
            found = same
        elif len(same) > 1:
            found = same[:1]
    if len(found) > 1:
        # 判据 2：被 <lhs>=cand(<lhs_of_b85>) 调用 —— 实参是 Base85 的输出变量
        out_var = call.group("lhs")
        taken = []
        for r in found:
            if re.search(
                rf"=\s*{re.escape(r['fn'])}\s*\(\s*{re.escape(out_var)}\b", src
            ):
                taken.append(r)
        if len(taken) == 1:
            found = taken
        elif len(taken) > 1:
            found = taken[:1]
    if len(found) > 1:
        names = ", ".join(f"{r['fn']}({r['param']})" for r in found)
        raise PatchError(f"找到多个候选解码器，无法确定: {names}")

    r = found[0]
    blob = call.group("blob")

    # Base85 解码器 = 调用点上的函数
    b85 = None
    _bm = re.search(
        r"\b" + re.escape(call.group("fn")) + r"=function\((?P<p>\w+)\)", src)
    if _bm:
        _be = _match_function_end(src, _bm.end())
        b85 = {"fn": call.group("fn"), "param": _bm.group("p"),
               "start": _bm.start(), "end": _bm.end(), "body_end": _be}
    if not b85:
        raise PatchError(f"找不到 Base85 解码器定义 {call.group('fn')}=function(p)")

    r["call"] = call
    r["blob"] = blob
    r["b85"] = b85
    return r


def _match_function_end(src, start):
    """从函数体起点开始，按 if/for/while/do/function 与 end 配对，返回配对 end 的结束位置。"""
    tok = re.compile(r"\b(function|if|then|elseif|else|for|while|do|end|repeat|until)\b")
    depth = 1
    for m in tok.finditer(src, start):
        t = m.group(1)
        if t in ("function", "if", "for", "while", "do"):
            depth += 1
        elif t == "repeat":
            depth += 1
        elif t in ("end", "until"):
            # until 结束 repeat，同时 repeat 也计入了 depth
            depth -= 1
            if depth == 0:
                return m.end()
    return len(src)


def _render_loop(info, start):
    return (
        f"for {info['i']}={start},{info['n']} do local {info['b']}="
        f"{info['byte']}({info['src']},{info['i']})"
        + info["cond"] + "then"
    )


def apply_mark(src):
    s = _sites(src)
    if MARK_TEXT in s["call"].group("blob"):
        raise PatchError("已经是带水印的产物")

    bs = s["body_start"]
    st = s["st"]
    out = src

    # 1) 种子读取加偏移：st = buf[1]  ->  st = (buf[1] + ADJUST) % 256
    #    buf must come from the *seed match itself*: the flattener gives the
    #    Base85 decoder and the rolling-cipher decoder unrelated parameter names,
    #    and only coincidentally does b = b.
    seed = s["seed"]
    buf = seed.group("buf")
    out = (
        out[: bs + seed.start()]
        + f"{st}=({buf}[1]+{ADJUST})%256 "
        + out[bs + seed.end():]
    )

    # 2) 写端：密文首字节 -= ADJUST，与上面的读端自洽
    call = CALL_RE.search(out)
    container = bytearray(b85_decode(call.group("blob")))
    if len(container) < 2:
        raise PatchError("Base85 解码结果过短")
    orig_seed = container[0]
    if orig_seed == 0:
        raise PatchError("种子字节为 0，无法改写")
    container[0] = (orig_seed - ADJUST) % 256
    rng = random.Random()
    new_blob = b85_encode(bytes(container), noise=True, rng=rng)
    if b85_decode(new_blob) != bytes(container):
        raise PatchError("Base85 往返校验失败")

    # 3) 扫描循环起点 1 -> 10
    lp = _find_loop(out, False)
    if not lp:
        raise PatchError("找不到主扫描循环  for i=1,n do local b=fn(p,i)")
    out = out[: lp["start"]] + _render_loop(lp, 10) + out[lp["end"]:]

    # 4) 水印守卫（函数体最开头，参数还未被遮蔽）
    b85 = s["b85"]
    fdef = re.search(
        rf"\b{re.escape(b85['fn'])}=function\({re.escape(b85['param'])}\)\s*", out)
    if not fdef:
        raise PatchError("找不到 Base85 解码器函数体起点")
    prelude = (
        f"local _wraw={b85['param']} "
        f"local _wm={{{','.join(str(b) for b in MARK_BYTES)}}} "
        f"local _sb=string.byte "
        "local _wo=(function() for _wi=1,9 do if _sb(_wraw,_wi)~=_wm[_wi] "
        "then return false end end return true end)()"
        "if _wo~=true then return {} end "
    )
    out = out[: fdef.end()] + prelude + out[fdef.end():]

    # 5) 水印前置到 Base85 流
    call = CALL_RE.search(out)
    start = call.start("blob")
    out = out[:start] + MARK_TEXT + new_blob + out[call.end("blob"):]

    return out, (
        f"水印 {MARK_TEXT} 已前置（9 字节，全部 >117 被解码器跳过）\n"
        f"  解码器: {s['fn']}({s['param']})，种子变量 {st}\n"
        f"  种子读取: {buf}[1] -> ({buf}[1]+{ADJUST})%256\n"
        f"  密文首字节: {orig_seed} -> {(orig_seed - ADJUST) % 256}\n"
        f"  水印守卫: 校验前 9 字节，不匹配 return {{}}\n"
        f"  扫描循环: 1 -> 10\n"
        f"  Base85 往返: OK（{len(call.group('blob'))} -> {len(new_blob)} 字符）"
    )


def strip_mark(src):
    """Undo everything apply_mark did.

    Every step keys off the exact text this tool wrote, so it works even on
    builds whose variable names _analyze_fn cannot resolve.
    """
    if MARK_TEXT not in src:
        raise PatchError("产物里没有水印")

    out = src.replace(MARK_TEXT, "", 1)

    # 1) guard, then the loop start it required
    g = GUARD_RE.search(out)
    if not g:
        raise PatchError("找不到水印守卫")
    out = out[: g.start()] + out[g.end():]

    lp = _find_loop(out, True)
    if not lp:
        raise PatchError("找不到已打补丁的扫描循环")
    out = out[: lp["start"]] + _render_loop(lp, 1) + out[lp["end"]:]

    # 2) seed expression back to a plain read
    seed = _strip_sites(out)["seed"]
    out = (out[: seed.start()] + f"{seed.group('st')}={seed.group('buf')}[1] "
           + out[seed.end():])

    # 3) container's first byte back, and re-encode
    call = CALL_RE.search(out)
    container = bytearray(b85_decode(call.group("blob")))
    orig = (container[0] + ADJUST) % 256
    container[0] = orig
    new_blob = b85_encode(bytes(container), noise=True, rng=random.Random())
    if b85_decode(new_blob) != bytes(container):
        raise PatchError("Base85 往返校验失败")
    out = out[: call.start("blob")] + new_blob + out[call.end("blob"):]

    return out, f"水印与全部补丁已移除（种子还原 = {orig}）"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("file")
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--strip", action="store_true")
    a = ap.parse_args()

    src = open(a.file, encoding="utf-8").read()

    if a.check:
        has = MARK_TEXT in src
        g = GUARD_RE.search(src) is not None
        _d = DEC_RE.search(src)
        r = False
        if _d:
            r = re.search(
                r"\b" + re.escape(_d.group("st")) + r"=\(\w+\[1\]\+142\)%256",
                src) is not None
        print(f"水印: {'有' if has else '无'}")
        print(f"水印守卫: {'有' if g else '无'}")
        print(f"状态偏移: {'有' if r else '无'}")
        return 0 if (has == g == r) else 1

    try:
        out, note = strip_mark(src) if a.strip else apply_mark(src)
    except PatchError as e:
        print(f"失败: {e}", file=sys.stderr)
        return 1

    if not a.strip:
        shutil.copyfile(a.file, a.file + ".orig")
    with open(a.file, "w", encoding="utf-8") as f:
        f.write(out)
    print(note)
    return 0


if __name__ == "__main__":
    sys.exit(main())
