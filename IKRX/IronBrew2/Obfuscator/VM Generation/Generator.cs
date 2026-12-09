using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Reflection.Emit;
using System.Text;
using IronBrew2.Bytecode_Library.Bytecode;
using IronBrew2.Bytecode_Library.IR;
using IronBrew2.Extensions;
using IronBrew2.Obfuscator.Opcodes;

namespace IronBrew2.Obfuscator.VM_Generation
{
	public class Generator
	{
		private ObfuscationContext _context;
		
		public Generator(ObfuscationContext context) =>
			_context = context;

		public bool IsUsed(Chunk chunk, VOpcode virt)
		{
			bool isUsed = false;
			foreach (Instruction ins in chunk.Instructions)
				if (virt.IsInstruction(ins))
				{
					if (!_context.InstructionMapping.ContainsKey(ins.OpCode))
						_context.InstructionMapping.Add(ins.OpCode, virt);

					ins.CustomData = new CustomInstructionData {Opcode = virt};
					isUsed = true;
				}

			foreach (Chunk sChunk in chunk.Functions)
				isUsed |= IsUsed(sChunk, virt);

			return isUsed;
		}

		public static List<int> Compress(byte[] uncompressed)
		{
			// build the dictionary
			Dictionary<string, int> dictionary = new Dictionary<string, int>();
			for (int i = 0; i < 256; i++)
				dictionary.Add(((char)i).ToString(), i);
 
			string    w          = string.Empty;
			List<int> compressed = new List<int>();
 
			foreach (byte b in uncompressed)
			{
				string wc = w + (char)b;
				if (dictionary.ContainsKey(wc))
					w = wc;
				
				else
				{
					// write w to output
					compressed.Add(dictionary[w]);
					// wc is a new sequence; add it to the dictionary
					dictionary.Add(wc, dictionary.Count);
					w = ((char) b).ToString();
				}
			}
 
			// write remaining output if necessary
			if (!string.IsNullOrEmpty(w))
				compressed.Add(dictionary[w]);
 
			return compressed;
		}

		// payload 的文本编码：真·base85（4 字节 -> 5 字符）。
		// 字母表**不落盘**：解码端运行时用 Park–Miller LCG 对「可打印 ASCII 去掉
		// ' " \\ ? [ ] 和空白」这 88 个字符做 Fisher–Yates 洗牌，取前 85 个。
		// 洗牌种子由固定水印 "IKRX" 派生，所以两边算出来的是同一张表。
		// 取值时整体 +1 偏移（0 号位从字母表第 2 个字符开始），解码端按同一张表反查。
		public const string AlphabetSeedText = "IKRX";
		private const string SeedTailChars = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
		private const int SeedTailLength = 4;
		// payload 开头的水印长度：固定 "IKRX" + 随机尾巴，解码端按这个长度切
		public static readonly int SeedLength = AlphabetSeedText.Length + SeedTailLength;
		private static readonly ulong[] Pow85 = { 52200625, 614125, 7225, 85, 1 };

		private static long NextRandom(long s)
		{
			long hi = s / 127773;
			long lo = s - hi * 127773;
			s = 16807 * lo - 2836 * hi;
			if (s < 0) s += 2147483647;
			return s;
		}

		private static string MakeSeed()
		{
			Random r = new Random();
			StringBuilder sb = new StringBuilder(SeedLength);
			sb.Append(AlphabetSeedText);
			for (int i = 0; i < SeedTailLength; i++)
				sb.Append(SeedTailChars[r.Next(SeedTailChars.Length)]);
			return sb.ToString();
		}

		private static string BuildAlphabet(string seedText)
		{
			List<char> pool = new List<char>(88);
			for (char c = (char)33; c <= (char)126; c++)
			{
				if (c == '\'' || c == '"' || c == '\\' || c == '?' || c == '[' || c == ']') continue;
				pool.Add(c);
			}

			long s = 0;
			foreach (char c in seedText) s = (s * 31 + c) % 2147483647;
			if (s == 0) s = 1;

			for (int i = pool.Count - 1; i > 0; i--)
			{
				s = NextRandom(s);
				int j = (int)(s % (i + 1));
				char tmp = pool[i]; pool[i] = pool[j]; pool[j] = tmp;
			}

			return new string(pool.Take(85).ToArray());
		}

		// 水印字符：ɯ（U+026F，UTF-8 = C9 AF，2 字节）。编码时插进 payload 的一个随机位置，
		// 写盘时显示成六个问号 ??????，解码前再换回来（水印本身不是数据，换回来之后按 #W 摘掉）。
		// 生成端直接写字节值：Latin-1 写盘装不下 ɯ，而 Lua 源码里的 \201\175 这类转义
		// 过一遍 darklua 会被改成 Luau 的 \u{26f}（Lua 5.1 不认，会变成字面量），
		// 所以用 Char(201)..Char(175) 在运行时拼出来，darklua 不会去折叠它。
		public const string PayloadWatermark = "\u026F";
		public const int PayloadWatermarkByte1 = 201;   // C9
		public const int PayloadWatermarkByte2 = 175;   // AF

		// 故意写得绕一点：两个闭包转一道手，字面量里连 201/175 都不挨在一起，
		// 运行时 mm() 才把 2 字节的 ɯ 拼出来。darklua 不会折叠函数调用，这段原样保留。
		public static readonly string PayloadWatermarkDefs =
			"local m=function(...)return " + PayloadWatermarkByte1 + "," + PayloadWatermarkByte2 + " end;" +
			"local mm=function(_)local mmm=string.char(m())return mmm end;";
		public const string PayloadWatermarkLua = "mm()";
		public const string PayloadMask = "??????";

