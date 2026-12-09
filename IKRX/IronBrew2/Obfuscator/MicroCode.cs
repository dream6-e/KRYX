using System;
using System.Collections.Generic;
using System.Text;
using System.Text.RegularExpressions;

namespace IronBrew2.Obfuscator
{
	// 第二层解释器（微字节码）：
	//   handler 不再是一段 Lua 代码，而是一串数字 —— 「压栈 / 取值 / 运算 / 写回」这些动作用编号表示，
	//   由产物里唯一一份解释器去执行。语义（加法在哪、怎么写回 Stk）只在解释器里出现一次，
	//   handler 那层只剩数据；想还原某个 handler 干了什么，得先把这套编号逆出来。
	//
	// 编号本身每构建重新洗一遍，所以同一份脚本两次构建出来的微码表对不上。
	// 编译不了的结构体 handler 落到闭包表里，由解释器的 Z 指令调用；
	// `do return ...` 这种要真从 VM 函数返回的用专门的 RET* 指令。
	public class MicroCode
	{
		// 数组顺序 = 解释器 if 链里的顺序（热门的在前，平均比较次数少）；
		// 实际编号是 1..N 的随机排列，存放在 _id 里
		static readonly string[] Order =
		{
			"PS", "PI", "ST", "ADD", "MUL", "SUB", "LT", "EQ", "JZ", "IDX",
			"STIDX", "LE", "DIV", "PU", "PE", "PN", "STU", "STE", "NOT", "LEN",
			"NEG", "PT", "PSK", "MOD", "POW", "CAT", "NE", "JNZ", "JMP", "STTOP",
			"STENV", "NEXT", "FETCH0", "FETCH1", "RET0", "RET1", "RET2", "RETN", "RETT", "TCALL", "Z"
		};

		static readonly Dictionary<string, int> Index = new Dictionary<string, int>();

		const string Mark = "\u0001";
		const string ZSlot = "\u0002";

		static readonly Regex Gap0 = new Regex(@"InstrPoint\s*=\s*InstrPoint\s*\+\s*1\s*;\s*Inst\s*=\s*Instr\s*\[\s*InstrPoint\s*\]\s*;");
		static readonly Regex Gap1 = new Regex(@"InstrPoint\s*=\s*InstrPoint\s*\+\s*1\s*;\s*local\s+(\w+)\s*=\s*Instr\s*;\s*Inst\s*=\s*\1\s*\[\s*InstrPoint\s*\]\s*;");
		static readonly Regex Gap2 = new Regex(@"local\s+(\w+)\s*=\s*InstrPoint\s*\+\s*1\s*;\s*InstrPoint\s*=\s*\1\s*;\s*Inst\s*=\s*Instr\s*\[\s*\1\s*\]\s*;");
		static readonly Regex Gap3 = new Regex(@"Inst\s*=\s*Instr\s*\[\s*InstrPoint\s*\+\s*1\s*\]\s*;\s*InstrPoint\s*=\s*InstrPoint\s*\+\s*1\s*;");
		static readonly Regex Gap4 = new Regex(@"local\s+(\w+)\s*=\s*Instr\s*;\s*Inst\s*=\s*\1\s*\[\s*InstrPoint\s*\+\s*1\s*\]\s*;\s*InstrPoint\s*=\s*InstrPoint\s*\+\s*1\s*;");
		static readonly Regex Gap5 = new Regex(@"Inst\s*=\s*Instr\s*\[\s*InstrPoint\s*\+\s*1\s*\]\s*;\s*Inst\s*=\s*Instr\s*\[\s*InstrPoint\s*\+\s*1\s*\]\s*;\s*InstrPoint\s*=\s*InstrPoint\s*\+\s*1\s*;\s*local\s+\w+\s*=\s*\d+\s*;");
		static readonly Regex Gap6 = new Regex(@"InstrPoint\s*=\s*InstrPoint\s*\+\s*1\s*;\s*local\s+(\w+)\s*=\s*InstrPoint\s*;\s*Inst\s*=\s*Instr\s*\[\s*\1\s*\]\s*;");

