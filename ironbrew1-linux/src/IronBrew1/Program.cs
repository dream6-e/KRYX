using IronBrew1.Bytecode;
using IronBrew1.Bytecode.IR;
using IronBrew1.Obfuscation;

using IronBrew1.Obfuscation.Encryption;
using IronBrew1.Obfuscation.VM;
using IronBrew1.Rewriters;
using Loretta.CodeAnalysis;
using Loretta.CodeAnalysis.Lua;
using Loretta.CodeAnalysis.Lua.Experimental;
using IronBrew1.Compiler;
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Security.Cryptography;
using System.Text;
using System.Text.RegularExpressions;

namespace IronBrew1
{
    public static class IronBrew
    {
        public static Random Random = new Random();
        private static Encoding LuaEncoding = Encoding.GetEncoding(28591);

        public static string String(int length)
        {
            const string chars = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
            return new string(Enumerable.Repeat(chars, length).Select(s => s[RandomNumberGenerator.GetInt32(s.Length)]).ToArray());
        }

        public static bool Obfuscate(string path, string input, ObfuscationSettings settings, out string error)
        {
            var source = File.Exists(input) ? File.ReadAllText(input) : input;
            try
            {
                string l = Path.Combine(path, "luac.out");
                string workingFile = Path.Combine(path, "working_source.lua");
                error = "";

                string baseDir = AppDomain.CurrentDomain.BaseDirectory;
                string configPath = Path.Combine(baseDir, "darkluaconfig.json");
                if (!File.Exists(configPath))
                    configPath = "darkluaconfig.json";

                string darkluaPath = "darklua";
                string home = Environment.GetFolderPath(Environment.SpecialFolder.UserProfile);
                string cargoDarklua = Path.Combine(home, ".cargo", "bin", "darklua.exe");
                string appDarkluaExe = Path.Combine(baseDir, "darklua.exe");
                string appDarklua = Path.Combine(baseDir, "darklua");
                if (File.Exists(appDarkluaExe))
                    darkluaPath = appDarkluaExe;
                else if (File.Exists(appDarklua))
                    darkluaPath = appDarklua;
                else if (File.Exists(cargoDarklua))
                    darkluaPath = cargoDarklua;

                File.WriteAllText(workingFile, source);

                Process proc = new Process
                {
                    StartInfo =
                    {
                        FileName = darkluaPath,
                        Arguments = $"process --config \"{configPath}\" \"{workingFile}\" \"{workingFile}\"",
                        UseShellExecute = false,
                        RedirectStandardError = true,
                        RedirectStandardOutput = true
                    }
                };

                string err = "";
                proc.OutputDataReceived += (sender, args) => { if (args.Data != null) err += args.Data + "\n"; };
                proc.ErrorDataReceived += (sender, args) => { if (args.Data != null) err += args.Data + "\n"; };

                proc.Start();
                proc.BeginOutputReadLine();
                proc.BeginErrorReadLine();
                proc.WaitForExit();

                if (proc.ExitCode != 0)
                {
                    Console.WriteLine($"[Darklua Error] exit code {proc.ExitCode}: {err}");
                    error = err;
                    return false;
                }

                if (!File.Exists(workingFile))
                {
                    error = "Failed to create transpiled working file.";
                    return false;
                }

                var transpiledSource = File.ReadAllText(workingFile);
                try
                {
                    var tree = LuaSyntaxTree.ParseText(transpiledSource, new LuaParseOptions(LuaSyntaxOptions.All));
                    var folded = tree.GetRoot().ConstantFold(ConstantFoldingOptions.Default).NormalizeWhitespace().ToFullString();
                    File.WriteAllText(workingFile, folded);
                }
                catch
                {
                    File.WriteAllText(workingFile, transpiledSource);
                }

                var inputsrc = File.Exists(workingFile) ? File.ReadAllText(workingFile) : source;
                var strRewrite = StringToLocal.RewriteStructured(inputsrc, settings);
                var encResult = strRewrite.encResult;

                string finalHeader;
                if (!encResult.HasStrings)
                {
                    finalHeader = "\nlocal Strings_Table = {};\n";
                }
                else if (!settings.EncryptStrings)
                {
                    finalHeader = $"\nlocal Strings_Table = {{ {encResult.CiphertextTable} }};\n";
                }
                else
                {
                    finalHeader = $@"
local _bx_ = bit and bit.bxor or bit32 and bit32.bxor;
local GetXOR = _bx_ or function(a,b)
    local p,c=1,0
    while a>0 and b>0 do
        local ra,rb=a%2,b%2
        if ra~=rb then c=c+p end
        a,b,p=(a-ra)/2,(b-rb)/2,p*2
    end
    if a<b then a=b end
    while a>0 do
        local ra=a%2
        if ra>0 then c=c+p end
        a,p=(a-ra)/2,p*2
    end
    return c
end

local DecryptStringForm = function(fVariable, input, TableLen)
	local cache = __IB1_GLOBAL_FOR_THE_CACHE__;
	local cached = cache[input];
	if cached then
		return cached;
	end;
	local b_fn = string.byte;
	local c_fn = string.char;
	local parts = {{}};
	for g = 1, #input do
		local x = (g - 1) % TableLen + 1;
		local k = b_fn(fVariable, x);
		local posTerm = (g * 7 + 13) % 256;
		parts[g] = c_fn(GetXOR(GetXOR(b_fn(input, g), k), posTerm));
	end;
	local res = table.concat(parts);
	cache[input] = res;
	return res;
end;

local DecryptKey = {encResult.KeyString};
local KeyLength = {encResult.KeyLength};
local RawStrings_Table = {{ {encResult.CiphertextTable} }};
local decCache = {{}};
local Strings_Table = setmetatable({{}}, {{
	__index = function(_, idx)
		local cached = decCache[idx];
		if cached then return cached end;
		local enc = RawStrings_Table[idx];
		if enc then
			local val = DecryptStringForm(DecryptKey, enc, KeyLength);
			RawStrings_Table[idx] = nil;
			decCache[idx] = val;
			return val;
		end;
	end,
	__metatable = false,
	__newindex = function() end
}});
";
                }
                var FINAL = finalHeader + strRewrite.rewrittenSource;
                File.WriteAllText(workingFile, FINAL);

                var headChunk = new Deserializer(LuaCompiler.Compile(FINAL)).DecodeFile();
                var allInstructions = new List<Instruction>();
                var allPrototypes = new HashSet<Chunk>();
                var prototypeId = 0;
                var stack = new Stack<Chunk>();
                stack.Push(headChunk);

                while (stack.Count > 0)
                {
                    ++prototypeId;

                    var currentPrototype = stack.Pop();
                    currentPrototype.PrototypeId = prototypeId;
                    allInstructions.AddRange(currentPrototype.Instructions);

                    foreach (var proto in currentPrototype.Functions)
                    {
                        proto.ObfuscatedEnvironmentNames = headChunk.ObfuscatedEnvironmentNames;
                        stack.Push(proto);
                    }
                }

                foreach (var instruction in allInstructions)
                {
                    instruction.Untouched = true;
                }

                SecurityPipeline.ObfuscateControlFlow(allPrototypes);

                ObfuscationContext context = new ObfuscationContext(headChunk);
                new SecurityPipeline().EnableSecurity(headChunk, settings, context);

                stack = new Stack<Chunk>();
                stack.Push(headChunk);
                prototypeId = 0;

                while (stack.Count > 0)
                {
                    ++prototypeId;

                    var currentPrototype = stack.Pop();
                    currentPrototype.PrototypeId = prototypeId;

                    allPrototypes.Add(currentPrototype);

                    foreach (var proto in currentPrototype.Functions)
                    {
                        proto.ObfuscatedEnvironmentNames = headChunk.ObfuscatedEnvironmentNames;
                        stack.Push(proto);
                    }
                }

                void OutputListing(Chunk prototype, string depth)
                {
                    Console.WriteLine(depth + "-");
                    for (var index = 0; index < prototype.Instructions.Count; index++)
                    {
                        var x = prototype.Instructions[index];
                        Console.WriteLine("{5}[{4}]: {0} {1} {2} {3} | {6} {7} {8}", x.OpCode, x.A, x.B, x.C, index, depth,
                            x.ConstantReference?.Data, x.KBReference?.Data, x.KCReference?.Data);
                    }

                    foreach (var proto in prototype.Functions) OutputListing(proto, depth + "\t");
                }

                var vm = new Generator(context).GenerateVM(settings);
                var syntaxTree = LuaSyntaxTree.ParseText(vm, options: new LuaParseOptions(LuaSyntaxOptions.Lua51), path: path);
                var parseErrors = syntaxTree.GetDiagnostics().Where(d => d.Severity == Loretta.CodeAnalysis.DiagnosticSeverity.Error).ToList();
                if (parseErrors.Count > 0)
                {
                    var first = parseErrors[0];
                    var span = first.Location.GetLineSpan();
                    int ln = span.StartLinePosition.Line;
                    var lines = vm.Split('\n');
                    string ctx = string.Join("\n", lines.Skip(Math.Max(0, ln - 3)).Take(7));
                    throw new Exception($"Generated VM syntax error at line {ln + 1}: {first.GetMessage()}\n--- CONTEXT ---\n{ctx}");
                }

                File.WriteAllText(input, source);

                if (settings.ExtraCompression)
                {
                    syntaxTree = LuaSyntaxTree.ParseText(
                        Compression.Create(syntaxTree.Minify().GetRoot().ToFullString(), settings),
                        new LuaParseOptions(LuaSyntaxOptions.Lua51));
                }

                if (settings.EnhancedSecurity || settings.ExtraCompression)
                {
                    var f1 = new Flattener(true).Visit(syntaxTree.GetRoot());
                    var flattenedTree = GenericFlattener.CreateMainFlow(f1);
                    syntaxTree = LuaSyntaxTree.Create((LuaSyntaxNode)flattenedTree);
                }

                var min2 = syntaxTree.Minify().GetRoot().ToFullString();
                var rawOutput = "-- this file was generated using ironbrew1\n" + min2;
                var finalOutput = StripSemicolons(rawOutput);
                // ---- KYX: wrap some single-letter array reads in parentheses ----
                finalOutput = ParenthesizeIndexReads(finalOutput, 0.60);
                File.WriteAllText(path + "/out.lua", finalOutput);

                error = "FINE";

                return true;
            }
            catch (Exception e)
            {
                File.WriteAllText(input, source);
                Console.WriteLine("ERROR");
                Console.WriteLine(e);

                error = e.ToString();
                return false;
            }
        }

