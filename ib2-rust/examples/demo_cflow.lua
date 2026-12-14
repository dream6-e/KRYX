-- 同一个程序，带 IronBrew 的控制流标记。
--
-- `IB_MAX_CFLOW_START()` / `IB_MAX_CFLOW_END()` 在上游是"不存在的全局函数"：
-- 混淆器把这对 `GETGLOBAL` + `CALL` 改写成 `MOVE 0 0`，并把它俩之间的
-- 比较类指令用 TestSpam + Bounce 展开成一堆垃圾跳转。
-- 为了未混淆时也能直接跑，这里先给它们一个空实现。
local function noop() end
IB_MAX_CFLOW_START, IB_MAX_CFLOW_END = noop, noop

IB_MAX_CFLOW_START()
local t = {3, 1, 4, 1, 5, 9, 2, 6}
local comparisons = 0
for round = 1, 20 do
    for i = 1, #t do
        for j = 1, #t do
            if t[i] < t[j] then comparisons = comparisons + 1 end
            if t[i] <= t[j] then comparisons = comparisons + 1 end
            if t[i] ~= t[j] then comparisons = comparisons + 1 end
        end
    end
    if round % 7 == 0 then comparisons = comparisons - 1 end
end
IB_MAX_CFLOW_END()
print("comparisons:", comparisons, "rounds:", 20)