		static readonly Regex BranchNext = new Regex(
			@"^if\s*\(?(?<c>.*?)\)?\s*then\s*InstrPoint\s*=\s*InstrPoint\s*\+\s*1\s*;?\s*else\s*InstrPoint\s*=\s*Jt\s*\[\s*Inst\s*\[\s*(?<b>OP__?[ABC])\s*\]\s*\]\s*;?\s*end$");

		static readonly Regex BranchJump = new Regex(
			@"^if\s*\(?(?<c>.*?)\)?\s*then\s*InstrPoint\s*=\s*Jt\s*\[\s*Inst\s*\[\s*(?<b>OP__?[ABC])\s*\]\s*\]\s*;?\s*else\s*InstrPoint\s*=\s*InstrPoint\s*\+\s*1\s*;?\s*end$");

		static readonly Regex JumpOnly = new Regex(@"^InstrPoint\s*=\s*Jt\s*\[\s*Inst\s*\[\s*(?<b>OP__?[ABC])\s*\]\s*\]$");

		private readonly Random _r;
		private readonly string _cn;
		private readonly string _zn;
		private readonly string _yn;
		private readonly Dictionary<string, int> _id = new Dictionary<string, int>();

		private readonly List<string> _progs = new List<string>();
		private readonly Dictionary<string, int> _progIdx = new Dictionary<string, int>();
		private readonly List<string> _z = new List<string>();
		private readonly Dictionary<string, int> _zIdx = new Dictionary<string, int>();

		static MicroCode()
		{
			for (int i = 0; i < Order.Length; i++)
				Index[Order[i]] = i;
		}

		public MicroCode(Random r, string codeName, string zName, string yiName)
		{
			_r = r;
			_cn = codeName;
			_zn = zName;
			_yn = yiName;

			// 1..N 的随机排列：编号每构建都不一样
			List<int> pool = new List<int>(Order.Length);
			for (int i = 1; i <= Order.Length; i++)
				pool.Add(i);

			for (int i = pool.Count - 1; i > 0; i--)
			{
				int j = r.Next(i + 1);
				int t = pool[i];
				pool[i] = pool[j];
				pool[j] = t;
			}

			for (int i = 0; i < Order.Length; i++)
				_id[Order[i]] = pool[i];
		}

		private int Id(string name) => _id[name];

		// 把一条 handler 体变成「调用微解释器」的 Lua 语句；编译不了返回 null（调用方回落）
		public string Emit(string body)
		{
			string dump = Environment.GetEnvironmentVariable("IKRX_DUMP_MICRO");
			string t = body.Trim();
			if (dump != null)
			{
				List<int> dbg = CompileBody(t);
				Console.WriteLine("[mc] " + Regex.Replace(t, @"\s+", " ") + "  =>  "
					+ (dbg == null ? "NULL" : Dbg(dbg)));
			}
			if (t.Length == 0)
				return null;

			string ret = ReturnFamily(t);
			if (ret != null)
			{
				Path = "RET";
				List<int> rc = new List<int>();
				Build(rc, ret, 0);
				// 返回族必须留一层块：return 之后不能再跟语句，
				// 而死叶子和融合体会在它后面继续拼东西
				return "do return " + Call(Program(rc)) + " end";
			}

			List<int> code = CompileBody(t);
			if (code != null && code.Count > 0)
			{
				Path = "MICRO";
				bool ends = code[code.Count - 2] == Ix("RET0") || code[code.Count - 2] == Ix("RET1")
					|| code[code.Count - 2] == Ix("RET2") || code[code.Count - 2] == Ix("RETN")
					|| code[code.Count - 2] == Ix("RETT") || code[code.Count - 2] == Ix("TCALL");
				// 不带 return 的体直接就是「一次函数调用」，它本身就是合法语句，
				// 不需要再包 do ... end（少了两个 token、也少一层块）
				return ends ? ("do return " + Call(Program(code)) + " end") : Call(Program(code));
			}

			if (t.Contains("return"))
			{
				Path = "SHAPE";
				return null;
			}

			// 结构体 handler：进闭包表，由解释器的 Z 指令调用
			// （不能内联成解释器分支：这些体是多语句 + 循环/分支的复合体，内联会让派发树顶穿 Lua 5.1 上限）
			Path = "Z";
			List<int> zc = new List<int>();
			zc.Add(Index["Z"] + 1);
			zc.Add(ZBody(Mutated(t)));
			// 同样是「调用闭包表里的结构体」一句话，不需要 do ... end
			return Call(Program(zc));
		}

