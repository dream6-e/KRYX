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

		// 常量池流加密的状态（Park–Miller LCG，和 VM 侧完全同构）
		private long _constState;

		public Serializer(ObfuscationContext context, ObfuscationSettings settings)
		{
			_context = context;
			_settings = settings;

			string seed = context.PaySeed ?? "IKRX0000";
			foreach (char c in seed)
				_constState = (_constState * 33 + c) % 2147483647;
			if (_constState == 0)
				_constState = 1;
		}

		// 下一个密钥字节：0..255
		private byte NextConstKey()
		{
			long hi = _constState / 127773;
			long lo = _constState - hi * 127773;
			_constState = 16807 * lo - 2836 * hi;
			if (_constState < 0)
				_constState += 2147483647;
			return (byte)(_constState / 8388608);
		}


		
		public byte[] SerializeLChunk(Chunk chunk, bool factorXor = true)
		{
			List<byte> bytes = new List<byte>();
			int insIndex = 0;

			void WriteByte(byte b)
			{
				if (factorXor)
					b ^= (byte) (_context.PrimaryXorKey);
				
				bytes.Add(b);
			}

			// 常量字节：先模 256 相减做流加密，再交给 WriteByte 叠原来那层 XOR
			void WriteConstBytes(byte[] raw)
			{
				foreach (byte b in raw)
					WriteByte((byte)((((b - NextConstKey()) % 256) + 256) % 256));
			}

			void Write(byte[] b, bool checkEndian = true)
			{
				if (!BitConverter.IsLittleEndian && checkEndian)
					b = b.Reverse().ToArray();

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
						
			void WriteBool(bool b) =>
				Write(BitConverter.GetBytes(b));

			void SerializeInstruction(Instruction inst)
			{
				if (inst.InstructionType == InstructionType.Data)
				{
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

				// 字段顺序由 opcode ID 决定（0=A 1=B 2=C），解码端用同一套排列
				int[] perm = FieldOrders[opCode % 6];
				bool asc = opCode % 2 == 0;

				// 变异副本把逻辑槽写到了不同的物理槽里；2 字节的掩码位也跟着搬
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

				WriteByte((byte)((t << 1) | (m << 3)));
				// 再叠一层位置噪声，同一条指令出现在不同位置写出的字节也不同
				WriteInt16((short)((opCode + _context.PosKey(insIndex)) % 65536));

				int OperandValue(int logical) =>
					logical == 0 ? inst.A : (logical == 1 ? b : c);

				void WriteField(int slot)
				{
					// slot 是物理槽：宽度看物理位置，取值看落在它上面的逻辑操作数
					int v = OperandValue(logicalOf[slot]);

					switch (inst.InstructionType)
					{
						case InstructionType.ABC:
							WriteInt16((short)v);
							break;
						case InstructionType.ABx:
							if (slot == 0) WriteInt16((short)v);
							else WriteInt32(v);
							break;
						case InstructionType.AsBx:
							if (slot == 0) WriteInt16((short)v);
							else WriteInt32(v + (1 << 16));
							break;
						case InstructionType.AsBxC:
							if (slot == 1) WriteInt32(v + (1 << 16));
							else WriteInt16((short)v);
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
			
			WriteInt32(chunk.Constants.Count);
			foreach (Constant c in chunk.Constants)
			{
				WriteByte((byte)_context.ConstantMapping[(int)c.Type]);
				switch (c.Type)
				{
					case ConstantType.Boolean:
						WriteBool(c.Data);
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
			
			for (int i = 0; i < (int) ChunkStep.StepCount; i++)
			{
				switch (_context.ChunkSteps[i])
				{
					case ChunkStep.ParameterCount:
						WriteByte(chunk.ParameterCount);
						break;
					case ChunkStep.Instructions:
						WriteInt32(chunk.Instructions.Count);
						
						for (int ii = 0; ii < chunk.Instructions.Count; ii++)
						{
							insIndex = ii + 1;   // 与 VM 的 InstrPoint（1 起）对齐
							SerializeInstruction(chunk.Instructions[ii]);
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