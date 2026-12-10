using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Reflection.Emit;
using System.Text;
using System.Text.RegularExpressions;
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
		// 洗牌种子就是 payload 开头的固定魔数头 "IKRX"，解码端切下来自己重算。
		// 取值时整体 +1 偏移（0 号位从字母表第 2 个字符开始），解码端按同一张表反查。
		public const string MagicText = "IKRX";
		// payload 开头的魔数头长度：解码端按这个长度切
		public const int SeedLength = 4;   // MagicText.Length
		private static readonly ulong[] Pow85 = { 52200625, 614125, 7225, 85, 1 };

		// ---- ③ 洗牌/哈希参数：每轮随机一套（Schrage 拆分，两边都用 double/整数精确算）----
		public static int HashMul = 31;
		public static int LcgM = 2147483647;
		public static int LcgA = 16807;
		public static int LcgC = 0;

		private static long NextRandom(long s)
		{
			long q = LcgM / LcgA;
			long rr = LcgM % LcgA;
			long hi = s / q;
			long lo = s - hi * q;
			s = LcgA * lo - rr * hi;
			if (s < 0) s += LcgM;
			s = (s + LcgC) % LcgM;
			return s;
		}

		private static int RandomPrime(Random r, int lo, int hi)
		{
			for (int tries = 0; tries < 200; tries++)
			{
				int p = r.Next(lo, hi) | 1;
				bool ok = p > 3;
				for (int d = 3; (long)d * d <= p; d += 2)
					if (p % d == 0) { ok = false; break; }
				if (ok) return p;
			}

			return 2147483647;
		}

		private static string MakeSeed() => MagicText;

		// p(k) = (a*k + b) mod 85，a 必须与 85 互质才是置换。85 = 5*17，
		// 所以把 5 和 17 的倍数各挪一格就够（挪完仍然 <= 85）
		internal static int AffineA(long s)
		{
			int a = 1 + (int)(s % 85);
			if (a % 5 == 0) a++;
			if (a % 17 == 0) a++;
			if (a > 85) a -= 85;
			return a;
		}

		internal static int AffineB(long s) => (int)(((s - s % 85) / 85) % 85);

		private static string BuildAlphabet(string seedText)
		{
			List<char> pool = new List<char>(88);
			for (char c = (char)33; c <= (char)126; c++)
			{
				if (c == '\'' || c == '"' || c == '\\' || c == '?' || c == '[' || c == ']') continue;
				pool.Add(c);
			}

			long s = 0;
			foreach (char c in seedText) s = (s * HashMul + c) % LcgM;
			if (s == 0) s = 1;

			// 不再做 Fisher-Yates：表就是「池子的仿射置换」p(k) = (a*k + b) mod 85。
			// 任意位置的字符都能直接算出来，所以运行时不需要把 85 个字符摆成一张表 ——
			// 内存里从头到尾没有这张表，只有池子和两个数字。
			int a = AffineA(s);
			int b = AffineB(s);
			StringBuilder al = new StringBuilder(85);
			for (int k = 0; k < 85; k++) al.Append(pool[(a * k + b) % 85]);
			return al.ToString();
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

		// ---- payload 逐字节仿射掩码（照 15.2 的形态）----
		// 编码：m[i] = data[i] XOR ((A*i+B) % 256) XOR C，i 从 1 起；
		// 解码端用 16x16 半字节异或表还原（纯 5.1 没有 bit32，不依赖任何位运算库）。
		public static int MaskA = 167;
		public static int MaskB = 83;
		public static int MaskC = 91;

		private static int Xor8(int a, int b)
		{
			int r = 0, m = 1;
			for (int i = 0; i < 8; i++)
			{
				int x = a & 1, y = b & 1;
				if (x != y) r |= m;
				a >>= 1; b >>= 1; m <<= 1;
			}
			return r;
		}

		public static byte MaskByte(int idx) => (byte)Xor8((MaskA * idx + MaskB) & 0xFF, MaskC);

		// ---- ⑤ 容器格式：每轮随机（长度头字节数/字节序、LZW 码字节序、补位填充、长括号层数）----
		// payload 层自己的链式流密码参数（又一套独立常数）
		public static int PayMod, PaySM, PayMul, PayMB, PayCK, PayCP, PayNR, PayRA, PayAB, PayD2;
		// 第一层文本编码的位移步长：值域 0..84 直接算成可打印字符，不再需要字母表
		public static int B85K = 7;
		public static int PayD1 => PayMod / 256;

		public static int HdrBytes = 4;
		public static bool HdrBig = true;
		public static bool CodeBig = true;
		public static byte PadByte = 0;
		public static int BracketLevel = 2;

		// 压缩后字节流有多长（选长度头宽度用）
		public static int RawLen(List<int> compressed)
		{
			int n = 0;
			foreach (int code in compressed)
			{
				int v = code, k = 1;
				while (v >= 256) { v >>= 8; k++; }
				n += 1 + k;
			}

			return n;
		}

		// 最后一次生成的 payload（Program.cs 用它定位要换成长括号的那段字面量）
		public static string LastPayload;

		// 本轮种子（GenerateVM 先定下来，常量池加密和 base85 都用它）
		private static string SeedOverride;


		public static string CompressedToString(List<int> compressed)
		{
			// LZW 码 -> 字节流：每码写成「1 字节有效长度 + 有效字节（大小端随机）」
			List<byte> raw = new List<byte>(compressed.Count * 3);
			foreach (int code in compressed)
			{
				int v = code, n = 1;
				while (v >= 256) { v >>= 8; n++; }
				raw.Add((byte)n);
				for (int k = 0; k < n; k++)
				{
					int sh = CodeBig ? (n - 1 - k) : k;
					raw.Add((byte)((code >> (8 * sh)) & 0xFF));
				}
			}

			Random r = new Random();

			// 头：HdrBytes 字节的「码数」（字节序随机）+ 1 字节诱饵。
			// 诱饵字节解码端会读进来、参与一次假运算然后丢掉 —— 看起来像校验位，其实没有校验。
			List<byte> data = new List<byte>(raw.Count + HdrBytes + 12);
			int codes = compressed.Count;
			for (int k = 0; k < HdrBytes; k++)
			{
				int sh = HdrBig ? (HdrBytes - 1 - k) : k;
				data.Add((byte)((codes >> (8 * sh)) & 0xFF));
			}
			data.Add((byte)r.Next(0, 256));

			data.AddRange(raw);

			// 尾巴：1~8 个随机字节。解码端按「码数」停，这些字节永远不会被读到。
			int tail = r.Next(1, 9);
			for (int k = 0; k < tail; k++)
				data.Add((byte)r.Next(0, 256));
			while (data.Count % 4 != 0)
				data.Add((byte)r.Next(0, 256));

			// 链式流密码：K1 减、K2 异或，状态拿明文回灌，每 PayNR 字节重播种。
			// 同一字节出现在不同位置、不同前缀下，密文都不一样 —— 统计上看不出结构。
			// 另外每字节再减去一个「表项」：表本身不落盘，运行时由 serum 洗出来（见 alpha 段）。
			string alphaChars = BuildAlphabet(SeedOverride ?? MakeSeed());
			long st = 0;
			string seed0 = SeedOverride ?? MakeSeed();
			foreach (char c in seed0)
				st = (st * PaySM + c) % PayMod;
			if (st == 0) st = 1;

			long acc = 1, cnt = 0;
			for (int i = 0; i < data.Count; i++)
			{
				byte b = data[i];
				int k1 = (int)((st / PayD1) % 256);
				int k2 = (int)((st / PayD2) % 256);
				int av = (int)alphaChars[i % 85];
				int enc = ((((b - k1) - av) % 256) + 256) % 256;
				enc ^= k2;
				data[i] = (byte)enc;

				cnt++;
				st = (st * PayMul + (long)b * PayMB + PayCK + cnt * PayCP) % PayMod;
				acc = (acc * PayAB + b) % PayMod;
				if (cnt % PayNR == 0)
					st = (st * PayRA + acc + cnt) % PayMod;
				if (st == 0) st = 1;
				if (acc == 0) acc = 1;
			}

			// 真·base85：4 字节 -> 5 个字符（高位在前）。
			// 字母表不落盘、也不需要：值域 0..84 用「33 + (d + 位置*B85K) % 85」直接算成字符，
			// 解码端反过来算。文件里只有两个数字，没有一个 85 字符的表。
			string seed = SeedOverride ?? MakeSeed();

			StringBuilder sb = new StringBuilder(data.Count / 4 * 5);
			for (int i = 0; i < data.Count; i += 4)
			{
				ulong val = ((ulong)data[i] << 24) | ((ulong)data[i + 1] << 16)
				          | ((ulong)data[i + 2] << 8) | data[i + 3];
				for (int k = 0; k < 5; k++)
				{
					ulong d = val / Pow85[k];
					val -= d * Pow85[k];
					int cpos = sb.Length + 1;
					sb.Append((char)(33 + (int)((d + (ulong)cpos * (ulong)B85K) % 85)));
				}
			}

			string payload = sb.ToString();
			int pos = payload.Length / 4 + r.Next(Math.Max(1, payload.Length / 2));
			payload = payload.Substring(0, pos) + PayloadMask + payload.Substring(pos);

			// 开头挂固定魔数头 "IKRX"：解码端把它切下来当种子，用来重建 base85 字母表
			// 记下来：Program.cs 要在 darklua 之后把这段字符串改用长括号包裹
			LastPayload = seed + payload;
			return LastPayload;
		}

		// 解码器：每轮现拼的「handler 表 + 二分派发状态机」（形态照 15.2，细节每次不同）。
		// 随机项：状态号/分组/分支顺序/二分树切点、槽位下标（④）、XOR 表几何（⑥），
		// 以及 LCG 常数（③）和容器格式（⑤，由 GenerateVM 先定好再内联）。
		private static string BuildPayloadDecoder(int seedLen, Random r)
		{
			string mk = "(" + MaskA + "*n+" + MaskB + ")%256";
			string mc = MaskC.ToString();

			// ---- ④ 槽位随机：逻辑槽位 -> 随机下标（1..26 里不重复地挑）----
			string[] names =
			{
				"payload", "seed", "pool", "alpha", "rev", "bytes", "rng", "cnt", "result",
				"dict", "cur", "dsize", "out", "cidx", "bidx", "bcnt", "bval", "step", "off"
			};
			List<int> avail = new List<int>();
			for (int i = 1; i <= 26; i++) avail.Add(i);
			for (int i = avail.Count - 1; i > 0; i--) { int j = r.Next(i + 1); int t = avail[i]; avail[i] = avail[j]; avail[j] = t; }

			Dictionary<string, string> slot = new Dictionary<string, string>();
			for (int i = 0; i < names.Length; i++) slot[names[i]] = "T[" + avail[i] + "]";
			string SL(string n) => slot[n];

			// ---- ⑥ XOR 表几何：8 位拆成「低 p 位 / 高 8-p 位」两张表 ----
			int xp = r.Next(2, 5);
			int XH = 1 << xp, XK = 256 / XH, XW = Math.Max(xp, 8 - xp);
			string xr = "local r,m,a,b=0,1,i,j for k=0," + (XW - 1)
				+ " do local x,y=a%2,b%2 if x~=y then r=r+m end a=(a-x)/2 b=(b-y)/2 m=m*2 end";

			StringBuilder xo = new StringBuilder();
			xo.Append("local XH=").Append(XH).Append(" local XK=").Append(XK).Append(' ');
			xo.Append("local XA={}for i=0,XK-1 do for j=0,XK-1 do ").Append(xr).Append(" XA[i*XK+j]=r end end;");
			xo.Append("local XB={}for i=0,XH-1 do for j=0,XH-1 do ").Append(xr).Append(" XB[i*XH+j]=r end end;");
			xo.Append("local function Xor8(a,b)local ah=(a-a%XH)/XH local bh=(b-b%XH)/XH return XA[ah*XK+bh]*XH+XB[(a%XH)*XH+(b%XH)] end;");

			// ---- ⑤ 长度头与 LZW 码的读法 ----
			string hdrRead = HdrBig
				? "local n=0 for h=1," + HdrBytes + " do n=n*256+Byte(q,h)end "
				: "local n=0 for h=0," + (HdrBytes - 1) + " do n=n+Byte(q,h+1)*256^h end ";

			// 头后面还有一个诱饵字节：读进来搅一下「校验变量」，然后就丢掉（不做任何校验）。
			// q 一直取到串尾，尾巴那 1~8 个字节留给 LZW 循环，按码数停下来之后它们不会被消费。
			string hdrSlice = "Sub(q," + (HdrBytes + 2) + ",#q)";

			string codeRead = CodeBig
				? "local m=0 for h=i,i+l-1 do m=m*256+Byte(q,h)end i=i+l "
				: "local m=0 for h=0,l-1 do m=m+Byte(q,i+h)*256^h end i=i+l ";

			int lq = LcgM / LcgA, lr = LcgM % LcgA;

			bool splitB85 = r.Next(2) == 0;      // base85 是否拆成「算一块」+「吐 4 字节」两态

			var seq = new List<(string name, string body, string cond, string tru, string fls)>();
			void Add(string n, string b, string c = null, string t = null, string f = null) => seq.Add((n, b, c, t, f));

			string PB = SL("payload"), SD = SL("seed"), PO = SL("pool"), AL = SL("alpha"), RV = SL("rev"), AB = SL("step"), BB = SL("off");
			string BY = SL("bytes"), RN = SL("rng"), CN = SL("cnt"), RS = SL("result");
			string DI = SL("dict"), CU = SL("cur"), DS = SL("dsize"), OU = SL("out");
			string CI = SL("cidx"), BI = SL("bidx"), BC = SL("bcnt"), BV = SL("bval");
			// payload 层的链式状态：顶层局部量（handler 里当 upvalue 用），名字交给 Rename 再改
			string PS = "PU", PACC = "PV", PN = "PW";

			Add("split", SD + "=Sub(" + PB + ",1," + seedLen + ")" + PB + "=Sub(" + PB + "," + (seedLen + 1) + ")" + PO + "={} "
				+ PS + "=0 for i=1,#" + SD + " do " + PS + "=(" + PS + "*" + PaySM + "+Byte(" + SD + ",i))%" + PayMod + " end "
				+ "if " + PS + "==0 then " + PS + "=1 end " + PACC + "=1 " + PN + "=0");
			Add("pool", "local k=" + PO + " local z=0 for i=33,126 do if i~=34 and i~=39 and i~=63 and i~=91 and i~=92 and i~=93 then k[#k+1]=Char(i) z=(z+i)%251 end end");
			Add("hash", "local u=0 for i=1,#" + SD + " do u=(u*" + HashMul + "+Byte(" + SD + ",i))%" + LcgM
				+ " end if u==0 then u=1 end " + RN + "=u " + CN + "=#" + PO);
			// 表不再被摆出来：只算两个数（步长、偏移），字符在用到的地方现取。
			// 两步看着像在对某个计数做归一化，其实是在定 p(k) = (a*k+b) mod 85。
			Add("ab", "local a=1+" + RN + "%85 if a%5==0 then a=a+1 end if a%17==0 then a=a+1 end if a>85 then a=a-85 end " + AB + "=a");
			Add("ab2", "local b=(" + RN + "-" + RN + "%85)/85 " + BB + "=b%85");
			Add("wm", "local W=" + PayloadWatermarkLua + " local p=string.find(" + PB + ",'" + PayloadMask + "',1,true)"
				+ " if p then local b=" + PB + " b=Sub(b,1,p-1)..W..Sub(b,p+6) " + PB + "=Sub(b,1,p-1)..Sub(b,p+#W) end");
			Add("b85i", BY + "={} " + BI + "=1 " + BC + "=0");

			string emitTail = "local n=" + BC + " for h=3,0,-1 do n=n+1 local K1,K2=Pk() local C=L(v/256^h)%256 local P=(Xor8(C,K2)+K1+Byte(" + PO + "[(" + AB + "*((n-1)%85)+" + BB + ")%85+1],1))%256 " + BY + "[n]=Char(P) Pz(P) end " + BC + "=n";

			if (splitB85)
				Add("b85c", "local B=" + PB + " local i=" + BI + " local go=i+4<=#B if go then local v=0 for h=i,i+4 do v=v*85+(Byte(B,h)-33-h*" + B85K + ")%85 end " + BI + "=i+5 " + BV + "=v end", "go", "b85e", "len");
			else
				Add("b85c", "local B=" + PB + " local i=" + BI + " local go=i+4<=#B local v=0 if go then for h=i,i+4 do v=v*85+(Byte(B,h)-33-h*" + B85K + ")%85 end " + BI + "=i+5 " + emitTail + " end", "go", "b85c", "len");

			if (splitB85)
				Add("b85e", "local v=" + BV + " " + emitTail);

			Add("len", "local q=Concat(" + BY + ") " + hdrRead + " local CH=Byte(q," + (HdrBytes + 1) + ") CH=(CH*7+n)%251 "
				+ BY + "=" + hdrSlice + " " + CN + "=n " + CI + "=1");
			Add("dic", "local g={}for i=0,255 do g[i]=Char(i)end " + DI + "=g " + CU + "='' " + DS + "=256 " + OU + "={} " + CI + "=1");
			Add("first", "local q=" + BY + " local i=" + CI + " local l=Byte(q,i)i=i+1 " + codeRead + CI + "=i "
				+ PN + "=1 local c=Char(m) " + CU + "=c " + OU + "[1]=c");
			Add("loop", "local q=" + BY + " local i=" + CI + " local go2=" + PN + "<" + CN + " and i<=#q if go2 then local l=Byte(q,i)i=i+1 " + codeRead + CI + "=i "
				+ PN + "=" + PN + "+1"
				+ " local g=" + DI + " local c=" + CU + " local d if g[m]then d=g[m]else d=c..Sub(c,1,1)end g[" + DS + "]=c..Sub(d,1,1)"
				+ OU + "[#" + OU + "+1]=d " + CU + "=d " + DS + "=" + DS + "+1 end", "go2", "loop");
			Add("done", RS + "=Concat(" + OU + ")");

			// 随机的「合并相邻线性步骤」：0~2 次
			int merges = r.Next(0, 3);
			for (int k = 0; k < merges; k++)
			{
				var cand = new List<int>();
				for (int i = 0; i < seq.Count - 1; i++)
					if (seq[i].cond == null && seq[i + 1].cond == null
						&& seq[i].name != "b85e" && seq[i + 1].name != "b85c")
						cand.Add(i);
				if (cand.Count == 0) break;

				int pick = cand[r.Next(cand.Count)];
				var a = seq[pick];
				var b = seq[pick + 1];
				seq[pick] = (a.name, a.body + " " + b.body, null, null, null);
				seq.RemoveAt(pick + 1);
			}

			// 状态号：随机起点 + 随机步长
			List<int> id = new List<int>();
			int cur = r.Next(3, 40);
			foreach (var _ in seq) { id.Add(cur); cur += r.Next(1, 9); }

			var idx = new Dictionary<string, int>();
			for (int i = 0; i < seq.Count; i++) idx[seq[i].name] = i;

			string IdOf(string name) => idx.ContainsKey(name) ? id[idx[name]].ToString() : "nil";

			// handler 分组：每组 2~3 个步骤
			var groups = new List<List<int>>();
			int pos = 0;
			while (pos < seq.Count)
			{
				int left = seq.Count - pos;
				int take = left == 3 ? 3 : (r.Next(2) == 0 ? 2 : 3);
				if (take > left) take = left;
				if (left - take == 1) take = left == 1 ? 1 : 2;
				groups.Add(Enumerable.Range(pos, take).ToList());
				pos += take;
			}

			StringBuilder sb = new StringBuilder();
			sb.Append(xo);
			// payload 层链式解密：密钥两字节由状态派生，状态吃明文回灌
			sb.Append("local ").Append(PS).Append("=0;local ").Append(PACC).Append("=1;local ").Append(PN).Append("=0;");
			sb.Append("local function Pk()return L(").Append(PS).Append("/").Append(PayD1)
			  .Append(")%256,L(").Append(PS).Append("/").Append(PayD2).Append(")%256 end;");
			sb.Append("local function Pz(V)").Append(PN).Append("=").Append(PN).Append("+1 ")
			  .Append(PS).Append("=(").Append(PS).Append("*").Append(PayMul).Append("+V*").Append(PayMB)
			  .Append("+").Append(PayCK).Append("+").Append(PN).Append("*").Append(PayCP).Append(")%").Append(PayMod)
			  .Append(" ").Append(PACC).Append("=(").Append(PACC).Append("*").Append(PayAB).Append("+V)%").Append(PayMod)
			  .Append(" if ").Append(PN).Append("%").Append(PayNR).Append("==0 then ").Append(PS).Append("=(")
			  .Append(PS).Append("*").Append(PayRA).Append("+").Append(PACC).Append("+").Append(PN).Append(")%").Append(PayMod)
			  .Append(" end if ").Append(PS).Append("==0 then ").Append(PS).Append("=1 end if ")
			  .Append(PACC).Append("==0 then ").Append(PACC).Append("=1 end end;");

			sb.Append("local PayFn={};local PaySt={};");

			foreach (var g in groups)
			{
				sb.Append("PayFn[").Append(id[g[0]]).Append("]=function(j,s,T)");
				for (int gi = 0; gi < g.Count; gi++)
				{
					var st = seq[g[gi]];
					bool last = gi == g.Count - 1;

					if (gi == 0)
						sb.Append("if s<=").Append(id[g[gi]]).Append(" then ");
					else if (last)
						sb.Append(" else ");
					else
						sb.Append(" elseif s<=").Append(id[g[gi]]).Append(" then ");

					sb.Append(st.body).Append(' ');

					int self = g[gi];
					int next = self + 1 < seq.Count ? self + 1 : -1;

					if (st.cond != null)
					{
						string tru = st.tru == st.name ? id[self].ToString() : IdOf(st.tru);
						string fal = st.fls != null ? IdOf(st.fls) : (next >= 0 ? id[next].ToString() : "nil");
						sb.Append("if ").Append(st.cond).Append(" then return ").Append(tru)
						  .Append(" else return ").Append(fal).Append(" end");
					}
					else if (st.name == "b85e")
						sb.Append("return ").Append(IdOf("b85c"));
					else if (next >= 0)
						sb.Append("return ").Append(id[next]);
					else
						sb.Append("return nil");
				}
				sb.Append(" end end;");
			}

			// 二分派发树：切点、左右顺序随机
			string Node(int lo, int hi)
			{
				if (lo == hi)
					return "s=PayFn[" + id[groups[lo][0]] + "](PayFn,s,PaySt)";

				int cut = lo + r.Next(hi - lo);
				string l = Node(lo, cut);
				string rr = Node(cut + 1, hi);
				int th = id[groups[cut][groups[cut].Count - 1]];

				if (r.Next(2) == 0)
					return "if s<=" + th + " then " + l + " else " + rr + " end";
				return "if s>" + th + " then " + rr + " else " + l + " end";
			}

			// PayRun 自己不在 handler 里：槽位表是它的局部 PaySt，不能直接写 T[n]
			string RunSlot(string n) => "PaySt[" + slot[n].Substring(2);
			sb.Append("local function PayRun(b)").Append(RunSlot("payload")).Append("=b local s=").Append(id[0])
			  .Append(" while s do ").Append(Node(0, groups.Count - 1))
			  .Append(" end return ").Append(RunSlot("result")).Append(',').Append(RunSlot("seed")).Append(" end;");

			return sb.ToString();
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

			HashSet<string> vmNames = VmIdentifiers();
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

			// 常量池流加密的参数：每轮随机，写端 Serializer 与读端 VM 模板共用同一组。
			// 大小都控制住，保证两端 double 精确（CSt*Mul < 2^53）。
			_context.ConstMod = RandomPrime(r, 1000000000, 2147483600);
			_context.ConstSeedMul = r.Next(17, 252) | 1;
			_context.ConstMul = r.Next(1000, 900000) | 1;
			_context.ConstMB = r.Next(1, 65536);
			_context.ConstCK = r.Next(0, _context.ConstMod);
			_context.ConstCP = r.Next(1, 4096);
			_context.ConstNR = r.Next(4, 17);
			_context.ConstRA = r.Next(1000, 900000) | 1;
			_context.ConstAB = r.Next(3, 252);
			_context.ConstD2 = 1 << r.Next(8, 21);
			_context.ConstB1 = RandomPrime(r, 1000, 900000);
			_context.ConstB2 = RandomPrime(r, 1000, 900000);
			_context.ConstB3 = r.Next(977, 99991) | 1;

			// 指令块流密码的参数：另一套独立常数，另加 tick 的三个系数
			_context.IMod = RandomPrime(r, 1000000000, 2147483600);
			_context.ISM = r.Next(17, 252) | 1;
			_context.IMul = r.Next(1000, 900000) | 1;
			_context.IMB = r.Next(1, 65536);
			_context.ICK = r.Next(0, _context.IMod);
			_context.ICP = r.Next(1, 4096);
			_context.INR = r.Next(4, 17);
			_context.IRA = r.Next(1000, 900000) | 1;
			_context.IAB = r.Next(3, 252);
			_context.ID2 = 1 << r.Next(8, 21);
			_context.ITA = r.Next(1000, 900000) | 1;
			_context.ITB = r.Next(3, 65536);
			_context.ITC = r.Next(1, 4096);

			string vm = "";

			Serializer sz = new Serializer(_context, settings);
			byte[] bs = sz.SerializeLChunk(_context.HeadChunk);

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
local HostEnv      = getfenv and getfenv() or _ENV or _G;
local Setmetatable = setmetatable;
local Select       = select;

local Unpack = unpack or table.unpack;
local ToNumber = tonumber;
local XPCall  = xpcall;
local Error   = error;
local ToStr   = tostring;
local GSub    = string.gsub;
local L       = math.floor;";

			if (settings.BytecodeCompress)
			{
				// 每轮随机的掩码系数 + 一个永不使用的 LCG 闭包（照 15.2 的 2^28 递推）
				Random mr = new Random();
				MaskA = mr.Next(3, 250) | 1;
				MaskB = mr.Next(1, 255);
				MaskC = mr.Next(1, 255);
				int lcgA = mr.Next(1000, 2000000) | 1;
				int lcgC = mr.Next(1000, 268435000);
				int lcgS = mr.Next(1, 268435000);

				// 解码器照 15.2 的形态摊开：一张按数字键存的 handler 表 + 一个二分派发的状态机，
				// 每个 handler 自己带 2 个分支（靠传入的状态号 `s` 选），返回下一状态。
				// 状态 id、比较阈值都不连续，也不按顺序，纯粹照着 15.2 的观感来。
				string mk = "(" + MaskA + "*n+" + MaskB + ")%256";
				string mc = MaskC.ToString();

				// ③ 洗牌/哈希用的 LCG 每轮换一套（两端都内联同一组常数）
				LcgM = RandomPrime(mr, 1000000000, 2147483600);
				LcgA = mr.Next(1000, 30000);
				LcgC = mr.Next(1, LcgM - 2);
				HashMul = mr.Next(17, 97);

				// ⑤ 容器：长度头宽度/字节序、LZW 码字节序、补位填充、长括号层数
				// payload 层链式流密码：又一套独立常数
				PayMod = RandomPrime(mr, 1000000000, 2147483600);
				PaySM = mr.Next(17, 252) | 1;
				PayMul = mr.Next(1000, 900000) | 1;
				PayMB = mr.Next(1, 65536);
				PayCK = mr.Next(0, PayMod);
				PayCP = mr.Next(1, 4096);
				PayNR = mr.Next(4, 17);
				PayRA = mr.Next(1000, 900000) | 1;
				PayAB = mr.Next(3, 252);
				PayD2 = 1 << mr.Next(8, 21);
				B85K = mr.Next(1, 84);

				List<int> comp = Compress(bs);
				int rawLen = comp.Count;              // 头里写的是「码数」，不是字节数
				HdrBytes = 2;
				while (HdrBytes < 4 && rawLen >= (1 << (8 * HdrBytes))) HdrBytes++;
				if (HdrBytes < 4 && mr.Next(2) == 0) HdrBytes++;
				HdrBig = mr.Next(2) == 0;
				CodeBig = mr.Next(2) == 0;
				PadByte = (byte)mr.Next(0, 256);
				BracketLevel = mr.Next(1, 6);

				vm += PayloadWatermarkDefs
					+ "local LcgCell={" + lcgS + "};local LcgStep=function(t)t[1]=(" + lcgA + "*t[1]+" + lcgC + ")%268435456;return t[1] end;"

					// handler 表、XOR 表、派发树每轮重新生成（见 BuildPayloadDecoder）
					+ BuildPayloadDecoder(SeedLength, mr);

				vm += "local ByteString,PaySeed=PayRun([==[\u0007PAY\u0007]==]);\n";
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
				.Replace("@CK_MOD@", _context.ConstMod.ToString())
				.Replace("@CK_SM@", _context.ConstSeedMul.ToString())
				.Replace("@CK_MUL@", _context.ConstMul.ToString())
				.Replace("@CK_MB@", _context.ConstMB.ToString())
				.Replace("@CK_CK@", _context.ConstCK.ToString())
				.Replace("@CK_CP@", _context.ConstCP.ToString())
				.Replace("@CK_NR@", _context.ConstNR.ToString())
				.Replace("@CK_RA@", _context.ConstRA.ToString())
				.Replace("@CK_AB@", _context.ConstAB.ToString())
				.Replace("@CK_D1@", _context.ConstD1.ToString())
				.Replace("@CK_D2@", _context.ConstD2.ToString())
				.Replace("@CK_B1@", _context.ConstB1.ToString())
				.Replace("@CK_B2@", _context.ConstB2.ToString())
				.Replace("@CK_B3@", _context.ConstB3.ToString())
				.Replace("@IM@", _context.IMod.ToString())
				.Replace("@IS@", _context.ISM.ToString())
				.Replace("@I0@", _context.IMul.ToString())
				.Replace("@I1@", _context.IMB.ToString())
				.Replace("@I2@", _context.ICK.ToString())
				.Replace("@I3@", _context.ICP.ToString())
				.Replace("@I4@", _context.INR.ToString())
				.Replace("@I5@", _context.IRA.ToString())
				.Replace("@I6@", _context.IAB.ToString())
				.Replace("@I7@", _context.ID1.ToString())
				.Replace("@I8@", _context.ID2.ToString())
				.Replace("@I9@", _context.ITA.ToString())
				.Replace("@IA@", _context.ITB.ToString())
				.Replace("@IB@", _context.ITC.ToString())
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
						// 只记元数据：这一条的密文区间 + 解密前的状态快照；明文用完即丢
						// 指令条数记进 Chunk[9][7]：常量解析那一遍要按它走完整个数组
						vm += $@"local CN=Ix32();Chunk[9][7]=CN;
for Idx=1,CN do
	local O0=Pos;
	local S1,S2,S3=IST[1],IST[2],IST[3];
	local I=IP(Idx);
	if I then Instrs[Idx]=I[1];A1[Idx]=I[2];A2[Idx]=I[3];A3[Idx]=I[4] end;
	IxT(I and I[1] or 0,Idx);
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

			// 表在整条流的最末尾：这里 chunk 已经全部读完，直接从流尾反推表的起点
			vm += "DP=DP-1 if DP==0 then "
				+ "local h=#ByteString local xk=" + _context.PrimaryXorKey
				+ " local L=0 for k=0,3 do L=L+BitXOR(Byte(ByteString,h-k),xk)*256^(3-k) end Pos=h-3-L MT={}"
				+ " for Idx=1,gBits32() do local P={} for J=1,gBits32() do P[J]=gBits32()*4294967296+gBits32() end MT[Idx]=P end"
				+ " end return Chunk;end;";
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

			// 分派树的条件就是一句朴素比较：Enum<=T / Enum>T / Enum==T，
			// T 从阈值表里取（值来自 payload 字节，静态看不出来）。
			string Cond(string op, int threshold)
			{
				return "Enum" + op + TH(threshold);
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
						? $"if {Cond("==", lo)} then {Handler(opcodes[0])} else {Handler(opcodes[1])} end;"
						: $"if {Cond(">", lo)} then {Handler(opcodes[1])} else {Handler(opcodes[0])} end;";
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
					? $"if {Cond(">", threshold)} then {GetStr(right)} else {GetStr(left)} end;"
					: $"if {Cond("<=", threshold)} then {GetStr(left)} else {GetStr(right)} end;";
			}

			string tree = GetStr(Enumerable.Range(0, virtuals.Count).ToList());
			string payStr = null;

			// 微程序表到这才定稿（handler 全编完）：接在 chunk 后面写进同一条流，
			// 再重新压一遍 payload 回填占位符
			{
				byte[] tail = sz.AppendMicro(micro.Progs);
				byte[] all = new byte[bs.Length + tail.Length];
				Buffer.BlockCopy(bs, 0, all, 0, bs.Length);
				Buffer.BlockCopy(tail, 0, all, bs.Length, tail.Length);

				List<int> comp2 = Compress(all);
				while (HdrBytes < 4 && comp2.Count >= (1 << (8 * HdrBytes))) HdrBytes++;

				payStr = CompressedToString(comp2);
			}

			vm = vm.Replace("\u0007MC\u0007", micro.Source());
			vm += tree;
			// 错误包装：前缀固定 "IKRX"，不随机、不写版本号
			vm += (settings.PreserveLineInfo ? VMStrings.VMP3_LI : VMStrings.VMP3)
				.Replace("\u0007PFX\u0007", MagicText);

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

			// 指令在产物里是 4 个平行数组（opcode + 三个操作数），不是「一条一个表」。
			// 所有 handler / 微码 / 超指令里的 Inst[k] 在这里统一改成「先选数组、再按当前指令下标取」。
			vm = Regex.Replace(vm, @"\bInst\[([^\[\]]+)\]", m =>
			{
				string k = m.Groups[1].Value.Trim();
				switch (k)
				{
					case "1": return "Instr[IPos]";
					case "2": return "A1[IPos]";
					case "3": return "A2[IPos]";
					case "4": return "A3[IPos]";
					default: return "Fld[" + k + "][IPos]";
				}
			});

			
			// payload 最后才落进去：上面那一长串 Replace（@I0@/OP_A/STATE_PM/XOR_KEY…）
			// 和 Inst[...] 的正则改写是在整段文本上做的，payload 里随机出现的同名片段
			// 一样会被改掉 —— 那不是「替换失败」，是把密文改成了别的东西。
			// 另外长括号层数按 payload 实算：base85 的字符集是 33..117，里面确实有 ']' 和 '='
			if (payStr != null)
			{
				int lvl = 1;
				string closeTag;
				while (true)
				{
					closeTag = "]" + new string('=', lvl) + "]";
					if (payStr.IndexOf(closeTag, StringComparison.Ordinal) < 0)
						break;
					lvl++;
				}
				vm = vm.Replace("[==[\u0007PAY\u0007]==]",
					"[" + new string('=', lvl) + "[" + payStr + closeTag);
			}

			// 外形对齐 Luraph：return setmetatable({...}, {}):入口()(...)
			//   [1..127] = 标准库成员，[128] = 整段 VM，[129..138] = 闭包工厂，
			//   字母键 = 入口 + 一堆同签名的小函数
			return ShellTable.Build(vm, r);
		}
	}
}
