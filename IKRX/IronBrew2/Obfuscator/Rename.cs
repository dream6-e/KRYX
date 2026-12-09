using System;
using System.Collections.Generic;
using System.Text;

namespace IronBrew2.Obfuscator
{
	// darklua 的 rename_variables 用的是 a..z A..Z _ 0..9 这套字母表，
	// 一个作用域里局部变量超过 53 个之后就会吐出 `a0`、`B3` 这种带数字的名字。
	// 这里自己实现一遍：只重命名「局部量」，字母表只有 a..z / A..Z，
	// 大写用完就进位成 aa、ab…… 永远不会出现数字。
	public static class Rename
	{
		private const string Alphabet = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

		private static readonly HashSet<string> Keywords = new HashSet<string>
		{
			"and", "break", "do", "else", "elseif", "end", "false", "for", "function", "if", "in",
			"local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while"
		};

		// VM 模板里按名字访问的全局（这几个由外壳以局部变量注入，其余是标准库）
		private static readonly HashSet<string> Keep = new HashSet<string>
		{
			"string", "table", "math", "bit", "print", "getfenv", "setfenv", "setmetatable", "getmetatable",
			"select", "unpack", "tonumber", "tostring", "type", "next", "pairs", "ipairs", "rawget", "rawset",
			"rawequal", "pcall", "xpcall", "error", "assert", "require", "loadstring", "load", "dofile",
			"collectgarbage", "os", "io", "coroutine", "debug", "_ENV", "_G", "self", "arg", "print"
		};

		private enum Kind
		{
			Name,
			Keyword,
			Number,
			String,
			Symbol,
			Comment,
			Space
		}

		private struct Tok
		{
			public Kind Kind;
			public int Start;
			public int End;
		}

		private static List<Tok> Lex(string s)
		{
			List<Tok> list = new List<Tok>();
			int n = s.Length, i = 0;

			while (i < n)
			{
				char c = s[i];

				if (char.IsWhiteSpace(c))
				{
					int st = i;
					while (i < n && char.IsWhiteSpace(s[i])) i++;
					list.Add(new Tok { Kind = Kind.Space, Start = st, End = i });
					continue;
				}

				if (c == '-' && i + 1 < n && s[i + 1] == '-')
				{
					int st = i;
					// 长注释 --[[ ... ]] / --[==[ ... ]==]
					int eq = 0, k = i + 2;
					if (k < n && s[k] == '[')
					{
						while (k + 1 + eq < n && s[k + 1 + eq] == '=') eq++;
						if (k + 1 + eq < n && s[k + 1 + eq] == '[')
						{
							string close = "]" + new string('=', eq) + "]";
							int e = s.IndexOf(close, k + 2 + eq, StringComparison.Ordinal);
							int end = e < 0 ? n : e + close.Length;
							list.Add(new Tok { Kind = Kind.Comment, Start = st, End = end });
							i = end;
							continue;
						}
					}

					int nl = s.IndexOf('\n', i);
					i = nl < 0 ? n : nl;
					list.Add(new Tok { Kind = Kind.Comment, Start = st, End = i });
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

					list.Add(new Tok { Kind = Kind.String, Start = st, End = Math.Min(i, n) });
					continue;
				}

				if (c == '[')
				{
					int eq = 0, k = i + 1;
					while (k < n && s[k] == '=') { eq++; k++; }

					if (k < n && s[k] == '[' && eq >= 0)
					{
						int st = i;
						string close = "]" + new string('=', eq) + "]";
						int e = s.IndexOf(close, k + 1, StringComparison.Ordinal);
						int end = e < 0 ? n : e + close.Length;
						list.Add(new Tok { Kind = Kind.String, Start = st, End = end });
						i = end;
						continue;
					}
				}

				if (char.IsLetter(c) || c == '_')
				{
					int st = i;
					while (i < n && (char.IsLetterOrDigit(s[i]) || s[i] == '_')) i++;
					string word = s.Substring(st, i - st);
					list.Add(new Tok { Kind = Keywords.Contains(word) ? Kind.Keyword : Kind.Name, Start = st, End = i });
					continue;
				}

				if (char.IsDigit(c) || (c == '.' && i + 1 < n && char.IsDigit(s[i + 1])))
				{
					int st = i;
					while (i < n && (char.IsLetterOrDigit(s[i]) || s[i] == '.' || s[i] == 'x' || s[i] == 'X')) i++;
					list.Add(new Tok { Kind = Kind.Number, Start = st, End = i });
					continue;
				}

				if (c == '.' && i + 2 < n && s[i + 1] == '.' && s[i + 2] == '.')
				{
					list.Add(new Tok { Kind = Kind.Symbol, Start = i, End = i + 3 });
					i += 3;
					continue;
				}

				if (c == '.' && i + 1 < n && s[i + 1] == '.')
				{
					list.Add(new Tok { Kind = Kind.Symbol, Start = i, End = i + 2 });
					i += 2;
					continue;
				}

				list.Add(new Tok { Kind = Kind.Symbol, Start = i, End = i + 1 });
				i++;
			}

			return list;
		}

