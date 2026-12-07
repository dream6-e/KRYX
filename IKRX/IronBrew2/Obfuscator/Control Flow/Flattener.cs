using System;
using System.Collections.Generic;
using System.Linq;
using System.Text;

namespace IronBrew2.Obfuscator.Control_Flow
{
	// =====================================================================
	// 控制流平坦化：把壳里面的每个「能拆的代码块」变成一堆极小的碎片，
	// 用状态机串起来。派发不写成一长条 if st==k then elseif，而是
	// if / else / elseif / not / while / for / repeat 混着用。
	// =====================================================================

	#region 词法

	enum TK { Name, Number, Str, Op, Eof }

	class Tok
	{
		public TK Kind;
		public string Text;

		public Tok(TK k, string t) { Kind = k; Text = t; }
		public override string ToString() => Kind + ":" + Text;
	}

	static class Lexer
	{
		static readonly string[] Ops =
		{
			"...", "..", "==", "~=", "<=", ">=",
			"+", "-", "*", "/", "%", "^", "#", "=", "<", ">",
			"(", ")", "{", "}", "[", "]", ";", ":", ",", "."
		};

		public static List<Tok> Lex(string s)
		{
			List<Tok> r = new List<Tok>();
			int i = 0, n = s.Length;

			while (i < n)
			{
				char c = s[i];

				if (char.IsWhiteSpace(c)) { i++; continue; }

				// 注释
				if (c == '-' && i + 1 < n && s[i + 1] == '-')
				{
					i += 2;

					// 长注释 --[[ ... ]] / --[==[ ... ]==]
					if (i < n && s[i] == '[')
					{
						int lvl = LongBracketLevel(s, i);
						if (lvl >= 0)
						{
							i = SkipLong(s, i, lvl);
							continue;
						}
					}

					while (i < n && s[i] != '\n') i++;
					continue;
				}

				if (char.IsLetter(c) || c == '_')
				{
					int st = i;
					while (i < n && (char.IsLetterOrDigit(s[i]) || s[i] == '_')) i++;
					r.Add(new Tok(TK.Name, s.Substring(st, i - st)));
					continue;
				}

				if (char.IsDigit(c) || (c == '.' && i + 1 < n && char.IsDigit(s[i + 1])))
				{
					int st = i;

					if (c == '0' && i + 1 < n && (s[i + 1] == 'x' || s[i + 1] == 'X'))
					{
						i += 2;
						while (i < n && (char.IsLetterOrDigit(s[i]) || s[i] == '.')) i++;
					}
					else
					{
						while (i < n && (char.IsDigit(s[i]) || s[i] == '.')) i++;
						if (i < n && (s[i] == 'e' || s[i] == 'E'))
						{
							i++;
							if (i < n && (s[i] == '+' || s[i] == '-')) i++;
							while (i < n && char.IsDigit(s[i])) i++;
						}
					}

					r.Add(new Tok(TK.Number, s.Substring(st, i - st)));
					continue;
				}

				if (c == '"' || c == '\'')
				{
					int st = i;
					i++;
					while (i < n)
					{
						if (s[i] == '\\') { i += 2; continue; }
						if (s[i] == c) { i++; break; }
						i++;
					}

					r.Add(new Tok(TK.Str, s.Substring(st, i - st)));
					continue;
				}

				if (c == '[')
				{
					int lvl = LongBracketLevel(s, i);
					if (lvl >= 0)
					{
						int st = i;
						i = SkipLong(s, i, lvl);
						r.Add(new Tok(TK.Str, s.Substring(st, i - st)));
						continue;
					}
				}

				string op = null;
				foreach (string o in Ops)
					if (string.CompareOrdinal(s, i, o, 0, o.Length) == 0 && o.Length > (op?.Length ?? 0))
						op = o;

				if (op == null)
					throw new Exception("无法识别的字符: " + c);

				r.Add(new Tok(TK.Op, op));
				i += op.Length;
			}

			r.Add(new Tok(TK.Eof, ""));
			return r;
		}

		static int LongBracketLevel(string s, int i)
		{
			int j = i + 1, lvl = 0;
			while (j < s.Length && s[j] == '=') { lvl++; j++; }
			return (j < s.Length && s[j] == '[') ? lvl : -1;
		}

		static int SkipLong(string s, int i, int lvl)
		{
			int j = i + 1 + lvl + 1;     // 跳过 [[ / [==[
			string close = "]" + new string('=', lvl) + "]";

			while (j < s.Length)
			{
				if (s[j] == ']' && string.CompareOrdinal(s, j, close, 0, close.Length) == 0)
					return j + close.Length;
				j++;
			}

			return s.Length;
		}
	}

	#endregion

	#region 语法树

	abstract class Expr { }

	class ENil : Expr { }
	class ETrue : Expr { }
	class EFalse : Expr { }
	class ENum : Expr { public string Raw; }
	class EStr : Expr { public string Raw; }
	class EVararg : Expr { }
	class EName : Expr { public string Name; }
	class EFunc : Expr { public FuncBody Body; }
	class EField : Expr { public Expr Obj; public string Name; }
	class EIndex : Expr { public Expr Obj, Key; }
	class ECall : Expr { public Expr Fn; public List<Expr> Args = new List<Expr>(); }
	class EMethod : Expr { public Expr Obj; public string Name; public List<Expr> Args = new List<Expr>(); }
	class EBin : Expr { public string Op; public Expr L, R; }
	class EUn : Expr { public string Op; public Expr E; }
	class EParen : Expr { public Expr E; }
	class ETable : Expr { public List<TableField> Fields = new List<TableField>(); }

