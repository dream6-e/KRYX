namespace IronBrew2.Obfuscator
{
	public class CustomInstructionData
	{
		public VOpcode Opcode;
		public VOpcode WrittenOpcode;

		// 融合指令组里跟在第一条后面的成员：opcode 字段写成随机噪声，
		// 这样「同一组」在流里不再表现为连着的一串相同 ID
		public bool Decoy;
	}
}