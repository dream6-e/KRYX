using System;
using System.Collections.Generic;
using System.Text;

namespace IronBrew2.Obfuscator
{
	// 最后一步的「dense」压缩：照 Luraph 15.2 的排版来 ——
	//   语句与语句之间一律用 ';' 隔开（而不是靠空格/换行），
	//   其余地方只保留「不写就会粘成一个 token」的空格。
	// 例：local a=function()return 1 end;local b=2;if a()then b=b+1 end;return b;
	//
	// 语句边界靠一个够用的 Lua 5.1 递归下降解析器找出来（只解析、不改语义），
	// 解析不动就退回「只把换行换成空格」，绝不冒险改坏产物。
	public static class Minify
	{
		public static string Dense(string src)
		{
			List<string> t;
			try
			{
				t = Tokens(src);
			}
			catch (Exception)
			{
				return src.Replace("\r", " ").Replace("\n", " ");
			}

			if (t.Count == 0) return "";

			bool[] semi = new bool[t.Count];

			try
			{
				new Parser(t, semi).Chunk();
			}
			catch (Exception ex)
			{
				if (Environment.GetEnvironmentVariable("IKRX_DBG_MINIFY") != null)
					Console.Error.WriteLine("[minify] 解析失败，退回保守模式: " + ex.Message);
				return src.Replace("\r", " ").Replace("\n", " ");
			}

			StringBuilder sb = new StringBuilder(src.Length);
			string prev = null;

			for (int i = 0; i < t.Count; i++)
			{
				string cur = t[i];

				if (cur == ";" && prev == ";") continue;   // 5.1 不认空语句

				if (prev != null && NeedSpace(prev, cur)) sb.Append(' ');

				sb.Append(cur);

				if (semi[i] && i + 1 < t.Count && t[i + 1] != ";")
				{
					sb.Append(';');
					cur = ";";
				}

				prev = cur;
			}

			return sb.ToString();
		}

		// 词法切片 + 把 <= >= == ~= 这些双字符运算符合成一个 token
		private static List<string> Tokens(string src)
		{
			List<LuaTok> all = LuaLex.Tokens(src);
			List<string> raw = new List<string>(all.Count);

			foreach (LuaTok k in all)
				if (k.Kind != LuaKind.Space && k.Kind != LuaKind.Comment)
					raw.Add(LuaLex.Text(src, k));

			List<string> t = new List<string>(raw.Count);
			for (int i = 0; i < raw.Count; i++)
			{
				string a = raw[i];
				if (i + 1 < raw.Count && raw[i + 1] == "=" &&
					(a == "<" || a == ">" || a == "=" || a == "~"))
				{
					t.Add(a + "=");
					i++;
					continue;
				}
				t.Add(a);
			}

			return t;
		}

		// 只有这些位置必须留一个空格，其余全去掉
		private static bool NeedSpace(string a, string b)
		{
			char ca = a[a.Length - 1], cb = b[0];

			bool wa = char.IsLetterOrDigit(ca) || ca == '_';
			bool wb = char.IsLetterOrDigit(cb) || cb == '_';

			if (wa && wb) return true;                                // local a / return 1 / and b
			if (char.IsDigit(ca) && cb == '.') return true;            // 1 .. 2 不能粘成 1..2
			if (ca == '-' && cb == '-') return true;                   // a - -b 不能变成注释
			if (ca == '[' && (cb == '[' || cb == '=')) return true;    // t[ [=[x]=] ] 不能变成长括号
			return false;
		}

		private sealed class Parser
		{
			private readonly List<string> _t;
			private readonly bool[] _semi;
			private int _p;

			public Parser(List<string> toks, bool[] semi)
			{
				_t = toks;
				_semi = semi;
			}

			private string Peek(int k = 0)
			{
				int i = _p + k;
				return i < _t.Count ? _t[i] : "";
			}