		// 最后一次生成的 payload（Program.cs 用它定位要换成长括号的那段字面量）
		public static string LastPayload;

		// 本轮种子（GenerateVM 先定下来，常量池加密和 base85 都用它）
		private static string SeedOverride;


		public static string CompressedToString(List<int> compressed)
		{
			// LZW 码 -> 字节流：每码写成「1 字节有效长度 + 大端有效字节」
			List<byte> raw = new List<byte>(compressed.Count * 3);
			foreach (int code in compressed)
			{
				int v = code, n = 1;
				while (v >= 256) { v >>= 8; n++; }
				raw.Add((byte)n);
				for (int k = n - 1; k >= 0; k--)
					raw.Add((byte)((code >> (8 * k)) & 0xFF));
			}

			// 头上 4 字节放大端长度，尾部补 0 到 4 的倍数（解码端按长度截掉）
			List<byte> data = new List<byte>(raw.Count + 7);
			int len = raw.Count;
			data.Add((byte)(len >> 24));
			data.Add((byte)((len >> 16) & 0xFF));
			data.Add((byte)((len >> 8) & 0xFF));
			data.Add((byte)(len & 0xFF));
			data.AddRange(raw);
			while (data.Count % 4 != 0) data.Add(0);

			// 真·base85：4 字节 -> 5 个字符（高位在前）
			string seed = SeedOverride ?? MakeSeed();
			string alphabet = BuildAlphabet(seed);

			StringBuilder sb = new StringBuilder(data.Count / 4 * 5);
			for (int i = 0; i < data.Count; i += 4)
			{
				ulong val = ((ulong)data[i] << 24) | ((ulong)data[i + 1] << 16)
				          | ((ulong)data[i + 2] << 8) | data[i + 3];
				for (int k = 0; k < 5; k++)
				{
					ulong d = val / Pow85[k];
					val -= d * Pow85[k];
					sb.Append(alphabet[(int)((d + 1) % 85)]);
				}
			}

			string payload = sb.ToString();
			Random rnd = new Random();
			int pos = payload.Length / 4 + rnd.Next(Math.Max(1, payload.Length / 2));
			payload = payload.Substring(0, pos) + PayloadMask + payload.Substring(pos);

			// 开头固定挂一个 IKRX 水印：解码端把它切下来当种子，用来重建 base85 字母表
			// 记下来：Program.cs 要在 darklua 之后把这段字符串改用 [=[ ... ]=] 长括号包裹
			LastPayload = seed + payload;
			return LastPayload;
		}

		public List<OpMutated> GenerateMutations(List<VOpcode> opcodes)
		{
			Random r = new Random();
			List<OpMutated> mutated = new List<OpMutated>();

			foreach (VOpcode opc in opcodes)
			{
				if (opc is OpSuperOperator)
					continue;

				for (int i = 0; i < r.Next(35, 50); i++)
				{
					OpMutated mut = new OpMutated();

					// Registers 等指令真正折叠到它身上时，在 SerializeLChunk 里按类型再分配
					mut.Mutated = opc;
						
					mutated.Add(mut);
				}
			}

			mutated.Shuffle();
			return mutated;
		}

		public void FoldMutations(List<OpMutated> mutations, HashSet<OpMutated> used, Chunk chunk)
		{
			bool[] skip = new bool[chunk.Instructions.Count + 1];
			
			for (int i = 0; i < chunk.Instructions.Count; i++)
			{
				Instruction opc = chunk.Instructions[i];

				switch (opc.OpCode)
				{
					case Opcode.Closure:
						for (int j = 1; j <= ((Chunk) opc.RefOperands[0]).UpvalueCount; j++)
							skip[i + j] = true;

						break;
				}
			}
			
			for (int i = 0; i < chunk.Instructions.Count; i++)
			{
				if (skip[i])
					continue;
				
				Instruction opc = chunk.Instructions[i];
				CustomInstructionData data = opc.CustomData;

				// 同一语义的多个变异副本随机分给不同位置的指令：
				// 一个 handler 的语义会散在好几个 ID 上，字段次序也各不相同
				if (data.WrittenOpcode != null)
					continue;

				List<OpMutated> cands = mutations.Where(m => data.Opcode == m.Mutated).ToList();
				if (cands.Count == 0)
					continue;

				OpMutated pick = cands[Random.Shared.Next(cands.Count)];
				if (!used.Contains(pick))
					used.Add(pick);

				data.Opcode = pick;
			}
			
			foreach (Chunk _c in chunk.Functions)
				FoldMutations(mutations, used, _c);
		}