	class TableField { public Expr Key; public Expr Value; }   // Key==null 表示数组项

	abstract class Stat { }

	class SLocal : Stat { public List<string> Names = new List<string>(); public List<Expr> Exprs = new List<Expr>(); }
	class SLocalFunc : Stat { public string Name; public FuncBody Body; }
	class SAssign : Stat { public List<Expr> Targets = new List<Expr>(); public List<Expr> Exprs = new List<Expr>(); }
	class SCall : Stat { public Expr Call; }
	class SDo : Stat { public Block Body; }
	class SWhile : Stat { public Expr Cond; public Block Body; }
	class SRepeat : Stat { public Block Body; public Expr Cond; }
	class SIf : Stat { public List<IfClause> Clauses = new List<IfClause>(); public Block Else; }
	class SForNum : Stat { public string Var; public Expr From, To, Step; public Block Body; }
	class SForIn : Stat { public List<string> Vars = new List<string>(); public List<Expr> Exprs = new List<Expr>(); public Block Body; }
	class SReturn : Stat { public List<Expr> Exprs = new List<Expr>(); }
	class SBreak : Stat { }
	class SFuncStat : Stat { public Expr Target; public FuncBody Body; }
	class SEmpty : Stat { }
	class SRaw : Stat { public string Text; }

	class IfClause { public Expr Cond; public Block Body; }

	class Block { public List<Stat> Stats = new List<Stat>(); }

	class FuncBody
	{
		public List<string> Params = new List<string>();
		public bool Vararg;
		public Block Body = new Block();
	}

	#endregion

	#region 语法分析

	class Parser
	{
		List<Tok> t;
		int p;

		public static Block Parse(string src)
		{
			Parser x = new Parser { t = Lexer.Lex(src), p = 0 };
			return x.BlockUntil(null);
		}

		Tok Cur => t[p];
		Tok Peek(int k) => t[Math.Min(p + k, t.Count - 1)];
		bool Is(string s) => Cur.Kind != TK.Eof && Cur.Text == s;
		bool IsName(string s) => Cur.Kind == TK.Name && Cur.Text == s;
		void Next() => p++;

		void Expect(string s)
		{
			if (!Is(s))
				throw new Exception($"期望 '{s}'，得到 '{Cur.Text}'（第 {p} 个 token）");
			p++;
		}

		string ExpectName()
		{
			if (Cur.Kind != TK.Name)
				throw new Exception("期望标识符，得到 " + Cur.Text);
			string s = Cur.Text;
			p++;
			return s;
		}

		// 终止词：遇到这些就返回当前块
		Block BlockUntil(string[] enders)
		{
			Block b = new Block();

			while (true)
			{
				if (Cur.Kind == TK.Eof) break;
				if (enders != null && enders.Any(Is)) break;
				if (Is("return")) { b.Stats.Add(ReturnStat()); break; }   // return 必须是块里最后一个

				Stat s = Statement();
				if (s != null) b.Stats.Add(s);
			}

			return b;
		}

		Stat Statement()
		{
			if (Is(";")) { Next(); return null; }
			if (Is("break")) { Next(); return new SBreak(); }
			if (Is("do")) { Next(); Block b = BlockUntil(new[] { "end" }); Expect("end"); return new SDo { Body = b }; }

			if (Is("while"))
			{
				Next();
				Expr c = Expr();
				Expect("do");
				Block b = BlockUntil(new[] { "end" });
				Expect("end");
				return new SWhile { Cond = c, Body = b };
			}

			if (Is("repeat"))
			{
				Next();
				Block b = BlockUntil(new[] { "until" });
				Expect("until");
				Expr c = Expr();
				return new SRepeat { Body = b, Cond = c };
			}

			if (Is("if")) return IfStat();

			if (Is("for"))
			{
				Next();
				string v1 = ExpectName();

				if (Is("="))
				{
					Next();
					Expr from = Expr();
					Expect(",");
					Expr to = Expr();
					Expr step = null;
					if (Is(",")) { Next(); step = Expr(); }
					Expect("do");
					Block b = BlockUntil(new[] { "end" });
					Expect("end");
					return new SForNum { Var = v1, From = from, To = to, Step = step, Body = b };
				}

				List<string> vars = new List<string> { v1 };
				while (Is(",")) { Next(); vars.Add(ExpectName()); }
				Expect("in");
				List<Expr> ex = ExprList();
				Expect("do");
				Block bb = BlockUntil(new[] { "end" });
				Expect("end");
				return new SForIn { Vars = vars, Exprs = ex, Body = bb };
			}

			if (Is("function"))
			{
				Next();
				Expr target = new EName { Name = ExpectName() };

				while (Is(".")) { Next(); target = new EField { Obj = target, Name = ExpectName() }; }
				if (Is(":"))
				{
					Next();
					target = new EField { Obj = target, Name = ExpectName() };
				}

				FuncBody fb = FuncBodyRest();
				return new SFuncStat { Target = target, Body = fb };
			}

			if (Is("local"))
			{
				Next();

				if (Is("function"))
				{
					Next();
					string nm = ExpectName();
					FuncBody fb = FuncBodyRest();
					return new SLocalFunc { Name = nm, Body = fb };
				}

				List<string> names = new List<string> { ExpectName() };

				while (Is(",")) { Next(); names.Add(ExpectName()); }

				List<Expr> ex = new List<Expr>();
				if (Is("=")) { Next(); ex = ExprList(); }

				return new SLocal { Names = names, Exprs = ex };
			}

			// 表达式语句：赋值或者函数调用
			Expr e = SuffixedExpr();

			if (Is("=") || Is(","))
			{
				List<Expr> targets = new List<Expr> { e };

				while (Is(",")) { Next(); targets.Add(SuffixedExpr()); }

				Expect("=");
				return new SAssign { Targets = targets, Exprs = ExprList() };
			}

			return new SCall { Call = e };
		}