			private bool Accept(string w)
			{
				if (Peek() != w) return false;
				_p++;
				return true;
			}

			private void Expect(string w)
			{
				if (!Accept(w)) throw new Exception("expect " + w + " got " + Peek() + " @" + _p);
			}

			private void MarkEnd()
			{
				if (_p > 0) _semi[_p - 1] = true;
			}

			private static bool IsNameTok(string s)
			{
				if (s.Length == 0) return false;
				char c = s[0];
				if (!(char.IsLetter(c) || c == '_')) return false;
				return !LuaLex.IsKeyword(s);
			}

			private bool IsName(int k = 0)
			{
				int i = _p + k;
				return i < _t.Count && IsNameTok(_t[i]);
			}

			// ---- 语句 ----

			public void Chunk()
			{
				Block();
				if (_p < _t.Count) throw new Exception("trailing @" + _p);
			}

			private void Block()
			{
				while (_p < _t.Count)
				{
					string w = Peek();
					if (w == "end" || w == "else" || w == "elseif" || w == "until") return;
					Statement();
				}
			}

			private void Statement()
			{
				string w = Peek();

				switch (w)
				{
					case ";":
						_p++;
						return;

					case "do":
						_p++;
						Block();
						Expect("end");
						MarkEnd();
						return;

					case "while":
						_p++;
						Exp();
						Expect("do");
						Block();
						Expect("end");
						MarkEnd();
						return;

					case "repeat":
						_p++;
						Block();
						Expect("until");
						Exp();
						MarkEnd();
						return;

					case "if":
					{
						_p++;
						Exp();
						Expect("then");
						Block();
						while (Peek() == "elseif")
						{
							_p++;
							Exp();
							Expect("then");
							Block();
						}
						if (Accept("else")) Block();
						Expect("end");
						MarkEnd();
						return;
					}

					case "for":
					{
						_p++;
						if (!IsName()) throw new Exception("for name");
						_p++;
						if (Accept("="))
						{
							Exp();
							Expect(",");
							Exp();
							if (Accept(",")) Exp();
						}
						else
						{
							while (Accept(","))
							{
								if (!IsName()) throw new Exception("for name");
								_p++;
							}
							Expect("in");
							ExpList();
						}
						Expect("do");
						Block();
						Expect("end");
						MarkEnd();
						return;
					}

					case "function":
					{
						_p++;
						if (!IsName()) throw new Exception("func name");
						_p++;
						while (Accept("."))
						{
							if (!IsName()) throw new Exception("func name");
							_p++;
						}
						if (Accept(":"))
						{
							if (!IsName()) throw new Exception("func name");
							_p++;
						}
						FuncBody();
						MarkEnd();
						return;
					}

					case "local":
					{
						_p++;
						if (Accept("function"))
						{
							if (!IsName()) throw new Exception("local function");
							_p++;
							FuncBody();
							MarkEnd();
							return;
						}

						if (!IsName()) throw new Exception("local name @" + _p);
						_p++;
						while (Accept(","))
						{
							if (!IsName()) throw new Exception("local name @" + _p);
							_p++;
						}
						if (Accept("=")) ExpList();
						MarkEnd();
						return;
					}

					case "return":
					{
						_p++;
						if (_p < _t.Count && Peek() != "end" && Peek() != "else" && Peek() != "elseif" && Peek() != "until" && Peek() != ";")
							ExpList();
						Accept(";");
						MarkEnd();
						return;
					}

					case "break":
						_p++;
						MarkEnd();
						return;
				}

				// 剩下的只可能是表达式语句：赋值 或 函数调用
				SuffixedExp();

				if (Peek() == "=" || Peek() == ",")
				{
					while (Accept(",")) SuffixedExp();
					Expect("=");
					ExpList();
				}

				MarkEnd();
			}

