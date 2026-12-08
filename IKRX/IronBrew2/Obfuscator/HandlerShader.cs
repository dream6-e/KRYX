using System;
using System.Text;
using System.Text.RegularExpressions;

namespace IronBrew2.Obfuscator
{
	// 把 handler 从「一条直线语句」打散：
	//   1) 一个赋值拆成「先算到草稿表」+「再从草稿表取回」两段，中间值只以运行时才知道的键存在；
	//   2) 取回那一步的槽号是个依赖运行时表 + 当前 PC 的选择，看起来就是「从某个未知槽里读值」；
	//   3) 随机夹只写不读的垃圾写，让人分不清哪个槽才是这一步真用的。
	// 这样逐条语句做部分求值拿到的是半截语义，必须把运行时表一起解出来才有意义；
	// 每构建、甚至每次发射的形状都不一样，"提取一次、所有操作码通用"直接失效。
	// 这里刻意不产生 if/while 这类块：生成的代码之后还要过一遍控制流平坦化，
	// 那条流水线会把块搬位置（试过，搬完语义就错了）。
	public class HandlerShader
	{
		// 带 do/end/if/for 这些结构体的 handler 不做拆分（只做指纹打散），避免切错块
		private static readonly Regex Complex = new Regex(
			@"\b(end|then|do|for|while|function|repeat|until|if|else|elseif|return|break|goto)\b|['""]|--");

		private readonly Random _r;
		private readonly string _q;
		private readonly string _sp;

		// 临时值只占 1..12，垃圾只用 13..24：两段不重叠，垃圾永远踩不到正在用的中间值
		private const int TempTop = 12;

		public HandlerShader(Random r, string qName, string spName)
		{
			_r = r;
			_q = qName;
			_sp = spName;
		}

		private string V(int i) => _q + "[" + i + "]";
		private string T(int i) => _sp + "[" + _q + "[" + i + "]]";

		public string Shape(string body)
		{
			string t = body.Trim();
			if (t.Length == 0)
				return body;

			if (Complex.IsMatch(t))
				return Polish(t);

			// 语句既可能用 ";" 分隔，也可能直接换行（handler 里两种写法都有）；
			// 换行不切的话，两句话会被当成一条赋值，右值会把后面的语句一起吞掉
			StringBuilder sb = new StringBuilder();
			foreach (string raw in t.Split(new[] { ';', '\n', '\r' }, StringSplitOptions.RemoveEmptyEntries))
			{
				string s = raw.Trim();
				if (s.Length == 0)
					continue;

				sb.Append(Stmt(s));
			}

			return sb.ToString();
		}

		// 顶层赋值号的位置（跳过 [] () {} 里的、以及 == ~= <= >= 这些）
		private static int TopLevelAssign(string s)
		{
			int depth = 0;
			for (int i = 0; i < s.Length; i++)
			{
				char c = s[i];
				if (c == '[' || c == '(' || c == '{') depth++;
				else if (c == ']' || c == ')' || c == '}') depth--;
				else if (c == '=' && depth == 0)
				{
					char prev = i > 0 ? s[i - 1] : ' ';
					char next = i + 1 < s.Length ? s[i + 1] : ' ';
					if (next == '=' || prev == '=' || prev == '~' || prev == '<' || prev == '>')
						continue;
					return i;
				}
			}

			return -1;
		}

		private static bool TopLevelComma(string s)
		{
			int depth = 0;
			foreach (char c in s)
			{
				if (c == '[' || c == '(' || c == '{') depth++;
				else if (c == ']' || c == ')' || c == '}') depth--;
				else if (c == ',' && depth == 0) return true;
			}

			return false;
		}

		private string Stmt(string s)
		{
			// local 声明、多赋值都原样保留：把 local 挪进分支会改作用域
			if (s.StartsWith("local") || s.Contains("local "))
				return s + ";";

			int eq = TopLevelAssign(s);
			if (eq <= 0)
				return s + ";";

			string lhs = s.Substring(0, eq).Trim();
			string rhs = s.Substring(eq + 1).Trim();
			if (lhs.Length == 0 || rhs.Length == 0 || TopLevelComma(lhs))
				return s + ";";

			int k1 = _r.Next(1, TempTop + 1);

			// 一个赋值拆成两步：先算到草稿槽（槽号是运行时才知道的值），再从草稿槽取回来写进目标。
			StringBuilder sb = new StringBuilder();
			sb.Append(T(k1)).Append('=').Append(rhs).Append(';');

			// 取回那一步的槽号本身是个依赖运行时状态的选择（两条路读同一个槽）：
			// 静态看到的是「从某个未知槽里取了个值」，要用它就得先把运行时表解出来。
			// 注意别在这里再加中转语句：Lua 5.1 单函数控制结构长度有上限，
			// 大脚本（md5/sha）的产物已经贴着那条线了。
			sb.Append(lhs).Append('=').Append(_sp).Append("[(").Append(Cond()).Append(" and ")
			  .Append(V(k1)).Append(" or ").Append(_q).Append('[').Append(k1).Append("])];");

			// 垃圾写一些「看起来像真的草稿槽」的槽位，读的人分不清哪个才是这一步用的
			if (_r.Next(3) == 0)
				sb.Append(Junk());

			return sb.ToString();
		}

		private string Cond()
		{
			int a = _r.Next(TempTop + 1, 25), b = _r.Next(TempTop + 1, 25);

			switch (_r.Next(4))
			{
				case 0: return "(" + V(a) + ">InstrPoint)";
				case 1: return "(InstrPoint<" + V(a) + ")";
				case 2: return "(not(" + V(a) + "<=" + V(b) + "))";
				default: return "(" + V(a) + "~=InstrPoint)";
			}
		}

		// 只写不读的垃圾：踩不到任何在用的东西，也永远不会让程序出错
		private string Junk()
		{
			int k = _r.Next(TempTop + 1, 25), m = _r.Next(TempTop + 1, 25), n = _r.Next(TempTop + 1, 25);

			switch (_r.Next(3))
			{
				case 0: return T(k) + "=" + V(m) + ";";
				case 1: return T(k) + "=" + T(m) + ";";
				default: return T(k) + "=" + V(k) + ";";
			}
		}

		// 结构体 handler 只打散指纹：取指那行的写法每次都不一样
		private string Polish(string s)
		{
			if (_r.Next(2) == 0)
				s = s.Replace("InstrPoint=InstrPoint+1", "InstrPoint=1+InstrPoint")
					 .Replace("InstrPoint = InstrPoint + 1", "InstrPoint = 1 + InstrPoint");

			return s;
		}
	}
}