		public List<OpSuperOperator> GenerateSuperOperators(Chunk chunk, int maxSize, int minSize = 5)
		{
			List<OpSuperOperator> results = new List<OpSuperOperator>();
			Random                r       = new Random();

			bool[] skip = new bool[chunk.Instructions.Count + 1];

			for (int i = 0; i < chunk.Instructions.Count - 1; i++)
			{
				switch (chunk.Instructions[i].OpCode)
				{
					case Opcode.Closure:
					{
						skip[i] = true;
						for (int j = 0; j < ((Chunk) chunk.Instructions[i].RefOperands[0]).UpvalueCount; j++)
							skip[i + j + 1] = true;
							
						break;
					}

					case Opcode.Eq:
					case Opcode.Lt:
					case Opcode.Le:
					case Opcode.Test:
					case Opcode.TestSet:
					case Opcode.TForLoop:
					case Opcode.SetList:
					case Opcode.LoadBool when chunk.Instructions[i].C != 0:
						skip[i + 1] = true;
						break;

					case Opcode.ForLoop:
					case Opcode.ForPrep:
					case Opcode.Jmp:
						chunk.Instructions[i].UpdateRegisters();
						
						skip[i + 1] = true;
						skip[i + chunk.Instructions[i].B + 1] = true;
						break;
				}
				
				if (chunk.Instructions[i].CustomData.WrittenOpcode is OpSuperOperator su && su.SubOpcodes != null)
					for (int j = 0; j < su.SubOpcodes.Length; j++)
						skip[i + j] = true;
			}
			
			int c = 0;
			while (c < chunk.Instructions.Count)
			{
				int targetCount = maxSize;
				OpSuperOperator superOperator = new OpSuperOperator {SubOpcodes = new VOpcode[targetCount]};

				bool d     = true;
				int cutoff = targetCount;

				for (int j = 0; j < targetCount; j++)
					if (c + j > chunk.Instructions.Count - 1 || skip[c + j])
					{
						cutoff = j; 
						d = false;
						break;
					}

				if (!d)
				{
					if (cutoff < minSize)
					{
						c += cutoff + 1;	
						continue;
					}
						
					targetCount = cutoff;	
					superOperator = new OpSuperOperator {SubOpcodes = new VOpcode[targetCount]};
				}
				
				for (int j = 0; j < targetCount; j++)
					superOperator.SubOpcodes[j] =
						chunk.Instructions[c + j].CustomData.Opcode;

				results.Add(superOperator);
				c += targetCount + 1;
			}

			foreach (var _c in chunk.Functions)
				results.AddRange(GenerateSuperOperators(_c, maxSize));
			
			return results;
		}

		public void FoldAdditionalSuperOperators(Chunk chunk, List<OpSuperOperator> operators, ref int folded)
		{
			bool[] skip = new bool[chunk.Instructions.Count + 1];
			for (int i = 0; i < chunk.Instructions.Count - 1; i++)
			{
				switch (chunk.Instructions[i].OpCode)
				{
					case Opcode.Closure:
					{
						skip[i] = true;
						for (int j = 0; j < ((Chunk) chunk.Instructions[i].RefOperands[0]).UpvalueCount; j++)
							skip[i + j + 1] = true;
							
						break;
					}

					case Opcode.Eq:
					case Opcode.Lt:
					case Opcode.Le:
					case Opcode.Test:
					case Opcode.TestSet:
					case Opcode.TForLoop:
					case Opcode.SetList:
					case Opcode.LoadBool when chunk.Instructions[i].C != 0:
						skip[i + 1] = true;
						break;

					case Opcode.ForLoop:
					case Opcode.ForPrep:
					case Opcode.Jmp:
						chunk.Instructions[i].UpdateRegisters();
						skip[i + 1] = true;
						skip[i + chunk.Instructions[i].B + 1] = true;
						break;
				}
				
				if (chunk.Instructions[i].CustomData.WrittenOpcode is OpSuperOperator su && su.SubOpcodes != null)
					for (int j = 0; j < su.SubOpcodes.Length; j++)
						skip[i + j] = true;
			}
			
			int c = 0;
			while (c < chunk.Instructions.Count)
			{
				if (skip[c])
				{
					c++;
					continue;
				}

				bool used = false;

				foreach (OpSuperOperator op in operators)
				{
					int targetCount = op.SubOpcodes.Length;
					bool cu = true;
					for (int j = 0; j < targetCount; j++)
					{
						if (c + j > chunk.Instructions.Count - 1 || skip[c + j])
						{
							cu = false;
							break;
						}
					}

					if (!cu)
						continue;


					List<Instruction> taken = chunk.Instructions.Skip(c).Take(targetCount).ToList();
					if (op.IsInstruction(taken))
					{
						for (int j = 0; j < targetCount; j++)
						{
							skip[c + j] = true;
							chunk.Instructions[c + j].CustomData.WrittenOpcode = new OpSuperOperator {VIndex = 0};
							// 组里第 2 条以后的 opcode 字段永远不会被单独派发，
							// 写成随机噪声，这样「同一组」在流里不再是连着的相同 ID
							if (j > 0)
								chunk.Instructions[c + j].CustomData.Decoy = true;
						}

						chunk.Instructions[c].CustomData.WrittenOpcode = op;

						used = true;
						break;
					}
				}

				if (!used)
					c++;
				else
					folded++;
			}

			foreach (var _c in chunk.Functions)
				FoldAdditionalSuperOperators(_c, operators, ref folded);
		}
		

		// VM 模板里出现过的所有标识符
		static HashSet<string> VmIdentifiers()
		{
			HashSet<string> set = new HashSet<string>();
			string all = VMStrings.VMP1 + VMStrings.VMP2 + VMStrings.VMP2_LI + VMStrings.VMP3 + VMStrings.VMP3_LI
			           + "Enum Inst Stk Instr InstrPoint Proto Params Top Vararg Args PCount Lupvals Chunk";

			foreach (System.Text.RegularExpressions.Match m in System.Text.RegularExpressions.Regex.Matches(all, "[A-Za-z_][A-Za-z0-9_]*"))
				set.Add(m.Value);

			return set;
		}