		Stat IfStat()
		{
			Expect("if");
			SIf s = new SIf();
			s.Clauses.Add(new IfClause { Cond = Expr(), Body = BlockUntil(new[] { "then", "elseif", "else", "end" }) });

			// 上面的 BlockUntil 会在 then 之前就停住，这里补上
			if (Is("then")) { Next(); s.Clauses[0].Body = BlockUntil(new[] { "elseif", "else", "end" }); }

			while (Is("elseif"))
			{
				Next();
				Expr c = Expr();
				Expect("then");
				s.Clauses.Add(new IfClause { Cond = c, Body = BlockUntil(new[] { "elseif", "else", "end" }) });
			}

			if (Is("else")) { Next(); s.Else = BlockUntil(new[] { "end" }); }

			Expect("end");
			return s;
		}

		Stat ReturnStat()
		{
			Expect("return");
			SReturn r = new SReturn();

			if (!Is("end") && !Is("elseif") && !Is("else") && !Is("until") && Cur.Kind != TK.Eof && !Is(";"))
				r.Exprs = ExprList();

			if (Is(";")) Next();
			return r;
		}

		FuncBody FuncBodyRest()
		{
			Expect("(");
			FuncBody fb = new FuncBody();

			if (!Is(")"))
			{
				if (Is("...")) { Next(); fb.Vararg = true; }
				else
				{
					fb.Params.Add(ExpectName());

					while (Is(","))
					{
						Next();
						if (Is("...")) { Next(); fb.Vararg = true; break; }
						fb.Params.Add(ExpectName());
					}
				}
			}

			Expect(")");
			fb.Body = BlockUntil(new[] { "end" });
			Expect("end");
			return fb;
		}

		List<Expr> ExprList()
		{
			List<Expr> r = new List<Expr> { Expr() };
			while (Is(",")) { Next(); r.Add(Expr()); }
			return r;
		}

		static readonly string[][] BinLevels =
		{
			new[] { "or" },
			new[] { "and" },
			new[] { "<", ">", "<=", ">=", "~=", "==" },
			new[] { ".." },
			new[] { "+", "-" },
			new[] { "*", "/", "%" },
			new[] { "^" }
		};

		Expr Expr() => BinLevel(0);

		Expr BinLevel(int lvl)
		{
			if (lvl >= BinLevels.Length) return Unary();

			Expr l = BinLevel(lvl + 1);

			while (Cur.Kind != TK.Eof && BinLevels[lvl].Contains(Cur.Text))
			{
				string op = Cur.Text;
				Next();

				// 右结合的运算符
				Expr r = (op == ".." || op == "^") ? BinLevel(lvl) : BinLevel(lvl + 1);
				l = new EBin { Op = op, L = l, R = r };
			}

			return l;
		}

		Expr Unary()
		{
			if (Is("not") || Is("-") || Is("#"))
			{
				string op = Cur.Text;
				Next();
				return new EUn { Op = op, E = Unary() };
			}

			return SuffixedExpr();
		}

		Expr SuffixedExpr()
		{
			Expr e = Primary();

			while (true)
			{
				if (Is(".")) { Next(); e = new EField { Obj = e, Name = ExpectName() }; }
				else if (Is("[")) { Next(); Expr k = Expr(); Expect("]"); e = new EIndex { Obj = e, Key = k }; }
				else if (Is(":"))
				{
					Next();
					string nm = ExpectName();
					e = new EMethod { Obj = e, Name = nm, Args = CallArgs() };
				}
				else if (Is("(") || Is("{") || Cur.Kind == TK.Str)
					e = new ECall { Fn = e, Args = CallArgs() };
				else break;
			}

			return e;
		}

		List<Expr> CallArgs()
		{
			if (Cur.Kind == TK.Str) { Expr s = new EStr { Raw = Cur.Text }; Next(); return new List<Expr> { s }; }

			if (Is("{")) return new List<Expr> { TableCons() };

			Expect("(");
			if (Is(")")) { Next(); return new List<Expr>(); }
			List<Expr> a = ExprList();
			Expect(")");
			return a;
		}

