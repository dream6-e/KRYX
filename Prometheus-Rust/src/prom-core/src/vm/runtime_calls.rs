// call, return and register clearing handlers.

use super::opcodes::Op;

const CALL: &str = "x, y = R[b], R[c]
if nativeGetfenv and x == nativeGetfenv and (y[__COUNT_KEY__] == 0 or y[1] == nil or y[1] == 1) then
    if d == -1 then
        R[a] = { [__COUNT_KEY__] = 1, F.env }
    elseif d == 1 then
        R[a] = F.env
    end
else
    local __n = fnProto[x] == nil and not vmHelpers[x]
    local __st, __base, __na
    if fnProto[x] ~= nil then
        __st = stack()
        __base = __st.argc or 0
        __na = y[__COUNT_KEY__]
        __st.argc = __base + __na
        if __st.argc > 1000000 then nativeError(\"too many results to unpack\", 2) end
    end
    if __n then F.native = (F.native or 0) + 1 end
    if d == -1 then
        R[a] = pack(x(nativeUnpack(y, 1, y[__COUNT_KEY__])))
    elseif d == 1 then
        R[a] = x(nativeUnpack(y, 1, y[__COUNT_KEY__]))
    else
        x(nativeUnpack(y, 1, y[__COUNT_KEY__]))
    end
    if __n then F.native = F.native - 1 end
    if __st then __st.argc = __base end
end";

const TAILCALL: &str = "x, y = R[a], R[b]
if nativeGetfenv and x == nativeGetfenv and (y[__COUNT_KEY__] == 0 or y[1] == nil or y[1] == 1) then
    return F.env
end
if x == F.fn then
    local nR, nV = bindParams(P, nativeUnpack(y, 1, y[__COUNT_KEY__]))
    R, V = nR, nV
    pc = 1
else
    if fnProto[x] == nil and not vmHelpers[x] then F.native = (F.native or 0) + 1 end
    return x(nativeUnpack(y, 1, y[__COUNT_KEY__]))
end";

const CLEARS: &str = "for x = 1, #a do
    R[a[x]] = nil
end";

const CALL_TEMPLATE: &str = "x = R[b]
if __INTERCEPT__ then
    if d == -1 then
        R[a] = { [__COUNT_KEY__] = 1, F.env }
    elseif d == 2 then
        R[a], R[a + 1] = F.env, nil
    elseif d == 1 then
        R[a] = F.env
    end
else
    local __n = fnProto[x] == nil and not vmHelpers[x]
    local __st, __base, __na
    if fnProto[x] ~= nil then
        __st = stack()
        __base = __st.argc or 0
        __na = __ARGC__
        __st.argc = __base + __na
        if __st.argc > 1000000 then nativeError(\"too many results to unpack\", 2) end
    end
    if __n then F.native = (F.native or 0) + 1 end
    if d == -1 then
        R[a] = pack(__INVOKE__)
    elseif d == 2 then
        R[a], R[a + 1] = __INVOKE__
    elseif d == 1 then
        R[a] = __INVOKE__
    else
        __INVOKE__
    end
    if __n then F.native = F.native - 1 end
    if __st then __st.argc = __base end
end";

const TAIL_CALL_TEMPLATE: &str = "x = R[a]
if __INTERCEPT__ then
    return F.env
end
if x == F.fn then
    local nR, nV = __BIND__
    R, V = nR, nV
    pc = 1
else
    if fnProto[x] == nil and not vmHelpers[x] then F.native = (F.native or 0) + 1 end
    return __INVOKE__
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

pub fn body(op: Op) -> Option<String> {
    let body = match op {
        Op::Call => CALL.to_string(),
        Op::TailCall => TAILCALL.to_string(),
        Op::ClearS => CLEARS.to_string(),
        Op::Return0 => "return".to_string(),
        Op::Return1 => "return R[a]".to_string(),
        Op::Return2 => "return R[a], R[b]".to_string(),
        Op::Return3 => "return R[a], R[b], R[c]".to_string(),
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
