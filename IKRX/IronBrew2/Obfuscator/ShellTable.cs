using System;
using System.Collections.Generic;
using System.Text;

namespace IronBrew2.Obfuscator
{
	// 把生成的 VM 包成 Luraph 15.2 的外形（对照片段见 docs/luraph-split/ 与 DEPLOY.md §3.6）：
	//
	//   return setmetatable({ [87]=function(j,...) <VM> end,
	//                         Xy=function(j,o,w,E,Z,h,Y,U) ... end,
	//                         [71]=string.gmatch, [70]=xpcall, ... },
	//                       {}):<入口>()(...)
	//
	// 真实样本的统计（Luraph15.2.lua，235 个表成员）：
	//   * [数字]=库成员          86 个，零散地夹在成员之间（平均每 2.7 个成员出现一次）；
	//   * [数字]=function        11 个，一个 38 KB 的核心 + 10 个 185~3755 B 的小闭包；
	//   * 字母键=function        138 个，中位 345 B，最大 3.4 KB，绝大多数通过 j:Name(...) 被调用；
	//   * 库成员不是摆设：VM 用 j[66],j[58],... 取出来当局部变量用，handler 里也直接 j[10](...) 调用。
	//
	// 所以这里也照做：库成员只放「真的会被 j[k] 取用」的那些，键位随机打散，
	// 成员顺序整体洗牌，函数按 185 B ~ 3.7 KB 的分布生成。
	public static class ShellTable
	{
		private const int LibCount = 86;          // 库成员总数（含下面 10 个整库）
		private const int NumericFuncs = 11;      // [数字]=function 的个数（含 VM 本体）
		private const int NamedFuncs = 138;       // 字母键函数（含入口）
		private const int KeySpace = 127;         // Luraph 的数字键最大到 127

		// 细粒度库成员池：只挑 Lua 5.1 里确实存在的，保证表里的值都是真函数
		private static readonly string[] Pool =
		{
			"string.byte", "string.char", "string.sub", "string.rep", "string.upper", "string.lower",
			"string.len", "string.reverse", "string.gsub", "string.gmatch", "string.find", "string.format",
			"string.match", "string.dump",
			"table.concat", "table.insert", "table.remove", "table.sort", "table.maxn", "table.foreach",
			"math.floor", "math.ceil", "math.abs", "math.max", "math.min", "math.sqrt", "math.pow",
			"math.fmod", "math.modf", "math.random", "math.randomseed", "math.ldexp", "math.frexp",
			"math.log", "math.exp", "math.sin", "math.cos", "math.tan", "math.asin", "math.acos",
			"math.atan", "math.deg", "math.rad", "math.sinh", "math.cosh",
			"os.time", "os.clock", "os.date", "os.difftime", "os.getenv", "os.remove",
			"io.write", "io.read", "io.lines", "io.open", "io.close", "io.flush", "io.type",
			"coroutine.create", "coroutine.resume", "coroutine.yield", "coroutine.status",
			"coroutine.wrap", "coroutine.running",
			"debug.traceback", "debug.getinfo", "debug.getlocal", "debug.setmetatable",
			"debug.getregistry", "debug.gethook", "os.exit", "os.tmpname",
			"tostring", "tonumber", "type", "next", "pairs", "ipairs", "select", "unpack", "error",
			"assert", "pcall", "xpcall", "setmetatable", "getmetatable", "rawget", "rawset", "rawequal",
			"collectgarbage", "loadstring", "load", "dofile", "require", "getfenv", "setfenv", "print"
		};

		private static readonly HashSet<string> Reserved = new HashSet<string>
		{
			"and", "break", "do", "else", "elseif", "end", "false", "for", "function", "if", "in",
			"local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while"
		};

		// 纯 Lua 5.1 里 bit / bit32 / buffer 是 nil，直接写 bit.bxor 会在构造表时炸；
		// 用 (bit or {}).bxor 保住「表里有个成员」这个外形，值可能是 nil。
		private static string Render(string expr)
		{
			if (expr.StartsWith("bit.")) return "(bit or {})." + expr.Substring(4);
			if (expr.StartsWith("bit32.")) return "(bit32 or {})." + expr.Substring(6);
			if (expr.StartsWith("buffer.")) return "(buffer or {})." + expr.Substring(7);
			return expr;
		}

