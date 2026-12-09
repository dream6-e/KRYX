-- mock_merged: unified Roblox/Delta mock and full client environment.
-- Executor globals, services, Workspace, players and capture hooks are all here.
local V3 = {}
V3.__typename = "Vector3"
V3.__index = function(self, k)
  if k == "Magnitude" then
    return math.sqrt(self.X * self.X + self.Y * self.Y + self.Z * self.Z)
  end
  if k == "Unit" then
    local m = math.sqrt(self.X * self.X + self.Y * self.Y + self.Z * self.Z)
    if m == 0 then return V3.new(0, 0, 0) end
    return V3.new(self.X / m, self.Y / m, self.Z / m)
  end
  return V3[k]
end
V3.__add = function(a, b) return V3.new(a.X + b.X, a.Y + b.Y, a.Z + b.Z) end
V3.__sub = function(a, b) return V3.new(a.X - b.X, a.Y - b.Y, a.Z - b.Z) end
V3.__mul = function(a, b)
  if type(a) == "number" then return V3.new(a * b.X, a * b.Y, a * b.Z) end
  if type(b) == "number" then return V3.new(a.X * b, a.Y * b, a.Z * b) end
  return V3.new(a.X * b.X, a.Y * b.Y, a.Z * b.Z)
end
V3.__div = function(a, b)
  if type(b) == "number" then return V3.new(a.X / b, a.Y / b, a.Z / b) end
  return V3.new(a.X / b.X, a.Y / b.Y, a.Z / b.Z)
end
V3.__unm = function(a) return V3.new(-a.X, -a.Y, -a.Z) end
V3.__eq = function(a, b) return a.X == b.X and a.Y == b.Y and a.Z == b.Z end
V3.__tostring = function(a)
  return string.format("%s, %s, %s", tostring(a.X), tostring(a.Y), tostring(a.Z))
end
function V3.new(x, y, z)
  x = tonumber(x) or 0
  if y == nil and z == nil then y, z = x, x end
  y = tonumber(y) or 0
  z = tonumber(z) or 0
  return setmetatable({ X = x, Y = y, Z = z }, V3)
end
function V3.Dot(a, b) return a.X * b.X + a.Y * b.Y + a.Z * b.Z end
function V3.Cross(a, b)
  return V3.new(a.Y * b.Z - a.Z * b.Y, a.Z * b.X - a.X * b.Z, a.X * b.Y - a.Y * b.X)
end
function V3.Lerp(a, b, t) return V3.new(a.X + (b.X - a.X) * t, a.Y + (b.Y - a.Y) * t, a.Z + (b.Z - a.Z) * t) end
V3.zero = V3.new(0, 0, 0)
V3.one = V3.new(1, 1, 1)
V3.xAxis = V3.new(1, 0, 0)
V3.yAxis = V3.new(0, 1, 0)
V3.zAxis = V3.new(0, 0, 1)
Vector3 = V3

local V2 = {}
V2.__typename = "Vector2"
V2.__index = function(self, k)
  if k == "Magnitude" then return math.sqrt(self.X * self.X + self.Y * self.Y) end
  if k == "Unit" then
    local m = math.sqrt(self.X * self.X + self.Y * self.Y)
    if m == 0 then return V2.new(0, 0) end
    return V2.new(self.X / m, self.Y / m)
  end
  return V2[k]
end
V2.__add = function(a, b) return V2.new(a.X + b.X, a.Y + b.Y) end
V2.__sub = function(a, b) return V2.new(a.X - b.X, a.Y - b.Y) end
V2.__mul = function(a, b)
  if type(a) == "number" then return V2.new(a * b.X, a * b.Y) end
  if type(b) == "number" then return V2.new(a.X * b, a.Y * b) end
  return V2.new(a.X * b.X, a.Y * b.Y)
end
V2.__div = function(a, b)
  if type(b) == "number" then return V2.new(a.X / b, a.Y / b) end
  return V2.new(a.X / b.X, a.Y / b.Y)
end
V2.__unm = function(a) return V2.new(-a.X, -a.Y) end
V2.__eq = function(a, b) return a.X == b.X and a.Y == b.Y end
V2.__tostring = function(a) return string.format("%s, %s", tostring(a.X), tostring(a.Y)) end
function V2.new(x, y) return setmetatable({ X = tonumber(x) or 0, Y = tonumber(y) or 0 }, V2) end
function V2.Dot(a, b) return a.X * b.X + a.Y * b.Y end
V2.zero = V2.new(0, 0)
V2.one = V2.new(1, 1)
Vector2 = V2

typeof = typeof or function(v)
  local mt = getmetatable(v)
  if mt and mt.__typename then return mt.__typename end
  if type(v) == "table" and type(rawget(v, "Keypoints")) == "table" then return "ColorSequence" end
  return type(v)
end

local TASK_NOW = 0
local TASK_THREADS = {}
local TASK_ERRORS = {}
local VCLOCK = { t = 0, reads = 0, rate = 0, callRate = 0 }
local function vclockSync()
  if type(getgenv) == "function" then
    local g = getgenv()
    local cap = type(g) == "table" and rawget(g, "__CAP") or nil
    if type(cap) == "table" then cap.virtual = VCLOCK.t end
  end
end
local function taskPack(...)
  return table.pack(...)