		Expr Primary()
		{
			if (Is("nil")) { Next(); return new ENil(); }
			if (Is("true")) { Next(); return new ETrue(); }
			if (Is("false")) { Next(); return new EFalse(); }
			if (Is("...")) { Next(); return new EVararg(); }

			if (Is("function"))
			{
				Next();
				return new EFunc { Body = FuncBodyRest() };
			}

			if (Is("{")) return TableCons();

			if (Is("("))
			{
				Next();
				Expr e = Expr();
				Expect(")");
				return new EParen { E = e };
			}

			if (Cur.Kind == TK.Number) { Expr e = new ENum { Raw = Cur.Text }; Next(); return e; }
			if (Cur.Kind == TK.Str) { Expr e = new EStr { Raw = Cur.Text }; Next(); return e; }
			if (Cur.Kind == TK.Name) { Expr e = new EName { Name = Cur.Text }; Next(); return e; }

			throw new Exception("无法解析的表达式，token = " + Cur.Text);
		}

		Expr TableCons()
		{
			Expect("{");
			ETable tb = new ETable();

			while (!Is("}"))
			{
				if (Is("["))
				{
					Next();
					Expr k = Expr();
					Expect("]");
					Expect("=");
					tb.Fields.Add(new TableField { Key = k, Value = Expr() });
				}
				else if (Cur.Kind == TK.Name && Peek(1).Kind == TK.Op && Peek(1).Text == "=")
				{
					string nm = Cur.Text;
					Next();
					Next();
					tb.Fields.Add(new TableField { Key = new EStr { Raw = "\"" + nm + "\"" }, Value = Expr() });
				}
				else
					tb.Fields.Add(new TableField { Value = Expr() });

				if (Is(",") || Is(";")) Next();
				else break;
			}

			Expect("}");
			return tb;
		}
	}

	#endregion

	#region 输出

	static class Emit
	{
		public static string Block(Block b) => string.Join("\n", b.Stats.Select(Stat));

		public static string Stat(Stat s)
		{
			if (s is SEmpty) return "";
			if (s is SRaw) return ((SRaw)s).Text;
			if (s is SBreak) return "break;";
			if (s is SDo) return "do\n" + Block(((SDo)s).Body) + "\nend;";

			if (s is SWhile)
			{
				SWhile w = (SWhile)s;
				return "while " + Expr(w.Cond) + " do\n" + Block(w.Body) + "\nend;";
			}

			if (s is SRepeat)
			{
				SRepeat rp = (SRepeat)s;
				return "repeat\n" + Block(rp.Body) + "\nuntil " + Expr(rp.Cond) + ";";
			}

			if (s is SIf)
			{
				SIf f = (SIf)s;
				StringBuilder sb = new StringBuilder();
				sb.Append("if ").Append(Expr(f.Clauses[0].Cond)).Append(" then\n").Append(Block(f.Clauses[0].Body)).Append("\n");

				for (int i = 1; i < f.Clauses.Count; i++)
					sb.Append("elseif ").Append(Expr(f.Clauses[i].Cond)).Append(" then\n").Append(Block(f.Clauses[i].Body)).Append("\n");

				if (f.Else != null)
					sb.Append("else\n").Append(Block(f.Else)).Append("\n");

				sb.Append("end;");
				return sb.ToString();
			}

			if (s is SForNum)
			{
				SForNum fn = (SForNum)s;
				string head = "for " + fn.Var + "=" + Expr(fn.From) + "," + Expr(fn.To);
				if (fn.Step != null) head += "," + Expr(fn.Step);
				return head + " do\n" + Block(fn.Body) + "\nend;";
			}

			if (s is SForIn)
			{
				SForIn fi = (SForIn)s;
				return "for " + string.Join(",", fi.Vars) + " in " + ExprList(fi.Exprs) + " do\n" + Block(fi.Body) + "\nend;";
			}

			if (s is SLocal)
			{
				SLocal l = (SLocal)s;
				string r = "local " + string.Join(",", l.Names);
				if (l.Exprs.Count > 0) r += "=" + ExprList(l.Exprs);
				return r + ";";
			}

			if (s is SLocalFunc)
			{
				SLocalFunc lf = (SLocalFunc)s;
				return "local function " + lf.Name + FuncBodyText(lf.Body) + ";";
			}

			if (s is SFuncStat)
			{
				SFuncStat fs = (SFuncStat)s;
				return "function " + Expr(fs.Target) + FuncBodyText(fs.Body) + ";";
			}

			if (s is SAssign)
			{
				SAssign a = (SAssign)s;
				return string.Join(",", a.Targets.Select(Expr)) + "=" + ExprList(a.Exprs) + ";";
			}

			if (s is SCall) return Expr(((SCall)s).Call) + ";";

			if (s is SReturn)
			{
				SReturn r = (SReturn)s;
				return r.Exprs.Count == 0 ? "return;" : "return " + ExprList(r.Exprs) + ";";
			}

			throw new Exception("未知语句");
		}

		static string FuncBodyText(FuncBody fb)
		{
			string ps = string.Join(",", fb.Params);
			if (fb.Vararg) ps += (ps.Length > 0 ? ",..." : "...");
			return "(" + ps + ")\n" + Block(fb.Body) + "\nend";
		}

		static string ExprList(List<Expr> l) => string.Join(",", l.Select(Expr));

