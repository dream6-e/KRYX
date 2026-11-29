-- 最小 Roblox 替身，用于在离线 Luau 里跑 Roblox 脚本（含 IronBrew 混淆产物）。
-- 用法：cat ironbrew1-linux/luau/roblox-stub.lua 你的脚本.lua > /tmp/run.lua
--       /path/to/luau /tmp/run.lua
--
-- 数值部分是真的 —— 混淆器生成的反篡改门会校验 Vector3:Cross/Dot、CFrame:PointToWorldSpace、
-- Rect/NumberRange 的字段，桩不对就会触发它内置的炸弹死循环（表现为无输出、吃满内存）。
-- 其余 Roblox API 是"万能对象"：索引、调用、赋值都成功，不会中断脚本。
-- 注意：这是让脚本继续跑，不是模拟 Roblox 行为，返回值都不是有意义的 Roblox 对象。

-- ---------- 真数值 ----------
local V3 = {}
V3.__index = V3
function V3.new(x, y, z) return setmetatable({X=x or 0, Y=y or 0, Z=z or 0}, V3) end
function V3:Dot(o) return self.X*o.X + self.Y*o.Y + self.Z*o.Z end
function V3:Cross(o)
  return V3.new(self.Y*o.Z - self.Z*o.Y, self.Z*o.X - self.X*o.Z, self.X*o.Y - self.Y*o.X)
end
function V3:Lerp(o, a)
  return V3.new(self.X+(o.X-self.X)*a, self.Y+(o.Y-self.Y)*a, self.Z+(o.Z-self.Z)*a)
end
function V3:__add(o) return V3.new(self.X+o.X, self.Y+o.Y, self.Z+o.Z) end
function V3:__sub(o) return V3.new(self.X-o.X, self.Y-o.Y, self.Z-o.Z) end
function V3:__mul(s) return V3.new(self.X*s, self.Y*s, self.Z*s) end
function V3:__tostring() return ("(%.1f, %.1f, %.1f)"):format(self.X, self.Y, self.Z) end
V3.Unit = V3.new(1, 0, 0)
Vector3 = setmetatable({ new = function(x, y, z) return V3.new(x, y, z) end },
  { __index = function() return function() return V3.new(0, 0, 0) end end })

local CF = {}
CF.__index = CF
function CF.new(x, y, z) return setmetatable({X=x or 0, Y=y or 0, Z=z or 0}, CF) end
function CF:PointToWorldSpace(v) return V3.new(self.X+v.X, self.Y+v.Y, self.Z+v.Z) end
CFrame = { new = function(x, y, z) return CF.new(x, y, z) end }

local RC = {}
RC.__index = RC
function RC.new(x0, y0, x1, y1)
  return setmetatable({Min={X=x0, Y=y0}, Max={X=x1, Y=y1}}, RC)
end
Rect = { new = function(...) return RC.new(...) end }
Ray = { new = function(o, d) return {Origin=o, Direction=d} end }
NumberRange = { new = function(a, b) return {Min=a, Max=b} end }
Vector2 = { new = function(x, y) return {X=x, Y=y} end }

local C3 = {}
C3.__index = C3
function C3.new(r, g, b) return setmetatable({R=r or 0, G=g or 0, B=b or 0}, C3) end
function C3:Lerp(o, a)
  return C3.new(self.R+(o.R-self.R)*a, self.G+(o.G-self.G)*a, self.B+(o.B-self.B)*a)
end
Color3 = setmetatable({
  new = function(r, g, b) return C3.new(r, g, b) end,
  fromRGB = function(r, g, b) return C3.new(r/255, g/255, b/255) end,
}, { __index = function() return function() return C3.new(0, 0, 0) end end })

-- ---------- 万能对象 ----------
local P
P = setmetatable({}, {
  __index = function() return P end,      -- 任意属性都存在，且本身可调用
  __newindex = function() end,
  __call = function() return P end,
  __tostring = function() return "P" end,
  __len = function() return 0 end,
  __concat = function() return "" end,
  __eq = function() return true end,
  __lt = function() return false end,
  __le = function() return true end,
  __unm = function() return P end,
  __add = function() return P end, __sub = function() return P end,
  __mul = function() return P end, __div = function() return P end,
})

local W  -- UDim2/UDim 等的返回值
W = setmetatable({}, {
  __index = function() return W end,
  __newindex = function() end,
  __call = function() return W end,
  __tostring = function() return "W" end,
  __len = function() return 0 end,
  __concat = function() return "" end,
  __eq = function() return true end,
  __add = function() return W end, __sub = function() return W end,
  __mul = function() return W end, __div = function() return W end,
})

UDim2 = {
  new = function() return W end,
  fromScale = function() return W end,
  fromOffset = function() return W end,
}
UDim = { new = function() return W end }
Instance = { new = function() return P end }
RaycastParams = { new = function() return P end }
TweenInfo = { new = function() return P end }

Enum = P
game = P
workspace = P
task = P
script = P
shared = {}
wait = function() end
spawn = function() end
delay = function() end
tick = function() return 0 end