        private static readonly Regex StrPatRegex = new(
            @"(?:--\[(=*)\[.*?\]\1\]|--[^\r\n]*|\[(=*)\[.*?\]\2\]|""(?:[^""\\]|\\.)*""|'(?:[^'\\]|\\.)*')",
            RegexOptions.Singleline | RegexOptions.Compiled);
        private static readonly Regex SemiBeforeKwRegex = new(
            @";\s*(else|end|then|until|do|repeat|local|return|break|while|for|if)\b",
            RegexOptions.Compiled);
        private static readonly Regex EndSemiRegex = new(@"\bend\s*;\s*", RegexOptions.Compiled);
        private static readonly Regex MultiSpaceRegex = new(@"[ \t]+", RegexOptions.Compiled);
        private static readonly Regex EndEndRegex = new(@"\bend\s+end\b", RegexOptions.Compiled);
        private static readonly Regex CloseParenSpaceRegex = new(@"\)\s+", RegexOptions.Compiled);
        private static readonly Regex CloseBracketSpaceRegex = new(@"\]\s+", RegexOptions.Compiled);

        public static string StripSemicolons(string code)
        {
            var sb = new StringBuilder(code.Length);
            int lastEnd = 0;
            foreach (Match m in StrPatRegex.Matches(code))
            {
                if (m.Index > lastEnd)
                    CleanCodeSegment(sb, code.Substring(lastEnd, m.Index - lastEnd));
                sb.Append(m.Value);
                lastEnd = m.Index + m.Length;
            }
            if (lastEnd < code.Length)
                CleanCodeSegment(sb, code.Substring(lastEnd));
            return sb.ToString();
        }

