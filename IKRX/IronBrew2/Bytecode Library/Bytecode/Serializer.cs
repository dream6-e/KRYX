using System;
using System.Collections.Generic;
using System.Linq;
using System.Text;
using IronBrew2.Bytecode_Library.IR;
using IronBrew2.Obfuscator;
using IronBrew2.Obfuscator.Opcodes;
using IronBrew2.Extensions;

namespace IronBrew2.Bytecode_Library.Bytecode
{
	public class Serializer
	{
		private ObfuscationContext _context;
		private ObfuscationSettings _settings;
		private Random _r = new Random();
		private Encoding _fuckingLua = Encoding.GetEncoding(28591);

		// 3 个字段（A/B/C）的 6 种排列，索引 = opcodeId % 6
		private static readonly int[][] FieldOrders =
		{
			new[] {0, 1, 2}, new[] {0, 2, 1}, new[] {1, 0, 2},
			new[] {1, 2, 0}, new[] {2, 0, 1}, new[] {2, 1, 0}
		};

		// 会改 InstrPoint 的指令：它们的目标要走 token 表
		private static bool IsPcSetter(Opcode op) =>
			op == Opcode.Jmp || op == Opcode.ForPrep || op == Opcode.ForLoop || op == Opcode.TForLoop
			|| op == Opcode.Eq || op == Opcode.Lt || op == Opcode.Le
			|| op == Opcode.Test || op == Opcode.TestSet;

		// 常量池流加密的状态（和 VM 侧完全同构）：状态 + 明文累加器 + 已写字节数
		private long _constState, _constAcc, _constCount;

		// 块种子的根：等于构造时 PaySeed 那条链的结果。每块都从它重新派生，块间不串联
		private long _constSeed0;

		// 指令块那套流密码：另一组状态、另一个盐。_instr 打开时 WriteByte/Write 全部改走它。
		private long _iState, _iAcc, _iCount;
		private bool _instr;
		private int _lastOp;

		public Serializer(ObfuscationContext context, ObfuscationSettings settings)
		{
			_context = context;
			_settings = settings;

			string seed = context.PaySeed ?? "IKRX0000";
			foreach (char c in seed)
				_constState = (_constState * context.ConstSeedMul + c) % context.ConstMod;
			if (_constState == 0)
				_constState = 1;
			_constSeed0 = _constState;
			_constAcc = 1;

			// 指令块：同一个 water-mark，但乘 3 加 1，和常量池那条流刻意错开
			foreach (char c in seed)
				_iState = (_iState * context.ISM + c * 3 + 1) % context.IMod;
			if (_iState == 0)
				_iState = 1;
			_iAcc = 1;
		}

		private long IMod => _context.IMod;

		// 顶层序列化之后追加微程序表：和 chunk 共用同一层 XOR，读端顺序接着读
		public byte[] AppendMicro(List<List<int>> progs)
		{
			List<byte> outp = new List<byte>();
			byte xk = (byte) _context.PrimaryXorKey;

			void W32(int v)
			{
				foreach (byte b in BitConverter.GetBytes(v))
					outp.Add((byte)(b ^ xk));
			}

			W32(progs.Count);
			foreach (List<int> pg in progs)
			{
				W32(pg.Count);
				foreach (int v in pg)
				{
					W32((int)((long)v >> 32));
					W32((int)((long)v & 0xFFFFFFFF));
				}
			}

			// 末尾 4 字节写「本段字节数」：读端靠它从流尾反推表的起点，
			// 这样 chunk 尾部的诱饵字节读端根本不用管
			int n0 = outp.Count;
			foreach (byte b in BitConverter.GetBytes(n0))
				outp.Add((byte)(b ^ xk));

			return outp.ToArray();
		}

		// 每条指令落地后搅一次：opcode 号 + 指令序号都进状态
		private void ITick(int op, int idx)
		{
			_iState = (_iState * _context.ITA + (long)op * _context.ITB + (long)idx * _context.ITC) % IMod;
			_iAcc = (_iAcc + op) % IMod;
			if (_iState == 0) _iState = 1;
		}

		// 常量块开头：用 (根, salt, 块号) 重新派生状态，前面的块写了什么都不影响它。
		// 读端 KV 用同一式子，所以任何一块都能单独解，不必先把前一块解出来
		private void BeginConstBlock(int salt, int blk)
		{
			_constState = (_constSeed0 * _context.ConstB1 + (long) salt * _context.ConstB2
				+ (long) blk * _context.ConstB3) % _context.ConstMod;
			if (_constState == 0)
				_constState = 1;
			_constAcc = 1;
			_constCount = 0;
		}