		public static string Expr(Expr e)
		{
			if (e is ENil) return "nil";
			if (e is ETrue) return "true";
			if (e is EFalse) return "false";
			if (e is EVararg) return "...";
			if (e is ENum) return ((ENum)e).Raw;
			if (e is EStr) return ((EStr)e).Raw;
			if (e is EName) return ((EName)e).Name;
			if (e is EFunc) return "function" + FuncBodyText(((EFunc)e).Body);
			if (e is EField) { EField f = (EField)e; return Expr(f.Obj) + "." + f.Name; }
			if (e is EIndex) { EIndex x = (EIndex)e; return Expr(x.Obj) + "[" + Expr(x.Key) + "]"; }
			if (e is ECall) { ECall c = (ECall)e; return Expr(c.Fn) + "(" + ExprList(c.Args) + ")"; }
			if (e is EMethod) { EMethod m = (EMethod)e; return Expr(m.Obj) + ":" + m.Name + "(" + ExprList(m.Args) + ")"; }
			if (e is EBin) { EBin b = (EBin)e; string sp = (b.Op == "and" || b.Op == "or") ? " " : ""; return "(" + Expr(b.L) + sp + b.Op + sp + Expr(b.R) + ")"; }
			if (e is EUn) { EUn u = (EUn)e; return "(" + u.Op + " " + Expr(u.E) + ")"; }
			if (e is EParen) return "(" + Expr(((EParen)e).E) + ")";

			if (e is ETable)
			{
				ETable tb = (ETable)e;
				List<string> parts = new List<string>();

				foreach (TableField f in tb.Fields)
					parts.Add(f.Key == null ? Expr(f.Value) : "[" + Expr(f.Key) + "]=" + Expr(f.Value));

				return "{" + string.Join(",", parts) + "}";
			}

			throw new Exception("未知表达式");
		}
	}

	#endregion

	#region 平坦化

	// 一个碎片：要么是一段直线代码，要么是一次条件跳转
	class Unit
	{
		public List<Stat> Body;
		public Expr Cond;
		public Unit Then, Else, Next;
		public int State;
	}

	class Flattener
	{
		readonly Random r;
		int uid;

		public Flattener(int? seed = null) => r = seed.HasValue ? new Random(seed.Value) : new Random();

		public string Flatten(string source)
		{
			Block root = Parser.Parse(source);
			CollectNames(root);
			Walk(root);
			return Emit.Block(root);
		}

		// ---------------------------------------------------------------- 变量名

		// 源码里已经出现过的标识符，生成的局部变量必须避开它们（机器里的 local 会遮蔽外层同名变量）
		readonly HashSet<string> taken = new HashSet<string>();

		// Lua 关键字不能当变量名（2 个字母的就有 in / do / if / or）
		static readonly HashSet<string> LuaKeywords = new HashSet<string>
		{
			"and", "break", "do", "else", "elseif", "end", "false", "for", "function", "if", "in",
			"local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while"
		};


		string NewName()
		{
			const string L = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

			for (int i = 0; i < 4000; i++)
			{
				string n = r.Next(3) == 0
					? L.Substring(r.Next(52), 1)
					: L.Substring(r.Next(52), 1) + L.Substring(r.Next(52), 1);

				if (!LuaKeywords.Contains(n) && taken.Add(n)) return n;
			}

			// 极端情况兜底（正常到不了）
			string f;
			do { f = "v" + uid++; } while (!taken.Add(f));
			return f;
		}

		void CollectNames(Block b)
		{
			foreach (Stat s in b.Stats)
			{
				if (s is SLocal)
				{
					foreach (string n in ((SLocal)s).Names) taken.Add(n);
					CollectNames(((SLocal)s).Exprs);
				}
				else if (s is SLocalFunc) { SLocalFunc f = (SLocalFunc)s; taken.Add(f.Name); CollectNames(f.Body); }
				else if (s is SFuncStat) { SFuncStat f = (SFuncStat)s; CollectNames(f.Target); CollectNames(f.Body); }
				else if (s is SAssign) { CollectNames(((SAssign)s).Targets); CollectNames(((SAssign)s).Exprs); }
				else if (s is SCall) CollectNames(((SCall)s).Call);
				else if (s is SDo) CollectNames(((SDo)s).Body);
				else if (s is SWhile) { CollectNames(((SWhile)s).Cond); CollectNames(((SWhile)s).Body); }
				else if (s is SRepeat) { CollectNames(((SRepeat)s).Body); CollectNames(((SRepeat)s).Cond); }
				else if (s is SIf)
				{
					SIf f = (SIf)s;
					foreach (IfClause c in f.Clauses) { CollectNames(c.Cond); CollectNames(c.Body); }
					if (f.Else != null) CollectNames(f.Else);
				}
				else if (s is SForNum) { SForNum f = (SForNum)s; taken.Add(f.Var); CollectNames(f.From); CollectNames(f.To); CollectNames(f.Step); CollectNames(f.Body); }
				else if (s is SForIn) { SForIn f = (SForIn)s; foreach (string n in f.Vars) taken.Add(n); CollectNames(f.Exprs); CollectNames(f.Body); }
				else if (s is SReturn) CollectNames(((SReturn)s).Exprs);
			}
		}

		void CollectNames(List<Expr> l)
		{
			foreach (Expr e in l) CollectNames(e);
		}