		// Lua 关键字不能当变量名（2 个字母的就有 in / do / if / or）
		static readonly HashSet<string> LuaKeywords = new HashSet<string>
		{
			"and", "break", "do", "else", "elseif", "end", "false", "for", "function", "if", "in",
			"local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while"
		};

		// 取一个 1~2 个字母、且模板里没出现过的名字。
		// opcode handler 的 Lua 片段里用的多是单字母/短名，所以这里只用
		// 「不太可能撞上的两字母」组合，避开单字母。
		static string FreshName(HashSet<string> taken)
		{
			const string First = "qjvxzwqyjvxzw";
			const string Rest = "abcdefghijklmnopqrstuvwxyz";
			Random rr = new Random();

			for (int i = 0; i < 4000; i++)
			{
				string n = First.Substring(rr.Next(First.Length), 1) + Rest.Substring(rr.Next(Rest.Length), 1);

				if (!LuaKeywords.Contains(n) && taken.Add(n)) return n;
			}

			return "qz";
		}

		public string GenerateVM(ObfuscationSettings settings)
		{
			Random r = new Random();

			// 分派树条件用的「垃圾」符号：函数表 + 调用参数 + 数字，声明在 VM 开头。
			// 名字只用 1~2 个字母，且避开 VM 模板里已有的标识符。
			HashSet<string> vmNames = VmIdentifiers();
			string jt = FreshName(vmNames), ju = FreshName(vmNames), jn = FreshName(vmNames);
			// 分派树里的阈值不再写字面量，改从「解码后的 payload 字节」里算出来：
			// 静态折叠器必须先跑完整个反序列化才知道每个阈值是多少
			string tb = FreshName(vmNames);
			List<string> tbEntries = new List<string>();

			// handler 塑形用的两张表：q 是只读的运行时值（门控条件、草稿槽的键），
			// sp 是只写不读的草稿区
			string qn = FreshName(vmNames), spn = FreshName(vmNames);
			string ccn = FreshName(vmNames), czn = FreshName(vmNames), cyn = FreshName(vmNames);
			List<string> qEntries = new List<string>();
			HandlerShader shader;
			MicroCode micro;
			string jk0 = "0x" + r.Next(2, 0x40).ToString("X2");
			string jk1 = "0x" + r.Next(2, 0x40).ToString("X2");
			string jk2 = "0x" + r.Next(2, 0x40).ToString("X2");
			string jv1 = "0x" + r.Next(2, 0x3FF).ToString("X");
			string jv2 = "0x" + r.Next(2, 0x3FF).ToString("X");


			List<VOpcode> virtuals = Assembly.GetExecutingAssembly().GetTypes()
			                                 .Where(t => t.IsSubclassOf(typeof(VOpcode)))
			                                 .Select(Activator.CreateInstance)
			                                 .Cast<VOpcode>()
			                                 .Where(t => IsUsed(_context.HeadChunk, t))
			                                 .ToList();

			
			if (settings.Mutate)
			{
				List<OpMutated> muts = GenerateMutations(virtuals).Take(settings.MaxMutations).ToList();
				
				Console.WriteLine("Created " + muts.Count + " mutations.");
				
				HashSet<OpMutated> used = new HashSet<OpMutated>();
				FoldMutations(muts, used, _context.HeadChunk);
				
				Console.WriteLine("Used " + used.Count + " mutations.");
				
				virtuals.AddRange(used);
			}
			
			if (settings.SuperOperators)
			{
				int folded = 0;
				
				var megaOperators = GenerateSuperOperators(_context.HeadChunk, 80, 60).OrderBy(t => r.Next())
					.Take(settings.MaxMegaSuperOperators).ToList();
				
				Console.WriteLine("Created " + megaOperators.Count + " mega super operators.");
				
				// super operator 是把子指令的 handler 直接拼在一起的，指令流里存的是
				// super operator 自己的操作数，所以子指令不能做寄存器置换
				foreach (OpSuperOperator so in megaOperators)
					foreach (VOpcode sub in so.SubOpcodes)
						sub.NoPermute = true;

				virtuals.AddRange(megaOperators);
				
				FoldAdditionalSuperOperators(_context.HeadChunk, megaOperators, ref folded);
				
				var miniOperators = GenerateSuperOperators(_context.HeadChunk, 10).OrderBy(t => r.Next())
					.Take(settings.MaxMiniSuperOperators).ToList();
				
				Console.WriteLine("Created " + miniOperators.Count + " mini super operators.");
				
				foreach (OpSuperOperator so in miniOperators)
					foreach (VOpcode sub in so.SubOpcodes)
						sub.NoPermute = true;

				virtuals.AddRange(miniOperators);
				
				FoldAdditionalSuperOperators(_context.HeadChunk, miniOperators, ref folded);
				
				Console.WriteLine("Folded " + folded + " instructions into super operators.");
			}
			
			virtuals.Shuffle();
			
			for (int i = 0; i < virtuals.Count; i++)
				virtuals[i].VIndex = i;

			// 随机、不重复的 16 位 ID：指令流里不再出现 0..N-1 这种连续编号
			List<int> idPool = Enumerable.Range(0, 65536).OrderBy(o => r.Next()).Take(virtuals.Count).ToList();
			_context.OpcodeIds = new int[virtuals.Count];
			for (int i = 0; i < virtuals.Count; i++)
				_context.OpcodeIds[i] = idPool[i];

			// 先定下本轮种子：常量池流加密的初始状态由它派生，序列化时就要用
			// 状态号置换：state=(id*mul+add)%65536，mul 取奇数保证双射
			_context.StateMul = r.Next(0, 32768) * 2 + 1;
			_context.StateAdd = r.Next(0, 65536);
			_context.PosMul   = r.Next(0, 32768) * 2 + 1;
			_context.PosAdd   = r.Next(0, 65536);

			_context.PaySeed = SeedOverride = MakeSeed();

			string vm = "";

			byte[] bs = new Serializer(_context, settings).SerializeLChunk(_context.HeadChunk);

			// q 表：每条从 payload 里随机取 2 字节再加一个补偿常数，
			// 运行时才知道值，静态看只是一串字节下标
			for (int i = 0; i < 24; i++)
			{
				// 下标是 Lua 的 1 基：必须保证 [off0, off0+1] 落在 ByteString 里，
				// 否则 Byte() 返回 nil、整张表当场算崩（0 号位在 Lua 里也是 nil）
				int lim0 = Math.Max(2, bs.Length - 2);
				int off0 = r.Next(1, lim0);
				int k0 = r.Next(1, 65536);
				qEntries.Add("(Byte(ByteString,0x" + off0.ToString("X") + ")*0x100+Byte(ByteString,0x"
					+ (off0 + 1).ToString("X") + ")+0x" + k0.ToString("X") + ")%0x10000");
			}

			shader = new HandlerShader(r, qn, spn);
			micro = new MicroCode(r, ccn, czn, cyn);
			
			vm += @"
local Byte         = string.byte;
local Char         = string.char;
local Sub          = string.sub;
local Concat       = table.concat;
local Insert       = table.insert;
local LDExp        = math.ldexp;
local GetFEnv      = getfenv or function() return _ENV end;
local Setmetatable = setmetatable;
local Select       = select;

local Unpack = unpack or table.unpack;
local ToNumber = tonumber;";

			// 分派树条件里用的「垃圾」符号表，放在最外层，后面的解释器按上值引用
			vm += JunkDecl();

			if (settings.BytecodeCompress)
			{
				vm += PayloadWatermarkDefs
					+ "local function decompress(b)local S=Sub(b,1," + SeedLength + ")b=Sub(b," + (SeedLength + 1) + ");"
					+ "local P={}for c=33,126 do if c~=34 and c~=39 and c~=63 and c~=91 and c~=92 and c~=93 then P[#P+1]=Char(c)end end;"
					+ "local s=0 for k=1,#S do s=(s*31+Byte(S,k))%2147483647 end if s==0 then s=1 end;"
					+ "local function nx()local hh=math.floor(s/127773)local ll=s-hh*127773 s=16807*ll-2836*hh if s<0 then s=s+2147483647 end return s end;"
					+ "for i=#P,2,-1 do local j=nx()%(i)+1 local t=P[i] P[i]=P[j] P[j]=t end;"
					+ "local A=Concat(P,'',1,85)local V={}for h=0,84 do local x=(h+1)%85 V[Sub(A,x+1,x+1)]=h end;"
					+ "local W=" + PayloadWatermarkLua + " local p=string.find(b,'" + PayloadMask + "',1,true)"
					+ "if p then b=Sub(b,1,p-1)..W..Sub(b,p+6)b=Sub(b,1,p-1)..Sub(b,p+#W)end;"
					+ "local t={}local i=1;while i<=#b do local v=0;for h=i,i+4 do v=v*85+V[Sub(b,h,h)]end;i=i+5;"
					+ "t[#t+1]=Char(math.floor(v/16777216)%256)t[#t+1]=Char(math.floor(v/65536)%256)"
					+ "t[#t+1]=Char(math.floor(v/256)%256)t[#t+1]=Char(v%256)end;"
					+ "local q=Concat(t);local L=Byte(q,1)*16777216+Byte(q,2)*65536+Byte(q,3)*256+Byte(q,4);q=Sub(q,5,L+4);"
					+ "local c,d,e='','',{}local f=256;local g={}for h=0,f-1 do g[h]=Char(h)end;i=1;"
					+ "local function k()local l=Byte(q,i)i=i+1;local m=0;for h=i,i+l-1 do m=m*256+Byte(q,h)end i=i+l;return m end;"
					+ "c=Char(k())e[1]=c;while i<#q do local n=k()if g[n]then d=g[n]else d=c..Sub(c, 1,1)end;g[f]=c..Sub(d, 1,1)"
					+ "e[#e+1],c,f=d,d,f+1 end;return Concat(e),S end;";
				vm += "local ByteString,PaySeed=decompress('" + CompressedToString(Compress(bs)) + "');\n";
			}
			else
			{
				vm += "ByteString='";

				StringBuilder sb = new StringBuilder();
				foreach (byte b in bs)
				{
					sb.Append('\\');
					sb.Append(b);
				}

				vm += sb + "';\nlocal PaySeed='" + _context.PaySeed + "';\n";
			}

			int maxConstants = 0;

			void ComputeConstants(Chunk c)
			{
				if (c.Constants.Count > maxConstants)
					maxConstants = c.Constants.Count;
				
				foreach (Chunk _c in c.Functions)
					ComputeConstants(_c);
			}
			
			ComputeConstants(_context.HeadChunk);

			vm += VMStrings.VMP1
				.Replace("XOR_KEY", _context.PrimaryXorKey.ToString())
				.Replace("CONST_BOOL", _context.ConstantMapping[1].ToString())
				.Replace("CONST_FLOAT", _context.ConstantMapping[2].ToString())
				.Replace("CONST_STRING", _context.ConstantMapping[3].ToString());
			
			for (int i = 0; i < (int) ChunkStep.StepCount; i++)
			{
				switch (_context.ChunkSteps[i])
				{
					case ChunkStep.ParameterCount:
						vm += "Chunk[3] = gBits8();";
						break;
					case ChunkStep.Instructions:
						vm +=
							$@"for Idx=1,gBits32() do
	local D=gBits8();
	if (gBit(D,1,1)==0) then
		local Or=ORD[gBit(D,4,6)%6+1];
		local I={{gBits16(),nil,nil,nil}};
		I[1]=(I[1]-((Idx*STATE_PM+STATE_PA)%65536))%65536;
		local t=gBit(D,2,3);
		local u=gBit(D,4,4);
		local N,w,q,y,s,z;
		if (t==0) then
			for N=1,3 do w=gBits16() q=w%2 y=(w-q)/2 if q>0 then y=Consts[y] end I[Or[N]]=y end
		elseif (t<3) then
			for N=1,2 do
				if ((u==0)==(N==1)) then s=2 else s=3 end
				if (s==2) then z=gBits16() else z=gBits32() end
				q=z%2 y=(z-q)/2
				if q>0 then y=Consts[y] end
				if ((t==2) and (s==3)) then y=y-65536 end
				I[s]=y
			end
		else
			for N=1,3 do s=Or[N]
				if (s==3) then z=gBits32() else z=gBits16() end
				q=z%2 y=(z-q)/2
				if q>0 then y=Consts[y] end
				if (s==3) then y=y-65536 end
				I[s]=y
			end
		end
		Instrs[Idx]=I;
	end
end;";
						break;
					case ChunkStep.JumpTable:
						vm += "for Idx=1,gBits32() do local q=gBits16() local y=BitXOR(gBits32(),q) JG[q]=y end;";
						break;
					case ChunkStep.Functions:
						vm += "for Idx=1,gBits32() do Functions[Idx-1]=Deserialize();end;";
						break;
					case ChunkStep.LineInfo:
						if (settings.PreserveLineInfo)
							vm += "for Idx=1,gBits32() do Lines[Idx]=gBits32();end;";
						break;
				}
			}

			vm += "return Chunk;end;";
			vm += "\u0007TB\u0007";
			vm += settings.PreserveLineInfo ? VMStrings.VMP2_LI : VMStrings.VMP2;

			int maxFunc = 0;

			void ComputeFuncs(Chunk c)
			{
				if (c.Functions.Count > maxFunc)
					maxFunc = c.Functions.Count;
				
				foreach (Chunk _c in c.Functions)
					ComputeFuncs(_c);
			}
			
			ComputeFuncs(_context.HeadChunk);

			int maxInstrs = 0;

			void ComputeInstrs(Chunk c)
			{
				if (c.Instructions.Count > maxInstrs)
					maxInstrs = c.Instructions.Count;
				
				foreach (Chunk _c in c.Functions)
					ComputeInstrs(_c);
			}
			
			ComputeInstrs(_context.HeadChunk);
			
			// 死叶子预算：整棵树的假分支总数上限，防止产物无节制膨胀
			int deadBudget = 16;

			// handler 一律先编译成微码（语义只剩解释器里那一条），编译不了才回落：
			// 结构体 handler -> 闭包表；带 return 的怪东西 -> 上一轮的塑形
			string Handler(int idx, bool shape = true)
			{
				string body = virtuals[idx].GetObfuscated(_context);
				string microCode = micro.Emit(body);
				if (Environment.GetEnvironmentVariable("IKRX_DUMP_MICRO") != null)
					Console.WriteLine("[mch] " + virtuals[idx].GetType().Name + " : " + micro.Path);
				if (microCode != null)
					return microCode;

				return shape ? shader.Shape(body) : body;
			}

			// 阈值表：每条从 payload 里随机位置取 2 字节，加一个补偿常数，
			// 运行时正好等于要的比较值；静态看只有一堆字节下标和十六进制数
			string TH(int v)
			{
				int lim = Math.Max(4, bs.Length - 2);
				int off = r.Next(1, lim);
				int raw = bs[off - 1] * 256 + bs[off];
				int k = ((v - raw) % 65536 + 65536) % 65536;
				tbEntries.Add("(Byte(ByteString,0x" + off.ToString("X") + ")*0x100+Byte(ByteString,0x"
					+ (off + 1).ToString("X") + ")+0x" + k.ToString("X") + ")%0x10000");
				return tb + "[" + tbEntries.Count + "]";
			}

			// 常量一律用十六进制写：大小写、位宽、前导零随机，不出现任何加减乘除
			string Num(int v)
			{
				switch (r.Next(8))
				{
					case 0: return "0x" + v.ToString("X");
					case 1: return "0x" + v.ToString("X4");
					case 2: return "0x00" + v.ToString("X4");
					case 3: return "0x" + v.ToString("X6");
					case 4: return "0x" + v.ToString("x");
					case 5: return "0x000" + v.ToString("X4");
					case 6: return v.ToString();
					default: return "0x" + v.ToString("X");
				}
			}

			// 一对不同的随机常量（A > B），代替固定的 0x1 / 0x0，
			// and/or 取值后再比，既等价又看不出套路
			void Pair(out int hi, out int lo)
			{
				hi = r.Next(1, 65536);
				do { lo = r.Next(1, 65536); } while (lo == hi);
				if (lo > hi) { int tmp = hi; hi = lo; lo = tmp; }
			}

			string JunkDecl() =>
				"local " + jt + "={[" + jk0 + "]={[" + jk1 + "]=function(_)return " + jv1
				+ " end,[" + jk2 + "]=function(_)return " + jv2 + " end}};"
				+ "local " + ju + "=0x" + r.Next(2, 0x3FF).ToString("X") + ";"
				+ "local " + jn + "=0x0;\n";

			string P(string s) => "(" + s + ")";

			string JCall() => jt + "[" + jk0 + "][" + (r.Next(2) == 0 ? jk1 : jk2) + "](" + ju + ")";

			string Sel(string core, string a, string b) => P(P(core) + " and " + a + " or " + b);

			// 恒等于 0 的乱码（一半带函数表调用）
			string Zsoup()
			{
				int c = r.Next(2, 0x3FF);
				string C = Num(c);

				switch (r.Next(4))
				{
					case 0: return P(P(C + "-" + C) + "-" + C + "+" + C);
					case 1: return P("select(0x1," + C + ")-" + C + "-" + jn);
					case 2: return P(P(JCall() + "-" + C + ">=" + C + " and " + C + " or " + C) + "-" + C);
					default: return P(P(JCall() + " and " + C + " or " + C) + "-" + C + "-" + jn);
				}
			}

			// 把「真布尔式」包成一大坨等价乱码
			string Decide(string core)
			{
				int a = r.Next(2, 0x3FF), b;
				do { b = r.Next(2, 0x3FF); } while (b == a);
				if (b > a) { int tt = a; a = b; b = tt; }
				string A = Num(a), B = Num(b), D = Num(a - b);
				// core 本身可能是 `a and b or c` 这种低优先级结构，必须整体加括号再拼
				string sel = Sel(core, A, B);

				switch (r.Next(8))
				{
					case 0: return P(sel + "==" + A);
					case 1: return P(sel + "-" + B + "==" + D);
					case 2: return P(sel + "-" + B + "+" + Zsoup() + "==" + D);
					case 3: return P("math.max(" + sel + "," + B + ")+" + Zsoup() + "==" + A);
					case 4: return P(Sel(core, P(A + "+" + Zsoup()), P(B + "+" + Zsoup())) + "==" + A);
					case 5: return P(Zsoup() + "+" + sel + "-" + B + "==" + D);
					case 6: return P(sel + "-" + B + "-" + jn + "-" + jn + "+" + jn + "==" + D);
					default: return P(sel + "-" + B + "==" + D + "+" + Zsoup());
				}
			}

			// 恒假条件：和真条件同一套外形（十六进制、and/or 取值、math、not），
			// 但互斥比较、max<min、恒假子式这些性质决定了它永远不成立；
			// 全程不用加减乘除。
			string Impossible() => Decide(ImpossibleCore());

			string ImpossibleCore()
			{
				int a = r.Next(0, 65536);
				string A = TH(a);
				Pair(out int hi, out int lo);
				string h = Num(hi), l = Num(lo), h2 = Num(hi);

				switch (r.Next(8))
				{
					case 0: return $"((Enum<{A}) and ({A}<Enum))";
					case 1: return $"not ((Enum<={A}) or ({A}<=Enum))";
					case 2: return $"((Enum>{A}) and (Enum<={A}))";
					case 3: return $"((Enum~=Enum) and {h} or {l})>{h2}";
					case 4: return $"(Enum~=Enum) and (Enum<={A})";
					case 5: return $"math.max(Enum,{A})<math.min(Enum,{A})";
					case 6: return $"((Enum<={A})==((Enum>{A}) and {h} or {l}))";
					default: return $"((Enum=={A}) and (Enum~={A}))";
				}
			}

			string Cond(string op, int threshold) => Decide(RawCond(op, threshold));

			// 真条件核心：等价于 Enum<=T / Enum>T / Enum==T
			string RawCond(string op, int threshold)
			{
				string t1 = TH(threshold);
				string t2 = t1, t3 = t1;
				Pair(out int hi, out int lo);
				string a = Num(hi), a2 = Num(hi), b = Num(lo), b2 = Num(lo);

				if (op == "<=")
				{
					switch (r.Next(11))
					{
						case 0: return $"((Enum<={t1}) and {a} or {b})=={a2}";
						case 1: return $"((not (Enum<={t1})) and {a} or {b})<{a2}";
						case 2: return $"((Enum<={t1}) and Enum or {t2})==Enum";
						case 3: return $"((Enum<={t1}) and {a} or {b})>{b2}";
						case 4: return $"math.max(Enum,{t1})=={t2}";
						case 5: return $"math.min(Enum,{t1})==Enum";
						case 6: return $"((Enum<={t1}) and (Enum<=Enum)) or (Enum~=Enum)";
						case 7: return $"not((Enum>{t1}) and ({t2}>={t3}))";
						case 8: return $"((Enum>{t1}) and {a} or {b})<=((Enum<={t2}) and {a2} or {b2})";
						case 9: return $"({t1}>=Enum)==((({a})~=({b2})) or (Enum~=Enum))";
						default: return $"((Enum<={t1}) and {a} or {b})==select(0x1,{a2},{b2})";
					}
				}

				if (op == ">")
				{
					switch (r.Next(8))
					{
						case 0: return $"((Enum>{t1}) and {a} or {b})=={a2}";
						case 1: return $"((Enum<={t1}) and {a} or {b})=={b2}";
						case 2: return $"(Enum~={t1})and(Enum>{t2})";
						case 3: return $"((Enum>={t1}) and (Enum~={t2})) and (Enum>={t3})";
						case 4: return $"(math.max(Enum,{t1})==Enum) and (Enum~={t2})";
						case 5: return $"((Enum<={t1}) and {a} or {b})<((Enum>{t2}) and {a2} or {b2})";
						case 6: return $"math.min(Enum,{t1})<Enum";
						default: return $"not((Enum<={t1}) and ({t2}>={t3}))";
					}
				}

				switch (r.Next(6))
				{
					case 0: return $"((Enum=={t1}) and {a} or {b})=={a2}";
					case 1: return $"math.max(Enum,{t1})==math.min(Enum,{t2})";
					case 2: return $"not((Enum~={t1}) and (Enum>=Enum))";
					case 3: return $"((Enum<={t1}) and Enum or {t2})==Enum and (Enum>={t3})";
					case 4: return $"(Enum~={t1})==(Enum~=Enum)";
					default: return $"not ((Enum<{t1}) or ({t2}<Enum))";
				}
			}

			// 死分支里的取指：和融合指令组成员长得一样，但永远不会执行
			string DeadFetch() => "InstrPoint=InstrPoint+1;Inst=Instr[InstrPoint];";

			// 死叶子：真 handler 的副本，挂在「值来自阈值表、折叠器算不出来」的条件下面。
			// 形状随机、长度随机，还带取指，读起来跟融合指令一样
			string DeadLeaf()
			{
				if (deadBudget <= 0 || r.Next(100) >= 55)
					return "";

				deadBudget--;

				string h1 = Handler(r.Next(virtuals.Count), false);
				string h2 = Handler(r.Next(virtuals.Count), false);

				// 每段之间都要有分隔符：段可能以 end 结尾，段首可能以 local/InstrPoint 开头，
				// 中间不加 ";" 会被词法拼成一个标识符
				switch (r.Next(6))
				{
					case 0:
						return $"if {Impossible()} then {h1};{DeadFetch()}{h2}; end;";
					case 1:
						return $"if {Impossible()} then {h1}; end;";
					case 2:
						return $"if {Impossible()} then {h1}; elseif {Impossible()} then {h2}; end;";
					case 3:
						return $"if {Impossible()} then if {Impossible()} then {h1}; else {h2}; end; end;";
					case 4:
						return $"if {Impossible()} then {h1};{DeadFetch()}{h2};{DeadFetch()}{h1}; end;";
					default:
						return $"if {Impossible()} then {h1};{DeadFetch()}if {Impossible()} then {h2}; end; end;";
				}
			}

			string GetStr(List<int> opcodes)
			{
				// opcode 现在是随机 ID，分派树必须按 ID 排序
				opcodes = opcodes.OrderBy(o => _context.StateOf(_context.OpcodeIds[o])).ToList();

				if (opcodes.Count == 1)
					return Handler(opcodes[0]);

				if (opcodes.Count == 2)
				{
					int lo = _context.StateOf(_context.OpcodeIds[opcodes[0]]);

					// 两种形态随机：先比相等，或者先比大小
					return r.Next(2) == 0
						? $"if {Cond("==", lo)} then {DeadLeaf()}{Handler(opcodes[0])} else {DeadLeaf()}{Handler(opcodes[1])} end;"
						: $"if {Cond(">", lo)} then {DeadLeaf()}{Handler(opcodes[1])} else {DeadLeaf()}{Handler(opcodes[0])} end;";
				}

				// 切分点在中点附近随机，左右两半都还在 ID 序上连续，
				// 阈值取左半段最大 ID，二分性质不变
				int slack = Math.Max(1, opcodes.Count / 5);
				int split = Math.Clamp(opcodes.Count / 2 + r.Next(-slack, slack + 1), 1, opcodes.Count - 1);

				List<int> left = opcodes.Take(split).ToList();
				List<int> right = opcodes.Skip(split).ToList();

				int threshold = _context.StateOf(_context.OpcodeIds[left[left.Count - 1]]);

				// 左小右大 或 右大左小 两种写法随机（都是等价的正/反条件）
				return r.Next(2) == 0
					? $"if {Cond(">", threshold)} then {DeadLeaf()}{GetStr(right)} else {DeadLeaf()}{GetStr(left)} end;"
					: $"if {Cond("<=", threshold)} then {DeadLeaf()}{GetStr(left)} else {DeadLeaf()}{GetStr(right)} end;";
			}

			string tree = GetStr(Enumerable.Range(0, virtuals.Count).ToList());

			// 解释器必须放在 while 之前（局部函数在循环里重建就废了），
			// 而它引用的微码表要在树生成完之后才齐，所以这里回填
			vm = vm.Replace("\u0007MC\u0007", micro.Source());
			vm += tree;
			vm += settings.PreserveLineInfo ? VMStrings.VMP3_LI : VMStrings.VMP3;

			vm = vm.Replace("\u0007TB\u0007",
				"local " + qn + "={" + string.Join(",", qEntries) + "};"
				+ "local " + spn + "={};"
				+ "local " + tb + "={" + string.Join(",", tbEntries) + "};\n");

			vm = vm.Replace("OP_ENUM", "1")
				.Replace("OP_A", "2")
				.Replace("OP_B", "3")
				.Replace("OP_C", "4")
				// 变异副本用的物理槽占位符（必须在上面三个之后替换）
				.Replace("OP__A", "2")
				.Replace("OP__B", "3")
				.Replace("OP__C", "4")
				.Replace("STATE_PM", _context.PosMul.ToString())
				.Replace("STATE_PA", _context.PosAdd.ToString());

			
			return vm;
		}
	}
}