		// 当前状态派生出的两个密钥字节：主密钥（减）+ 副密钥（异或）
		private int ConstKey1() => (int)((_constState / _context.ConstD1) % 256);
		private int ConstKey2() => (int)((_constState / _context.ConstD2) % 256);


		
		public byte[] SerializeLChunk(Chunk chunk, bool factorXor = true)
		{
			List<byte> bytes = new List<byte>();
			int insIndex = 0;

			// 常量区：整段切成 constBS 个一块、每块一条独立密钥链，块体之间不串联。
			// 头部先占位写出去，块体写完再回填每块的相对偏移（相对块体区起点，
			// 这样嵌在父 chunk 里时绝对位置变了也不影响）
			int constSalt = _r.Next(1, 0x7FFFFFFF);
			int constBS = _r.Next(4, 11);
			int constCount = chunk.Constants.Count;
			int constBlk = (constCount + constBS - 1) / constBS;

			// 直接改已经写出去的那几个字节（外层 XOR 在这里补上）
			void Patch32(int at, int v)
			{
				byte[] raw = BitConverter.GetBytes(v);
				if (!BitConverter.IsLittleEndian)
					raw = raw.Reverse().ToArray();
				byte xk = factorXor ? (byte) _context.PrimaryXorKey : (byte) 0;
				for (int i = 0; i < 4; i++)
					bytes[at + i] = (byte) (raw[i] ^ xk);
			}

			// 这一层的跳转目标 → 随机 token。token 表本身也写进流里，
			// 所以操作数里的 B 不再是可读的指令下标
			Dictionary<int, int> jumpTokens = new Dictionary<int, int>();
			List<KeyValuePair<int, int>> jumpPairs = new List<KeyValuePair<int, int>>();

			foreach (Instruction ins in chunk.Instructions)
			{
				if (!IsPcSetter(ins.OpCode))
					continue;

				Instruction cp = new Instruction(ins);
				ins.CustomData?.Opcode?.Mutate(cp);

				if (jumpTokens.ContainsKey(cp.B))
					continue;

				int tok;
				do { tok = _r.Next(1, 65536); } while (jumpTokens.ContainsValue(tok));

				jumpTokens[cp.B] = tok;
				jumpPairs.Add(new KeyValuePair<int, int>(tok, cp.B));
			}

			// 指令块自己的流密码：状态在 Serializer 上（跨 chunk 连续），每字节推进一次
			void IB(byte b)
			{
				int k1 = (int)((_iState / _context.ID1) % 256);
				int k2 = (int)((_iState / _context.ID2) % 256);
				int enc = (((b - k1) % 256) + 256) % 256;
				enc ^= k2;
				// 子 chunk 的字节由外层 Write 统一叠 XOR_KEY，这里不能再叠一次
				bytes.Add((byte)(factorXor ? (enc ^ (byte) _context.PrimaryXorKey) : enc));

				_iCount++;
				_iState = (_iState * _context.IMul + (long)b * _context.IMB
					+ _context.ICK + _iCount * _context.ICP) % IMod;
				_iAcc = (_iAcc * _context.IAB + b) % IMod;
				if (_iCount % _context.INR == 0)
					_iState = (_iState * _context.IRA + _iAcc + _iCount) % IMod;

				if (_iState == 0) _iState = 1;
				if (_iAcc == 0) _iAcc = 1;
			}

			void WriteByte(byte b)
			{
				if (_instr) { IB(b); return; }

				if (factorXor)
					b ^= (byte) (_context.PrimaryXorKey);

				bytes.Add(b);
			}

			// 常量字节：先模 256 相减做流加密，再交给 WriteByte 叠原来那层 XOR。
			// 密钥流用明文回灌（加密端和解码端同一套），所以每个字节都依赖前面
			// 已经解出来的内容——单字节不能独立爆破，也不能重排
			void WriteConstBytes(byte[] raw)
			{
				foreach (byte b in raw)
				{
					int k1 = ConstKey1(), k2 = ConstKey2();
					int enc = (((b - k1) % 256) + 256) % 256;
					enc ^= k2;
					WriteByte((byte)enc);

					_constCount++;
					_constState = (_constState * _context.ConstMul + (long)b * _context.ConstMB
						+ _context.ConstCK + _constCount * _context.ConstCP) % _context.ConstMod;
					_constAcc = (_constAcc * _context.ConstAB + b) % _context.ConstMod;

					// 每 NR 个字节拿明文累加器重新播种一次：后面的密钥依赖前面解出的内容
					if (_constCount % _context.ConstNR == 0)
						_constState = (_constState * _context.ConstRA + _constAcc + _constCount) % _context.ConstMod;

					if (_constState == 0) _constState = 1;
					if (_constAcc == 0) _constAcc = 1;
				}
			}

			void Write(byte[] b, bool checkEndian = true)
			{
				if (!BitConverter.IsLittleEndian && checkEndian)
					b = b.Reverse().ToArray();

				if (_instr)
				{
					foreach (byte x in b) IB(x);
					return;
				}

				bytes.AddRange(b.Select(i =>
				                        {
					                        if (factorXor)
						                        i ^= (byte) (_context.PrimaryXorKey);
					                        
					                        return i;
				                        }));
			}
			
			void WriteInt32(int i) =>
				Write(BitConverter.GetBytes(i));
			
			void WriteInt16(short i) =>
				Write(BitConverter.GetBytes(i));
			
			void WriteNumber(double d) =>
				Write(BitConverter.GetBytes(d));
			
			void WriteString(string s)
			{
				byte[] sBytes = _fuckingLua.GetBytes(s);
				
				WriteInt32(sBytes.Length);
				Write(sBytes, false);
			}
						
			void SerializeInstruction(Instruction inst)
			{
				if (inst.InstructionType == InstructionType.Data)
				{
					_lastOp = 0;
					WriteByte(1);
					return;
				}
				inst.UpdateRegisters();

				var cData = inst.CustomData;
				int opCode = (int)inst.OpCode;
				
				if (cData != null)
				{
					var virtualOpcode = cData.Opcode;
					
					// 写的是「状态号」，不是 opcode ID：state = perm(id)
					opCode = _context.StateOf(_context.OpcodeIds[(cData.WrittenOpcode ?? virtualOpcode).VIndex]);

					InstructionType typeBefore = inst.InstructionType;
					virtualOpcode?.Mutate(inst);

					// 寄存器置换要等 Mutate 把指令类型定型之后再定：
					//   ABC        三个字段都是 16 位 → 六种随便换
					//   AsBxC      B 是 32 位的跳转目标 → 只能原地，或者 A/C 互换
					//   ABx/AsBx   字段宽度不同 → 保持原样
					// Mutate 改了指令类型的（比较/跳转/闭包这一类）字段布局也跟着变，
					// 再置换就说不清了，直接保持原样
					bool safePerm = typeBefore == inst.InstructionType && !virtualOpcode.NoPermute;

					if (virtualOpcode is OpMutated mu && mu.Registers == null)
					{
						if (!safePerm)
							mu.Registers = new[] { 0, 1, 2 };
						else if (inst.InstructionType == InstructionType.ABC)
						{
							int[] r3 = { 0, 1, 2 };
							r3.Shuffle();
							mu.Registers = r3;
						}
						else if (inst.InstructionType == InstructionType.AsBxC)
							mu.Registers = Random.Shared.Next(2) == 0
								? new[] { 0, 1, 2 }
								: new[] { 2, 1, 0 };
						else
							mu.Registers = new[] { 0, 1, 2 };
					}
				}

				int t = (int)inst.InstructionType;
				int m = (int)inst.ConstantMask;
				
				int b = inst.B;
				int c = inst.C;

				// 变异副本把逻辑槽写到了不同的物理槽里；常量标记也跟着搬
				int[] physOf = (cData?.Opcode as OpMutated)?.Registers ?? new[] { 0, 1, 2 };

				// 物理槽 p 上放的是哪个逻辑槽
				int[] logicalOf = new int[3];
				for (int i = 0; i < 3; i++)
					logicalOf[physOf[i]] = i;

				// ConstantMask 的位（RA=1, RB=2, RC=4）是逻辑位，写到流里要换成物理位
				int m2 = 0;
				for (int i = 0; i < 3; i++)
					if ((m & (1 << i)) != 0)
						m2 |= 1 << physOf[i];
				m = m2;

				// 字段顺序、双字段的先后都是逐指令随机的数据（不再是 opcode 的算术函数），
				// 描述符最高 2 位也塞随机噪声
				int layout = _r.Next(6);
				int[] perm = FieldOrders[layout];
				bool asc = (layout & 1) == 0;

				bool decoy = cData != null && cData.Decoy;

				_lastOp = opCode & 0xFFFF;

				WriteByte((byte)((t << 1) | (layout << 3) | (_r.Next(4) << 6)));
				// 再叠一层位置噪声，同一条指令出现在不同位置写出的字节也不同；
				// 融合组里的非首成员写随机状态号（它永远不会被单独派发）
				int wrote = decoy
					? _r.Next(0, 65536)
					: (opCode + _context.PosKey(insIndex)) % 65536;
				WriteInt16((short) wrote);

				// tick 用的是「读端还原后」的那个值，所以这里先把位置噪声减回去
				int back = (wrote - _context.PosKey(insIndex)) % 65536;
				if (back < 0) back += 65536;
				_lastOp = back;

				int OperandValue(int logical) =>
					logical == 0 ? inst.A : (logical == 1 ? b : c);

				// 「是不是常量索引」折进操作数最低位，流里不再有明文 flags
				void WriteField(int slot)
				{
					// slot 是物理槽：宽度看物理位置，取值看落在它上面的逻辑操作数
					int v = OperandValue(logicalOf[slot]);
					int tag = (m >> slot) & 1;

					// 跳转目标这里换成表里的随机 token，裸指令下标不再出现在流里
					if (slot == 1 && IsPcSetter(inst.OpCode) && jumpTokens.TryGetValue(inst.B, out int tk))
						v = tk;

					switch (inst.InstructionType)
					{
						case InstructionType.ABC:
							WriteInt16((short)(v * 2 + tag));
							break;
						case InstructionType.ABx:
							if (slot == 0) WriteInt16((short)(v * 2 + tag));
							else WriteInt32(v * 2 + tag);
							break;
						case InstructionType.AsBx:
							if (slot == 0) WriteInt16((short)(v * 2 + tag));
							else WriteInt32((v + (1 << 16)) * 2 + tag);
							break;
						case InstructionType.AsBxC:
							if (slot == 1) WriteInt32((v + (1 << 16)) * 2 + tag);
							else WriteInt16((short)(v * 2 + tag));
							break;
					}
				}

				switch (inst.InstructionType)
				{
					case InstructionType.ABC:
					case InstructionType.AsBxC:
						foreach (int slot in perm)
							WriteField(slot);
						break;
					case InstructionType.ABx:
					case InstructionType.AsBx:
						if (asc) { WriteField(0); WriteField(1); }
						else { WriteField(1); WriteField(0); }
						break;
				}
				
			}
			
			chunk.UpdateMappings();
			
			WriteInt32(constCount);
			WriteInt32(constSalt);
			WriteByte((byte) constBS);
			WriteInt32(constBlk);
			int constLenAt = bytes.Count;
			WriteInt32(0);                       // 占位：块体总字节数
			int constOffAt = bytes.Count;
			for (int b = 0; b < constBlk; b++)
				WriteInt32(0);                   // 占位：每块的相对偏移
			int constBase = bytes.Count;

			int[] constRel = new int[constBlk];
			for (int b = 0; b < constBlk; b++)
			{
				BeginConstBlock(constSalt, b);
				constRel[b] = bytes.Count - constBase;
				int to = Math.Min(constCount, (b + 1) * constBS);
				for (int i = b * constBS; i < to; i++)
				{
					Constant c = chunk.Constants[i];
					// 类型字节也走链式密文，流里看不出哪个常量是字符串
					WriteConstBytes(new[] { (byte)_context.ConstantMapping[(int)c.Type] });
					switch (c.Type)
					{
						case ConstantType.Boolean:
							WriteConstBytes(new[] { (byte)((bool)c.Data ? 1 : 0) });
							break;
						case ConstantType.Number:
							// double 位模式整段走流加密
							WriteConstBytes(BitConverter.GetBytes((double)c.Data));
							break;
						case ConstantType.String:
						{
							byte[] sb = _fuckingLua.GetBytes((string)c.Data);
							WriteConstBytes(BitConverter.GetBytes(sb.Length));
							WriteConstBytes(sb);
							break;
						}
					}
				}
			}

			Patch32(constLenAt, bytes.Count - constBase);
			for (int b = 0; b < constBlk; b++)
				Patch32(constOffAt + b * 4, constRel[b]);
			
			for (int i = 0; i < (int) ChunkStep.StepCount; i++)
			{
				switch (_context.ChunkSteps[i])
				{
					case ChunkStep.ParameterCount:
						WriteByte(chunk.ParameterCount);
						break;
					case ChunkStep.Instructions:
						_instr = true;
						WriteInt32(chunk.Instructions.Count);
						
						for (int ii = 0; ii < chunk.Instructions.Count; ii++)
						{
							insIndex = ii + 1;   // 与 VM 的 InstrPoint（1 起）对齐
							SerializeInstruction(chunk.Instructions[ii]);
							ITick(_lastOp, insIndex);
						}
						_instr = false;
						break;
					case ChunkStep.JumpTable:
						WriteInt32(jumpPairs.Count);
						foreach (KeyValuePair<int, int> jp in jumpPairs)
						{
							WriteInt16((short) jp.Key);
							WriteInt32(jp.Value ^ jp.Key);
						}
						break;
					case ChunkStep.Functions:
						WriteInt32(chunk.Functions.Count);
						foreach (Chunk c in chunk.Functions)
							Write(SerializeLChunk(c, false));
						
						break;
					case ChunkStep.LineInfo when _settings.PreserveLineInfo:
						WriteInt32(chunk.Instructions.Count);
						foreach (var instr in chunk.Instructions)
							WriteInt32(instr.Line);	
						break;
				}
			}
			
			return bytes.ToArray();
		}
	}
}