import glob, json, re, os
SRC='/tmp/ib2-ref/IronBrew2/Obfuscator/Opcodes'

def class_blocks(s):
    out=[]
    for m in re.finditer(r'public class (\w+)\s*:\s*VOpcode\s*\{', s):
        i=m.end(); depth=1
        while i<len(s) and depth>0:
            if s.startswith('@"', i):
                i+=2
                while i<len(s):
                    if s[i]=='"':
                        if i+1<len(s) and s[i+1]=='"': i+=2; continue
                        i+=1; break
                    i+=1
                continue
            if s[i]=='"':
                i+=1
                while i<len(s):
                    if s[i]=='\\': i+=2; continue
                    if s[i]=='"': i+=1; break
                    i+=1
                continue
            if s[i]=='{': depth+=1
            elif s[i]=='}': depth-=1
            i+=1
        out.append((m.group(1), s[m.end():i-1]))
    return out

def read_verbatim(s,i):
    assert s.startswith('@"',i)
    i+=2; buf=[]
    while i<len(s):
        if s[i]=='"':
            if i+1<len(s) and s[i+1]=='"': buf.append('"'); i+=2; continue
            return ''.join(buf), i+1
        buf.append(s[i]); i+=1
    raise ValueError('unterminated')

def read_normal(s,i):
    assert s[i]=='"'
    i+=1; buf=[]
    esc={'n':'\n','t':'\t','r':'\r','"':'"','\\':'\\','a':'\a','b':'\b','f':'\f','v':'\v','0':'\0'}
    while i<len(s):
        if s[i]=='\\': buf.append(esc.get(s[i+1],s[i+1])); i+=2; continue
        if s[i]=='"': return ''.join(buf), i+1
        buf.append(s[i]); i+=1
    raise ValueError

def skip_ws_comments(s,i):
    while i<len(s):
        if s[i] in ' \t\r\n': i+=1; continue
        if s.startswith('//',i):
            while i<len(s) and s[i]!='\n': i+=1
            continue
        break
    return i

def read_statement(s,i):
    """read an expression/statement up to ';' at depth 0 -> raw text"""
    depth=0; start=i
    while i<len(s):
        if s.startswith('@"',i):
            _,i=read_verbatim(s,i); continue
        if s[i]=='"':
            _,i=read_normal(s,i); continue
        c=s[i]
        if c in '([{': depth+=1
        elif c in ')]}': depth-=1
        elif c==';' and depth==0: return s[start:i], i+1
        i+=1
    return s[start:i], i

def op_string_of(body):
    """return (obf_concat_expr_parsed) for GetObfuscated"""
    m=re.search(r'GetObfuscated\(ObfuscationContext (\w+)\)', body)
    if not m: return None
    i=m.end()
    # skip to '=>' or '{'
    i=skip_ws_comments(body,i)
    if body.startswith('=>',i):
        i=skip_ws_comments(body,i+2)
    elif body[i]=='{':
        i=skip_ws_comments(body,i+1)
    else:
        return None
    # parse string literal concatenation: "..." + "..." etc
    parts=[]
    while True:
        i=skip_ws_comments(body,i)
        if body.startswith('@"',i):
            v,i=read_verbatim(body,i); parts.append(('LIT',v))
        elif body[i]=='"':
            v,i=read_normal(body,i); parts.append(('LIT',v))
        else:
            # expression (e.g. a variable / method call) until ';' or '{'
            j=i; depth=0
            while j<len(body):
                if body.startswith('@"',j): _,j=read_verbatim(body,j); continue
                if body[j]=='"': _,j=read_normal(body,j); continue
                if body[j] in '([{': depth+=1
                elif body[j] in ')]}':
                    if depth==0: break
                    depth-=1
                elif body[j]==';' and depth==0: break
                j+=1
            parts.append(('EXPR', body[i:j].strip()))
            i=j
        i=skip_ws_comments(body,i)
        if body.startswith('+',i):
            i+=1; continue
        break
    return parts

def mutate_of(body):
    m=re.search(r'Mutate\(Instruction (\w+)\)', body)
    if not m: return None
    i=skip_ws_comments(body,m.end())
    if body.startswith('=>',i):
        i+=2
    elif body[i]=='{':
        # single-statement or block: read until matching '}'
        j=i+1; depth=1
        while j<len(body) and depth>0:
            if body.startswith('@"',j): _,j=read_verbatim(body,j); continue
            if body[j]=='"': _,j=read_normal(body,j); continue
            if body[j]=='{': depth+=1
            elif body[j]=='}': depth-=1
            j+=1
        return ' '.join(body[i+1:j-1].split())
    txt,i=read_statement(body,i)
    return ' '.join(txt.split())

def isins_of(body):
    m=re.search(r'IsInstruction\(Instruction instruction\)', body)
    if not m: return None
    i=skip_ws_comments(body,m.end())
    if body.startswith('=>',i): i+=2
    txt,_=read_statement(body,i)
    return ' '.join(txt.split())

entries=[]
for f in sorted(glob.glob(SRC+'/*.cs')):
    s=open(f,encoding='utf-8-sig').read()
    for name,body in class_blocks(s):
        e={'name':name,'file':os.path.basename(f)}
        e['is']=isins_of(body)
        e['parts']=op_string_of(body)
        e['mut']=mutate_of(body)
        entries.append(e)
json.dump(entries,open('/tmp/gen/ops3.json','w'),indent=1,ensure_ascii=False)
print('classes',len(entries))
bad=[e['name'] for e in entries if e['parts'] and any(p[0]=='EXPR' for p in e['parts'])]
print('with EXPR parts:',bad)
for e in entries:
    if e['parts']:
        txt=''.join(p[1] for p in e['parts'] if p[0]=='LIT')
        if 'public override' in txt or txt.endswith(';";'):
            print('SUSPECT',e['name'],repr(txt[-60:]))