		private string Dbg(List<int> code)
		{
			StringBuilder sb = new StringBuilder();
			for (int i = 0; i < code.Count; i += 2)
				sb.Append(Order[code[i] - 1]).Append(':').Append(code[i + 1]).Append(' ');
			return sb.ToString();
		}

		private string Call(int progIdx) => _yn + "(" + _cn + "[" + progIdx + "])";

		internal static int Ix(string op) => Index[op] + 1;

		private static void Build(List<int> code, string op, int imm)
		{
			code.Add(Ix(op));
			code.Add(imm);
		}

		public string Path { get; private set; }

		// 程序表（洗过牌的那套编号），序列化完之后整段写进字节流
		private readonly List<List<int>> _progsOut = new List<List<int>>();

		public List<List<int>> Progs => _progsOut;

		private int Program(List<int> code)
		{
			StringBuilder sb = new StringBuilder();
			for (int i = 0; i < code.Count; i += 2)
			{
				if (i > 0) sb.Append(',');
				// 1000 以上是结构体 handler 的专属编号，不参与洗牌
				int raw = code[i];
				sb.Append(raw > 900 ? raw : _id[Order[raw - 1]]).Append(',').Append(code[i + 1]);
			}

			string key = sb.ToString();
			int idx;
			if (!_progIdx.TryGetValue(key, out idx))
			{
				_progIdx[key] = idx = _progs.Count;
				_progs.Add("{" + key + "}");

				// 写进字节流的是洗过牌的编号（和 _progs 的文本同一套）
				List<int> conv = new List<int>(code.Count);
				for (int k = 0; k < code.Count; k += 2)
				{
					int raw = code[k];
					conv.Add(raw > 900 ? raw : _id[Order[raw - 1]]);
					conv.Add(code[k + 1]);
				}

				_progsOut.Add(conv);
			}

			return idx + 1;   // 1 基，和 Lua 表下标一致
		}

		private int ZBody(string body)
		{
			int idx;
			if (!_zIdx.TryGetValue(body, out idx))
			{
				_zIdx[body] = idx = _z.Count;
				_z.Add(body);
			}

			return idx + 1;   // 1 基
		}

		private string Mutated(string s)
		{
			if (_r.Next(2) == 0)
				s = s.Replace("InstrPoint=InstrPoint+1", "InstrPoint=1+InstrPoint")
					.Replace("InstrPoint = InstrPoint + 1", "InstrPoint = 1 + InstrPoint");

			return s;
		}

		private static string ReturnFamily(string t)
		{
			string n = Regex.Replace(t, @"\s+", "");
			switch (n)
			{
				case "doreturnend;":
				case "doreturnend":
					return "RET0";
				case "doreturnStk[Inst[OP_A]]end":
					return "RET1";
				case "localA=Inst[OP_A];doreturnStk[A],Stk[A+1]end":
					return "RET2";
				case "localA=Inst[OP_A];doreturnUnpack(Stk,A,A+Inst[OP_B])end;":
				case "localA=Inst[OP_A];doreturnUnpack(Stk,A,A+Inst[OP_B])end":
					return "RETN";
				case "localA=Inst[OP_A];doreturnUnpack(Stk,A,Top)end;":
				case "localA=Inst[OP_A];doreturnUnpack(Stk,A,Top)end":
					return "RETT";
				case "doreturnStk[Inst[OP_A]]();end":
				case "doreturnStk[Inst[OP_A]]();end;":
					return "TCALL";
			}

			return null;
		}

		// ---- 语句级编译 ----