		private static List<T> Shuffled<T>(List<T> src, Random r)
		{
			for (int i = src.Count - 1; i > 0; i--)
			{
				int j = r.Next(i + 1);
				T t = src[i]; src[i] = src[j]; src[j] = t;
			}

			return src;
		}

		// 键名只用字母：Luraph 里偶尔出现 b3 / T3 这种字母+数字，这里一律不要
		private static string Name(Random r, HashSet<string> used)
		{
			const string a = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

			for (int tries = 0; tries < 128; tries++)
			{
				string n;
				if (r.Next(100) < 58)
					n = a[r.Next(a.Length)].ToString();
				else
					n = a[r.Next(a.Length)].ToString() + a[r.Next(a.Length)].ToString();

				if (Reserved.Contains(n)) continue;
				if (used.Add(n))
					return n;
			}

			string fallback = "f" + used.Count.ToString();
			used.Add(fallback);
			return fallback;
		}

		// 外壳表本身的那个短名（原来固定叫 j）：每轮随机一个单字母，大小写都有可能。
		// 生成时全程还写 j，最后用 Rename.Identifier 做一次 token 级替换 —— 只换标识符，
		// 不碰字符串（payload 是 base85 密文，里面本来就有 j）。
		private static string TableParam = "j";

		// 形参：TableParam 恒为表本身（Luraph 同款），后面的名字**每轮洗牌**，个数也随机，
		// 偶尔还会重名遮蔽（真样本里也有 `function(j,o,w,o)` 这种东西）。
		private static readonly string[] ParamPool =
		{
			"o", "w", "E", "Z", "h", "Y", "U", "e", "f", "O", "T", "n", "s", "X", "d", "L",
			"M", "G", "z", "W", "v", "r", "m", "K"
		};

		private static readonly string[] Letters =
		{
			"a","b","c","d","e","f","g","h","i","j","k","l","m","n","o","p","q","r","s","t","u","v","w","x","y","z",
			"A","B","C","D","E","F","G","H","I","J","K","L","M","N","O","P","Q","R","S","T","U","V","W","X","Y","Z"
		};

		// 表形参：单字母，大小写随机（26+26 里挑）
		// 表形参的候选名：单字母优先（更像手写），被占满了就退到两字母组合。
		// 单字母只有 52 个，VM 里手写的局部量一多就会撞光 —— 不能只靠重试。
		private static string RandomLetter(Random r)
		{
			// 两字母组合会撞上 in / or / do / if —— 那是关键字，写进形参表就是语法错误，
			// darklua 直接拒绝解析（Build 的 60 次重试也救不回来，因为 BuildOnce 只是没返回 null）
			for (int t = 0; t < 64; t++)
			{
				string n = r.Next(100) < 55
					? Letters[r.Next(Letters.Length)].ToString()
					: Letters[r.Next(Letters.Length)].ToString() + Letters[r.Next(Letters.Length)];

				if (!Reserved.Contains(n)) return n;
			}

			return "Zq";
		}

		private static string[] Params(Random r)
		{
			// 池子每轮先 Fisher–Yates 一遍：同一串名字不会再按固定顺序落到形参位上
			List<string> pool = Shuffled(new List<string>(ParamPool), r);
			pool.Remove(TableParam);      // 形参不能遮住「整张表」那个名字

			int count = r.Next(4, Math.Min(12, pool.Count) + 1);
			string[] p = new string[count + 1];
			p[0] = "j";

			for (int i = 1; i <= count; i++)
			{
				string name = (r.Next(100) < 8 && i > 1) ? p[r.Next(1, i)] : pool[i - 1];
				p[i] = name;
			}

			return p;
		}