		void CollectNames(Expr e)
		{
			if (e == null) return;

			if (e is EName) taken.Add(((EName)e).Name);
			else if (e is EFunc) CollectNames(((EFunc)e).Body);
			else if (e is EField) CollectNames(((EField)e).Obj);
			else if (e is EIndex) { CollectNames(((EIndex)e).Obj); CollectNames(((EIndex)e).Key); }
			else if (e is ECall) { CollectNames(((ECall)e).Fn); CollectNames(((ECall)e).Args); }
			else if (e is EMethod) { CollectNames(((EMethod)e).Obj); CollectNames(((EMethod)e).Args); }
			else if (e is EBin) { CollectNames(((EBin)e).L); CollectNames(((EBin)e).R); }
			else if (e is EUn) CollectNames(((EUn)e).E);
			else if (e is EParen) CollectNames(((EParen)e).E);
			else if (e is ETable) foreach (TableField f in ((ETable)e).Fields) { CollectNames(f.Key); CollectNames(f.Value); }
		}

		void CollectNames(FuncBody f)
		{
			foreach (string n in f.Params) taken.Add(n);
			CollectNames(f.Body);
		}

		// ---------------------------------------------------------------- 遍历

		void Walk(Block b)
		{
			foreach (Stat s in b.Stats)
			{
				if (s is SDo) Sub(((SDo)s).Body);
				else if (s is SWhile) Sub(((SWhile)s).Body);
				else if (s is SRepeat) Sub(((SRepeat)s).Body);
				else if (s is SForNum) Sub(((SForNum)s).Body);
				else if (s is SForIn) Sub(((SForIn)s).Body);
				else if (s is SLocalFunc) { Walk(((SLocalFunc)s).Body.Body); TryFlatten(((SLocalFunc)s).Body.Body); }
				else if (s is SFuncStat) { Walk(((SFuncStat)s).Body.Body); TryFlatten(((SFuncStat)s).Body.Body); }
				else if (s is SIf)
				{
					foreach (IfClause c in ((SIf)s).Clauses) Sub(c.Body);
					if (((SIf)s).Else != null) Sub(((SIf)s).Else);
				}

				if (s is SLocal) WalkExprs(((SLocal)s).Exprs);
				else if (s is SAssign) WalkExprs(((SAssign)s).Exprs);
				else if (s is SCall) WalkExpr(((SCall)s).Call);
				else if (s is SReturn) WalkExprs(((SReturn)s).Exprs);
			}

			TryFlatten(b);
		}

		void Sub(Block b) { Walk(b); }

		void WalkExprs(List<Expr> l) { foreach (Expr e in l) WalkExpr(e); }

		void WalkExpr(Expr e)
		{
			if (e == null) return;

			if (e is EFunc) { Walk(((EFunc)e).Body.Body); TryFlatten(((EFunc)e).Body.Body); }
			else if (e is EField) WalkExpr(((EField)e).Obj);
			else if (e is EIndex) { WalkExpr(((EIndex)e).Obj); WalkExpr(((EIndex)e).Key); }
			else if (e is ECall) { WalkExpr(((ECall)e).Fn); WalkExprs(((ECall)e).Args); }
			else if (e is EMethod) { WalkExpr(((EMethod)e).Obj); WalkExprs(((EMethod)e).Args); }
			else if (e is EBin) { WalkExpr(((EBin)e).L); WalkExpr(((EBin)e).R); }
			else if (e is EUn) WalkExpr(((EUn)e).E);
			else if (e is EParen) WalkExpr(((EParen)e).E);
			else if (e is ETable) foreach (TableField f in ((ETable)e).Fields) { WalkExpr(f.Key); WalkExpr(f.Value); }
		}

		// ---------------------------------------------------------------- 判定

		static bool NoBreaks(Block b)
		{
			foreach (Stat s in b.Stats)
				if (s is SBreak) return false;

			return true;
		}

		// 能拆：本级没有 local / local function / break，且至少两条语句
		static bool Flattenable(Block b)
		{
			if (b.Stats.Count < 2) return false;

			foreach (Stat s in b.Stats)
				if (s is SLocal || s is SLocalFunc || s is SBreak)
					return false;

			return true;
		}

		// 这个 if 能不能拆成「分支碎片」：单条件 + 双分支 + 两支都没有 break
		static bool HasLocal(Block b)
		{
			foreach (Stat s in b.Stats)
				if (s is SLocal || s is SLocalFunc)
					return true;

			return false;
		}

		static bool SplitIf(SIf f) =>
			f.Clauses.Count == 1 && f.Else != null && f.Clauses[0].Body.Stats.Count > 0
			&& NoBreaks(f.Clauses[0].Body) && NoBreaks(f.Else)
			&& !HasLocal(f.Clauses[0].Body) && !HasLocal(f.Else);

		// ---------------------------------------------------------------- 组装

		void TryFlatten(Block b)
		{
			if (!Flattenable(b)) return;

			Unit head = BuildChain(b.Stats, null);
			if (head == null) return;

			List<Unit> all = Collect(head);
			if (all.Count < 2) return;

			b.Stats = Machine(head, all);
		}