		private List<int> CompileBody(string body)
		{
			string t = body;

			// 融合体的取指片段先整体换成记号，逐句编译时当一条微指令
			t = Gap0.Replace(t, ";" + Mark + "NEXT" + Mark + ";" + Mark + "FETCH0" + Mark + ";");
			t = Gap1.Replace(t, ";" + Mark + "NEXT" + Mark + ";" + Mark + "FETCH0" + Mark + ";");
			// Gap2 里 P=InstrPoint+1 先算好、再赋给 InstrPoint，所以推进之后取的是 Instr[InstrPoint] 本身
			t = Gap2.Replace(t, ";" + Mark + "NEXT" + Mark + ";" + Mark + "FETCH0" + Mark + ";");
			t = Gap3.Replace(t, ";" + Mark + "FETCH1" + Mark + ";" + Mark + "NEXT" + Mark + ";");
			t = Gap4.Replace(t, ";" + Mark + "FETCH1" + Mark + ";" + Mark + "NEXT" + Mark + ";");
			t = Gap5.Replace(t, ";" + Mark + "FETCH1" + Mark + ";" + Mark + "FETCH1" + Mark + ";" + Mark + "NEXT" + Mark + ";");
			t = Gap6.Replace(t, ";" + Mark + "NEXT" + Mark + ";" + Mark + "FETCH0" + Mark + ";");

			// handler 大多只有一条语句（可能是跨 ";" 的 if 块），先整体试一次
			List<int> whole = new List<int>();
			string one = t.Trim().TrimEnd(';');
			bool wok = CompileWhole(one, whole);
			if (Environment.GetEnvironmentVariable("IKRX_DUMP_MICRO") != null)
				Console.WriteLine("[mc-whole] " + wok + " " + whole.Count + " :: " + Regex.Replace(one, @"\s+", " "));
			if (wok && whole.Count > 0)
				return whole;

			List<int> code = new List<int>();
			foreach (string raw in t.Split(new[] { ';', '\n', '\r' }, StringSplitOptions.RemoveEmptyEntries))
			{
				string s = raw.Trim();
				if (s.Length == 0)
					continue;

				if (s.Length > 0 && s[0] == '\u0001')
				{
					string op = s.Trim('\u0001').Trim();
					if (!Index.ContainsKey(op))
					{
						Console.WriteLine("[mc-mark len=" + Mark.Length + "] " + op + " :: in " + Regex.Replace(t, @"\s+", " "));
						return null;
					}
					Build(code, op, 0);
					continue;
				}

				// 融合体 hoist 出来的 local 声明，微码里不需要
				if (Regex.IsMatch(s, @"^local\s+\w+\s*(=\s*\d+\s*)?$"))
					continue;

				List<int> piece = new List<int>();
				if (!CompileStmt(s, piece))
				{
					if (Environment.GetEnvironmentVariable("IKRX_DUMP_MICRO") != null)
						Console.WriteLine("[mc-fail] " + s);
					return null;
				}
				code.AddRange(piece);
			}

			if (Environment.GetEnvironmentVariable("IKRX_DUMP_MICRO") != null)
				Console.WriteLine("[mc-split] " + code.Count + " :: " + Regex.Replace(t, @"\s+", " "));
			return code;
		}

		private bool CompileWhole(string s, List<int> code) => CompileStmt(s, code, true);

		private bool CompileStmt(string s, List<int> code, bool strict = false)
		{
			if (Regex.IsMatch(s, @"^InstrPoint\s*=\s*(InstrPoint\s*\+\s*1|1\s*\+\s*InstrPoint)$"))
			{
				Build(code, "NEXT", 0);
				return true;
			}

			Match jm = JumpOnly.Match(s);
			if (jm.Success)
			{
				Build(code, "JMP", Slot(jm.Groups["b"].Value));
				return true;
			}

			// if <cond> then InstrPoint=InstrPoint+1 else InstrPoint=Jt[..] end  ->  压条件 + JZ
			Match bn = BranchNext.Match(s);
			if (bn.Success)
			{
				int slot = Slot(bn.Groups["b"].Value);
				if (slot < 0)
					return false;
				if (!Cond(bn.Groups["c"].Value, code))
					return false;
				Build(code, "JZ", slot);
				return true;
			}

			// 反过来：条件成立就跳
			Match bj = BranchJump.Match(s);
			if (bj.Success)
			{
				int slot = Slot(bj.Groups["b"].Value);
				if (slot < 0)
					return false;
				if (!Cond(bj.Groups["c"].Value, code))
					return false;
				Build(code, "JNZ", slot);
				return true;
			}

			Parser p = new Parser(Tok(s), code);
			return p.Stmt() && (!strict || p.Done);
		}

