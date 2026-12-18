// call, return and register clearing handlers.

use super::opcodes::Op;

const CALL: &str = "x, y = R[b], R[c]
if a ~= 0 then R[a] = nil end
if nativeGetfenv and x == nativeGetfenv and (y[__COUNT_KEY__] == 0 or y[1] == nil or y[1] == 1) then
    if not F[1] then F[1] = nativeGetfenv(F[2]) end
    if d == -1 then
        R[a] = { [__COUNT_KEY__] = 1, F[1] }
    elseif d == 1 then
        R[a] = F[1]
    end
else
    local __n = fnProto[x] == nil and not vmHelpers[x]
    local __base, __na
    if fnProto[x] ~= nil then
        __base = st.argc or 0
        __na = y[__COUNT_KEY__]
        st.argc = __base + __na
        if st.argc > 1000000 then nativeError(\"too many results to unpack\", 2) end
    end
    if __n then F[5] = (F[5] or 0) + 1 end
    if d == -1 then
        R[a] = pack(x(nativeUnpack(y, 1, y[__COUNT_KEY__])))
    elseif d == 1 then
        R[a] = x(nativeUnpack(y, 1, y[__COUNT_KEY__]))
    else
        x(nativeUnpack(y, 1, y[__COUNT_KEY__]))
    end
    if __n then F[5] = F[5] - 1 end
    if __base then st.argc = __base end
end";

const TAILCALL: &str = "x, y = R[a], R[b]
if nativeGetfenv and x == nativeGetfenv and (y[__COUNT_KEY__] == 0 or y[1] == nil or y[1] == 1) then
    if not F[1] then F[1] = nativeGetfenv(F[2]) end
    local __e = F[1]
    F[1] = nil; F[2] = nil; F[3] = nil; st.n = base
    return __e
end
if x == F[2] then
    local nR, nV = bindParams(P, nativeUnpack(y, 1, y[__COUNT_KEY__]))
    R, V = nR, nV
    pc = 1
else
    if fnProto[x] == nil and not vmHelpers[x] then F[5] = (F[5] or 0) + 1 end
    local __r = pack(x(nativeUnpack(y, 1, y[__COUNT_KEY__])))
    F[1] = nil; F[2] = nil; F[3] = nil; st.n = base
    return nativeUnpack(__r, 1, __r[__COUNT_KEY__])
end";

const CLEARS: &str = "for x = 1, #a do
    R[a[x]] = nil
end";

const CALL_TEMPLATE: &str = "x = R[b]
if a ~= 0 then R[a] = nil end
if __INTERCEPT__ then
    if not F[1] then F[1] = nativeGetfenv(F[2]) end
    if d == -1 then
        R[a] = { [__COUNT_KEY__] = 1, F[1] }
    elseif d == 2 then
        R[a], R[a + 1] = F[1], nil
    elseif d == 1 then
        R[a] = F[1]
    end
else
    local __p = fnProto[x]
    local __n = __p == nil and not vmHelpers[x]
    if __n then F[5] = (F[5] or 0) + 1 end
    if d == -1 then
        R[a] = pack(__INVOKE__)
    elseif d == 2 then
        R[a], R[a + 1] = __INVOKE__
    elseif d == 1 then
        R[a] = __INVOKE__
    else
        __INVOKE__
    end
    if __n then F[5] = F[5] - 1 end
end";

const TAIL_CALL_TEMPLATE: &str = "x = R[a]
if __INTERCEPT__ then
    if not F[1] then F[1] = nativeGetfenv(F[2]) end
    local __e = F[1]
    F[1] = nil; F[2] = nil; F[3] = nil; st.n = base
    return __e
end
if x == F[2] then
    local nR, nV = __BIND__
    R, V = nR, nV
    pc = 1
else
    if fnProto[x] == nil and not vmHelpers[x] then F[5] = (F[5] or 0) + 1 end
    local __r = pack(__INVOKE__)
    F[1] = nil; F[2] = nil; F[3] = nil; st.n = base
    return nativeUnpack(__r, 1, __r[__COUNT_KEY__])
end";

fn call_body(arity: usize) -> String {
    let mut args = Vec::new();
    for i in 1..=arity {
        args.push(format!("R[c[{}]]", i));
    }
    let invocation = format!("x({})", args.join(", "));
    let intercept = if arity == 0 {
        "nativeGetfenv and x == nativeGetfenv".to_string()
    } else {
        "nativeGetfenv and x == nativeGetfenv and (R[c[1]] == nil or R[c[1]] == 1)".to_string()
    };
    CALL_TEMPLATE
        .replace("__INTERCEPT__", &intercept)
        .replace("__ARGC__", &arity.to_string())
        .replace("__INVOKE__", &invocation)
}

fn tail_call_body(arity: usize) -> String {
    let mut args = Vec::new();
    for i in 1..=arity {
        args.push(format!("R[b[{}]]", i));
    }
    let invocation = format!("x({})", args.join(", "));
    let intercept = if arity == 0 {
        "nativeGetfenv and x == nativeGetfenv".to_string()
    } else {
        "nativeGetfenv and x == nativeGetfenv and (R[b[1]] == nil or R[b[1]] == 1)".to_string()
    };
    let bind = if args.is_empty() {
        "bindParams(P)".to_string()
    } else {
        format!("bindParams(P, {})", args.join(", "))
    };
    TAIL_CALL_TEMPLATE
        .replace("__INTERCEPT__", &intercept)
        .replace("__BIND__", &bind)
        .replace("__INVOKE__", &invocation)
}

const CLEANUP: &str = "F[1] = nil; F[2] = nil; F[3] = nil; st.n = base; ";

const ITER_NEXT: &str = "x = R[a]
y = R[b]
z = R[c]
local __v1, __v2
if nativeNext and x == nativeNext then
    __v1, __v2 = nativeNext(y, z)
elseif nativeGetfenv and x == nativeGetfenv and (y == nil or y == 1) then
    if not F[1] then F[1] = nativeGetfenv(F[2]) end
    __v1, __v2 = F[1], nil
else
    local __p = fnProto[x]
    local __n = __p == nil and not vmHelpers[x]
    local __base
    if __p ~= nil then
        __base = st.argc or 0
        st.argc = __base + 2
        if st.argc > 1000000 then nativeError(\"too many results to unpack\", 2) end
    end
    if __n then F[5] = (F[5] or 0) + 1 end
    __v1, __v2 = x(y, z)
    if __n then F[5] = F[5] - 1 end
    if __base then st.argc = __base end
end
if __v1 == nil then
    pc = d[1]
else
    R[c] = __v1
    x = d[2]
    if x < 0 then R[-x] = { __v1 } else R[x] = __v1 end
    x = d[3]
    if x < 0 then R[-x] = { __v2 } else R[x] = __v2 end
    if d[4] ~= 0 then pc = d[4] end
end";

pub fn body(op: Op) -> Option<String> {
    let body = match op {
        Op::IterNext => ITER_NEXT.to_string(),
        Op::Call => CALL.to_string(),
        Op::TailCall => TAILCALL.to_string(),
        Op::ClearS => CLEARS.to_string(),
        Op::Return0 => format!("{}return", CLEANUP),
        Op::Return1 => format!("{}return R[a]", CLEANUP),
        Op::Return2 => format!("{}return R[a], R[b]", CLEANUP),
        Op::Return3 => format!("{}return R[a], R[b], R[c]", CLEANUP),
        Op::Call0 => call_body(0),
        Op::Call1 => call_body(1),
        Op::Call2 => call_body(2),
        Op::Call3 => call_body(3),
        Op::TailCall0 => tail_call_body(0),
        Op::TailCall1 => tail_call_body(1),
        Op::TailCall2 => tail_call_body(2),
        Op::TailCall3 => tail_call_body(3),
        _ => return None,
    };
    Some(body)
}
