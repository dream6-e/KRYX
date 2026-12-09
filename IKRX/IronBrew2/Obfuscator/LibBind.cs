using System;
using System.Collections.Generic;
using System.Text;

namespace IronBrew2.Obfuscator
{
	// 把 VM 模板里对全局/标准库的引用，改成「从外壳表里取出来的短局部变量」——
	// 也就是 Luraph 的那个形状：
	//
	//   [87]=function(j,o,w,E,Z,...)local s,X,d,L,M,G,z,W,v,F,C,D,I,g,_,r,m,K=j[66],j[58],j[83],j[68],j[57],j[16],j[67],j[60],j[124],j[10],j[39],j[99],j[1],j[81],j[15],j[8],j[7],j.qv;
	//
	// 改完以后 VM 体里不再有 `local string,table,math,…=j[…]` 这种中间层，
	// 也不会再出现 `local a=string.byte` 这种二次拷贝：直接把成员取成短名用。
	public static class LibBind
	{
		// 模板里以 lib.member 形式访问的库
		private static readonly string[] Libs =
		{
			"string", "table", "math", "bit", "print", "getfenv", "setmetatable", "select", "unpack", "tonumber"
		};

		// 模板里直接按名字调用的全局
		private static readonly string[] Globals =
		{
			"xpcall", "error", "tostring", "pcall", "type", "next", "ipairs", "pairs", "rawget", "rawset",
			"assert", "collectgarbage", "loadstring", "load", "dofile", "require", "os", "io", "coroutine", "debug"
		};

		private static readonly HashSet<string> LibSet = new HashSet<string>(Libs);
		private static readonly HashSet<string> GlobalSet = new HashSet<string>(Globals);

		private static int NextSig(List<LuaTok> toks, int i)
		{
			for (int k = i + 1; k < toks.Count; k++)
				if (toks[k].Kind != LuaKind.Space && toks[k].Kind != LuaKind.Comment)
					return k;
			return -1;
		}

		private static int PrevSig(List<LuaTok> toks, int i)
		{
			for (int k = i - 1; k >= 0; k--)
				if (toks[k].Kind != LuaKind.Space && toks[k].Kind != LuaKind.Comment)
					return k;
			return -1;
		}

		// 占位名：Qza、Qzb…（模板里不可能出现，最后会被 Rename 改成 a,b,c…）
		private static string Placeholder(int i)
		{
			const string a = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
			return "Qz" + a[i % a.Length] + (i >= a.Length ? a[(i / a.Length) % a.Length].ToString() : "");
		}

		// 生成开头那一句：local Qza,Qzb,…=j[12],j[7],…;
		// 占位名会被 Rename.Locals 按出现顺序改成 a,b,c,…（正好是 Luraph 的样子）
		public static string Prologue(List<string> exprs, Dictionary<string, int> slot)
		{
			if (exprs.Count == 0) return "";

			StringBuilder sb = new StringBuilder("local ");
			for (int i = 0; i < exprs.Count; i++)
			{
				if (i > 0) sb.Append(',');
				sb.Append(Placeholder(i));
			}

			sb.Append('=');
			for (int i = 0; i < exprs.Count; i++)
			{
				if (i > 0) sb.Append(',');
				sb.Append("j[").Append(slot[exprs[i]]).Append(']');
			}

			return sb.Append(';').ToString();
		}