		private bool Cond(string cond, List<int> code)
		{
			Parser p = new Parser(Tok(cond), code);
			return p.Expr(0);
		}

		internal static int Slot(string s)
		{
			switch (s)
			{
				case "OP_ENUM": return 1;
				// 变异副本用 OP__A/B/C 占位，最后都会被替换成 2/3/4（和 OP_A/B/C 一致）
				case "OP_A": case "OP__A": return 2;
				case "OP_B": case "OP__B": return 3;
				case "OP_C": case "OP__C": return 4;
				case "1": return 1;
				case "2": return 2;
				case "3": return 3;
				case "4": return 4;
			}

			return -1;
		}

		// ---- 词法 ----

		internal static List<string> Tok(string s)
		{
			List<string> res = new List<string>(s.Length);
			int i = 0;
			while (i < s.Length)
			{
				char c = s[i];
				if (char.IsWhiteSpace(c)) { i++; continue; }

				if (char.IsDigit(c))
				{
					int j = i;
					if (c == '0' && i + 1 < s.Length && (s[i + 1] == 'x' || s[i + 1] == 'X'))
					{
						j = i + 2;
						while (j < s.Length && Uri.IsHexDigit(s[j])) j++;
					}
					else
					{
						while (j < s.Length && (char.IsDigit(s[j]) || s[j] == '.')) j++;
					}

					res.Add(s.Substring(i, j - i));
					i = j;
					continue;
				}

				if (char.IsLetter(c) || c == '_')
				{
					int j = i;
					while (j < s.Length && (char.IsLetterOrDigit(s[j]) || s[j] == '_')) j++;
					res.Add(s.Substring(i, j - i));
					i = j;
					continue;
				}

				if (i + 1 < s.Length)
				{
					string two = s.Substring(i, 2);
					if (two == ".." || two == "==" || two == "~=" || two == "<=" || two == ">=")
					{
						res.Add(two);
						i += 2;
						continue;
					}
				}

				res.Add(c.ToString());
				i++;
			}

			return res;
		}

		// ---- 语法：只认 handler 体里出现的那套写法 ----

		internal class Parser
		{
			private readonly List<string> _t;
			private readonly List<int> _code;
			private int _p;

			public Parser(List<string> t, List<int> code)
			{
				_t = t;
				_code = code;
			}

			private string Peek => _p < _t.Count ? _t[_p] : null;
			private string Take() => _p < _t.Count ? _t[_p++] : null;
			private bool Accept(string s)
			{
				if (Peek == s) { _p++; return true; }
				return false;
			}

			private bool Emit(string op, int imm)
			{
				if (!Index.ContainsKey(op))
					return false;
				_code.Add(Index[op] + 1);
				_code.Add(imm);
				return true;
			}

			private bool Sink(string s) => Emit(s, 0);

			public bool Done => _p >= _t.Count;

			public bool Stmt()
			{
				string head = Peek;
				if (head == null)
					return false;

				if (head == "Top")
				{
					_p++;
					if (!Accept("=")) return false;
					if (!Expr(0)) return false;
					return Sink("STTOP");
				}

				if (head == "Env")
				{
					_p++;
					if (Accept("["))
					{
						if (!Accept("Inst")) return false;
						if (!Accept("[")) return false;
						int slot = Slot(Take());
						if (slot < 0) return false;
						if (!Accept("]")) return false;
						if (!Accept("]")) return false;
						if (!Accept("=")) return false;
						if (!Expr(0)) return false;
						return Emit("STE", slot);
					}

					if (!Accept("=")) return false;
					if (!Expr(0)) return false;
					return Sink("STENV");
				}

				if (head == "Upvalues")
				{
					_p++;
					if (!Accept("[")) return false;
					if (!Accept("Inst")) return false;
					if (!Accept("[")) return false;
					int slot = Slot(Take());
					if (slot < 0) return false;
					if (!Accept("]")) return false;
					if (!Accept("]")) return false;
					if (!Accept("=")) return false;
					if (!Expr(0)) return false;
					return Emit("STU", slot);
				}

				if (head == "Stk")
				{
					_p++;
					if (!Accept("["))
						return false;
					if (!Accept("Inst")) return false;
					if (!Accept("[")) return false;
					int slot = Slot(Take());
					if (slot < 0) return false;
					if (!Accept("]")) return false;
					if (!Accept("]")) return false;

					if (Accept("["))
					{
						// Stk[Inst[S]][K] = V：表 -> 键 -> 值，顺序和 Lua 求值一致
						if (!Emit("PS", slot)) return false;
						if (!Expr(0)) return false;
						if (!Accept("]")) return false;
						if (!Accept("=")) return false;
						if (!Expr(0)) return false;
						return Sink("STIDX");
					}

					if (!Accept("=")) return false;
					if (!Expr(0)) return false;
					return Emit("ST", slot);
				}

				return false;
			}

