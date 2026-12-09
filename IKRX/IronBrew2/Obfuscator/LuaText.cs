using System.Text;

namespace IronBrew2.Obfuscator
{
	// 生成器拼代码时是按片段直接首尾相接的（handler 体本身可能以 ";" 收尾，
	// 后面又紧跟取指片段 "InstrPoint=InstrPoint+1;Inst=Instr[InstrPoint];"），
	// 于是会出现 ";;"。Lua 5.1 的语法是 chunk ::= {stat [';']}，空语句非法，
	// luac 会报 "unexpected symbol near ';'"。
	// 这里只做一件事：把相邻的空语句折叠掉（字符串、长括号、注释里的 ";" 原样保留）。
	public static class LuaText
	{
		public static string CollapseEmptyStatements(string s)
		{
			StringBuilder sb = new StringBuilder(s.Length);
			int i = 0, n = s.Length;
			char last = '\0';

			while (i < n)
			{
				char c = s[i];

				// 短字符串
				if (c == '"' || c == '\'')
				{
					int j = ScanQuoted(s, i);
					sb.Append(s, i, j - i);
					last = c;
					i = j;
					continue;
				}

				// 注释（可能是长注释）
				if (c == '-' && i + 1 < n && s[i + 1] == '-')
				{
					int j = i + 2;
					if (LongBracketOpen(s, j, out int level))
					{
						int close = LongBracketClose(s, j, level);
						j = close < 0 ? n : close;
					}
					else
					{
						while (j < n && s[j] != '\n') j++;
					}

					sb.Append(s, i, j - i);
					i = j;
					continue;
				}

				// 长字符串
				if (c == '[' && LongBracketOpen(s, i, out int lv))
				{
					int close = LongBracketClose(s, i, lv);
					int j = close < 0 ? n : close;
					sb.Append(s, i, j - i);
					last = ']';
					i = j;
					continue;
				}

				if (c == ';')
				{
					// 左边最近的有效字符也是 ';' → 这条是空语句，丢掉
					if (last == ';') { i++; continue; }
					sb.Append(c);
					last = ';';
					i++;
					continue;
				}

				if (!char.IsWhiteSpace(c))
					last = c;

				sb.Append(c);
				i++;
			}

			return sb.ToString();
		}

		private static int ScanQuoted(string s, int start)
		{
			char q = s[start];
			int i = start + 1, n = s.Length;

			while (i < n)
			{
				char c = s[i];
				if (c == '\\') { i += 2; continue; }
				if (c == q) return i + 1;
				if (c == '\n') return i;   // 未闭合，交给后面的语法检查
				i++;
			}

			return n;
		}

		// "[", "[=", "[==", ... 后面紧跟 "["
		private static bool LongBracketOpen(string s, int at, out int level)
		{
			level = -1;
			if (at >= s.Length || s[at] != '[') return false;

			int i = at + 1, n = s.Length, eq = 0;
			while (i < n && s[i] == '=') { eq++; i++; }
			if (i >= n || s[i] != '[') return false;

			level = eq;
			return true;
		}

		// 从长括号的 "[" 处开始，返回 "]...]" 之后的下标；找不到返回 -1
		private static int LongBracketClose(string s, int at, int level)
		{
			int contentStart = at + level + 2;
			int n = s.Length;

			for (int i = contentStart; i < n; i++)
			{
				if (s[i] != ']') continue;

				int eq = 0;
				while (i + 1 + eq < n && s[i + 1 + eq] == '=') eq++;
				if (eq != level) continue;
				if (i + 1 + level >= n || s[i + 1 + level] != ']') continue;

				return i + level + 2;
			}

			return -1;
		}
	}
}
