using IronBrew2.Bytecode_Library.IR;

namespace IronBrew2.Obfuscator
{
	public abstract class VOpcode
	{
		public int VIndex;

		// true 时这个 handler 不做寄存器置换（被 super operator 复用的子指令等）
		public bool NoPermute;
		
		public abstract bool IsInstruction(Instruction instruction);
		public abstract string GetObfuscated(ObfuscationContext context);
		public virtual void Mutate(Instruction instruction) { }
	}
}