		// 包裹函数（`j:字母(...)` 的那一层）的形参：也每轮换一个，不再恒为 o
		private static string WrapParam(Random r)
		{
			List<string> pool = Shuffled(new List<string>(ParamPool), r);
			pool.Remove(TableParam);
			return pool[0];
		}

		private static string Num(Random r, int lo, int hi)
		{
			return r.Next(lo, hi + 1).ToString();
		}

		private static string V(Random r, string[] p, int n)
		{
			// 取值：多数是形参，少数是常量
			if (r.Next(100) < 78)
				return p[r.Next(1, Math.Min(n, p.Length - 1) + 1)];

			return Num(r, 0, 255);
		}

		private static string Ret(Random r, string[] p, int n)
		{
			int k = r.Next(3, 7);
			StringBuilder sb = new StringBuilder("return ").Append(Num(r, 2, 250));

			for (int i = 0; i < k; i++)
			{
				if (r.Next(100) < 12)
					sb.Append(",{").Append(V(r, p, n)).Append(",nil,").Append(V(r, p, n)).Append("-").Append(V(r, p, n)).Append(',')
					  .Append(V(r, p, n)).Append("+0}");
				else
					sb.Append(',').Append(V(r, p, n));
			}

			return sb.Append(';').ToString();
		}

		private static void Stmt(StringBuilder sb, Random r, string[] p, int n, Func<int> slot, Func<string> method)
		{
			string a = p[r.Next(1, n + 1)], b = p[r.Next(1, n + 1)], c = p[r.Next(1, n + 1)];
			string k = "j[" + slot() + "]";
			string k2 = "j[" + slot() + "]";

			switch (r.Next(11))
			{
				case 0:
					sb.Append("local ").Append(a).Append('=').Append(k).Append('(').Append(b).Append(',').Append(c).Append(");");
					break;
				case 1:
					sb.Append("local ").Append(a).Append(',').Append(b).Append("=(").Append(c).Append("-128)*").Append(Num(r, 128, 4096))
					  .Append('+').Append(b).Append("-128,").Append(k).Append('(').Append(c).Append(',').Append(Num(r, 1, 8)).Append(");");
					break;
				case 2:
					sb.Append(a).Append('[').Append(Num(r, -4, 8)).Append("]=").Append(b).Append(';');
					break;
				case 3:
					sb.Append("local ").Append(a).Append("={").Append(b).Append(",nil,").Append(k).Append('(').Append(c).Append("),")
					  .Append(Num(r, 0, 3)).Append("+0,").Append(b).Append("};");
					break;
				case 4:
					sb.Append(a).Append('=').Append(k2).Append('(').Append(b).Append(',').Append(a).Append(");");
					break;
				case 5:
					sb.Append("for ").Append(a).Append("=1,").Append(Num(r, 1, 4)).Append(" do ").Append(b).Append('[').Append(a)
					  .Append("]=").Append(k).Append('(').Append(b).Append(',').Append(a).Append(");end;");
					break;
				case 6:
					sb.Append(a).Append(',').Append(b).Append('=').Append(k).Append('(').Append(c).Append(',').Append(a)
					  .Append("),").Append(Num(r, 1, 9)).Append(';');
					break;
				case 7:
					sb.Append(a).Append("=(").Append(a).Append('+').Append(Num(r, 1000, 900000)).Append(")%").Append(Num(r, 65536, 268435456))
					  .Append(';').Append(a).Append("=(").Append(Num(r, 3, 900)).Append('*').Append(a).Append('+').Append(Num(r, 3, 900000))
					  .Append(")%").Append(Num(r, 65536, 268435456)).Append(';');
					break;
				case 8:
					sb.Append(b).Append('[').Append(Num(r, -4, 8)).Append("]=").Append(k).Append('(').Append(a).Append(')');
					sb.Append(';').Append(c).Append('[').Append(Num(r, -4, 8)).Append("]=").Append(a).Append(';');
					break;
				case 9:
					sb.Append("j:").Append(method()).Append('(').Append(a).Append(',').Append(b).Append(',').Append(Num(r, 1, 200)).Append(");");
					break;
				default:
					sb.Append("local ").Append(a).Append(',').Append(b).Append('=').Append(k).Append('(').Append(c).Append('+')
					  .Append(Num(r, 1, 8)).Append("),").Append(k2).Append('(').Append(a).Append(");");
					break;
			}
		}

