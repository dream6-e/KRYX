// builds the lua runtime used by the bytecode emitter.
// __PROTOTYPES__ is replaced with the startup reconstruction call before parsing.

use crate::lex::LuaVersion;

use super::layout::Layout;
use super::opcodes::Weights;
use super::runtime_dispatch;

const TEMPLATE: &str = r##"return (function(prototypes, ...)
local nativeGetfenv, nativeSetfenv = getfenv, setfenv
local nativeUnpack = unpack or table.unpack
local nativeNext = next
local nativeTonumber, nativeError = tonumber, error
local nativeSelect, nativeIpairs = select, ipairs
local nativePcall, nativeXpcall = pcall, xpcall
local nativeAssert = assert
local nativeTostring = tostring
local nativeTableSort = table and table.sort
local nativeDebug = debug
local nativeLoadstring = loadstring or load
local nativeRunning = coroutine and coroutine.running
local nativeCreate = table.create
local nativeDebugInfo = nativeDebug and nativeDebug.info
local nativeTraceback = nativeDebug and nativeDebug.traceback

local function pack(...)
    return { [__COUNT_KEY__] = nativeSelect("#", ...), ... }
end

local fnProto = setmetatable({}, { __mode = "k" })
local vmHelpers = {}
local bindParams
local mainStack = { n = 0, argc = 0 }
local stacks = setmetatable({}, { __mode = "k" })
local rootEnv = nativeGetfenv and nativeGetfenv(1) or _ENV or _G
local chunkSource = (nativeDebugInfo and nativeDebugInfo(1, "s")) or "__CHUNK_SOURCE__"
__Prometheus0x5b_line_state = { line = 1 }
local lineState = __Prometheus0x5b_line_state
__Prometheus0x5b_map_error = function(e)
    if type(e) ~= "string" then
        return e
    end
    local text = e:gsub("^.-:%d+: ", "", 1)
    if text == e then
        return e
    end
    return chunkSource .. ":" .. lineState.line .. "(" .. tostring(lineState.dbg) .. "): " .. text
end

local function badop(v)
    nativeError("unknown VM opcode: " .. nativeTostring(v), 0)
end

local function stack()
    local co = nativeRunning and nativeRunning()
    if not co then
        return mainStack
    end
    local s = stacks[co]
    if not s then
        s = { n = 0, argc = 0 }
        stacks[co] = s
    end
    return s
end

local function frameAt(st, level)
    if level == 0 then
        return nil
    end
    local i = st.n - level + 1
    if i < 1 then
        return nil
    end
    return st[i]
end

local function envAt(st, level)
    if level == 0 then
        return rootEnv
    end
    local f = frameAt(st, level)
    if f then
        if not f[1] and nativeGetfenv and f[2] then
            f[1] = nativeGetfenv(f[2])
        end
        return f[1]
    end
    if nativeGetfenv then
        return nativeGetfenv(level + 1)
    end
end

local function vsort(t, comparator, ...)
    if comparator == nil then
        return nativeTableSort(t, ...)
    end
    if type(comparator) ~= "function" then
        return nativeTableSort(t, comparator, ...)
    end
    local n = #t
    local function checked(a, b)
        local result = comparator(a, b)
        if #t ~= n then
            nativeError("table modified during sorting", 2)
        end
        return result
    end
    return nativeTableSort(t, checked, ...)
end

local function vgetfenv(target)
    if type(target) == "function" then
        if nativeGetfenv then
            return nativeGetfenv(target)
        end
        return nil
    end
    local st = stack()
    local level = nativeTonumber(target) or 1
    local f = frameAt(st, 1)
    local depth = f and f[5] or 0
    if depth == 0 and st.n > 0 and level > st.n then
        return nativeError("invalid argument #1 to 'getfenv' (invalid level)", 2)
    end
    if depth > 0 then
        if level <= depth then
            return nativeGetfenv(level + 1)
        end
        local vf = frameAt(st, level - depth)
        if vf then
            if not vf[1] and nativeGetfenv and vf[2] then
                vf[1] = nativeGetfenv(vf[2])
            end
            return vf[1]
        end
        return nativeGetfenv(level + 1)
    end
    return envAt(st, level)
