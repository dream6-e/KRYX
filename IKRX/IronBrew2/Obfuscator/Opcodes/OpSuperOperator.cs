using System;
using System.Collections.Generic;
using System.Linq;
using System.Text.RegularExpressions;
using IronBrew2.Bytecode_Library.IR;

namespace IronBrew2.Obfuscator.Opcodes
{
	public class OpSuperOperator : VOpcode
	{
		public VOpcode[] SubOpcodes;

		public override bool IsInstruction(Instruction instruction) =>
			false;

		public bool IsInstruction(List<Instruction> instructions)
		{
			if (instructions.Count != SubOpcodes.Length)
				return false;

			for (int i = 0; i < SubOpcodes.Length; i++)
			{
				if (SubOpcodes[i] is OpMutated mut)
				{
					if (!mut.Mutated.IsInstruction(instructions[i]))
						return false;
				}
				
				else if (!SubOpcodes[i].IsInstruction(instructions[i]))
					return false;
			}

			return true;
		}

		// 取指片段：每段长得都不一样，别再是那条固定的
		// 「InstrPoint = InstrPoint + 1;Inst = Instr[InstrPoint];」
		private static int _gapId;

		private static string Gap()
		{
			int n = System.Threading.Interlocked.Increment(ref _gapId);
			string v = "P" + (n % 991);

			switch (n % 7)
			{
				case 0: return ";InstrPoint=InstrPoint+1;Inst=Instr[InstrPoint];";
				case 1: return $";InstrPoint=InstrPoint+1;local {v}=Instr;Inst={v}[InstrPoint];";
				case 2: return $";local {v}=InstrPoint+1;InstrPoint={v};Inst=Instr[{v}];";
				case 3: return ";Inst=Instr[InstrPoint+1];InstrPoint=InstrPoint+1;";
				case 4: return $";local {v}=Instr;Inst={v}[InstrPoint+1];InstrPoint=InstrPoint+1;";
				case 5: return $";Inst=Instr[InstrPoint+1];Inst=Instr[InstrPoint+1];InstrPoint=InstrPoint+1;local {v}={n % 251};";
				default: return $";InstrPoint=InstrPoint+1;local {v}=InstrPoint;Inst=Instr[{v}];";
			}
		}

		public override string GetObfuscated(ObfuscationContext context)
		{
			string s = "";
			List<string> locals = new List<string>();
			
			for (var index = 0; index < SubOpcodes.Length; index++)
			{
				var subOpcode = SubOpcodes[index];
				string s2 = subOpcode.GetObfuscated(context);
				
				Regex reg = new Regex("local(.*?)[;=]");
				foreach (Match m in reg.Matches(s2))
				{
					string loc = m.Groups[1].Value.Replace(" ", "");
					if (!locals.Contains(loc))
						locals.Add(loc);
					
					if (!m.Value.Contains(";"))
						s2 = s2.Replace($"local{m.Groups[1].Value}", loc);
					else 
						s2 = s2.Replace($"local{m.Groups[1].Value};", "");
				}

				s += s2;

				if (index + 1 < SubOpcodes.Length)
					s += Gap();
			}

			foreach (string l in locals)
				s = "local " + l + ';' + s;
				
			return s;
		}
	}
}