			public bool Expr(int minPrec)
			{
				if (!Unary())
					return false;

				while (true)
				{
					string op = Peek;
					int prec = op == null ? -1 : Prec(op);
					if (prec < minPrec)
						return true;

					_p++;
					if (!Expr((op == ".." || op == "^") ? prec : prec + 1))
						return false;

					if (!Sink(BinName(op)))
						return false;
				}
			}

			private static string BinName(string op)
			{
				switch (op)
				{
					case "+": return "ADD";
					case "-": return "SUB";
					case "*": return "MUL";
					case "/": return "DIV";
					case "%": return "MOD";
					case "^": return "POW";
					case "..": return "CAT";
					case "==": return "EQ";
					case "~=": return "NE";
					case "<": return "LT";
					case "<=": return "LE";
				}

				return null;
			}

			private static int Prec(string op)
			{
				switch (op)
				{
					case "or": return 1;
					case "and": return 2;
					case "==": case "~=": case "<": case "<=": return 3;
					case "..": return 4;
					case "+": case "-": return 5;
					case "*": case "/": case "%": return 6;
					case "^": return 8;
				}

				return -1;
			}

			private bool Unary()
			{
				string op = Peek;

				if (op == "not")
				{
					_p++;
					if (!Unary()) return false;
					return Sink("NOT");
				}

				if (op == "#")
				{
					_p++;
					if (!Unary()) return false;
					return Sink("LEN");
				}

				if (op == "-")
				{
					_p++;
					if (!Unary()) return false;
					return Sink("NEG");
				}

				return Primary();
			}

			private bool Primary()
			{
				string tok = Take();
				if (tok == null)
					return false;

				if (tok == "(")
				{
					if (!Expr(0)) return false;
					return Accept(")");
				}

				if (tok == "{")
					return Accept("}") && Sink("PT");

				if (char.IsDigit(tok[0]))
				{
					int v;
					if (tok.StartsWith("0x") || tok.StartsWith("0X"))
					{
						if (!int.TryParse(tok.Substring(2), System.Globalization.NumberStyles.HexNumber, null, out v))
							return false;
					}
					else if (!int.TryParse(tok, out v))
						return false;

					if (v < 0 || v > 31)
						return false;
					return Emit("PN", v);
				}

				if (tok == "Stk")
				{
					if (!Accept("["))
						return Sink("PSK");

					if (!Accept("Inst")) return false;
					if (!Accept("[")) return false;
					int slot = Slot(Take());
					if (slot < 0) return false;
					if (!Accept("]")) return false;
					if (!Accept("]")) return false;

					if (!Emit("PS", slot)) return false;

					if (Accept("["))
					{
						if (!Expr(0)) return false;
						if (!Accept("]")) return false;
						return Sink("IDX");
					}

					return true;
				}

				if (tok == "Inst")
				{
					if (!Accept("[")) return false;
					int slot = Slot(Take());
					if (slot < 0) return false;
					if (!Accept("]")) return false;
					return Emit("PI", slot);
				}

				if (tok == "Upvalues")
				{
					if (!Accept("[")) return false;
					if (!Accept("Inst")) return false;
					if (!Accept("[")) return false;
					int slot = Slot(Take());
					if (slot < 0) return false;
					if (!Accept("]")) return false;
					if (!Accept("]")) return false;
					return Emit("PU", slot);
				}

				if (tok == "Env")
				{
					if (!Accept("[")) return false;
					if (!Accept("Inst")) return false;
					if (!Accept("[")) return false;
					int slot = Slot(Take());
					if (slot < 0) return false;
					if (!Accept("]")) return false;
					if (!Accept("]")) return false;
					return Emit("PE", slot);
				}

				return false;
			}
		}

