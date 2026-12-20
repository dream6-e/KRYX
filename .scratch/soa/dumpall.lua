-- dump every distinct VM instruction array seen at runtime (debug hook only)
local art, out = arg[1], arg[2]
local seen, order = {}, {}
local limit = 80

local function ok_instr(t)
  return type(rawget(t, 1)) == "number"
end

local function ok_array(a, len)
  for k = 1, len do
    local I = rawget(a, k)
    if type(I) ~= "table" or not ok_instr(I) then return false end
  end
  return true
end

local function scan()
  for lvl = 1, 8 do
    local i = 1
    while true do
      local ok, n, v = pcall(debug.getlocal, lvl, i)
      if not ok or not n then break end
      if type(v) == "table" and not seen[v] then
        local c1 = rawget(v, 1)
        if type(c1) == "table" and type(rawget(c1, 1)) == "number" and ok_instr(c1) then
          local len = 0
          while rawget(v, len + 1) ~= nil do len = len + 1 end
          if len > 4 and ok_array(v, len) then
            seen[v] = true
            order[#order + 1] = v
          end
        end
      end
      i = i + 1
    end
  end
  if #order >= limit then debug.sethook() end
end

debug.sethook(scan, "cr")
local chunk = assert(loadfile(art))
local ok, err = pcall(chunk)
debug.sethook()
io.stderr:write("run=", tostring(ok), " arrays=", #order, "\n")
local f = assert(io.open(out, "w"))
for ai = 1, #order do
  local arr = order[ai]
  local len = 0
  while rawget(arr, len + 1) ~= nil do len = len + 1 end
  f:write("P ", len, "\n")
  for k = 1, len do
    local I = rawget(arr, k)
    local parts = {}
    for s = 1, 5 do
      local v = rawget(I, s)
      if v == nil then parts[s] = "-1" elseif type(v) == "number" then parts[s] = tostring(v) else parts[s] = "-2" end
    end
    local extra = -1
    for ek, ev in next, I do
      if ek ~= 1 and ek ~= 2 and ek ~= 3 and ek ~= 4 and ek ~= 5 and type(ev) == "number" then extra = ev end
    end
    parts[6] = tostring(extra)
    f:write(table.concat(parts, " "), "\n")
  end
end
f:close()
