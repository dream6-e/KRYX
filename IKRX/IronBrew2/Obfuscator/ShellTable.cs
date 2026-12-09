using System;
using System.Collections.Generic;
using System.Text;

namespace IronBrew2.Obfuscator
{
	// 把生成的 VM 源码包成 Luraph 那种外形：
	//
	//   return setmetatable({ [1]=string.byte, ..., [127]=table.sort,
	//                         [128]=function(j,...) <整段 VM> end,
	//                         <字母>=function(j,...) ... end, ...
	//                       }, {}):<入口>()(...)
	//
	// 表成员分三类：
	//   1) [1..127]  —— 标准库成员的「数字键映射表」；
	//   2) [128..138] —— 少数数字键函数（VM 本体 + 闭包工厂）；
	//   3) 字母键函数 —— 真正干活的入口，其余是同一套签名的小函数（状态机形态，
	//      永不被调用：只为把「一堆碎函数」这个外形做出来）。
	public static class ShellTable
	{
		private const int ApiCount = 127;
		private const int NumericFuncs = 11;      // [128] .. [138]
		private const int NamedFuncs = 138;       // 含入口

		// 可用的标准库成员（Lua 5.1 保证存在，或至少取属性不会报错）
		private static readonly string[] Pool =
		{
			"string.byte", "string.char", "string.sub", "string.rep", "string.upper", "string.lower",
			"string.len", "string.reverse", "string.gsub", "string.gmatch", "string.find", "string.format",
			"string.match", "string.dump",
			"table.concat", "table.insert", "table.remove", "table.sort", "table.maxn", "table.pack",
			"table.unpack",
			"math.floor", "math.ceil", "math.abs", "math.max", "math.min", "math.sqrt", "math.pow",
			"math.fmod", "math.modf", "math.random", "math.randomseed", "math.ldexp", "math.frexp",
			"math.log", "math.exp", "math.sin", "math.cos", "math.tan", "math.asin", "math.acos",
			"math.atan", "math.deg", "math.rad", "math.huge", "math.pi",
			"os.time", "os.clock", "os.date", "os.difftime", "os.getenv",
			"io.write", "io.read", "io.lines", "io.open", "io.close", "io.flush",
			"coroutine.create", "coroutine.resume", "coroutine.yield", "coroutine.status",
			"coroutine.wrap", "coroutine.running",
			"debug.traceback", "debug.getinfo",
			"tostring", "tonumber", "type", "next", "pairs", "ipairs", "select", "unpack", "error",
			"assert", "pcall", "xpcall", "setmetatable", "getmetatable", "rawget", "rawset", "rawequal",
			"collectgarbage", "loadstring", "load", "dofile", "require", "getfenv", "setfenv", "print"
		};

		private static readonly string[] Foreign =
		{
			"buffer.create", "buffer.tostring", "buffer.fromstring", "buffer.len", "buffer.readu8",
			"buffer.readi8", "buffer.readu16", "buffer.readi16", "buffer.readu32", "buffer.readi32",
			"buffer.readf32", "buffer.readf64", "buffer.readstring", "buffer.writeu8", "buffer.writeu16",
			"buffer.writeu32", "buffer.writei8", "buffer.writei16", "buffer.writei32", "buffer.writef32",
			"buffer.writef64", "buffer.writestring", "buffer.readbits", "buffer.writebits", "buffer.fill",
			"buffer.copy",
			"bit32.band", "bit32.bor", "bit32.bxor", "bit32.bnot", "bit32.lshift", "bit32.rshift",
			"bit32.lrotate", "bit32.rrotate", "bit32.countlz", "bit32.countrz",
			"table.create", "table.clear", "table.move", "table.find"
		};

		private static string Render(string name)
		{
			if (name.StartsWith("buffer."))
				return "(buffer or {})." + name.Substring(7);
			if (name.StartsWith("bit32."))
				return "(bit32 or {})." + name.Substring(6);
			return name;
		}

		private static string Pick(Random r, List<string> bag, int idx)
		{
			// 前 90 项从 Lua 5.1 池里取，后面掺一些别的运行时成员，形态上更像真实映射表
			if (idx < 90)
				return bag[idx];

			string f = Foreign[r.Next(Foreign.Length)];
			return f;
		}

		// VM 需要的标准库/全局，全部作为形参注入（与旧 select 外壳一致）
		private const string VmParams = "string,table,math,bit,print,getfenv,setmetatable,select,unpack,tonumber";
		private const string VmArgs = "string,table,math,bit,print,getfenv,setmetatable,select,unpack,tonumber";

		private static readonly HashSet<string> Reserved = new HashSet<string>
		{
			"and", "break", "do", "else", "elseif", "end", "false", "for", "function", "if", "in",
			"local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while"
		};

		private static string Name(Random r, HashSet<string> used)
		{
			const string a = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
			const string b = a + "0123456789";

			for (int tries = 0; tries < 64; tries++)
			{
				string n;
				if (r.Next(100) < 62)
					n = a[r.Next(a.Length)].ToString();
				else
					n = a[r.Next(a.Length)].ToString() + b[r.Next(b.Length)].ToString();

				if (Reserved.Contains(n)) continue;
				if (used.Add(n))
					return n;
			}

			string fallback = "f" + used.Count.ToString();
			used.Add(fallback);
			return fallback;
		}