		// 把一个语句表串成碎片链（返回入口）。tail 是这条链走完之后的去处，
		// 从后往前接，分支末尾天然落到 tail —— 不需要回头再补尾巴。
		Unit BuildChain(List<Stat> stats, Unit tail)
		{
			Unit next = tail;

			for (int i = stats.Count - 1; i >= 0; i--)
			{
				Stat s = stats[i];

				if (s is SIf f && SplitIf(f))
					next = new Unit
					{
						Cond = f.Clauses[0].Cond,
						Then = BuildChain(f.Clauses[0].Body.Stats, next),
						Else = BuildChain(f.Else.Stats, next),
						Next = next
					};
				else
					next = new Unit { Body = new List<Stat> { s }, Next = next };
			}

			return next;
		}

		static List<Unit> Collect(Unit head)
		{
			List<Unit> all = new List<Unit>();
			HashSet<Unit> seen = new HashSet<Unit>();
			Queue<Unit> q = new Queue<Unit>();
			q.Enqueue(head);

			while (q.Count > 0)
			{
				Unit u = q.Dequeue();
				if (u == null || !seen.Add(u)) continue;
				all.Add(u);
				q.Enqueue(u.Next);
				q.Enqueue(u.Then);
				q.Enqueue(u.Else);
			}

			return all;
		}

		// ---------------------------------------------------------------- 生成

		// 本机器的出口哨兵：每台机器随机，且保证不等于任何一个状态号
		int exit;

		// 本机器的一套「垃圾」符号：函数表 / 调用参数 / 数字，全部在机器头部声明
		string jt, ju, jn, jk0, jk1, jk2, jv1, jv2;

		static string Hex(int v) => "0x" + v.ToString("X4");

		// 随机小常量（十进制与十六进制交替，不用二进制字面量）
		int Junk(int avoid)
		{
			int v;
			do { v = r.Next(2, 0x3FF); } while (v == avoid);
			return v;
		}

		string Num(int v) => r.Next(3) == 0 ? v.ToString() : Hex(v);

		// 函数表调用：m[0x1E][0X11](_v)
		string Call() => jt + "[" + jk0 + "][" + (r.Next(2) == 0 ? jk1 : jk2) + "](" + ju + ")";

		static string P(string s) => "(" + s + ")";

		// 恒等于 0 的乱码。函数调用很贵（sha 那类重计算用例会被拖慢），
		// 所以一半外形不带调用，另一半才走函数表。
		string Zero()
		{
			int c = Junk(0);
			string C = Num(c);

			switch (r.Next(4))
			{
				case 0: return P(P(C + "-" + C) + "-" + C + "+" + C);
				case 1: return P("select(0x1," + C + ")-" + C + "-" + jn);
				case 2: return P(P(Call() + "-" + C + ">=" + C + " and " + C + " or " + C) + "-" + C);
				default: return P(P(Call() + " and " + C + " or " + C) + "-" + C + "-" + jn);
			}
		}

		// 三目选择：cond 为真取 a，否则取 b（a、b 都是非 nil 常量）
		static string Sel(string cond, string a, string b) => P(P(cond) + " and " + a + " or " + b);

		// 把「真布尔式」包成一大坨等价乱码：cond 成立时整式成立，不成立时不成立
		string Decide(string cond)
		{
			int a = Junk(0), b = Junk(a);
			if (b > a) { int t = a; a = b; b = t; }          // 保证 a > b，math.max 形态要用
			string A = Num(a), B = Num(b), D = Num(a - b);
			string sel = Sel(cond, A, B);

			switch (r.Next(8))
			{
				case 0: return P(sel + "==" + A);
				case 1: return P(sel + "-" + B + "==" + D);
				case 2: return P(sel + "-" + B + "+" + Zero() + "==" + D);
				case 3: return P("math.max(" + sel + "," + B + ")+" + Zero() + "==" + A);
				case 4: return P(Sel(cond, P(A + "+" + Zero()), P(B + "+" + Zero())) + "==" + A);
				case 5: return P(Zero() + "+" + sel + "-" + B + "==" + D);
				case 6: return P(sel + "-" + B + "-" + jn + "-" + jn + "+" + jn + "==" + D);
				default: return P(sel + "-" + B + "==" + D + "+" + Zero());
			}
		}

		// 恒真条件：照示例那种「常数 + 一段恒为常数的乱码」
		string TrueLit()
		{
			int k = Junk(0), c = Junk(k);
			string K = Num(k), C = Num(c);
			string smug = P(P(Call() + "-" + C + ">=" + C + " and " + C + " or " + C) + "-" + jn + "-" + jn + "+" + jn);

			switch (r.Next(5))
			{
				case 0: return P(K + "+" + smug);
				case 1: return "not " + P(P(Call() + "-" + C + ">=" + C + " and " + C + " or " + C) + "~=" + C);
				case 2: return P(K + "+" + P(Call() + "==" + K + " and " + C + " or " + K));
				case 3: return Decide(P(C + ">=" + C));
				default: return P(K + "+" + Zero() + "-" + Zero() + "+" + C);
			}
		}

		// 只跑一次的计数式循环边界：上下界取同一个随机常量
		string Once(int avoid)
		{
			int c = Junk(avoid);
			return Num(c) + "," + Num(c);
		}