		private static void Stmts(StringBuilder sb, Random r, string[] p, int n, Func<int> slot, Func<string> method, int count)
		{
			for (int i = 0; i < count; i++)
				Stmt(sb, r, p, n, slot, method);
		}

		// handler 形态：嵌套二分的状态机分支，返回元组
		private static string HandlerBody(Random r, string[] p, Func<int> slot, Func<string> method)
		{
			int n = Math.Min(p.Length - 1, 6);
			int cls = r.Next(100);
			int branches = cls < 55 ? r.Next(2, 4) : cls < 85 ? r.Next(3, 5) : r.Next(4, 8);
			int extra = cls >= 99 ? r.Next(45, 80) : cls >= 96 ? r.Next(20, 42) : cls >= 85 ? r.Next(3, 9) : 0;
			string x = p[r.Next(1, n + 1)];
			StringBuilder sb = new StringBuilder();
			int v = 0;

			for (int i = 0; i < branches - 1; i++)
			{
				v += r.Next(8, 64);
				sb.Append(i == 0 ? "if " : "elseif ").Append(x).Append("<=").Append(v).Append(" then ");

				if (cls >= 90 && r.Next(100) < 50)
				{
					int inner = v - r.Next(1, 8);
					sb.Append("if ").Append(x).Append("<=").Append(inner).Append(" then ");
					Stmts(sb, r, p, n, slot, method, 1);
					sb.Append(Ret(r, p, n)).Append("else ");
					Stmts(sb, r, p, n, slot, method, 1);
					sb.Append(Ret(r, p, n)).Append("end;");
				}
				else
				{
					Stmts(sb, r, p, n, slot, method, cls < 55 ? r.Next(1, 3) : r.Next(2, 4));
					sb.Append(Ret(r, p, n));
				}
			}

			sb.Append("else ");
			Stmts(sb, r, p, n, slot, method, (cls < 55 ? r.Next(1, 3) : r.Next(2, 4)) + extra);
			sb.Append(Ret(r, p, n)).Append("end");
			return sb.ToString();
		}

		// [数字]=function 的小闭包：层层 return function(...) 的形态，尺寸 185 B ~ 3.7 KB
		private static string NumericHelper(Random r, string[] p, Func<int> slot, int weight)
		{
			StringBuilder sb = new StringBuilder();
			sb.Append("function(j,").Append(string.Join(",", p, 1, Math.Min(3, p.Length - 1))).Append(")");
			sb.Append("local Z,h,Y,U,e=1,0,0,0;");
			sb.Append("return function(...)local f,O,T=j[").Append(slot()).Append("],j[").Append(slot())
			  .Append("],j[").Append(slot()).Append("];");
			sb.Append("while Z do if Z<=1 then ");
			sb.Append("Z,h=2,O(f,h);");
			sb.Append("elseif Z<=2 then ");
			sb.Append("if h>=128 then Z,Y=3,T(Z,1);else Z,h=1,0;end;");
			sb.Append("else ");

			for (int i = 0; i < weight; i++)
			{
				sb.Append("Y=(Y+").Append(Num(r, 1, 999999)).Append(")%").Append(Num(r, 65536, 268435456))
				  .Append(';');
				if (i % 3 == 0)
					sb.Append("U,").Append('Y').Append('=').Append("j[").Append(slot()).Append("](Y),Y+")
					  .Append(Num(r, 1, 9)).Append(';');
				if (i % 5 == 4)
					sb.Append("e={h,nil,").Append(Num(r, 0, 255)).Append(",e};");
			}

			sb.Append("return Y;end;end end end;");
			return sb.ToString();
		}

