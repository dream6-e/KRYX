using IronBrew1.Bytecode;
using IronBrew1.Bytecode.IR;
using IronBrew1.Extensions;
using IronBrew1.Obfuscation.Dynamic;
using IronBrew1.Obfuscation.Opcodes;
using System;
using System.Collections.Generic;
using System.Linq;
using System.Reflection;
using System.Security.Cryptography;
using System.Text;
using System.Text.RegularExpressions;

namespace IronBrew1.Obfuscation.VM
{
    public class Generator
    {
        // ---- KYX watermark ----
        // Full-width KYX. Its UTF-8 bytes are all > 117, so decodeAscii85Noise
        // skips them exactly like Base85.NoiseSeparator. ASCII K/Y/X are
        // 75/89/88 -- inside the 33..117 digit range -- and would corrupt the stream.
        internal const string KYX_WATERMARK = "\uFF2B\uFF39\uFF38";
        // (0xEF*3 + 0xBC*11 + 0xAB*7) % 256, derived from the mark's first three bytes.
        internal const int KYX_SEED_ADJUST = 142;

        private readonly ObfuscationContext _context;

        public Generator(ObfuscationContext context) =>
            _context = context;

        public bool IsOpcodeUsed(Chunk chunk, VOpcode virtualOpcode)
        {
            foreach (var inst in chunk.Instructions)
            {
                if (virtualOpcode.IsInstruction(inst))
                    return true;
            }

            foreach (var sub in chunk.Functions)
            {
                if (IsOpcodeUsed(sub, virtualOpcode))
                    return true;
            }

            return false;
        }

        private static string ConvertInstToColumns(string handler)
        {
            return handler
                .Replace("Inst[OP_ENUM]", "Enum")
                .Replace("Inst[OP_Data]", "Col_Data[_pc]")
                .Replace("Inst[OP_Bx]", "Col_Bx[_pc]")
                .Replace("Inst[OP_A]", "Col_A[_pc]")
                .Replace("Inst[OP_B]", "Col_B[_pc]")
                .Replace("Inst[OP_C]", "Col_C[_pc]")
                .Replace("Inst[OP_E]", "Col_E[_pc]")
                .Replace("Inst[OP_F]", "Col_F[_pc]");
        }

        // ---- KYX: randomized dispatch comparisons ----
        // The tree used to be uniform: every branch was `if Enum <= <literal>`,
        // so a pattern match found all the pivots at once and the shape was the
        // same on every build of the same source.
        //
        // Two changes, neither of which alters the routing:
        //
        //   1. Each comparison is written in one of several equivalent forms.
        //      Integer ordering makes `Enum <= P`, `P >= Enum`, `not (Enum > P)`,
        //      `not (P < Enum)`, `(Enum - P) <= 0` and their negations mutually
        //      interchangeable.  The ones written against a magic constant fold
        //      the pivot into the operand: `M >= Enum + (M - P)` is true exactly
        //      when `Enum <= P`, for any M.  All forms were checked exhaustively
        //      over the opcode range before being adopted.
        //
        //   2. The pivots are no longer literals.  They are pulled from a table
        //      the product builds at load time.  The table is a permutation of the
        //      real pivots -- shifted by one build-wide offset and read back
        //      through an index map -- so the numbers in the tree do not reveal
        //      the split points.
        //
        // What this does and does not buy: it defeats grep and pattern matching,
        // and it makes the emitted shape differ between builds.  It does not
        // survive dumping the table at runtime.  The routing information has to
        // exist somewhere for the VM to work.
        private static readonly int[] DispatchMagics = { 9178, 6767, 114514, 1378 };

        private static string BuildDispatchTree(List<VOpcode> virtuals, int start, int end,
            ObfuscationContext context, DispatchPlan plan, ref int nodeIndex)
        {
            if (start > end)
                return string.Empty;

            if (start == end)
                return ConvertInstToColumns(virtuals[start].GetObfuscated(context));

            if (end - start == 1)
            {
                int v0 = virtuals[start].VIndex;
                string body0 = ConvertInstToColumns(virtuals[start].GetObfuscated(context));
                string body1 = ConvertInstToColumns(virtuals[end].GetObfuscated(context));
                // Leaves compare for equality; the negated form swaps the two arms,
                // which changes the emitted text without changing which handler runs.
                bool negate = plan.LeafNegate[nodeIndex % plan.LeafNegate.Length];
                int slotIdx = plan.RegisterPivot(v0);
                var slot = $"__KYXDP[{slotIdx + 1}]";
                nodeIndex++;
                // `~=` inverts the condition, so the arms swap with it.
                return negate
                    ? $"if {plan.Lhs} ~= {slot} then {body1} else {body0} end;"
                    : $"if {plan.Lhs} == {slot} then {body0} else {body1} end;";
            }

            int mid = (start + end) / 2;
            int pivot = virtuals[mid].VIndex;
            string left = BuildDispatchTree(virtuals, start, mid, context, plan, ref nodeIndex);
            string right = BuildDispatchTree(virtuals, mid + 1, end, context, plan, ref nodeIndex);

            int slotIndex = plan.RegisterPivot(pivot);
            var expr = plan.BranchForm(nodeIndex, slotIndex);
            nodeIndex++;
            return expr(left, right);
        }

