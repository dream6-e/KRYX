// builds the lua runtime used by the bytecode emitter.
// __PROTOTYPES__ is replaced with the startup reconstruction call before parsing.

use crate::lex::LuaVersion;

use super::layout::Layout;
use super::runtime_dispatch;

const TEMPLATE: &str = r##"return (function(prototypes, ...)
local nativeGetfenv, nativeSetfenv = getfenv, setfenv
local nativeUnpack = unpack or table.unpack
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
__Prometheus0x5b_line_state = { line = 1 }
__Prometheus0x5b_map_error = function(e)
    if type(e) ~= "string" then
        return e
    end
    local text = e:gsub("^.-:%d+: ", "", 1)
    if text == e then
        return e
    end
    return chunkSource .. ":" .. __Prometheus0x5b_line_state.line .. "(" .. tostring(__Prometheus0x5b_line_state.dbg) .. "): " .. text
end
local chunkSource = (nativeDebugInfo and nativeDebugInfo(1, "s")) or "__CHUNK_SOURCE__"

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
        return f.env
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
    local depth = f and f.native or 0
    if depth == 0 and st.n > 0 and level > st.n then
        return nativeError("invalid argument #1 to 'getfenv' (invalid level)", 2)
    end
    if depth > 0 then
        if level <= depth then
            return nativeGetfenv(level + 1)
        end
        local vf = frameAt(st, level - depth)
        if vf then
            return vf.env
        end
        return nativeGetfenv(level + 1)
    end
    return envAt(st, level)
end

local function vsetfenv(target, env)
    local st = stack()
    if type(target) == "number" then
        local top = frameAt(st, 1)
        local depth = top and top.native or 0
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
            f.env = env
            if nativeSetfenv and f.fn then
                nativeSetfenv(f.fn, env)
            end
            return f.fn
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
        if st[i].fn == target then
            st[i].env = env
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
    local depth = f and f.native or 0
    local lv = nativeTonumber(level) or 1
    if lv == 0 then
        return nativeError(msg, 0)
    end
    if depth > 0 then
        return nativeError(msg, lv)
    end
    local target = frameAt(st, lv)
    if target then
        local line = target.line or (target.proto and target.proto[__FIELD_line__]) or 0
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
    local line = f and f.line or 0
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
        local p = f.proto
        local r = {}
        for i = 1, #options do
            local c = options:sub(i, i)
            if c == "n" then
                r[i] = p and p[__FIELD_name__] or ""
            elseif c == "s" then
                r[i] = chunkSource
            elseif c == "l" then
                r[i] = f.line or (p and p[__FIELD_line__]) or -1
            elseif c == "f" then
                r[i] = f.fn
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
        local depth = top and top.native or 0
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
        fn = frame.fn
    else
        if not fnProto[target] then
            return nativeDebugInfo(target, options)
        end
        fn = target
        frame = { fn = target, proto = fnProto[target] }
    end
    if type(options) ~= "string" then
        return nativeDebugInfo(target, options)
    end
    local p = frame and frame.proto
    local r = {}
    for i = 1, #options do
        local c = options:sub(i, i)
        if c == "n" then
            r[i] = p and p[__FIELD_name__] or ""
        elseif c == "s" then
            r[i] = chunkSource
        elseif c == "l" then
            r[i] = (frame and frame.line) or (p and p[__FIELD_line__]) or -1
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
            local p = f.proto
            local name = p and p[__FIELD_name__] or ""
            local line = f.line or (p and p[__FIELD_line__]) or 0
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

local function loop(P, U, F, R, V)
    local code, K = P[__FIELD_code__], P[__FIELD_constants__]
    local pc = 1
    local I, opcode, a, b, c, d, x, y, z
    while true do
        I = code[pc]
        pc = pc + 1
        opcode = I[1]
        x = I[__FIELD_iline__]
        if x and x ~= 0 and x ~= F.line then
            F.line = x
            __Prometheus0x5b_line_state.line = x
        end
        __FETCH_OPERANDS__
        __DISPATCH__
    end
end

bindParams = function(P, ...)
    local R
    local params = P[__FIELD_params__] or {}
    local V
    if not P[__FIELD_vararg__] and #params <= 3 then
        R = nativeCreate and nativeCreate(P[__FIELD_maxRegister__] or 0) or {}
        local argc = nativeSelect("#", ...)
        for i = 1, #params do
            local param = params[i]
            local value
            if i <= argc then value = nativeSelect(i, ...) end
            if param[2] then
                R[param[1]] = { value }
            else
                R[param[1]] = value
            end
        end
    else
        local incoming = pack(...)
        R = nativeCreate and nativeCreate(P[__FIELD_maxRegister__] or 0) or {}
        for i = 1, #params do
            local param = params[i]
            local value = incoming[i]
            if param[2] then
                R[param[1]] = { value }
            else
                R[param[1]] = value
            end
        end
        V = { [__COUNT_KEY__] = 0 }
        if P[__FIELD_vararg__] then
            local first = #params + 1
            if incoming[__COUNT_KEY__] > #params then
                V[__COUNT_KEY__] = incoming[__COUNT_KEY__] - #params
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
            F.env = nativeGetfenv(1)
            F.fn = wrapper
            F.proto = P
            F.line = nil
            F.native = nil
            st.n = base + 1
            local R, V = bindParams(P, ...)
            local r = pack(loop(P, U, F, R, V))
            F.env = nil
            F.fn = nil
            F.proto = nil
            F.line = nil
            F.native = nil
            st.n = base
            return nativeUnpack(r, 1, r[__COUNT_KEY__])
        end
        nativeSetfenv(wrapper, inheritedEnv)
    else
        wrapper = function(...)
            local st = stack()
            local base = st.n
            local F = st[base + 1]
            if not F then
                F = {}
                st[base + 1] = F
            end
            F.env = inheritedEnv
            F.fn = wrapper
            F.proto = P
            F.line = nil
            F.native = nil
            st.n = base + 1
            local R, V = bindParams(P, ...)
            local r = pack(loop(P, U, F, R, V))
            F.env = nil
            F.fn = nil
            F.proto = nil
            F.line = nil
            F.native = nil
            st.n = base
            return nativeUnpack(r, 1, r[__COUNT_KEY__])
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

pub fn build(layout: &Layout, version: LuaVersion, chunk: &str, host_wrapper: bool) -> String {
    let ops = layout.operands;
    let fetch = format!(
        "a, b, c, d = I[{}], I[{}], I[{}], I[{}]",
        ops[0], ops[1], ops[2], ops[3]
    );
    let dispatch = runtime_dispatch::build(layout, version);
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
        .replace("__FETCH_OPERANDS__", &fetch)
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
        .replace("__COUNT_KEY__", &layout.count_key.to_string())
}
