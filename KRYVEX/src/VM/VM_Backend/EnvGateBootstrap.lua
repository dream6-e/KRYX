--!nocheck
do
	-- 最先缓存关键函数，避免检测过程中被替换
	local _error, _pcall, _type, _typeof = error, pcall, type, typeof
	local _info, _find, _select = debug.info, string.find, select
	local _rawget, _rawequal, _getmt, _setmt = rawget, rawequal, getmetatable, setmetatable

	local REQUIRE_ROBLOX = false -- 只在 Roblox 里运行时改为 true

	local function fail(code)
		_error("integrity check failed: " .. code, 0)
		local x = nil
		x() -- error 被 hook 时的兜底
	end

	local function check(cond, code)
		if not cond then fail(code) end
	end

	-- 1. 检测器自身依赖的 debug.info 是否可信
	check(_info(_info, "s") == "[C]", "A1")
	check(_info(function() end, "s") ~= "[C]", "A2")

	-- 2. 内置函数必须是原生 C 函数，且名称、参数信息正确
	local natives = {
		assert = assert, error = error, getfenv = getfenv, setfenv = setfenv,
		getmetatable = getmetatable, setmetatable = setmetatable,
		ipairs = ipairs, pairs = pairs, next = next, select = select,
		pcall = pcall, xpcall = xpcall, print = print,
		rawequal = rawequal, rawget = rawget, rawset = rawset,
		tonumber = tonumber, tostring = tostring,
		type = type, typeof = typeof, unpack = unpack,
	}

	local env = getfenv()
	for name, fn in natives do
		check(_type(fn) == "function", "B1:" .. name)
		check(_info(fn, "s") == "[C]", "B2:" .. name)
		check(_info(fn, "l") == -1, "B3:" .. name)
		check(_info(fn, "n") == name, "B4:" .. name)

		local arity, variadic = _info(fn, "a")
		check(arity == 0 and variadic == true, "B5:" .. name)

		-- 脚本环境里不应出现同名的覆盖值
		check(_rawget(env, name) == nil, "B6:" .. name)
	end

	-- 3. 标准库函数
	local libs = {
		string = { lib = string, "byte", "char", "find", "format", "gsub", "len", "rep", "sub" },
		table = { lib = table, "clone", "concat", "freeze", "insert", "remove", "unpack" },
		math = { lib = math, "abs", "floor", "random" },
		coroutine = { lib = coroutine, "create", "resume", "running", "wrap", "yield" },
		debug = { lib = debug, "info", "traceback" },
	}

	for libName, data in libs do
		for _, name in ipairs(data) do
			local fn = data.lib[name]
			check(_type(fn) == "function", "C1:" .. libName .. "." .. name)
			check(_info(fn, "s") == "[C]", "C2:" .. libName .. "." .. name)
			check(_info(fn, "n") == name, "C3:" .. libName .. "." .. name)
		end
	end

	-- 4. 行为检测（伪造的包装函数常在细节上露馅）
	check(_select("#", nil, nil, nil) == 3, "D1")

	local token = {}
	local ok, err = _pcall(_error, token)
	check(not ok and _rawequal(err, token), "D2")

	ok, err = _pcall(function()
		local a: any = nil
		return a.b
	end)
	check(not ok and _find(err, "attempt to index nil", 1, true) ~= nil, "D3")

	ok, err = _pcall(string.rep)
	check(not ok and _find(err, "#1", 1, true) ~= nil, "D4")

	local string_mt = _getmt("")
	-- Luau 字符串元表通常是只读 table，部分环境则返回锁定标记字符串。
	check(string_mt == "The metatable is locked" or _type(string_mt) == "table", "D5")
	check(not _pcall(function()
		rawset(string_mt, "__KX_ENV_PROBE", 1)
	end), "D5R")

	local proxy = _setmt({}, { __metatable = "locked" })
	check(_getmt(proxy) == "locked", "D6")
	check(not _pcall(_setmt, proxy, {}), "D7")

	check(_type(newproxy()) == "userdata", "D8")
	check(_typeof(nil) == "nil" and _type(print) == "function", "D9")

	local function me()
		return _info(1, "f")
	end
	check(_rawequal(me(), me), "D10")

	-- 5. Roblox 专属检测
	if REQUIRE_ROBLOX or game ~= nil then
		check(_typeof(game) == "Instance", "E1")
		check(game.ClassName == "DataModel", "E2")
		check(_typeof(workspace) == "Instance", "E3")
		check(_typeof(Vector3.zero) == "Vector3", "E4")
		check(_info(Instance.new, "s") == "[C]", "E5")
		check(_info(task.wait, "s") == "[C]", "E6")

		ok, err = _pcall(function()
			return (game :: any).__NotARealMember__
		end)
		check(not ok and _find(err, "is not a valid member", 1, true) ~= nil, "E7")

		local part = Instance.new("Part")
		check(part.ClassName == "Part" and part:IsA("BasePart"), "E8")
		check(not _pcall(function()
			(part :: any).ClassName = "x"
		end), "E9")
		part:Destroy()
	end