        // ---- KYX: (a)[12] instead of a[12] ----
        // A readability change only: the parentheses are redundant in Lua, so the
        // product behaves identically.  Two positions must be left alone:
        //   * inside a string literal, where rewriting would corrupt the Base85 body
        //   * right after a keyword (then/else/or/return/...), where "(x)[1]" would
        //     parse as a call on the keyword
        // A fraction is rewritten on each build so the shape is not uniform.
        private static readonly Regex IndexReadRegex = new(
            @"(?<![\w.])([A-Za-z_]\w*)\[(\d+)\]", RegexOptions.Compiled);

        private static readonly Regex KeywordTailRegex = new(
            @"(?:then|else|do|or|and|not|return|while|if|repeat|until|function|local|in|end|break)\s*$",
            RegexOptions.Compiled);

        // Literal characters where a preceding "(" would be safe: operator or opener.
        private const string SafeLeaders = "=,([{+-*/%^<>~#";

        public static string ParenthesizeIndexReads(string code, double fraction)
        {
            // 1. mark string/comment spans so they are never touched
            var inString = new bool[code.Length];
            foreach (Match m in StrPatRegex.Matches(code))
                for (var k = m.Index; k < m.Index + m.Length; k++)
                    inString[k] = true;

            // 2. collect rewritable matches
            var hits = new List<(int Start, int NameLen, string Name, string Digits)>();
            foreach (Match m in IndexReadRegex.Matches(code))
            {
                if (inString[m.Index]) continue;

                var p = m.Index - 1;
                while (p >= 0 && char.IsWhiteSpace(code[p])) p--;

                var ok = p < 0;
                if (!ok && SafeLeaders.IndexOf(code[p]) >= 0)
                    ok = true;
                else if (!ok && !(char.IsLetterOrDigit(code[p]) || code[p] == '_'))
                    ok = false;  // ')' ']' etc. -- be conservative
                if (!ok) continue;

                // a keyword immediately before disqualifies it
                if (p >= 0 && KeywordTailRegex.IsMatch(code.Substring(Math.Max(0, p - 12), Math.Min(12, p + 1))))
                    continue;

                hits.Add((m.Index, m.Groups[1].Length, m.Groups[1].Value, m.Groups[2].Value));
            }

            if (hits.Count == 0) return code;

            // 3. rewrite a random subset
            var take = (int)Math.Round(hits.Count * fraction);
            var chosen = hits.OrderBy(_ => Random.Shared.Next()).Take(take)
                             .OrderBy(h => h.Start).ToList();

            var sb = new StringBuilder(code.Length + chosen.Count * 2);
            var last = 0;
            foreach (var h in chosen)
            {
                sb.Append(code, last, h.Start - last);
                sb.Append('(').Append(h.Name).Append(")[").Append(h.Digits).Append(']');
                last = h.Start + h.NameLen + h.Digits.Length + 2;
            }
            sb.Append(code, last, code.Length - last);
            return sb.ToString();
        }

        private static void CleanCodeSegment(StringBuilder sb, string nonStr)
        {
            nonStr = SemiBeforeKwRegex.Replace(nonStr, " $1 ");
            nonStr = EndSemiRegex.Replace(nonStr, " end ");
            nonStr = nonStr.Replace(';', ' ');
            nonStr = MultiSpaceRegex.Replace(nonStr, " ");
            nonStr = EndEndRegex.Replace(nonStr, "end end");
            nonStr = CloseParenSpaceRegex.Replace(nonStr, ")");
            nonStr = CloseBracketSpaceRegex.Replace(nonStr, "]");
            sb.Append(nonStr);
        }
    }
}