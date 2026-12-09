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
		// 名字顺序直接照抄 Luraph 15.2 第一个函数（`[87]`）：
		//   形参  j,o,w,E,Z,h,Y,U,e,f,O,T,n,s,X,d,L,M,G,z,W,v,F
		//   紧接着的 local  s,X,d,L,M,G,z,W,v,F,C,D,I,g,_,r,m,K
		// 合起来就是下面这条序列；再往后接样本里另一条大 local 列表
		// （R,q,t,i,Q,V,b,J,k,l,u,A,x,C,H,B,a,y），凑够 49 个。
		// 约定：所有作用域都从这条序列的开头依次取名，所以整份产物里
		// 形参永远是 j,o,w,E,Z,…，local 永远从 o 开始（跳过保留的 j），
		// 不会再冒出 z,x,c,v,b / a,s,d,f 那种毫无规律的搭配。
		private static readonly string[] Order =
		{
			"j", "o", "w", "E", "Z", "h", "Y", "U", "e", "f", "O", "T", "n", "s", "X", "d",
			"L", "M", "G", "z", "W", "v", "F", "C", "D", "I", "g", "_", "r", "m", "K",
			"R", "q", "t", "i", "Q", "V", "b", "J", "k", "l", "u", "A", "x", "c", "H", "B", "a", "y"
		};

		private const string Alphabet = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

		private static readonly HashSet<string> Keywords = new HashSet<string>
		{
			"and", "break", "do", "else", "elseif", "end", "false", "for", "function", "if", "in",
			"local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while"
		};

		// 外壳表形参这个名字本轮是随机的，构建前塞进来：既不能被当成局部量改名，
		// 也不能被别的局部量遮住（否则 giantBody 里 `名字[..]` 会指向一个局部量）。
		public static readonly HashSet<string> Extra = new HashSet<string>();

		// VM 模板里按名字访问的全局（这几个由外壳以局部变量注入，其余是标准库）
		private static readonly HashSet<string> Keep = new HashSet<string>
		{
			"string", "table", "math", "bit", "print", "getfenv", "setfenv", "setmetatable", "getmetatable",
			"select", "unpack", "tonumber", "tostring", "type", "next", "pairs", "ipairs", "rawget", "rawset",
			"rawequal", "pcall", "xpcall", "error", "assert", "require", "loadstring", "load", "dofile",
			"collectgarbage", "os", "io", "coroutine", "debug", "_ENV", "_G", "self", "arg", "j"
		};

		private static bool Reserved(string name) => Keep.Contains(name) || Extra.Contains(name);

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

		private sealed class Frame
		{
			public List<KeyValuePair<string, int>> Decl = new List<KeyValuePair<string, int>>();
			public bool AwaitDo;
		}

		// 名字池：先 15.2 顺序里的单字母，再同一个顺序加后缀 I 的两个字母（jI,oI,wI,EI,…），
		// 实在不够才用两个字母的其它组合。**最长两个字符**，不会出现 xIII 那种三级后缀。
		// 每轮把名字顺序洗一遍：形态不变（单字母 → 单字母+I → 两字母，最长两个字符），
		// 但具体哪几个名字落到哪些变量上，每次构建都不一样。
		private static string[] ShuffledOrder()
		{
			string[] a = (string[])Order.Clone();
			Random r = new Random();

			for (int i = a.Length - 1; i > 0; i--)
			{
				int j = r.Next(i + 1);
				string t = a[i]; a[i] = a[j]; a[j] = t;
			}

			return a;
		}

		private static List<string> BuildPool(HashSet<string> banned)
		{
			List<string> pool = new List<string>();
			string[] Order = ShuffledOrder();

			foreach (string n in Order)
				if (n != "j" && !banned.Contains(n)) pool.Add(n);

			foreach (string n in Order)
			{
				string s = n + "I";
				if (!banned.Contains(s)) pool.Add(s);
			}

			foreach (string a in Order)
				foreach (string b in Order)
				{
					string s = a + b;
					if (b == "I" || banned.Contains(s)) continue;
					pool.Add(s);
				}

			return pool;
		}

		private static string Text(string src, Tok t)
		{
			return src.Substring(t.Start, t.End - t.Start);
		}

		private static bool IsSymbol(string src, List<Tok> toks, int i, char c)
		{
			return i >= 0 && i < toks.Count && toks[i].Kind == Kind.Symbol
				&& toks[i].End - toks[i].Start == 1 && src[toks[i].Start] == c;
		}

		// 这一处 Name 是不是「字段名 / 表构造器的键名」（这些不是变量，不参与改名）
		private static bool NotVariable(string src, List<Tok> toks, int i)
		{
			int p = PrevSignificant(toks, i);
			if (p >= 0 && toks[p].Kind == Kind.Symbol)
			{
				char pc = src[toks[p].Start];
				if (pc == '.' || pc == ':') return true;
			}

			return IsFieldKey(src, toks, i);
		}

		public static string Locals(string src)
		{
			List<Tok> toks = Lex(src);

			// ---- 第一遍：做作用域分析，算出每个原始名字「可见的区间」 ----
			// 帧：函数 / if / for / while / do / repeat 各占一层；local、形参、循环变量记在声明它的那一层。
			// 一层结束时，把层里所有声明的可见区间延长到这一层的 end。
			Dictionary<string, KeyValuePair<int, int>> live = new Dictionary<string, KeyValuePair<int, int>>();
			List<Frame> frames = new List<Frame>();
			frames.Add(new Frame());

			Action<string, int> declare = (name, at) =>
			{
				if (Reserved(name)) return;
				frames[frames.Count - 1].Decl.Add(new KeyValuePair<string, int>(name, at));
			};

			for (int i = 0; i < toks.Count; i++)
			{
				Tok t = toks[i];
				if (t.Kind == Kind.Space || t.Kind == Kind.Comment) continue;

				if (t.Kind == Kind.Keyword)
				{
					string kw = Text(src, t);

					switch (kw)
					{
						case "function":
						{
							// function [名](参数…) —— 参数属于新的一层
							frames.Add(new Frame());
							int k = NextSignificant(toks, i);
							// 具名函数 function 名(…)：名字本身属于外层，跳过它找 "("
							if (k >= 0 && toks[k].Kind == Kind.Name) k = NextSignificant(toks, k);
							if (IsSymbol(src, toks, k, '('))
							{
								for (k = NextSignificant(toks, k); k >= 0 && k < toks.Count; k = NextSignificant(toks, k))
								{
									if (IsSymbol(src, toks, k, ')')) break;
									if (toks[k].Kind == Kind.Name) declare(Text(src, toks[k]), k);
								}
							}
							break;
						}

						case "local":
						{
							int n1 = NextSignificant(toks, i);
							if (n1 < 0) break;

							// local function f(...)：f 先声明，函数体再开新层
							if (toks[n1].Kind == Kind.Keyword && Text(src, toks[n1]) == "function")
							{
								int n2 = NextSignificant(toks, n1);
								if (n2 >= 0 && toks[n2].Kind == Kind.Name) declare(Text(src, toks[n2]), n2);
								break;
							}

							for (int k = n1; k >= 0 && k < toks.Count; k = NextSignificant(toks, k))
							{
								if (toks[k].Kind != Kind.Name) break;
								declare(Text(src, toks[k]), k);


								int nx = NextSignificant(toks, k);
								if (IsSymbol(src, toks, nx, ',')) { k = nx; continue; }
								break;
							}
							break;
						}

						case "if":
							frames.Add(new Frame());
							break;

						case "else":
						case "elseif":
						{
							// 分支之间换一层：上一支结束，新一支重新开
							if (frames.Count > 1) Close(frames, live, i);
							frames.Add(new Frame());
							break;
						}

						case "for":
						{
							frames.Add(new Frame());
							frames[frames.Count - 1].AwaitDo = true;
							for (int k = NextSignificant(toks, i); k >= 0 && k < toks.Count; k = NextSignificant(toks, k))
							{
								if (toks[k].Kind != Kind.Name) break;
								declare(Text(src, toks[k]), k);
								int nx = NextSignificant(toks, k);
								if (IsSymbol(src, toks, nx, ',')) { k = nx; continue; }
								break;
							}
							break;
						}

						case "while":
							frames.Add(new Frame());
							frames[frames.Count - 1].AwaitDo = true;
							break;

						case "do":
						{
							// for/while 自己的 do 不再开层
							Frame top = frames[frames.Count - 1];
							if (top.AwaitDo) top.AwaitDo = false;
							else frames.Add(new Frame());
							break;
						}

						case "repeat":
							frames.Add(new Frame());
							break;

						case "until":
						case "end":
							if (frames.Count > 1) Close(frames, live, i);
							break;
					}

					continue;
				}

				if (t.Kind != Kind.Name) continue;
				// 只是用到了这个名字，什么都不用做（可见区间在声明时就算好了）
			}

			// 收尾：把剩下的层（含最外层）全部关掉，最外层关到源码末尾
			while (frames.Count > 0) Close(frames, live, toks.Count - 1);

			// ---- 第二遍：按区间给名字染色，区间不重叠的就复用同一个短名 ----
			HashSet<string> globals = new HashSet<string>();
			for (int i = 0; i < toks.Count; i++)
			{
				if (toks[i].Kind != Kind.Name) continue;
				string name = Text(src, toks[i]);
				if (Reserved(name) || live.ContainsKey(name)) continue;
				if (NotVariable(src, toks, i)) continue;
				globals.Add(name);
			}

			HashSet<string> banned = new HashSet<string>(Keep);
			foreach (string x in Extra) banned.Add(x);
			banned.Add("j");
			foreach (string kw in Keywords) banned.Add(kw);
			foreach (string g in globals) banned.Add(g);

			List<string> pool = BuildPool(banned);

			List<KeyValuePair<string, KeyValuePair<int, int>>> order =
				new List<KeyValuePair<string, KeyValuePair<int, int>>>(live);
			order.Sort((a, b) => a.Value.Key != b.Value.Key ? a.Value.Key.CompareTo(b.Value.Key) : a.Value.Value.CompareTo(b.Value.Value));

			Dictionary<string, string> map = new Dictionary<string, string>();
			List<KeyValuePair<string, int>> taken = new List<KeyValuePair<string, int>>();   // 已分配：新名 -> 区间终点

			foreach (KeyValuePair<string, KeyValuePair<int, int>> kv in order)
			{
				int st = kv.Value.Key, en = kv.Value.Value;
				string pick = null;

				for (int pi = 0; pi < pool.Count && pick == null; pi++)
				{
					string cand = pool[pi];
					bool clash = false;

					foreach (KeyValuePair<string, int> u in taken)
						if (u.Value >= st && u.Key == cand) { clash = true; break; }

					if (!clash) pick = cand;
				}

				if (pick == null) pick = pool[0];   // 理论上到不了

				map[kv.Key] = pick;
				taken.Add(new KeyValuePair<string, int>(pick, en));
			}

			StringBuilder sb = new StringBuilder(src.Length);
			for (int i = 0; i < toks.Count; i++)
			{
				Tok t = toks[i];
				if (t.Kind == Kind.Name)
				{
					string name = Text(src, t);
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

		// 源码里出现过的所有标识符（跳过字符串 / 长字符串 / 注释）
		public static HashSet<string> Identifiers(string src)
		{
			HashSet<string> set = new HashSet<string>();
			foreach (Tok t in Lex(src))
				if (t.Kind == Kind.Name) set.Add(src.Substring(t.Start, t.End - t.Start));
			return set;
		}

		// 把源码里所有「独立的」标识符 from 换成 to：字符串 / 长字符串 / 注释里的字符不动。
		// payload 是 base85 密文，字母表里什么字母都有，只能靠词法来区分。
		public static string Identifier(string src, string from, string to)
		{
			List<Tok> toks = Lex(src);
			StringBuilder sb = new StringBuilder(src.Length);
			int at = 0;

			foreach (Tok t in toks)
			{
				sb.Append(src, at, t.Start - at);
				string txt = src.Substring(t.Start, t.End - t.Start);
				sb.Append(t.Kind == Kind.Name && txt == from ? to : txt);
				at = t.End;
			}

			sb.Append(src, at, src.Length - at);
			return sb.ToString();
		}

		private static void Close(List<Frame> frames, Dictionary<string, KeyValuePair<int, int>> live, int at)
		{
			Frame f = frames[frames.Count - 1];
			frames.RemoveAt(frames.Count - 1);

			foreach (KeyValuePair<string, int> d in f.Decl)
			{
				KeyValuePair<int, int> old;
				if (live.TryGetValue(d.Key, out old))
					live[d.Key] = new KeyValuePair<int, int>(Math.Min(old.Key, d.Value), Math.Max(old.Value, at));
				else
					live[d.Key] = new KeyValuePair<int, int>(d.Value, at);
			}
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