        // Holds everything the tree needs to describe itself in a non-uniform way.
        // Built once per product, consumed while the tree is emitted.
        private sealed class DispatchPlan
        {
            public string Lhs = "Enum";
            private readonly List<int> _pivots = new List<int>();
            private readonly List<int> _magicPick = new List<int>();
            private readonly Random _rnd;
            public readonly bool[] LeafNegate;
            private readonly Dictionary<int, int> _slotOf = new Dictionary<int, int>();

            public DispatchPlan(int seed)
            {
                _rnd = new Random(seed);
                LeafNegate = new bool[8];
                for (int i = 0; i < LeafNegate.Length; i++)
                    LeafNegate[i] = _rnd.Next(2) == 1;
            }

            public bool NextBool() => _rnd.Next(2) == 1;
            public int NextMagic() => DispatchMagics[_rnd.Next(DispatchMagics.Length)];

            public int RegisterPivot(int pivot)
            {
                if (_slotOf.TryGetValue(pivot, out int existing))
                    return existing;
                int idx = _pivots.Count;
                _pivots.Add(pivot);
                _magicPick.Add(NextMagic());
                _slotOf[pivot] = idx;
                return idx;
            }

            public Func<string, string, string> BranchForm(int nodeIndex, int slotIndex)
            {
                string slot = $"__KYXDP[{slotIndex + 1}]";
                string l = Lhs;
                // Four branch forms, each exactly `Enum <= pivot` written another
                // way.  Which one a node gets comes from the magic number assigned
                // to its slot, so DispatchMagics steers the emitted text without
                // appearing in the hot loop itself.
                //
                // Only forms that cost nothing: `(Enum - DP[k]) <= 0` and the
                // magic-operand variant add arithmetic to the hottest loop in the
                // product, and measured with the rest they push the ratio from
                // ~42x to ~55x.  These four are plain comparisons, same cost as
                // the literal pivots they replaced.
                switch (_magicPick[slotIndex] % 4)
                {
                    case 0: return (a, b) => $"if {l} <= {slot} then {a} else {b} end;";
                    case 1: return (a, b) => $"if {slot} >= {l} then {a} else {b} end;";
                    case 2: return (a, b) => $"if not ({l} > {slot}) then {a} else {b} end;";
                    case 3: return (a, b) => $"if not ({slot} < {l}) then {a} else {b} end;";
                    default: return (a, b) => $"if {l} <= {slot} then {a} else {b} end;";
                }
            }

            public string EmitTable()
            {
                // Emitted as an immediately-invoked expression assigned to one
                // name.  Two reasons: the reconstruction runs once rather than per
                // iteration, and the only identifier introduced is the one this
                // returns -- the minifier renames parameters freely, and an earlier
                // version had its table shadowed by the loop's own `local w`.
                var sb = new StringBuilder();
                int offset = _rnd.Next(1, 5000);
                int n = _pivots.Count;
                var order = Enumerable.Range(0, n).ToList();
                for (int i = 0; i < n; i++)
                    order.Swap(i, _rnd.Next(i, n));

                sb.Append("local __KYXDP=(function(raw,ord) local t={} ");
                sb.Append($"for i=1,{n} do t[i]=raw[ord[i]]-{offset} end ");
                sb.Append("return t end)({");
                for (int i = 0; i < n; i++)
                {
                    if (i > 0) sb.Append(',');
                    sb.Append(_pivots[order[i]] + offset);
                }
                sb.Append("},{");
                for (int i = 0; i < n; i++)
                {
                    if (i > 0) sb.Append(',');
                    sb.Append(order.IndexOf(i) + 1);
                }
                sb.Append("});");
                return sb.ToString();
            }
        }

