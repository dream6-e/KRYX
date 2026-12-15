import json, os, re

# `table.json` is checked in next to this script (extracted from the C#
# `Opcodes/*.cs` sources by `parse_opcodes.py`); override with $TABLE.
HERE = os.path.dirname(os.path.abspath(__file__))
t = json.load(open(os.environ.get("TABLE", os.path.join(HERE, "table.json"))))

MUTS = [
 # 0: no-op
 "",
 # 1: ins.C = 0
 "ins.c = 0",
 # 2: A=B-255; B-=255; B=pc+next.B+2; AsBxC; |RA
 "ins.a = ins.b - 255; ins.b -= 255; ins.b = pc(ctx.pc) + ctx.next_b() + 2; ins.itype = AsBxC; ins.const_mask |= MASK_RA;",
 # 3: A=B-255; B=pc+next.B+2; AsBxC; |RA
 "ins.a = ins.b - 255; ins.b = pc(ctx.pc) + ctx.next_b() + 2; ins.itype = AsBxC; ins.const_mask |= MASK_RA;",
 # 4: A=B-255; C-=255; B=pc+next.B+2; AsBxC; |RA|RC
 "ins.a = ins.b - 255; ins.c -= 255; ins.b = pc(ctx.pc) + ctx.next_b() + 2; ins.itype = AsBxC; ins.const_mask |= MASK_RA | MASK_RC;",
 # 5: A=B; B=pc+next.B+2; AsBxC
 "ins.a = ins.b; ins.b = pc(ctx.pc) + ctx.next_b() + 2; ins.itype = AsBxC;",
 # 6: A=B; C-=255; B=pc+next.B+2; AsBxC; |RC
 "ins.a = ins.b; ins.c -= 255; ins.b = pc(ctx.pc) + ctx.next_b() + 2; ins.itype = AsBxC; ins.const_mask |= MASK_RC;",
 # 7: B += A-1
 "ins.b += ins.a - 1;",
 # 8: B += A-1; C += A-2
 "ins.b += ins.a - 1; ins.c += ins.a - 2;",
 # 9: B += A
 "ins.b += ins.a;",
 # 10: B += PC+1
 "ins.b += pc(ctx.pc) + 1;",
 # 11: B += PC+2
 "ins.b += pc(ctx.pc) + 2;",
 # 12: B-=255; C-=255; |RB|RC
 "ins.b -= 255; ins.c -= 255; ins.const_mask |= MASK_RB | MASK_RC;",
 # 13: B-=255; |RB
 "ins.b -= 255; ins.const_mask |= MASK_RB;",
 # 14: B -= 2
 "ins.b -= 2;",
 # 15: B = A + next.Data ; ABx
 "ins.b = ins.a + ctx.next_data(); ins.itype = ABx;",
 # 16: B = pc+next.B+2; AsBxC
 "ins.b = pc(ctx.pc) + ctx.next_b() + 2; ins.itype = AsBxC;",
 # 17: B++; |RB
 "ins.b++; ins.const_mask |= MASK_RB;",
 # 18: C += A-2
 "ins.c += ins.a - 2;",
 # 19: C-=255; |RC
 "ins.c -= 255; ins.const_mask |= MASK_RC;",
 # 20: C=B; B=pc+next.B+2; AsBxC
 "ins.c = ins.b; ins.b = pc(ctx.pc) + ctx.next_b() + 2; ins.itype = AsBxC;",
 # 21: AsBxC; C = Functions[B].UpvalueCount
 "ins.itype = AsBxC; ins.c = ctx.proto_upvalues(ins.b);",
]

def rebuild(m):
    out = []
    i = 0
    key_d = 'ins.Chunk.Instructions[' + 'pc(ctx.pc) + 1].Data'
    key_b = 'ins.Chunk.Instructions[' + 'pc(ctx.pc) + 1].B'
    key_u = 'ins.Chunk' + '.Functions[ins.b].UpvalueCount'
    while i < len(m):
        if m.startswith(key_d, i):
            out.append('ctx.next_data()'); i += len(key_d); continue
        if m.startswith(key_b, i):
            out.append('ctx.next_b()'); i += len(key_b); continue
        if m.startswith(key_u, i):
            out.append('ctx.proto_upvalues(ins.b)'); i += len(key_u); continue
        out.append(m[i]); i += 1
    return ''.join(out)

def mut_index(m):
    m = (m or "").replace('instruction.', 'ins.').replace('InstructionConstantMask.', 'MASK_')
    m = m.replace('InstructionType.AsBxC', 'AsBxC').replace('InstructionType.ABx', 'ABx')
    m = m.replace('ins.PC + ins.Chunk.Instructions[ins.PC + 1].B + 2',
                  'pc(ctx.pc) + ctx.next_b() + 2')
    m = m.replace('ins.PC + ins.Chunk.Instructions[ins.PC + 1].Data', 'ctx.next_data()')
    m = m.replace('ins.PC', 'pc(ctx.pc)')
    m = m.replace('ins.ConstantMask', 'ins.const_mask')
    m = m.replace('ins.InstructionType', 'ins.itype')
    m = re.sub(r'ins\.([ABC])\b', lambda mm: 'ins.' + mm.group(1).lower(), m)
    m = rebuild(m)
    m = ' '.join(m.split())
    for i, cand in enumerate(MUTS):
        if ' '.join(cand.split()) == m:
            return i
    raise SystemExit(f'unmapped mutation: {m!r}')