end

local function vsetfenv(target, env)
    local st = stack()
    if type(target) == "number" then
        local top = frameAt(st, 1)
        local depth = top and top[5] or 0
        if depth > 0 then
            if target <= depth then
                return nativeSetfenv(target + 1, env)
            end
            target = target - depth
        end
        if target == 0 then
            rootEnv = env
            return
        end
        local f = frameAt(st, target)
        if f then
            f[1] = env
            if nativeSetfenv and f[2] then
                nativeSetfenv(f[2], env)
            end
            return f[2]
        end
        if nativeSetfenv then
            return nativeSetfenv(target + 1, env)
        end
        nativeError("invalid level", 2)
    end
    if vmHelpers[target] then
        nativeError("'setfenv' cannot change environment of given object", 2)
    end
    if nativeSetfenv then
        nativeSetfenv(target, env)
    end
    for i = 1, st.n do
        if st[i][2] == target then
            st[i][1] = env
        end
    end
    return target
end

local function vloadstring(code, name)
    local fn, err = nativeLoadstring(code, name)
    if fn and nativeSetfenv then
        nativeSetfenv(fn, rootEnv)
    end
    return fn, err
end

local function verror(msg, level)
    if type(msg) ~= "string" then
        return nativeError(msg, level)
    end
    local st = stack()
    local f = frameAt(st, 1)
    local depth = f and f[5] or 0
    local lv = nativeTonumber(level) or 1
    if lv == 0 then
        return nativeError(msg, 0)
    end
    if depth > 0 then
        return nativeError(msg, lv)
    end
    local target = frameAt(st, lv)
    if target then
        local line = target[4] or (target[3] and target[3][__FIELD_line__]) or 0
        return nativeError((chunkSource or "?") .. ":" .. line .. ": " .. msg, 0)
    end
    return nativeError(msg, lv)
end

local function vassert(...)
    local n = nativeSelect("#", ...)
    if n == 0 then
        return nativeError("missing argument #1", 2)
    end
    local c = ...
    if c then
        return ...
    end
    local st = stack()
    local f = frameAt(st, 1)
    local line = f and f[4] or 0
    local msg = n > 1 and nativeSelect(2, ...) or "assertion failed!"
    if type(msg) == "string" then
        return nativeError((chunkSource or "?") .. ":" .. line .. ": " .. msg, 0)
    end
    return nativeError(msg, 0)
end

local function vpcall(f, ...)
    local st = stack()
    local base = st.n
    local argc = st.argc
    local r = pack(nativePcall(f, ...))
    if not r[1] then
        for i = base + 1, st.n do
            st[i] = nil
        end
        st.n = base
        st.argc = argc
    end
    return nativeUnpack(r, 1, r[__COUNT_KEY__])
end

local function vxpcall(f, handler, ...)
    local st = stack()
    local base = st.n
    local argc = st.argc
    local r = pack(nativeXpcall(f, handler, ...))
    if not r[1] then
        for i = base + 1, st.n do
            st[i] = nil
        end
        st.n = base
        st.argc = argc
    end
    return nativeUnpack(r, 1, r[__COUNT_KEY__])
end

local function checkOptions(o)
    if type(o) ~= "string" then
        return
    end
    local seen = {}
    for i = 1, #o do
        local c = o:sub(i, i)
        if not string.find("nslfa", c, 1, true) then
            nativeError("invalid option", 2)
        end
        if seen[c] then
            nativeError("duplicate option", 2)
        end
        seen[c] = true
    end
end