        public string GenerateVM(ObfuscationSettings settings)
        {
            var allInstructions = new List<Instruction>();
            var allPrototypes = new List<Chunk>();
            var stack = new Stack<Chunk>();
            stack.Push(_context.HeadChunk);
            while (stack.Count > 0)
            {
                var p = stack.Pop();
                allPrototypes.Add(p);
                allInstructions.AddRange(p.Instructions);
                foreach (var sub in p.Functions)
                    stack.Push(sub);
            }

            var baseVirtuals = typeof(Generator).Assembly.GetTypes()
                .Where(t => t.IsSubclassOf(typeof(VOpcode)) &&
                            !t.IsAbstract &&
                            t != typeof(OpPolymorphic) &&
                            t != typeof(OpDynamic) &&
                            t != typeof(OpDecoyVirtual))
                .Select(t => (VOpcode)Activator.CreateInstance(t)!)
                .ToList();

            var usedVirtuals = new List<VOpcode>();
            foreach (var v in baseVirtuals)
            {
                bool used = false;
                foreach (var chunk in allPrototypes)
                {
                    if (IsOpcodeUsed(chunk, v))
                    {
                        used = true;
                        break;
                    }
                }
                if (used)
                    usedVirtuals.Add(v);
            }

            foreach (var inst in allInstructions)
            {
                if (inst.CustomData?.Opcode != null)
                    continue;

                if (inst.InstructionType == InstructionType.Data)
                {
                    inst.CustomData = new CustomInstructionData
                    {
                        Opcode = usedVirtuals.First()
                    };
                    continue;
                }

                VOpcode? matched = usedVirtuals.FirstOrDefault(v => v.IsInstruction(inst));
                if (matched == null)
                {
                    matched = baseVirtuals.FirstOrDefault(v => v.IsInstruction(inst));
                    if (matched != null && !usedVirtuals.Contains(matched))
                        usedVirtuals.Add(matched);
                }

                if (matched != null)
                {
                    inst.CustomData = new CustomInstructionData { Opcode = matched };
                    _context.InstructionMapping[inst.OpCode] = matched;
                }
            }

            foreach (var v in usedVirtuals)
            {
                if (v is OpMove && !_context.InstructionMapping.ContainsKey(Opcode.Move))
                    _context.InstructionMapping[Opcode.Move] = v;
            }

            var virtuals = new List<VOpcode>(usedVirtuals);

            if (settings.DynamicOpcodeStructure)
            {
                virtuals.AddRange(new DynamicOpcodeStructureGenerator()
                    .GenerateDynamicOpcodeStructure(allInstructions, _context.HeadChunk, settings));
            }

            var polymorphicPairs = new List<(OpPolymorphic poly, Instruction inst)>();
            foreach (var inst in allInstructions)
            {
                if (inst.CustomData?.Opcode == null)
                    continue;

                if (inst.Untouched ||
                    inst.HasObfuscation ||
                    inst == _context.HeadChunk.GateSwitchInstruction ||
                    inst.InstructionType == InstructionType.Data ||
                    inst.OpCode is Opcode.Closure or Opcode.SetList or Opcode.Replay or Opcode.ReplayJmp or Opcode.Dynamic)
                    continue;

                if (RandomNumberGenerator.GetInt32(0, 2) != 0)
                    continue;

                var clonedTarget = (VOpcode)Activator.CreateInstance(inst.CustomData.Opcode.GetType())!;
                virtuals.Add(clonedTarget);
                inst.CustomData.Opcode = clonedTarget;

                var poly = new OpPolymorphic { Owner = inst };
                var pdata = new PolymorphicData
                {
                    Virtual = poly,
                    DontOffsetA = RandomNumberGenerator.GetInt32(0, 2) == 0,
                    DontOffsetB = RandomNumberGenerator.GetInt32(0, 2) == 0,
                    DontOffsetC = RandomNumberGenerator.GetInt32(0, 2) == 0,
                    DontOffsetE = true,
                    DontOffsetF = true,
                    IsASubtract = RandomNumberGenerator.GetInt32(0, 2) == 0,
                    IsBSubtract = RandomNumberGenerator.GetInt32(0, 2) == 0,
                    IsCSubtract = RandomNumberGenerator.GetInt32(0, 2) == 0,
                    OffsetA = RandomNumberGenerator.GetInt32(10, 400),
                    OffsetB = RandomNumberGenerator.GetInt32(10, 400),
                    OffsetC = RandomNumberGenerator.GetInt32(10, 400),
                };

                var sb = new StringBuilder();
                if (!pdata.DontOffsetA)
                    sb.Append($"Col_A[_pc]=Col_A[_pc]{(pdata.IsASubtract ? "-" : "+")}{pdata.OffsetA};");
                if (!pdata.DontOffsetB)
                    sb.Append($"Col_B[_pc]=Col_B[_pc]{(pdata.IsBSubtract ? "-" : "+")}{pdata.OffsetB};");
                if (!pdata.DontOffsetC)
                    sb.Append($"Col_C[_pc]=Col_C[_pc]{(pdata.IsCSubtract ? "-" : "+")}{pdata.OffsetC};");
                sb.Append("Col_Enum[_pc]=POLY_REPLACE_ENUM;InstrPoint=InstrPoint-1;");

                poly.ObfuscatedOverride = sb.ToString();
                inst.HasPolymorphicData = true;
                inst.HasObfuscation = true;
                inst.ObfuscationType = ObfuscationType.Polymorphic;
                inst.PolymorphicData = pdata;

                virtuals.Add(poly);
                polymorphicPairs.Add((poly, inst));
            }

            var decoyTemplates = new List<string>
            {
                "local A=Inst[OP_A];local Offset=(Inst[OP_C]-1)*100;local T=Stk[A];for Idx=1,Inst[OP_B] do T[Offset+Idx]=Stk[A+Idx] end;",
                "local A=Inst[OP_A];local Offset=(Inst[OP_C]-1)*100;local T=Stk[A];local X=Top-A;for Idx=1,X do T[Offset+Idx]=Stk[A+Idx] end;",
                "Stk[Inst[OP_A]]=ClosureFactory(Inst[OP_B]+1,InstrPoint,Enum,nil,nil,UvBase,nil,Env);",
                "local A=Inst[OP_A];Stk[A]=Stk[A](Stk[A+1],Stk[A+2]);",
                "local A=Inst[OP_A];Stk[A]=Stk[A](Unpack(Stk,A+1,Inst[OP_B]));",
                "local A=Inst[OP_A];local R={Stk[A](Stk[A+1])};local E=0;for Idx=A,Inst[OP_C] do E=E+1;Stk[Idx]=R[E];end;",
                "Stk[Inst[OP_A]]=Env[Const[Inst[OP_B]]];",
                "Env[Const[Inst[OP_B]]]=Stk[Inst[OP_A]];",
                "Stk[Inst[OP_A]]=Const[Inst[OP_B]];",
                "Stk[Inst[OP_A]]=Stk[Inst[OP_B]];",
                "Stk[Inst[OP_A]]=Stk[Inst[OP_B]]+Const[Inst[OP_C]];",
                "Stk[Inst[OP_A]]=Stk[Inst[OP_B]]-Stk[Inst[OP_C]];",
                "Stk[Inst[OP_A]]=Stk[Inst[OP_B]]*Const[Inst[OP_C]];",
                "Stk[Inst[OP_A]]=Stk[Inst[OP_B]]/Stk[Inst[OP_C]];",
                "Stk[Inst[OP_A]]=Stk[Inst[OP_B]]%Const[Inst[OP_C]];",
                "Stk[Inst[OP_A]]=Stk[Inst[OP_B]]^Const[Inst[OP_C]];",
                "Stk[Inst[OP_A]]=Stk[Inst[OP_B]][Const[Inst[OP_C]]];",
                "Stk[Inst[OP_A]]=Stk[Inst[OP_B]][Stk[Inst[OP_C]]];",
                "Stk[Inst[OP_B]][Const[Inst[OP_C]]]=Stk[Inst[OP_A]];",
                "Stk[Inst[OP_B]][Stk[Inst[OP_C]]]=Stk[Inst[OP_A]];",
                "if Stk[Inst[OP_A]]==Const[Inst[OP_C]] then InstrPoint=InstrPoint+1;else InstrPoint=Inst[OP_B];end;",
                "if Const[Inst[OP_A]]~=Stk[Inst[OP_C]] then InstrPoint=InstrPoint+1;else InstrPoint=Inst[OP_B];end;",
                "if Stk[Inst[OP_A]]<=Const[Inst[OP_C]] then InstrPoint=InstrPoint+1;else InstrPoint=Inst[OP_B];end;",
                "if Stk[Inst[OP_A]]<Stk[Inst[OP_C]] then InstrPoint=InstrPoint+1;else InstrPoint=Inst[OP_B];end;",
                "if Stk[Inst[OP_A]] then InstrPoint=InstrPoint+1;else InstrPoint=Inst[OP_B];end;",
                "if not Stk[Inst[OP_A]] then InstrPoint=InstrPoint+1;else InstrPoint=Inst[Inst[OP_B];end;",
                "Stk[Inst[OP_A]]=BitXOR(Stk[Inst[OP_B]],Const[Inst[OP_C]]);",
                "Stk[Inst[OP_A]]=BitBAND(Stk[Inst[OP_B]],Stk[Inst[OP_C]]);",
                "Stk[Inst[OP_A]]=BitBOR(Stk[Inst[OP_B]],Const[Inst[OP_C]]);",
                "Stk[Inst[OP_A]]=BitNOT(Stk[Inst[OP_B]]);",
                "Stk[Inst[OP_A]]=BitLSHIFT(Stk[Inst[OP_B]],Inst[OP_C]);",
                "Stk[Inst[OP_A]]=BitRSHIFT(Stk[Inst[OP_B]],Inst[OP_C]);",
                "Stk[Inst[OP_A]]=(not Stk[Inst[OP_B]]);",
                "Stk[Inst[OP_A]]=-Stk[Inst[OP_B]];",
                "Stk[Inst[OP_A]]=#Stk[Inst[OP_B]];",
                "local UV=Upvalues[Inst[OP_B]+UvBase];Stk[Inst[OP_A]]=UV[1][UV[2]];",
                "local UV=Upvalues[Inst[OP_B]+UvBase];UV[1][UV[2]]=Stk[Inst[OP_A]];",
                "Stk[Inst[OP_A]]={};",
                "do return Stk[Inst[OP_A]] end;",
            };

            decoyTemplates[25] = "if not Stk[Inst[OP_A]] then InstrPoint=InstrPoint+1;else InstrPoint=Inst[OP_B];end;";

            int targetTotalVirtuals = Math.Max(virtuals.Count + 24, 195);
            while (virtuals.Count < targetTotalVirtuals)
            {
                string tpl = decoyTemplates[RandomNumberGenerator.GetInt32(decoyTemplates.Count)];
                virtuals.Add(new OpDecoyVirtual(tpl));
            }

            virtuals.Shuffle();
            for (int i = 0; i < virtuals.Count; i++)
                virtuals[i].VIndex = i;

            foreach (var (poly, inst) in polymorphicPairs)
            {
                int targetIdx = inst.CustomData!.Opcode.VIndex;
                poly.ObfuscatedOverride = poly.ObfuscatedOverride.Replace("POLY_REPLACE_ENUM", targetIdx.ToString());
            }

            var opIndices = Enumerable.Range(1, 8).ToList();
            opIndices.Shuffle();
            int opEnum = opIndices[0];
            int opA = opIndices[1];
            int opB = opIndices[2];
            int opC = opIndices[3];
            int opBx = opIndices[4];
            int opE = opIndices[5];
            int opF = opIndices[6];
            int opData = opIndices[7];

            _context.PermMapping = new[] { opEnum, opA, opB, opC, opBx, opE, opF, opData };

            byte[] rawPayload = new Serializer(_context, settings, virtuals).SerializeLChunk(_context.HeadChunk);
            byte[] container = IBPContainer.Pack(rawPayload);
            byte[] rollingCipher = IBPContainer.ApplyRollingCipher(container, _context);
            // ---- KYX watermark: the mark is also key material ----
            // Read side adds KYX_SEED_ADJUST back, so subtracting it here keeps the
            // product runnable; dropping the mark then desynchronises the seed.
            rollingCipher[0] = (byte)((rollingCipher[0] - KYX_SEED_ADJUST) & 0xFF);
            string encodedBytecode = KYX_WATERMARK + Base85.Encode(rollingCipher, 0, true);
            // ---- KYX watermark: long-bracket level 7 -> 3 ----
            // Base85 emits both '=' and ']', so a body containing the closing
            // delimiter would end the literal early.  At level 3 that is about
            // 1e-8 per build; probe for it and raise the level until clear.
            int kyxBracket = 3;
            while (encodedBytecode.Contains("]" + new string('=', kyxBracket) + "]"))
                kyxBracket++;
            encodedBytecode =
                "[" + new string('=', kyxBracket) + "["
                + encodedBytecode
                + "]" + new string('=', kyxBracket) + "]";

            virtuals.Sort((x, y) => x.VIndex.CompareTo(y.VIndex));
            // KYX: build the randomized-comparison plan, then the tree that uses it.
            var dispatchPlan = new DispatchPlan(unchecked((int)_context.BuildSeed));
            int dispatchNode = 0;
            string dispatchTree = BuildDispatchTree(
                virtuals, 0, virtuals.Count - 1, _context, dispatchPlan, ref dispatchNode);
            string dispatchTable = dispatchPlan.EmitTable();

            var opTokenMap = new Dictionary<string, string>(8, StringComparer.Ordinal)
            {
                ["OP_ENUM"] = opEnum.ToString(),
                ["OP_Data"] = opData.ToString(),
                ["OP_Bx"] = opBx.ToString(),
                ["OP_A"] = opA.ToString(),
                ["OP_B"] = opB.ToString(),
                ["OP_C"] = opC.ToString(),
                ["OP_E"] = opE.ToString(),
                ["OP_F"] = opF.ToString()
            };
            dispatchTree = OpTokenRegex.Replace(dispatchTree, m => opTokenMap[m.Value]);

            var tokenMap = new Dictionary<string, string>(24, StringComparer.Ordinal)
            {
                ["__IB1_BYTECODE__"] = encodedBytecode,
                // The table goes outside the loop, the tree inside it.  Building
                // the table per iteration would put the reconstruction on the hot
                // path for no reason.
                ["__IB1_DISPATCH_TREE__"] = dispatchTree,
                ["__IB1_DISPATCH_TABLE__"] = dispatchTable,
                ["__IB1_UNPACK_PATH__"] = "{ " + string.Join(", ", _context.UnpackPath) + " }",
                ["__IB1_TOKEN_PATH__"] = "{ " + string.Join(", ", _context.TokenPath) + " }",
                ["__IB1_BUILD_SEED__"] = _context.BuildSeed.ToString(),
                ["__IB1_LCG_PARAMS__"] = "{ " + string.Join(", ", _context.LcgParams) + " }",
                ["__IB1_WIDE_KIND__"] = _context.WideKind.ToString(),
                ["__IB1_MAIN_SALT__"] = _context.MainSalt.ToString(),
                ["__IB1_MAIN_BASE__"] = _context.MainBase.ToString(),
                ["__IB1_CONST_BOX_MAGIC__"] = ((_context.BuildSeed & 0x1FFFFFFFu) | 0x20000000u).ToString(),
                ["__IB1_FNV_OFFSET__"] = _context.FnvOffset.ToString(),
                ["__IB1_FNV_PRIME__"] = _context.FnvPrime.ToString(),
                ["__IB1_PERM_TABLE__"] = "{ " + string.Join(", ", _context.PermMapping) + " }",
                ["OP_ENUM"] = opTokenMap["OP_ENUM"],
                ["OP_Data"] = opTokenMap["OP_Data"],
                ["OP_Bx"] = opTokenMap["OP_Bx"],
                ["OP_A"] = opTokenMap["OP_A"],
                ["OP_B"] = opTokenMap["OP_B"],
                ["OP_C"] = opTokenMap["OP_C"],
                ["OP_E"] = opTokenMap["OP_E"],
                ["OP_F"] = opTokenMap["OP_F"]
            };

            string template = string.Concat(VMTemplate.HeaderTemplate, VMTemplate.CoreDispatcherTemplate, VMTemplate.ExecutionTailTemplate);
            return TemplateTokenRegex.Replace(template, m => tokenMap[m.Value]);
        }

        private static readonly Regex OpTokenRegex = new(
            @"OP_(?:ENUM|Data|Bx|A|B|C|E|F)",
            RegexOptions.Compiled);

        private static readonly Regex TemplateTokenRegex = new(
            @"__IB1_(?:BYTECODE|DISPATCH_TREE|DISPATCH_TABLE|UNPACK_PATH|TOKEN_PATH|BUILD_SEED|LCG_PARAMS|WIDE_KIND|MAIN_SALT|MAIN_BASE|CONST_BOX_MAGIC|FNV_OFFSET|FNV_PRIME|PERM_TABLE)__|OP_(?:ENUM|Data|Bx|A|B|C|E|F)",
            RegexOptions.Compiled);

        private sealed class OpDecoyVirtual : VOpcode
        {
            public override string OverrideString { get; set; }

            public OpDecoyVirtual(string overrideString) =>
                OverrideString = overrideString;

            public override bool IsInstruction(Instruction instruction) => false;

            public override string GetObfuscated(ObfuscationContext context) => OverrideString;
        }
    }
}
