-- dump the biggest VM instruction array out of a running artifact (debug hook only)
local art = assert(arg[1], "usage: lua5.1 dump.lua artifact.lua out.txt")
local out = assert(arg[2])
local best, best_len = nil, 0

local function ok_instr(t)
  local n = 0
  for s = 1, 5 do
    local v = rawget(t, s)
    if v == nil then break end
    if type(v) ~= "number" then return false end
    n = n + 1
  end
  return n >= 1
end

local function scan()
  for lvl = 2, 8 do
    local i = 1
    while true do
      local ok, n, v = pcall(debug.getlocal, lvl, i)
      if not ok or not n then break end
      if type(v) == "table" then
        local c1 = rawget(v, 1)
        if type(c1) == "table" and type(rawget(c1, 1)) == "number" and ok_instr(c1) then
          local len = 0
          while rawget(v, len + 1) ~= nil do len = len + 1 end
          if len > best_len then best, best_len = v, len end
        end
      end
      i = i + 1
    end
  end
  if best_len >= 120 then debug.sethook() end
end

debug.sethook(scan, "c")
local chunk = assert(loadfile(art))
local ok, err = pcall(chunk)
debug.sethook()
io.stderr:write("run: ", tostring(ok), " ", tostring(err), " code_len=", tostring(best_len), "\n")
if not best then os.exit(1) end
local f = assert(io.open(out, "w"))
for k = 1, best_len do
  local I = rawget(best, k)
  local parts = {}
  for s = 1, 5 do parts[#parts + 1] = tostring(rawget(I, s) or -1) end
  local extra = -1
  for ek, ev in next, I do
    if ek ~= 1 and ek ~= 2 and ek ~= 3 and ek ~= 4 and ek ~= 5 and type(ev) == "number" then extra = ev end
  end
  parts[#parts + 1] = tostring(extra)
  f:write(table.concat(parts, " "), "\n")
end
f:close()