			private void FuncBody()
			{
				Expect("(");
				if (Peek() != ")")
				{
					for (;;)
					{
						if (Accept("...")) break;
						if (!IsName()) throw new Exception("param @" + _p);
						_p++;
						if (!Accept(",")) break;
					}
				}
				Expect(")");
				Block();
				Expect("end");
			}

			// ---- 表达式 ----

			private void ExpList()
			{
				Exp();
				while (Accept(",")) Exp();
			}

			private void Exp() { SubExp(0); }

			// 优先级：or < and < 比较 < .. < +- < */% < 一元 < ^
			private void SubExp(int limit)
			{
				if (Peek() == "not" || Peek() == "-" || Peek() == "#")
				{
					_p++;
					SubExp(7);
				}
				else
				{
					SimpleExp();
				}

				for (;;)
				{
					string op = Peek();
					int p = BinOp(op);
					if (p < 0 || p <= limit) break;
					_p++;
					SubExp(RightAssoc(op) ? p - 1 : p);
				}
			}

			private static bool RightAssoc(string op) { return op == "^" || op == ".."; }

			private static int BinOp(string w)
			{
				switch (w)
				{
					case "or": return 1;
					case "and": return 2;
					case "<": case ">": case "<=": case ">=": case "~=": case "==": return 3;
					case "..": return 4;
					case "+": case "-": return 5;
					case "*": case "/": case "%": return 6;
					case "^": return 8;
					default: return -1;
				}
			}

			private void SimpleExp()
			{
				string w = Peek();

				if (w == "nil" || w == "true" || w == "false" || w == "...")
				{
					_p++;
					return;
				}

				if (w == "function")
				{
					_p++;
					FuncBody();
					return;
				}

				if (w == "{")
				{
					Table();
					return;
				}

				if (IsNumberOrString(w))
				{
					_p++;
					return;
				}

				SuffixedExp();
			}

			private static bool IsNumberOrString(string s)
			{
				if (s.Length == 0) return false;
				char c = s[0];
				if (char.IsDigit(c)) return true;
				if (c == '\'' || c == '"' || c == '[') return true;   // [==[ ... ]==] 长字符串
				return false;
			}

			private void Table()
			{
				Expect("{");

				while (Peek() != "}")
				{
					if (Peek() == "[")
					{
						_p++;
						Exp();
						Expect("]");
						Expect("=");
						Exp();
					}
					else if (IsName() && Peek(1) == "=")
					{
						_p += 2;
						Exp();
					}
					else
					{
						Exp();
					}

					if (!Accept(",") && !Accept(";")) break;
				}

				Expect("}");
			}

			private void SuffixedExp()
			{
				PrimaryExp();

				for (;;)
				{
					string w = Peek();

					if (w == ".")
					{
						_p++;
						if (!IsName()) throw new Exception("field @" + _p);
						_p++;
					}
					else if (w == "[")
					{
						_p++;
						Exp();
						Expect("]");
					}
					else if (w == ":")
					{
						_p++;
						if (!IsName()) throw new Exception("method @" + _p);
						_p++;
						Args();
					}
					else if (w == "(" || w == "{" || IsStringTok(w))
					{
						Args();
					}
					else
					{
						break;
					}
				}
			}

			private static bool IsStringTok(string s)
			{
				return s.Length > 0 && (s[0] == '\'' || s[0] == '"' || s[0] == '[');
			}

			private void Args()
			{
				string w = Peek();

				if (w == "(")
				{
					_p++;
					if (Peek() != ")") ExpList();
					Expect(")");
					return;
				}

				if (w == "{")
				{
					Table();
					return;
				}

				if (IsStringTok(w))
				{
					_p++;
					return;
				}

				throw new Exception("args @" + _p);
			}

			private void PrimaryExp()
			{
				string w = Peek();

				if (w == "(")
				{
					_p++;
					Exp();
					Expect(")");
					return;
				}

				if (IsName())
				{
					_p++;
					return;
				}

				throw new Exception("primary " + w + " @" + _p);
			}
		}
	}
}
