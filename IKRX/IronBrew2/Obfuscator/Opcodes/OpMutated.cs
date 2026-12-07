using System;
using System.Collections.Generic;
using System.Linq;
using IronBrew2.Bytecode_Library.IR;

namespace IronBrew2.Obfuscator.Opcodes
{
	public class OpMutated : VOpcode
	{
		public static Random rand = new Random();
		
		public VOpcode Mutated;
		// Registers[逻辑槽(A/B/C)] = 物理槽(A/B/C)，由 FoldMutations 按指令类型分配
		public int[] Registers;

		public static string[] RegisterReplacements = {"OP__A", "OP__B", "OP__C"};
		
		public override bool IsInstruction(Instruction instruction) =>
			false;

		public bool CheckInstruction() =>
			rand.Next(1, 15) == 1;	
		
		public override string GetObfuscated(ObfuscationContext context)
		{
			string s = Mutated.GetObfuscated(context);

			if (Registers == null)
				return s;

			// Registers[逻辑槽] = 物理槽：把 handler 里的 OP_A/OP_B/OP_C 换成
			// 该副本自己的物理槽位（OP__A/OP__B/OP__C 最后统一替换成 Inst 下标）
			string[] names = { "OP_A", "OP_B", "OP_C" };
			for (int i = 0; i < 3; i++)
				s = s.Replace(names[i], "OP__" + "ABC"[Registers[i]]);

			return s;
		}

		public override void Mutate(Instruction instruction)
		{
			Mutated.Mutate(instruction);
		}
	}
}