		// 一段「状态机小步」形状的函数体：参数 3~12 个，内部一条二分条件 + 元组返回
		private static string SmallBody(Random r, int api)
		{
			int s1 = r.Next(2, 200), s2 = s1 + r.Next(1, 60), s3 = s2 + r.Next(1, 60);
			int k = r.Next(1, api + 1);
			int m = r.Next(1, 512), n = r.Next(1, 512);

			switch (r.Next(4))
			{
				case 0:
					return "if E<=" + s1 + " then local w=j[" + k + "](Z,o);return " + s2 + ",w,Z;"
					     + "elseif E<=" + s2 + " then local E=j[" + k + "](o+1);return 128<=E and " + s3 + " or " + s1 + ",E,w;"
					     + "else return " + s3 + ",j[" + k + "](Z)," + m + ";end";
				case 1:
					return "if E<=" + s1 + " then local w=(o-128)*" + m + "+Z-128;return " + s2 + ",w,Z;"
					     + "elseif E<=" + s2 + " then return j[" + k + "](w,Z)<128 and " + s3 + " or " + s1 + ",Z,w;"
					     + "else local U=Z[" + n + "];return " + s3 + ",U,Z,w;end";
				case 2:
					return "if o<=" + s1 + " then local E=j[" + k + "](w,3+Z);return " + s2 + ",E,Z+4;"
					     + "elseif o<=" + s2 + " then return " + s3 + ",j[" + k + "](E,Z),w,Z;"
					     + "else local o=(E-128)*128+Z;return " + s1 + ",o,w,E;end";
				default:
					return "if E<=" + s1 + " then Z[4]=Z;Z[5]=w[" + m + "];Z[6]=" + n + ";return " + s2 + ",Z,w;"
					     + "elseif E<=" + s2 + " then return " + s3 + ",Z[5],w,Z;"
					     + "else return " + s1 + ",Z,w,E;end";
			}
		}

		private static string Params(Random r)
		{
			string[] p = { "j", "o", "w", "E", "Z", "h", "Y", "U", "e", "f", "O", "T" };
			int count = r.Next(5, p.Length + 1);
			StringBuilder sb = new StringBuilder("j");

			for (int i = 1; i < count; i++)
			{
				// 故意偶尔重名（Luraph 的形参遮蔽手法）
				string name = r.Next(100) < 12 && i > 1 ? p[r.Next(1, i)] : p[i];
				sb.Append(',').Append(name);
			}

			return sb.ToString();
		}

		public static string Build(string vm, Random r)
		{
			StringBuilder sb = new StringBuilder(vm.Length + 48000);
			HashSet<string> used = new HashSet<string>();

			// 入口名（1~2 个字母，避免与 j/o/w 这种太容易撞的极短名重复出现太多次）
			string entry = Name(r, used);

			List<string> bag = new List<string>(Pool);
			// 洗牌：数字键与库成员之间的对应关系每次不同
			for (int i = bag.Count - 1; i > 0; i--)
			{
				int j = r.Next(i + 1);
				string t = bag[i]; bag[i] = bag[j]; bag[j] = t;
			}

			sb.Append("return setmetatable({\n");

			// [1..127] 数字键 -> 库成员：前 88 个用 Lua 5.1 池，后 39 个用 buffer/bit32/table 成员
			List<string> foreign = new List<string>(Foreign);
			for (int i = foreign.Count - 1; i > 0; i--)
			{
				int j = r.Next(i + 1);
				string t = foreign[i]; foreign[i] = foreign[j]; foreign[j] = t;
			}

			int fi = 0;
			for (int i = 1; i <= ApiCount; i++)
			{
				string item = i <= bag.Count
					? bag[i - 1]
					: foreign[(fi++) % foreign.Count];

				sb.Append('[').Append(i).Append("]=").Append(Render(item)).Append(',');

				if (i % 12 == 0) sb.Append('\n');
			}

			// [128] VM 本体；[129..138] 闭包工厂
			sb.Append("\n[128]=function(" + VmParams + ")\n").Append(vm).Append("\nend,");

			for (int i = 129; i <= 128 + NumericFuncs - 1; i++)
			{
				sb.Append('[').Append(i).Append("]=function(j,o,w)return function(...)local h,Y,U=1;"
					+ "while true do if h<=1 then if h<=0 then return;else h,Y,U=2,j[" + r.Next(1, 128) + "](w);end;"
					+ "elseif h<=2 then h,Y=3,Y+1;else return Y;end;end end end,");
			}

			// 字母键函数：入口 + 一堆同签名的小函数
			sb.Append('\n').Append(entry).Append("=function(j)return function(self,...)return j[128](" + VmArgs + ")end end,");

			for (int i = 1; i < NamedFuncs; i++)
			{
				string n = Name(r, used);
				sb.Append('\n').Append(n).Append("=function(").Append(Params(r)).Append(')')
					.Append(SmallBody(r, ApiCount)).Append(" end,");
			}

			sb.Append("\n}, {}):").Append(entry).Append("()(...)");
			return sb.ToString();
		}
	}
}