		public static string Bind(string vm, out List<string> exprs)
		{
			List<LuaTok> toks = LuaLex.Tokens(vm);
			Dictionary<string, string> alias = new Dictionary<string, string>();
			exprs = new List<string>();
			StringBuilder sb = new StringBuilder(vm.Length + 256);

			for (int i = 0; i < toks.Count; i++)
			{
				LuaTok t = toks[i];

				if (t.Kind == LuaKind.Name)
				{
					string name = LuaLex.Text(vm, t);
					bool isLib = LibSet.Contains(name);
					bool isGlobal = GlobalSet.Contains(name);

					// 字段访问 / 方法访问里的名字不是变量
					int pv = PrevSig(toks, i);
					bool afterField = pv >= 0 && toks[pv].Kind == LuaKind.Symbol &&
					                  (vm[toks[pv].Start] == '.' || vm[toks[pv].Start] == ':');

					if ((isLib || isGlobal) && !afterField)
					{
						int nx = NextSig(toks, i);
						string expr = null;
						int last = i;

						if (isLib && nx >= 0 && toks[nx].Kind == LuaKind.Symbol && vm[toks[nx].Start] == '.')
						{
							int nx2 = cx(toks, nx, vm);
							if (nx2 > 0 && toks[nx2].Kind == LuaKind.Name)
							{
								expr = name + "." + LuaLex.Text(vm, toks[nx2]);
								last = nx2;
							}
						}

						if (expr == null)
							expr = name;

						string ph;
						if (!alias.TryGetValue(expr, out ph))
						{
							ph = Placeholder(exprs.Count);
							alias[expr] = ph;
							exprs.Add(expr);
						}

						sb.Append(ph);
						i = last;
						continue;
					}
				}

				sb.Append(vm, t.Start, t.End - t.Start);
			}

			return DropCopies(sb.ToString(), new HashSet<string>(alias.Values));
		}

		private static int cx(List<LuaTok> toks, int i, string vm)
		{
			return NextSig(toks, i);
		}

		// `local Byte = Qza;` 这种纯拷贝：把 Byte 全部换成 Qza，然后删掉这条声明
		private static string DropCopies(string src, HashSet<string> aliases)
		{
			List<LuaTok> toks = LuaLex.Tokens(src);

			for (int pass = 0; pass < 200; pass++)
			{
				bool changed = false;

				for (int i = 0; i < toks.Count; i++)
				{
					if (toks[i].Kind != LuaKind.Keyword || LuaLex.Text(src, toks[i]) != "local") continue;

					int a = NextSig(toks, i);
					if (a < 0 || toks[a].Kind != LuaKind.Name) continue;

					int b = NextSig(toks, a);
					if (b < 0 || toks[b].Kind != LuaKind.Symbol || src[toks[b].Start] != '=') continue;

					int c = NextSig(toks, b);
					if (c < 0 || toks[c].Kind != LuaKind.Name) continue;

					string name = LuaLex.Text(src, toks[a]);
					string rhs = LuaLex.Text(src, toks[c]);
					if (!aliases.Contains(rhs)) continue;

					// 只处理 `local X = <别名>;` 这种纯拷贝；`local X = <别名> or …` 之类的留着
					int d = NextSig(toks, c);
					if (d < 0 || toks[d].Kind != LuaKind.Symbol || src[toks[d].Start] != ';') continue;

					// name 不能被重新赋值，也不能当形参/多返回值声明的一部分
					bool bad = false;
					for (int k = 0; k < toks.Count; k++)
					{
						if (toks[k].Kind != LuaKind.Name) continue;
						if (LuaLex.Text(src, toks[k]) != name) continue;
						if (k == a) continue;

						int nx = NextSig(toks, k);
						if (nx >= 0 && toks[nx].Kind == LuaKind.Symbol &&
						    (src[toks[nx].Start] == '=' || src[toks[nx].Start] == ','))
						{
							bad = true;
							break;
						}

					}

					if (bad) continue;

					// 删除 `local name = rhs ;`
					int delStart = toks[i].Start;
					int delEnd = toks[d].End;

					StringBuilder sb = new StringBuilder(src.Length);
					for (int k = 0; k < toks.Count; k++)
					{
						LuaTok t = toks[k];
						if (t.Start >= delStart && t.End <= delEnd) continue;

						if (t.Kind == LuaKind.Name && LuaLex.Text(src, t) == name)
							sb.Append(rhs);
						else
							sb.Append(src, t.Start, t.End - t.Start);
					}

					src = sb.ToString();
					toks = LuaLex.Tokens(src);
					changed = true;
					break;
				}

				if (!changed) break;
			}

			return src;
		}
	}
}
