using System;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Text;
using IronBrew2.Bytecode_Library.Bytecode;
using IronBrew2.Bytecode_Library.IR;
using IronBrew2.Obfuscator;
using IronBrew2.Obfuscator.Control_Flow;
using IronBrew2.Obfuscator.Encryption;
using IronBrew2.Obfuscator.VM_Generation;

namespace IronBrew2
{
	public static class IB2
	{
		public static Random Random = new Random();
		private static Encoding _fuckingLua = Encoding.GetEncoding(28591);

		public static bool Obfuscate(string path, string input, ObfuscationSettings settings, out string error)
		{
			try
			{
				error = "";

				string OS = Environment.OSVersion.Platform == PlatformID.Unix ? "/usr/bin/" : "";
				
				string l = Path.Combine(path, "luac.out");

				if (!File.Exists(input))
					throw new Exception("Invalid input file.");

				Console.WriteLine("Checking file...");
				
				Process proc = new Process
				       {
					       StartInfo =
					       {
						       FileName  = $"{OS}luac",
						       Arguments = "-o \"" + l + "\" \"" + input + "\"",
						       UseShellExecute = false,
						       RedirectStandardError = true,
						       RedirectStandardOutput = true
					       }
				       };

				string err = "";
				
				proc.OutputDataReceived += (sender, args) => { err += args.Data; };
				proc.ErrorDataReceived += (sender, args) => { err += args.Data; };

				proc.Start();
				proc.BeginOutputReadLine();
				proc.BeginErrorReadLine();
				proc.WaitForExit();

				error = err;
				
				if (!File.Exists(l))
					return false;
				
				File.Delete(l);
				string t0 = Path.Combine(path, "t0.lua");

				// 源码处理交给 darklua（原先是 LuaSrcDiet）。第一遍只去注释：
				// 后面的常量加密是按源码文本做正则的，先把注释里的字符串摘掉。
				string stripCfg = Path.Combine(path, "darklua-strip.json");
				File.WriteAllText(stripCfg, "{\"rules\":[\"remove_comments\"]}", _fuckingLua);

				Console.WriteLine("Stripping comments...");

				proc = new Process
				       {
					       StartInfo =
					       {
						       FileName = $"{OS}darklua",
						       Arguments = $"process \"{input}\" \"{t0}\" --config \"{stripCfg}\"",
						       UseShellExecute        = false,
						       RedirectStandardError  = true,
						       RedirectStandardOutput = true
					       }
				       };

				proc.OutputDataReceived += (sender, args) => { err += args.Data; };
				proc.ErrorDataReceived  += (sender, args) => { err += args.Data; };

				proc.Start();
				proc.BeginOutputReadLine();
				proc.BeginErrorReadLine();
				proc.WaitForExit();

				error = err;

				if (!File.Exists(t0))
					return false;

				string t1 = Path.Combine(path, "t1.lua");
				
				Console.WriteLine("Compiling...");

				File.WriteAllText(t1, new ConstantEncryption(settings, File.ReadAllText(t0, _fuckingLua)).EncryptStrings());
				proc = new Process
				       {
					       StartInfo =
					       {
						       FileName  = $"{OS}luac",
						       Arguments = "-o \"" + l + "\" \"" + t1 + "\"",
						       UseShellExecute = false,
						       RedirectStandardError = true,
						       RedirectStandardOutput = true
					       }
				       };

				proc.OutputDataReceived += (sender, args) => { err += args.Data; };
				proc.ErrorDataReceived += (sender, args) => { err += args.Data; };

				proc.Start();
				proc.BeginOutputReadLine();
				proc.BeginErrorReadLine();
				proc.WaitForExit();

				error = err;

				if (!File.Exists(l))
					return false;
				
				Console.WriteLine("Obfuscating...");

				Deserializer des    = new Deserializer(File.ReadAllBytes(l));
				Chunk lChunk = des.DecodeFile();

				if (settings.ControlFlow)
				{
					CFContext cf = new CFContext(lChunk);
					cf.DoChunks();
				}

				Console.WriteLine("Serializing...");
				
				//shuffle stuff
				//lChunk.Constants.Shuffle();
				//lChunk.Functions.Shuffle();

				ObfuscationContext context = new ObfuscationContext(lChunk);

				string t2 = Path.Combine(path, "t2.lua");
				string c = new Generator(context).GenerateVM(settings);

				if (Environment.GetEnvironmentVariable("IKRX_DUMP_VM") != null)
					File.WriteAllText(Path.Combine(path, "vm_pre.lua"), c, _fuckingLua);

				// 加一层外壳：整段 VM 被包进一个函数，用到的标准库/全局全部作为参数传进去，
				// 外面再套 select(2, "IKRX", ...) —— "IKRX" 只是诱饵字符串，select 会把它丢掉，
				// 真正的返回值（被混淆脚本自己的 return）原样透传出去。
				const string shellParams =
					"string,table,math,bit,print,getfenv,setmetatable,select,unpack,tonumber";
				c = "return select(2,\"IKRX\",(function(" + shellParams + ")\n"
					+ c
					+ "\nend)(" + shellParams + "))";

				// 片段是首尾直接相接的，handler 体自己带分号时会出现 ";;"，
				// Lua 5.1 不允许空语句，这里先折叠掉
				c = IronBrew2.Obfuscator.LuaText.CollapseEmptyStatements(c);

				File.WriteAllText(t2, c, _fuckingLua);

				string t3 = Path.Combine(path, "t3.lua");

				// 第二遍是真正的压缩：去注释 + 去空白 + 局部变量重命名，输出 dense 格式。
				string minifyCfg = Path.Combine(path, "darklua-minify.json");
				// generator 必须写在配置里：命令行的 --format 会把 column_span 重置回默认的 80，
				// 那样输出会被折成多行，压不干净。include_functions 让 VM 模板里的
				// local function（Wrap / Deserialize / gBits32 …）一起改名。
				File.WriteAllText(minifyCfg,
					"{\"generator\":{\"name\":\"dense\",\"column_span\":1000000}," +
					"\"rules\":[\"remove_comments\",\"remove_spaces\"," +
					"{\"rule\":\"rename_variables\",\"include_functions\":true}]}", _fuckingLua);

				Console.WriteLine("Minifying...");

				proc = new Process
				       {
					       StartInfo =
					       {
						       FileName  = $"{OS}darklua",
						       Arguments = $"process \"{t2}\" \"{t3}\" --config \"{minifyCfg}\"",
						       UseShellExecute        = false,
						       RedirectStandardError  = true,
						       RedirectStandardOutput = true
					       }
				       };

				proc.OutputDataReceived += (sender, args) => { err += args.Data; };
				proc.ErrorDataReceived  += (sender, args) => { err += args.Data; };

				proc.Start();
				proc.BeginOutputReadLine();
				proc.BeginErrorReadLine();
				proc.WaitForExit();

				error = err;

				if (!File.Exists(t3))
					return false;
				
				Console.WriteLine("Watermark...");

				string body = File.ReadAllText(t3, _fuckingLua).Replace("\n", " ");

				// payload 换成 [==[ ... ]==] 长括号：字母表里既没有 [ 也没有 ]，
				// 所以这段字符串永远不会被提前闭合；darklua 会自己挑引号形式，这里按实际形态统一换掉。
				string pay = Generator.LastPayload;
				if (!string.IsNullOrEmpty(pay))
				{
					if (body.Contains("[[" + pay + "]]"))
						body = body.Replace("[[" + pay + "]]", "[==[" + pay + "]==]");
					else if (body.Contains("'" + pay + "'"))
						body = body.Replace("'" + pay + "'", "[==[" + pay + "]==]");
					else if (body.Contains("\"" + pay + "\""))
						body = body.Replace("\"" + pay + "\"", "[==[" + pay + "]==]");
				}

				// 产物直接写正文：不打任何 banner / 版本号 / 实现名
				File.WriteAllText(Path.Combine(path, "out.lua"), body, _fuckingLua);
				return true;
			}
			catch (Exception e)
			{
				Console.WriteLine("ERROR");
				Console.WriteLine(e);

				error = e.ToString();
				return false;
			}
		}
	}
}