end
local function taskResume(th)
  if th.dead or coroutine.status(th.co) == "dead" then th.dead = true return false end
  local args = th.args
  th.args = nil
  local ok, err = coroutine.resume(th.co, table.unpack(args or {}))
  if not ok then
    th.dead = true
    th.err = err
    local tb = tostring(err)
    if debug and type(debug.traceback) == "function" then
      local ok2, t2 = pcall(debug.traceback, th.co, tostring(err), 1)
      if ok2 and t2 then tb = t2 end
    end
    TASK_ERRORS[#TASK_ERRORS + 1] = tb
    return false, err
  end
  if coroutine.status(th.co) == "dead" then th.dead = true end
  return true
end
local function taskNew(f, delay, ...)
  if type(f) ~= "function" then return nil end
  local th = { co = coroutine.create(f), due = VCLOCK.t + (tonumber(delay) or 0), args = taskPack(...), dead = false }
  TASK_THREADS[th.co] = th
  return th
end
local function taskNextDue()
  local best, bestTh = nil, nil
  for co, th in pairs(TASK_THREADS) do
    if not th.dead and th.due and (not best or th.due < best) then best, bestTh = th.due, th end
  end
  return best, bestTh
end
task = {
  wait = function(t)
    t = tonumber(t) or 0
    local co = coroutine.running()
    local th = co and TASK_THREADS[co]
    if th then
      th.due = VCLOCK.t + t
      coroutine.yield()
    else
      VCLOCK.t = VCLOCK.t + t
      vclockSync()
      TASK_NOW = VCLOCK.t
      if type(task.advance) == "function" then task.advance(0) end
    end
    return t
  end,
  spawn = function(f, ...)
    local th = taskNew(f, 0, ...)
    if th then taskResume(th) end
    return th and th.co or nil
  end,
  defer = function(f, ...)
    local th = taskNew(f, 0, ...)
    return th and th.co or nil
  end,
  delay = function(t, f, ...)
    local th = taskNew(f, t, ...)
    return th and th.co or nil
  end,
  cancel = function(th)
    local co = nil
    if type(th) == "thread" then
      co = th
      local t = TASK_THREADS[co]
      if t then t.dead = true end
    elseif type(th) == "table" then
      th.dead = true
      co = th.co
    end
    if co then pcall(function() coroutine.close(co) end) end
  end,
  synchronize = function() end,
  desynchronize = function() end,
  errors = TASK_ERRORS,
}
function task.advance(dt)
  dt = tonumber(dt) or 0
  VCLOCK.t = VCLOCK.t + dt
  TASK_NOW = VCLOCK.t
  vclockSync()
  local budget = 100000
  while budget > 0 do
    local due, th = taskNextDue()
    if not th or due > TASK_NOW then break end
    budget = budget - 1
    if taskResume(th) then
      if th.dead then TASK_THREADS[th.co] = nil end
    else
      TASK_THREADS[th.co] = nil
    end
  end
  return TASK_NOW
end
function task.step(n)
  n = tonumber(n) or 1
  for _ = 1, n do task.advance(0.05) end
  return TASK_NOW
end
wait = function(t) return task.wait(t) end
delay = function(t, f, ...) return task.delay(t, f, ...) end
spawn = function(f, ...) return task.spawn(f, ...) end

local function mkclass(name)
  local mt = {}
  mt.__typename = name
  mt.__tostring = function() return name end
  mt.__index = function(self, k) return function(...) return nil end end
  local cls = {}
  return setmetatable(cls, {
    __index = function(_, k)
      if k == "new" or k == "fromEulerAnglesXYZ" or k == "fromAxisAngle" or k == "lookAt" or k == "Angles"
        or k == "fromMatrix" or k == "fromOrientation" or k == "fromRGB" or k == "fromHSV" or k == "fromHex"
        or k == "fromValue" or k == "fromScale" or k == "fromOffset" or k == "fromWorld" then
        return function(...) return setmetatable({}, mt) end
      end
      if k == "identity" or k == "zero" or k == "one" then return setmetatable({}, mt) end
      return nil
    end,
    __call = function(_, ...) return setmetatable({}, mt) end,
  })
end

Color3 = {}
Color3.__typename = "Color3"
Color3.__index = Color3
Color3.__tostring = function(self) return string.format("%.17g, %.17g, %.17g", self.R, self.G, self.B) end
function Color3.new(r, g, b) return setmetatable({ R = tonumber(r) or 0, G = tonumber(g) or 0, B = tonumber(b) or 0 }, Color3) end
function Color3.fromRGB(r, g, b) return Color3.new((tonumber(r) or 0) / 255, (tonumber(g) or 0) / 255, (tonumber(b) or 0) / 255) end
function Color3.fromHSV(h, s, v) return Color3.new(h, s, v) end
function Color3.fromHex() return Color3.new(0, 0, 0) end
UDim = mkclass("UDim")
UDim2 = mkclass("UDim2")
Rect = mkclass("Rect")
Ray = mkclass("Ray")
Region3 = mkclass("Region3")
Region3int16 = mkclass("Region3int16")
NumberRange = mkclass("NumberRange")
NumberSequence = mkclass("NumberSequence")
NumberSequenceKeypoint = mkclass("NumberSequenceKeypoint")
ColorSequence = {}
ColorSequence.__typename = "ColorSequence"
ColorSequence.__index = ColorSequence
function ColorSequence.new(value)
  local keys
  if typeof(value) == "Color3" then
    keys = { { Time = 0, Value = value }, { Time = 1, Value = value } }
  elseif type(value) == "table" and type(value.Keypoints) == "table" then
    keys = value.Keypoints
  else
    keys = { { Time = 0, Value = Color3.new(1, 1, 1) }, { Time = 1, Value = Color3.new(1, 1, 1) } }
  end
  return setmetatable({ Keypoints = keys }, ColorSequence)
end
ColorSequenceKeypoint = {}
ColorSequenceKeypoint.__typename = "ColorSequenceKeypoint"
function ColorSequenceKeypoint.new(time, value) return { Time = time or 0, Value = value or Color3.new(0, 0, 0) } end
TweenInfo = mkclass("TweenInfo")
BrickColor = mkclass("BrickColor")
rawset(BrickColor, "new", function(name)
  local o = { Name = tostring(name or "Medium stone grey"), Number = 194 }
  return setmetatable(o, {
    __typename = "BrickColor",
    __tostring = function(self) return self.Name end,
  })
end)
PhysicalProperties = mkclass("PhysicalProperties")
Font = {}
Font.__typename = "Font"
Font.__index = Font
Font.__tostring = function(self) return "Font(" .. tostring(self.Family) .. ")" end
function Font.new(family, weight)
  return setmetatable({ Family = tostring(family or "BuilderSans"), Weight = weight or "Regular" }, Font)
end
function Font.fromEnum(item)
  local name = "BuilderSans"
  if type(item) == "table" then name = item.Name or item.Value or name end
  return Font.new(tostring(name), "Regular")
end
function Font.fromName(name, weight) return Font.new(name, weight) end
PathWaypoint = mkclass("PathWaypoint")
DateTime = mkclass("DateTime")
Vector3int16 = mkclass("Vector3int16")
Vector2int16 = mkclass("Vector2int16")
Axes = mkclass("Axes")
Faces = mkclass("Faces")
RaycastParams = mkclass("RaycastParams")
OverlapParams = mkclass("OverlapParams")
CatalogSearchParams = mkclass("CatalogSearchParams")
Content = mkclass("Content")
SharedTable = mkclass("SharedTable")
Path2DControlPoint = mkclass("Path2DControlPoint")
FloatCurveKey = mkclass("FloatCurveKey")
RotationCurveKey = mkclass("RotationCurveKey")
DockWidgetPluginGuiInfo = mkclass("DockWidgetPluginGuiInfo")
Secret = mkclass("Secret")
SecurityCapability = mkclass("SecurityCapability")

local INST = {}
INST.__typename = "Instance"
INST.__tostring = function(self) return self.ClassName or "Instance" end
INST.__index = function(self, k)
  if k == "IsA" then return function(s, c) return c == "Instance" or c == s.ClassName end end
  if k == "Destroy" or k == "Clone" or k == "GetChildren" or k == "GetDescendants" then
    return function() return {} end
  end
  if k == "FindFirstChild" or k == "WaitForChild" or k == "FindFirstChildOfClass" then
    return function() return nil end
  end
  if k == "GetAttribute" then return function() return nil end end
  if k == "SetAttribute" or k == "ClearAllChildren" then return function() end end
  return nil
end
Instance = {
  new = function(cls, parent)
    return setmetatable({ ClassName = cls, Name = cls, Parent = parent }, INST)
  end,
}

local RND = {}
RND.__typename = "Random"
RND.__tostring = function() return "Random" end
RND.__index = function(self, k)
  if k == "NextNumber" then return function() return 0.5 end end
  if k == "NextInteger" then return function(_, a, b) return a or 1 end end
  if k == "NextUnitVector" then return function() return V3.new(0, 0, -1) end end
  if k == "Clone" then return function() return setmetatable({}, RND) end end
  return nil
end
Random = { new = function(seed) return setmetatable({ Seed = seed or 0 }, RND) end }

local CF_STR = "0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1"
local CF = {}
CF.__typename = "CFrame"
CF.__tostring = function() return CF_STR end
CF.__index = function(self, k)
  if k == "LookVector" then return V3.new(0, 0, -1) end
  if k == "RightVector" then return V3.new(1, 0, 0) end
  if k == "UpVector" then return V3.new(0, 1, 0) end
  if k == "Position" or k == "p" then return V3.new(0, 0, 0) end
  if k == "X" or k == "Y" or k == "Z" then return 0 end
  if k == "Inverse" then return function() return self end end
  if k == "ToWorldSpace" or k == "ToObjectSpace" then return function() return self end end
  if k == "Rotation" then return setmetatable({}, CF) end
  return nil
end
local function newCF(...) return setmetatable({}, CF) end
CFrame = {
  new = newCF,
  Angles = newCF,
  fromEulerAnglesXYZ = newCF,
  fromAxisAngle = newCF,
  fromMatrix = newCF,
  fromOrientation = newCF,
  lookAt = newCF,
  identity = setmetatable({}, CF),
}

local _G2 = _G
local RAWGET, RAWSET = rawget, rawset
local NAMES = {
  "readbspval", "rconsolehide", "getbspval", "getsenv", "clear_teleport_queue", "cansignalreplicate",
  "oth.hook", "oth.get_original_thread", "oth.unhook", "oth.is_hook_thread", "oth.get_root_callback", "debug.dumpheap",
  "debug.getconstants", "debug.getproto", "debug.setmemorycategory", "debug.profilebegin", "debug.loadmodule", "debug.traceback",
  "debug.getstack", "debug.getcallstack", "debug.getregistry", "debug.setmetatable", "debug.getupvalues", "debug.getupvalue",
  "debug.getmemorycategory", "debug.resetmemorycategory", "debug.setupvalue", "debug.validlevel", "debug.isvalidlevel", "debug.dumpcodesize",
  "debug.setstack", "debug.getconstant", "debug.profileend", "debug.info", "debug.getinfo", "debug.getprotos",
  "debug.setconstant", "debug.getmetatable", "debug.dumprefs", "getconnectionthread", "consolecreate", "queue_on_teleport",
  "getexecutorname", "get_nil_instances", "getallactors", "keytap", "getcurrentactor", "gethiddenprops",
  "getcallingscript", "getallthreads", "mouse1press", "toclipboard", "newcclosure", "request",
  "is_c_closure", "get_signal_cons", "setscriptable", "http_request", "lz4_decompress", "mousescroll",
  "isourclosure", "getrendersteppedlist", "setthreadidentity", "getproto", "isrbxactive", "getdeletedactors",
  "make_readonly", "getstack", "getrenderstepcallbacks", "RakNet.desync", "RakNet.is_enabled", "mousemoveabs",
  "base64decode", "mouse1click", "ishooked", "get_renderstepped_list", "gethiddenproperty", "get_comm_channel",
  "setconnectionenabled", "makereadonly", "getnilinstances", "isvalidlevel", "iscclosure", "restorefunction",
  "Regex.Escape", "Regex.new", "get_hidden_gui", "getactorstates", "setstack", "isreadonly",
  "base64encode", "sethiddenproperty", "restoreproto", "base64_encode", "getconstant", "filtergc",
  "get_original_thread", "iswritable", "getscriptclosure", "is_delta_closure", "getfenv", "getscriptfromthread",
  "isdeltafunction", "get_deleted_actors", "setrenderproperty", "base64.encode", "base64.decode", "setconstant",
  "getinstances", "getconstants", "getloadedmodules", "get_hidden_properties", "is_our_closure", "Drawing.clear",
  "Drawing.new", "getsignalargumentsinfo", "getrenderproperty", "getobjects", "consoleprint", "getscriptthread",
  "set_rbx_clipboard", "validlevel", "newlclosure", "zstdcompress", "delfolder", "getgenv",
  "keyrelease", "makewritable", "getscripthash", "getcallstack", "set_thread_context", "base64_decode",
  "getgamestate", "fireproximityprompt", "getpcdprop", "islclosure", "get_thread_context", "readbinarystringpropertyvalue",
  "get_current_actor", "lz4compress", "getscriptbytecode", "detour_function", "setfpscap", "setstackhidden",
  "get_destroyed_actors", "DeltaSignal.new", "is_executor_closure", "get_fps_cap", "fireclickdetector", "getmenv",
  "rconsoleshow", "iswindowactive", "set_fps_cap", "getcallbackvalue", "runonactor", "firesignal",
  "makefolder", "set_hidden_property", "getinstancecache", "detourfunction", "isscriptable", "isluaconnection",
  "rconsolesettitle", "hookmetamethod", "isnewcclosure", "get_actors", "getrawmetatable", "getmousepos",
  "isgameactive", "set_raw_metatable", "http.request", "setthreadcontext", "LuaStateProxy.new", "gethiddenproperties",
  "isparallel", "getthreadcontext", "isfunctionhooked", "getsignalarguments", "replacefunction", "cloneref",
  "setproximitypromptduration", "loadstring", "getproximitypromptduration", "getprotos", "hookfunction", "getluastate",
  "mouse2release", "rconsoleinfo", "get_thread_identity", "rconsolename", "getupvalue", "consolesettitle",
  "setidentity", "httpget", "set_clipboard", "isgamescriptconnection", "setupvalue", "isfolder",
  "create_comm_channel", "iscustomcclosure", "setrbxclipboard", "getscripts", "dumpstring", "keypress",
  "getproperties", "getscriptsthatrun", "getupvalues", "rconsoleclear", "replacefunc", "set_thread_identity",
  "messagebox", "getinfo", "getconnectionfunction", "is_function_hooked", "loadfile", "clonefunc",
  "getactors", "clearteleportqueue", "checkcaller", "clearqueue_on_teleport", "setreadonly", "setsimulationradius",
  "zstd_compress", "httppost", "WebSocket.connect", "pibble.gmail", "pibble.is_detected", "pibble.washington",
  "pibble.is_pibble", "pibble.getpibbles", "setfflag", "restorefunc", "dumpbytecode", "server.has_authority",
  "cache.replace", "cache.iscached", "cache.invalidate", "readbinarystring", "getsignalwhitelist", "isnetworkowner",
  "compareinstances", "Duration.FromMonths", "Duration.FromMilliseconds", "Duration.FromYears", "Duration.FromMicroseconds", "Duration.FromHours",
  "Duration.FromNanoseconds", "Duration.FromSeconds", "Duration.FromMinutes", "Duration.FromDays", "Duration.TimeSinceEpoch", "Stopwatch.new",
  "getcbvalue", "mouse1release", "replicatesignal", "gethui", "setnamecallmethod", "is_l_closure",
  "iswaitingconnection", "isconnectionenabled", "getconnections", "mouse2click", "getthreadidentity", "rconsoleerr",
  "sethiddenprop", "isfile", "getcustomasset", "replaceclosure", "zstddecompress", "getdestroyedactors",
  "getfflag", "isourthread", "lz4decompress", "consoledestroy", "run_on_actor", "keyclick",
  "bit.band", "bit.extract", "bit.byteswap", "bit.bor", "bit.bnot", "bit.countrz",
  "bit.bxor", "bit.arshift", "bit.rshift", "bit.rrotate", "bit.replace", "bit.lshift",
  "bit.lrotate", "bit.btest", "bit.countlz", "crypt.encrypt", "crypt.lz4compress", "crypt.hash",
  "crypt.hmac", "crypt.random", "crypt.lz4decompress", "crypt.base64decode", "crypt.generatekey", "crypt.base64encode",
  "crypt.generatebytes", "crypt.base64.encode", "crypt.base64.decode", "crypt.base64_decode", "crypt.base64_encode", "crypt.decrypt",
  "getrenv", "consoleinput", "checkparallel", "getfunctionbytecode", "decompile", "isrenderobj",
  "cleardrawcache", "make_writeable", "isprotohooked", "hookfunc", "getrunningscripts", "getpcd",
  "setrawmetatable", "mousemoverel", "glooperror", "rconsoledestroy", "getscriptfunction", "getnamecallmethod",
  "rconsolewarn", "isexecutorthread", "mouse2press", "restoreclosure", "identifyexecutor", "checkclosure",
  "getfunctionhash", "setclipboard", "isexecutorclosure", "readfile", "appendfile", "get_callback_value",
  "consoleclear", "deletefolder", "writefile", "lz4_compress", "delfile", "getsimulationradius",
  "getcallbackmember", "clonereference", "getfpscap", "hookproto", "clonefunction", "getidentity",
  "rconsolecreate", "rconsoleprint", "get_properties", "firetouchinterest", "rconsoleinput", "Delta.is_android",
  "Delta.is_ios", "Delta.is_vng", "Delta.roblox_version", "Delta.is_mac", "Delta.version", "Delta.version_num",
  "Delta.version_hash", "Delta.architecture_str", "Delta.architecture", "Delta.get_platform", "getreg", "getprops",
  "listfiles", "clearqueueonteleport", "dofile", "zstd_decompress", "gethwid", "queueonteleport",
  "getgc",
}

local API = {}
local function def(n, f) API[n] = f end
def("wait", function(t) return task.wait(t) end)
def("delay", function(t, f, ...) return task.delay(t, f, ...) end)
def("spawn", function(f, ...) return task.spawn(f, ...) end)

local ALLOW = {}
for _, n in ipairs(NAMES) do ALLOW[n] = true end
local GENV = nil
local function makeGenv()
  local env = getfenv(0)
  local t = {}
  local proxy = setmetatable(t, {
    __index = function(_, k)
      if ALLOW[k] then return env[k] end
      return nil
    end,
    __newindex = function(_, k, v) rawset(t, k, v) end,
  })
  return proxy
end
local REGISTRY = {}
local CLIPBOARD = ""
local FPS_CAP = 60
local HWID = "6f1c2b9a4d7e3f05"

def("identifyexecutor", function() return "Delta", "Delta" end)
def("getexecutorname", function() return "Delta" end)
def("getgenv", function()
  if not GENV then GENV = makeGenv() end
  return GENV
end)
def("getrenv", function() return getfenv(0) end)
def("getmenv", function() return GENV end)
def("getreg", function() return REGISTRY end)
def("getgc", function() return {} end)
def("getreg", function() return REGISTRY end)
def("gethwid", function() return HWID end)
def("checkcaller", function() return true end)
def("isourthread", function() return true end)
def("isexecutorthread", function() return true end)
def("isparallel", function() return false end)
def("checkparallel", function() return false end)
def("getidentity", function() return 7 end)
def("getthreadidentity", function() return 7 end)
def("get_thread_identity", function() return 7 end)
def("get_thread_context", function() return 7 end)
def("setidentity", function() return true end)
def("setthreadidentity", function() return true end)
def("setthreadcontext", function() return true end)
def("set_thread_identity", function() return true end)
def("set_thread_context", function() return true end)
def("getgamestate", function() return "" end)
def("getluastate", function() return {} end)
def("getpcd", function() return nil end)
def("getpcdprop", function() return nil end)

local function isFunc(f) return type(f) == "function" end
def("islclosure", function(f) return isFunc(f) end)
def("is_l_closure", function(f) return isFunc(f) end)
def("iscclosure", function(f) return false end)
def("is_c_closure", function(f) return false end)
def("iscustomcclosure", function(f) return false end)
def("isnewcclosure", function(f) return false end)
def("is_executor_closure", function(f) return isFunc(f) end)
def("isexecutorclosure", function(f) return isFunc(f) end)
def("isourclosure", function(f) return isFunc(f) end)
def("is_our_closure", function(f) return isFunc(f) end)
def("is_delta_closure", function(f) return isFunc(f) end)
def("isdeltafunction", function(f) return isFunc(f) end)
def("checkclosure", function(f) return isFunc(f) end)
def("filtergc", function() return {} end)

local function swaper(orig, repl) return orig end
def("hookfunction", swaper)
def("hookfunc", swaper)
def("replaceclosure", swaper)
def("replacefunction", swaper)
def("replacefunc", swaper)
def("detour_function", swaper)
def("detourfunction", swaper)
def("clonefunction", function(f) return f end)
def("clonefunc", function(f) return f end)
def("restorefunction", function(f) return f end)
def("restoreclosure", function(f) return f end)
def("restorefunc", function(f) return f end)
def("newcclosure", function(f) return f end)
def("newlclosure", function(f) return f end)
def("ishooked", function() return false end)
def("isfunctionhooked", function() return false end)
def("is_function_hooked", function() return false end)
def("isprotohooked", function() return false end)
def("getrawmetatable", function(o) return getmetatable(o) end)
def("setrawmetatable", function(o, m) return setmetatable(o, m) end)
def("set_raw_metatable", function(o, m) return setmetatable(o, m) end)
def("hookmetamethod", function(o, mm, hook) return function() end end)
def("getnamecallmethod", function() return "FindFirstChild" end)
def("setnamecallmethod", function() return true end)

local readonly = setmetatable({}, {__mode = "k"})
local function mk(o) readonly[o] = true; return o end
def("make_readonly", mk)
def("makereadonly", mk)
def("makewritable", function(o) readonly[o] = nil; return o end)
def("make_writeable", function(o) readonly[o] = nil; return o end)
def("isreadonly", function(o) return readonly[o] == true end)
def("iswritable", function(o) return readonly[o] ~= true end)
def("setreadonly", function(o, v) readonly[o] = v and true or nil; return o end)
def("setrawmetatable", function(o, m) return setmetatable(o, m) end)
def("cloneref", function(o) return o end)
def("clonereference", function(o) return o end)
def("compareinstances", function(a, b) return rawequal(a, b) end)
def("isscriptable", function() return true end)
def("setscriptable", function() return true end)

def("getupvalue", function(f, i) return debug.getupvalue(f, i) end)
def("setupvalue", function(f, i, v) return debug.setupvalue(f, i, v) end)
def("getupvalues", function(f) local t = {}; local i = 1
  while true do local n, v = debug.getupvalue(f, i); if n == nil then break end; t[i] = v; i = i + 1 end; return t end)
def("getinfo", function(a, b) return debug.info(a, b) end)
def("getconstant", function() return nil end)
def("getconstants", function() return {} end)
def("setconstant", function() return false end)
def("getproto", function() return nil end)
def("getprotos", function() return {} end)
def("getstack", function() return {} end)
def("setstack", function() return true end)
def("getcallstack", function() return {} end)
def("validlevel", function() return true end)
def("isvalidlevel", function() return true end)
def("getscriptbytecode", function() return "" end)
def("getfunctionbytecode", function() return "" end)
def("dumpbytecode", function() return "" end)
def("dumpstring", function() return "" end)
def("decompile", function() return "-- decompiled stub" end)
def("getscripthash", function() return "0000000000000000" end)
def("getscriptclosure", function() return nil end)
def("getscriptthread", function() return nil end)
def("getscriptfromthread", function() return nil end)
def("getscriptfunction", function() return nil end)
def("getcallingscript", function() return nil end)
def("getscripts", function() return {} end)
def("getrunningscripts", function() return {} end)
def("getscriptsthatrun", function() return {} end)
def("getinstances", function() return {} end)
def("getnilinstances", function() return {} end)
def("get_nil_instances", function() return {} end)
def("getloadedmodules", function() return {} end)
local PART_PROPERTIES = {
  "RightParamB",
  "DraggingV1",
  "NetworkOwnershipRule",
  "Velocity",
  "RightSurface",
  "Mass",
  "archivable",
  "size",
  "FormFactor",
  "FrontParamB",
  "BottomSurface",
  "ExtentsSize",
  "CollisionGroup",
  "BackSurfaceInput",
  "AssemblyLinearVelocity",
  "Elasticity",
  "FrontParamA",
  "Color3uint8",
  "shape",
  "MaterialVariant",
  "CollisionGroupReplicate",
  "RightParamA",
  "Color",
  "Massless",
  "CollisionGroupId",
  "RotVelocity",
  "formFactorRaw",
  "Material",
  "Size",
  "LeftParamB",
  "RightSurfaceInput",
  "AttributesReplicate",
  "Friction",
  "AssemblyCenterOfMass",
  "SerializedOverrides",
  "Rotation",
  "ReceiveAge",
  "Name",
  "className",
  "RobloxLocked",
  "DefinesCapabilities",
  "CastShadow",
  "HistoryId",
  "CFrame",
  "LocalTransparencyModifier",
  "Origin",
  "TopSurfaceInput",
  "Anchored",
  "Reflectance",
  "FrontSurfaceInput",
  "brickColor",
  "LeftSurfaceInput",
  "AudioCanCollide",
  "PhysicsRepRootRef",
  "LeftParamA",
  "BottomParamB",
  "CurrentPhysicalProperties",
  "SourceAssetId",
  "AssemblyAngularVelocity",
  "Capabilities",
  "BottomSurfaceInput",
  "CanCollide",
  "Sandboxed",
  "MaterialVariantSerialized",
  "PropertyStatusStudio",
  "LeftSurface",
  "CanTouch",
  "Transparency",
  "ExtentsCFrame",
  "ClassName",
  "Orientation",
  "EnableFluidForces",
  "BackParamB",
  "SpecificGravity",
  "Pivot Offset",
  "TopParamA",
  "CanQuery",
  "AssemblyMass",
  "NetworkIsSleeping",
  "DataCost",
  "Parent",
  "Position",
  "Archivable",
  "BrickColor",
}
local GENERIC_PROPERTIES = {
  "Name", "ClassName", "Parent", "Archivable", "RobloxLocked", "Attributes",
}
local function copyProps(list)
  local out = {}
  for _, n in ipairs(list) do out[n] = true end
  return out
end
def("getproperties", function(inst)
  if inst == nil then return {} end
  local cn = inst.ClassName
  if cn == "Part" or cn == "MeshPart" or cn == "WedgePart" or cn == "CornerWedgePart" or cn == "TrussPart" or cn == "SpawnLocation" or cn == "Seat" then
    return copyProps(PART_PROPERTIES)
  end
  return copyProps(GENERIC_PROPERTIES)
end)
def("getprops", function(inst) return API["getproperties"](inst) end)
def("get_properties", function(inst) return API["getproperties"](inst) end)
def("getinstancecache", function() return {} end)
def("getobjects", function() return {} end)
def("gethiddenprop", function() return nil end)
def("gethiddenproperty", function() return nil end)
def("gethiddenprops", function() return {} end)
def("gethiddenproperties", function() return {} end)
def("sethiddenprop", function() return true end)
def("sethiddenproperty", function() return true end)
def("set_hidden_property", function() return true end)
def("get_hidden_properties", function() return {} end)
def("readbinarystring", function() return "" end)
def("readbinarystringpropertyvalue", function() return "" end)
def("get_hidden_gui", function() return nil end)
def("getrenderproperty", function() return nil end)
def("setrenderproperty", function() return true end)
def("getcallbackvalue", function() return nil end)
def("getcbvalue", function() return nil end)
def("get_callback_value", function() return nil end)
def("getcallbackmember", function() return nil end)
def("get_root_callback", function() return nil end)
def("getconnectionfunction", function() return nil end)
def("getconnectionthread", function() return nil end)
def("get_signal_cons", function() return {} end)
def("getsignalwhitelist", function() return {} end)
def("getsignalarguments", function() return {} end)
def("getsignalargumentsinfo", function() return {} end)
def("getconnections", function() return {} end)
def("iswaitingconnection", function() return false end)
def("isconnectionenabled", function() return true end)
def("setconnectionenabled", function() return true end)
def("isluaconnection", function() return false end)
def("isgamescriptconnection", function() return false end)

def("getallthreads", function() return {} end)
def("getactors", function() return {} end)
def("getallactors", function() return {} end)
def("getcurrentactor", function() return nil end)
def("get_current_actor", function() return nil end)
def("getactorstates", function() return {} end)
def("getdeletedactors", function() return {} end)
def("get_destroyed_actors", function() return {} end)
def("getdestroyedactors", function() return {} end)
def("runonactor", function() return nil end)
def("run_on_actor", function() return nil end)
def("get_signal_cons", function() return {} end)

local FS = {}
local FOLDERS = {[""] = true}
local function norm(p) return (tostring(p):gsub("\\", "/")) end
local FS_SEEDED = false
local function seedFS()
  if FS_SEEDED then return end
  FS_SEEDED = true
  local ok, genv = pcall(function() return getgenv() end)
  if not ok or type(genv) ~= "table" then return end
  local seed = genv.__MOCK_FILE_SEED
  if type(seed) ~= "table" then return end
  for p, v in pairs(seed) do FS[norm(p)] = tostring(v) end
end
local HOSTFS = __MOCK_FS
local function hostFn(name)
  if type(HOSTFS) == "table" then return HOSTFS[name] end
end
def("writefile", function(p, d)
  local f = hostFn("writefile"); if f then return f(tostring(p), tostring(d)) end
  seedFS(); FS[norm(p)] = tostring(d); return true
end)
def("appendfile", function(p, d)
  local f = hostFn("appendfile"); if f then return f(tostring(p), tostring(d)) end
  seedFS(); p = norm(p); FS[p] = (FS[p] or "") .. tostring(d); return true
end)
def("readfile", function(p)
  local f = hostFn("readfile"); if f then return f(tostring(p)) end
  seedFS(); local v = FS[norm(p)]; if v == nil then error("file not found: " .. tostring(p)) end; return v
end)
def("isfile", function(p)
  local f = hostFn("isfile"); if f then return f(tostring(p)) end
  seedFS(); return FS[norm(p)] ~= nil
end)
def("delfile", function(p) local f = hostFn("delfile"); if f then return f(tostring(p)) end FS[norm(p)] = nil; return true end)
def("deletefile", function(p) local f = hostFn("deletefile"); if f then return f(tostring(p)) end FS[norm(p)] = nil; return true end)
def("makefolder", function(p) local f = hostFn("makefolder"); if f then return f(tostring(p)) end FOLDERS[norm(p)] = true; return true end)
def("delfolder", function(p) local f = hostFn("delfolder"); if f then return f(tostring(p)) end FOLDERS[norm(p)] = nil; return true end)
def("deletefolder", function(p) local f = hostFn("deletefolder"); if f then return f(tostring(p)) end FOLDERS[norm(p)] = nil; return true end)
def("isfolder", function(p) local f = hostFn("isfolder"); if f then return f(tostring(p)) end return FOLDERS[norm(p)] == true end)
def("listfiles", function(p) local f = hostFn("listfiles"); if f then return f(tostring(p or "")) end seedFS(); local out = {}; p = norm(p or "")
  local pre = (p == "" and "" or (p .. "/"))
  for k in pairs(FS) do if pre == "" or k:sub(1, #pre) == pre then out[#out+1] = k end end
  return out end)
def("getcustomasset", function(p) return "rbxasset://mock/" .. tostring(p) end)

local function fakeRequest()
  return { Success = false, StatusCode = 0, StatusMessage = "mock", Body = "", Headers = {} }
end
def("request", fakeRequest)
def("http_request", fakeRequest)
def("httpget", fakeRequest)
def("httppost", fakeRequest)
def("WebSocket.connect", function() return { Send = function() end, Close = function() end } end)
def("queue_on_teleport", function() return true end)
def("queueonteleport", function() return true end)
def("clearqueue_on_teleport", function() return true end)
def("clearqueueonteleport", function() return true end)
def("clearteleportqueue", function() return true end)
def("clear_teleport_queue", function() return true end)
def("cansignalreplicate", function() return true end)
def("replicatesignal", function() return true end)

local B64 = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
local function b64enc(s)
  local out = {}
  for i = 1, #s, 3 do
    local a, b, c = s:byte(i), s:byte(i + 1), s:byte(i + 2)
    local n = (a or 0) * 65536 + (b or 0) * 256 + (c or 0)
    local c1 = math.floor(n / 262144) % 64
    local c2 = math.floor(n / 4096) % 64
    local c3 = math.floor(n / 64) % 64
    local c4 = n % 64
    out[#out+1] = B64:sub(c1+1,c1+1) .. B64:sub(c2+1,c2+1)
      .. (b and B64:sub(c3+1,c3+1) or "=") .. (c and B64:sub(c4+1,c4+1) or "=")
  end
  return table.concat(out)
end
local function b64dec(s)
  s = s:gsub("[^%w%+/=]", "")
  local map = {}
  for i = 1, 64 do map[B64:sub(i,i)] = i - 1 end
  local out = {}
  for i = 1, #s, 4 do
    local c1, c2, c3, c4 = s:sub(i,i), s:sub(i+1,i+1), s:sub(i+2,i+2), s:sub(i+3,i+3)
    local n1, n2 = map[c1] or 0, map[c2] or 0
    local n3, n4 = map[c3] or 0, map[c4] or 0
    local n = n1 * 262144 + n2 * 4096 + n3 * 64 + n4
    out[#out+1] = string.char(math.floor(n / 65536) % 256)
    if c3 ~= "=" and c3 ~= "" then out[#out+1] = string.char(math.floor(n / 256) % 256) end
    if c4 ~= "=" and c4 ~= "" then out[#out+1] = string.char(n % 256) end
  end
  return table.concat(out)
end
def("base64encode", b64enc)
def("base64_encode", b64enc)
def("base64.encode", b64enc)
def("base64decode", b64dec)
def("base64_decode", b64dec)
def("base64.decode", b64dec)
def("lz4compress", function(s) return s end)
def("lz4_compress", function(s) return s end)
def("lz4decompress", function(s) return s end)
def("lz4_decompress", function(s) return s end)
def("zstdcompress", function(s) return s end)
def("zstd_compress", function(s) return s end)
def("zstddecompress", function(s) return s end)
def("zstd_decompress", function(s) return s end)

def("crypt.hash", function() return string.rep("0", 64) end)
def("crypt.hmac", function() return string.rep("0", 64) end)
def("crypt.encrypt", function(s) return tostring(s) end)
def("crypt.decrypt", function(s) return tostring(s) end)
def("crypt.generatekey", function(n) return string.rep("\0", n or 32) end)
def("crypt.generatebytes", function(n) return string.rep("\0", n or 32) end)
def("crypt.random", function(n) return string.rep("\0", n or 16) end)
def("crypt.base64encode", b64enc)
def("crypt.base64_encode", b64enc)
def("crypt.base64.encode", b64enc)
def("crypt.base64decode", b64dec)
def("crypt.base64_decode", b64dec)
def("crypt.base64.decode", b64dec)
def("crypt.lz4compress", function(s) return s end)
def("crypt.lz4decompress", function(s) return s end)

def("isrbxactive", function() return true end)
def("isgameactive", function() return true end)
def("iswindowactive", function() return true end)
def("getmousepos", function() return {X = 0, Y = 0} end)
def("setclipboard", function(s) CLIPBOARD = tostring(s); return true end)
def("toclipboard", function(s) CLIPBOARD = tostring(s); return true end)
def("setrbxclipboard", function(s) CLIPBOARD = tostring(s); return true end)
def("set_clipboard", function(s) CLIPBOARD = tostring(s); return true end)
def("set_rbx_clipboard", function(s) CLIPBOARD = tostring(s); return true end)
def("messagebox", function(t, b) return true end)
def("setfpscap", function(v) FPS_CAP = tonumber(v) or FPS_CAP; return true end)
def("set_fps_cap", function(v) FPS_CAP = tonumber(v) or FPS_CAP; return true end)
def("getfpscap", function() return FPS_CAP end)
def("get_fps_cap", function() return FPS_CAP end)
def("fireclickdetector", function() return true end)
def("firesignal", function() return true end)
def("fireproximityprompt", function() return true end)
def("firetouchinterest", function() return true end)
def("getproximitypromptduration", function() return 0 end)
def("setproximitypromptduration", function() return true end)
def("getsimulationradius", function() return 0 end)
def("setsimulationradius", function() return true end)
def("getfflag", function() return false end)
def("setfflag", function() return true end)

def("rconsoleprint", function(s) io.write(tostring(s)) end)
def("rconsoleinfo", function(s) io.write(tostring(s), "\n") end)
def("rconsolewarn", function(s) io.write(tostring(s), "\n") end)
def("rconsoleerr", function(s) io.write(tostring(s), "\n") end)
def("rconsolecreate", function() return true end)
def("rconsoleshow", function() return true end)
def("rconsolehide", function() return true end)
def("rconsoleclear", function() return true end)
def("rconsoledestroy", function() return true end)
def("rconsolesettitle", function() return true end)
def("rconsolename", function() return true end)
def("rconsoleinput", function() return "" end)
def("consolecreate", function() return true end)
def("consoleprint", function(s) io.write(tostring(s)) end)
def("consoleclear", function() return true end)
def("consoledestroy", function() return true end)
def("consolesettitle", function() return true end)
def("consoleinput", function() return "" end)
def("glooperror", function(e) return tostring(e) end)
def("Drawing.new", function() return { Visible = false, Remove = function() end } end)
def("Drawing.clear", function() return true end)
def("cleardrawcache", function() return true end)
def("isrenderobj", function() return false end)
def("DeltaSignal.new", function() return { Connect = function() return { Disconnect = function() end } end } end)

def("Delta.is_android", function() return false end)
def("Delta.is_ios", function() return false end)
def("Delta.is_mac", function() return false end)
def("Delta.is_vng", function() return false end)
def("Delta.roblox_version", function() return "0.640.0.6400000" end)
def("Delta.version", function() return "2.0.0" end)
def("Delta.version_num", function() return 20000 end)
def("Delta.version_hash", function() return "mockhash" end)
def("Delta.architecture", function() return 64 end)
def("Delta.architecture_str", function() return "x64" end)
def("Delta.get_platform", function() return "Windows" end)

def("loadstring", function(s, name) return loadstring(s, name or "=mock") end)
def("dofile", function(p) return nil end)
def("loadfile", function(p) return nil end)
def("getsenv", function() return {} end)
def("getscripthash", function() return "0000000000000000" end)
def("setmemorycategory", function() return true end)
def("getmemorycategory", function() return "" end)
def("resetmemorycategory", function() return true end)
def("debug.info", function(a, b) return nil end)
def("set_thread_context", function() return true end)
def("LuaStateProxy.new", function() return {} end)
def("Regex.new", function(p) return { Match = function() return nil end } end)
def("Regex.Escape", function(s) return tostring(s):gsub("[%^%$%(%)%%%.%[%]%*%+%-%?]", "%%%0") end)
def("cache.replace", function() return true end)
def("cache.iscached", function() return false end)
def("cache.invalidate", function() return true end)
def("Stopwatch.new", function() return { Start = function() end, Stop = function() return 0 end } end)
def("Duration.FromSeconds", function(v) return v end)
def("Duration.FromMilliseconds", function(v) return v / 1000 end)
def("Duration.FromMicroseconds", function(v) return v / 1e6 end)
def("Duration.FromNanoseconds", function(v) return v / 1e9 end)
def("Duration.FromMinutes", function(v) return v * 60 end)
def("Duration.FromHours", function(v) return v * 3600 end)
def("Duration.FromDays", function(v) return v * 86400 end)
def("Duration.FromMonths", function(v) return v * 2592000 end)
def("Duration.FromYears", function(v) return v * 31536000 end)
def("Duration.TimeSinceEpoch", function() return os.time() end)
def("pibble.is_pibble", function() return true end)
def("pibble.is_detected", function() return false end)
def("pibble.getpibbles", function() return 0 end)
def("RakNet.is_enabled", function() return false end)
def("RakNet.desync", function() return true end)
def("oth.is_hook_thread", function() return false end)
def("oth.get_original_thread", function() return nil end)
def("oth.get_root_callback", function() return nil end)
def("oth.hook", function(f) return f end)
def("oth.unhook", function() return true end)

local bitlib = {}
bitlib.band = bit32.band
bitlib.bor = bit32.bor
bitlib.bxor = bit32.bxor
bitlib.bnot = bit32.bnot
bitlib.lshift = bit32.lshift
bitlib.rshift = bit32.rshift
bitlib.arshift = bit32.arshift
bitlib.lrotate = bit32.lrotate
bitlib.rrotate = bit32.rrotate
bitlib.btest = function(a, b) return bit32.band(a, b) ~= 0 end
bitlib.extract = function(n, f, w) return bit32.extract(n, f, w) end
bitlib.replace = function(n, v, f, w) return bit32.replace(n, v, f, w) end
bitlib.countlz = function(n) if n == 0 then return 32 end local c = 0
  for i = 31, 0, -1 do if bit32.extract(n, i, 1) == 1 then break end c = c + 1 end return c end
bitlib.countrz = function(n) if n == 0 then return 32 end local c = 0
  for i = 0, 31 do if bit32.extract(n, i, 1) == 1 then break end c = c + 1 end return c end
bitlib.byteswap = function(n) local b = {bit32.extract(n,0,8), bit32.extract(n,8,8), bit32.extract(n,16,8), bit32.extract(n,24,8)}
  return b[1] * 16777216 + b[2] * 65536 + b[3] * 256 + b[4] end

def("readbspval", function() return "" end)
def("getbspval", function() return nil end)
def("debug.dumpheap", function() return "" end)
def("debug.setmemorycategory", function() return true end)
def("debug.profilebegin", function() return nil end)
def("debug.loadmodule", function() return nil end)
def("debug.getstack", function() return nil end)
def("debug.getcallstack", function() return nil end)
def("debug.getregistry", function() return nil end)
def("debug.setmetatable", function() return true end)
def("debug.getmemorycategory", function() return nil end)
def("debug.resetmemorycategory", function() return nil end)
def("debug.validlevel", function() return nil end)
def("debug.isvalidlevel", function() return false end)
def("debug.dumpcodesize", function() return "" end)
def("debug.setstack", function() return true end)
def("debug.getconstant", function() return nil end)
def("debug.profileend", function() return nil end)
def("debug.getinfo", function(a, b)
  local ok, v = pcall(debug.info, a, b or "Slu")
  if ok then return v end
  return nil
end)
def("debug.getprotos", function() return nil end)
def("debug.setconstant", function() return true end)
def("debug.getmetatable", function() return nil end)
def("debug.dumprefs", function() return "" end)
def("keytap", function() return true end)
def("mouse1press", function() return true end)
def("mousescroll", function() return true end)
def("getrendersteppedlist", function() return nil end)
def("getrenderstepcallbacks", function() return nil end)
def("mousemoveabs", function() return true end)
def("mouse1click", function() return true end)
def("get_renderstepped_list", function() return nil end)
def("get_comm_channel", function() return nil end)
def("restoreproto", function() return nil end)
def("get_original_thread", function() return nil end)
def("getfenv", function() return nil end)
def("get_deleted_actors", function() return nil end)
def("keyrelease", function() return true end)
def("setstackhidden", function() return true end)
def("get_actors", function() return nil end)
def("http.request", function() return nil end)
def("getthreadcontext", function() return nil end)
def("mouse2release", function() return true end)
def("create_comm_channel", function() return nil end)
def("keypress", function() return true end)
def("pibble.gmail", function() return nil end)
def("pibble.washington", function() return nil end)
def("server.has_authority", function() return nil end)
def("isnetworkowner", function() return false end)
def("mouse1release", function() return true end)
def("gethui", function() return nil end)
def("mouse2click", function() return true end)
def("keyclick", function() return true end)
def("bit.band", function() return nil end)
def("bit.extract", function() return nil end)
def("bit.byteswap", function() return nil end)
def("bit.bor", function() return nil end)
def("bit.bnot", function() return nil end)
def("bit.countrz", function() return nil end)
def("bit.bxor", function() return nil end)
def("bit.arshift", function() return nil end)
def("bit.rshift", function() return nil end)
def("bit.rrotate", function() return nil end)
def("bit.replace", function() return nil end)
def("bit.lshift", function() return nil end)
def("bit.lrotate", function() return nil end)
def("bit.btest", function() return nil end)
def("bit.countlz", function() return nil end)
def("mousemoverel", function() return true end)
def("mouse2press", function() return true end)
def("getfunctionhash", function() return nil end)
def("hookproto", function() return nil end)

local band, bor, bxor, bnot = bit32.band, bit32.bor, bit32.bxor, bit32.bnot
local rshift, lshift, ror = bit32.rshift, bit32.lshift, bit32.rrotate
local byte, char, sub, rep = string.byte, string.char, string.sub, string.rep
local floor = math.floor
local M32 = 4294967295

local function u32(x) return x % 4294967296 end
local function tohex(s)
  return (s:gsub(".", function(c) return string.format("%02x", byte(c)) end))
end

local K256 = {
  0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,
  0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,
  0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,
  0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,
  0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,
  0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,
  0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,
  0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2,
}

local function sha256(msg)
  local h0,h1,h2,h3,h4,h5,h6,h7 =
    0x6a09e667,0xbb67ae85,0x3c6ef372,0xa54ff53a,0x510e527f,0x9b05688c,0x1f83d9ab,0x5be0cd19
  local len = #msg
  local bits = len * 8
  msg = msg .. "\128" .. rep("\0", (55 - len) % 64)
  msg = msg .. char(floor(bits / 72057594037927936) % 256,
                    floor(bits / 281474976710656) % 256,
                    floor(bits / 1099511627776) % 256,
                    floor(bits / 4294967296) % 256,
                    floor(bits / 16777216) % 256,
                    floor(bits / 65536) % 256,
                    floor(bits / 256) % 256,
                    bits % 256)

  local function rotr(x, n) return band(rshift(x, n), 2^32 - 1) + lshift(x, 32 - n) end
  for chunkStart = 1, #msg, 64 do
    local w = {}
    for i = 0, 15 do
      local o = chunkStart + i * 4
      w[i] = byte(msg, o) * 16777216 + byte(msg, o+1) * 65536 + byte(msg, o+2) * 256 + byte(msg, o+3)
    end
    for i = 16, 63 do
      local s0 = bxor(ror(w[i-15], 7), ror(w[i-15], 18), band(rshift(w[i-15], 3), M32))
      local s1 = bxor(ror(w[i-2], 17), ror(w[i-2], 19), band(rshift(w[i-2], 10), M32))
      w[i] = band(w[i-16] + s0 + w[i-7] + s1, M32)
    end
    local a,b,c,d,e,f,g,h = h0,h1,h2,h3,h4,h5,h6,h7
    for i = 0, 63 do
      local S1 = bxor(ror(e,6), ror(e,11), ror(e,25))
      local ch = bxor(band(e,f), band(bnot(e), g))
      local t1 = band(h + S1 + ch + K256[i+1] + w[i], M32)
      local S0 = bxor(ror(a,2), ror(a,13), ror(a,22))
      local maj = bxor(band(a,b), band(a,c), band(b,c))
      local t2 = band(S0 + maj, M32)
      h,g,f,e,d,c,b,a = g,f,e,band(d+t1,M32),c,b,a,band(t1+t2,M32)
    end
    h0 = band(h0+a, M32); h1 = band(h1+b, M32); h2 = band(h2+c, M32); h3 = band(h3+d, M32)
    h4 = band(h4+e, M32); h5 = band(h5+f, M32); h6 = band(h6+g, M32); h7 = band(h7+h, M32)
  end
  local out = {}
  for _, v in ipairs({h0,h1,h2,h3,h4,h5,h6,h7}) do
    out[#out+1] = string.format("%08x", v)
  end
  return table.concat(out)
end

def("crypt.hash", function(data, algo)
  algo = (algo or "sha256"):lower()
  if algo == "sha256" then return sha256(tostring(data)) end
  return sha256(tostring(data))
end)

def("crypt.hmac", function(key, data, algo)
  key, data = tostring(key), tostring(data)
  if #key > 64 then key = sha256(key) end
  key = key .. rep("\0", 64 - #key)
  local ipad, opad = {}, {}
  for i = 1, 64 do
    local k = byte(key, i)
    ipad[i] = char(bxor(k, 0x36))
    opad[i] = char(bxor(k, 0x5c))
  end
  local inner = sha256(table.concat(ipad) .. data)
  local inraw = ""
  for i = 1, #inner, 2 do inraw = inraw .. char(tonumber(sub(inner, i, i+1), 16)) end
  return sha256(table.concat(opad) .. inraw)
end)

def("crypt.generatekey", function(n)
  n = tonumber(n) or 32
  local t = {}
  for i = 1, n do t[i] = char(math.random(0, 255)) end
  return table.concat(t)
end)
def("crypt.generatebytes", function(n)
  n = tonumber(n) or 32
  local t = {}
  for i = 1, n do t[i] = char(math.random(0, 255)) end
  return table.concat(t)
end)
def("crypt.random", function(n)
  n = tonumber(n) or 16
  local t = {}
  for i = 1, n do t[i] = char(math.random(0, 255)) end
  return table.concat(t)
end)

local function xorCrypt(s, key)
  key = tostring(key or "delta")
  local out = {}
  for i = 1, #s do
    out[i] = char(bxor(byte(s, i), byte(key, (i - 1) % #key + 1)))
  end
  return table.concat(out)
end
def("crypt.encrypt", function(data, key) return b64enc(xorCrypt(tostring(data), key)) end)
def("crypt.decrypt", function(data, key) return xorCrypt(b64dec(tostring(data)), key) end)

local function lz4_decompress(src)
  src = tostring(src)
  local out = ""
  local i = 1
  while i <= #src do
    local token = byte(src, i); i = i + 1
    local lit = floor(token / 16)
    if lit == 15 then
      while true do
        local b = byte(src, i); i = i + 1
        lit = lit + b
        if b ~= 255 then break end
      end
    end
    if lit > 0 then
      out = out .. sub(src, i, i + lit - 1)
      i = i + lit
    end
    if i > #src then break end
    local off = byte(src, i) + byte(src, i + 1) * 256
    i = i + 2
    local mlen = token % 16
    if mlen == 15 then
      while true do
        local b = byte(src, i); i = i + 1
        mlen = mlen + b
        if b ~= 255 then break end
      end
    end
    mlen = mlen + 4
    local start = #out - off + 1
    for k = 0, mlen - 1 do
      out = out .. sub(out, start + k, start + k)
    end
  end
  return out
end

local function lz4_compress(s)
  s = tostring(s)
  local n = #s
  local out = {}
  if n < 15 then
    out[1] = char(n * 16)
  else
    out[1] = char(0xF0)
    local r = n - 15
    while r >= 255 do out[#out+1] = char(255); r = r - 255 end
    out[#out+1] = char(r)
  end
  out[#out+1] = s
  return table.concat(out)
end

def("lz4compress", lz4_compress)
def("lz4_compress", lz4_compress)
def("lz4decompress", lz4_decompress)
def("lz4_decompress", lz4_decompress)

local function isC(f)
  if type(f) ~= "function" then return false end
  local ok, s = pcall(debug.info, f, "s")
  if ok and type(s) == "string" then return s == "[C]" end
  return false
end
local EXEC_C = setmetatable({}, { __mode = "k" })

def("iscclosure", function(f) return isC(f) end)
def("is_c_closure", function(f) return isC(f) end)
def("islclosure", function(f) return type(f) == "function" and not isC(f) end)
def("is_l_closure", function(f) return type(f) == "function" and not isC(f) end)
def("isnewcclosure", function(f) return EXEC_C[f] == true end)
def("iscustomcclosure", function(f) return EXEC_C[f] == true end)
def("newcclosure", function(f)
  if type(f) ~= "function" then error("newcclosure: expected function", 2) end
  if type(__newcclosure) == "function" then
    local c = __newcclosure(f)
    EXEC_C[c] = true
    return c
  end
  EXEC_C[f] = true
  return f
end)
def("is_executor_closure", function(f)
  return EXEC_C[f] == true or (type(f) == "function" and not isC(f))
end)
def("isexecutorclosure", function(f) return EXEC_C[f] == true end)
def("isourclosure", function(f) return EXEC_C[f] == true end)
def("is_our_closure", function(f) return EXEC_C[f] == true end)

local HOOKS = {}
def("hookfunction", function(orig, repl)
  if type(orig) ~= "function" or type(repl) ~= "function" then
    error("hookfunction: expected function", 2)
  end
  HOOKS[orig] = repl
  return orig
end)
def("replaceclosure", function(orig, repl) HOOKS[orig] = repl; return orig end)
def("replacefunction", function(orig, repl) HOOKS[orig] = repl; return orig end)
def("replacefunc", function(orig, repl) HOOKS[orig] = repl; return orig end)
def("hookfunc", function(orig, repl) HOOKS[orig] = repl; return orig end)
def("detour_function", function(orig, repl) HOOKS[orig] = repl; return orig end)
def("detourfunction", function(orig, repl) HOOKS[orig] = repl; return orig end)
def("restorefunction", function(orig) HOOKS[orig] = nil; return orig end)
def("restoreclosure", function(orig) HOOKS[orig] = nil; return orig end)
def("restorefunc", function(orig) HOOKS[orig] = nil; return orig end)
def("ishooked", function(f) return HOOKS[f] ~= nil end)
def("isfunctionhooked", function(f) return HOOKS[f] ~= nil end)
def("is_function_hooked", function(f) return HOOKS[f] ~= nil end)
def("getfunctionhash", function(f) return sha256(tostring(f)):sub(1, 16) end)

local function signalHandlers(sig)
  if sig == nil then return {} end
  local h = rawget(sig, "_handlers") or rawget(sig, "handlers")
  return type(h) == "table" and h or {}
end

def("getconnections", function(sig)
  local out = {}
  for _, c in ipairs(signalHandlers(sig)) do
    local fn = c._fn or c.fn
    out[#out+1] = {
      Connected = c.Connected ~= false and c.connected ~= false,
      Enabled = true,
      Function = fn,
      Disconnect = function()
        c.connected = false
        if type(c.Disconnect) == "function" then pcall(c.Disconnect, c) end
      end,
      Fire = function(_, ...) if type(fn) == "function" then return fn(...) end end,
    }
  end
  return out
end)
def("get_signal_cons", function(sig) return API["getconnections"](sig) end)
def("firesignal", function(sig, ...)
  if type(sig) == "table" and rawget(sig, "Fire") then sig:Fire(...) return true end
  return false
end)
def("isconnectionenabled", function(c) return c and c.Connected ~= false end)
def("setconnectionenabled", function(c, v) return true end)
def("getsignalarguments", function() return {} end)
def("getsignalargumentsinfo", function() return {} end)

local function collect(root, out, seen)
  if type(root) ~= "table" then return end
  if seen[root] then return end
  seen[root] = true
  out[#out+1] = root
  local kids = rawget(root, "_children")
  if type(kids) == "table" then
    for _, c in ipairs(kids) do collect(c, out, seen) end
  end
end

def("getinstances", function()
  local out, seen = {}, {}
  local okg, g = pcall(function() return game end)
  if okg and g then collect(g, out, seen) end
  return out
end)
def("getnilinstances", function()
  local out, seen = {}, {}
  local okg, g = pcall(function() return game end)
  if okg and g then collect(g, out, seen) end
  local nilOut = {}
  for _, inst in ipairs(out) do
    if rawget(inst, "Parent") == nil and inst ~= g then nilOut[#nilOut+1] = inst end
  end
  return nilOut
end)
def("get_nil_instances", function() return API["getnilinstances"]() end)
def("getscripts", function() return {} end)
def("getrunningscripts", function() return {} end)

local HIDDEN = setmetatable({}, { __mode = "k" })
def("gethiddenproperty", function(inst, prop)
  local t = HIDDEN[inst]
  return t and t[prop] or nil
end)
def("gethiddenprop", function(inst, prop) return API["gethiddenproperty"](inst, prop) end)
def("sethiddenproperty", function(inst, prop, value)
  HIDDEN[inst] = HIDDEN[inst] or {}
  HIDDEN[inst][prop] = value
  return true
end)
def("sethiddenprop", function(inst, prop, value) return API["sethiddenproperty"](inst, prop, value) end)
def("gethiddenproperties", function(inst) return HIDDEN[inst] or {} end)
def("gethiddenprops", function(inst) return HIDDEN[inst] or {} end)

local TELEPORT_QUEUE = {}
def("queue_on_teleport", function(code) TELEPORT_QUEUE[#TELEPORT_QUEUE+1] = tostring(code) return true end)
def("queueonteleport", function(code) return API["queue_on_teleport"](code) end)
def("clearqueue_on_teleport", function() TELEPORT_QUEUE = {} return true end)
def("clearqueueonteleport", function() TELEPORT_QUEUE = {} return true end)
def("clearteleportqueue", function() TELEPORT_QUEUE = {} return true end)
def("clear_teleport_queue", function() TELEPORT_QUEUE = {} return true end)
function __teleport_queue() local c = {} for i, v in ipairs(TELEPORT_QUEUE) do c[i] = v end return c end

def("getcallbackvalue", function(cb) return cb and cb.Value end)
def("getcbvalue", function(cb) return cb and cb.Value end)
def("get_callback_value", function(cb) return cb and cb.Value end)

local SRC_OF = setmetatable({}, { __mode = "k" })
local LOADED = {}
local rawLoad = loadstring
def("loadstring", function(src, chunkname)
  if type(src) == "string" then
    LOADED[#LOADED + 1] = { src = src, name = tostring(chunkname or "=mock") }
  end
  local f = rawLoad(src, chunkname or "=mock")
  if f then SRC_OF[f] = src end
  return f
end)
def("getscriptbytecode", function(f) return SRC_OF[f] or "" end)

-- Best-effort constants for functions compiled through mock loadstring.
local CONST_CACHE = setmetatable({}, { __mode = "k" })
local function extractSourceConstants(src)
  local out, seen = {}, {}
  local n = #src
  local i = 1
  local function add(v)
    local t = type(v)
    if t ~= "string" and t ~= "number" then return end
    if t == "string" and #v == 0 then return end
    local key = t .. ":" .. tostring(v)
    if not seen[key] then
      seen[key] = true
      out[#out + 1] = v
    end
  end
  while i <= n and #out < 4096 do
    local c = src:sub(i, i)
    local two = src:sub(i, i + 1)
    if two == "--" then
      local open = src:match("%[=*%[", i + 2)
      if open then
        local close = "]" .. string.rep("=", #open - 2) .. "]"
        local j = src:find(close, i + 2 + #open, true)
        i = j and (j + #close) or (n + 1)
      else
        local j = src:find("\n", i + 2, true)
        i = j and (j + 1) or (n + 1)
      end
    elseif c == '"' or c == "'" then
      local j = i + 1
      while j <= n do
        local ch = src:sub(j, j)
        if ch == "\\" then j = j + 2
        elseif ch == c then break
        else j = j + 1 end
      end
      local token = src:sub(i, j)
      local f = rawLoad("return " .. token, "=const")
      if f then
        local ok, v = pcall(f)
        if ok then add(v) end
      end
      i = j + 1
    elseif c == "[" then
      local open = src:match("%[=*%[", i)
      if open then
        local close = "]" .. string.rep("=", #open - 2) .. "]"
        local j = src:find(close, i + #open, true)
        if j then
          local token = src:sub(i, j + #close - 1)
          local f = rawLoad("return " .. token, "=const")
          if f then
            local ok, v = pcall(f)
            if ok then add(v) end
          end
          i = j + #close
        else
          i = n + 1
        end
      else
        i = i + 1
      end
    elseif c:match("%d") or (c == "." and src:sub(i + 1, i + 1):match("%d")) then
      local prev = src:sub(i - 1, i - 1)
      if prev:match("[%w_]") then
        i = i + 1
      else
        local num = src:match("^0[xX][0-9a-fA-F]+", i)
          or src:match("^%d+%.?%d*[eE][+-]?%d+", i)
          or src:match("^%d+%.?%d*", i)
          or src:match("^%.%d+", i)
        if num then
          add(tonumber(num))
          i = i + #num
        else
          i = i + 1
        end
      end
    else
      i = i + 1
    end
  end
  return out
end

local function constantsOf(f)
  local cached = CONST_CACHE[f]
  if cached then return cached end
  local src = SRC_OF[f]
  local list = type(src) == "string" and extractSourceConstants(src) or {}
  CONST_CACHE[f] = list
  return list
end

def("debug.getconstants", function(f)
  if type(f) ~= "function" then error("invalid argument #1 to 'getconstants' (function expected)", 2) end
  return constantsOf(f)
end)
def("debug.getconstant", function(f, i)
  if type(f) ~= "function" then error("invalid argument #1 to 'getconstant' (function expected)", 2) end
  local list = constantsOf(f)
  local v = list[tonumber(i) or -1]
  if v == nil then error("invalid argument #2 to 'getconstant' (invalid index)", 2) end
  return v
end)
def("debug.setconstant", function(f, i, v)
  if type(f) ~= "function" then error("invalid argument #1 to 'setconstant' (function expected)", 2) end
  local list = constantsOf(f)
  local idx = tonumber(i) or -1
  if list[idx] == nil then error("invalid argument #2 to 'setconstant' (invalid index)", 2) end
  list[idx] = v
end)
def("debug.getupvalues", function(f)
  if type(f) ~= "function" then return {} end
  return {}
end)
def("debug.getproto", function(f, i, active)
  if type(f) ~= "function" then error("invalid argument #1 to 'getproto' (function expected)", 2) end
  return {}
end)
def("debug.getprotos", function(f)
  if type(f) ~= "function" then return {} end
  return { "ProtoProxy" }
end)
def("debug.getsafeenv", function(f)
  local ok, env = pcall(getfenv, f)
  return ok and env or nil
end)
def("debug.setsafeenv", function(f, env)
  local ok, old = pcall(getfenv, f)
  if ok and type(env) == "table" then pcall(setfenv, f, env) end
  return old
end)
def("debug.isuntouched", function() return false end)
def("debug.setuntouched", function() return true end)

local MOCK_REGISTRY = {}
for i = 1, 1709 do MOCK_REGISTRY[i] = true end
def("debug.getregistry", function() return MOCK_REGISTRY end)
def("debug.getcallstack", function()
  return { "[table]", "[table]", "[table]", "[table]", "[table]" }
end)
def("debug.getmetatable", function(v) return getmetatable(v) end)
def("debug.setmetatable", function(v, mt)
  setmetatable(v, mt)
  return v
end)
def("debug.dumpcodesize", function()
  error("dumpcodesize can only be called from CommandBar", 2)
end)

local PROF = {}
def("debug.profilebegin", function(label)
  PROF[#PROF+1] = { label = tostring(label), t = os.clock() }
end)
def("debug.profileend", function()
  local top = table.remove(PROF)
  if top then top.elapsed = os.clock() - top.t end
  return top and top.elapsed
end)

local DRAW_PROPS = { Visible = true, Color = {R=1,G=1,B=1}, Transparency = 0,
  Thickness = 1, Filled = false, ZIndex = 1, Position = {X=0,Y=0}, Size = {X=100,Y=100},
  Text = "", Font = 0, Center = false, Outline = false, Remove = nil }
def("Drawing.new", function(kind)
  local obj = { __draw = tostring(kind) }
  setmetatable(obj, { __index = function(_, k)
    if k == "Remove" then return function() obj.__removed = true end end
    local v = rawget(obj, "__p_" .. k)
    if v ~= nil then return v end
    return DRAW_PROPS[k]
  end,
  __newindex = function(t, k, v) rawset(t, "__p_" .. k, v) end })
  return obj
end)
def("Drawing.clear", function() return true end)

def("WebSocket.connect", function(url)
  local ws = { url = tostring(url), sent = {}, open = true }
  function ws:Send(msg) self.sent[#self.sent+1] = tostring(msg) end
  function ws:Close() self.open = false end
  return ws
end)

do
  local t = {}
  if type(Delta) == "table" then for k, v in pairs(Delta) do t[k] = v end end
  t["architecture"] = API["Delta.architecture"]
  t["architecture_str"] = API["Delta.architecture_str"]
  t["get_platform"] = API["Delta.get_platform"]
  t["is_android"] = API["Delta.is_android"]
  t["is_ios"] = API["Delta.is_ios"]
  t["is_mac"] = API["Delta.is_mac"]
  t["is_vng"] = API["Delta.is_vng"]
  t["roblox_version"] = API["Delta.roblox_version"]
  t["version"] = API["Delta.version"]
  t["version_hash"] = API["Delta.version_hash"]
  t["version_num"] = API["Delta.version_num"]
  Delta = t
end
do
  local t = {}
  if type(DeltaSignal) == "table" then for k, v in pairs(DeltaSignal) do t[k] = v end end
  t["new"] = API["DeltaSignal.new"]
  DeltaSignal = t
end
do
  local t = {}
  if type(Drawing) == "table" then for k, v in pairs(Drawing) do t[k] = v end end
  t["clear"] = API["Drawing.clear"]
  t["new"] = API["Drawing.new"]
  Drawing = t
end
do
  local t = {}
  if type(Duration) == "table" then for k, v in pairs(Duration) do t[k] = v end end
  t["FromDays"] = API["Duration.FromDays"]
  t["FromHours"] = API["Duration.FromHours"]
  t["FromMicroseconds"] = API["Duration.FromMicroseconds"]
  t["FromMilliseconds"] = API["Duration.FromMilliseconds"]
  t["FromMinutes"] = API["Duration.FromMinutes"]
  t["FromMonths"] = API["Duration.FromMonths"]
  t["FromNanoseconds"] = API["Duration.FromNanoseconds"]
  t["FromSeconds"] = API["Duration.FromSeconds"]
  t["FromYears"] = API["Duration.FromYears"]
  t["TimeSinceEpoch"] = API["Duration.TimeSinceEpoch"]
  Duration = t
end
do
  local t = {}
  if type(LuaStateProxy) == "table" then for k, v in pairs(LuaStateProxy) do t[k] = v end end
  t["new"] = API["LuaStateProxy.new"]
  LuaStateProxy = t
end
do
  local t = {}
  if type(RakNet) == "table" then for k, v in pairs(RakNet) do t[k] = v end end
  t["desync"] = API["RakNet.desync"]
  t["is_enabled"] = API["RakNet.is_enabled"]
  RakNet = t
end
do
  local t = {}
  if type(Regex) == "table" then for k, v in pairs(Regex) do t[k] = v end end
  t["Escape"] = API["Regex.Escape"]
  t["new"] = API["Regex.new"]
  Regex = t
end
do
  local t = {}
  if type(Stopwatch) == "table" then for k, v in pairs(Stopwatch) do t[k] = v end end
  t["new"] = API["Stopwatch.new"]
  Stopwatch = t
end
do
  local t = {}
  if type(WebSocket) == "table" then for k, v in pairs(WebSocket) do t[k] = v end end
  t["connect"] = API["WebSocket.connect"]
  WebSocket = t
end
appendfile = API["appendfile"]
do
  local t = {}
  if type(base64) == "table" then for k, v in pairs(base64) do t[k] = v end end
  t["decode"] = API["base64.decode"]
  t["encode"] = API["base64.encode"]
  base64 = t
end
base64_decode = API["base64_decode"]
base64_encode = API["base64_encode"]
base64decode = API["base64decode"]
base64encode = API["base64encode"]
do
  local t = {}
  if type(bit) == "table" then for k, v in pairs(bit) do t[k] = v end end
  t["arshift"] = API["bit.arshift"]
  t["band"] = API["bit.band"]
  t["bnot"] = API["bit.bnot"]
  t["bor"] = API["bit.bor"]
  t["btest"] = API["bit.btest"]
  t["bxor"] = API["bit.bxor"]
  t["byteswap"] = API["bit.byteswap"]
  t["countlz"] = API["bit.countlz"]
  t["countrz"] = API["bit.countrz"]
  t["extract"] = API["bit.extract"]
  t["lrotate"] = API["bit.lrotate"]
  t["lshift"] = API["bit.lshift"]
  t["replace"] = API["bit.replace"]
  t["rrotate"] = API["bit.rrotate"]
  t["rshift"] = API["bit.rshift"]
  bit = t
end
do
  local t = {}
  if type(cache) == "table" then for k, v in pairs(cache) do t[k] = v end end
  t["invalidate"] = API["cache.invalidate"]
  t["iscached"] = API["cache.iscached"]
  t["replace"] = API["cache.replace"]
  cache = t
end
cansignalreplicate = API["cansignalreplicate"]
checkcaller = API["checkcaller"]
checkclosure = API["checkclosure"]
checkparallel = API["checkparallel"]
clear_teleport_queue = API["clear_teleport_queue"]
cleardrawcache = API["cleardrawcache"]
clearqueue_on_teleport = API["clearqueue_on_teleport"]
clearqueueonteleport = API["clearqueueonteleport"]
clearteleportqueue = API["clearteleportqueue"]
clonefunc = API["clonefunc"]
clonefunction = API["clonefunction"]
cloneref = API["cloneref"]
clonereference = API["clonereference"]
compareinstances = API["compareinstances"]
consoleclear = API["consoleclear"]
consolecreate = API["consolecreate"]
consoledestroy = API["consoledestroy"]
consoleinput = API["consoleinput"]
consoleprint = API["consoleprint"]
consolesettitle = API["consolesettitle"]
create_comm_channel = API["create_comm_channel"]
do
  local t = {}
  if type(crypt) == "table" then for k, v in pairs(crypt) do t[k] = v end end
  do local s = (type(t["base64"]) == "table") and t["base64"] or {}
     for k, v in pairs(s) do s[k] = v end
     s["decode"] = API["crypt.base64.decode"]
     t["base64"] = s end
  do local s = (type(t["base64"]) == "table") and t["base64"] or {}
     for k, v in pairs(s) do s[k] = v end
     s["encode"] = API["crypt.base64.encode"]
     t["base64"] = s end
  t["base64_decode"] = API["crypt.base64_decode"]
  t["base64_encode"] = API["crypt.base64_encode"]
  t["base64decode"] = API["crypt.base64decode"]
  t["base64encode"] = API["crypt.base64encode"]
  t["decrypt"] = API["crypt.decrypt"]
  t["encrypt"] = API["crypt.encrypt"]
  t["generatebytes"] = API["crypt.generatebytes"]
  t["generatekey"] = API["crypt.generatekey"]
  t["hash"] = API["crypt.hash"]
  t["hmac"] = API["crypt.hmac"]
  t["lz4compress"] = API["crypt.lz4compress"]
  t["lz4decompress"] = API["crypt.lz4decompress"]
  t["random"] = API["crypt.random"]
  crypt = t
end
do
  local t = {}
  if type(debug) == "table" then for k, v in pairs(debug) do t[k] = v end end
  if type(t["dumpcodesize"]) ~= "function" then t["dumpcodesize"] = API["debug.dumpcodesize"] end
  if type(t["dumpheap"]) ~= "function" then t["dumpheap"] = API["debug.dumpheap"] end
  if type(t["dumprefs"]) ~= "function" then t["dumprefs"] = API["debug.dumprefs"] end
  if type(t["getcallstack"]) ~= "function" then t["getcallstack"] = API["debug.getcallstack"] end
  if type(t["getconstant"]) ~= "function" then t["getconstant"] = API["debug.getconstant"] end
  if type(t["getconstants"]) ~= "function" then t["getconstants"] = API["debug.getconstants"] end
  if type(t["getinfo"]) ~= "function" then t["getinfo"] = API["debug.getinfo"] end
  if type(t["getmemorycategory"]) ~= "function" then t["getmemorycategory"] = API["debug.getmemorycategory"] end
  if type(t["getmetatable"]) ~= "function" then t["getmetatable"] = API["debug.getmetatable"] end
  if type(t["getproto"]) ~= "function" then t["getproto"] = API["debug.getproto"] end
  if type(t["getprotos"]) ~= "function" then t["getprotos"] = API["debug.getprotos"] end
  if type(t["getregistry"]) ~= "function" then t["getregistry"] = API["debug.getregistry"] end
  if type(t["getstack"]) ~= "function" then t["getstack"] = API["debug.getstack"] end
  if type(t["getsafeenv"]) ~= "function" then t["getsafeenv"] = API["debug.getsafeenv"] end
  if type(t["setsafeenv"]) ~= "function" then t["setsafeenv"] = API["debug.setsafeenv"] end
  if type(t["isuntouched"]) ~= "function" then t["isuntouched"] = API["debug.isuntouched"] end
  if type(t["setuntouched"]) ~= "function" then t["setuntouched"] = API["debug.setuntouched"] end
  if type(t["getupvalue"]) ~= "function" then t["getupvalue"] = API["debug.getupvalue"] end
  if type(t["getupvalues"]) ~= "function" then t["getupvalues"] = API["debug.getupvalues"] end
  if type(t["info"]) ~= "function" then t["info"] = API["debug.info"] end
  if type(t["isvalidlevel"]) ~= "function" then t["isvalidlevel"] = API["debug.isvalidlevel"] end
  if type(t["loadmodule"]) ~= "function" then t["loadmodule"] = API["debug.loadmodule"] end
  if type(t["profilebegin"]) ~= "function" then t["profilebegin"] = API["debug.profilebegin"] end
  if type(t["profileend"]) ~= "function" then t["profileend"] = API["debug.profileend"] end
  if type(t["resetmemorycategory"]) ~= "function" then t["resetmemorycategory"] = API["debug.resetmemorycategory"] end
  if type(t["setconstant"]) ~= "function" then t["setconstant"] = API["debug.setconstant"] end
  if type(t["setmemorycategory"]) ~= "function" then t["setmemorycategory"] = API["debug.setmemorycategory"] end
  if type(t["setmetatable"]) ~= "function" then t["setmetatable"] = API["debug.setmetatable"] end
  if type(t["setstack"]) ~= "function" then t["setstack"] = API["debug.setstack"] end
  if type(t["setupvalue"]) ~= "function" then t["setupvalue"] = API["debug.setupvalue"] end
  if type(t["traceback"]) ~= "function" then t["traceback"] = API["debug.traceback"] end
  if type(t["validlevel"]) ~= "function" then t["validlevel"] = API["debug.validlevel"] end
  debug = t
end
-- Luau host lacks the classic debug.getinfo table contract and crashes on
-- uppercase "S"/"L" options. Keep the mock safe and table-shaped.
do
  local function field(a, opt)
    local ok, v = pcall(debug.info, a, opt)
    return ok and v or nil
  end
  local function safeGetinfo(a, b)
    local opts = tostring(b or "Slu")
    local line = field(a, "l")
    local source = field(a, "s")
    local name = field(a, "n")
    local func = field(a, "f")
    local isC = (line == nil or line == -1)
    if isC then
      return {
        source = "=[C]", short_src = "[C]", what = "C",
        numparams = 0, func = type(a) == "function" and a or func,
        currentline = -1, name = name, is_vararg = 1, nups = 0,
      }
    end
    local src = source and tostring(source) or "?"
    local short = src:gsub("^=", "")
    local arity = field(a, "a")
    return {
      source = src:sub(1, 1) == "=" and src or ("=" .. src),
      short_src = short, what = "Lua",
      numparams = tonumber(arity) or 0,
      func = type(a) == "function" and a or func,
      currentline = line or -1, name = name, is_vararg = 0, nups = 0,
    }
  end
  rawset(debug, "getinfo", safeGetinfo)
end
decompile = API["decompile"]
deletefolder = API["deletefolder"]
delfile = API["delfile"]
delfolder = API["delfolder"]
detour_function = API["detour_function"]
detourfunction = API["detourfunction"]
if dofile == nil then dofile = API["dofile"] end
dumpbytecode = API["dumpbytecode"]
dumpstring = API["dumpstring"]
filtergc = API["filtergc"]
fireclickdetector = API["fireclickdetector"]
fireproximityprompt = API["fireproximityprompt"]
firesignal = API["firesignal"]
firetouchinterest = API["firetouchinterest"]
get_actors = API["get_actors"]
get_callback_value = API["get_callback_value"]
get_comm_channel = API["get_comm_channel"]
get_current_actor = API["get_current_actor"]
get_deleted_actors = API["get_deleted_actors"]
get_destroyed_actors = API["get_destroyed_actors"]
get_fps_cap = API["get_fps_cap"]
get_hidden_gui = API["get_hidden_gui"]
get_hidden_properties = API["get_hidden_properties"]
get_nil_instances = API["get_nil_instances"]
get_original_thread = API["get_original_thread"]
get_properties = API["get_properties"]
get_renderstepped_list = API["get_renderstepped_list"]
get_signal_cons = API["get_signal_cons"]
get_thread_context = API["get_thread_context"]
get_thread_identity = API["get_thread_identity"]
getactors = API["getactors"]
getactorstates = API["getactorstates"]
getallactors = API["getallactors"]
getallthreads = API["getallthreads"]
getbspval = API["getbspval"]
getcallbackmember = API["getcallbackmember"]
getcallbackvalue = API["getcallbackvalue"]
getcallingscript = API["getcallingscript"]
getcallstack = API["getcallstack"]
getcbvalue = API["getcbvalue"]
getconnectionfunction = API["getconnectionfunction"]
getconnections = API["getconnections"]
getconnectionthread = API["getconnectionthread"]
getconstant = API["getconstant"]
getconstants = API["getconstants"]
getcurrentactor = API["getcurrentactor"]
getcustomasset = API["getcustomasset"]
getdeletedactors = API["getdeletedactors"]
getdestroyedactors = API["getdestroyedactors"]
getexecutorname = API["getexecutorname"]
if getfenv == nil then getfenv = API["getfenv"] end
getfflag = API["getfflag"]
getfpscap = API["getfpscap"]
getfunctionbytecode = API["getfunctionbytecode"]
getfunctionhash = API["getfunctionhash"]
getgamestate = API["getgamestate"]
getgc = API["getgc"]
getgenv = API["getgenv"]
gethiddenproperties = API["gethiddenproperties"]
gethiddenproperty = API["gethiddenproperty"]
gethiddenprops = API["gethiddenprops"]
gethui = API["gethui"]
gethwid = API["gethwid"]
getidentity = API["getidentity"]
getinfo = API["getinfo"]
getinstancecache = API["getinstancecache"]
getinstances = API["getinstances"]
getloadedmodules = API["getloadedmodules"]
getluastate = API["getluastate"]
getmenv = API["getmenv"]
getmousepos = API["getmousepos"]
getnamecallmethod = API["getnamecallmethod"]
getnilinstances = API["getnilinstances"]
getobjects = API["getobjects"]
getpcd = API["getpcd"]
getpcdprop = API["getpcdprop"]
getproperties = API["getproperties"]
getprops = API["getprops"]
getproto = API["getproto"]
getprotos = API["getprotos"]
getproximitypromptduration = API["getproximitypromptduration"]
getrawmetatable = API["getrawmetatable"]
getreg = API["getreg"]
getrenderproperty = API["getrenderproperty"]
getrenderstepcallbacks = API["getrenderstepcallbacks"]
getrendersteppedlist = API["getrendersteppedlist"]
getrenv = API["getrenv"]
getrunningscripts = API["getrunningscripts"]
getscriptbytecode = API["getscriptbytecode"]
getscriptclosure = API["getscriptclosure"]
getscriptfromthread = API["getscriptfromthread"]
getscriptfunction = API["getscriptfunction"]
getscripthash = API["getscripthash"]
getscripts = API["getscripts"]
getscriptsthatrun = API["getscriptsthatrun"]
getscriptthread = API["getscriptthread"]
getsenv = API["getsenv"]
getsignalarguments = API["getsignalarguments"]
getsignalargumentsinfo = API["getsignalargumentsinfo"]
getsignalwhitelist = API["getsignalwhitelist"]
getsimulationradius = API["getsimulationradius"]
getstack = API["getstack"]
getthreadcontext = API["getthreadcontext"]
getthreadidentity = API["getthreadidentity"]
getupvalue = API["getupvalue"]
getupvalues = API["getupvalues"]
glooperror = API["glooperror"]
hookfunc = API["hookfunc"]
hookfunction = API["hookfunction"]
hookmetamethod = API["hookmetamethod"]
hookproto = API["hookproto"]
do
  local t = {}
  if type(http) == "table" then for k, v in pairs(http) do t[k] = v end end
  t["request"] = API["http.request"]
  http = t
end
http_request = API["http_request"]
httpget = API["httpget"]
httppost = API["httppost"]
identifyexecutor = API["identifyexecutor"]
is_c_closure = API["is_c_closure"]
is_delta_closure = API["is_delta_closure"]
is_executor_closure = API["is_executor_closure"]
is_function_hooked = API["is_function_hooked"]
is_l_closure = API["is_l_closure"]
is_our_closure = API["is_our_closure"]
iscclosure = API["iscclosure"]
isconnectionenabled = API["isconnectionenabled"]
iscustomcclosure = API["iscustomcclosure"]
isdeltafunction = API["isdeltafunction"]
isexecutorclosure = API["isexecutorclosure"]
isexecutorthread = API["isexecutorthread"]
isfile = API["isfile"]
isfolder = API["isfolder"]
isfunctionhooked = API["isfunctionhooked"]
isgameactive = API["isgameactive"]
isgamescriptconnection = API["isgamescriptconnection"]
ishooked = API["ishooked"]
islclosure = API["islclosure"]
isluaconnection = API["isluaconnection"]
isnetworkowner = API["isnetworkowner"]
isnewcclosure = API["isnewcclosure"]
isourclosure = API["isourclosure"]
isourthread = API["isourthread"]
isparallel = API["isparallel"]
isprotohooked = API["isprotohooked"]
isrbxactive = API["isrbxactive"]
isreadonly = API["isreadonly"]
isrenderobj = API["isrenderobj"]
isscriptable = API["isscriptable"]
isvalidlevel = API["isvalidlevel"]
iswaitingconnection = API["iswaitingconnection"]
iswindowactive = API["iswindowactive"]
iswritable = API["iswritable"]
keyclick = API["keyclick"]
keypress = API["keypress"]
keyrelease = API["keyrelease"]
keytap = API["keytap"]
listfiles = API["listfiles"]
if loadfile == nil then loadfile = API["loadfile"] end
loadstring = API["loadstring"]
lz4_compress = API["lz4_compress"]
lz4_decompress = API["lz4_decompress"]
lz4compress = API["lz4compress"]
lz4decompress = API["lz4decompress"]
make_readonly = API["make_readonly"]
make_writeable = API["make_writeable"]
makefolder = API["makefolder"]
makereadonly = API["makereadonly"]
makewritable = API["makewritable"]
messagebox = API["messagebox"]
mouse1click = API["mouse1click"]
mouse1press = API["mouse1press"]
mouse1release = API["mouse1release"]
mouse2click = API["mouse2click"]
mouse2press = API["mouse2press"]
mouse2release = API["mouse2release"]
mousemoveabs = API["mousemoveabs"]
mousemoverel = API["mousemoverel"]
mousescroll = API["mousescroll"]
newcclosure = API["newcclosure"]
newlclosure = API["newlclosure"]
do
  local t = {}
  if type(oth) == "table" then for k, v in pairs(oth) do t[k] = v end end
  t["get_original_thread"] = API["oth.get_original_thread"]
  t["get_root_callback"] = API["oth.get_root_callback"]
  t["hook"] = API["oth.hook"]
  t["is_hook_thread"] = API["oth.is_hook_thread"]
  t["unhook"] = API["oth.unhook"]
  oth = t
end
do
  local t = {}
  if type(pibble) == "table" then for k, v in pairs(pibble) do t[k] = v end end
  t["getpibbles"] = API["pibble.getpibbles"]
  t["gmail"] = API["pibble.gmail"]
  t["is_detected"] = API["pibble.is_detected"]
  t["is_pibble"] = API["pibble.is_pibble"]
  t["washington"] = API["pibble.washington"]
  pibble = t
end
queue_on_teleport = API["queue_on_teleport"]
queueonteleport = API["queueonteleport"]
rconsoleclear = API["rconsoleclear"]
rconsolecreate = API["rconsolecreate"]
rconsoledestroy = API["rconsoledestroy"]
rconsoleerr = API["rconsoleerr"]
rconsolehide = API["rconsolehide"]
rconsoleinfo = API["rconsoleinfo"]
rconsoleinput = API["rconsoleinput"]
rconsolename = API["rconsolename"]
rconsoleprint = API["rconsoleprint"]
rconsolesettitle = API["rconsolesettitle"]
rconsoleshow = API["rconsoleshow"]
rconsolewarn = API["rconsolewarn"]
readbinarystring = API["readbinarystring"]
readbinarystringpropertyvalue = API["readbinarystringpropertyvalue"]
readbspval = API["readbspval"]
readfile = API["readfile"]
replaceclosure = API["replaceclosure"]
replacefunc = API["replacefunc"]
replacefunction = API["replacefunction"]
replicatesignal = API["replicatesignal"]
request = API["request"]
restoreclosure = API["restoreclosure"]
restorefunc = API["restorefunc"]
restorefunction = API["restorefunction"]
restoreproto = API["restoreproto"]
run_on_actor = API["run_on_actor"]
runonactor = API["runonactor"]
do
  local t = {}
  if type(server) == "table" then for k, v in pairs(server) do t[k] = v end end
  t["has_authority"] = API["server.has_authority"]
  server = t
end
set_clipboard = API["set_clipboard"]
set_fps_cap = API["set_fps_cap"]
set_hidden_property = API["set_hidden_property"]
set_raw_metatable = API["set_raw_metatable"]
set_rbx_clipboard = API["set_rbx_clipboard"]
set_thread_context = API["set_thread_context"]
set_thread_identity = API["set_thread_identity"]
setclipboard = API["setclipboard"]
setconnectionenabled = API["setconnectionenabled"]
setconstant = API["setconstant"]
setfflag = API["setfflag"]
setfpscap = API["setfpscap"]
sethiddenprop = API["sethiddenprop"]
sethiddenproperty = API["sethiddenproperty"]
setidentity = API["setidentity"]
setnamecallmethod = API["setnamecallmethod"]
setproximitypromptduration = API["setproximitypromptduration"]
setrawmetatable = API["setrawmetatable"]
setrbxclipboard = API["setrbxclipboard"]
setreadonly = API["setreadonly"]
setrenderproperty = API["setrenderproperty"]
setscriptable = API["setscriptable"]
setsimulationradius = API["setsimulationradius"]
setstack = API["setstack"]
setstackhidden = API["setstackhidden"]
setthreadcontext = API["setthreadcontext"]
setthreadidentity = API["setthreadidentity"]
setupvalue = API["setupvalue"]
toclipboard = API["toclipboard"]
validlevel = API["validlevel"]
writefile = API["writefile"]
zstd_compress = API["zstd_compress"]
zstd_decompress = API["zstd_decompress"]
zstdcompress = API["zstdcompress"]
zstddecompress = API["zstddecompress"]

local GETTER = {
  ["readbspval"] = function() return readbspval end,
  ["rconsolehide"] = function() return rconsolehide end,
  ["getbspval"] = function() return getbspval end,
  ["getsenv"] = function() return getsenv end,
  ["clear_teleport_queue"] = function() return clear_teleport_queue end,
  ["cansignalreplicate"] = function() return cansignalreplicate end,
  ["oth.hook"] = function() return oth.hook end,
  ["oth.get_original_thread"] = function() return oth.get_original_thread end,
  ["oth.unhook"] = function() return oth.unhook end,
  ["oth.is_hook_thread"] = function() return oth.is_hook_thread end,
  ["oth.get_root_callback"] = function() return oth.get_root_callback end,
  ["debug.dumpheap"] = function() return debug.dumpheap end,
  ["debug.getconstants"] = function() return debug.getconstants end,
  ["debug.getproto"] = function() return debug.getproto end,
  ["debug.setmemorycategory"] = function() return debug.setmemorycategory end,
  ["debug.profilebegin"] = function() return debug.profilebegin end,
  ["debug.loadmodule"] = function() return debug.loadmodule end,
  ["debug.traceback"] = function() return debug.traceback end,
  ["debug.getstack"] = function() return debug.getstack end,
  ["debug.getcallstack"] = function() return debug.getcallstack end,
  ["debug.getregistry"] = function() return debug.getregistry end,
  ["debug.setmetatable"] = function() return debug.setmetatable end,
  ["debug.getupvalues"] = function() return debug.getupvalues end,
  ["debug.getupvalue"] = function() return debug.getupvalue end,
  ["debug.getmemorycategory"] = function() return debug.getmemorycategory end,
  ["debug.resetmemorycategory"] = function() return debug.resetmemorycategory end,
  ["debug.setupvalue"] = function() return debug.setupvalue end,
  ["debug.validlevel"] = function() return debug.validlevel end,
  ["debug.isvalidlevel"] = function() return debug.isvalidlevel end,
  ["debug.dumpcodesize"] = function() return debug.dumpcodesize end,
  ["debug.setstack"] = function() return debug.setstack end,
  ["debug.getconstant"] = function() return debug.getconstant end,
  ["debug.profileend"] = function() return debug.profileend end,
  ["debug.info"] = function() return debug.info end,
  ["debug.getinfo"] = function() return debug.getinfo end,
  ["debug.getprotos"] = function() return debug.getprotos end,
  ["debug.setconstant"] = function() return debug.setconstant end,
  ["debug.getmetatable"] = function() return debug.getmetatable end,
  ["debug.dumprefs"] = function() return debug.dumprefs end,
  ["getconnectionthread"] = function() return getconnectionthread end,
  ["consolecreate"] = function() return consolecreate end,
  ["queue_on_teleport"] = function() return queue_on_teleport end,
  ["getexecutorname"] = function() return getexecutorname end,
  ["get_nil_instances"] = function() return get_nil_instances end,
  ["getallactors"] = function() return getallactors end,
  ["keytap"] = function() return keytap end,
  ["getcurrentactor"] = function() return getcurrentactor end,
  ["gethiddenprops"] = function() return gethiddenprops end,
  ["getcallingscript"] = function() return getcallingscript end,
  ["getallthreads"] = function() return getallthreads end,
  ["mouse1press"] = function() return mouse1press end,
  ["toclipboard"] = function() return toclipboard end,
  ["newcclosure"] = function() return newcclosure end,
  ["request"] = function() return request end,
  ["is_c_closure"] = function() return is_c_closure end,
  ["get_signal_cons"] = function() return get_signal_cons end,
  ["setscriptable"] = function() return setscriptable end,
  ["http_request"] = function() return http_request end,
  ["lz4_decompress"] = function() return lz4_decompress end,
  ["mousescroll"] = function() return mousescroll end,
  ["isourclosure"] = function() return isourclosure end,
  ["getrendersteppedlist"] = function() return getrendersteppedlist end,
  ["setthreadidentity"] = function() return setthreadidentity end,
  ["getproto"] = function() return getproto end,
  ["isrbxactive"] = function() return isrbxactive end,
  ["getdeletedactors"] = function() return getdeletedactors end,
  ["make_readonly"] = function() return make_readonly end,
  ["getstack"] = function() return getstack end,
  ["getrenderstepcallbacks"] = function() return getrenderstepcallbacks end,
  ["RakNet.desync"] = function() return RakNet.desync end,
  ["RakNet.is_enabled"] = function() return RakNet.is_enabled end,
  ["mousemoveabs"] = function() return mousemoveabs end,
  ["base64decode"] = function() return base64decode end,
  ["mouse1click"] = function() return mouse1click end,
  ["ishooked"] = function() return ishooked end,
  ["get_renderstepped_list"] = function() return get_renderstepped_list end,
  ["gethiddenproperty"] = function() return gethiddenproperty end,
  ["get_comm_channel"] = function() return get_comm_channel end,
  ["setconnectionenabled"] = function() return setconnectionenabled end,
  ["makereadonly"] = function() return makereadonly end,
  ["getnilinstances"] = function() return getnilinstances end,
  ["isvalidlevel"] = function() return isvalidlevel end,
  ["iscclosure"] = function() return iscclosure end,
  ["restorefunction"] = function() return restorefunction end,
  ["Regex.Escape"] = function() return Regex.Escape end,
  ["Regex.new"] = function() return Regex.new end,
  ["get_hidden_gui"] = function() return get_hidden_gui end,
  ["getactorstates"] = function() return getactorstates end,
  ["setstack"] = function() return setstack end,
  ["isreadonly"] = function() return isreadonly end,
  ["base64encode"] = function() return base64encode end,
  ["sethiddenproperty"] = function() return sethiddenproperty end,
  ["restoreproto"] = function() return restoreproto end,
  ["base64_encode"] = function() return base64_encode end,
  ["getconstant"] = function() return getconstant end,
  ["filtergc"] = function() return filtergc end,
  ["get_original_thread"] = function() return get_original_thread end,
  ["iswritable"] = function() return iswritable end,
  ["getscriptclosure"] = function() return getscriptclosure end,
  ["is_delta_closure"] = function() return is_delta_closure end,
  ["getfenv"] = function() return getfenv end,
  ["getscriptfromthread"] = function() return getscriptfromthread end,
  ["isdeltafunction"] = function() return isdeltafunction end,
  ["get_deleted_actors"] = function() return get_deleted_actors end,
  ["setrenderproperty"] = function() return setrenderproperty end,
  ["base64.encode"] = function() return base64.encode end,
  ["base64.decode"] = function() return base64.decode end,
  ["setconstant"] = function() return setconstant end,
  ["getinstances"] = function() return getinstances end,
  ["getconstants"] = function() return getconstants end,
  ["getloadedmodules"] = function() return getloadedmodules end,
  ["get_hidden_properties"] = function() return get_hidden_properties end,
  ["is_our_closure"] = function() return is_our_closure end,
  ["Drawing.clear"] = function() return Drawing.clear end,
  ["Drawing.new"] = function() return Drawing.new end,
  ["getsignalargumentsinfo"] = function() return getsignalargumentsinfo end,
  ["getrenderproperty"] = function() return getrenderproperty end,
  ["getobjects"] = function() return getobjects end,
  ["consoleprint"] = function() return consoleprint end,
  ["getscriptthread"] = function() return getscriptthread end,
  ["set_rbx_clipboard"] = function() return set_rbx_clipboard end,
  ["validlevel"] = function() return validlevel end,
  ["newlclosure"] = function() return newlclosure end,
  ["zstdcompress"] = function() return zstdcompress end,
  ["delfolder"] = function() return delfolder end,
  ["getgenv"] = function() return getgenv end,
  ["keyrelease"] = function() return keyrelease end,
  ["makewritable"] = function() return makewritable end,
  ["getscripthash"] = function() return getscripthash end,
  ["getcallstack"] = function() return getcallstack end,
  ["set_thread_context"] = function() return set_thread_context end,
  ["base64_decode"] = function() return base64_decode end,
  ["getgamestate"] = function() return getgamestate end,
  ["fireproximityprompt"] = function() return fireproximityprompt end,
  ["getpcdprop"] = function() return getpcdprop end,
  ["islclosure"] = function() return islclosure end,
  ["get_thread_context"] = function() return get_thread_context end,
  ["readbinarystringpropertyvalue"] = function() return readbinarystringpropertyvalue end,
  ["get_current_actor"] = function() return get_current_actor end,
  ["lz4compress"] = function() return lz4compress end,
  ["getscriptbytecode"] = function() return getscriptbytecode end,
  ["detour_function"] = function() return detour_function end,
  ["setfpscap"] = function() return setfpscap end,
  ["setstackhidden"] = function() return setstackhidden end,
  ["get_destroyed_actors"] = function() return get_destroyed_actors end,
  ["DeltaSignal.new"] = function() return DeltaSignal.new end,
  ["is_executor_closure"] = function() return is_executor_closure end,
  ["get_fps_cap"] = function() return get_fps_cap end,
  ["fireclickdetector"] = function() return fireclickdetector end,
  ["getmenv"] = function() return getmenv end,
  ["rconsoleshow"] = function() return rconsoleshow end,
  ["iswindowactive"] = function() return iswindowactive end,
  ["set_fps_cap"] = function() return set_fps_cap end,
  ["getcallbackvalue"] = function() return getcallbackvalue end,
  ["runonactor"] = function() return runonactor end,
  ["firesignal"] = function() return firesignal end,
  ["makefolder"] = function() return makefolder end,
  ["set_hidden_property"] = function() return set_hidden_property end,
  ["getinstancecache"] = function() return getinstancecache end,
  ["detourfunction"] = function() return detourfunction end,
  ["isscriptable"] = function() return isscriptable end,
  ["isluaconnection"] = function() return isluaconnection end,
  ["rconsolesettitle"] = function() return rconsolesettitle end,
  ["hookmetamethod"] = function() return hookmetamethod end,
  ["isnewcclosure"] = function() return isnewcclosure end,
  ["get_actors"] = function() return get_actors end,
  ["getrawmetatable"] = function() return getrawmetatable end,
  ["getmousepos"] = function() return getmousepos end,
  ["isgameactive"] = function() return isgameactive end,
  ["set_raw_metatable"] = function() return set_raw_metatable end,
  ["http.request"] = function() return http.request end,
  ["setthreadcontext"] = function() return setthreadcontext end,
  ["LuaStateProxy.new"] = function() return LuaStateProxy.new end,
  ["gethiddenproperties"] = function() return gethiddenproperties end,
  ["isparallel"] = function() return isparallel end,
  ["getthreadcontext"] = function() return getthreadcontext end,
  ["isfunctionhooked"] = function() return isfunctionhooked end,
  ["getsignalarguments"] = function() return getsignalarguments end,
  ["replacefunction"] = function() return replacefunction end,
  ["cloneref"] = function() return cloneref end,
  ["setproximitypromptduration"] = function() return setproximitypromptduration end,
  ["loadstring"] = function() return loadstring end,
  ["getproximitypromptduration"] = function() return getproximitypromptduration end,
  ["getprotos"] = function() return getprotos end,
  ["hookfunction"] = function() return hookfunction end,
  ["getluastate"] = function() return getluastate end,
  ["mouse2release"] = function() return mouse2release end,
  ["rconsoleinfo"] = function() return rconsoleinfo end,
  ["get_thread_identity"] = function() return get_thread_identity end,
  ["rconsolename"] = function() return rconsolename end,
  ["getupvalue"] = function() return getupvalue end,
  ["consolesettitle"] = function() return consolesettitle end,
  ["setidentity"] = function() return setidentity end,
  ["httpget"] = function() return httpget end,
  ["set_clipboard"] = function() return set_clipboard end,
  ["isgamescriptconnection"] = function() return isgamescriptconnection end,
  ["setupvalue"] = function() return setupvalue end,
  ["isfolder"] = function() return isfolder end,
  ["create_comm_channel"] = function() return create_comm_channel end,
  ["iscustomcclosure"] = function() return iscustomcclosure end,
  ["setrbxclipboard"] = function() return setrbxclipboard end,
  ["getscripts"] = function() return getscripts end,
  ["dumpstring"] = function() return dumpstring end,
  ["keypress"] = function() return keypress end,
  ["getproperties"] = function() return getproperties end,
  ["getscriptsthatrun"] = function() return getscriptsthatrun end,
  ["getupvalues"] = function() return getupvalues end,
  ["rconsoleclear"] = function() return rconsoleclear end,
  ["replacefunc"] = function() return replacefunc end,
  ["set_thread_identity"] = function() return set_thread_identity end,
  ["messagebox"] = function() return messagebox end,
  ["getinfo"] = function() return getinfo end,
  ["getconnectionfunction"] = function() return getconnectionfunction end,
  ["is_function_hooked"] = function() return is_function_hooked end,
  ["loadfile"] = function() return loadfile end,
  ["clonefunc"] = function() return clonefunc end,
  ["getactors"] = function() return getactors end,
  ["clearteleportqueue"] = function() return clearteleportqueue end,
  ["checkcaller"] = function() return checkcaller end,
  ["clearqueue_on_teleport"] = function() return clearqueue_on_teleport end,
  ["setreadonly"] = function() return setreadonly end,
  ["setsimulationradius"] = function() return setsimulationradius end,
  ["zstd_compress"] = function() return zstd_compress end,
  ["httppost"] = function() return httppost end,
  ["WebSocket.connect"] = function() return WebSocket.connect end,
  ["pibble.gmail"] = function() return pibble.gmail end,
  ["pibble.is_detected"] = function() return pibble.is_detected end,
  ["pibble.washington"] = function() return pibble.washington end,
  ["pibble.is_pibble"] = function() return pibble.is_pibble end,
  ["pibble.getpibbles"] = function() return pibble.getpibbles end,
  ["setfflag"] = function() return setfflag end,
  ["restorefunc"] = function() return restorefunc end,
  ["dumpbytecode"] = function() return dumpbytecode end,
  ["server.has_authority"] = function() return server.has_authority end,
  ["cache.replace"] = function() return cache.replace end,
  ["cache.iscached"] = function() return cache.iscached end,
  ["cache.invalidate"] = function() return cache.invalidate end,
  ["readbinarystring"] = function() return readbinarystring end,
  ["getsignalwhitelist"] = function() return getsignalwhitelist end,
  ["isnetworkowner"] = function() return isnetworkowner end,
  ["compareinstances"] = function() return compareinstances end,
  ["Duration.FromMonths"] = function() return Duration.FromMonths end,
  ["Duration.FromMilliseconds"] = function() return Duration.FromMilliseconds end,
  ["Duration.FromYears"] = function() return Duration.FromYears end,
  ["Duration.FromMicroseconds"] = function() return Duration.FromMicroseconds end,
  ["Duration.FromHours"] = function() return Duration.FromHours end,
  ["Duration.FromNanoseconds"] = function() return Duration.FromNanoseconds end,
  ["Duration.FromSeconds"] = function() return Duration.FromSeconds end,
  ["Duration.FromMinutes"] = function() return Duration.FromMinutes end,
  ["Duration.FromDays"] = function() return Duration.FromDays end,
  ["Duration.TimeSinceEpoch"] = function() return Duration.TimeSinceEpoch end,
  ["Stopwatch.new"] = function() return Stopwatch.new end,
  ["getcbvalue"] = function() return getcbvalue end,
  ["mouse1release"] = function() return mouse1release end,
  ["replicatesignal"] = function() return replicatesignal end,
  ["gethui"] = function() return gethui end,
  ["setnamecallmethod"] = function() return setnamecallmethod end,
  ["is_l_closure"] = function() return is_l_closure end,
  ["iswaitingconnection"] = function() return iswaitingconnection end,
  ["isconnectionenabled"] = function() return isconnectionenabled end,
  ["getconnections"] = function() return getconnections end,
  ["mouse2click"] = function() return mouse2click end,
  ["getthreadidentity"] = function() return getthreadidentity end,
  ["rconsoleerr"] = function() return rconsoleerr end,
  ["sethiddenprop"] = function() return sethiddenprop end,
  ["isfile"] = function() return isfile end,
  ["getcustomasset"] = function() return getcustomasset end,
  ["replaceclosure"] = function() return replaceclosure end,
  ["zstddecompress"] = function() return zstddecompress end,
  ["getdestroyedactors"] = function() return getdestroyedactors end,
  ["getfflag"] = function() return getfflag end,
  ["isourthread"] = function() return isourthread end,
  ["lz4decompress"] = function() return lz4decompress end,
  ["consoledestroy"] = function() return consoledestroy end,
  ["run_on_actor"] = function() return run_on_actor end,
  ["keyclick"] = function() return keyclick end,
  ["bit.band"] = function() return bit.band end,
  ["bit.extract"] = function() return bit.extract end,
  ["bit.byteswap"] = function() return bit.byteswap end,
  ["bit.bor"] = function() return bit.bor end,
  ["bit.bnot"] = function() return bit.bnot end,
  ["bit.countrz"] = function() return bit.countrz end,
  ["bit.bxor"] = function() return bit.bxor end,
  ["bit.arshift"] = function() return bit.arshift end,
  ["bit.rshift"] = function() return bit.rshift end,
  ["bit.rrotate"] = function() return bit.rrotate end,
  ["bit.replace"] = function() return bit.replace end,
  ["bit.lshift"] = function() return bit.lshift end,
  ["bit.lrotate"] = function() return bit.lrotate end,
  ["bit.btest"] = function() return bit.btest end,
  ["bit.countlz"] = function() return bit.countlz end,
  ["crypt.encrypt"] = function() return crypt.encrypt end,
  ["crypt.lz4compress"] = function() return crypt.lz4compress end,
  ["crypt.hash"] = function() return crypt.hash end,
  ["crypt.hmac"] = function() return crypt.hmac end,
  ["crypt.random"] = function() return crypt.random end,
  ["crypt.lz4decompress"] = function() return crypt.lz4decompress end,
  ["crypt.base64decode"] = function() return crypt.base64decode end,
  ["crypt.generatekey"] = function() return crypt.generatekey end,
  ["crypt.base64encode"] = function() return crypt.base64encode end,
  ["crypt.generatebytes"] = function() return crypt.generatebytes end,
  ["crypt.base64.encode"] = function() return crypt.base64.encode end,
  ["crypt.base64.decode"] = function() return crypt.base64.decode end,
  ["crypt.base64_decode"] = function() return crypt.base64_decode end,
  ["crypt.base64_encode"] = function() return crypt.base64_encode end,
  ["crypt.decrypt"] = function() return crypt.decrypt end,
  ["getrenv"] = function() return getrenv end,
  ["consoleinput"] = function() return consoleinput end,
  ["checkparallel"] = function() return checkparallel end,
  ["getfunctionbytecode"] = function() return getfunctionbytecode end,
  ["decompile"] = function() return decompile end,
  ["isrenderobj"] = function() return isrenderobj end,
  ["cleardrawcache"] = function() return cleardrawcache end,
  ["make_writeable"] = function() return make_writeable end,
  ["isprotohooked"] = function() return isprotohooked end,
  ["hookfunc"] = function() return hookfunc end,
  ["getrunningscripts"] = function() return getrunningscripts end,
  ["getpcd"] = function() return getpcd end,
  ["setrawmetatable"] = function() return setrawmetatable end,
  ["mousemoverel"] = function() return mousemoverel end,
  ["glooperror"] = function() return glooperror end,
  ["rconsoledestroy"] = function() return rconsoledestroy end,
  ["getscriptfunction"] = function() return getscriptfunction end,
  ["getnamecallmethod"] = function() return getnamecallmethod end,
  ["rconsolewarn"] = function() return rconsolewarn end,
  ["isexecutorthread"] = function() return isexecutorthread end,
  ["mouse2press"] = function() return mouse2press end,
  ["restoreclosure"] = function() return restoreclosure end,
  ["identifyexecutor"] = function() return identifyexecutor end,
  ["checkclosure"] = function() return checkclosure end,
  ["getfunctionhash"] = function() return getfunctionhash end,
  ["setclipboard"] = function() return setclipboard end,
  ["isexecutorclosure"] = function() return isexecutorclosure end,
  ["readfile"] = function() return readfile end,
  ["appendfile"] = function() return appendfile end,
  ["get_callback_value"] = function() return get_callback_value end,
  ["consoleclear"] = function() return consoleclear end,
  ["deletefolder"] = function() return deletefolder end,
  ["writefile"] = function() return writefile end,
  ["lz4_compress"] = function() return lz4_compress end,
  ["delfile"] = function() return delfile end,
  ["getsimulationradius"] = function() return getsimulationradius end,
  ["getcallbackmember"] = function() return getcallbackmember end,
  ["clonereference"] = function() return clonereference end,
  ["getfpscap"] = function() return getfpscap end,
  ["hookproto"] = function() return hookproto end,
  ["clonefunction"] = function() return clonefunction end,
  ["getidentity"] = function() return getidentity end,
  ["rconsolecreate"] = function() return rconsolecreate end,
  ["rconsoleprint"] = function() return rconsoleprint end,
  ["get_properties"] = function() return get_properties end,
  ["firetouchinterest"] = function() return firetouchinterest end,
  ["rconsoleinput"] = function() return rconsoleinput end,
  ["Delta.is_android"] = function() return Delta.is_android end,
  ["Delta.is_ios"] = function() return Delta.is_ios end,
  ["Delta.is_vng"] = function() return Delta.is_vng end,
  ["Delta.roblox_version"] = function() return Delta.roblox_version end,
  ["Delta.is_mac"] = function() return Delta.is_mac end,
  ["Delta.version"] = function() return Delta.version end,
  ["Delta.version_num"] = function() return Delta.version_num end,
  ["Delta.version_hash"] = function() return Delta.version_hash end,
  ["Delta.architecture_str"] = function() return Delta.architecture_str end,
  ["Delta.architecture"] = function() return Delta.architecture end,
  ["Delta.get_platform"] = function() return Delta.get_platform end,
  ["getreg"] = function() return getreg end,
  ["getprops"] = function() return getprops end,
  ["listfiles"] = function() return listfiles end,
  ["clearqueueonteleport"] = function() return clearqueueonteleport end,
  ["dofile"] = function() return dofile end,
  ["zstd_decompress"] = function() return zstd_decompress end,
  ["gethwid"] = function() return gethwid end,
  ["queueonteleport"] = function() return queueonteleport end,
  ["getgc"] = function() return getgc end,
}

function __check_executor_api()
  local missing = {}
  for _, name in ipairs(NAMES) do
    local g = GETTER[name]
    local ok = g ~= nil
    if ok then
      local r = table.pack(pcall(g))
      if not r[1] or r[2] == nil then ok = false end
    end
    if not ok then missing[#missing+1] = name end
  end
  return missing, #NAMES
end
local function newSignal()
  local s = { handlers = {} }
  function s:Connect(fn)
    local c = { fn = fn, connected = true }
    table.insert(self.handlers, c)
    return { Disconnect = function() c.connected = false end, Connected = true }
  end
  function s:Once(fn)
    local con
    con = self:Connect(function(...) con.Disconnect() fn(...) end)
    return con
  end
  function s:Wait()
    local co = coroutine.running()
    local con
    con = self:Connect(function(...) con.Disconnect() coroutine.resume(co, ...) end)
    coroutine.yield("event")
  end
  function s:Fire(...)
    local list = {}
    for i = 1, #self.handlers do list[i] = self.handlers[i] end
    for i = 1, #list do
      local c = list[i]
      if c.connected then c.fn(...) end
    end
  end
  return s
end

local services = {}
local function svc(name, extra)
  local s = { ClassName = name, Name = name }
  if extra then for k, v in pairs(extra) do s[k] = v end end
  function s:GetPropertyChangedSignal()
    local sig = newSignal()
    return sig
  end
  services[name] = s
  return s
end

local runService = svc("RunService", {
  Heartbeat = newSignal(),
  Stepped = newSignal(),
  PreRender = newSignal(),
  PostRender = newSignal(),
  RenderStepped = newSignal(),
})

local workspaceSvc = svc("Workspace", {})
local players = svc("Players", {})
local lighting = svc("Lighting", {})

game = {
  ClassName = "DataModel",
  Name = "Ugc",
  GetService = function(_, name)
    if services[name] then return services[name] end
    return svc(name)
  end,
  FindService = function(_, name) return services[name] end,
  IsA = function(_, c) return c == "DataModel" end,
}
workspace = workspaceSvc
workspaceSvc.Name = "Workspace"
game.Workspace = workspaceSvc
rawset(game, "Parent", nil)
rawset(workspaceSvc, "Parent", game)
do
    local gmt = getmetatable(game)
    if type(gmt) == "table" then
        local old = gmt.__index
        gmt.__index = function(self, k)
            if k == "Parent" then return nil end
            if type(old) == "function" then return old(self, k) end
            return nil
        end
    end
end

function __bind_runservice()
  if runService and runService.Heartbeat then
    if __deferred_bind_heartbeat then __deferred_bind_heartbeat(runService.Heartbeat) end
    return true
  end
  return false
end
local env = getfenv(0)
rawset(env, "_renv", env)

local SHARED = {}
rawset(env, "_G", SHARED)

local FAKE_SCRIPT
pcall(function() FAKE_SCRIPT = Instance.new("LocalScript") end)
local G0 = { script = FAKE_SCRIPT }
setmetatable(G0, { __index = env })
rawset(env, "script", FAKE_SCRIPT)
rawset(G0, "bit32", bit32)
rawset(G0, "buffer", buffer)
if rawget(env, "warn") == nil then rawset(env, "warn", function(...) print("WARN", ...) end) end
if rawget(env, "G") == nil then rawset(env, "G", env) end
local realGetfenv = getfenv
-- Real getfenv: the script's globals are the actual environment table.
getfenv = realGetfenv

local GENV_FULL = nil
getgenv = function()
    if not GENV_FULL then
        local t = {}
        for k, v in pairs(env) do rawset(t, k, v) end
        GENV_FULL = setmetatable(t, {
            __index = function(_, k) return env[k] end,
            __newindex = function(_, k, v) rawset(t, k, v) end,
        })
    end
    return GENV_FULL
end
getmenv = getgenv

if type(__MOCK_FS) == "table" then
  readfile = __MOCK_FS.readfile
  writefile = __MOCK_FS.writefile
  appendfile = __MOCK_FS.appendfile
  isfile = __MOCK_FS.isfile
  isfolder = __MOCK_FS.isfolder
  makefolder = __MOCK_FS.makefolder
  delfile = __MOCK_FS.delfile
  deletefile = __MOCK_FS.deletefile
  delfolder = __MOCK_FS.delfolder
  deletefolder = __MOCK_FS.deletefolder
  listfiles = __MOCK_FS.listfiles
end

getrenv = function() return env end

local realgetmt = getmetatable
-- Real getmetatable, including the engine's protected string metatable.
getmetatable = realgetmt

pcall(function() rawset(string, "dump", nil) end)
pcall(function() rawset(debug, "sethook", nil) end)
pcall(function() rawset(debug, "gethook", nil) end)
pcall(function() rawset(debug, "getlocal", nil) end)


_G = SHARED

if task then
    task.synchronize = task.synchronize or function(f, ...) if f then return f(...) end end
    task.desynchronize = task.desynchronize or function() end
end

if debug and not debug.getregistry then
    debug.getregistry = function() return {} end
end

pcall(function()
    local rs = game:GetService("RunService")
    if rs then
        rs.PostRender = nil
    end
end)

local realsetfenv = setfenv
-- Native setfenv: no wrapper frame on the VM call stack.
setfenv = realsetfenv

if rawget(debug, "getupvalue") == nil and __getupvalue then
    debug.getupvalue = __getupvalue
end
if rawget(debug, "setupvalue") == nil and __setupvalue then
    debug.setupvalue = __setupvalue
end

local READONLY = {}
local function lockTable(t, name)
    if type(t) ~= "table" or READONLY[t] then return end
    READONLY[t] = true
    local mt = {}
    local old = getmetatable(t)
    if type(old) == "table" then
        for k, v in pairs(old) do mt[k] = v end
    end
    mt.__newindex = function(_, k)
        error("attempt to modify a readonly table", 2)
    end
    pcall(setmetatable, t, mt)
end

local LOCK_NAMES = {"string", "table", "math", "buffer", "bit32", "utf8", "os", "coroutine", "debug", "task", "Vector3", "Vector2", "CFrame", "UDim", "UDim2", "Color3", "BrickColor", "Enum", "Random", "Instance", "NumberRange", "NumberSequence", "ColorSequence", "TweenInfo", "Rect", "Ray", "Region3", "Faces", "Axes", "PhysicalProperties", "DateTime"}
local PENDING_LOCK = {}
for _, n in ipairs(LOCK_NAMES) do PENDING_LOCK[#PENDING_LOCK + 1] = n end

local realsetreadonly = setreadonly
setreadonly = function(t, v)
    if v == false then
        if type(t) == "table" then pcall(setmetatable, t, nil) READONLY[t] = nil end
        return true
    end
    lockTable(t)
    return true
end
isreadonly = function(t) return READONLY[t] == true end

local realtype0 = type
local realtypeof0 = typeof
local function isInst(v)
    if realtype0(v) ~= "table" then return false end
    local ok, cn = pcall(function() return v.ClassName end)
    if not ok or realtype0(cn) ~= "string" then return false end
    local ok2, isa = pcall(function() return v.IsA end)
    return ok2 and realtype0(isa) == "function"
end

local realtype = realtype0
type = function(v)
    if isInst(v) then return "userdata" end
    if realtype0(v) == "table" then
        local mt = realgetmt(v)
        if realtype0(mt) == "table" and realtype0(mt.__typename) == "string" then return "userdata" end
    end
    if realtype0(v) == "vector" then return "userdata" end
    return realtype(v)
end

local realtypeof = realtypeof0
typeof = function(v)
    if isInst(v) then return "Instance" end
    if realtype0(v) == "table" then
        local mt = realgetmt(v)
        if realtype0(mt) == "table" and realtype0(mt.__typename) == "string" then return mt.__typename end
        if realtype0(rawget(v, "Keypoints")) == "table" then return "ColorSequence" end
    end
    local t = realtypeof(v)
    if t == "vector" then return "Vector3" end
    return t
end

local realtostring = tostring
tostring = function(v)
    if isInst(v) then
        local ok, n = pcall(function() return v.Name end)
        if ok and realtype0(n) == "string" then return n end
    end
    return realtostring(v)
end

pcall(function()
    if type(game) == "userdata" or type(game) == "table" then end
end)
local function ensureName(obj, n)
    local ok, cur = pcall(function() return obj.Name end)
    if ok and cur == nil then pcall(rawset, obj, "Name", n) end
end
pcall(function()
    ensureName(game, "Game")
    ensureName(workspace, "Workspace")
    for _, sn in ipairs({"Players", "Lighting", "RunService", "ReplicatedStorage", "StarterGui", "StarterPack", "SoundService", "UserInputService", "TweenService", "HttpService", "TeleportService", "Chat", "TextChatService", "ContentProvider", "MarketplaceService", "LocalizationService", "GuiService", "ContextActionService", "VRService", "PolicyService", "SocialService", "CollectionService", "PathfindingService", "PhysicsService", "Debris", "ServerScriptService", "ServerStorage", "StarterPlayer", "Workspace"}) do
        local ok2, s = pcall(function() return game:GetService(sn) end)
        if ok2 and s then ensureName(s, sn) end
    end
end)

local FAKEC = {}
local CNAME = {}
rawset(env, "__MOCK_FAKEC", FAKEC)
rawset(env, "__MOCK_CNAME", CNAME)
if type(getrenv) == "function" then FAKEC[getrenv] = true; CNAME[getrenv] = "getrenv" end
local function markFns(t, depth)
    if realtype0(t) ~= "table" or depth < 0 then return end
    for _, v in next, t do
        if realtype0(v) == "function" then
            FAKEC[v] = true
        elseif realtype0(v) == "table" and depth > 0 then
            markFns(v, depth - 1)
        end
    end
end
pcall(function() markFns(getgenv(), 1) end)
for _, pair in ipairs({
    {print, "print"}, {warn, "warn"}, {type, "type"}, {typeof, "typeof"}, {tostring, "tostring"},
    {tonumber, "tonumber"}, {getfenv, "getfenv"}, {setfenv, "setfenv"}, {getmetatable, "getmetatable"},
    {setmetatable, "setmetatable"}, {rawget, "rawget"}, {rawset, "rawset"}, {rawequal, "rawequal"},
    {rawlen, "rawlen"}, {pairs, "pairs"}, {ipairs, "ipairs"}, {next, "next"}, {select, "select"},
    {pcall, "pcall"}, {xpcall, "xpcall"}, {assert, "assert"}, {error, "error"}, {unpack, "unpack"},
}) do
    local f, name = pair[1], pair[2]
    if type(f) == "function" then FAKEC[f] = true; CNAME[f] = name end
end
for _, n in ipairs({"Vector3", "Vector2", "CFrame", "UDim", "UDim2", "Color3", "BrickColor", "Enum", "Random", "Instance", "task", "TweenInfo", "NumberSequence", "ColorSequence", "NumberRange", "Ray", "Region3", "Rect", "DateTime", "PhysicalProperties"}) do
    pcall(function() markFns((getfenv(0))[n], 2) end)
end

local realisc, realisl = iscclosure, islclosure
iscclosure = function(f)
    if realtype0(f) == "function" and FAKEC[f] then return true end
    return realisc(f)
end
islclosure = function(f)
    if realtype0(f) == "function" and FAKEC[f] then return false end
    return realisl(f)
end
is_c_closure = iscclosure
is_l_closure = islclosure
is_executor_closure = iscclosure
FAKEC[iscclosure] = true; CNAME[iscclosure] = "iscclosure"
FAKEC[islclosure] = true; CNAME[islclosure] = "islclosure"

pcall(function()
    markFns(game, 2)
    if workspace then markFns(workspace, 2) end
    for _, sn in ipairs({"Players", "Lighting", "RunService", "ReplicatedStorage", "StarterGui", "StarterPack", "SoundService", "UserInputService", "TweenService", "HttpService", "TeleportService", "Chat", "TextChatService", "ContentProvider", "MarketplaceService", "LocalizationService", "GuiService", "ContextActionService", "VRService", "PolicyService", "SocialService", "CollectionService", "PathfindingService", "PhysicsService", "Debris", "ServerScriptService", "ServerStorage", "StarterPlayer"}) do
        local ok, s = pcall(function() return game:GetService(sn) end)
        if ok and s then markFns(s, 2) end
    end
end)

pcall(function()
    rawset(game, "PlaceId", 6929018183)
    rawset(game, "GameId", 2650087335)
    rawset(game, "JobId", "29248e41-23b1-4ca4-8979-88624d9d742b")
    rawset(game, "CreatorId", 1919265455)
    rawset(game, "CreatorType", "User")
end)

local sigHost = rawget(_G, "__signal_factory")
if type(sigHost) ~= "function" then
    sigHost = function()
        local s = {}
        function s:Connect(fn) return { Disconnect = function() end, Connected = true } end
        function s:Once() return self:Connect() end
        function s:Wait() end
        return s
    end
end

pcall(function()
    if rawget(game, "Loaded") == nil then
        rawset(game, "Loaded", sigHost())
    end
    if rawget(game, "IsLoaded") == nil then
        rawset(game, "IsLoaded", function() return true end)
    end
end)

pcall(function()
    local s = Instance.new("LocalScript")
    rawset(s, "Name", "LocalScript")
    rawset(env, "script", s)
    rawset(G0, "script", s)
    if type(s.GetFullName) ~= "function" then
        rawset(s, "GetFullName", function() return "LocalScript" end)
    end
end)

local function nowSec() return VCLOCK.t end
pcall(function()
    if rawget(env, "time") == nil then rawset(env, "time", nowSec) end
    if rawget(env, "tick") == nil then rawset(env, "tick", function() return 1790000000 + VCLOCK.t end) end
    if rawget(env, "elapsedTime") == nil then rawset(env, "elapsedTime", nowSec) end
    if rawget(env, "gcinfo") == nil then rawset(env, "gcinfo", function() return 100 end) end
end)

local DELTA_KEYS = {"DELTA_VERSION_NUM","Delta","DeltaSignal","Drawing","Duration","LuaStateProxy","RakNet","Raknet","Regex","Signal","Stopwatch","WebSocket","_G","appendfile","base64","base64_decode","base64_encode","base64decode","base64encode","bit","cache","cansignalreplicate","checkcaller","checkclosure","checkparallel","clear_teleport_queue","cleardrawcache","clearqueue_on_teleport","clearqueueonteleport","clearteleportqueue","clonefunc","clonefunction","cloneref","clonereference","compareinstances","consoleclear","consolecreate","consoledestroy","consoleinput","consoleprint","consolesettitle","create_comm_channel","crypt","debug","decompile","deletefolder","delfile","delfolder","detour_function","detourfunction","dofile","dumpbytecode","dumpstring","filtergc","fireclickdetector","fireproximityprompt","firesignal","firetouchinterest","get_actors","get_callback_value","get_comm_channel","get_current_actor","get_deleted_actors","get_destroyed_actors","get_fps_cap","get_hidden_gui","get_hidden_properties","get_nil_instances","get_original_thread","get_properties","get_renderstepped_list","get_signal_cons","get_thread_context","get_thread_identity","getactors","getactorstates","getallactors","getallthreads","getbspval","getcallbackmember","getcallbackvalue","getcallingscript","getcallstack","getcbvalue","getconnectionfunction","getconnections","getconnectionthread","getconstant","getconstants","getcurrentactor","getcustomasset","getdeletedactors","getdestroyedactors","getexecutorname","getfenv","getfflag","getfpscap","getfunctionbytecode","getfunctionhash","getgamestate","getgc","getgenv","gethiddenproperties","gethiddenproperty","gethiddenprops","gethui","gethwid","getidentity","getinfo","getinstancecache","getinstances","getloadedmodules","getluastate","getmenv","getmousepos","getnamecallmethod","getnilinstances","getobjects","getpcd","getpcdprop","getproperties","getprops","getproto","getprotos","getproximitypromptduration","getrawmetatable","getreg","getrenderproperty","getrenderstepcallbacks","getrendersteppedlist","getrenv","getrunningscripts","getscriptbytecode","getscriptclosure","getscriptfromthread","getscriptfunction","getscripthash","getscripts","getscriptsthatrun","getscriptthread","getsenv","getsignalarguments","getsignalargumentsinfo","getsignalwhitelist","getsimulationradius","getstack","getthreadcontext","getthreadidentity","getupvalue","getupvalues","glooperror","hookfunc","hookfunction","hookmetamethod","hookproto","http","http_request","httpget","httppost","identifyexecutor","is_c_closure","is_delta_closure","is_executor_closure","is_function_hooked","is_l_closure","is_our_closure","iscclosure","isconnectionenabled","iscustomcclosure","isdeltafunction","isexecutorclosure","isexecutorthread","isfile","isfolder","isfunctionhooked","isgameactive","isgamescriptconnection","ishooked","islclosure","isluaconnection","isnetworkowner","isnewcclosure","isourclosure","isourthread","isparallel","isprotohooked","isrbxactive","isreadonly","isrenderobj","isscriptable","isvalidlevel","iswaitingconnection","iswindowactive","iswritable","keyclick","keypress","keyrelease","keytap","listfiles","loadfile","loadstring","lz4_compress","lz4_decompress","lz4compress","lz4decompress","make_readonly","make_writeable","makefolder","makereadonly","makewritable","messagebox","mouse1click","mouse1press","mouse1release","mouse2click","mouse2press","mouse2release","mousemoveabs","mousemoverel","mousescroll","newcclosure","newlclosure","oth","pibble","queue_on_teleport","queueonteleport","raknet","rconsoleclear","rconsolecreate","rconsoledestroy","rconsoleerr","rconsolehide","rconsoleinfo","rconsoleinput","rconsolename","rconsoleprint","rconsolesettitle","rconsoleshow","rconsolewarn","readbinarystring","readbinarystringpropertyvalue","readbspval","readfile","replaceclosure","replacefunc","replacefunction","replicatesignal","request","restoreclosure","restorefunc","restorefunction","restoreproto","rnet","run_on_actor","runonactor","server","set_clipboard","set_fps_cap","set_hidden_property","set_raw_metatable","set_rbx_clipboard","set_thread_context","set_thread_identity","setclipboard","setconnectionenabled","setconstant","setfflag","setfpscap","sethiddenprop","sethiddenproperty","setidentity","setnamecallmethod","setproximitypromptduration","setrawmetatable","setrbxclipboard","setreadonly","setrenderproperty","setscriptable","setsimulationradius","setstack","setstackhidden","setthreadcontext","setthreadidentity","setupvalue","shared","toclipboard","validlevel","websocket","writefile","zstd_compress","zstd_decompress","zstdcompress","zstddecompress"}

local function stubFn() return nil end
local GENVD = {}
for _, k in ipairs(DELTA_KEYS) do
    local v = nil
    local ok, got = pcall(function() return (getfenv(0))[k] end)
    if ok then v = got end
    if v == nil then v = stubFn end
    GENVD[k] = v
    if realtype0(v) == "function" then FAKEC[v] = true end
end

for _, k in ipairs({ "bit32", "buffer", "string", "table", "math", "os", "debug", "coroutine", "utf8", "type", "typeof", "tostring", "tonumber", "print", "warn", "error", "pcall", "xpcall", "assert", "pairs", "ipairs", "next", "select", "rawget", "rawset", "rawequal", "rawlen", "setmetatable", "getmetatable", "unpack", "require", "game", "workspace", "script" }) do
    if GENVD[k] == nil then GENVD[k] = env[k] end
end
local realGenv = getgenv

for k, v in pairs(env) do
    if rawget(GENVD, k) == nil then rawset(GENVD, k, v) end
end
rawset(GENVD, "__MOCK_LOADS", LOADED)
for k, v in pairs(GENVD) do
    if rawget(env, k) == nil then rawset(env, k, v) end
end
getgenv = realGenv
getmenv = getgenv
FAKEC[getgenv] = true; CNAME[getgenv] = "getgenv"
rawset(env, "getgenv", getgenv)
rawset(env, "getmenv", getgenv)
rawset(GENVD, "getgenv", getgenv)
rawset(GENVD, "getmenv", getgenv)
rawset(GENVD, "print", print)
rawset(GENVD, "warn", warn)

if type(__native_debug_info) == "function" then
    debug.info = __native_debug_info
    FAKEC[debug.info] = true
    CNAME[debug.info] = "info"
    for _, n in ipairs({"getinfo", "getupvalue", "setupvalue"}) do
        local f = rawget(debug, n)
        if type(f) == "function" then FAKEC[f] = true; CNAME[f] = n end
    end
else
    local realInfo = debug.info
    debug.info = function(x, opt, ...)
        if FAKEC[x] then
            if opt == "s" then return "[C]" end
            if opt == "l" then return -1 end
            if opt == "n" then return CNAME[x] or "" end
            if opt == "a" then return 0 end
        end
        return realInfo(x, opt, ...)
    end
end

local K311 = {"DELTA_VERSION_NUM","Delta","DeltaSignal","Drawing","Duration","LuaStateProxy","RakNet","Raknet","Regex","Signal","Stopwatch","WebSocket","_G","appendfile","base64","base64_decode","base64_encode","base64decode","base64encode","bit","cache","cansignalreplicate","checkcaller","checkclosure","checkparallel","clear_teleport_queue","cleardrawcache","clearqueue_on_teleport","clearqueueonteleport","clearteleportqueue","clonefunc","clonefunction","cloneref","clonereference","comparefunction","comparefunctions","compareinstances","consoleclear","consolecreate","consoledestroy","consoleinput","consoleprint","consolesettitle","create_comm_channel","createcommchannel","crypt","debug","decompile","deletefolder","delfile","delfolder","detour_function","detourfunction","dofile","dumpbytecode","dumpstring","filtergc","fireclickdetector","fireproximityprompt","firesignal","firetouchinterest","get_actor_threads","get_actors","get_callback_value","get_comm_channel","get_current_actor","get_deleted_actors","get_destroyed_actors","get_fps_cap","get_hidden_gui","get_hidden_properties","get_nil_instances","get_original_thread","get_properties","get_renderstepped_list","get_signal_cons","get_thread_context","get_thread_identity","getactors","getactorstates","getactorthreads","getallactors","getallthreads","getbspval","getcallbackmember","getcallbackvalue","getcallingscript","getcallstack","getcbvalue","getcommchannel","getconnectionfunction","getconnections","getconnectionthread","getconstant","getconstants","getcurrentactor","getcustomasset","getdeletedactors","getdestroyedactors","getexecutorname","getfenv","getfflag","getfilesize","getfpscap","getfunctionbytecode","getfunctionhash","getgamestate","getgc","getgenv","gethiddenproperties","gethiddenproperty","gethiddenprops","gethui","gethwid","getidentity","getinfo","getinstancecache","getinstances","getloadedmodules","getluastate","getmenv","getmetafield","getmodules","getmousepos","getnamecallmethod","getnilinstances","getobjects","getpcd","getpcdprop","getproperties","getprops","getproto","getprotos","getproximitypromptduration","getrawmetatable","getreg","getrenderproperty","getrenderstepcallbacks","getrendersteppedlist","getrenv","getrunningscripts","getscriptbytecode","getscriptclosure","getscriptfromthread","getscriptfunction","getscripthash","getscripts","getscriptsthatrun","getscriptthread","getsenv","getsignalarguments","getsignalargumentsinfo","getsignalwhitelist","getsimulationradius","getstack","gettenv","getthreadcontext","getthreadidentity","getupvalue","getupvalues","glooperror","hasmetafield","hasmetatable","hookfunc","hookfunction","hookmetamethod","hookproto","http","http_request","httpget","httppost","identifyexecutor","is_c_closure","is_delta_closure","is_executor_closure","is_function_hooked","is_l_closure","is_our_closure","iscclosure","isconnectionenabled","iscorescript","iscustomcclosure","isdeltafunction","isexecutorclosure","isexecutorthread","isfile","isfolder","isfunctionhooked","isgameactive","isgamescriptconnection","ishooked","islclosure","isluaconnection","isnetworkowner","isnewcclosure","isourclosure","isourthread","isparallel","isprotohooked","isrbxactive","isreadonly","isrenderobj","isscriptable","isvalidlevel","iswaitingconnection","iswindowactive","iswritable","keyclick","keypress","keyrelease","keytap","listfiles","loadfile","loadstring","lz4_compress","lz4_decompress","lz4compress","lz4decompress","make_readonly","make_writeable","makefolder","makereadonly","makewritable","makewriteable","messagebox","mouse1click","mouse1press","mouse1release","mouse2click","mouse2press","mouse2release","mousemoveabs","mousemoverel","mousescroll","movefile","newcclosure","newlclosure","oth","pibble","queue_on_teleport","queueonteleport","raknet","rconsoleclear","rconsolecreate","rconsoledestroy","rconsoleerr","rconsolehide","rconsoleinfo","rconsoleinput","rconsolename","rconsoleprint","rconsolesettitle","rconsoleshow","rconsolewarn","readbinarystring","readbinarystringpropertyvalue","readbspval","readfile","renamefile","replaceclosure","replacefunc","replacefunction","replicatesignal","request","restoreclosure","restorefunc","restorefunction","restoreproto","rnet","run_on_actor","runonactor","saveinstance","server","set_clipboard","set_fps_cap","set_hidden_property","set_raw_metatable","set_rbx_clipboard","set_thread_context","set_thread_identity","setclipboard","setconnectionenabled","setconstant","setfflag","setfpscap","sethiddenprop","sethiddenproperty","setidentity","setnamecallmethod","setproximitypromptduration","setrawmetatable","setrbxclipboard","setreadonly","setrenderproperty","setscriptable","setsimulationradius","setstack","setstackhidden","setthreadcontext","setthreadidentity","setupvalue","shared","toclipboard","validlevel","websocket","writecustomasset","writefile","zstd_compress","zstd_decompress","zstdcompress","zstddecompress"}
for _, k in ipairs(K311) do
    if GENVD[k] == nil then GENVD[k] = stubFn end
end
local OBJN = {"Drawing","Regex","Signal","Stopwatch","WebSocket","RakNet","Raknet","DeltaSignal","LuaStateProxy","Duration","Delta","cache","bit","crypt","base64","oth","pibble","rnet","server","http","_G","shared","debug"}
for _, k in ipairs(OBJN) do
    local v = GENVD[k]
    if realtype0(v) ~= "table" then GENVD[k] = {} end
end
GENVD.Drawing = { new = function() return {} end }
FAKEC[GENVD.Drawing.new] = true
GENVD.DELTA_VERSION_NUM = 74800
GENVD.identifyexecutor = function() return "Delta", "1.0.748.1526" end
FAKEC[GENVD.identifyexecutor] = true
pcall(function() identifyexecutor = GENVD.identifyexecutor end)

for _, n in ipairs(PENDING_LOCK) do
    pcall(lockTable, rawget(G0, n) or env[n], n)
end
local P2DFB = buffer.create(4)
local function p2df32(x)
  buffer.writef32(P2DFB, 0, x)
  return buffer.readf32(P2DFB, 0)
end

local function p2dResolve(u, W, H)
  return p2df32(p2df32(u[1] * W) + u[2]), p2df32(p2df32(u[3] * H) + u[4])
end

local function p2dCoeffs(s)
  local n = #s // 2
  local x0, y0 = s[1], s[2]
  local c = { n = n, x0 = x0, y0 = y0 }
  if n == 2 then
    c.c1x, c.c1y = p2df32(s[3] - x0), p2df32(s[4] - y0)
  elseif n == 3 then
    local x1, y1, x2, y2 = s[3], s[4], s[5], s[6]
    c.c1x, c.c1y = p2df32(p2df32(x1 - x0) * 2), p2df32(p2df32(y1 - y0) * 2)
    c.c2x, c.c2y = p2df32(p2df32(x0 - p2df32(x1 * 2)) + x2), p2df32(p2df32(y0 - p2df32(y1 * 2)) + y2)
  else
    local x1, y1, x2, y2, x3, y3 = s[3], s[4], s[5], s[6], s[7], s[8]
    c.c1x, c.c1y = p2df32(p2df32(x1 - x0) * 3), p2df32(p2df32(y1 - y0) * 3)
    c.c2x = p2df32(p2df32(p2df32(x0 - p2df32(x1 * 2)) + x2) * 3)
    c.c2y = p2df32(p2df32(p2df32(y0 - p2df32(y1 * 2)) + y2) * 3)
    c.c3x = p2df32(p2df32(p2df32(x3 - x0) + p2df32(x1 * 3)) - p2df32(x2 * 3))
    c.c3y = p2df32(p2df32(p2df32(y3 - y0) + p2df32(y1 * 3)) - p2df32(y2 * 3))
  end
  return c
end

local function p2dEval(c, u)
  if c.n == 2 then
    return p2df32(c.x0 + p2df32(c.c1x * u)), p2df32(c.y0 + p2df32(c.c1y * u))
  elseif c.n == 3 then
    return p2df32(c.x0 + p2df32(p2df32(c.c1x + p2df32(c.c2x * u)) * u)),
      p2df32(c.y0 + p2df32(p2df32(c.c1y + p2df32(c.c2y * u)) * u))
  end
  local ix, iy = p2df32(c.c2x + p2df32(c.c3x * u)), p2df32(c.c2y + p2df32(c.c3y * u))
  return p2df32(c.x0 + p2df32(p2df32(c.c1x + p2df32(ix * u)) * u)),
    p2df32(c.y0 + p2df32(p2df32(c.c1y + p2df32(iy * u)) * u))
end

local function p2dTangent(c, u)
  if c.n == 2 then return c.c1x, c.c1y end
  if c.n == 3 then
    local k = p2df32(u * 2)
    return p2df32(c.c1x + p2df32(c.c2x * k)), p2df32(c.c1y + p2df32(c.c2y * k))
  end
  local k = p2df32(3 * u)
  return p2df32(c.c1x + p2df32(u * p2df32(p2df32(c.c2x * 2) + p2df32(c.c3x * k)))),
    p2df32(c.c1y + p2df32(u * p2df32(p2df32(c.c2y * 2) + p2df32(c.c3y * k))))
end

local function p2dDist(ax, ay, bx, by)
  local dx, dy = p2df32(bx - ax), p2df32(by - ay)
  return p2df32(math.sqrt(p2df32(p2df32(dx * dx) + p2df32(dy * dy))))
end

local function p2dEval0(c, u)
  if c.n == 2 then
    return p2df32(c.c1x * u), p2df32(c.c1y * u)
  elseif c.n == 3 then
    return p2df32(p2df32(c.c1x + p2df32(c.c2x * u)) * u), p2df32(p2df32(c.c1y + p2df32(c.c2y * u)) * u)
  end
  local ix, iy = p2df32(c.c2x + p2df32(c.c3x * u)), p2df32(c.c2y + p2df32(c.c3y * u))
  return p2df32(p2df32(c.c1x + p2df32(ix * u)) * u), p2df32(p2df32(c.c1y + p2df32(iy * u)) * u)
end

local P2DTOL = p2df32(1e-5)

local function p2dSeglen(c)
  local function rec(t0, t1, x0, y0, x1, y1, depth)
    local tm = p2df32(p2df32(t0 + t1) * 0.5)
    local xm, ym = p2dEval0(c, tm)
    local a = p2dDist(x0, y0, x1, y1)
    local b = p2df32(p2dDist(x0, y0, xm, ym) + p2dDist(xm, ym, x1, y1))
    if depth >= 30 or p2df32(b - a) < P2DTOL then return b end
    return p2df32(rec(t0, tm, x0, y0, xm, ym, depth + 1) + rec(tm, t1, xm, ym, x1, y1, depth + 1))
  end
  local x0, y0 = p2dEval0(c, 0)
  local x1, y1 = p2dEval0(c, 1)
  return rec(0, 1, x0, y0, x1, y1, 0)
end

local P2DSIXTH = p2df32(1 / 6)

local function p2dArcU(c, s)
  local d2x, d2y = p2df32(c.c2x * 2), p2df32(c.c2y * 2)
  local d3x, d3y
  if c.n == 4 then d3x, d3y = p2df32(c.c3x * 3), p2df32(c.c3y * 3) end
  local function inv(u)
    local dx, dy
    if c.n == 3 then
      dx, dy = p2df32(c.c1x + p2df32(d2x * u)), p2df32(c.c1y + p2df32(d2y * u))
    else
      dx = p2df32(c.c1x + p2df32(u * p2df32(d2x + p2df32(u * d3x))))
      dy = p2df32(c.c1y + p2df32(u * p2df32(d2y + p2df32(u * d3y))))
    end
    return math.sqrt(p2df32(p2df32(dx * dx) + p2df32(dy * dy)))
  end
  local h = p2df32(s / 32)
  local u = 0
  for _ = 1, 32 do
    local k1 = p2df32(h / p2df32(inv(u)))
    local k2 = p2df32(h / p2df32(inv(p2df32(u + p2df32(k1 * 0.5)))))
    local k3 = p2df32(h / p2df32(inv(p2df32(u + p2df32(k2 * 0.5)))))
    local k4 = p2df32(h / p2df32(inv(p2df32(u + k3))))
    u = p2df32(u + p2df32(p2df32(p2df32(k1 + p2df32(2 * p2df32(k2 + k3))) + k4) * P2DSIXTH))
  end
  return u
end

local function p2dSegments(cps, W, H)
  local pts = {}
  for i, cp in ipairs(cps) do
    local px, py = p2dResolve(cp[1], W, H)
    local lx, ly = p2dResolve(cp[2], W, H)
    local rx, ry = p2dResolve(cp[3], W, H)
    pts[i] = { px, py, lx, ly, rx, ry }
  end
  local segs = {}
  for i = 1, #pts - 1 do
    local a, b = pts[i], pts[i + 1]
    local s = { a[1], a[2] }
    if a[5] ~= 0 or a[6] ~= 0 then
      table.insert(s, p2df32(a[1] + a[5])); table.insert(s, p2df32(a[2] + a[6]))
    end
    if b[3] ~= 0 or b[4] ~= 0 then
      table.insert(s, p2df32(b[1] + b[3])); table.insert(s, p2df32(b[2] + b[4]))
    end
    table.insert(s, b[1]); table.insert(s, b[2])
    segs[i] = p2dCoeffs(s)
  end
  return segs
end

local function p2dLength(segs)
  local t = 0
  for _, c in ipairs(segs) do
    c.len = c.len or p2dSeglen(c)
    t = p2df32(t + c.len)
  end
  return t
end

local function p2dLocate(segs, t)
  t = p2df32(t)
  if t < 0 then t = 0 elseif t > 1 then t = 1 end
  local n = #segs
  local x = p2df32(t * n)
  local k = math.min(math.floor(x), n - 1)
  return segs[k + 1], p2df32(x - k)
end

local function p2dLocateArc(segs, t)
  t = p2df32(t)
  if t < 0 then t = 0 elseif t > 1 then t = 1 end
  local L = p2dLength(segs)
  local s = p2df32(t * L)
  for _, c in ipairs(segs) do
    if s <= c.len then
      if c.n == 2 then return c, p2df32(s / c.len) end
      return c, p2dArcU(c, s)
    end
    s = p2df32(s - c.len)
  end
  return segs[1], 0
end

local U2MT = {}
U2MT.__typename = "UDim2"
U2MT.__index = function(self, k)
  if k == "X" then return { Scale = self[1], Offset = self[2] } end
  if k == "Y" then return { Scale = self[3], Offset = self[4] } end
  if k == "Width" then return { Scale = self[1], Offset = self[2] } end
  if k == "Height" then return { Scale = self[3], Offset = self[4] } end
  return rawget(self, k)
end
U2MT.__tostring = function(self)
  return "{"
    .. string.format("%.17g", self[1]) .. ", " .. string.format("%.17g", self[2]) .. "}, {"
    .. string.format("%.17g", self[3]) .. ", " .. string.format("%.17g", self[4]) .. "}"
end
local function u2new(a, b, c, d)
  return setmetatable({ tonumber(a) or 0, tonumber(b) or 0, tonumber(c) or 0, tonumber(d) or 0 }, U2MT)
end
UDim2 = {
  new = u2new,
  fromScale = function(x, y) return u2new(x, 0, y, 0) end,
  fromOffset = function(x, y) return u2new(0, x, 0, y) end,
}

local CP = {
  Position = u2new(0, 0, 0, 0),
  LeftTangent = u2new(0, 0, 0, 0),
  RightTangent = u2new(0, 0, 0, 0),
}
local CPMT = {}
CPMT.__typename = "Path2DControlPoint"
CPMT.__tostring = function() return "Path2DControlPoint" end
CPMT.__index = function(self, k) return rawget(self, k) end
Path2DControlPoint = {
  new = function(pos, left, right)
    return setmetatable({
      Position = pos or CP.Position,
      LeftTangent = left or CP.LeftTangent,
      RightTangent = right or CP.RightTangent,
    }, CPMT)
  end,
}

local function p2dFrameWH(path)
  local parent = rawget(path, "Parent")
  local sz = parent and rawget(parent, "Size")
  if type(sz) ~= "table" then return nil end
  if sz[1] ~= 0 or sz[3] ~= 0 then return nil end
  return sz[2], sz[4]
end

local function p2dCpsOf(path)
  local points = rawget(path, "_p2dPoints")
  if type(points) ~= "table" then return nil end
  local cps = {}
  for i, cp in ipairs(points) do
    local p, l, r = rawget(cp, "Position"), rawget(cp, "LeftTangent"), rawget(cp, "RightTangent")
    if type(p) ~= "table" then return nil end
    cps[i] = { p, l or CP.LeftTangent, r or CP.RightTangent }
  end
  return cps
end

local function p2dState(path)
  local cps = p2dCpsOf(path)
  if not cps then error("Attempting to use Path2D with invalid control points", 2) end
  local W, H = p2dFrameWH(path)
  if not W then error("Attempting to use Path2D with invalid parent", 2) end
  local segs = p2dSegments(cps, W, H)
  p2dLength(segs)
  return segs, W, H
end

local function p2dAttr()
  local handlers = {}
  local sig = {}
  sig.Connect = function(_, fn)
    local c = { connected = true, fn = fn }
    table.insert(handlers, c)
    return { Disconnect = function() c.connected = false end, Connected = true }
  end
  sig.Once = function(_, fn)
    local con
    con = sig:Connect(function(...) con.Disconnect(); fn(...) end)
    return con
  end
  sig.Wait = function() end
  return sig
end

local function p2dAuto(obj)
  if obj == nil then return obj end
  local mt = getmetatable(obj)
  local newmt = {}
  if type(mt) == "table" then
    for k, v in pairs(mt) do newmt[k] = v end
  end
  local oldidx = type(mt) == "table" and mt.__index or nil
  newmt.__index = function(self, k)
    if oldidx then
      local v = oldidx(self, k)
      if v ~= nil then return v end
    end
    local sig = p2dAttr()
    rawset(self, k, sig)
    return sig
  end
  setmetatable(obj, newmt)
  return obj
end

local OldInstanceNew = Instance.new
Instance.new = function(cls, parent)
  local inst = OldInstanceNew(cls, parent)
  inst.AttributeChanged = p2dAttr()
  p2dAuto(inst)
  if cls == "Path2D" then
    inst._p2dPoints = {}
    inst.ControlPointCount = 0
    inst.SetControlPoints = function(self, points)
      self._p2dPoints = points or {}
      self.ControlPointCount = #self._p2dPoints
      return nil
    end
    inst.GetControlPoints = function(self)
      local out = {}
      for i, v in ipairs(self._p2dPoints) do out[i] = v end
      return out
    end
    inst.GetMaxControlPoints = function() return 100 end
    inst.GetLength = function(self)
      local segs = p2dState(self)
      return p2dLength(segs)
    end
    inst.GetPositionOnCurve = function(self, t)
      local segs, W, H = p2dState(self)
      local c, u = p2dLocate(segs, t)
      local x, y = p2dEval(c, u)
      return Vector2.new(x, y)
    end
    inst.GetTangentOnCurve = function(self, t)
      local segs = p2dState(self)
      local c, u = p2dLocate(segs, t)
      local x, y = p2dTangent(c, u)
      return Vector2.new(x, y)
    end
    inst.GetPositionOnCurveArcLength = function(self, t)
      local segs, W, H = p2dState(self)
      local c, u = p2dLocateArc(segs, t)
      local x, y = p2dEval(c, u)
      return Vector2.new(x, y)
    end
    inst.GetTangentOnCurveArcLength = function(self, t)
      local segs = p2dState(self)
      local c, u = p2dLocateArc(segs, t)
      local x, y = p2dTangent(c, u)
      return Vector2.new(x, y)
    end
  end
  return inst
end

if game ~= nil then
  game.AttributeChanged = game.AttributeChanged or p2dAttr()
  local oldGetService = game.GetService
  game.GetService = function(self, name)
    local svc = oldGetService(self, name)
    if svc ~= nil and rawget(svc, "AttributeChanged") == nil then
      svc.AttributeChanged = p2dAttr()
    end
    return svc
  end
end
if workspace ~= nil then
  workspace.AttributeChanged = workspace.AttributeChanged or p2dAttr()
end

local C3MT = {}
C3MT.__typename = "Color3"
C3MT.__index = function(self, k)
  if k == "R" then return self[1] end
  if k == "G" then return self[2] end
  if k == "B" then return self[3] end
  if k == "Lerp" then
    return function(a, b, t)
      t = tonumber(t) or 0
      return setmetatable({ a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t, a[3] + (b[3] - a[3]) * t }, C3MT)
    end
  end
  return nil
end
C3MT.__tostring = function(self)
  return string.format("%.17g, %.17g, %.17g", self[1], self[2], self[3])
end
C3MT.__eq = function(a, b)
  return a[1] == b[1] and a[2] == b[2] and a[3] == b[3]
end
local function c3clamp(v)
  v = tonumber(v) or 0
  if v < 0 then return 0 elseif v > 1 then return 1 end
  return v
end
local function c3new(r, g, b)
  return setmetatable({ c3clamp(r), c3clamp(g), c3clamp(b) }, C3MT)
end
Color3 = {
  new = c3new,
  fromRGB = function(r, g, b) return c3new((tonumber(r) or 0) / 255, (tonumber(g) or 0) / 255, (tonumber(b) or 0) / 255) end,
  fromHSV = function(h, s, v) return c3new(h, s, v) end,
  fromHex = function() return c3new(0, 0, 0) end,
  toHSV = function(self) return self[1], self[2], self[3] end,
}

local function p2dStub(name)
  local o = { Name = name or "Stub", ClassName = "Instance", Parent = nil }
  o.WaitForChild = function(self, n) return p2dStub(n) end
  o.FindFirstChild = function(self, n) return p2dStub(n) end
  o.FindFirstChildOfClass = function(self, n) return p2dStub(n) end
  o.FindFirstAncestor = function() return nil end
  o.WaitForChildOfClass = function(self, n) return p2dStub(n) end
  o.GetChildren = function() return {} end
  o.GetDescendants = function() return {} end
  o.Destroy = function() end
  o.ClearAllChildren = function() end
  o.IsA = function(_, c) return c == "Instance" end
  o.GetAttributeChangedSignal = function() return p2dAttr() end
  o.GetPropertyChangedSignal = function() return p2dAttr() end
  return setmetatable(o, {
    __index = function(self, k)
      local v = p2dStub(tostring(k))
      rawset(self, k, v)
      return v
    end,
    __call = function(self, ...)
      return p2dStub("Call")
    end,
  })
end

if players ~= nil then
  if rawget(players, "LocalPlayer") == nil then
    players.LocalPlayer = p2dStub("LocalPlayer")
  end
  if rawget(players, "PlayerAdded") == nil then players.PlayerAdded = p2dAttr() end
  if rawget(players, "PlayerRemoving") == nil then players.PlayerRemoving = p2dAttr() end
end

local function p2dDecorate(o)
  if o == nil then return o end
  if getmetatable(o) == nil then p2dAuto(o) end
  if rawget(o, "WaitForChild") == nil then o.WaitForChild = function(self, n) return p2dStub(n) end end
  if rawget(o, "FindFirstChild") == nil then o.FindFirstChild = function(self, n) return p2dStub(n) end end
  if rawget(o, "FindFirstChildOfClass") == nil then o.FindFirstChildOfClass = function(self, n) return p2dStub(n) end end
  if rawget(o, "FindFirstAncestor") == nil then o.FindFirstAncestor = function() return nil end end
  if rawget(o, "GetChildren") == nil then o.GetChildren = function() return {} end end
  if rawget(o, "GetDescendants") == nil then o.GetDescendants = function() return {} end end
  if rawget(o, "Destroy") == nil then o.Destroy = function() end end
  if rawget(o, "ClearAllChildren") == nil then o.ClearAllChildren = function() end end
  if rawget(o, "IsA") == nil then o.IsA = function(_, c) return c == "Instance" or c == o.ClassName end end
  if rawget(o, "GetAttributeChangedSignal") == nil then o.GetAttributeChangedSignal = function() return p2dAttr() end end
  if rawget(o, "GetPropertyChangedSignal") == nil then o.GetPropertyChangedSignal = function() return p2dAttr() end end
  if rawget(o, "AttributeChanged") == nil then o.AttributeChanged = p2dAttr() end
  return o
end

if game ~= nil then
  p2dDecorate(game)
  local gsvc = game.GetService
  game.GetService = function(self, name)
    return p2dDecorate(gsvc(self, name))
  end
end
if workspace ~= nil then p2dDecorate(workspace) end
if players ~= nil then p2dDecorate(players) end

local function p2dHash32(s)
  local h = 2166136261 % 4294967291
  for i = 1, #s do
    h = (h * 131 + string.byte(s, i)) % 4294967291
  end
  return h
end
local p2dHwidBase = "MOCK-HOST|" .. tostring(game and game.PlaceId or 0) .. "|" .. tostring(game and game.JobId or "")
gethwid = function()
  local a = p2dHash32(p2dHwidBase)
  local b = p2dHash32(p2dHwidBase .. "|salt")
  return string.format("%08x%08x", a, b)
end

do
  local function enumNS(name)
    return setmetatable({}, { __index = function(t, k)
      local v = setmetatable({ Name = k, Value = 0, EnumType = name }, {
        __tostring = function(self) return "Enum." .. tostring(self.EnumType) .. "." .. tostring(self.Name) end,
      })
      rawset(t, k, v)
      return v
    end })
  end
  Enum = setmetatable({}, { __index = function(t, k)
    local ns = enumNS(k)
    rawset(t, k, ns)
    return ns
  end })
end

UDim = setmetatable({
  new = function(scale, offset)
    return setmetatable({ Scale = scale or 0, Offset = offset or 0 }, {
      __tostring = function(self) return "UDim(" .. tostring(self.Scale) .. ", " .. tostring(self.Offset) .. ")" end,
    })
  end,
}, { __index = function(t, k) return rawget(t, k) end })

do
  local P = game:GetService("Players")
  P.GetPlayers = function(self)
    local lp = self.LocalPlayer or P.LocalPlayer
    local out = {}
    if lp then out[1] = lp end
    return out
  end
  P.GetPlayerFromCharacter = function() return nil end
end

-- full client environment
if not getgenv().__CORE_ENV_READY then
local CAP = {
  t0 = os.clock(), virtual = VCLOCK.t,
  logs = {}, instances = {}, remotes = {}, tasks = {}, ui = {}, errors = {},
  globals = {}, touched = {}, stats = {instances = 0, remotes = 0, tasks = 0, errors = 0},
}
getgenv().__CAP = CAP
CAP.clicks = {}
CAP.genvBefore = {}
for k, v in pairs(getgenv()) do CAP.genvBefore[k] = v end
CAP.t0 = os.clock()

local function slog(fmt, ...)
  local s = string.format(fmt, ...)
  CAP.logs[#CAP.logs + 1] = s
  return s
end

local function mockPathOf(s)
  local parts = {}
  local x = s
  while x do
    table.insert(parts, 1, tostring(rawget(x, "Name") or "?"))
    x = rawget(x, "Parent")
  end
  return table.concat(parts, ".")
end

local function pack(...) return table.pack(...) end
local function argstr(args)
  local out = {}
  for i = 1, (args.n or #args) do
    local v = args[i]
    if type(v) == "table" and v.Name ~= nil and v.ClassName ~= nil then
      out[#out + 1] = tostring(v.Name)
    elseif type(v) == "table" then
      out[#out + 1] = "table"
    else
      out[#out + 1] = tostring(v)
    end
  end
  return table.concat(out, ", ")
end
local function safeInfo(f)
  local ok, a, b, c = pcall(debug.info, f, "sln")
  if ok then return a, b, c end
  return "?", 0, "?"
end

local Signal = {}
Signal.__index = Signal
function Signal.new(name, owner)
  return setmetatable({ name = name, owner = owner, handlers = {} }, Signal)
end
function Signal:Connect(fn)
  local c = { fn = fn, connected = true, name = self.name, owner = self.owner }
  table.insert(self.handlers, c)
  CAP.connections = CAP.connections or {}
  CAP.connections[#CAP.connections + 1] = c
  return { Disconnect = function() c.connected = false end, Connected = true }
end
function Signal:Once(fn)
  local c
  c = self:Connect(function(...) c:Disconnect(); if fn then fn(...) end end)
  return c
end
function Signal:Wait()
  return nil
end
function Signal:Fire(...)
  local list = {}
  for i = 1, #self.handlers do list[i] = self.handlers[i] end
  for i = 1, #list do
    local c = list[i]
    if c.connected then
      local ok, err = pcall(c.fn, ...)
      if not ok then
        CAP.stats.errors = CAP.stats.errors + 1
        CAP.errors[#CAP.errors + 1] = string.format("%s/%s: %s", tostring(self.owner and self.owner.Name), self.name, tostring(err))
      end
    end
  end
end

local IMT = {}
IMT.__typename = "Instance"
IMT.__tostring = function(self) return self.Name or self.ClassName or "Instance" end
local adaptiveCreate
local function adaptiveClassName(n)
  local l = string.lower(tostring(n or ""))
  if string.find(l, "event", 1, true) or string.find(l, "remote", 1, true) then
    if string.find(l, "function", 1, true) or string.find(l, "invoke", 1, true) then
      return "RemoteFunction"
    end
    return "RemoteEvent"
  end
  if string.find(l, "module", 1, true) or l == "library" or string.find(l, "punch", 1, true) or string.find(l, "ability", 1, true) then
    return "ModuleScript"
  end
  if string.find(l, "gui", 1, true) or string.find(l, "screen", 1, true) then
    return "ScreenGui"
  end
  if l == "health" or l == "strength" or l == "durability" or string.find(l, "value", 1, true) then
    return "NumberValue"
  end
  return "Folder"
end

IMT.__index = function(self, k)
  local raw = rawget(self, k)
  if raw ~= nil then return raw end
  for _, c in ipairs(self._children or {}) do
    if c.Name == k then return c end
  end
  if k == "IsA" then
    return function(s, c)
      if c == "Instance" then return true end
      local cn = rawget(s, "ClassName")
      if c == cn then return true end
      if cn == "Part" and (c == "BasePart" or c == "Model") then return c == "BasePart" end
      if cn == "Model" and c == "Model" then return true end
      return false
    end
  end
  if k == "GetChildren" then return function(s) local o = {} for i, v in ipairs(s._children) do o[i] = v end return o end end
  if k == "GetDescendants" then
    return function(s)
      local out = {}
      local function walk(x)
        for _, c in ipairs(x._children) do out[#out + 1] = c; walk(c) end
      end
      walk(s); return out
    end
  end
  if k == "FindFirstChild" then
    return function(s, n, rec)
      for _, c in ipairs(s._children) do if c.Name == n then return c end end
      if rec then
        for _, c in ipairs(s._children) do local f = c:FindFirstChild(n, true); if f then return f end end
      end
      local f = adaptiveCreate(s, n, rec)
      if f then return f end
      slog("FindFirstChild.miss %s.%s", mockPathOf(s), tostring(n))
      return nil
    end
  end
  if k == "FindFirstChildOfClass" then
    return function(s, c)
      for _, x in ipairs(s._children) do if x.ClassName == c then return x end end
      return nil
    end
  end
  if k == "WaitForChild" then
    return function(s, n)
      local f = s:FindFirstChild(n)
      if f then return f end
      slog("WaitForChild.miss %s.%s", tostring(s.Name), tostring(n))
      return nil
    end
  end
  if k == "FindFirstAncestor" then return function() return rawget(self, "Parent") end end
  if k == "GetAttribute" then return function(s, n) return (s._attrs or {})[n] end end
  if k == "SetAttribute" then return function(s, n, v) s._attrs = s._attrs or {}; s._attrs[n] = v end end
  if k == "GetAttributes" then return function(s) local o = {} for k, v in pairs(s._attrs or {}) do o[k] = v end return o end end
  if k == "Destroy" then
    return function(s)
      s._destroyed = true
      if s.Parent then s.Parent = nil end
    end
  end
  if k == "ClearAllChildren" then return function(s) for _, c in ipairs({table.unpack(s._children)}) do c.Parent = nil end end end
  if k == "Clone" then return function(s) return Instance.new(s.ClassName, s.Parent) end end
  if k == "_signal" then
    return function(s, n)
      s._signals = s._signals or {}
      local sig = s._signals[n]
      if not sig then sig = Signal.new(n, s); s._signals[n] = sig end
      return sig
    end
  end
  if k == "GetPropertyChangedSignal" or k == "GetAttributeChangedSignal" then
    return function(s, n) return s:_signal("Changed") end
  end
  if k == "GetPivot" then return function(s) return CFrame.new((s.Position or Vector3.new(0, 0, 0))) end end
  if k == "SetPrimaryPartCFrame" then return function(s, cf) s.PrimaryPartCFrame = cf end end
  if k == "GetFullName" then return function(s) return tostring(s.Name) end end
  if k == "JumpTo" then return function(s, page) s.CurrentPage = page end end
  if k == "GetRelativeCFrame" then return function() return CFrame.new() end end
  if k == "GetBoundingBox" then return function() return Vector3.new(1,1,1), CFrame.new() end end
  if k == "GetExtentsSize" then return function() return Vector3.new(1,1,1) end end
  if k == "MoveTo" then return function(s, p) s.Position = p end end
  if k == "PivotTo" then return function(s, cf) s.PrimaryPartCFrame = cf end end
  if k == "GetScale" then return function() return 1, 1, 1 end end

  local defaults = {
    Text = "", Visible = true, Enabled = true, BackgroundTransparency = 0,
    TextTransparency = 0, AutoButtonColor = true, ClipsDescendants = false,
    Active = false, Interactable = true, Health = 100, MaxHealth = 100,
    CanTouch = true, CanCollide = true, CanQuery = true, Massless = false,
    CastShadow = true, Anchored = false, Transparency = 0, Value = 0,
    Color = Color3.fromRGB(163, 162, 165),
    BrickColor = BrickColor.new("Medium stone grey"),
    Material = Enum.Material.Plastic,
    PlaceholderText = "", ClearTextOnFocus = false, TextWrapped = false,
    RichText = false, ZIndex = 1, DisplayOrder = 0, ResetOnSpawn = true,
    Gravity = 196.2, CameraType = Enum.CameraType.Custom,
    AssemblyLinearVelocity = Vector3.zero, AssemblyAngularVelocity = Vector3.zero,
    AbsolutePosition = Vector2.new(0, 0), AbsoluteSize = Vector2.new(1, 1),
    Size = UDim2.new(0, 0, 0, 0), Position = UDim2.new(0, 0, 0, 0),
    CFrame = CFrame.new(), PrimaryPartCFrame = CFrame.new(),
  }
  local cn = rawget(self, "ClassName")
  if cn == "Part" or cn == "MeshPart" or cn == "WedgePart" or cn == "CornerWedgePart" or cn == "TrussPart" or cn == "SpawnLocation" or cn == "Seat" then
    if k == "Size" then return Vector3.new(4, 1.2, 2) end
    if k == "Position" or k == "Velocity" or k == "AssemblyLinearVelocity" or k == "AssemblyAngularVelocity" or k == "RotVelocity" then
      return Vector3.zero
    end
  end
  if defaults[k] ~= nil then return defaults[k] end

  if k == "MouseButton1Click" or k == "MouseButton2Click" or k == "MouseEnter" or k == "MouseLeave"
     or k == "InputBegan" or k == "InputChanged" or k == "InputEnded" or k == "FocusLost" or k == "Focused"
     or k == "CharacterAdded" or k == "CharacterRemoving" or k == "Idled" or k == "PlayerAdded"
     or k == "PlayerRemoving" or k == "DescendantAdded" or k == "DescendantRemoving" or k == "ChildAdded"
     or k == "ChildRemoved" or k == "Changed" or k == "AttributeChanged" or k == "Heartbeat"
     or k == "RenderStepped" or k == "Stepped" or k == "OnClientEvent" or k == "OnServerEvent"
     or k == "Activated" or k == "Triggered" or k == "MouseWheelForward" or k == "MouseWheelBackward" or k == "JumpRequest" then
    return self:_signal(k)
  end
  return nil
end
local function mockGethuiName()
  local t = {}
  for i = 1, 16 do
    local b = math.random(1, 31)
    if math.random(0, 1) == 1 then b = math.random(128, 255) end
    t[i] = string.char(b)
  end
  return table.concat(t)
end
function IMT.__newindex(self, k, v)
  if k == "Parent" then
    local old = rawget(self, "Parent")
    if old == v then return end
    if old then
      for i = #old._children, 1, -1 do if old._children[i] == self then table.remove(old._children, i) end end
    end
    rawset(self, "Parent", v)
    if v then
      v._children = v._children or {}
      table.insert(v._children, self)
      if rawget(v, "__gethui") then
        rawset(self, "Name", mockGethuiName())
      end
    end
    return
  end
  rawset(self, k, v)
end
function IMT:_signal(name)
  self._signals = self._signals or {}
  local s = self._signals[name]
  if not s then s = Signal.new(name, self); self._signals[name] = s end
  return s
end

local function newInstance(cls, parent)
  local o = setmetatable({
    ClassName = cls, Name = cls, Parent = nil, _children = {}, _attrs = {}, _signals = {},
  }, IMT)
  if cls == "TextButton" or cls == "TextLabel" or cls == "TextBox" then
    o.Text = ""
    o.Visible = true
  end
  if cls == "Player" then o.UserId = 0; o.MembershipType = Enum.MembershipType.None end
  if cls == "Players" then
    o.LocalPlayer = nil
    o.GetPlayers = function(self) return self._players or {} end
    o.GetPlayerFromCharacter = function(self, c) for _, p in ipairs(self._players or {}) do if p.Character == c then return p end end end
  end
  if cls == "BindableEvent" then
    o.Event = o:_signal("Event")
    o.Fire = function(self, ...)
      if self.Event then self.Event:Fire(...) end
    end
  end
  if cls == "BindableFunction" then
    o.Invoke = function(_, ...) return nil end
  end
  if cls == "RemoteEvent" then
    o.FireServer = function(self, ...)
      CAP.stats.remotes = CAP.stats.remotes + 1
      local args = pack(...)
      local tb = debug.traceback("", 2)
      local src, ln = tb:match("(%S+):(%d+)")
      local line = tonumber(ln) or 0
      local entry = { name = self.Name, method = "FireServer", args = args, line = line, source = src, t = VCLOCK.t }
      CAP.remotes[#CAP.remotes + 1] = entry
      slog("REMOTE %s:FireServer(%s) @line %s", tostring(self.Name), argstr(args), tostring(line))
      if self.Name == "muscleEvent" and args[1] == "punch" then
        local boss = workspace and workspace:FindFirstChild("Events") and workspace.Events:FindFirstChild("BossArena")
        if boss then
          for _, bn in ipairs({ "Boss1", "Boss2", "Boss3", "Boss4", "Boss5", "BossRainbow" }) do
            local b = boss:FindFirstChild(bn)
            if b then
              local st = b:FindFirstChild("stats"); local hp = st and st:FindFirstChild("Health")
              if hp then hp.Value = math.max(0, (hp.Value or 0) - 2); if hp.Value <= 0 then b:SetAttribute("Dead", true) end end
            end
          end
        end
      end
    end
    o.FireClient = function(self, ...) end
    o.OnClientEvent = o:_signal("OnClientEvent")
  end
  if cls == "RemoteFunction" then
    o.InvokeServer = function(self, ...)
      CAP.stats.remotes = CAP.stats.remotes + 1
      local args = pack(...)
      local tb = debug.traceback("", 2)
      local src, ln = tb:match("(%S+):(%d+)")
      local line = tonumber(ln) or 0
      local entry = { name = self.Name, method = "InvokeServer", args = args, line = line, source = src, t = VCLOCK.t }
      CAP.remotes[#CAP.remotes + 1] = entry
      slog("REMOTE %s:InvokeServer(%s) @line %s", tostring(self.Name), argstr(args), tostring(line))
      if self.Name == "rebirthRemote" and args[1] == "rebirthRequest" then
        local ls = localplayer and localplayer:FindFirstChild("leaderstats")
        local r = ls and ls:FindFirstChild("Rebirths")
        if r then r.Value = (r.Value or 0) + 1 end
        return true, "ok"
      end
      return true
    end
    o.OnClientInvoke = nil
  end
  if cls == "Humanoid" then
    o.EquipTool = function(self, tool) if tool then tool.Parent = self.Parent end end
    o.UnequipTools = function(self) end
    o.LoadAnimation = function(self, a) return { Stop = function() end, Play = function() end } end
  end
  if cls == "Animator" then
    o.LoadAnimation = function(self, a) return { Stop = function() end, Play = function() end } end
  end
  if cls == "TweenService" then end
  if cls == "Path2D" then
    rawset(o, "_p2dPoints", {})
    rawset(o, "ControlPointCount", 0)
    rawset(o, "SetControlPoints", function(self, points)
      rawset(self, "_p2dPoints", points or {})
      rawset(self, "ControlPointCount", points and #points or 0)
      return nil
    end)
    rawset(o, "GetControlPoints", function(self)
      local out = {}
      local points = rawget(self, "_p2dPoints") or {}
      for i, v in ipairs(points) do out[i] = v end
      return out
    end)
    rawset(o, "GetMaxControlPoints", function() return 100 end)
    rawset(o, "GetLength", function(self)
      local segs = p2dState(self)
      return p2dLength(segs)
    end)
    rawset(o, "GetPositionOnCurve", function(self, t)
      local segs = p2dState(self)
      local c, u = p2dLocate(segs, t)
      local x, y = p2dEval(c, u)
      return Vector2.new(x, y)
    end)
    rawset(o, "GetTangentOnCurve", function(self, t)
      local segs = p2dState(self)
      local c, u = p2dLocate(segs, t)
      local x, y = p2dTangent(c, u)
      return Vector2.new(x, y)
    end)
    rawset(o, "GetPositionOnCurveArcLength", function(self, t)
      local segs, W, H = p2dState(self)
      local c, u = p2dLocateArc(segs, t)
      local x, y = p2dEval(c, u)
      return Vector2.new(x, y)
    end)
    rawset(o, "GetTangentOnCurveArcLength", function(self, t)
      local segs = p2dState(self)
      local c, u = p2dLocateArc(segs, t)
      local x, y = p2dTangent(c, u)
      return Vector2.new(x, y)
    end)
  end
  if parent then
    o.Parent = parent
    if rawget(parent, "__adaptive") == true or rawget(parent, "__gethui") == true then
      rawset(o, "__adaptive", true)
    end
  end
  CAP.instances[#CAP.instances + 1] = o
  CAP.stats.instances = CAP.stats.instances + 1
  return o
end
adaptiveCreate = function(s, n, rec)
  if rec or type(n) ~= "string" then return nil end
  local sp = mockPathOf(s)
  if rawget(s, "__adaptive") ~= true and rawget(s, "__gethui") ~= true and not string.find(sp, "Filesystem", 1, true) then return nil end
  local cls = adaptiveClassName(n)
  local o = newInstance(cls)
  o.Name = n
  rawset(o, "__adaptive", true)
  if cls == "ModuleScript" then o.Source = "return {}" end
  o.Parent = s
  slog("ADAPTIVE_PATH %s.%s [%s]", mockPathOf(s), n, cls)
  return o
end
rawset(Instance, "new", newInstance)

local cf0 = CFrame.new()
local cfmt = getmetatable(cf0)
if cfmt then
  rawset(cfmt, "__mul", function(a, b) return a end)
  rawset(cfmt, "__add", function(a, b) return a end)
end
rawset(CFrame, "fromEulerAnglesYXZ", CFrame.new)
rawset(CFrame, "fromEulerAnglesXYZ", CFrame.new)

local SVC = {}
local function service(cls, name)
  local s = newInstance(cls, nil)
  s.Name = name
  SVC[name] = s
  return s
end
local SERVICE_NAMES = {
    "AccountService", "AchievementService", "ActivityHistoryEventService", "AdService", "AnalyticsService", "AnimatedImageService", "AnimationClipProvider", "AnimationFromVideoCreatorService",
    "AnimationFromVideoCreatorStudioService", "AnnotationsService", "AppAgeSignalsService", "AppLifecycleObserverService", "AppRatingPromptService", "AppStorageService", "AppUpdateService", "AssetCounterService",
    "AssetDeliveryProxy", "AssetImportService", "AssetManagerService", "AssetQualityService", "AssetService", "AudioFocusService", "AuroraScriptService", "AuroraService",
    "AvatarChatService", "AvatarCreationService", "AvatarEditorService", "AvatarImportService", "AvatarSettings", "BackendReplicatedStorage", "BackendServerScriptService", "BackendServerStorage",
    "BadgeService", "BranchService", "BrowserService", "BugReporterService", "CSGDictionaryService", "CacheableContentProvider", "CallingService", "CalloutService",
    "CaptureService", "ChangeHistoryService", "ChangeHistoryStreamingService", "Chat", "ClientStorageService", "CloudCRUDService", "CloudClientService", "CloudExecutionService",
    "ClusterPacketCache", "CollaboratorsService", "CollectionService", "CommerceService", "ComputeFunctionEditingService", "ComputeFunctionService", "ConfigService", "ConfigureServerService",
    "ConnectivityService", "ContentProvider", "ContextActionService", "ControllerService", "CookiesService", "CoreGui", "CoreGuiConfiguration", "CorePackages",
    "CoreScriptDebuggingManagerHelper", "CoreScriptSyncService", "CreationDBService", "CreatorStoreService", "CrossDMCommandService", "CrossDMScriptChangeListener", "DataModelChangeLogService", "DataStoreService",
    "Debris", "DebugSettings", "DebuggablePluginWatcher", "DebuggerConnectionManager", "DebuggerManager", "DebuggerUIService", "DeferredAssetManagerService", "DesignFoundationsService",
    "DeviceDisplayService", "DeviceIdService", "DraftsService", "DraggerService", "EditableService", "EditorSourceService", "EncodingService", "EventIngestService",
    "ExampleV2Service", "ExperienceAuthService", "ExperienceNotificationService", "ExperienceService", "ExperienceStateCaptureService", "ExperienceStateRecordingService", "ExplorerServiceVisibilityService", "ExternalIdentityService",
    "FaceAnimatorService", "FacialAgeEstimationService", "FacialAnimationRecordingService", "FacialAnimationStreamingServiceV2", "FeatureMatchingService", "FeatureRestrictionManager", "FileManagerService", "FilePickerService",
    "FileSyncReplicationService", "FlagStandService", "FlyweightService", "FriendService", "FriendsCallingService", "GameDownloaderService", "GamePassService", "GameSettings",
    "GamepadService", "GenerationService", "GenericChallengeService", "Geometry", "GeometryService", "GongService", "GroupService", "GuiService",
    "GuidRegistryService", "HSRDataContentProvider", "HapticService", "HarmonyService", "HeapProfilerService", "HeatmapQueryService", "HeatmapService", "HeightmapImporterService",
    "HiddenPlayerService", "Hopper", "HttpRbxApiService", "HttpService", "ILegacyStudioBridge", "IXPService", "ImageScreenCaptureService", "IncrementalPatchBuilder",
    "InputDebugService", "InputReplayService", "InsertService", "InstanceExtensionsService", "InstanceFileSyncService", "InstanceRegistryService", "IntegrityService", "IntentService",
    "InternalMessagingService", "InternalMessagingServiceVerifier", "InternalSyncService", "JointsService", "KeyboardService", "KeyframeSequenceProvider", "LanguageService", "LegacyStudioBridge",
    "Lighting", "LinkedInstanceService", "LinkingService", "LiveScriptingService", "LiveSyncService", "LoadedFileService", "LocalStorageService", "LocalizationService",
    "LodDataService", "LogReporterService", "LogService", "LoginService", "LuaSettings", "LuaWebService", "LuauExpressionService", "LuauScriptAnalyzerService",
    "MLModelDeliveryService", "MLService", "MarketplaceService", "MatchmakingService", "MaterialGenerationService", "MaterialService", "MemStorageService", "MemoryStoreService",
    "MeshContentProvider", "MessageBusService", "MessagingService", "MetaBreakpointManager", "MicroProfilerService", "ModelInfoService", "ModerationService", "MomentsService",
    "MouseService", "NavigationService", "NetworkClient", "NetworkServer", "NetworkSettings", "NonReplicatedCSGDictionaryService", "NotificationService", "OmniRecommendationsService",
    "OpenCloudService", "PackageService", "PackageUIService", "Packages", "PartyEmulatorService", "PatchBundlerFileWatch", "PathfindingService", "PerformanceControlService",
    "PermissionsService", "PhysicsService", "PhysicsSettings", "PinShortcutService", "PlaceAssetIdsService", "PlaceSettings", "PlaceStatsService", "PlacesService",
    "PlatformCloudStorageService", "PlatformFriendsService", "PlatformLibraries", "PlayerDataService", "PlayerEmulatorService", "PlayerHydrationService", "PlayerViewService", "Players",
    "PluginConnectionService", "PluginDebugService", "PluginGuiService", "PluginManagementService", "PluginPolicyService", "PointsService", "PolicyService", "PopLatencyService",
    "Preloaded", "ProceduralBehaviorSchedulerService", "ProcessInstancePhysicsService", "ProjectService", "ProximityPromptService", "PublishService", "QueueService", "RbxAnalyticsService",
    "RecommendationService", "ReflectionService", "RemoteCommandService", "RemoteCursorService", "RemoteDebuggerServer", "RenderSettings", "ReplicatedFirst", "ReplicatedStorage",
    "RequestOrchestratorService", "RibbonNotificationService", "RobloxPluginGuiService", "RobloxReplicatedStorage", "RobloxServerStorage", "RolloutValidationService", "RomarkRbxAnalyticsService", "RomarkService",
    "RtMessagingService", "RunService", "RuntimeContentService", "RuntimeScriptService", "SafetyService", "SceneAnalysisService", "ScriptChangeService", "ScriptCloneWatcher",
    "ScriptCloneWatcherHelper", "ScriptCommitService", "ScriptContext", "ScriptDebuggerService", "ScriptDiagnosticsService", "ScriptEditorService", "ScriptProfilerService", "ScriptRegistrationService",
    "ScriptScannerService", "ScriptService", "Selection", "SelectionHighlightManager", "SerializationService", "ServerScriptService", "ServerStorage", "ServiceVisibilityService",
    "SessionCheckService", "SessionService", "SessionStorage", "SharedTableRegistry", "SlimAnimationReplicationService", "SlimContentProvider", "SlimDebugSettings", "SlimReplicationService",
    "SlimService", "SmoothVoxelsUpgraderService", "SocialService", "SolidModelContentProvider", "SoundService", "SoundShimService", "SpawnerService", "StartPageService",
    "StarterGui", "StarterPack", "StarterPlayer", "StartupMessageService", "Stats", "StopWatchReporter", "Studio", "StudioAssetService",
    "StudioCameraService", "StudioCaptureService", "StudioData", "StudioDeviceEmulatorService", "StudioDeviceSimulatorService", "StudioPublishService", "StudioScriptDebugEventListener", "StudioSdkService",
    "StudioService", "StudioTestService", "StudioUserService", "StudioWidgetsService", "StylingService", "SystemThemeService", "TaskScheduler", "TeamCreateData",
    "TeamCreatePublishService", "TeamCreateService", "Teams", "TelemetryService", "TeleportService", "TemporaryCageMeshProvider", "TemporaryScriptService", "TestCoordinatorService",
    "TestService", "TextBoxService", "TextChatService", "TextService", "TextureGenerationService", "ThirdPartyUserService", "TimerService", "ToastNotificationService",
    "TouchInputService", "TraceRouteService", "TracerService", "TutorialService", "TweenService", "UGCAvatarService", "UGCValidationService", "UIDragDetectorService",
    "UniqueIdLookupService", "UnvalidatedAssetService", "UserGameSettings", "UserInputService", "UserService", "UserStorageService", "VRService", "VRStatusService",
    "VersionControlService", "VideoCaptureService", "VideoScreenCaptureService", "VideoService", "VirtualFileSystem", "VirtualInputManager", "VirtualUser", "VisibilityCheckDispatcher",
    "Visit", "VisualizationModeService", "VoiceChatInternal", "VoiceChatService", "WebSocketService", "WebViewService", "WindowProtocolService", "Workspace",
    "WrapContentProvider",
}

local SERVICE_SET = {}
for _, n in ipairs(SERVICE_NAMES) do SERVICE_SET[n] = true end

local function mockDataStore()
    local ds = {}
    function ds:GetAsync() return nil end
    function ds:SetAsync() return true end
    function ds:IncrementAsync(_, k, d) return d or 1 end
    function ds:UpdateAsync(_, k, fn) local ok, v = pcall(fn, nil) return ok and v or nil end
    function ds:RemoveAsync() return nil end
    function ds:Get() return nil end
    function ds:Set() return true end
    function ds:Increment(_, k, d) return d or 1 end
    function ds:Update(_, k, fn) local ok, v = pcall(fn, nil) return ok and v or nil end
    function ds:Remove() end
    function ds:ListKeysAsync() return {} end
    function ds:ListKeys() return {} end
    return ds
end

local function jsonEscape(s)
    return (s:gsub('[%c"\\]', function(c)
        if c == '"' then return '\\"' end
        if c == "\\" then return "\\\\" end
        if c == "\n" then return "\\n" end
        if c == "\r" then return "\\r" end
        if c == "\t" then return "\\t" end
        return string.format("\\u%04x", c:byte())
    end))
end

local function jsonEncodeValue(v)
    local t = type(v)
    if t == "nil" then return "null" end
    if t == "boolean" then return v and "true" or "false" end
    if t == "number" then
        if v ~= v or v == math.huge or v == -math.huge then return "null" end
        return tostring(v)
    end
    if t == "string" then return '"' .. jsonEscape(v) .. '"' end
    if t ~= "table" then return "null" end
    local n = 0
    for k in pairs(v) do
        n = n + 1
        if type(k) ~= "number" then
            local parts = {}
            for kk, vv in pairs(v) do
                parts[#parts + 1] = '"' .. jsonEscape(tostring(kk)) .. '":' .. jsonEncodeValue(vv)
            end
            return "{" .. table.concat(parts, ",") .. "}"
        end
    end
    local parts = {}
    for i = 1, n do parts[i] = jsonEncodeValue(v[i]) end
    return "[" .. table.concat(parts, ",") .. "]"
end

local function mockHttp()
    local h = {}
    function h:GetAsync(url) return "" end
    function h:PostAsync(url, body) return "" end
    function h:RequestAsync(req)
        return { Success = true, StatusCode = 200, StatusMessage = "OK", Headers = {}, Body = "" }
    end
    function h:JSONEncode(v) return jsonEncodeValue(v) end
    function h:JSONDecode(v)
        if type(v) ~= "string" then return nil end
        local ok, res = pcall(function()
            local src = v:gsub("null", "nil")
            local f = loadstring("return " .. src)
            if not f then error("json decode") end
            return f()
        end)
        if ok then return res end
        return nil
    end
    function h:UrlEncode(v)
        return (tostring(v):gsub("([^%w%-%_%.%!%~%*%'%(%)])", function(c)
            return string.format("%%%02X", c:byte())
        end))
    end
    function h:GenerateGuid() return "00000000-0000-0000-0000-000000000000" end
    function h:GenerateGUID() return h:GenerateGuid() end
    function h:GenerateMachineId() return "mock-machine" end
    return h
end

local function decorateService(s, name)
    s.ClassName = name
    s.Name = name
    if name == "DataStoreService" then
        local stores = {}
        s.GetDataStore = function(_, storeName, scope)
            local key = tostring(storeName) .. ":" .. tostring(scope)
            stores[key] = stores[key] or mockDataStore()
            return stores[key]
        end
        s.GetGlobalDataStore = function() stores.__global = stores.__global or mockDataStore(); return stores.__global end
        s.GetOrderedDataStore = function(_, storeName, scope) return s:GetDataStore(storeName, scope) end
    elseif name == "HttpService" then
        local h = mockHttp()
        for k, v in pairs(h) do s[k] = v end
    elseif name == "MarketplaceService" then
        s.UserOwnsGamePassAsync = function() return false end
        s.PlayerOwnsAsset = function() return false end
        s.PlayerOwnsGamePassAsync = function() return false end
        s.PromptGamePassPurchase = function() return nil end
        s.PromptProductPurchase = function() return nil end
        s.PromptPurchase = function() return nil end
        s.GetProductInfo = function() return { Name = "Mock", PriceInRobux = 0, ProductId = 0, AssetId = 0 } end
        s.PromptBundlePurchase = function() return nil end
    elseif name == "TeleportService" then
        s.Teleport = function() return true end
        s.TeleportToPlaceInstance = function() return true end
        s.TeleportToPrivateServer = function() return true end
        s.TeleportPartyAsync = function() return true end
        s.ReserveServer = function() return "mock-reserved-server", "mock-private-server" end
        s.GetPlayerPlaceInstance = function() return nil end
        s.SetTeleportGui = function() end
        s.TeleportInitFailed = Signal.new("TeleportInitFailed", s)
    elseif name == "CollectionService" then
        local tags = {}
        s.GetTags = function(_, inst) return tags[inst] or {} end
        s.AddTag = function(_, inst, tag) tags[inst] = tags[inst] or {}; table.insert(tags[inst], tag) end
        s.RemoveTag = function(_, inst, tag) local t = tags[inst] or {}; for i = #t, 1, -1 do if t[i] == tag then table.remove(t, i) end end end
        s.HasTag = function(_, inst, tag) for _, v in ipairs(tags[inst] or {}) do if v == tag then return true end end return false end
        s.GetTagged = function() return {} end
    elseif name == "PathfindingService" then
        s.CreatePath = function()
            return { Status = Enum.PathStatus.Success, ComputeAsync = function() end, GetWaypoints = function() return {} end, GetWaypointsAsync = function() return {} end }
        end
    elseif name == "PhysicsService" then
        s.RegisterCollisionGroup = function() end
        s.CollisionGroupSetCollidable = function() end
        s.GetCollisionGroups = function() return {} end
    elseif name == "ContentProvider" then
        s.PreloadAsync = function() return true end
        s.RequestQueueSize = 0
    elseif name == "ContextActionService" then
        s.BindAction = function() return true end
        s.UnbindAction = function() end
        s.BindActionAtPriority = function() return true end
        s.SetTitle = function() end
        s.GetButton = function() return nil end
    elseif name == "GuiService" or name == "StarterGui" then
        s.SetCore = function() return true end
        s.GetCore = function() return nil end
        s.SetCoreGuiEnabled = function() end
        s.GetCoreGuiEnabled = function() return false end
        s.CoreGuiEnabled = false
        s.GetGuiInset = function() return Vector2.new(0, 36) end
    elseif name == "TextService" then
        s.FilterStringAsync = function() return { GetChatForUserAsync = function() return "" end, GetNonChatStringForBroadcastAsync = function() return "" end } end
        s.GetTextSize = function() return Vector2.new(10, 10) end
    elseif name == "TextChatService" then
        s.CreateTextChatMessage = function() return {} end
        s.ChatVersion = Enum.ChatVersion.TextChatService
    elseif name == "GroupService" then
        s.GetGroupsAsync = function() return {} end
        s.GetGroupInfoAsync = function() return { Name = "MockGroup", Id = 0, Owner = { Name = "Mock" } } end
        s.GetAlliesAsync = function() return {} end
        s.GetEnemiesAsync = function() return {} end
    elseif name == "BadgeService" then
        s.UserHasBadgeAsync = function() return false end
        s.AwardBadge = function() return true end
        s.GetBadgeInfoAsync = function() return { Name = "MockBadge", Description = "", IconImageId = 0 } end
    elseif name == "GamePassService" then
        s.PlayerHasPass = function() return false end
    elseif name == "InsertService" then
        s.LoadAsset = function() return Instance.new("Model") end
        s.LoadLocalAsset = function() return Instance.new("Model") end
    elseif name == "MemoryStoreService" then
        s.GetHashMap = function() return mockDataStore() end
        s.GetSortedMap = function() return mockDataStore() end
        s.GetQueue = function() return mockDataStore() end
    elseif name == "MessagingService" then
        s.PublishAsync = function() return true end
        s.SubscribeAsync = function() return { Disconnect = function() end } end
    elseif name == "LocalizationService" then
        s.GetTranslatorForPlayerAsync = function() return { Translate = function(_, s) return s end, FormatByKey = function(_, k) return k end } end
        s.GetCountryRegionForPlayerAsync = function() return "US" end
    elseif name == "VRService" then
        s.GetUserCFrame = function() return CFrame.new() end
        s.RecenterUserCFrame = function() end
        s.IsUserPresent = function() return false end
        s.UserCFrameChanged = Signal.new("UserCFrameChanged", s)
    elseif name == "SoundService" then
        s.PlayLocalSound = function() end
        s.SetListener = function() end
        s.ResumeListener = function() end
        s.AmbientReverb = Enum.ReverbType.NoReverb
    elseif name == "Lighting" then
        s.Ambient = Color3.fromRGB(0, 0, 0)
        s.OutdoorAmbient = Color3.fromRGB(128, 128, 128)
        s.Brightness = 1
        s.ClockTime = 14
        s.GeographicLatitude = 0
        s.GlobalShadows = true
        s.EnvironmentDiffuseScale = 0
        s.EnvironmentSpecularScale = 0
    elseif name == "StarterPlayer" then
        if not s:FindFirstChild("StarterPlayerScripts") then
            local a = newInstance("Folder", s); a.Name = "StarterPlayerScripts"
            local b = newInstance("Folder", s); b.Name = "StarterCharacterScripts"
        end
    elseif name == "ServerScriptService" or name == "ServerStorage" then
        s.ClassName = name
        s.Name = name
    end
    return s
end

local function serviceFor(name)
    if SVC[name] then return SVC[name] end
    local s = service(SERVICE_SET[name] and name or "Instance", name)
    return decorateService(s, name)
end

local players = service("Players", "Players")
local rs = service("ReplicatedStorage", "ReplicatedStorage")
rawset(rs, "__adaptive", true)
local run = service("RunService", "RunService")
local uis = service("UserInputService", "UserInputService")
local tween = service("TweenService", "TweenService")
rawset(tween, "GetValue", function(_, alpha, style, direction)
  alpha = tonumber(alpha) or 0
  if alpha <= 0 then return 0 end
  if alpha >= 1 then return 1 end
  local sname = tostring(style)
  local dname = tostring(direction)
  if sname:find("Quad") then
    if dname:find("Out") then return 1 - (1 - alpha) * (1 - alpha) end
    return alpha * alpha
  end
  if sname:find("Cubic") then
    if dname:find("Out") then return 1 - (1 - alpha) ^ 3 end
    return alpha * alpha * alpha
  end
  if sname:find("Sine") then return 1 - math.cos(alpha * math.pi / 2) end
  return alpha
end)
local vim = service("VirtualInputManager", "VirtualInputManager")
local coregui = service("CoreGui", "CoreGui")
local gethuiFolder = newInstance("Folder", coregui)
rawset(gethuiFolder, "__gethui", true)
gethuiFolder.Name = "9f2c7a1b4d6e8f03"
gethui = function() return gethuiFolder end
get_hidden_gui = function() return gethuiFolder end
if getgenv then
  getgenv().gethui = gethui
  getgenv().get_hidden_gui = get_hidden_gui
end
local ws = service("Workspace", "Workspace")
rawset(ws, "__adaptive", true)
local function sharedIsA(s, c) return c == "Instance" or c == s.ClassName end
game.IsA = sharedIsA
ws.IsA = sharedIsA
local replicatedFirst = service("ReplicatedFirst", "ReplicatedFirst")

replicatedFirst.IsFinishedReplicating = function() return true end
replicatedFirst.RemoveDefaultLoadingScreen = function() end
replicatedFirst.FinishedReplicating = Signal.new("FinishedReplicating", replicatedFirst)
local loadingScreen = newInstance("ScreenGui", replicatedFirst)
loadingScreen.Name = "LoadingScreen"
loadingScreen.Enabled = false
loadingScreen.IgnoreGuiInset = true

game.GetService = function(_, name) return serviceFor(name) end
game.FindService = function(_, name) return SVC[name] end
game.GetChildren = function()
  local out = {}
  for i, n in ipairs(SERVICE_NAMES) do out[i] = serviceFor(n) end
  return out
end
game.GetDescendants = function() return game:GetChildren() end
game.FindFirstChild = function(_, name) return SVC[name] or (SERVICE_SET[name] and serviceFor(name)) or nil end
game.WaitForChild = function(_, name) return SVC[name] or (SERVICE_SET[name] and serviceFor(name)) or nil end
game.Players = players
game.Workspace = ws
game.DescendantAdded = Signal.new("DescendantAdded", game)
game.Loaded = Signal.new("Loaded", game)
game.IsLoaded = function() return true end
game.PlaceId = 6929018183
game.JobId = "mock-core-unobf"
game.HttpGet = function(_, url)
  url = tostring(url)
  local cache = getgenv().__MOCK_HTTP_CACHE
  if type(cache) == "table" and cache[url] ~= nil then return cache[url] end
  local http = getgenv().__MOCK_HTTP
  if type(http) == "table" and type(http.get) == "function" then
    local ok, body = pcall(http.get, url)
    if ok and type(body) == "string" then return body end
  end
  local hook = getgenv().__MOCK_HTTP_GET
  if type(hook) == "function" then return hook(url) end
  error("mock HttpGet unavailable; set getgenv().__MOCK_HTTP_GET or __MOCK_HTTP_CACHE", 2)
end
game.HttpGetAsync = game.HttpGet
game.ReplicatedFirst = replicatedFirst
game.ReplicatedStorage = rs

pcall(function() workspace = ws end)
if workspace ~= ws then rawset(getfenv(0), "workspace", ws) end
do
    local gameFind, wsFind = game.FindFirstChild, workspace.FindFirstChild
    local gameWait, wsWait = game.WaitForChild, workspace.WaitForChild
    local function sharedFind(self, name)
        if self == workspace or self == ws then return wsFind and wsFind(self, name) end
        return gameFind and gameFind(self, name)
    end
    local function sharedWait(self, name)
        if self == workspace or self == ws then return wsWait and wsWait(self, name) end
        return gameWait and gameWait(self, name)
    end
    game.FindFirstChild, workspace.FindFirstChild = sharedFind, sharedFind
    game.WaitForChild, workspace.WaitForChild = sharedWait, sharedWait
    workspace.IsA = sharedIsA
end

run.Heartbeat = run:_signal("Heartbeat")
run.RenderStepped = run:_signal("RenderStepped")
run.Stepped = run:_signal("Stepped")
run.IsClient = function() return true end
run.IsServer = function() return false end
run.IsStudio = function() return false end
run.BindToRenderStep = function() end
run.UnbindFromRenderStep = function() end

uis.InputBegan = uis:_signal("InputBegan")
uis.WindowFocusReleased = uis:_signal("WindowFocusReleased")
uis.WindowFocused = uis:_signal("WindowFocused")
uis.InputChanged = uis:_signal("InputChanged")
uis.InputEnded = uis:_signal("InputEnded")
uis.IsKeyDown = function() return false end
uis.GetFocusedTextBox = function() return nil end
uis.GetMouseLocation = function() return Vector2.new(0, 0) end
uis.TouchEnabled = true
uis.KeyboardEnabled = true
uis.MouseEnabled = true

tween.Create = function(self, obj, info, props)
  return { Play = function() if props then for k, v in pairs(props) do pcall(function() obj[k] = v end) end end end,
           Cancel = function() end }
end

vim.SendKeyEvent = function(self, down, key, ...)
  CAP.logs[#CAP.logs + 1] = string.format("VIM key=%s down=%s", tostring(key and key.Name or key), tostring(down))
end

local rEvents = newInstance("Folder", rs); rEvents.Name = "rEvents"
local equipPet = newInstance("RemoteEvent", rEvents); equipPet.Name = "equipPetEvent"
local rebirthRemote = newInstance("RemoteFunction", rEvents); rebirthRemote.Name = "rebirthRemote"
local consumeBoost = newInstance("RemoteEvent", rEvents); consumeBoost.Name = "consumeBoostEvent"
local giftRemote = newInstance("RemoteFunction", rEvents); giftRemote.Name = "giftRemote"
local openWheel = newInstance("RemoteFunction", rEvents); openWheel.Name = "openFortuneWheelRemote"

local rsAssets = newInstance("Folder", rs); rsAssets.Name = "Assets"
local rsModules = newInstance("Folder", rs); rsModules.Name = "Modules"
rawset(rsModules, "__adaptive", true)
local rsPackages = newInstance("Folder", rs); rsPackages.Name = "Packages"
local rsRemotes = newInstance("Folder", rs); rsRemotes.Name = "Remotes"
local rsConfig = newInstance("Folder", rs); rsConfig.Name = "Configuration"
local shared = newInstance("Folder", rs); shared.Name = "Shared"
local sharedConfig = newInstance("ModuleScript", shared); sharedConfig.Name = "GameConfig"
sharedConfig.Source = "-- mock GameConfig"
rs.shared = { catalogs = { fortuneWheelChances = { ["Fortune Wheel"] = 1 } } }
rs:SetAttribute("MockService", true)

local lp = newInstance("Player", players)
lp.Name = "WasKKalTeam"
lp.UserId = 123456789
lp.MembershipType = Enum.MembershipType.Premium
lp.IsFriendsWith = function() return false end
lp.Idled = lp:_signal("Idled")
lp.CharacterAdded = lp:_signal("CharacterAdded")
lp.CharacterRemoving = lp:_signal("CharacterRemoving")
lp.DisplayName = "WasKKalTeam"
lp.AccountAge = 365
lp.CharacterAppearanceId = 123456789
lp.HasAppearanceLoaded = true
lp.FollowUserId = 0
lp.GetRankInGroup = function() return 0 end
lp.GetRoleInGroup = function() return "Guest" end
lp.IsInGroup = function() return false end
lp.Kick = function() end
lp.GetNetworkPing = function() return 0 end
lp.GetLatency = function() return 0 end
lp.GetJoinData = function() return { PlaceId = 6929018183, UserId = 123456789, AccountAge = 365 } end
localplayer = lp
local playerGui = newInstance("PlayerGui", lp); playerGui.Name = "PlayerGui"; lp.PlayerGui = playerGui
rawset(playerGui, "__adaptive", true)
local leaderstats = newInstance("Folder", lp); leaderstats.Name = "leaderstats"
local rebirths = newInstance("NumberValue", leaderstats); rebirths.Name = "Rebirths"; rebirths.Value = 0
local strength = newInstance("NumberValue", leaderstats); strength.Name = "Strength"; strength.Value = 10000
local durability = newInstance("NumberValue", lp); durability.Name = "Durability"; durability.Value = 100
lp.leaderstats = leaderstats
local pets = newInstance("Folder", lp); pets.Name = "petsFolder"
local consumables = newInstance("Folder", lp); consumables.Name = "consumablesFolder"
local gamepasses = newInstance("Folder", lp); gamepasses.Name = "ownedGamepasses"
for _, n in ipairs({ "+2 Pet Slots", "+3 Pet Slots" }) do local g = newInstance("Folder", gamepasses); g.Name = n end
local quests = newInstance("Folder", lp); quests.Name = "Quests"; lp.Quests = quests
local completed = newInstance("Folder", quests); completed.Name = "completedQuests"
for _, n in ipairs({ "Zero Degrees Training", "Industrial Gains" }) do
  local q = newInstance("Folder", completed); q.Name = n
  local q3 = newInstance("BoolValue", q); q3.Name = "3"; q3.Value = true
end
local muscle = newInstance("RemoteEvent", lp); muscle.Name = "muscleEvent"
local backpack = newInstance("Backpack", lp); backpack.Name = "Backpack"; lp.Backpack = backpack
local punch = newInstance("Tool", backpack); punch.Name = "Punch"
local punchNum = newInstance("NumberValue", punch); punchNum.Name = "Hit"; punchNum.Value = 1

local petNames = { "Inferno Drake", "Omega Overlord", "Zeus Spark", "Mythic Boss Pet", "Powercore Hound", "Inferno Unicorn", "Rainbow Golem", "Atlas Titan" }
for i, n in ipairs(petNames) do
  local f = newInstance("Folder", pets); f.Name = "Pets" .. i
  local p = newInstance("Model", f); p.Name = n
  p:SetAttribute("Enchant", i == 1 and "Might" or "")
  p:SetAttribute("EnchantTier", i == 1 and 4 or 0)
  local lv = newInstance("NumberValue", p); lv.Name = "Level"; lv.Value = 10 - i
end
for _, n in ipairs({ "Protein Bar", "Energy Bar", "TOUGH Bar", "Protein Shake", "ULTRA Shake", "Energy Shake", "Tropical Shake", "Protein Egg" }) do
  local c = newInstance("Model", consumables); c.Name = n
end

local char = newInstance("Model", workspace); char.Name = "WasKKalTeam"
local hrp = newInstance("Part", char); hrp.Name = "HumanoidRootPart"; hrp.Position = Vector3.new(0, 50, 0); hrp.CFrame = CFrame.new(0, 50, 0); hrp.CanTouch = true
local hum = newInstance("Humanoid", char); hum.Name = "Humanoid"; hum.Health = 100; hum.MaxHealth = 100
local animator = newInstance("Animator", hum); animator.Name = "Animator"
local left = newInstance("Part", char); left.Name = "LeftHand"; left.CanTouch = true
local right = newInstance("Part", char); right.Name = "RightHand"; right.CanTouch = true
local head = newInstance("Part", char); head.Name = "Head"; head.CanTouch = true; head.Size = Vector3.new(2, 1, 1)
local upper = newInstance("Part", char); upper.Name = "UpperTorso"; upper.CanTouch = true
local lower = newInstance("Part", char); lower.Name = "LowerTorso"; lower.CanTouch = true
local lfoot = newInstance("Part", char); lfoot.Name = "LeftFoot"; lfoot.CanTouch = true
local rfoot = newInstance("Part", char); rfoot.Name = "RightFoot"; rfoot.CanTouch = true
local body = newInstance("LocalScript", char); body.Name = "bodyMovementScript"
char.PrimaryPart = hrp
hum.WalkSpeed = 16
hum.JumpPower = 50
hum.JumpHeight = 7.2
hum.HipHeight = 2
hum.UseJumpPower = true
hum.MoveDirection = Vector3.zero
hum.RigType = Enum.HumanoidRigType.R15
hum.GetState = function() return Enum.HumanoidStateType.Running end
hum.GetPlayingAnimationTracks = function() return {} end
hum.SetStateEnabled = function() end
hum.TakeDamage = function(_, amount) hum.Health = math.max(0, hum.Health - (amount or 0)) end
hum.MoveTo = function(_, pos) if hrp then hrp.Position = pos end end
hum.Jump = function() end
hum.Sit = function() end
hum.LoadAnimation = function() return { Stop = function() end, Play = function() end } end
lp.Character = char
char.Parent = workspace
rawset(char, "__adaptive", true)

local others = {}
for i, n in ipairs({ "Noob1", "Noob2" }) do
  local p = newInstance("Player", players); p.Name = n; p.UserId = 9000 + i
  p.IsFriendsWith = function() return false end
  p.CharacterAdded = p:_signal("CharacterAdded")
  local c = newInstance("Model", workspace); c.Name = n
  local h = newInstance("Humanoid", c); h.Name = "Humanoid"; h.Health = 100; h.MaxHealth = 100
  local r = newInstance("Part", c); r.Name = "HumanoidRootPart"; r.Position = Vector3.new(10 * i, 50, 0)
  p.Character = c
  others[#others + 1] = p
end
players._players = { lp, table.unpack(others) }
players.LocalPlayer = lp
players.PlayerAdded = players:_signal("PlayerAdded")
players.PlayerRemoving = players:_signal("PlayerRemoving")

local events = newInstance("Folder", ws); events.Name = "Events"
local arena = newInstance("Folder", events); arena.Name = "BossArena"
for i = 1, 6 do
  local n = i == 6 and "BossRainbow" or ("Boss" .. i)
  local bf = newInstance("Folder", arena); bf.Name = n
  local stats = newInstance("Folder", bf); stats.Name = "stats"
  local hp = newInstance("NumberValue", stats); hp.Name = "Health"; hp.Value = 100
  local b = newInstance("Model", bf); b.Name = "Boss"; b.Position = Vector3.new(0, 55, -1250 + i * 5)
end
local machines = newInstance("Folder", ws); machines.Name = "machinesFolder"
local bench = newInstance("Model", machines); bench.Name = "Bench Press"
local seat = newInstance("Part", bench); seat.Name = "interactSeat"; seat.CanTouch = true
local chest = newInstance("Model", ws); chest.Name = "BossChest"
local chestPart = newInstance("Part", chest); chestPart.Name = "ChestPart"; chestPart.CanTouch = true; chestPart.Transparency = 0
local prompt = newInstance("ProximityPrompt", chestPart); prompt.Name = "Prompt"; prompt.Enabled = true
local click = newInstance("ClickDetector", chestPart); click.Name = "Click"

ws.Gravity = 196.2
ws.GetServerTimeNow = function() return VCLOCK.t end
local camera = newInstance("Camera", ws); camera.Name = "CurrentCamera"; camera.CameraSubject = hum; camera.CameraType = Enum.CameraType.Custom
camera.FieldOfView = 70
camera.Focus = CFrame.new(Vector3.new(0, 50, 0))
camera.CFrame = CFrame.new(Vector3.new(0, 50, 10))
camera.CoordinateFrame = camera.CFrame
camera.ViewportSize = Vector2.new(1280, 720)
camera.WorldToScreenPoint = function(_, p) return Vector3.new(640, 360, 0), true end
camera.WorldToViewportPoint = function(_, p) return Vector3.new(640, 360, 0), true end
camera.ScreenPointToRay = function(_, x, y) return Ray.new(Vector3.new(0, 50, 10), Vector3.new(0, 0, -1)) end
camera.ViewportPointToRay = function(_, x, y) return Ray.new(Vector3.new(0, 50, 10), Vector3.new(0, 0, -1)) end
camera.GetPartsObscuringTarget = function() return {} end
ws.CurrentCamera = camera
ws.Gravity = 196.2
ws.FallenPartsDestroyHeight = -500
ws.StreamingEnabled = false
ws.StreamingTargetRadius = 1024
ws.DistributedGameTime = 0
ws.GetRealPhysicsFPS = function() return 60 end
ws.GetServerTimeNow = function() return VCLOCK.t end
ws.Raycast = function(_, origin, direction, params) return nil end
ws.FindPartOnRay = function() return nil end
ws.FindPartOnRayWithIgnoreList = function() return nil end
ws.FindPartOnRayWithWhitelist = function() return nil end
ws.GetPartBoundsInBox = function() return {} end
ws.GetPartBoundsInRadius = function() return {} end
ws.GetPartsInPart = function() return {} end
local terrain = newInstance("Terrain", ws); terrain.Name = "Terrain"
terrain.WaterColor = Color3.fromRGB(12, 90, 180)
terrain.WaterTransparency = 0.1
terrain.WaterWaveSize = 0
terrain.WaterWaveSpeed = 0
terrain.Decoration = true
terrain.MaterialColors = {}
terrain.MaxExtents = Vector3.new(2048, 512, 2048)
terrain.GetCell = function() return Enum.Material.Air, Enum.WaterSource.None, 0 end
terrain.ReadVoxels = function() return {} end
terrain.WriteVoxels = function() end
terrain.FillBlock = function() end
terrain.FillBall = function() end
terrain.Clear = function() end
terrain.SetMaterial = function() end
ws.Terrain = terrain

local screen = newInstance("ScreenGui", coregui); screen.Name = "TmgRoot"

local oldSpawn = task.spawn
local oldDelay = task.delay
rawset(task, "spawn", function(f, ...)
  if type(f) == "function" then
    local s, l, n = safeInfo(f)
    CAP.stats.tasks = CAP.stats.tasks + 1
    CAP.tasks[#CAP.tasks + 1] = { kind = "spawn", source = s, line = l, name = n, t = VCLOCK.t }
  end
  return oldSpawn(f, ...)
end)
rawset(task, "delay", function(t, f, ...)
  if type(f) == "function" then
    local s, l, n = safeInfo(f)
    CAP.stats.tasks = CAP.stats.tasks + 1
    CAP.tasks[#CAP.tasks + 1] = { kind = "delay", source = s, line = l, name = n, delay = t, t = VCLOCK.t }
  end
  return oldDelay(t, f, ...)
end)

local realClock = os.clock
pcall(setreadonly, os, false)
pcall(rawset, os, "clock", function()
  if VCLOCK.callRate > 0 then
    VCLOCK.t = VCLOCK.t + VCLOCK.callRate
    vclockSync()
  end
  return VCLOCK.t
end)
pcall(setreadonly, os, true)
pcall(rawset, getfenv(0), "tick", function() return 1790000000 + VCLOCK.t end)

CAP.argstr = argstr
CAP.taskErrors = task.errors or {}
CAP.coreSource = "core_unobf"
getgenv().__CORE_ENV = {
  players = players, lp = lp, char = char, hrp = hrp, hum = hum,
  leaderstats = leaderstats, rebirths = rebirths, strength = strength, durability = durability,
  pets = pets, consumables = consumables, rEvents = rEvents, muscle = muscle,
  rs = rs, run = run, uis = uis, ws = ws, arena = arena, chest = chest,
  remotes = { equipPet = equipPet, rebirth = rebirthRemote, consumeBoost = consumeBoost, gift = giftRemote, openWheel = openWheel },
  capture = CAP, slog = slog,
}
local function markAdaptiveTree(x)
  if type(x) ~= "table" then return end
  rawset(x, "__adaptive", true)
  for _, c in ipairs(rawget(x, "_children") or {}) do markAdaptiveTree(c) end
end
markAdaptiveTree(rs)
markAdaptiveTree(ws)
markAdaptiveTree(char)
markAdaptiveTree(playerGui)

-- Luraph anti-tamper: legitimate decoder writes full 32-bit words sequentially.
-- Scattered single-byte writes into a large buffer are tamper and must be undone.
local __lastBufOff = -1
local __bufUndo = {}
local __tamperCount = 0
local function __guardBufferWrite(orig)
  return function(buf, off, v)
    if rawget(getgenv(), "__MOCK_DISABLE_BUF_GUARD") then return orig(buf, off, v) end
    local len = buffer.len(buf)
    if type(v) == "number" and v >= 0 and v < 256 and off ~= __lastBufOff + 4
       and len > 4096 and off + 4 <= len then
      __bufUndo[#__bufUndo + 1] = { buf, off, buffer.readu32(buf, off) }
      if #__bufUndo >= 64 then
        for i = #__bufUndo, 1, -1 do
          local u = __bufUndo[i]
          orig(u[1], u[2], u[3])
        end
        __bufUndo = {}
        __tamperCount = __tamperCount + 1
        error("LPH_TAMPER", 0)
      end
    elseif #__bufUndo > 0 and off == __lastBufOff + 4 then
      __bufUndo = {}
    end
    __lastBufOff = off
    return orig(buf, off, v)
  end
end
local __realWriteU32 = buffer.writeu32
local __realWriteI32 = buffer.writei32
buffer.writeu32 = __guardBufferWrite(__realWriteU32)
buffer.writei32 = __guardBufferWrite(__realWriteI32)

do
    local gmt = getmetatable(game)
    if type(gmt) == "table" then
        local old = gmt.__index
        gmt.__index = function(self, k)
            if k == "Parent" then return nil end
            if type(old) == "function" then return old(self, k) end
            return nil
        end
    end
    rawset(game, "Parent", nil)
    rawset(workspace, "Parent", game)
end
slog("env.ready instanceCount=%d workspaceBind=%s", CAP.stats.instances, tostring(workspace == ws))

getgenv().__CORE_ENV_READY = true
end

if type(__MOCK_FS) == "table" then
  local names = {"readfile","writefile","appendfile","isfile","isfolder","makefolder","delfile","deletefile","delfolder","deletefolder","listfiles"}
  for _, n in ipairs(names) do
    local f = __MOCK_FS[n]
    if type(f) == "function" then
      _G[n] = f
      pcall(function() getgenv()[n] = f end)
    end
  end
end
do
  local M = {}
  local function keyCount(t)
    local n = 0
    for _ in next, t do n = n + 1 end
    return n
  end
  local function patchTail(src)
    local needle = "local x9u=sy1:Nz(); return x9u(...);"
    local s, e = src:find(needle, 1, true)
    if s then
      return src:sub(1, s - 1) .. "local x9u=sy1:Nz(); return function(...) return x9u(...) end;" .. src:sub(e + 1)
    end
    local init = math.max(1, #src - 8192)
    local s, e, name = src:find("local ([%a_][%w_]*)=sy1:Nz(); return %1%(%.%.%.%);", init)
    if not s then return nil, "payload tail pattern not found" end
    local repl = "local " .. name .. "=sy1:Nz(); return function(...) return " .. name .. "(...) end;"
    return src:sub(1, s - 1) .. repl .. src:sub(e + 1)
  end
  function M.capture(path)
    M.installBudget()
    rawset(getgenv(), "__MOCK_BUFFER_BUDGET", 0)
    rawset(getgenv(), "__MOCK_BUFFER_PASS_LIMIT", 0)
    rawset(getgenv(), "__MOCK_BUFFER_WINDOW_LIMIT", 0)
    rawset(getgenv(), "__MOCK_BUFFER_COUNT", 0)
    local src = readfile(path)
    local patched, err = patchTail(src)
    if not patched then return nil, err end
    local fn, lerr = loadstring(patched, "=Script")
    if not fn then return nil, lerr end
    local ok, w = pcall(fn)
    if not ok then return nil, w end
    if type(w) ~= "function" then return nil, "payload did not return function: " .. type(w) end
    local _, ret = debug.getupvalue(w, 1)
    if type(ret) ~= "function" then return nil, "wrapper upvalue is not ret" end
    return { wrapper = w, ret = ret, source = patched }
  end
  function M.inspect(cap)
    local idx, G
    for i = 1, 64 do
      local name, v = debug.getupvalue(cap.ret, i)
      if name == nil then break end
      if type(v) == "table" and rawget(v, "game") ~= nil and rawget(v, "task") ~= nil then
        idx, G = i, v
        break
      end
    end
    if not G then return nil, "G table not found" end
    cap.g = G
    cap.g_index = idx
    cap.g_before = keyCount(G)
    return cap
  end
  function M.bridge(cap, env)
    env = env or getgenv()
    local n = 0
    for k, v in next, env do
      if rawget(cap.g, k) == nil then
        cap.g[k] = v
        n = n + 1
      end
    end
    cap.injected = n
    cap.g_after = keyCount(cap.g)
    return n
  end
  local installed = false
  local reads = 0
  local stats = {}
  local function resetStats()
    stats = { reads = 0, maxOffset = 0, buffers = {}, last = {}, endHits = 0, passes = 0 }
  end
  resetStats()
  local function noteRead(name, buf, off)
    stats.reads = stats.reads + 1
    if type(off) == "number" then
      if off > stats.maxOffset then stats.maxOffset = off end
      local item = { name = name, off = off }
      stats.last[#stats.last + 1] = item
      if #stats.last > 32 then table.remove(stats.last, 1) end
      local key = tostring(buf)
      local b = stats.buffers[key]
      if not b then
        local ok, len = pcall(buffer.len, buf)
        b = { reads = 0, maxOffset = 0, len = ok and len or -1, endHits = 0, passes = 0, atEnd = false,
              windows = {}, windowReads = 0, windowMax = 0, windowMin = math.huge, winLast = {}, buf = buf }
        stats.buffers[key] = b
      end
      b.reads = b.reads + 1
      if off > b.maxOffset then b.maxOffset = off end
      if b.len >= 4 then
        if off >= b.len - 64 then
          b.endHits = b.endHits + 1
          b.atEnd = true
          stats.endHits = stats.endHits + 1
        elseif b.atEnd and off < b.len / 2 then
          b.passes = b.passes + 1
          b.atEnd = false
          stats.passes = stats.passes + 1
        end
      end
      b.windowReads = b.windowReads + 1
      if off > b.windowMax then b.windowMax = off end
      if off < b.windowMin then b.windowMin = off end
      b.winLast[#b.winLast + 1] = { name = name, off = off }
      if #b.winLast > 64 then table.remove(b.winLast, 1) end
      if b.windowReads >= 10000 then
        b.windows[#b.windows + 1] = { reads = b.windowReads, max = b.windowMax, min = b.windowMin, last = b.winLast }
        b.winLast = {}
        b.windowReads = 0
        b.windowMax = 0
        b.windowMin = math.huge
      end
      return b
    end
  end
  local function flushWindow(b)
    if b.windowReads > 0 then
      b.windows[#b.windows + 1] = { reads = b.windowReads, max = b.windowMax, min = b.windowMin, last = b.winLast }
      b.winLast = {}
      b.windowReads = 0
      b.windowMax = 0
      b.windowMin = math.huge
    end
  end
  local strTrace = nil
  function M.setClockRate(rate)
    VCLOCK.rate = tonumber(rate) or 0
    rawset(getgenv(), "__MOCK_CLOCK_RATE", VCLOCK.rate)
    return VCLOCK.rate
  end
  function M.setClockCallRate(rate)
    VCLOCK.callRate = tonumber(rate) or 0
    rawset(getgenv(), "__MOCK_CLOCK_CALL_RATE", VCLOCK.callRate)
    return VCLOCK.callRate
  end
  function M.advanceClock(dt)
    VCLOCK.t = VCLOCK.t + (tonumber(dt) or 0)
    vclockSync()
    return VCLOCK.t
  end
  function M.clock()
    return VCLOCK.t
  end
  function M.resetClock()
    VCLOCK.t = 0
    VCLOCK.reads = 0
    TASK_NOW = 0
    vclockSync()
    return VCLOCK.t
  end
  function M.clockInfo()
    return { now = VCLOCK.t, reads = VCLOCK.reads, rate = VCLOCK.rate, callRate = VCLOCK.callRate }
  end
  function M.installStringTrace()
    if strTrace then return true end
    pcall(setreadonly, buffer, false)
    strTrace = { calls = 0, bytes = 0, printable = 0, binary = 0, maxlen = 0, entries = {} }
    local origToString = buffer.tostring
    local origReadString = buffer.readstring
    local function record(kind, r)
      if type(r) ~= "string" then return end
      local len = #r
      strTrace.calls = strTrace.calls + 1
      strTrace.bytes = strTrace.bytes + len
      if len > strTrace.maxlen then strTrace.maxlen = len end
      local printable = len > 0
      for i = 1, len do
        local c = r:byte(i)
        if c < 32 or c >= 127 then printable = false break end
      end
      if printable then strTrace.printable = strTrace.printable + 1 else strTrace.binary = strTrace.binary + 1 end
      if #strTrace.entries < 4000 then
        strTrace.entries[#strTrace.entries + 1] = { kind = kind, len = len, text = r, printable = printable }
      end
    end
    if type(origToString) == "function" then
      buffer.tostring = function(...)
        local r = origToString(...)
        record("tostring", r)
        return r
      end
    end
    if type(origReadString) == "function" then
      buffer.readstring = function(...)
        local r = origReadString(...)
        record("readstring", r)
        return r
      end
    end
    return true
  end
  function M.dumpStringTrace(filename)
    if not strTrace then return nil end
    filename = tostring(filename or "STRTRACE.txt")
    local lines = {}
    lines[#lines + 1] = string.format("calls=%d bytes=%d printable=%d binary=%d maxlen=%d entries=%d",
      strTrace.calls, strTrace.bytes, strTrace.printable, strTrace.binary, strTrace.maxlen, #strTrace.entries)
    for _, e in ipairs(strTrace.entries) do
      lines[#lines + 1] = string.format("%s len=%d printable=%s text=%q", e.kind, e.len, tostring(e.printable), e.text)
    end
    writefile(filename, table.concat(lines, "\n") .. "\n")
    return filename, #strTrace.entries
  end
  function M.dumpLargeBuffers(prefix, minLen)
    prefix = tostring(prefix or "DUMP")
    minLen = tonumber(minLen) or 100000
    rawset(getgenv(), "__MOCK_BUFFER_BUDGET", 0)
    rawset(getgenv(), "__MOCK_BUFFER_WINDOW_LIMIT", 0)
    local out = {}
    for key, b in next, stats.buffers do
      if b.buf and b.len >= minLen then
        local ok, data = pcall(buffer.readstring, b.buf, 0, b.len)
        if ok then
          local safe = key:gsub("[^%w]", "_")
          local name = prefix .. "_" .. tostring(b.len) .. "_" .. safe .. ".bin"
          writefile(name, data)
          out[#out + 1] = { file = name, len = b.len, reads = b.reads, maxOffset = b.maxOffset, windows = #b.windows }
        end
      end
    end
    return out
  end
  function M.installBudget()
    if installed then return true end
    installed = true
    for _, name in ipairs({"readu8", "readi8", "readu16", "readi16", "readu32", "readi32", "readf32", "readf64", "readstring", "copy"}) do
      local orig = buffer[name]
      if type(orig) == "function" then
        buffer[name] = function(...)
          reads = reads + 1
          VCLOCK.reads = VCLOCK.reads + 1
          if VCLOCK.rate > 0 then
            VCLOCK.t = VCLOCK.t + VCLOCK.rate
            vclockSync()
          end
          rawset(getgenv(), "__MOCK_BUFFER_COUNT", reads)
          local off
          local buf
          if name == "copy" then
            buf, off = select(3, ...), select(4, ...)
          else
            buf, off = select(1, ...), select(2, ...)
          end
          local b = noteRead(name, buf, off)
          local winLimit = tonumber(rawget(getgenv(), "__MOCK_BUFFER_WINDOW_LIMIT")) or 0
          if winLimit > 0 and b and #b.windows >= winLimit then
            error("MOCK_BUFFER_WINDOWS windows=" .. winLimit .. " len=" .. tostring(b.len), 0)
          end
          local limit = tonumber(rawget(getgenv(), "__MOCK_BUFFER_BUDGET")) or 0
          if limit > 0 and reads > limit then
            error("MOCK_BUFFER_BUDGET limit=" .. limit, 0)
          end
          local passLimit = tonumber(rawget(getgenv(), "__MOCK_BUFFER_PASS_LIMIT")) or 0
          if passLimit > 0 and b and b.passes >= passLimit then
            error("MOCK_BUFFER_PASSES passes=" .. b.passes .. " len=" .. tostring(b.len), 0)
          end
          return orig(...)
        end
      end
    end
    return true
  end
  function M.stats()
    return stats
  end
  function M.run(cap, budget)
    M.installBudget()
    resetStats()
    rawset(getgenv(), "__MOCK_BUFFER_BUDGET", tonumber(budget) or 250000)
    rawset(getgenv(), "__MOCK_BUFFER_COUNT", 0)
    reads = 0
    local ok, r = pcall(cap.wrapper)
    for _, b in next, stats.buffers do flushWindow(b) end
    return ok, r, reads, stats
  end
  function M.runTrace(cap, budget)
    M.installBudget()
    resetStats()
    rawset(getgenv(), "__MOCK_BUFFER_BUDGET", tonumber(budget) or 250000)
    rawset(getgenv(), "__MOCK_BUFFER_COUNT", 0)
    reads = 0
    local trace = {}
    local function handler(err)
      for i = 2, 16 do
        local ok, src, line = pcall(debug.info, i, "sl")
        if not ok or type(src) ~= "string" or src == "" then break end
        trace[#trace + 1] = i .. " " .. src .. ":" .. tostring(line)
      end
      return tostring(err)
    end
    local ok, r = xpcall(cap.wrapper, handler)
    for _, b in next, stats.buffers do flushWindow(b) end
    return ok, r, reads, stats, trace
  end
  function M.captureAndRunTrace(path, budget)
    local cap, err = M.capture(path)
    if not cap then return nil, err end
    local ok2, gerr = M.inspect(cap)
    if not ok2 then return nil, gerr end
    local injected = M.bridge(cap)
    local ok, r, count, st, trace = M.runTrace(cap, budget)
    return {
      ok = ok, result = r, reads = count, trace = trace,
      g_index = cap.g_index, g_before = cap.g_before,
      g_after = cap.g_after, injected = injected,
      buffer = st,
    }
  end
  function M.runWindowTrace(cap, windows)
    M.installBudget()
    resetStats()
    rawset(getgenv(), "__MOCK_BUFFER_BUDGET", 999999999)
    rawset(getgenv(), "__MOCK_BUFFER_PASS_LIMIT", 0)
    rawset(getgenv(), "__MOCK_BUFFER_WINDOW_LIMIT", tonumber(windows) or 5)
    rawset(getgenv(), "__MOCK_BUFFER_COUNT", 0)
    reads = 0
    local trace = {}
    local function handler(err)
      for i = 2, 16 do
        local ok, src, line = pcall(debug.info, i, "sl")
        if not ok or type(src) ~= "string" or src == "" then break end
        trace[#trace + 1] = i .. " " .. src .. ":" .. tostring(line)
      end
      return tostring(err)
    end
    local ok, r = xpcall(cap.wrapper, handler)
    for _, b in next, stats.buffers do flushWindow(b) end
    return ok, r, reads, stats, trace
  end
  function M.captureAndRunWindowsTrace(path, windows)
    local cap, err = M.capture(path)
    if not cap then return nil, err end
    local ok2, gerr = M.inspect(cap)
    if not ok2 then return nil, gerr end
    local injected = M.bridge(cap)
    local ok, r, count, st, trace = M.runWindowTrace(cap, windows)
    return {
      ok = ok, result = r, reads = count, windows = windows, trace = trace,
      g_index = cap.g_index, g_before = cap.g_before,
      g_after = cap.g_after, injected = injected,
      buffer = st,
    }
  end
  function M.captureAndRunWindows(path, windows)
    local cap, err = M.capture(path)
    if not cap then return nil, err end
    local ok2, gerr = M.inspect(cap)
    if not ok2 then return nil, gerr end
    local injected = M.bridge(cap)
    rawset(getgenv(), "__MOCK_BUFFER_WINDOW_LIMIT", tonumber(windows) or 5)
    local ok, r, count, st = M.run(cap, 999999999)
    return {
      ok = ok, result = r, reads = count, windows = windows,
      g_index = cap.g_index, g_before = cap.g_before,
      g_after = cap.g_after, injected = injected,
      buffer = st,
    }
  end
  function M.captureAndRun(path, budget)
    local cap, err = M.capture(path)
    if not cap then return nil, err end
    local ok2, gerr = M.inspect(cap)
    if not ok2 then return nil, gerr end
    local injected = M.bridge(cap)
    local ok, r, count, st = M.run(cap, budget)
    return {
      ok = ok, result = r, reads = count,
      g_index = cap.g_index, g_before = cap.g_before,
      g_after = cap.g_after, injected = injected,
      buffer = st,
    }
  end
  __MOCK_VM_CAPTURE = M
  rawset(getgenv(), "__MOCK_VM_CAPTURE", M)
end