end

local function checkEnvironment()
	local _error = error
	local _type = type
	local _tostring = tostring
	local _pcall = pcall
	local _rawequal = rawequal
	local _getmetatable = getmetatable
	local _getfenv = getfenv
	local _debug = debug
	local _next = next
	local _sub = string and string.sub

	local function fail()
		_error("Environment check failed", 0)
		-- 防止 error 被劫持为不中断的空函数
		while true do end
	end

	-- 1. 校验 debug 库及基础辅助函数
	if _type(_debug) ~= "table" or _getmetatable(_debug) ~= nil then
		fail()
	end

	local _info = _debug.info
	if _type(_info) ~= "function" or _type(_next) ~= "function" or _type(_sub) ~= "function" then
		fail()
	end

	for _, fn in _next, { _info, _next, _sub } do
		local s, l = _info(fn, "sl")
		if s ~= "[C]" or l ~= -1 then
			fail()
		end
	end

	-- 2. 校验核心全局函数是否为原生 C 函数
	local coreFuncs = {
		_error, print, _pcall, xpcall, _type, _tostring, tonumber,
		_rawequal, rawget, rawset, _getmetatable, setmetatable,
		_getfenv, setfenv, select, _next, pairs, ipairs,
	}

	if typeof ~= nil then coreFuncs[#coreFuncs + 1] = typeof end
	if warn ~= nil then coreFuncs[#coreFuncs + 1] = warn end
	if unpack ~= nil then coreFuncs[#coreFuncs + 1] = unpack end
	if loadstring ~= nil then coreFuncs[#coreFuncs + 1] = loadstring end

	for i = 1, #coreFuncs do
		local fn = coreFuncs[i]
		if _type(fn) ~= "function" then
			fail()
		end
		local src, line = _info(fn, "sl")
		if src ~= "[C]" or line ~= -1 then
			fail()
		end
		local fnStr = _tostring(fn)
		if _type(fnStr) ~= "string" or _sub(fnStr, 1, 10) ~= "function: " then
			fail()
		end
	end

	-- 3. 校验环境表与 _G 元表
	-- Luau 默认环境允许存在只读元表，因此检查环境表类型及元表形态，而非强制 nil。
	local env1, env0 = _getfenv(1), _getfenv(0)
	if _type(env1) ~= "table" or _type(env0) ~= "table" then
		fail()
	end
	local envMt1, envMt0 = _getmetatable(env1), _getmetatable(env0)
	if (envMt1 ~= nil and _type(envMt1) ~= "table") or (envMt0 ~= nil and _type(envMt0) ~= "table") then
		fail()
	end
	if _G ~= nil and _getmetatable(_G) ~= nil then
		fail()
	end

	-- 4. 校验标准库元表
	local libs = { string, table, math, coroutine, bit32, utf8, os }
	for _, lib in _next, libs do
		if lib ~= nil and _getmetatable(lib) ~= nil then
			fail()
		end
	end

	-- 5. 调用栈与 pcall/error 链路完整性校验
	local callerInPcall = nil
	local ok, err = _pcall(function()
		callerInPcall = _info(2, "f")
		_error("__env_probe__", 0)
	end)

	if ok or err ~= "__env_probe__" or not _rawequal(callerInPcall, _pcall) then
		fail()
	end

	-- 6. Roblox 环境专属检测（防 game 代理）
	if game ~= nil and typeof ~= nil then
		if typeof(game) ~= "Instance" or _getmetatable(game) ~= "The metatable is locked" then
			fail()
		end
	end
end

checkEnvironment()