local function vinfo(target, a, b)
    if type(target) == "thread" then
        local ts = stacks[target]
        if not ts or ts.n == 0 then
            return nativeDebugInfo(target, a, b)
        end
        local lv = nativeTonumber(a) or 0
        local f
        if lv == 0 then
            f = ts[ts.n]
        else
            f = ts[ts.n - lv + 1]
        end
        local options = b
        if type(options) ~= "string" then
            return nativeDebugInfo(target, a, b)
        end
        checkOptions(options)
        if not f then
            if type(options) ~= "string" then
                return nil
            end
            local empty = {}
            return nativeUnpack(empty, 1, #options)
        end
        local p = f[3]
        local r = {}
        for i = 1, #options do
            local c = options:sub(i, i)
            if c == "n" then
                r[i] = p and p[__FIELD_name__] or ""
            elseif c == "s" then
                r[i] = chunkSource
            elseif c == "l" then
                r[i] = f[4] or (p and p[__FIELD_line__]) or -1
            elseif c == "f" then
                r[i] = f[2]
            elseif c == "a" then
                r[i] = p and #(p[__FIELD_params__] or {}) or 0
                r[i + 1] = p and p[__FIELD_vararg__] or false
            else
                r[i] = nil
            end
        end
        local count = #options
        if options:find("a") then
            count = count + 1
        end
        return nativeUnpack(r, 1, count)
    end
    local options = a
    if type(target) == "number" and target < 0 then
        nativeError("level can't be negative", 2)
    end
    checkOptions(options)
    local st = stack()
    local frame
    local fn
    if type(target) == "number" then
        local top = frameAt(st, 1)
        local depth = top and top[5] or 0
        if depth > 0 then
            if target <= depth then
                return nativeDebugInfo(target + 1, options)
            end
            target = target - depth
        end
    end
    if type(target) == "number" then
        if target == 0 then
            if type(options) ~= "string" then
                return nativeDebugInfo(target, options)
            end
            local r = {}
            for i = 1, #options do
                local c = options:sub(i, i)
                if c == "n" then
                    r[i] = "info"
                elseif c == "s" then
                    r[i] = "[C]"
                elseif c == "l" then
                    r[i] = -1
                elseif c == "f" then
                    r[i] = vinfo
                elseif c == "a" then
                    r[i] = 0
                else
                    r[i] = nil
                end
            end
            return nativeUnpack(r, 1, #options)
        end
        frame = frameAt(st, target)
        if not frame then
            if st.n > 0 and type(options) == "string" then
                local empty = {}
                local count = #options
                if options:find("a") then
                    count = count + 1
                end
                return nativeUnpack(empty, 1, count)
            end
            return nativeDebugInfo(target + 1, options)
        end
        fn = frame[2]
    else
        if not fnProto[target] then
            return nativeDebugInfo(target, options)
        end
        fn = target
        frame = { [2] = target, [3] = fnProto[target] }
    end
    if type(options) ~= "string" then
        return nativeDebugInfo(target, options)
    end
    local p = frame and frame[3]
    local r = {}
    for i = 1, #options do
        local c = options:sub(i, i)
        if c == "n" then
            r[i] = p and p[__FIELD_name__] or ""
        elseif c == "s" then
            r[i] = chunkSource
        elseif c == "l" then
            r[i] = (frame and frame[4]) or (p and p[__FIELD_line__]) or -1
        elseif c == "f" then
            r[i] = fn
        elseif c == "a" then
            r[i] = p and #(p[__FIELD_params__] or {}) or 0
            r[i + 1] = p and p[__FIELD_vararg__] or false
        else
            r[i] = nil
        end
    end
    local n = #options
    if options:find("a") then
        n = n + 1
    end
    return nativeUnpack(r, 1, n)
end

local function vtraceback(...)
    local args = pack(...)
    local first = args[1]
    local st, skip, message
    if type(first) == "thread" then
        st = stacks[first] or { n = 0 }
        message = args[2]
        skip = nativeTonumber(args[3]) or 0
    else
        st = stack()
        message = first
        skip = nativeTonumber(args[2]) or 1
    end
    local out = {}
    if message ~= nil then
        out[#out + 1] = nativeTostring(message)
    end
    local first = st.n - skip
    if message ~= nil or type(args[1]) ~= "thread" then
        first = first + 1
    end
    for i = first, 1, -1 do
        local f = st[i]
        if f then
            local p = f[3]
            local name = p and p[__FIELD_name__] or ""
            local line = f[4] or (p and p[__FIELD_line__]) or 0
            local entry = (chunkSource or "?") .. ":" .. line
            if name ~= "" then
                entry = entry .. " function " .. name
            end
            out[#out + 1] = entry
        end
    end
    return table.concat(out, "\n") .. "\n"
end

local S = {
    getfenv = vgetfenv,
    setfenv = vsetfenv,
    loadstring = vloadstring,
    load = vloadstring,
    debug = setmetatable({ info = vinfo, traceback = vtraceback, getinfo = vinfo }, { __index = nativeDebug }),
    pcall = vpcall,
    xpcall = vxpcall,
    error = verror,
    assert = vassert,
    sort = vsort,
}
vmHelpers[S.getfenv] = true
vmHelpers[S.setfenv] = true
vmHelpers[S.loadstring] = true
vmHelpers[S.load] = true
vmHelpers[S.pcall] = true
vmHelpers[S.xpcall] = true
vmHelpers[S.error] = true
vmHelpers[S.assert] = true
vmHelpers[S.sort] = true
vmHelpers[S.debug] = true
vmHelpers[S.debug.info] = true
vmHelpers[S.debug.traceback] = true
vmHelpers[S.debug.getinfo] = true

local make

local function loop(P, U, F, R, V, st, base)
    local code, K = P[__FIELD_code__], P[__FIELD_constants__]
    local opc = code[__COL_OP__]
    local ca, cb, cc, cd =
        code[__COL_A__], code[__COL_B__], code[__COL_C__], code[__COL_D__]
    local pc = 1
    local opcode, a, b, c, d, x, y, z
    local line = F[4]
    while true do
        local ipc = pc
        pc = pc + 1
        opcode = opc[ipc]
        a = ca[ipc]
        if opcode < 0 then
            opcode = -opcode
            y = opcode % __LINE_BASE__
            x = (opcode - y) / __LINE_BASE__
            opcode = y
            if x ~= line then
                line = x
                F[4] = x
                lineState.line = x
            end
        end
        __DISPATCH__
    end
end

bindParams = function(P, ...)
    local params = P[__FIELD_params__]
    local n = params and #params or 0
    local R
    local V
    if not P[__FIELD_vararg__] and n <= 3 then
        R = nativeCreate and nativeCreate(P[__FIELD_maxRegister__] or 0) or {}
        if n == 0 then
            return R
        end
        local p1, p2, p3 = ...
        local param = params[1]
        if param < 0 then R[-param] = { p1 } else R[param] = p1 end
        if n >= 2 then
            local param = params[2]
            if param < 0 then R[-param] = { p2 } else R[param] = p2 end
        end
        if n == 3 then
            local param = params[3]
            if param < 0 then R[-param] = { p3 } else R[param] = p3 end
        end
    else
        local incoming = pack(...)
        R = nativeCreate and nativeCreate(P[__FIELD_maxRegister__] or 0) or {}
        for i = 1, n do
            local param = params[i]
            local value = incoming[i]
            if param < 0 then
                R[-param] = { value }
            else
                R[param] = value
            end
        end
        V = { [__COUNT_KEY__] = 0 }
        if P[__FIELD_vararg__] then
            local first = n + 1
            if incoming[__COUNT_KEY__] > n then
                V[__COUNT_KEY__] = incoming[__COUNT_KEY__] - n
            end
            for i = 1, V[__COUNT_KEY__] do
                V[i] = incoming[first + i - 1]
            end
        end
        incoming = nil
    end
    return R, V
end

make = function(P, U, inheritedEnv)
    local wrapper
    if nativeGetfenv and nativeSetfenv then
        wrapper = function(...)
            local st = stack()
            local base = st.n
            local F = st[base + 1]
            if not F then
                F = {}
                st[base + 1] = F
            end
            F[1] = false
            F[2] = wrapper
            F[3] = P
            F[4] = nil
            F[5] = nil
            st.n = base + 1
            local R, V = bindParams(P, ...)
            return loop(P, U, F, R, V, st, base)
        end
        if inheritedEnv ~= rootEnv then
            nativeSetfenv(wrapper, inheritedEnv)
        end
    else
        wrapper = function(...)
            local st = stack()
            local base = st.n
            local F = st[base + 1]
            if not F then
                F = {}
                st[base + 1] = F
            end
            F[1] = inheritedEnv
            F[2] = wrapper
            F[3] = P
            F[4] = nil
            F[5] = nil
            st.n = base + 1
            local R, V = bindParams(P, ...)
            return loop(P, U, F, R, V, st, base)
        end
    end
    fnProto[wrapper] = P
    return wrapper
end

local entryEnv = nativeGetfenv and nativeGetfenv(1) or _ENV or _G
local entry = make(prototypes[1], {}, entryEnv)
__ENTRY__
end)(__PROTOTYPES__, ...)
"##;

pub fn build(
    layout: &Layout,
    version: LuaVersion,
    chunk: &str,
    host_wrapper: bool,
    weights: &Weights,
) -> String {
    let dispatch = runtime_dispatch::build(layout, version, weights);
    let mut source = TEMPLATE.to_string();
    if host_wrapper {
        source = source.replacen(
            "return (function(prototypes, ...)",
            "return (function(prototypes, getfenv, _ENV, setfenv, unpack, error, getmetatable, setmetatable, select, newproxy, args, tonumber, ...)",
            1,
        );
        source = source.replacen(
            "end)(__PROTOTYPES__, ...)",
            "end)(__PROTOTYPES__, getfenv, getfenv() or _ENV, setfenv, unpack or table.unpack, error, getmetatable, setmetatable, select, newproxy, {[1]=select('#', ...); ...}, tonumber, ...)",
            1,
        );
    }
    source = source
        .replace("__COL_OP__", &layout.columns[0].to_string())
        .replace("__COL_A__", &layout.columns[1].to_string())
        .replace("__COL_B__", &layout.columns[2].to_string())
        .replace("__COL_C__", &layout.columns[3].to_string())
        .replace("__COL_D__", &layout.columns[4].to_string())
        .replace("__DISPATCH__", &dispatch);
    let fields = layout.fields;
    source = source
        .replace("__FIELD_code__", &fields.code.to_string())
        .replace("__FIELD_constants__", &fields.constants.to_string())
        .replace("__FIELD_captures__", &fields.captures.to_string())
        .replace("__FIELD_params__", &fields.params.to_string())
        .replace("__FIELD_vararg__", &fields.vararg.to_string())
        .replace("__FIELD_maxRegister__", &fields.max_register.to_string())
        .replace("__FIELD_children__", &fields.children.to_string())
        .replace("__FIELD_name__", &fields.name.to_string())
        .replace("__FIELD_line__", &fields.line.to_string())
        .replace("__FIELD_iline__", &fields.iline.to_string());
    let entry = "return entry(...)";
    source
        .replace("__ENTRY__", entry)
        .replace("__CHUNK_SOURCE__", &crate::lex::escape(chunk.as_bytes()))
        .replace("__LINE_BASE__", &layout.line_base.to_string())
        .replace("__COUNT_KEY__", &layout.count_key.to_string())
}
