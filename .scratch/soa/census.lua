-- what does a memory dump of the running artifact look like? count candidate arrays
local art = arg[1]
local seen, kinds, numeric, tableof = {}, 0, {}, {}
local function scan()
  for lvl = 1, 8 do
    local i = 1
    while true do
      local ok, n, v = pcall(debug.getlocal, lvl, i)
      if not ok or not n then break end
      if type(v) == "table" then
        seen[v] = true
        kinds = kinds + 1
        local len = 0
        while rawget(v, len + 1) ~= nil do len = len + 1 end
        if len > 50 then
          local allnum, alltab = true, true
          for k = 1, len do
            local e = rawget(v, k)
            if type(e) ~= "number" then allnum = false end
            if type(e) ~= "table" then alltab = false end
          end
          if allnum then numeric[#numeric + 1] = len end
          if alltab then tableof[#tableof + 1] = len end
        end
      end
      i = i + 1
    end
  end
end
local events = 0
debug.sethook(function()
  events = events + 1
  if events > 400000 then debug.sethook() return end
  scan()
end, "cr")
local chunk = assert(loadfile(art))
pcall(chunk)
debug.sethook()
print("distinct tables seen:", kinds)
print("dense numeric arrays (>50):", #numeric)
print("arrays of tables (>50):", #tableof)
local t = table.concat(numeric, " ")
print("numeric lengths:", t:sub(1, 200))
