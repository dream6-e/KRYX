-- deduped shape census of every table reachable as a local/upvalue in the running artifact
local art = arg[1]
local seen, shapes = {}, {}
local MAX = 250000
local n = 0
local function shape(v)
  local len = 0
  while rawget(v, len + 1) ~= nil do len = len + 1 end
  if len < 8 then return nil end
  local allnum, alltab, ntabnum = true, true, true
  local hashes = 0
  for k = 1, len do
    local e = rawget(v, k)
    local t = type(e)
    if t ~= "number" then allnum = false end
    if t ~= "table" then alltab = false end
    if t == "table" then
      if type(rawget(e, 1)) ~= "number" then ntabnum = false end
    end
  end
  return len, allnum, alltab, ntabnum
end
local function scan()
  for lvl = 1, 6 do
    local i = 1
    while true do
      local ok, name, v = pcall(debug.getlocal, lvl, i)
      if not ok or not name then break end
      if type(v) == "table" and not seen[v] then
        seen[v] = true
        n = n + 1
        local len, allnum, alltab, ntabnum = shape(v)
        if len then
          local key
          if allnum then key = "dense-numeric"
          elseif ntabnum then key = "array-of-numeric-tables"
          elseif alltab then key = "array-of-tables"
          else key = "mixed" end
          shapes[key] = (shapes[key] or 0) + 1
          if key == "dense-numeric" or key == "array-of-numeric-tables" then
            local bucket = key == "dense-numeric" and "num" or "tbl"
            local lens = shapes[bucket .. "-lens"] or {}
            lens[len] = (lens[len] or 0) + 1
            shapes[bucket .. "-lens"] = lens
          end
        end
      end
      i = i + 1
    end
  end
  if n > MAX then debug.sethook() end
end
debug.sethook(scan, "cr")
local chunk = assert(loadfile(art))
pcall(chunk)
debug.sethook()
print("distinct tables:", n)
for k, v in pairs(shapes) do
  if type(v) == "number" then print(k, v) end
end
for _, pre in ipairs({ "num-lens", "tbl-lens" }) do
  local lens = shapes[pre]
  if lens then
    local parts = {}
    for l, c in pairs(lens) do parts[#parts + 1] = l .. "x" .. c end
    table.sort(parts)
    print(pre .. ": " .. table.concat(parts, " "))
  end
end
