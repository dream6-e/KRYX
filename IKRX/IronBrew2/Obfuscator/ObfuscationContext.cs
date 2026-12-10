using System;
using System.Collections.Generic;
using System.Linq;
using IronBrew2.Bytecode_Library.Bytecode;
using IronBrew2.Bytecode_Library.IR;
using IronBrew2.Extensions;

namespace IronBrew2.Obfuscator
{
	public enum ChunkStep
	{
		ParameterCount,
		StringTable,
		Instructions,
		JumpTable,
		Functions,
		LineInfo,
		StepCount
	}

	public enum InstructionStep1
	{
		Type,
		A,
		B,
		C,
		StepCount
	}

	public enum InstructionStep2
	{
		Op,
		Bx,
		D,
		StepCount
	}
	
	public class ObfuscationContext
	{
		public Chunk HeadChunk;
		public ChunkStep[] ChunkSteps;
		public InstructionStep1[] InstructionSteps1;
		public InstructionStep2[] InstructionSteps2;
		public int[] ConstantMapping;

		public Dictionary<Opcode, VOpcode> InstructionMapping = new Dictionary<Opcode, VOpcode>();

		// 每个虚拟 opcode 的随机 16 位 ID（VIndex -> ID）。序列化和分派都用它，
		// 这样指令流里看不到连续的 opcode 编号
		public int[] OpcodeIds;

		// 状态号：state = (id * StateMul + StateAdd) mod 65536（StateMul 为奇数，与 65536 互质）
		public int StateMul, StateAdd;
		// 指令流里再叠一层位置噪声：stored = (state + idx * PosMul + PosAdd) mod 65536
		public int PosMul, PosAdd;

		public int StateOf(int id) => (int) (((long) (id % 65536) * StateMul + StateAdd) % 65536);
		public int PosKey(int idx) => (int) (((long) (idx % 65536) * PosMul + PosAdd) % 65536);

		// 本轮 payload 的水印种子（"IKRX" + 4 位随机）：既用来派生 base85 字母表，
		// 也用来派生常量池的流加密初始状态
		public string PaySeed;

		// 常量池流加密的参数（每轮随机）：写端 Serializer 和读端 VM 模板内联同一组。
		//   CSt  = 状态，CAcc = 明文累加器，CCnt = 已读常量字节数
		//   每字节：K1 = ⌊CSt/D1⌋%256，K2 = ⌊CSt/D2⌋%256，V = ((C+K1)%256) XOR K2
		//   回灌：CSt = (CSt*Mul + V*MB + CK + CCnt*CP) % Mod，CAcc = (CAcc*AB + V) % Mod
		//   每 NR 个字节再 CSt = (CSt*RA + CAcc + CCnt) % Mod（拿明文重新播种）
		public int ConstMod, ConstSeedMul, ConstMul, ConstMB, ConstCK, ConstCP, ConstNR, ConstRA, ConstAB, ConstD2;
		public int ConstD1 => ConstMod / 256;

		// 常量块种子的三个乘数：块状态 = (根*B1 + salt*B2 + 块号*B3) % ConstMod。
		// 读端 KV 和写端 BeginConstBlock 必须用同一组（由生成器统一下发）
		public int ConstB1, ConstB2, ConstB3;

		// 指令块自己的那套流密码（和常量池那套刻意用不同的常数、不同的初态盐）。
		// 每条指令写/读完还要再 tick 一次：状态里混进 opcode 号和指令序号，
		// 于是同一条指令在不同位置、不同编号下的密文都不一样。
		public int IMod, ISM, IMul, IMB, ICK, ICP, INR, IRA, IAB, ID2, ITA, ITB, ITC;
		public int ID1 => IMod / 256;

		public int PrimaryXorKey;
			
		public int IXorKey1;
		public int IXorKey2;
		
		public ObfuscationContext(Chunk chunk)
		{
			HeadChunk = chunk;
			ChunkSteps = Enumerable.Range(0, (int) ChunkStep.StepCount).Select(i => (ChunkStep) i).ToArray();
			ChunkSteps.Shuffle();
			
			InstructionSteps1 = Enumerable.Range(0, (int) InstructionStep1.StepCount).Select(i => (InstructionStep1) i).ToArray();
			InstructionSteps1.Shuffle();
			
			InstructionSteps2 = Enumerable.Range(0, (int) InstructionStep2.StepCount).Select(i => (InstructionStep2) i).ToArray();
			InstructionSteps2.Shuffle();
			
			ConstantMapping = Enumerable.Range(0, 4).ToArray();
			ConstantMapping.Shuffle();

			Random rand = new Random();
			
			PrimaryXorKey = rand.Next(0, 256);
			IXorKey1 = rand.Next(0, 256);
			IXorKey2 = rand.Next(0, 256);
		}
	}
}