		public static string Build(string vm, Random r)
		{
			// 表形参的短名要从「整份产物里没被任何局部量占用」的字母里挑：
			// 一旦撞上（某个假 handler 里写着 local w=… 之类），那个函数里的 `w[k](…)`
			// 就会指向局部量而不是表 —— 只能换一个字母重来一遍。
			// 52 个字母里通常只有几个被占用，一两次就能命中。
			for (int attempt = 0; attempt < 60; attempt++)
			{
				string cand = RandomLetter(r);
				string body = BuildOnce(vm, r, cand);
				if (body != null) return body;
			}

			throw new InvalidOperationException("shell table: no free letter for the table parameter");
		}

		private static string BuildOnce(string vm, Random r, string cand)
		{
			StringBuilder sb = new StringBuilder(vm.Length + 96000);
			HashSet<string> used = new HashSet<string>();

			// 表本身的短名每轮随机（原来固定 j），并且让改名器把它当保留名
			TableParam = cand;
			used.Add(cand);
			Rename.Extra.Clear();
			Rename.Extra.Add(cand);

			if (Environment.GetEnvironmentVariable("IKRX_DUMP_VM_RAW") != null)
				System.IO.File.WriteAllText("vm_raw.lua", vm);

			// VM 里对 string.byte / table.concat / math.floor / xpcall … 的引用，全部改成
			// 「从表里取出来的短局部变量」，也就是 Luraph 开头那一句：
			//   local s,X,d,L,…=j[66],j[58],j[83],…
			List<string> exprs;
			List<int> wrappedIdx;
			vm = LibBind.Bind(vm, out exprs, out wrappedIdx);
			HashSet<int> wrapped = new HashSet<int>(wrappedIdx);

			if (Environment.GetEnvironmentVariable("IKRX_DUMP_BIND") != null)
				System.IO.File.WriteAllText("vm_bind.lua", string.Join("|", exprs) + "\n" + vm);

			// ---- 键位分配：1..127 打散 ----
			List<int> keys = new List<int>();
			for (int i = 1; i <= KeySpace; i++) keys.Add(i);
			Shuffled(keys, r);
			int ki = 0;

			// ---- 库成员：VM 真正取用的那些 + 补足到 86 个（都被 handler 的 j[k](...) 引用）----
			Dictionary<string, int> usedSlot = new Dictionary<string, int>();
			foreach (string e in exprs) usedSlot[e] = keys[ki++];

			HashSet<string> taken = new HashSet<string>(exprs);
			List<string> pool = Shuffled(new List<string>(Pool), r);
			List<string> fine = new List<string>();
			for (int i = 0; i < pool.Count && exprs.Count + fine.Count < LibCount; i++)
				if (!taken.Contains(pool[i])) fine.Add(pool[i]);

			Dictionary<string, int> fineSlot = new Dictionary<string, int>();
			foreach (string f in fine) fineSlot[f] = keys[ki++];

			List<int> numericKeys = new List<int>();
			for (int i = 0; i < NumericFuncs; i++) numericKeys.Add(keys[ki++]);

			// 所有库槽位：handler 轮流引用，保证每个成员都“用上”
			List<int> callSlots = new List<int>(usedSlot.Values);
			callSlots.AddRange(fineSlot.Values);
			Shuffled(callSlots, r);
			int cursor = 0;
			Func<int> TakeSlot = () => callSlots[cursor++ % callSlots.Count];

			// ---- 匿名函数（成员按洗牌后的顺序拼接）----
			List<string> members = new List<string>();
			List<string> alphaNames = new List<string>();
			Func<string> AnyMethod = () => alphaNames[r.Next(alphaNames.Count)];

			// 被包裹的库函数：表里同时放 [数字]=库函数 和 字母=function(x,...)return x[数字](...)end，
			// 调用点写成 j:字母(...) —— 表当 self 传进去，包裹函数再把参数原样转给库函数
			Dictionary<int, string> wrapName = new Dictionary<int, string>();
			foreach (int idx in wrappedIdx)
			{
				string wn = Name(r, used);
				wrapName[idx] = wn;

				// 包裹函数的形参：每轮从短名池里随机挑一个（只要不是 j）
				string p0 = WrapParam(r);
				members.Add(wn + "=function(" + p0 + ",...)return " + p0 + "[" + usedSlot[exprs[idx]] + "](...)end");
			}

			// VM 本体：形参 j 就是整张表，开头一句把要用的库成员取成短局部变量
			string prologue = LibBind.Prologue(exprs, usedSlot, wrapped);
			string giantBody = Rename.Locals(prologue + vm);

			// 包裹标记 -> j:字母(...)
			foreach (KeyValuePair<int, string> kv in wrapName)
				giantBody = giantBody.Replace(LibBind.Mark(kv.Key), "j:" + kv.Value);

			members.Add('[' + numericKeys[0].ToString() + "]=function(j,...)" + giantBody + "\nend");

			for (int i = 1; i < NumericFuncs; i++)
			{
				string[] p = Params(r);
				int weight = i == 1 ? r.Next(30, 45) : (i < 4 ? r.Next(6, 14) : r.Next(0, 3));
				members.Add('[' + numericKeys[i].ToString() + "]=" + NumericHelper(r, p, TakeSlot, weight));
			}

			// 入口：状态机壳子，最终把 VM 的返回值原样丢出去
			string entry = Name(r, used);
			alphaNames.Add(entry);
			// 入口本身也做成状态机：走完一圈后返回一个闭包，最外层 (...) 再把它调起来，
			// 闭包里才真正跑 VM —— 和 Luraph 的 :字母()(...) 语义一致
			members.Add(entry + "=function(j,...)local o,w,E=1,nil;while o do if o<=1 then "
				+ "if w==nil then return function(...)return j[" + numericKeys[0] + "](j)end;else o=nil;end;"
				+ "elseif o<=2 then o,E=j[" + numericKeys[1] + "](j,o);else o=nil;end;end end");

			// Luraph 里的「一行怪函数」：把第一个可变参数当表、第二个当下标；
			// 随机决定加不加、以及是 return 取值还是直接写 nil（两句都是死代码）
			int trait = r.Next(100) < 70 ? 1 : 0;
			if (trait == 1)
			{
				string tn = Name(r, used);
				members.Add(r.Next(2) == 0
					? tn + "=function(j,...)return(...)[...]end"
					: tn + "=function(j,...)(...)[...]=nil end");
				alphaNames.Add(tn);
			}

			for (int i = 1; i < NamedFuncs - wrappedIdx.Count - trait; i++)
			{
				string n = Name(r, used);
				string[] p = Params(r);
				members.Add(n + "=function(" + string.Join(",", p) + ")" + HandlerBody(r, p, TakeSlot, AnyMethod) + " end");
				alphaNames.Add(n);
			}

			// ---- 库成员也参与洗牌（真实样本里它们散落在任意位置）----
			foreach (KeyValuePair<string, int> kv in usedSlot)
				members.Add("[" + kv.Value + "]=" + Render(kv.Key));
			foreach (KeyValuePair<string, int> kv in fineSlot)
				members.Add("[" + kv.Value + "]=" + Render(kv.Key));

			Shuffled(members, r);

			sb.Append("return setmetatable({");
			for (int i = 0; i < members.Count; i++)
			{
				if (i > 0) sb.Append(',');

				// 成员末尾的 ';' 会和分隔符 ',' 拼成 ";,"，Lua 不认，先剪掉
				string m = members[i].TrimEnd();
				if (m.EndsWith(";")) m = m.Substring(0, m.Length - 1);

				sb.Append(m).Append(' ');
			}

			sb.Append("}, {}):").Append(entry).Append("()(...)");

			// 先把整段文本里已经用掉的标识符扫一遍：cand 只要出现过（说明被某个手写函数体
			// 的局部量占了），这次作废，外面会换一个字母重来
			string text = sb.ToString();
			if (Rename.Identifiers(text).Contains(TableParam)) return null;

			return Rename.Identifier(text, "j", TableParam);
		}
	}
}