		// ---- 解释器本体 ----

		static readonly Dictionary<string, string> Bodies = new Dictionary<string, string>
		{
			{ "PS", "n=n+1;w[n]=Stk[Inst[im]];" },
			{ "PI", "n=n+1;w[n]=Inst[im];" },
			{ "ST", "Stk[Inst[im]]=w[n];n=n-1;" },
			{ "ADD", "v=w[n];n=n-1;w[n]=w[n]+v;" },
			{ "SUB", "v=w[n];n=n-1;w[n]=w[n]-v;" },
			{ "MUL", "v=w[n];n=n-1;w[n]=w[n]*v;" },
			{ "DIV", "v=w[n];n=n-1;w[n]=w[n]/v;" },
			{ "MOD", "v=w[n];n=n-1;w[n]=w[n]%v;" },
			{ "POW", "v=w[n];n=n-1;w[n]=w[n]^v;" },
			{ "CAT", "v=w[n];n=n-1;w[n]=w[n]..v;" },
			{ "EQ", "v=w[n];n=n-1;w[n]=(w[n]==v);" },
			{ "NE", "v=w[n];n=n-1;w[n]=(w[n]~=v);" },
			{ "LT", "v=w[n];n=n-1;w[n]=(w[n]<v);" },
			{ "LE", "v=w[n];n=n-1;w[n]=(w[n]<=v);" },
			{ "JZ", "v=w[n];n=n-1;if not v then InstrPoint=Jt[Inst[im]] else InstrPoint=InstrPoint+1 end;" },
			{ "JNZ", "v=w[n];n=n-1;if v then InstrPoint=Jt[Inst[im]] else InstrPoint=InstrPoint+1 end;" },
			{ "JMP", "InstrPoint=Jt[Inst[im]];" },
			{ "IDX", "k=w[n];n=n-1;w[n]=w[n][k];" },
			{ "STIDX", "v=w[n];k=w[n-1];t=w[n-2];n=n-3;t[k]=v;" },
			{ "PU", "n=n+1;w[n]=Upvalues[Inst[im]];" },
			{ "PE", "n=n+1;w[n]=Env[Inst[im]];" },
			{ "PN", "n=n+1;w[n]=im;" },
			{ "STU", "Upvalues[Inst[im]]=w[n];n=n-1;" },
			{ "STE", "Env[Inst[im]]=w[n];n=n-1;" },
			{ "NOT", "w[n]=not w[n];" },
			{ "LEN", "w[n]=#w[n];" },
			{ "NEG", "w[n]=-w[n];" },
			{ "PT", "n=n+1;w[n]={};" },
			{ "PSK", "n=n+1;w[n]=Stk;" },
			{ "STTOP", "Top=w[n];n=n-1;" },
			{ "STENV", "Env=w[n];n=n-1;" },
			{ "NEXT", "InstrPoint=InstrPoint+1;" },
			{ "FETCH0", "Inst=Instr[InstrPoint];" },
			{ "FETCH1", "Inst=Instr[InstrPoint+1];" },
			{ "RET0", "return;" },
			{ "RET1", "return Stk[Inst[2]];" },
			{ "RET2", "return Stk[Inst[2]],Stk[Inst[2]+1];" },
			{ "RETN", "return Unpack(Stk,Inst[2],Inst[2]+Inst[3]);" },
			{ "RETT", "return Unpack(Stk,Inst[2],Top);" },
			{ "TCALL", "return Stk[Inst[2]]();" },
			{ "Z", ZSlot + "[im]();" }
		};

		static string Trim(string s)
		{
			return s.Trim().TrimEnd(';').Trim();
		}