		List<Stat> Machine(Unit head, List<Unit> all)
		{
			HashSet<int> used = new HashSet<int>();
			foreach (Unit u in all)
			{
				u.State = r.Next(2, 0x7FFE);
				while (!used.Add(u.State)) u.State = r.Next(2, 0x7FFE);
			}

			do { exit = r.Next(2, 0x7FFE); } while (used.Contains(exit));

			string sv = NewName();

			jt = NewName();
			ju = NewName();
			jn = NewName();
			jk0 = Hex(r.Next(2, 0x40));
			jk1 = Hex(r.Next(2, 0x40));
			do { jk2 = Hex(r.Next(2, 0x40)); } while (jk2 == jk1);
			jv1 = Num(r.Next(2, 0x3FF));
			jv2 = Num(r.Next(2, 0x3FF));

			List<Unit> sorted = all.OrderBy(x => x.State).ToList();
			string text = Dispatch(sorted, sv, 0);

			// 整台机器是一个原子语句：local 与 while 一旦被拆进不同的 if/else 分支，
			// 局部变量就走出作用域了。
			string head2 = "local " + sv + "=" + Hex(head.State) + ";\n"
			             + "local " + jt + "={[" + jk0 + "]={[" + jk1 + "]=function(_)return " + jv1 + " end,[" + jk2 + "]=function(_)return " + jv2 + " end}};\n"
			             + "local " + ju + "=" + Num(r.Next(2, 0x3FF)) + ";\n"
			             + "local " + jn + "=" + Num(0) + ";\n";

			return new List<Stat>
			{
				new SRaw { Text = head2 + "while " + LoopCond(sv) + " do\n" + text + "\nend;" }
			};
		}

		// 入口循环条件：sv 不等于出口哨兵就继续（外面再包一层乱码）
		string LoopCond(string sv) => Decide("(" + sv + "~=" + Hex(exit) + ")");

		// 派发：按状态号二分的 if/else 树
		string Dispatch(List<Unit> us, string sv, int depth)
		{
			if (us.Count == 1) return Leaf(us[0], sv);

			if (us.Count == 2)
				return "if " + Le(sv, us[0].State) + " then " + Leaf(us[0], sv) + " else " + Leaf(us[1], sv) + " end;\n";

			int mid = us.Count / 2;
			int k = us[mid - 1].State;

			string l = Dispatch(us.GetRange(0, mid), sv, depth + 1);
			string rr = Dispatch(us.GetRange(mid, us.Count - mid), sv, depth + 1);

			string body = "if " + Le(sv, k) + " then " + l + " else " + rr + " end;\n";

			// 偶尔把子树包进 while / for / repeat，形态更杂
			if (depth > 0 && r.Next(4) == 0)
			{
				switch (r.Next(3))
				{
					case 0: body = "while " + TrueLit() + " do " + body + " break end;\n"; break;
					case 1: body = "for " + NewName() + "=" + Once(0) + " do " + body + " end;\n"; break;
					default: body = "repeat " + body + " until " + TrueLit() + ";\n"; break;
				}
			}

			return body;
		}

		// 状态号比较统一走「乱码外形」
		string Le(string sv, int k) => Decide(r.Next(2) == 0 ? "(" + sv + "<=" + Num(k) + ")" : "(" + Num(k) + ">=" + sv + ")");
		string Eq(string sv, int k) => Decide(r.Next(2) == 0 ? "(" + sv + "==" + Num(k) + ")" : "(" + Num(k) + "==" + sv + ")");
		string Ne(string sv, int k) => Decide(r.Next(2) == 0 ? "(" + sv + "~=" + Num(k) + ")" : "(" + Num(k) + "~=" + sv + ")");

		string Leaf(Unit u, string sv)
		{
			string body = Body(u, sv);
			int s = u.State;

			switch (r.Next(6))
			{
				case 0: return "if " + Eq(sv, s) + " then " + body + " end;\n";
				case 1: return "if not (" + Ne(sv, s) + ") then " + body + " end;\n";
				case 2: return "while " + Eq(sv, s) + " do " + body + " end;\n";
				case 3: return "for " + NewName() + "=" + Once(0) + " do " + body + " end;\n";
				case 4: return "repeat " + body + " until " + Ne(sv, s) + ";\n";
				default: return "if " + Eq(sv, s) + " then " + body + " else " + sv + " = (" + Ne(sv, s) + ") and " + sv + " end;\n";
			}
		}

		string Body(Unit u, string sv)
		{
			StringBuilder sb = new StringBuilder();

			if (u.Cond != null)
			{
				string t = Hex(u.Then != null ? u.Then.State : exit);
				string e = Hex(u.Else != null ? u.Else.State : exit);

				switch (r.Next(2))
				{
					case 0:
						sb.Append("if ").Append(Emit.Expr(u.Cond)).Append(" then ").Append(sv).Append("=").Append(t)
						  .Append(" else ").Append(sv).Append("=").Append(e).Append(" end;\n");
						break;
					default:
						sb.Append(sv).Append("=").Append(e).Append(";\nif ").Append(Emit.Expr(u.Cond))
						  .Append(" then ").Append(sv).Append("=").Append(t).Append(" end;\n");
						break;
				}

				return sb.ToString();
			}

			bool endsWithReturn = false;

			foreach (Stat s in u.Body)
			{
				sb.Append(Emit.Stat(s)).Append("\n");
				if (s is SReturn) endsWithReturn = true;
			}

			if (!endsWithReturn)
				sb.Append(sv).Append("=").Append(Hex(u.Next != null ? u.Next.State : exit)).Append(";\n");

			return sb.ToString();
		}
	}

	#endregion
}