def cond(field, spec):
    if spec is None: return None
    op, v = spec
    sym = {'Eq':'==','Ne':'!=','Gt':'>','Ge':'>=','Lt':'<','Le':'<='}[op]
    return f'i.{field} {sym} {v}'

order = {  # exact C# GetTypes() metadata order (assembly listing)
'Main': [
 'OpMove','OpLoadK','OpLoadBool','OpLoadBoolC','OpLoadNil','OpGetUpval','OpGetGlobal','OpGetTable',
 'OpGetTableConst','OpSetGlobal','OpSetUpval','OpSetTable','OpSetTableB','OpSetTableC','OpSetTableBC',
 'OpNewTableB0','OpSelf','OpSelfC','OpAdd','OpAddB','OpAddC','OpAddBC','OpSub','OpSubB','OpSubC','OpSubBC',
 'OpMul','OpMulB','OpMulC','OpMulBC','OpDiv','OpDivB','OpDivC','OpDivBC','OpMod','OpModB','OpModC','OpModBC',
 'OpPow','OpPowB','OpPowC','OpPowBC','OpUnm','OpNot','OpLen','OpConcat','OpJmp','OpEq','OpEqB','OpEqC','OpEqBC',
 'OpLt','OpLtB','OpLtC','OpLtBC','OpLe','OpLeB','OpLeC','OpLeBC','OpTest','OpTestC','OpTestSet','OpTestSetC',
 'OpCall','OpCallB2','OpCallB0','OpCallB1','OpCallC0','OpCallC0B2','OpCallC1','OpCallC1B2','OpCallB0C0','OpCallB0C1',
 'OpCallB1C0','OpCallB1C1','OpCallC2','OpCallC2B2','OpCallB0C2','OpCallB1C2','OpTailCall','OpTailCallB0','OpTailCallB1',
 'OpReturn','OpReturnB2','OpReturnB3','OpReturnB0','OpReturnB1','OpForLoop','OpForPrep','OpTForLoop','OpSetList',
 'OpSetListB0','OpSetListC0','OpClose','OpClosure','OpClosureNU','OpVarArg','OpVarArgB0',
 'OpSetTop','OpPushStk','OpNewStk','OpSetFEnv',
 'OpGt','OpGtB','OpGtC','OpGtBC','OpGe','OpGeB','OpGeC','OpGeBC','OpNe','OpNeB','OpNeC','OpNeBC',
]}

by_name = {x['name']: x for x in t}
lines = []
for idx, name in enumerate(order['Main']):
    x = by_name[name]
    d = x['pred']
    conds = []
    conds.append(f'i.opcode == Opcode::{d["op"]}')
    if 'closure_uv' in d:
        want = d['closure_uv'] == 'Has'
        conds.append(f'(ctx.closure_has_upvals)(i) == {str(want).lower()}')
    for f in 'abc':
        c = cond(f, d.get(f))
        if c: conds.append(c)
    mi = mut_index(x['mut'])
    obf = x['obf']
    lines.append((idx, name, ' && '.join(conds), mi, obf))

out = []
out.append('// @generated by tools/gen_ops.py from IronBrew2/Obfuscator/Opcodes/*.cs — do not edit by hand.\n')
out.append('use crate::vops::{OpDef, Mut};')
out.append('use crate::opcodes::Opcode;')
out.append('')
out.append('use crate::ir::IrInstr;')
out.append('')
out.append('/// The context a predicate is allowed to look at (mirrors IronBrew\'s `Instruction` + `Chunk`).')
out.append('pub struct Ctx<\'a> {')
out.append('    pub pc: usize,')
out.append('    pub next_b: i32,')
out.append('    pub next_data: u32,')
out.append('    pub proto_upvalues: &\'a dyn Fn(i32) -> i32,')
out.append('    pub closure_has_upvals: &\'a dyn Fn(&IrInstr) -> bool,')
out.append('}')
out.append('')
for idx, name, cond, mi, obf in lines:
    out.append('fn c' + str(idx) + '(i: &IrInstr, ctx: &Ctx) -> bool { let _ = (ctx.pc, ctx.next_b, ctx.next_data); ' + cond + ' }')
out.append('')
out.append('pub static OPS: &[OpDef] = &[')
for idx, name, cond, mi, obf in lines:
    lit = obf.replace('\\', '\\\\').replace('"', '\\"').replace('\n', '\\n').replace('\t', '\\t').replace('\r', '\\r')
    out.append(f'    // {idx}: {name}')
    out.append(f'    OpDef {{ name: "{name}", cond: c{idx}, mut_: Mut::M{mi}, obf: "{lit}" }},')
out.append('];')
out.append('')
out.append('/// Index of each VOpcode class, in assembly metadata order (matters for tie-breaking).')
out.append('pub static OP_INDEX: &[(&str, usize)] = &[')
for idx, name, cond, mi, obf in lines:
    out.append(f'    ("{name}", {idx}),')
out.append('];')
open('/home/user/KRYX/ib2-rust/src/generated.rs','w').write('\n'.join(out) + '\n')
print('wrote', len(lines), 'ops')
from collections import Counter
print(Counter(x[3] for x in lines))
