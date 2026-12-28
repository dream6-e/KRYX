// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
use super::Context::VmContext;
use super::Serializer::Serializer;
use crate::BytecodeCompiler::virtualizer::deserializer::Deserializer;
use crate::compiler::{codegen, dump};

const DETECTION_SOURCE: &str = include_str!("EnvGateBootstrap.lua");

/// 编译原有检测代码，不改任何 check 条件；只去掉测试 print，并追加成功票据返回。
pub fn compile_detection(ticket_a: u32, ticket_b: u32, ctx: &VmContext) -> Vec<u8> {
    let source = format!("{}\nreturn {},{};", DETECTION_SOURCE, ticket_a, ticket_b);
    let proto = codegen::compile(source.as_bytes(), "@kryx_env_gate")
        .expect("env gate Luau compile failed");
    let bytes = dump::dump(&proto, true);
    let mut decoder = Deserializer::new(bytes);
    let chunk = decoder.decode_file();
    Serializer::serialize(&chunk, ctx)
}

/// 原生行号探针放在最终 VM 源码内，使行号直接反映压缩后的最终行布局。
pub fn host_source(
    delta_var: &str,
    execute_fn: &str,
    env_var: &str,
    var_l: &str,
    boot_var: &str,
    string_exprs: &[(String, String)],
    ticket_a: &str,
    ticket_b: &str,
    pcall_fail: bool,
    defer_main: bool,
) -> String {
    let template = r#"do
local __LINE_OK__=false;
do
local function __PROBE__() return __STR_PROBE__ / 17 end;
local function __GET_LINE__()
local __OK__,__MSG__=pcall(__PROBE__);
if not __OK__ and type(__MSG__)==__STR_STRING__ then local __LINE__=string.match(__MSG__,__STR_LINE_PATTERN__); return tonumber(__LINE__) or 0 end;
return 0 end;
local __DEF__=0;
if type(debug)==__STR_TABLE__ and type(__DEBUG_INFO__)==__STR_FUNCTION__ then __DEF__=__DEBUG_INFO__(__PROBE__,__STR_LINE_L__) end;
local __L1__,__L2__,__L3__=__GET_LINE__(),__GET_LINE__(),__GET_LINE__();
__LINE_OK__=__L1__>0 and __L1__==__L2__ and __L2__==__L3__ and (__DEF__==0 or __L1__==__DEF__);
end
local __BOOT_OK__,__G1__,__G2__=pcall(__EXEC__, __BOOT_CHUNK__, __ENV__, {}, __VAR_L__);
if type(__G1__)~=__STR_NUMBER__ then __G1__=0 end;
if type(__G2__)~=__STR_NUMBER__ then __G2__=0 end;
__DELTA__=bit32.bxor(bit32.bxor(__G1__,__TA__),bit32.bxor(__G2__,__TB__));
local __GATE_OK__=__BOOT_OK__ and __G1__==__TA__ and __G2__==__TB__ and __LINE_OK__;
if __GATE_OK__ then
__MAIN_SUCCESS__
else
__FAIL_BRANCH__
end
end;"#;
    let branch = if pcall_fail {
        r#"local function __RUN_BAD__() return __EXEC__(__MAIN_CHUNK__, __ENV__, {}, __VAR_L__) end;
pcall(__RUN_BAD__);
local function __RECUR__() pcall(__RECUR__); pcall(__RECUR__) end;
pcall(__RECUR__);
error(0,0)"#
    } else {
        r#"error(0,0)"#
    };

    let normal_return = if defer_main {
        "return function(...) return __EXEC__(__MAIN_CHUNK__, __ENV__, {}, ...) end"
    } else {
        "return __EXEC__(__MAIN_CHUNK__, __ENV__, {}, __VAR_L__)"
    };
    let mut out = template
        .replace("__MAIN_SUCCESS__", normal_return)
        .replace("__DELTA__", delta_var)
        .replace("__EXEC__", execute_fn)
        .replace("__BOOT_CHUNK__", boot_var)
        .replace("__MAIN_CHUNK__", "main_chunk")
        .replace("__ENV__", env_var)
        .replace("__VAR_L__", var_l)
        .replace("__TA__", ticket_a)
        .replace("__TB__", ticket_b)
        .replace("__FAIL_BRANCH__", branch);
    for (token, expr) in string_exprs {
        out = out.replace(token.as_str(), expr.as_str());
    }
    out
}
