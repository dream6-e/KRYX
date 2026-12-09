using System;
using System.Collections.Generic;

namespace IronBrew2.Obfuscator
{
	// 一个够用的 Lua 5.1/Luau 词法器：认得短字符串、长字符串 [[..]]/[==[..]==]、-- 与 --[[ ]] 注释、
	// 数字（含 0x）、标识符、关键字、以及 `...` / `..` 这类多字符符号。
	// 只做「切分 + 原样切片」，不改写内容，所以不会破坏任何字面量。
	public enum LuaKind
	{
		Name,
		Keyword,
		Number,
		String,
		Symbol,
		Comment,
		Space
	}

	public struct LuaTok
	{
		public LuaKind Kind;
		public int Start;
		public int End;
	}

	public static class LuaLex
	{
		private static readonly HashSet<string> Keywords = new HashSet<string>
		{
			"and", "break", "do", "else", "elseif", "end", "false", "for", "function", "if", "in",
			"local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while"
		};

		public static bool IsKeyword(string w)
		{
			return Keywords.Contains(w);
		}

		public static string Text(string src, LuaTok t)
		{
			return src.Substring(t.Start, t.End - t.Start);
		}

		public static List<LuaTok> Tokens(string s)
		{
			List<LuaTok> list = new List<LuaTok>();
			int n = s.Length, i = 0;

			while (i < n)
			{
				char c = s[i];

				if (char.IsWhiteSpace(c))
				{
					int st = i;
					while (i < n && char.IsWhiteSpace(s[i])) i++;
					list.Add(new LuaTok { Kind = LuaKind.Space, Start = st, End = i });
					continue;
				}

				if (c == '-' && i + 1 < n && s[i + 1] == '-')
				{
					int st = i;
					int eq = 0, k = i + 2;

					if (k < n && s[k] == '[')
					{
						while (k + 1 + eq < n && s[k + 1 + eq] == '=') eq++;
						if (k + 1 + eq < n && s[k + 1 + eq] == '[')
						{
							string close = "]" + new string('=', eq) + "]";
							int e = s.IndexOf(close, k + 2 + eq, StringComparison.Ordinal);
							int end = e < 0 ? n : e + close.Length;
							list.Add(new LuaTok { Kind = LuaKind.Comment, Start = st, End = end });
							i = end;
							continue;
						}
					}

					int nl = s.IndexOf('\n', i);
					i = nl < 0 ? n : nl;
					list.Add(new LuaTok { Kind = LuaKind.Comment, Start = st, End = i });
					continue;
				}

				if (c == '"' || c == '\'')
				{
					int st = i++;
					while (i < n)
					{
						if (s[i] == '\\') { i += 2; continue; }
						if (s[i] == c) { i++; break; }
						if (s[i] == '\n') break;
						i++;
					}

					list.Add(new LuaTok { Kind = LuaKind.String, Start = st, End = Math.Min(i, n) });
					continue;
				}

				if (c == '[')
				{
					int eq = 0, k = i + 1;
					while (k < n && s[k] == '=') { eq++; k++; }

					if (k < n && s[k] == '[')
					{
						string close = "]" + new string('=', eq) + "]";
						int e = s.IndexOf(close, k + 1, StringComparison.Ordinal);
						int end = e < 0 ? n : e + close.Length;
						list.Add(new LuaTok { Kind = LuaKind.String, Start = i, End = end });
						i = end;
						continue;
					}
				}

				if (char.IsLetter(c) || c == '_')
				{
					int st = i;
					while (i < n && (char.IsLetterOrDigit(s[i]) || s[i] == '_')) i++;
					string word = s.Substring(st, i - st);
					list.Add(new LuaTok { Kind = Keywords.Contains(word) ? LuaKind.Keyword : LuaKind.Name, Start = st, End = i });
					continue;
				}

				if (char.IsDigit(c) || (c == '.' && i + 1 < n && char.IsDigit(s[i + 1])))
				{
					int st = i;
					while (i < n && (char.IsLetterOrDigit(s[i]) || s[i] == '.')) i++;
					list.Add(new LuaTok { Kind = LuaKind.Number, Start = st, End = i });
					continue;
				}

				if (c == '.' && i + 2 < n && s[i + 1] == '.' && s[i + 2] == '.')
				{
					list.Add(new LuaTok { Kind = LuaKind.Symbol, Start = i, End = i + 3 });
					i += 3;
					continue;
				}

				if (c == '.' && i + 1 < n && s[i + 1] == '.')
				{
					list.Add(new LuaTok { Kind = LuaKind.Symbol, Start = i, End = i + 2 });
					i += 2;
					continue;
				}

				list.Add(new LuaTok { Kind = LuaKind.Symbol, Start = i, End = i + 1 });
				i++;
			}

			return list;
		}
	}
}