		// 叶子对不上时不再干巴巴地写 `else return`：这里塞一段「像真的、但细节错位」的微指令，
		// 让反编译的人没法靠 `else return end` 认出哪些是有效分支。这些分支永远不会执行
		// （opcode 只可能是 1..N 的合法值），所以错位不会影响语义。
		static readonly string[] Decoys =
		{
			"n=n+1;w[n]=Stk[Inst[im+1]];",
			"n=n+1;w[n]=Inst[im]+0;",
			"Stk[Inst[im+1]]=w[n];n=n-1;",
			"v=w[n];w[n]=w[n]+v;",
			"v=w[n];n=n-1;w[n]=w[n]-v-1;",
			"v=w[n];w[n]=w[n]*v;",
			"v=w[n];n=n-1;w[n]=w[n]/v;",
			"v=w[n];n=n-1;w[n]=w[n]^v;",
			"v=w[n];n=n-1;w[n]=(w[n]<v) and 1 or 0;",
			"v=w[n];n=n-1;if v then InstrPoint=Jt[Inst[im]] else InstrPoint=InstrPoint+2 end;",
			"v=w[n];n=n-1;if not v then InstrPoint=Jt[Inst[im+1]] end;",
			"InstrPoint=Jt[Inst[im]]+1;",
			"k=w[n];n=n-1;w[n]=w[n][k+1];",
			"v=w[n];k=w[n-1];t=w[n-2];n=n-2;t[k]=v;",
			"n=n+1;w[n]=Upvalues[Inst[im+1]];",
			"Upvalues[Inst[im]]=w[n+1];n=n-1;",
			"w[n]=not w[n] and 1 or 0;",
			"w[n]=#Stk[Inst[im]];",
			"w[n]=-w[n]-1;",
			"Top=w[n];n=n-2;",
			"Inst=Instr[InstrPoint+2];",
			"return Unpack(Stk,Inst[2],Inst[2]+Inst[3]+1);",
			"return Stk[Inst[2]+1];",
			"Jt[Inst[im]]=InstrPoint;",
			"Env[Inst[im+1]]=w[n];n=n-1;",
		};

		private void Tree(StringBuilder sb, List<KeyValuePair<int, string>> e, int lo, int hi, string ind)
		{
			if (hi - lo == 1)
			{
				sb.Append(ind).Append("if op==").Append(e[lo].Key).Append(" then ").Append(e[lo].Value).Append('\n');
				// 假分支不能和这一叶的真分支逐字相同（否则 `if op==k then X else X end` 反而露馅）
				string dec = Decoys[_r.Next(Decoys.Length)];
				for (int t = 0; t < 6 && Trim(dec) == Trim(e[lo].Value); t++)
					dec = Decoys[_r.Next(Decoys.Length)];
				sb.Append(ind).Append("else ").Append(dec).Append(" end\n");
				return;
			}

			int mid = (lo + hi) / 2;
			int k = e[mid].Key;
			if ((lo + hi) % 2 == 0)
				sb.Append(ind).Append("if op<").Append(k).Append(" then\n");
			else
				sb.Append(ind).Append("if not (op>=").Append(k).Append(") then\n");

			Tree(sb, e, lo, mid, ind + "\t");
			sb.Append(ind).Append("else\n");
			Tree(sb, e, mid, hi, ind + "\t");
			sb.Append(ind).Append("end\n");
		}

		public string Source()
		{
			StringBuilder sb = new StringBuilder();

			sb.Append("local ").Append(_zn).Append("={");
			for (int i = 0; i < _z.Count; i++)
			{
				if (i > 0) sb.Append(',');
				sb.Append("function()").Append(_z[i]).Append(" end");
			}

			sb.Append("};\nlocal ").Append(_cn).Append("=MT;\n");
			sb.Append("local function ").Append(_yn).Append("(c)\n")
			  .Append("\tlocal i=1;local w={};local n=0;local im,v,k,t;\n")
			  .Append("\twhile true do\n")
			  .Append("\t\tlocal op=c[i];if op==nil then return end\n")
			  .Append("\t\tim=c[i+1];i=i+2\n");

			// 派发用二分：一层层对半砍，不出现 op==A elseif op==B ... 的长链；
			// 每一片只留一条单句，叶子对不上就退出
			List<KeyValuePair<int, string>> e = new List<KeyValuePair<int, string>>();
			foreach (string op in Order)
				e.Add(new KeyValuePair<int, string>(_id[op], Bodies[op].Replace(ZSlot, _zn)));
			e.Sort((x, y) => x.Key.CompareTo(y.Key));
			Tree(sb, e, 0, e.Count, "\t\t");

			sb.Append("\tend\nend;\n");
			return sb.ToString();
		}
	}
}