		private static string NewName(int index)
		{
			// 0 -> "a" … 51 -> "Z" … 52 -> "aa" …
			string s = "";
			int v = index;

			do
			{
				s = Alphabet[v % Alphabet.Length] + s;
				v = v / Alphabet.Length - 1;
			}
			while (v >= 0);

			return s;
		}

		public static string Locals(string src)
		{
			List<Tok> toks = Lex(src);
			Dictionary<string, string> map = new Dictionary<string, string>();
			int next = 0;

			for (int i = 0; i < toks.Count; i++)
			{
				if (toks[i].Kind != Kind.Name) continue;

				string name = src.Substring(toks[i].Start, toks[i].End - toks[i].Start);
				if (Keep.Contains(name) || map.ContainsKey(name)) continue;

				// 字段访问 a.b / a:b 里的 b 不是变量
				int p = PrevSignificant(toks, i);
				if (p >= 0 && toks[p].Kind == Kind.Symbol)
				{
					char pc = src[toks[p].Start];
					if (pc == '.' || pc == ':') continue;
				}

				// 表构造器里的 { key = ... } 键名不是变量
				if (IsFieldKey(src, toks, i)) continue;

				// 跳过 "j"（外壳把整张表当第一个形参 j 传进来，别在 VM 体里遮蔽它），
				// 以及 do / in / or / if / end 这些撞上关键字的短名
				while (NewName(next) == "j" || Keywords.Contains(NewName(next))) next++;

				map[name] = NewName(next++);
			}

			StringBuilder sb = new StringBuilder(src.Length);
			for (int i = 0; i < toks.Count; i++)
			{
				Tok t = toks[i];
				if (t.Kind == Kind.Name)
				{
					string name = src.Substring(t.Start, t.End - t.Start);
					string repl;
					sb.Append(map.TryGetValue(name, out repl) ? repl : name);
				}
				else
				{
					sb.Append(src, t.Start, t.End - t.Start);
				}
			}

			return sb.ToString();
		}

		private static int PrevSignificant(List<Tok> toks, int i)
		{
			for (int k = i - 1; k >= 0; k--)
				if (toks[k].Kind != Kind.Space && toks[k].Kind != Kind.Comment)
					return k;

			return -1;
		}

		private static int NextSignificant(List<Tok> toks, int i)
		{
			for (int k = i + 1; k < toks.Count; k++)
				if (toks[k].Kind != Kind.Space && toks[k].Kind != Kind.Comment)
					return k;

			return -1;
		}

		private static bool IsFieldKey(string src, List<Tok> toks, int i)
		{
			// name 后面紧跟 '='，且前面是 '{' / ',' / ';'，且在花括号里 —— 当作键名
			int nx = NextSignificant(toks, i);
			if (nx < 0) return false;
			if (toks[nx].Kind != Kind.Symbol || src[toks[nx].Start] != '=') return false;

			int pv = PrevSignificant(toks, i);
			if (pv < 0) return false;
			if (toks[pv].Kind != Kind.Symbol) return false;

			char pc = src[toks[pv].Start];
			if (pc != '{' && pc != ',' && pc != ';') return false;

			// 还在花括号里才算（花括号只可能是表构造器）
			int depth = 0;
			for (int k = 0; k < i; k++)
			{
				if (toks[k].Kind != Kind.Symbol) continue;
				char c = src[toks[k].Start];
				if (c == '{') depth++;
				else if (c == '}') depth--;
			}

			return depth > 0;
		}
	}
}
