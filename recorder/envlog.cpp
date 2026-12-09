// envlog - 通用 Luau 环境记录器（环境边界观测器）
// 不解析任何混淆器产物；只观察「脚本 ↔ 宿主环境」边界上的副作用，
// 通过 C++ 宿主层挂钩（而非 Lua 层代理表）记录实际运行逻辑。
// 任何混淆器最终都必须跨过这道边界产生效果，因此本记录器与具体混淆器无关。
//
// 用法: envlog [选项] <文件.lua>
//   --fuel SEC       看门狗时限（默认 15 秒，到点强制报错退出，防死循环反调试）
//   --jsonl PATH     JSONL 事件输出路径（默认 ./envlog.jsonl；--no-jsonl 关闭）
//   --no-callbacks   不自动触发作为参数传入的闭包（Connect / spawn 风格回调）
//   --verbose        额外记录属性读取 / 算术等高噪音事件
//   --quiet          不在 stdout 打印 "» KIND ..." 事件行（程序 stdout 仍可见）
#include <chrono>
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <string>
#include <vector>
#include <deque>
#include <unordered_map>
#include <unordered_set>
#include <cctype>
#include <memory>
#include <stdexcept>

#include "lua.h"
#include "lualib.h"
#include "Luau/Compiler.h"

// ==================== 全局状态 ====================
static FILE* g_jsonl = nullptr;
static bool g_quiet = false;
static bool g_verbose = false;
static bool g_noExec = false;   // --no-exec：loadstring/load 只记录源码并报错，不编译不执行
static bool g_debugHooks = false;   // --debug-hooks：合成 debug.sethook/gethook（record-only，永不触发 hook；可能改变反调试样本的分支选择）
static bool g_callbacks = true;
static long g_seq = 0;
static int g_varCounter = 0;      // vN 临时变量计数
static int g_proxyTag = 42;       // 记录器自有 userdata 标签
static int g_tableIds = 0, g_funcIds = 0, g_threadIds = 0, g_udIds = 0;
static std::unordered_map<const void*, int> g_ptrIds;

// 计时器（看门狗）
struct Watchdog {
    double startEpoch = 0.0;      // steady_clock
    double budgetSec = 15.0;
    bool fired = false;
};
static Watchdog g_watchdog;
static double nowSeconds() {
    using namespace std::chrono;
    return duration_cast<duration<double>>(steady_clock::now().time_since_epoch()).count();
}

// “显式 nil” 哨兵：lightuserdata 常量，用于区分“从未设置”和“被脚本设为 nil”
static const char kEnvlogSentinelStorage[] = "envlog.sentinel";
#define ENVLOG_SENTINEL ((void*)kEnvlogSentinelStorage)
static bool isSentinel(lua_State* L, int idx) {
    return lua_type(L, idx) == LUA_TLIGHTUSERDATA && lua_touserdata(L, idx) == ENVLOG_SENTINEL;
}

// registry 句柄
static const char* kPathsKey = "envlog.paths";   // proxy -> path 字符串
static const char* kSlotsKey = "envlog.slots";   // proxy -> 槽位表（读写自洽）
static const char* kCallbacksKey = "envlog.callbacks"; // 数组：待触发闭包
static const char* kProxyCacheKey = "envlog.proxycache"; // path -> 代理（驻留，保证宿主对象身份）
static int g_pathsRef = LUA_NOREF, g_slotsRef = LUA_NOREF, g_callbacksRef = LUA_NOREF;
static int g_origGlobalsRef = LUA_NOREF;         // 原始全局表（readonly）
static int g_envRef = LUA_NOREF;                 // 记录器环境代理表
static int g_envSnapshotRef = LUA_NOREF;          // getfenv 快照（普通表，共享引用；可被 pairs/next 迭代）
static int g_getgenvMemoRef = LUA_NOREF;          // getgenv 记忆化闭包
static int g_proxyMtRef = LUA_NOREF;             // 代理元表（可调用）
static int g_proxyObjMtRef = LUA_NOREF;          // 对象代理元表（真值+可索引+__namecall，不可裸调用，模拟真实 Roblox 对象）
static int g_debugOrigRef = LUA_NOREF, g_osOrigRef = LUA_NOREF;
static int g_callbackBudget = 24;
static long g_eventCount = 0;

// ==================== JSON / 文本工具 ====================
static void jsonEscape(std::string& out, const char* s, size_t len) {
    out += '"';
    for (size_t i = 0; i < len; i++) {
        unsigned char c = (unsigned char)s[i];
        switch (c) {
            case '"': out += "\\\""; break;
            case '\\': out += "\\\\"; break;
            case '\n': out += "\\n"; break;
            case '\r': out += "\\r"; break;
            case '\t': out += "\\t"; break;
            default:
                if (c < 0x20) {
                    char buf[8];
                    snprintf(buf, sizeof(buf), "\\u%04x", c);
                    out += buf;
                } else {
                    out += (char)c;
                }
        }
    }
    out += '"';
}
static void jsonEscape(std::string& out, const std::string& s) { jsonEscape(out, s.data(), s.size()); }

// detail 同时用作 stdout 伪代码行与 JSONL 的 data 字段（机器可解析为字符串）
static void logEvent(const char* kind, const std::string& detail) {
    g_seq++;
    g_eventCount++;
    if (!g_quiet) {
        fprintf(stdout, "» %-14s %s\n", kind, detail.c_str());
        fflush(stdout);
    }
    if (g_jsonl) {
        std::string esc;
        jsonEscape(esc, detail);
        fprintf(g_jsonl, "{\"seq\":%ld,\"kind\":\"%s\",\"data\":%s}\n", g_seq, kind, esc.c_str());
        fflush(g_jsonl);
    }
}

// ==================== 值渲染 ====================
static int ptrId(const void* p, int& counter) {
    auto it = g_ptrIds.find(p);
    if (it != g_ptrIds.end()) return it->second;
    int id = ++counter;
    g_ptrIds[p] = id;
    return id;
}

static bool strEscape(const char* s, size_t len, std::string& out) {
    out += '"';
    for (size_t i = 0; i < len; i++) {
        unsigned char c = (unsigned char)s[i];
        switch (c) {
            case '"': out += "\\\""; break;
            case '\\': out += "\\\\"; break;
            case '\n': out += "\\n"; break;
            case '\r': out += "\\r"; break;
            case '\t': out += "\\t"; break;
            default:
                if (c < 0x20 || c >= 0x7f) {
                    char buf[8];
                    snprintf(buf, sizeof(buf), "\\x%02x", c);
                    out += buf;
                } else out += (char)c;
        }
        if (out.size() > 220) { out += "…"; return true; }
    }
    out += '"';
    return false;
}

static std::string pathOfStack(lua_State* L, int idx);  // 前置声明

static std::string renderValue(lua_State* L, int idx) {
    idx = lua_absindex(L, idx);
    switch (lua_type(L, idx)) {
        case LUA_TNIL: return "nil";
        case LUA_TBOOLEAN: return lua_toboolean(L, idx) ? "true" : "false";
        case LUA_TNUMBER: {
            double n = lua_tonumber(L, idx);
            char buf[64];
            if (std::isfinite(n) && n == (double)(int64_t)n && std::fabs(n) < 1e15)
                snprintf(buf, sizeof(buf), "%lld", (long long)(int64_t)n);
            else
                snprintf(buf, sizeof(buf), "%.14g", n);
            return buf;
        }
        case LUA_TSTRING: {
            size_t len = 0;
            const char* s = lua_tolstring(L, idx, &len);
            std::string out;
            strEscape(s, len, out);
            return out;
        }
        case LUA_TTABLE: {
            int id = ptrId(lua_topointer(L, idx), g_tableIds);
            if (g_verbose) {
                // 浅层展开（≤6 键，仅字符串/数字/布尔值），便于阅读 CALL 参数
                std::string body;
                int count = 0;
                lua_pushnil(L);
                while (count < 6 && lua_next(L, idx) == 1) {
                    int kt = lua_type(L, -2);
                    int vt = lua_type(L, -1);
                    std::string kstr;
                    if (kt == LUA_TSTRING) kstr = std::string("[") + lua_tostring(L, -2) + "]=";
                    else if (kt == LUA_TNUMBER) { char kbuf[48]; snprintf(kbuf, sizeof(kbuf), "[%.14g]=", lua_tonumber(L, -2)); kstr = kbuf; }
                    else kstr = std::string("[?]=");
                    std::string vstr;
                    if (vt == LUA_TSTRING) {
                        size_t vl = 0;
                        const char* vs = lua_tolstring(L, -1, &vl);
                        vstr = vl <= 120 ? (std::string("\"") + (vs ? vs : "") + "\"") : (std::string("<string ") + std::to_string(vl) + "B>");
                    } else if (vt == LUA_TNUMBER) {
                        char nbuf[48]; snprintf(nbuf, sizeof(nbuf), "%.14g", lua_tonumber(L, -1)); vstr = nbuf;
                    } else if (vt == LUA_TBOOLEAN) {
                        vstr = lua_toboolean(L, -1) ? "true" : "false";
                    } else {
                        vstr = std::string("<") + lua_typename(L, vt) + ">";
                    }
                    if (!body.empty()) body += ", ";
                    body += kstr + vstr;
                    lua_pop(L, 1);
                    ++count;
                }
                return "table#" + std::to_string(id) + "{" + body + (count >= 6 ? ", …" : "") + "}";
            }
            return "table#" + std::to_string(id);
        }
        case LUA_TFUNCTION: {
            int id = ptrId(lua_topointer(L, idx), g_funcIds);
            return std::string(lua_iscfunction(L, idx) ? "Cfunction#" : "function#") + std::to_string(id);
        }
        case LUA_TUSERDATA: {
            // 记录器自己的代理 → 输出其表达式路径
            int tag = lua_userdatatag(L, idx);
            if (tag == g_proxyTag) return pathOfStack(L, idx);
            int id = ptrId(lua_topointer(L, idx), g_udIds);
            return "userdata#" + std::to_string(id);
        }
        case LUA_TTHREAD: {
            int id = ptrId(lua_topointer(L, idx), g_threadIds);
            return "thread#" + std::to_string(id);
        }
        default: return std::string(lua_typename(L, idx));
    }
}

static std::string renderArgs(lua_State* L, int from, int to) {
    std::string out;
    for (int i = from; i <= to; i++) {
        if (i > from) out += ", ";
        out += renderValue(L, i);
    }
    return out;
}

// ==================== 代理（通用虚拟对象） ====================
struct ProxyUD { int marker; };  // 仅用于尺寸/tag；路径存在 registry 表中

static void regPushTable(lua_State* L, const char* key) {
    // 取 registry 中名为 key 的表（setup 时创建）
    lua_pushstring(L, key);
    lua_rawget(L, LUA_REGISTRYINDEX);
}

static std::string pathOfStack(lua_State* L, int idx) {
    idx = lua_absindex(L, idx);
    regPushTable(L, kPathsKey);           // [.., paths]
    lua_pushvalue(L, idx);                // [.., paths, proxy]
    lua_rawget(L, -2);                    // [.., paths, path]
    size_t len = 0;
    const char* s = lua_tolstring(L, -1, &len);
    std::string result = s ? std::string(s, len) : std::string("?");
    lua_pop(L, 2);
    return result;
}

static void proxySetPath(lua_State* L, int proxyIdx, const std::string& path) {
    proxyIdx = lua_absindex(L, proxyIdx);
    regPushTable(L, kPathsKey);
    lua_pushvalue(L, proxyIdx);
    lua_pushlstring(L, path.data(), path.size());
    lua_rawset(L, -3);
    lua_pop(L, 1);
}

// 代理驻留：同一 path 永远返回同一 userdata（真实宿主对象的身份语义）
//   mtRef >= 0：使用该 registry 引用作元表；mtRef == -1：调用方随后自行设置元表（per-instance）
static int internProxy(lua_State* L, const std::string& path, int mtRef) {
    regPushTable(L, kProxyCacheKey);              // [.., cache]
    lua_pushlstring(L, path.data(), path.size()); // [.., cache, path]
    lua_rawget(L, -2);                            // [.., cache, proxy|nil]（键被弹出）
    if (!lua_isnil(L, -1)) { lua_remove(L, -2); return 1; }  // 去掉 cache，留下代理
    lua_pop(L, 1);                                // [.., cache]
    void* ud = lua_newuserdatatagged(L, sizeof(ProxyUD), g_proxyTag);
    ((ProxyUD*)ud)->marker = 0xEE;
    int udIdx = lua_gettop(L);                    // [.., cache, ud]
    proxySetPath(L, -1, path);
    lua_pushlstring(L, path.data(), path.size());
    lua_pushvalue(L, udIdx);                      // [.., cache, ud, path, ud]
    lua_rawset(L, -4);                            // cache[path] = ud
    if (mtRef >= 0) { lua_getref(L, mtRef); lua_setmetatable(L, udIdx); }
    lua_remove(L, -2);                            // [.., ud]
    return 1;
}

// 结果句柄：表达式过长时自动提升为 local vN，保证路径长度有界
static int makeResultHandle(lua_State* L, const std::string& expr) {
    std::string path = expr;
    if (expr.size() > 140) {
        std::string var = "v" + std::to_string(++g_varCounter);
        logEvent("ASSIGN", "local " + var + " = " + expr);
        path = var;
    }
    return internProxy(L, path, g_proxyMtRef);
}
// ==================== 用户定义 mock 画像（--mock 多次） ====================
// 语法：--mock name=nil | true | false | num:1.5 | str:文本 | fn:true | fn:false | fn:num:2.5 | obj | obj:成员,... | objx:成员,...
//   mock 优先于一切预置画像（stock/roblox/autovivify），但不覆盖脚本自己写入环境的键；
//   每次命中都记录 MOCK 事件（函数型 mock 每次调用也记录），绝不静默生效。
struct MockSpec {
    int kind = 0;        // 0 bool, 1 num, 2 str, 3 fn->bool, 4 fn->num, 5 nil, 6 obj（真值不可调用）
    bool boolean = false;
    double number = 0;
    std::string str, name;
    // kind==6（obj）时的成员白名单：
    //   memberMode==0 → 旧行为：任意键 auto-vivify 出真值子代理（不推荐，非 Roblox 语义）
    //   memberMode==1 → obj:a,b,c  ：白名单外成员读取返回 nil（记录 GET_PROP … => <nil member>）
    //   memberMode==2 → objx:a,b,c ：白名单外成员读取抛错 "<key> is not a valid member of <self>"
    //   成员名统一小写存储（Roblox 成员名大小写不敏感）
    int memberMode = 0;
    std::unordered_set<std::string> members;    // 全部已知成员（小写）
    std::unordered_set<std::string> fnMembers;  // 其中返回 function 的成员（如 GetService）
    // 固定返回值（任意嵌套）：成员名小写 → 返回值规格。例如
    //   --mock 'game=objx:fn:GetService=>objx(LocalPlayer=>objx(UserId=>num:1234567,Name=>str:LocalPlayer),fn:HttpGet)'
    // 表示每次调用 game.GetService(...) 都返回同一个 objx 对象（内部按路径驻留缓存）。
    // 注意：固定返回值与调用参数无关（Roblox 真机按 service 名返回不同对象——此限制见 README）。
    std::unordered_map<std::string, std::shared_ptr<MockSpec>> memberReturns;
    // kind==7（match 规格）：fn 成员按参数匹配返回不同对象
    std::vector<std::pair<std::string, MockSpec>> returnRules;
};
// ==================== --mock 值解析器（支持任意嵌套 obj/objx） ====================
// 语法（valueSpec，递归，深度上限 16）：
//   nil | true | false | num:N | str:S | fn | fn:true | fn:false | fn:num:N
//   | obj | obj(memberEntry,…) | objx(memberEntry,…)      （obj()=白名单外成员返回 nil；objx()=报错）
//   | obj:m1,m2 | objx:m1,m2                               （冒号形式兼容旧语法，等价括号形式）
// memberEntry := [fn:]name[=>valueSpec]   —— "fn:" 前缀=该成员是函数；"=>" 后为固定返回值（缺省=泛用子代理/真函数）
// 限制：str 值不能含 ',' '(' ')'；成员名不能含空白与 ',()=>'；固定返回值忽略调用参数
static std::string trimWs(const std::string& s) {
    size_t a = s.find_first_not_of(" \t\r\n");
    if (a == std::string::npos) return std::string();
    size_t b = s.find_last_not_of(" \t\r\n");
    return s.substr(a, b - a + 1);
}
static void toLowerStr(std::string& s) { for (char& c : s) c = (char)tolower((unsigned char)c); }
static std::vector<std::string> splitTopLevel(const std::string& s) {   // 顶层逗号切分（跟踪括号深度）
    std::vector<std::string> out;
    int depth = 0;
    size_t start = 0;
    for (size_t i = 0; i < s.size(); ++i) {
        char c = s[i];
        if (c == '(') ++depth;
        else if (c == ')') { if (depth == 0) throw std::runtime_error("括号不配对（多余的 ')'）"); --depth; }
        else if (c == ',' && depth == 0) { out.push_back(s.substr(start, i - start)); start = i + 1; }
    }
    if (depth != 0) throw std::runtime_error("括号不配对（缺少 ')'）");
    out.push_back(s.substr(start));
    return out;
}
static size_t findArrowTopLevel(const std::string& s) {   // 顶层 "=>" 位置；无则 npos
    int depth = 0;
    for (size_t i = 0; i + 1 < s.size(); ++i) {
        char c = s[i];
        if (c == '(') ++depth;
        else if (c == ')') { if (depth == 0) throw std::runtime_error("括号不配对（多余的 ')'）"); --depth; }
        else if (depth == 0 && c == '=' && s[i + 1] == '>') return i;
    }
    if (depth != 0) throw std::runtime_error("括号不配对（缺少 ')'）");
    return std::string::npos;
}
static MockSpec parseMockValue(const std::string& raw, int depth);
static void parseMemberEntry(MockSpec& spec, const std::string& raw, int depth) {
    if (depth > 16) throw std::runtime_error("嵌套过深（>16）");
    std::string s = trimWs(raw);
    if (s.empty()) throw std::runtime_error("空的成员项");
    bool isFn = false;
    if (s.rfind("fn:", 0) == 0) { isFn = true; s = trimWs(s.substr(3)); }
    size_t arrow = findArrowTopLevel(s);
    std::string name = s, valText;
    if (arrow != std::string::npos) {
        name = trimWs(s.substr(0, arrow));
        valText = trimWs(s.substr(arrow + 2));
        if (valText.empty()) throw std::runtime_error("'=>' 后缺少返回值规格：" + s);
    }
    name = trimWs(name);
    toLowerStr(name);
    for (char c : name) {
        if (c == ',' || c == '(' || c == ')' || c == '=' || c == '>' || isspace((unsigned char)c))
            throw std::runtime_error("非法成员名：" + name);
    }
    if (name.empty()) throw std::runtime_error("空成员名");
    spec.members.insert(name);
    if (isFn) spec.fnMembers.insert(name);
    if (arrow != std::string::npos)
        spec.memberReturns[name] = std::make_shared<MockSpec>(parseMockValue(valText, depth + 1));
}
static MockSpec parseMockValue(const std::string& raw, int depth) {
    if (depth > 16) throw std::runtime_error("嵌套过深（>16）");
    std::string s = trimWs(raw);
    if (s.empty()) throw std::runtime_error("空值");
    MockSpec spec;
    if (s == "nil") { spec.kind = 5; return spec; }
    if (s == "true" || s == "false") { spec.kind = 0; spec.boolean = (s == "true"); return spec; }
    if (s.rfind("num:", 0) == 0) { spec.kind = 1; spec.number = strtod(s.c_str() + 4, nullptr); return spec; }
    if (s.rfind("str:", 0) == 0) { spec.kind = 2; spec.str = s.substr(4); return spec; }
    if (s == "fn") { spec.kind = 3; spec.boolean = true; return spec; }
    if (s == "fn:true" || s == "fn:false") { spec.kind = 3; spec.boolean = (s == "fn:true"); return spec; }
    if (s.rfind("fn:num:", 0) == 0) { spec.kind = 4; spec.number = strtod(s.c_str() + 7, nullptr); return spec; }
    if (s.rfind("match(", 0) == 0 && s.size() > 7 && s.back() == ')') {
        // match(argpat=>value, ...)：按 renderArgs 里出现的 "argpat" 子串匹配；"*" = 兜底
        spec.kind = 7;
        std::string inner = s.substr(6, s.size() - 7);
        for (const auto& item : splitTopLevel(inner)) {
            size_t arrow = findArrowTopLevel(item);
            if (arrow == std::string::npos) throw std::runtime_error(std::string("match 规则缺少 '=>'：") + item);
            std::string pat = trimWs(item.substr(0, arrow));
            // 允许带引号的 argpat："Players"
            if (pat.size() >= 2 && pat.front() == '"' && pat.back() == '"') pat = pat.substr(1, pat.size() - 2);
            if (pat.empty()) throw std::runtime_error("match 规则参数名为空");
            spec.returnRules.emplace_back(std::move(pat), parseMockValue(trimWs(item.substr(arrow + 2)), depth + 1));
        }
        if (spec.returnRules.empty()) throw std::runtime_error("match 规则列表为空");
        return spec;
    }
    if (s == "obj") { spec.kind = 6; spec.memberMode = 0; return spec; }
    bool paren = (s.size() > 5 && (s.rfind("objx(", 0) == 0 || s.rfind("obj(", 0) == 0) && s.back() == ')');
    bool colon = (s.rfind("objx:", 0) == 0 || s.rfind("obj:", 0) == 0);
    if (paren || colon) {
        bool errMode = s[3] == 'x';
        std::string inner = paren ? s.substr(errMode ? 5 : 4, s.size() - (errMode ? 5 : 4) - 1)
                                  : s.substr(errMode ? 5 : 4);
        spec.kind = 6; spec.memberMode = errMode ? 2 : 1;
        for (const auto& item : splitTopLevel(inner)) parseMemberEntry(spec, item, depth + 1);
        if (spec.members.empty()) throw std::runtime_error("obj/objx 成员列表为空");
        return spec;
    }
    throw std::runtime_error("无法解析的值：" + s);
}

static bool getSlots(lua_State* L, int proxyIdx, bool create) {
    proxyIdx = lua_absindex(L, proxyIdx);
    regPushTable(L, kSlotsKey);
    int tbl = lua_gettop(L);
    lua_pushvalue(L, proxyIdx);
    lua_rawget(L, tbl);                       // [.., tbl, slots|nil]
    if (!lua_isnil(L, -1)) { lua_remove(L, tbl); return true; }   // [.., slots]
    lua_pop(L, 1);                            // [.., tbl]
    if (!create) { lua_pop(L, 1); return false; }
    lua_pushvalue(L, proxyIdx);
    lua_newtable(L);                          // [.., tbl, proxy, {}]
    lua_rawset(L, tbl);                       // tbl[proxy] = {} → [.., tbl]
    lua_pushvalue(L, proxyIdx);
    lua_rawget(L, tbl);                       // [.., tbl, slots]
    lua_remove(L, tbl);                       // [.., slots]
    return true;
}

// 便捷构造：路径追加子段
static std::string childPath(const std::string& p, const char* key) {
    bool ident = key && *key;
    if (ident) for (const char* c = key; *c; c++) {
        unsigned char ch = (unsigned char)*c;
        bool ok = (isalnum(ch) || ch == '_') && (c == key ? !isdigit(ch) : true);
        if (!ok) { ident = false; break; }
    }
    if (ident) return p + "." + key;
    std::string q = p; q += "["; q += key ? key : "?"; q += "]"; return q;
}

// 注册闭包回调（Connect / spawn 风格），稍后由主流程自动触发
static void registerCallbackArg(lua_State* L, int argIdx, const std::string& owner) {
    if (!lua_isfunction(L, argIdx)) return;
    regPushTable(L, kCallbacksKey);
    lua_pushvalue(L, argIdx);
    int n = (int)lua_objlen(L, -2) + 1;
    lua_rawseti(L, -2, n);
    // 附带 owner 信息（存到路径表：以函数本身为 key）
    regPushTable(L, kPathsKey);
    lua_pushvalue(L, argIdx);
    std::string tag = "callback<=" + owner;
    lua_pushlstring(L, tag.data(), tag.size());
    lua_rawset(L, -3);
    lua_pop(L, 2);
}

static int proxyIndex(lua_State* L) {
    int self = 1, key = 2;
    // 1) 先查槽位表（读己写）
    if (getSlots(L, self, false)) {
        lua_pushvalue(L, key);
        lua_rawget(L, -2);          // [.., slots, value]
        if (isSentinel(L, -1)) { lua_pop(L, 2); lua_pushnil(L); return 1; }
        if (!lua_isnil(L, -1)) { lua_remove(L, -2); return 1; }
        lua_pop(L, 2);
    }
    // 2) 否则派生子代理
    std::string base = pathOfStack(L, self);
    std::string child;
    if (lua_type(L, key) == LUA_TSTRING) {
        size_t klen = 0;
        const char* k = lua_tolstring(L, key, &klen);
        child = childPath(base, std::string(k, klen).c_str());
    } else {
        child = base + "[" + renderValue(L, key) + "]";
    }
    if (g_verbose) logEvent("GET_PROP", child);
    return makeResultHandle(L, child);
}

static int proxyNewIndex(lua_State* L) {
    int self = 1, key = 2, value = 3;
    std::string base = pathOfStack(L, self);
    std::string rendered = renderValue(L, value);
    std::string lhs;
    if (lua_type(L, key) == LUA_TSTRING) {
        size_t klen = 0;
        const char* k = lua_tolstring(L, key, &klen);
        lhs = childPath(base, std::string(k, klen).c_str());
    } else {
        lhs = base + "[" + renderValue(L, key) + "]";
    }
    logEvent("SET_PROP", lhs + " = " + rendered);
    // 写入槽位表，保证后续读取得到一致值
    getSlots(L, self, true);
    lua_pushvalue(L, key);
    if (lua_type(L, value) == LUA_TNIL) lua_pushlightuserdata(L, ENVLOG_SENTINEL);
    else lua_pushvalue(L, value);
    lua_rawset(L, -3);
    lua_pop(L, 1);
    return 0;
}

// ===== 伪造 HTTP 响应（--http-response） =====
// 目标：样本调用 game:HttpGet(url)（或 HttpService:HttpGet/HttpPost）时，
// 返回注入的本地假响应字符串而不是代理——样本因此把“远程脚本”交给 loadstring/load，
// 记录器正常记录并 ENVLOG_DUMP 落盘完整“源码”。注意：落盘的是注入的假内容，
// 真实远端载荷无法在离线环境取得，也不应被获取/执行。
static std::string g_httpResponseBody;      // 假响应正文（--http-response 指定的文件内容）
static bool g_httpResponseSet = false;
static bool isHttpSink(const std::string& path) {
    std::string p = path;
    for (char& c : p) c = (char)tolower((unsigned char)c);
    static const char* sinks[] = { ".httpget", ".httppost" };
    for (const char* s : sinks) {
        size_t n = strlen(s);
        if (p.size() >= n && p.compare(p.size() - n, n, s) == 0) return true;
    }
    return false;
}
// 命中 HTTP sink 且设置了 --http-response：记录 HTTP_GET 事件并压入假响应字符串；返回 true
static bool injectHttpResponse(lua_State* L, const std::string& expr) {
    if (!g_httpResponseSet) return false;
    logEvent("HTTP_GET", expr + " => <fake " + std::to_string(g_httpResponseBody.size()) + " bytes>");
    lua_pushlstring(L, g_httpResponseBody.data(), g_httpResponseBody.size());
    return true;
}

// 通用：为「调用」生成表达式并登记闭包参数
static int finishCall(lua_State* L, int baseArg, const std::string& expr) {
    for (int i = baseArg, n = lua_gettop(L); i <= n; i++) registerCallbackArg(L, i, expr);
    logEvent("CALL", expr);
    return makeResultHandle(L, expr);
}

static int proxyCall(lua_State* L) {
    int n = lua_gettop(L);
    std::string self = pathOfStack(L, 1);
    std::string expr = self + "(" + renderArgs(L, 2, n) + ")";
    if (g_verbose) logEvent("PROXYCALL", expr);
    if (isHttpSink(self) && injectHttpResponse(L, expr)) return 1;   // 假响应
    return finishCall(L, 2, expr);
}

static int proxyNamecall(lua_State* L) {
    int n = lua_gettop(L);
    int atom = 0;
    const char* method = lua_namecallatom(L, &atom);
    std::string self = pathOfStack(L, 1);
    std::string args = renderArgs(L, 2, n);
    std::string expr = self + ":" + (method ? method : "?") + "(" + args + ")";
    if (g_verbose) logEvent("NAMECALL", expr);
    if (isHttpSink(self + "." + (method ? method : "")) && injectHttpResponse(L, expr)) return 1;
    return finishCall(L, 2, expr);
}

#define DEFOP(name, opStr)                                                  \
    static int proxy_ar_##name(lua_State* L) {                              \
        std::string a = renderValue(L, 1);                                  \
        std::string b = renderValue(L, 2);                                  \
        if (g_verbose) logEvent("ARITH_ERR", "(" + a + " " opStr " " + b + ")"); \
        lua_pushstring(L, "attempt to perform arithmetic on a userdata value"); \
        lua_error(L);                                                       \
        return 0; /* 不可达 */                                              \
    }
DEFOP(add, "+") DEFOP(sub, "-") DEFOP(mul, "*") DEFOP(div, "/")
DEFOP(mod, "%") DEFOP(pow, "^") DEFOP(idiv, "//")

static int proxyUnm(lua_State* L) {
    logEvent("UNM_ERR", renderValue(L, 1));
    lua_pushstring(L, "attempt to perform arithmetic on a userdata value");
    lua_error(L);
    return 0; // 不可达
}
static int proxyLen(lua_State* L) {
    if (g_verbose) logEvent("LEN", renderValue(L, 1));
    // 真实 Roblox 中 Instance/userdata 不支持 #，取长度会直接报错（会被脚本的 pcall 捕获）
    // 之前静默返回 0 会污染脚本的解码常量，故改为抛出同语义错误
    lua_pushstring(L, "attempt to get length of a userdata value");
    lua_error(L);
    return 0; // 不可达
}
static int proxyConcat(lua_State* L) {
    if (g_verbose) logEvent("CONCAT_ERR", renderValue(L, 1) + " .. " + renderValue(L, 2));
    lua_pushstring(L, "attempt to concatenate a userdata value");
    lua_error(L);
    return 0; // 不可达
}
// 真实 userdata 的默认相等 = 引用相等（同一 userdata 指针）
static int proxyEq(lua_State* L) {
    bool eq = lua_topointer(L, 1) == lua_topointer(L, 2);
    if (g_verbose) logEvent("EQ", renderValue(L, 1) + " == " + renderValue(L, 2) + " => " + (eq ? "true" : "false"));
    lua_pushboolean(L, eq ? 1 : 0);
    return 1;
}
// 真实 userdata 无 __lt/__le → 比较报错
static int proxyLt(lua_State* L) {
    lua_pushstring(L, "attempt to compare two userdata values");
    lua_error(L);
    return 0; // 不可达
}
static int proxyLe(lua_State* L) {
    lua_pushstring(L, "attempt to compare two userdata values");
    lua_error(L);
    return 0; // 不可达
}
static int proxyTostring(lua_State* L) {
    std::string p = pathOfStack(L, 1);
    if (g_verbose) logEvent("TOSTRING", p);
    lua_pushlstring(L, p.data(), p.size());
    return 1;
}
static int proxyIter(lua_State* L) {
    std::string p = pathOfStack(L, 1);
    logEvent("ITERATE_ERR", p);
    lua_pushstring(L, "attempt to iterate a userdata value");
    lua_error(L);
    return 0; // 不可达
}


// obj 的“方法成员”返回的真函数：调用记录 CALL 事件，返回可调用子代理
static std::deque<std::string> g_nameKeep;   // 方法路径的稳定存储（deque 不失效既有元素）
static int objMethodFn(lua_State* L) {
    const std::string* child = (const std::string*)lua_touserdata(L, lua_upvalueindex(1));
    std::string args = renderArgs(L, 1, lua_gettop(L));
    std::string expr = (child ? *child : std::string("?")) + "(" + args + ")";
    logEvent("CALL", expr);
    if (child && isHttpSink(*child) && injectHttpResponse(L, expr)) return 1;
    return makeResultHandle(L, expr);
}

static int mockCallFn(lua_State* L);
static int makeObjectHandle(lua_State* L, const std::string& path, const MockSpec* spec);
// 按规格压入值（标量/对象/fn常量）；对象按路径驻留
static int pushSpecValue(lua_State* L, const std::string& path, const MockSpec& ret) {
    switch (ret.kind) {
        case 0: lua_pushboolean(L, ret.boolean); return 1;
        case 1: lua_pushnumber(L, ret.number); return 1;
        case 2: lua_pushlstring(L, ret.str.data(), ret.str.size()); return 1;
        case 5: lua_pushnil(L); return 1;
        case 6: return makeObjectHandle(L, path, &ret);
        default: {   // 3/4：常量假函数（与 pushMock 同构，日志 MOCK 事件）
            static std::deque<MockSpec> slots;
            slots.push_back(ret);
            lua_pushlightuserdata(L, (void*)&slots.back());
            lua_pushcclosure(L, &mockCallFn, path.c_str(), 1);
            return 1;
        }
    }
}
// 带固定返回值的 fn 成员：调用时压入 memberReturns 规格
static int objSpecFn(lua_State* L) {
    const MockSpec* ret = (const MockSpec*)lua_touserdata(L, lua_upvalueindex(1));
    const char* child = lua_tostring(L, lua_upvalueindex(2));
    std::string childStr = child ? std::string(child) : std::string("?");
    std::string args = renderArgs(L, 1, lua_gettop(L));
    logEvent("CALL", childStr + "(" + args + ") => <mock ret>");
    if (!ret) { lua_pushnil(L); return 1; }
    if (ret->kind == 7) {   // 按参数匹配返回不同对象（"*" 兜底；均不匹配 → nil）
        const MockSpec* chosen = nullptr;
        const MockSpec* def = nullptr;
        std::string chosenPat;
        for (const auto& rule : ret->returnRules) {
            if (rule.first == "*") { def = &rule.second; continue; }
            std::string quoted = "\"" + rule.first + "\"";
            if (args.find(quoted) != std::string::npos) { chosen = &rule.second; chosenPat = rule.first; break; }
        }
        if (!chosen) { chosen = def; if (def) chosenPat = "*"; }
        if (!chosen) { lua_pushnil(L); return 1; }
        // match 返回按命中规则驻留，避免不同规则的返回对象共享驻留路径
        std::string rpath = childStr + "[" + chosenPat + "]";
        return pushSpecValue(L, rpath, *chosen);
    }
    return pushSpecValue(L, childStr, *ret);
}

// obj 白名单语义的 __namecall：与 objIndex 行为一致（成员校验/固定返回值/match）
static int objNamecall(lua_State* L) {
    const MockSpec* spec = (const MockSpec*)lua_touserdata(L, lua_upvalueindex(1));
    int atom = 0;
    const char* method = lua_namecallatom(L, &atom);
    std::string base = pathOfStack(L, 1);
    std::string kStr = method ? std::string(method) : std::string("?");
    std::string kLower = kStr;
    toLowerStr(kLower);
    if (spec->memberMode != 0 && spec->members.count(kLower) == 0) {
        if (spec->memberMode == 2) {
            if (g_verbose) logEvent("GET_PROP", base + "." + kStr + " => <member error>");
            std::string msg = kStr + " is not a valid member of " + base;
            lua_pushlstring(L, msg.data(), msg.size());
            lua_error(L);
            return 0;
        }
        if (g_verbose) logEvent("GET_PROP", base + "." + kStr + " => <nil member>");
        lua_pushnil(L);
        return 1;   // 与 pcall(fn(...)) 里 nil 被调用语义一致（attempt to call a nil value）
    }
    std::string args = renderArgs(L, 2, lua_gettop(L));
    std::string expr = base + ":" + kStr + "(" + args + ")";
    std::string child = childPath(base, kStr.c_str());
    auto rit = spec->memberReturns.find(kLower);
    if (rit != spec->memberReturns.end()) {
        MockSpec* ret = rit->second.get();
        logEvent("CALL", expr + " => <mock ret>");
        if (ret->kind == 7) {
            const MockSpec* chosen = nullptr;
            const MockSpec* def = nullptr;
            std::string chosenPat;
            for (const auto& rule : ret->returnRules) {
                if (rule.first == "*") { def = &rule.second; continue; }
                std::string quoted = "\"" + rule.first + "\"";
                if (args.find(quoted) != std::string::npos) { chosen = &rule.second; chosenPat = rule.first; break; }
            }
            if (!chosen) { chosen = def; if (def) chosenPat = "*"; }
            if (!chosen) { lua_pushnil(L); return 1; }
            // match 返回按命中规则驻留（不同规则 → 不同对象身份），避免与固定返回值的 “game.GetService” 驻留冲突
            std::string rpath = child + "[" + chosenPat + "]";
            return pushSpecValue(L, rpath, *chosen);
        }
        return pushSpecValue(L, child, *ret);
    }
    if (spec->fnMembers.count(kLower) != 0) {
        logEvent("CALL", expr);
        return makeResultHandle(L, expr);
    }
    if (g_verbose) logEvent("GET_PROP", child);
    logEvent("CALL", expr);
    return makeResultHandle(L, expr);
}

// obj 成员白名单 __index：spec 通过 lightuserdata upvalue 传入（deque 保证地址稳定）
static int objIndex(lua_State* L) {
    const MockSpec* spec = (const MockSpec*)lua_touserdata(L, lua_upvalueindex(1));
    const char* key = lua_tostring(L, 2);
    std::string base = pathOfStack(L, 1);
    std::string kStr = key ? std::string(key) : std::string("<?>");
    std::string kLower = kStr;
    for (char& c : kLower) c = (char)tolower((unsigned char)c);
    if (spec->memberMode != 0 && spec->members.count(kLower) == 0) {
        if (spec->memberMode == 2) {
            if (g_verbose) logEvent("GET_PROP", base + "." + kStr + " => <member error>");
            std::string msg = kStr + " is not a valid member of " + base;
            lua_pushlstring(L, msg.data(), msg.size());
            lua_error(L);
            return 0; // 不可达
        }
        logEvent("GET_PROP", base + "." + kStr + " => <nil member>");
        lua_pushnil(L);
        return 1;
    }
    std::string child = childPath(base, kStr.c_str());
    if (g_verbose) logEvent("GET_PROP", child);
    auto rit = spec->memberReturns.find(kLower);
    if (rit != spec->memberReturns.end()) {
        MockSpec* ret = rit->second.get();   // 驻留于 spec 的 deque；指针稳定
        if (spec->fnMembers.count(kLower) != 0) {
            g_nameKeep.push_back(child);     // child 串本身不再需要（upvalue 2 携带），仅保活无害
            lua_pushlightuserdata(L, (void*)ret);
            lua_pushstring(L, child.c_str());
            lua_pushcclosure(L, &objSpecFn, child.c_str(), 2);
            return 1;
        }
        return pushSpecValue(L, child, *ret);
    }
    if (spec->fnMembers.count(kLower) != 0) {
        g_nameKeep.push_back(child);
        lua_pushlightuserdata(L, (void*)&g_nameKeep.back());
        lua_pushcclosure(L, &objMethodFn, child.c_str(), 1);
        return 1;
    }
    return makeResultHandle(L, child);
}

// 对象代理（不可裸调用）：用于 mock kind=obj，模拟真实 Roblox 对象（Enum/game 等）
//   spec==nullptr 或 memberMode==0 → 共享元表（旧行为）；否则为 per-instance 元表（成员白名单）
static std::deque<MockSpec> g_specKeep;   // obj 白名单 spec 的稳定存储
static int makeObjectHandle(lua_State* L, const std::string& path, const MockSpec* spec = nullptr) {
    // 先查缓存：同一对象路径只创建一次（无论 memberMode）
    regPushTable(L, kProxyCacheKey);
    lua_pushlstring(L, path.data(), path.size());
    lua_rawget(L, -2);                            // [.., cache, proxy|nil]（键被弹出）
    if (!lua_isnil(L, -1)) { lua_remove(L, -2); return 1; }
    lua_pop(L, 1);                                // [.., cache]
    void* ud = lua_newuserdatatagged(L, sizeof(ProxyUD), g_proxyTag);
    ((ProxyUD*)ud)->marker = 0xEE;
    int udIdx = lua_gettop(L);                    // [.., cache, ud]
    proxySetPath(L, -1, path);
    lua_pushlstring(L, path.data(), path.size());
    lua_pushvalue(L, udIdx);
    lua_rawset(L, -4);                            // cache[path] = ud
    lua_remove(L, -2);                            // [.., ud]
    if (spec && spec->memberMode != 0) {
        g_specKeep.push_back(*spec);            // deque：push_back 不失效既有元素地址
        MockSpec* keep = &g_specKeep.back();
        // per-instance 元表：__index 携带白名单闭包，其余与共享 obj 元表一致
        lua_newtable(L);
        int mt = lua_gettop(L);
        lua_pushlightuserdata(L, keep);
        lua_pushcclosure(L, &objIndex, "objIndex", 1);
        lua_setfield(L, mt, "__index");
        lua_pushlightuserdata(L, (void*)keep);
        lua_pushcclosure(L, &objNamecall, "objNamecall", 1);
        lua_setfield(L, mt, "__namecall");
        lua_pushcfunction(L, &proxyLen, "len");
        lua_setfield(L, mt, "__len");
        lua_pushcfunction(L, &proxyUnm, "unm");
        lua_setfield(L, mt, "__unm");
        lua_pushcfunction(L, &proxyConcat, "concat");
        lua_setfield(L, mt, "__concat");
        lua_pushcfunction(L, &proxyEq, "eq");
        lua_setfield(L, mt, "__eq");
        lua_pushcfunction(L, &proxyLt, "lt");
        lua_setfield(L, mt, "__lt");
        lua_pushcfunction(L, &proxyLe, "le");
        lua_setfield(L, mt, "__le");
        lua_pushcfunction(L, &proxyTostring, "tostring");
        lua_setfield(L, mt, "__tostring");
        lua_pushstring(L, "__metatable");
        lua_pushboolean(L, 0);
        lua_rawset(L, mt);
        lua_setmetatable(L, -2);
        return 1;
    }
    lua_getref(L, g_proxyObjMtRef);
    lua_setmetatable(L, -2);
    return 1;
}


static std::unordered_map<std::string, MockSpec> g_mocks;
static int mockCallFn(lua_State* L) {
    const MockSpec* spec = (const MockSpec*)lua_touserdata(L, lua_upvalueindex(1));
    std::string args = renderArgs(L, 1, lua_gettop(L));
    if (spec->kind == 3) {
        lua_pushboolean(L, spec->boolean);
        logEvent("MOCK", spec->name + "(" + args + ") => " + (spec->boolean ? "true" : "false"));
    } else {
        lua_pushnumber(L, spec->number);
        logEvent("MOCK", spec->name + "(" + args + ") => " + std::to_string(spec->number));
    }
    return 1;
}
static int pushMock(lua_State* L, const MockSpec& spec) {
    switch (spec.kind) {
        case 0: lua_pushboolean(L, spec.boolean); logEvent("MOCK", spec.name + " => " + (spec.boolean ? "true" : "false")); return 1;
        case 1: lua_pushnumber(L, spec.number);   logEvent("MOCK", spec.name + " => num:" + std::to_string(spec.number)); return 1;
        case 2: lua_pushlstring(L, spec.str.data(), spec.str.size()); logEvent("MOCK", spec.name + " => str:" + spec.str); return 1;
        case 5: lua_pushnil(L);                   logEvent("MOCK", spec.name + " => nil"); return 1;
        case 6: {
            const char* tag = spec.memberMode == 0 ? "<obj auto-vivify>" : (spec.memberMode == 1 ? "<obj strict-nil>" : "<obj strict-err>");
            logEvent("MOCK", spec.name + " => " + tag);
            return makeObjectHandle(L, spec.name, &spec);
        }
        default: {
            static std::deque<MockSpec> slots;     // MockSpec 含 std::string；deque 保证指针稳定
            slots.push_back(spec);
            lua_pushlightuserdata(L, (void*)&slots.back());
            lua_pushcclosure(L, &mockCallFn, spec.name.c_str(), 1);
            logEvent("MOCK", spec.name + " => <mock fn>");
            return 1;
        }
    }
}
static void parseMockArg(const char* arg) {
    std::string s(arg ? arg : "");
    size_t eq = s.find('=');
    if (eq == std::string::npos) { fprintf(stderr, "envlog: --mock 格式: name=nil|true|false|num:N|str:S|fn[:true|:false|:num:N]|obj[:…|()形式，可嵌套]|objx:…\n"); exit(2); }
    std::string name = trimWs(s.substr(0, eq)), val = trimWs(s.substr(eq + 1));
    if (name.empty()) { fprintf(stderr, "envlog: --mock 名称为空\n"); exit(2); }
    MockSpec spec;
    try { spec = parseMockValue(val, 0); }
    catch (const std::runtime_error& e) { fprintf(stderr, "envlog: --mock 解析错误（值 \"%s\"）: %s\n", val.c_str(), e.what()); exit(2); }
    spec.name = name;
    g_mocks[name] = std::move(spec);
}

// ==================== 通用透传包装器 ====================
// 两个变体：
//   wrapperThrow     直接 lua_call 原始函数（错误按原语义上抛，保持脚本可观察行为）
//   wrapperProtected 以 lua_pcall 调原始函数并捕获结果（用于日志），错误折叠为 false+err
//  levelShiftArg>0 时，若该参数为数字则 +1，补偿我们引入的一层 C 帧（getfenv/error 等后端按帧号定位）
struct WrapSpec {
    const char* kind;
    int levelShiftArg;   // 1-based 参数位；0 表示不偏移
    bool protectedCall;  // true → wrapperProtected
    bool logResult;      // 是否记录返回值
    const char* argNote; // 附加说明（可为空）
};
struct WrapBox { int tableRef; const char* key; const WrapSpec* spec; };

// 静态规格表
static const WrapSpec SPEC_PRINT   { "PRINT",          0, false, false, nullptr };
static const WrapSpec SPEC_WARN    { "WARN",           0, false, false, nullptr };
static const WrapSpec SPEC_PCALL   { "PCALL",          0, true,  true,  nullptr };
static const WrapSpec SPEC_XPCALL  { "XPCALL",         0, true,  true,  nullptr };
static const WrapSpec SPEC_ERROR   { "ERROR",          2, false, false, nullptr };
static const WrapSpec SPEC_GETFENV { "GETFENV",        1, true,  true,  nullptr };
static const WrapSpec SPEC_SETFENV { "SETFENV",        1, false, false, nullptr };
static const WrapSpec SPEC_GETMT   { "GETMETATABLE",   0, true,  true,  nullptr };
static const WrapSpec SPEC_SETMT   { "SETMETATABLE",   0, false, false, nullptr };
static const WrapSpec SPEC_RAWGET  { "RAWOP",          0, true,  true,  "rawget" };
static const WrapSpec SPEC_RAWSET  { "RAWOP",          0, false, false, "rawset" };
static const WrapSpec SPEC_RAWEQ   { "RAWOP",          0, true,  true,  "rawequal" };
static const WrapSpec SPEC_RAWLEN  { "RAWOP",          0, true,  true,  "rawlen" };
static const WrapSpec SPEC_GC      { "COLLECTGARBAGE", 0, false, false, nullptr };
static const WrapSpec SPEC_DBGINFO { "DEBUG_INFO",     1, true,  true,  nullptr }; // 仅当 arg1 为数字时偏移
static const WrapSpec SPEC_DBGGETINFO { "DEBUG_GETINFO", 1, true, true,  nullptr };
static const WrapSpec SPEC_DBGGETLOCAL{ "DEBUG_GETLOCAL", 1, true, true,  nullptr };
static const WrapSpec SPEC_DBGGETUPVALUE { "DEBUG_GETUPVALUE", 0, true, true, nullptr };
static const WrapSpec SPEC_DBGSETLOCAL { "DEBUG_SETLOCAL", 1, false, false, nullptr };
static const WrapSpec SPEC_DBGSETHOOK  { "DEBUG_SETHOOK",  0, false, false, nullptr };
static const WrapSpec SPEC_DBGGETHOOK  { "DEBUG_GETHOOK",  0, true,  true,  nullptr };
static const WrapSpec SPEC_DBGTRACEBACK{ "DEBUG_TRACEBACK", 0, true, true,  nullptr };
static const WrapSpec SPEC_OSTIME  { "OS",  0, true,  true, "os.time" };
static const WrapSpec SPEC_OSCLOCK { "OS",  0, true,  true, "os.clock" };
static const WrapSpec SPEC_OSDATE  { "OS",  0, true,  true, "os.date" };
static const WrapSpec SPEC_OSDIFF  { "OS",  0, true,  true, "os.difftime" };

static std::string renderReturns(lua_State* L, int from) {
    std::string out;
    int n = lua_gettop(L);
    for (int i = from; i <= n; i++) {
        if (i > from) out += ", ";
        out += renderValue(L, i);
    }
    return out;
}

static void buildOrigCall(lua_State* L, const WrapBox* box) {
    int nargs = lua_gettop(L);
    // 偏移参数
    if (box->spec->levelShiftArg > 0) {
        int j = box->spec->levelShiftArg;
        if (j <= nargs && lua_type(L, j) == LUA_TNUMBER) {
            double v = lua_tonumber(L, j) + 1.0;
            lua_pushnumber(L, v);
            lua_replace(L, j);
        }
    }
    // 先渲染参数（此后栈结构会被改写）
    std::string argstr = renderArgs(L, 1, nargs);
    // 压入原始表/函数（按 tableRef+key）
    lua_getref(L, box->tableRef);                 // .., table
    lua_pushstring(L, box->key);
    lua_rawget(L, -2);                            // .., table, fn
    lua_remove(L, nargs + 1);                     // 移除 table → [args..., fn]
    // 把 fn 挪到最底部： [fn, args...]
    lua_insert(L, 1);
    logEvent(box->spec->kind, std::string(box->key) + "(" + argstr + ")");
}

// 直接型（不捕获结果）
static int wrapperThrow(lua_State* L) {
    const WrapBox* box = (const WrapBox*)lua_touserdata(L, lua_upvalueindex(1));
    buildOrigCall(L, box);   // [fn, args...]
    int nargs = lua_gettop(L) - 1;
    lua_call(L, nargs, LUA_MULTRET);
    return lua_gettop(L);
}

// 保护型（捕获结果用于日志）
static int wrapperProtected(lua_State* L) {
    const WrapBox* box = (const WrapBox*)lua_touserdata(L, lua_upvalueindex(1));
    std::string argstr = renderArgs(L, 1, lua_gettop(L));
    buildOrigCall(L, box);   // [fn, args...]
    int nargs = lua_gettop(L) - 1;
    int status = lua_pcall(L, nargs, LUA_MULTRET, 0);
    std::string ret = renderReturns(L, 1);
    if (status != 0) {
        // 原始函数自身抛错：保持原语义——把错误对象原样上抛给脚本的 pcall
        logEvent("RET", "!err (rethrow): " + ret);
        lua_error(L);
    }
    logEvent("RET", "=> " + ret);
    return lua_gettop(L);
}

static void pushWrapper(lua_State* L, int tableRef, const char* key, const WrapSpec* spec, const char* debugName) {
    static std::deque<WrapBox> boxes;
    boxes.push_back(WrapBox{tableRef, key, spec});
    lua_pushlightuserdata(L, (void*)&boxes.back());
    if (spec->protectedCall)
        lua_pushcclosure(L, &wrapperProtected, debugName, 1);
    else
        lua_pushcclosure(L, &wrapperThrow, debugName, 1);
    // pushcclosure 弹出 1 个 upvalue（lightuserdata）并创建闭包压栈
}

// ==================== 环境代理表（通用全局读写拦截） ====================
static int g_debugWrapRef = LUA_NOREF, g_osWrapRef = LUA_NOREF;

static int recRequire(lua_State* L);
static int recLoadString(lua_State* L);
static int recLoad(lua_State* L);
static int recIndex(lua_State* L);
// 快照注入专用：返回与 pushMock 相同形态的值（对象走驻留 makeObjectHandle / 标量同形态）
static int makeObjectOrScalarForSnapshot(lua_State* L, const MockSpec& spec) {
    switch (spec.kind) {
        case 0: lua_pushboolean(L, spec.boolean); return 1;
        case 1: lua_pushnumber(L, spec.number); return 1;
        case 2: lua_pushlstring(L, spec.str.data(), spec.str.size()); return 1;
        case 5: lua_pushnil(L); return 1;
        case 6: return makeObjectHandle(L, spec.name, &spec);   // 驻留：与 _ENV 读取同一对象
        default: {
            // 函数型 mock：同样走 pushMock 以获得相同闭包身份语义（记录照常）
            return pushMock(L, spec);
        }
    }
}
// getfenv 专用记录器：stock getfenv() 返回完整环境表（可 raw 迭代）。
// 我们返回“快照”普通表——内容与原生环境一致（包装器/原始值，引用共享），
// 迭代语义正确；写入快照不影响 _ENV（stock 里 getfenv 返回 live env，此处为可接受偏差）
static int recGetfenv(lua_State* L) {
    int n = lua_gettop(L);
    std::string args = renderArgs(L, 1, n);
    logEvent("GETFENV", "getfenv(" + args + ")");
    lua_getref(L, g_envSnapshotRef);
    return 1;
}
static int recGetEnvFn(lua_State* L) {
    // getgenv()/getrenv()：函数身份，返回环境代理表本身（与 stock _ENV 语义一致）
    const char* name = lua_tostring(L, lua_upvalueindex(1));
    logEvent("ENV", std::string(name ? name : "getgenv") + "() => _ENV");
    lua_getref(L, g_envSnapshotRef);
    return 1;
}
// Roblox 执行器生态 executor API：getthreadidentity() → 2（本地脚本身份）
static int recGetThreadIdentity(lua_State* L) {
    lua_pushinteger(L, 2);
    if (g_verbose) logEvent("CALL", "getthreadidentity() => 2");
    return 1;
}

// Roblox 执行器生态 crypt 库：标准 base64 编解码（Voltils 常用 crypt.base64decode 解密字符串）
static const char kB64[] = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
static int recBase64Encode(lua_State* L) {
    size_t n = 0;
    const char* s = luaL_checklstring(L, 1, &n);
    std::string out;
    for (size_t i = 0; i < n; i += 3) {
        unsigned v = ((unsigned char)s[i] << 16) | ((i + 1 < n ? (unsigned char)s[i + 1] : 0) << 8) | (i + 2 < n ? (unsigned char)s[i + 2] : 0);
        out += kB64[(v >> 18) & 63];
        out += kB64[(v >> 12) & 63];
        out += (i + 1 < n) ? kB64[(v >> 6) & 63] : '=';
        out += (i + 2 < n) ? kB64[v & 63] : '=';
    }
    lua_pushlstring(L, out.data(), out.size());
    if (g_verbose) logEvent("CALL", "crypt.base64encode(...)");
    return 1;
}
static int recBase64Decode(lua_State* L) {
    size_t n = 0;
    const char* s = luaL_checklstring(L, 1, &n);
    std::string out;
    int val = 0, bits = -8;
    for (size_t i = 0; i < n; i++) {
        char c = s[i];
        if (c == '=' || c == '\n' || c == '\r' || c == ' ') continue;
        const char* p = strchr(kB64, c);
        if (!p) continue;
        val = (val << 6) | (int)(p - kB64);
        bits += 6;
        if (bits >= 0) { out += (char)((val >> bits) & 0xFF); bits -= 8; }
    }
    lua_pushlstring(L, out.data(), out.size());
    if (g_verbose) logEvent("CALL", "crypt.base64decode(...)");
    return 1;
}

// 诊断：getfenv 快照（E）缺失键记录——ENVLOG_E_MISS=1 时只记录+返回 nil，不改变语义
static int recSnapshotMiss(lua_State* L) {
    const char* key = lua_tostring(L, 2);
    if (getenv("ENVLOG_E_MISS")) logEvent("E_MISS", key ? std::string(key) : std::string("<non-string>"));
    lua_pushnil(L);
    return 1;
}

// getfenv 快照缺失键回退（默认）：与 stock 语义一致——getfenv(0) 返回完整活体环境。
// 快照只是普通表副本（供 pairs/next/rawget 迭代，库键完整），缺失键（脚本自己设的全局、
// mock 后定义的全局如 BrickColor/game/task 等）经由环境代理 LUA_GLOBALSINDEX 的完整
// 读路径解析（代理自身裸键 → 原始全局(包装器优先) → 合成 debug/os/require/mocks → vivify/nil）。
// 读取命中脚本全局时身份与直接读全局完全一致；未定义键与直接读全局一样记录 GET_GLOBAL 后返回 nil。
static int recSnapshotFallback(lua_State* L) {
    const char* key = lua_type(L, 2) == LUA_TSTRING ? lua_tostring(L, 2) : nullptr;
    if (getenv("ENVLOG_E_MISS")) logEvent("E_MISS", key ? std::string(key) : std::string("<non-string>"));
    // スタック絶対インデックスを（proxy, key）に組み直してから recIndex に委譲する
    lua_getref(L, g_envRef);            // [.., E, key, proxy]
    lua_pushvalue(L, 2);                // [.., E, key, proxy, key]
    lua_remove(L, 1);                   // [.., key, proxy, key]（E を除去）
    lua_remove(L, 1);                   // [.., proxy, key]（元の key を除去）
    return recIndex(L);                 // 直接复用：同身份、同 mock/vivify、同 GET_GLOBAL 记录
}

// Roblox 全局 warn(...)：记录并吞掉
static int recWarn(lua_State* L) {
    int n = lua_gettop(L);
    std::string msg;
    for (int i = 1; i <= n; i++) { if (i > 1) msg += "\t"; msg += renderValue(L, i); }
    logEvent("WARN", msg);
    return 0;
}
// Roblox 执行器 API newcclosure(fn)：返回本体函数（执行器语义≈但 identity 足够）
static int recNewCClosure(lua_State* L) {
    if (lua_type(L, 1) != LUA_TFUNCTION) luaL_error(L, "newcclosure: function expected");
    lua_pushvalue(L, 1);
    if (g_verbose) logEvent("CALL", "newcclosure(...) => function");
    return 1;
}

// Roblox 专属全局 typeof：返回 Roblox 类型名（本记录器把全部代理近似为 Instance）
static int recTypeOf(lua_State* L) {
    int t = lua_type(L, 1);
    const char* s;
    switch (t) {
        case LUA_TUSERDATA: {  // 按代理路径推断 Roblox 类名
            std::string low = pathOfStack(L, 1);
            toLowerStr(low);
            static const std::pair<const char*, const char*> kMap[] = {
                {"getmouselocation", "Vector2"}, {"mouselocation", "Vector2"},
                {"vector3", "Vector3"}, {"vector2", "Vector2"},
                {"cframe", "CFrame"},  {"raycast", "RaycastResult"},
                {"ray", "Ray"},       {"numbersequence", "NumberSequence"},
                {"numberrange", "NumberRange"}, {"colorsequence", "ColorSequence"},
                {"color3", "Color3"}, {"udim2", "UDim2"}, {"udim", "UDim"},
                {"brickcolor", "BrickColor"},   {"font", "Font"},
                {"tweeninfo", "TweenInfo"},     {"region3", "Region3"},
                {"rect", "Rect"},               {"instance", "Instance"},
            };
            s = "Instance";
            for (const auto& kv : kMap) {
                if (low.find(kv.first) != std::string::npos) { s = kv.second; break; }
            }
            break; }
        case LUA_TFUNCTION:  s = "function"; break;
        case LUA_TTABLE:     s = "table";    break;
        case LUA_TNUMBER:    s = "number";   break;
        case LUA_TSTRING:    s = "string";   break;
        case LUA_TBOOLEAN:   s = "boolean";  break;
        case LUA_TNIL:       s = "nil";      break;
        case LUA_TTHREAD:    s = "thread";   break;
        default:             s = lua_typename(L, t);
    }
    lua_pushstring(L, s);
    if (g_verbose) logEvent("CALL", std::string("typeof(") + renderValue(L, 1) + ") => " + s);
    return 1;
}

// 执行器闭包判断：isexecutorclosure/islclosure → true；iscclosure → false；is_synapse_function → false
static int recIsExecClosure(lua_State* L) {
    logEvent("CALL", "isexecutorclosure(" + renderArgs(L, 1, lua_gettop(L)) + ") => true");
    lua_pushboolean(L, 1);
    return 1;
}
static int recIsLuaClosure(lua_State* L) {
    lua_pushboolean(L, 1);
    return 1;
}
static int recIsCClosure(lua_State* L) {
    lua_pushboolean(L, 0);
    return 1;
}
static int recIsSynapseFn(lua_State* L) {
    lua_pushboolean(L, 0);
    return 1;
}

// 已知外部世界根对象（Roblox / Exploit 生态）——自动实体化为通用代理
static bool isKnownExternalRoot(const char* key) {
    static const char* roots[] = {
        "game", "workspace", "script", "shared", "plugin", "Instance", "Enum",
        "Vector3", "Vector2", "CFrame", "Color3", "UDim", "UDim2", "BrickColor",
        "Ray", "TweenInfo", "NumberRange", "NumberSequence", "ColorSequence",
        "Rect", "Region3", "Font", "task", "getreg", "gethui", "hookfunction",
        "hookmetamethod", "syn", "Drawing", "WebSocket", "HttpService", "cloneref",
        "newproxy", "loadfile",
        // Roblox 执行器（exploit）生态常见全局 —— 傀儡.lua 反调试样本中出现的：
        "spawn", "delay", "restorefunction", "isfunctionhooked", "clonefunction",
        "setclipboard", "isfolder", "isfile", "isrbxasset", "request", "http_request",
        "fluxus", "rconsoleprint", "rconsolewarn", "rconsoleinfo", "rconsoleerr",
        "rconsoletitle", "getrawmetatable", "sethiddenproperty", "getnamecallmethod",
        "getcallingscript", "protectgui", "gethui", "setreadonly", "isreadonly",
        "getconnections", "firesignal", "getsenv", "identifyexecutor", "setexecutorname",
        "tick", "ColorSequenceKeypoint", "NumberSequenceKeypoint", "Random", "DateTime", "RaycastParams",
    };
    for (const char* r : roots) if (strcmp(key, r) == 0) return true;
    return false;
}
// 运行画像：0=stock luau（默认，与 luau 工具链逐行一致） 1=roblox 2=autovivify
//   stock    ：未知全局一律 nil（KRYX 混淆样本的 getgenv 蜜罐等分支与 stock 完全一致）
//   roblox   ：Roblox 世界根对象实体化为代理，getgenv/getrenv 为返回 _ENV 的函数
//   autovivify：所有未知全局都实体化为代理（信息捕获最多，可能触发蜜罐）
static int g_persona = 0;
// require/loadstring/load 闭包记忆化：保证读两次得到同一函数值（stock 身份语义）
static int g_requireMemoRef = LUA_NOREF, g_loadstringMemoRef = LUA_NOREF, g_loadMemoRef = LUA_NOREF;
static int memoClosure(lua_State* L, int& memoRef, lua_CFunction fn, const char* name) {
    if (memoRef == LUA_NOREF) {
        lua_pushcfunction(L, fn, name);
        memoRef = lua_ref(L, -1);
        lua_pop(L, 1);
    }
    return lua_getref(L, memoRef) == 0 ? 1 : 1;  // lua_getref 返回 1（压栈成功）
}
// recIndex：key 在栈索引 2；从 registry 取「原始全局表」做 rawget。
//   命中：按白名单返回透传包装器（保持 [C] 身份与语义），否则原样返回
//   未命中：返回「通用虚拟对象」代理，记录 GET_GLOBAL
static int recIndex(lua_State* L) {
    const char* key = lua_tostring(L, 2);
    if (g_verbose) logEvent("GLB_GET", key ? std::string(key) : std::string("<non-string key>"));
    // 0) 环境代理表自身：脚本显式写过的键优先（nil 值已被物理删除，与 stock 一致）
    if (key) {
        lua_pushvalue(L, 1);                  // 代理表自身
        lua_pushstring(L, key);
        lua_rawget(L, -2);                    // [.., env, value]
        if (!lua_isnil(L, -1)) { lua_remove(L, -2); return 1; }
        lua_pop(L, 2);                        // 弹掉 nil 和 env，恢复栈
    }
    lua_getref(L, g_origGlobalsRef);               // [origGlobals]
    if (key) {
        // _G / _ENV 特殊处理：返回环境代理表本身，保证链式访问继续被观测
        if (strcmp(key, "_G") == 0 || strcmp(key, "_ENV") == 0) {
            lua_pop(L, 1);
            lua_getref(L, g_envRef);
            return 1;
        }
        // 0.5) 用户 mock 优先于一切预置画像（但不覆盖脚本自己写入环境的键）
        {
            auto it = g_mocks.find(key);
            if (it != g_mocks.end()) {
                lua_pop(L, 1);                  // [..]（弹掉 origGlobals）
                return pushMock(L, it->second);
            }
        }
        lua_pushstring(L, key);
        lua_rawget(L, -2);                          // [origGlobals, value]
        bool found = !lua_isnil(L, -1);
        if (found) {
            std::string wrapKey = std::string("envlog.wrap.") + key;
            lua_pushstring(L, wrapKey.c_str());
            lua_rawget(L, LUA_REGISTRYINDEX);       // [origGlobals, value, wrapper?]
            if (lua_isnil(L, -1)) {
                // 无包装器：返回原值
                lua_pop(L, 1);                      // 弹掉 nil wrapper
                lua_remove(L, -2);                  // 弹掉 origGlobals → [value]
                return 1;
            }
            // 有包装器：返回包装器
            lua_remove(L, -2);                      // 弹掉 value
            lua_remove(L, -2);                      // 弹掉 origGlobals
            return 1;
        }
        // 未命中：弹掉 nil，留下 origGlobals
        lua_pop(L, 1);                              // [origGlobals]
        if (strcmp(key, "debug") == 0) { lua_pop(L, 1); lua_getref(L, g_debugWrapRef); return 1; }
        if (strcmp(key, "os") == 0)    { lua_pop(L, 1); lua_getref(L, g_osWrapRef);    return 1; }
        if (strcmp(key, "require") == 0) {
            lua_pop(L, 1);
            return memoClosure(L, g_requireMemoRef, &recRequire, "require");
        }
        if (strcmp(key, "loadstring") == 0) {
            lua_pop(L, 1);
            return memoClosure(L, g_loadstringMemoRef, &recLoadString, "loadstring");
        }
        if (strcmp(key, "load") == 0) {
            lua_pop(L, 1);
            return memoClosure(L, g_loadMemoRef, &recLoad, "load");
        }
        if (g_persona >= 1 && (strcmp(key, "getgenv") == 0 || strcmp(key, "getrenv") == 0)) {
            lua_pop(L, 1);
            lua_pushstring(L, key);
            lua_pushcclosure(L, &recGetEnvFn, key, 1);
            return 1;
        }
        lua_pop(L, 1);                              // 弹掉 origGlobals
        bool vivify = (g_persona == 2) || (g_persona == 1 && isKnownExternalRoot(key));
        if (!vivify) {
            // 与 stock luau 一致：未定义的全局读作 nil
            logEvent("GET_GLOBAL", std::string(key) + " = <未定义全局 (nil)>");
            lua_pushnil(L);
            return 1;
        }
        // 外部世界根对象 → 记录并返回通用代理
        std::string root = key;
        logEvent("GET_GLOBAL", "local " + root + " = <外部对象 " + root + ">");
        return makeResultHandle(L, root);
    }
    lua_pop(L, 1);                                  // 弹掉 origGlobals
    logEvent("GET_GLOBAL", "<非字符串全局键>");
    return makeResultHandle(L, "<?>");
}

static int recNewIndex(lua_State* L) {
    // L: env, key, value
    const char* key = lua_tostring(L, 2);
    std::string rendered = renderValue(L, 3);
    if (key) logEvent("SET_GLOBAL", std::string(key) + " = " + rendered);
    else logEvent("SET_GLOBAL", std::string("[") + renderValue(L, 2) + "] = " + rendered);
    // 写入环境代理表（后续读取自洽），不触碰原始全局表；nil 直接删除键（stock 语义）
    lua_settop(L, 3);
    lua_rawset(L, 1);
    return 0;
}

static int recRequire(lua_State* L) {
    const char* name = lua_tostring(L, 1);
    std::string nm = name ? name : renderValue(L, 1);
    logEvent("REQUIRE", nm);
    return makeResultHandle(L, std::string("require(\"") + nm + "\")");
}

// ==================== 通用虚拟对象代理元表 ====================
static void setMetaField(lua_State* L, int mt, const char* name, lua_CFunction fn, const char* dbg) {
    lua_pushstring(L, name);
    lua_pushcfunction(L, fn, dbg);
    lua_rawset(L, mt);
}

static void buildProxyMetatable(lua_State* L, bool callable, int* refOut) {
    lua_newtable(L);
    int mt = lua_gettop(L);
    setMetaField(L, mt, "__index", &proxyIndex, "__index");
    setMetaField(L, mt, "__newindex", &proxyNewIndex, "__newindex");
    if (callable) setMetaField(L, mt, "__call", &proxyCall, "__call");      // 对象代理无 __call → 裸调用按原生语义报错（与真实 Roblox 一致）
    setMetaField(L, mt, "__namecall", &proxyNamecall, "__namecall");
    setMetaField(L, mt, "__add", &proxy_ar_add, "__add");
    setMetaField(L, mt, "__sub", &proxy_ar_sub, "__sub");
    setMetaField(L, mt, "__mul", &proxy_ar_mul, "__mul");
    setMetaField(L, mt, "__div", &proxy_ar_div, "__div");
    setMetaField(L, mt, "__mod", &proxy_ar_mod, "__mod");
    setMetaField(L, mt, "__pow", &proxy_ar_pow, "__pow");
    setMetaField(L, mt, "__idiv", &proxy_ar_idiv, "__idiv");
    setMetaField(L, mt, "__unm", &proxyUnm, "__unm");
    setMetaField(L, mt, "__len", &proxyLen, "__len");
    setMetaField(L, mt, "__concat", &proxyConcat, "__concat");
    setMetaField(L, mt, "__eq", &proxyEq, "__eq");
    setMetaField(L, mt, "__lt", &proxyLt, "__lt");
    setMetaField(L, mt, "__le", &proxyLe, "__le");
    setMetaField(L, mt, "__tostring", &proxyTostring, "__tostring");
    setMetaField(L, mt, "__iter", &proxyIter, "__iter");
    // __metatable = false：getmetatable 返回 false，不暴露真实元表
    lua_pushstring(L, "__metatable");
    lua_pushboolean(L, 0);
    lua_rawset(L, mt);
    *refOut = lua_ref(L, mt);
    lua_pop(L, 1);
}

// ==================== 受记录的 debug / os 表 ====================
static void buildWrappedTable(lua_State* L, int origTableRef, const char* /*name*/,
                              const std::pair<const char*, const WrapSpec*>* entries, int count,
                              int* outRef) {
    lua_newtable(L);                          // 新表
    int newT = lua_gettop(L);
    lua_getref(L, origTableRef);              // orig
    int orig = lua_gettop(L);
    for (int i = 0; i < count; i++) {
        const char* member = entries[i].first;
        lua_pushstring(L, member);
        lua_rawget(L, orig);
        if (lua_isnil(L, -1)) { lua_pop(L, 1); continue; }   // 原始实现不存在则跳过
        lua_pop(L, 1);
        // 成员 wrapper：key 必须是成员名（wrapper 内部按它去原始表取真函数）
        pushWrapper(L, origTableRef, member, entries[i].second, member);
        lua_setfield(L, newT, member);        // 新表[member] = wrapper
    }
    lua_pop(L, 1);                            // 弹 orig
    *outRef = lua_ref(L, newT);
    lua_pop(L, 1);
}

// ==================== 完善 debug / os 库（合成缺失成员） ====================
// 股票 Luau 的 debug 只有 info/traceback、os 只有 clock/date/difftime/time。
// 为贴近真实 Lua 5.1 / 执行器环境并做到“可记录、无真实副作用”，
// 这里补齐缺失成员：
//   - getinfo/getlocal/setlocal/getupvalue/setupvalue 用 Luau 原生 lua_* API 实现，
//     语义与 Lua 5.1 对齐（信息来自 VM 真实栈帧）；我们的 C 帧占据 level 0，
//     因此 level≥0 时统一 +1 补偿（与 buildOrigCall 的 levelShiftArg 相同思路）。
//   - sethook/gethook 只记录 hook 状态，**绝不真正触发 hook**；
//   - getregistry 返回空哑表（不暴露真实 registry / 记录器内部状态）；
//   - getmetatable/setmetatable 无视 __metatable（5.1 语义）；
//   - debug.debug 为 no-op（不进入交互式控制台、不阻塞）；
//   - os.getenv 恒返回 nil（绝不泄露宿主机环境变量）；
//   - os.exit / os.tmpfile / os.remove / os.rename 只记录、不执行（exit 不终止进程）；
//   - os.setlocale 返回 "C"；os.tmpname 返回固定假路径（不触碰文件系统）。
// 每个合成函数都记录对应的 DEBUG_* / OS 事件。

static void addSynthetic(lua_State* L, int tableRef, const char* key, lua_CFunction cfn, const char* dbg) {
    lua_getref(L, tableRef);                        // [.., table]
    lua_pushstring(L, key);
    lua_rawget(L, -2);                              // [.., table, cur]
    bool absent = lua_isnil(L, -1);
    lua_pop(L, 1);                                  // 弹 cur → [.., table]
    if (absent) {                                   // 已有真实实现则保留（含包装器）
        lua_pushcfunction(L, cfn, dbg);
        lua_setfield(L, -2, key);
    }
    lua_pop(L, 1);                                  // 弹 table
}

// ---- 小工具：把当前表顶的字段设置到栈中表（设完表留在栈顶） ----
static void tabSetStr(lua_State* L, const char* key, const char* v) {
    if (v) { lua_pushstring(L, v); } else { lua_pushnil(L); }
    lua_setfield(L, -2, key);
}
static void tabSetInt(lua_State* L, const char* key, lua_Integer v) {
    lua_pushinteger(L, v);
    lua_setfield(L, -2, key);
}

// ---- getinfo（5.1：返回表；默认 what="flnSu"） ----
static int recDbgGetInfo(lua_State* L) {
    int arg = 1;
    lua_State* L1 = L;
    if (lua_isthread(L, 1)) { L1 = lua_tothread(L, 1); arg = 2; }
    int nargs = lua_gettop(L);
    int luauLevel = 0;
    bool isFunc = false;
    int lvl5 = -1;
    if (lua_isnumber(L, arg)) {
        lvl5 = (int)lua_tointeger(L, arg);
        luauLevel = lvl5;   // 直接合成实现：5.1 level 0 = 本 C 帧，无需偏移
    } else if (lua_isfunction(L, arg) && L1 == L) {
        isFunc = true;
        luauLevel = -(nargs - arg + 1);
    } else {
        luaL_argerror(L, arg, "function or level expected");
        return 0;
    }
    const char* optsC = luaL_optstring(L, arg + 1, "flnSu");
    std::string opts = optsC ? optsC : "flnSu";
    std::string lu;
    bool s_ = false, l_ = false, u_ = false, n_ = false, f_ = false;
    for (size_t i = 0; i < opts.size(); i++) {
        char c = opts[i];
        switch (c) {
            case 'S': case 's': if (!s_) { lu += 's'; s_ = true; } break;
            case 'l':           if (!l_) { lu += 'l'; l_ = true; } break;
            case 'u':           if (!u_) { lu += 'u'; u_ = true; } break;
            case 'n':           if (!n_) { lu += 'n'; n_ = true; } break;
            case 'f':           if (!f_) { lu += 'f'; f_ = true; } break;
            case 'a':           lu += 'a'; break;
            case 'p':           lu += 'p'; break;
            default:            break;   // 'L'(activelines) Luau 无对应，忽略
        }
    }
    lua_Debug ar;
    if (!lua_getinfo(L1, luauLevel, lu.c_str(), &ar)) {
        std::string argStr = isFunc ? std::string("<function>") : std::to_string(lvl5);
        logEvent("DEBUG_GETINFO", "getinfo(" + argStr + ") => nil（level 越界）");
        lua_pushnil(L);
        return 1;
    }
    int funcIdx = -1;
    if (f_) {                                        // lua_getinfo 会把闭包压到 L1 栈顶
        if (L1 != L) lua_xmove(L1, L, 1);
        funcIdx = lua_gettop(L);
    }
    lua_newtable(L);                                 // [.., (func), table]
    if (s_) {
        tabSetStr(L, "source", ar.source);
        tabSetStr(L, "short_src", ar.short_src);
        tabSetInt(L, "linedefined", ar.linedefined);
        tabSetInt(L, "lastlinedefined", ar.linedefined);  // Luau 无 lastlinedefined；近似为 linedefined
        tabSetStr(L, "what", ar.what);
    }
    if (l_) tabSetInt(L, "currentline", ar.currentline);
    if (u_) tabSetInt(L, "nups", ar.nupvals);
    if (n_) {
        tabSetStr(L, "name", ar.name);
        tabSetStr(L, "namewhat", "");                // Luau 不区分 namewhat
    }
    if (f_ && funcIdx > 0) {
        lua_pushvalue(L, funcIdx);
        lua_setfield(L, -2, "func");
    }
    {
        std::string argStr = isFunc ? std::string("<function>") : std::to_string(lvl5);
        logEvent("DEBUG_GETINFO", "getinfo(" + argStr + ", \"" + opts + "\") => table");
    }
    if (funcIdx > 0) lua_remove(L, funcIdx);         // [.., table]
    return 1;
}

// ---- level 参数越界时按 5.1 报错；否则返回 true ----
static bool levelInRange(lua_State* L, lua_State* L1, int luauLevel, int argErrorIndex) {
    (void)argErrorIndex;
    lua_Debug probe;
    return lua_getinfo(L1, luauLevel, "", &probe) != 0;
}

// ---- getlocal（5.1：返回 name, value；越界 level 报错） ----
static int recDbgGetLocal(lua_State* L) {
    int arg = 1;
    lua_State* L1 = L;
    if (lua_isthread(L, 1)) { L1 = lua_tothread(L, 1); arg = 2; }
    int lvl5 = (int)luaL_checkinteger(L, arg);
    int n = (int)luaL_checkinteger(L, arg + 1);
    int luauLevel = lvl5;   // 直接合成实现：5.1 level 0 = 本 C 帧
    if (!levelInRange(L, L1, luauLevel, arg)) {
        luaL_argerror(L, arg, "level out of range");
        return 0;
    }
    const char* name = lua_getlocal(L1, luauLevel, n);
    if (!name) {
        logEvent("DEBUG_GETLOCAL", "getlocal(" + std::to_string(lvl5) + ", " + std::to_string(n) + ") => nil");
        lua_pushnil(L);
        return 1;
    }
    if (L1 != L) lua_xmove(L1, L, 1);                // 把值移到 L 栈顶
    lua_pushstring(L, name);                         // [.., value, name]
    lua_insert(L, -2);                               // [.., name, value]
    logEvent("DEBUG_GETLOCAL", "getlocal(" + std::to_string(lvl5) + ", " + std::to_string(n) + ") => " + name + " = " + renderValue(L, -1));
    return 2;
}

// ---- setlocal（5.1：返回 name；越界 level 报错） ----
static int recDbgSetLocal(lua_State* L) {
    int arg = 1;
    lua_State* L1 = L;
    if (lua_isthread(L, 1)) { L1 = lua_tothread(L, 1); arg = 2; }
    int lvl5 = (int)luaL_checkinteger(L, arg);
    int n = (int)luaL_checkinteger(L, arg + 1);
    luaL_checkany(L, arg + 2);
    int luauLevel = lvl5;   // 直接合成实现：5.1 level 0 = 本 C 帧
    if (!levelInRange(L, L1, luauLevel, arg)) {
        luaL_argerror(L, arg, "level out of range");
        return 0;
    }
    std::string valStr = renderValue(L, arg + 2);
    if (L1 != L) {
        lua_settop(L, arg + 2);
        lua_xmove(L, L1, 1);                         // 值在 L1 栈顶（lua_setlocal 期望）
    } else {
        lua_settop(L, arg + 2);                      // 值必须在栈顶
    }
    const char* name = lua_setlocal(L1, luauLevel, n);
    if (L1 != L) lua_pushstring(L, name ? name : ""); // 统一在 L 上返回
    else if (name) lua_pushstring(L, name); else lua_pushnil(L);
    logEvent("DEBUG_SETLOCAL", "setlocal(" + std::to_string(lvl5) + ", " + std::to_string(n) + ") => " + (name ? name : "nil") + " (new value = " + valStr + ")");
    return 1;
}

// ---- getupvalue / setupvalue（5.1：C 函数的 upvalue 不可访问 → 0 个返回值） ----
static int recDbgGetUpvalue(lua_State* L) {
    luaL_checktype(L, 1, LUA_TFUNCTION);
    int n = (int)luaL_checkinteger(L, 2);
    if (lua_iscfunction(L, 1)) {
        logEvent("DEBUG_GETUPVALUE", "getupvalue(<C 函数>, " + std::to_string(n) + ") => （C upvalue 不可见）");
        return 0;
    }
    const char* name = lua_getupvalue(L, 1, n);      // 命中时把 value 压栈
    if (!name) {
        logEvent("DEBUG_GETUPVALUE", "getupvalue(" + std::to_string(n) + ") => nil");
        lua_pushnil(L);
        return 1;
    }
    lua_pushstring(L, name);                         // [.., value, name]
    lua_insert(L, -2);                               // [.., name, value]
    logEvent("DEBUG_GETUPVALUE", "getupvalue(" + std::to_string(n) + ") => " + name + " = " + renderValue(L, -1));
    return 2;
}

static int recDbgSetupValue(lua_State* L) {
    luaL_checktype(L, 1, LUA_TFUNCTION);
    int n = (int)luaL_checkinteger(L, 2);
    luaL_checkany(L, 3);
    if (lua_iscfunction(L, 1)) {
        logEvent("DEBUG_SETUPVALUE", "setupvalue(<C 函数>, " + std::to_string(n) + ") => （C upvalue 不可见）");
        return 0;
    }
    std::string valStr = renderValue(L, 3);
    lua_settop(L, 3);                                // 值必须在栈顶
    const char* name = lua_setupvalue(L, 1, n);
    if (!name) { logEvent("DEBUG_SETUPVALUE", "setupvalue(" + std::to_string(n) + ") => nil"); lua_pushnil(L); return 1; }
    logEvent("DEBUG_SETUPVALUE", "setupvalue(" + std::to_string(n) + ") => " + name + " = " + valStr);
    lua_pushstring(L, name);
    return 1;
}

// ---- 调试 hook 状态（只记录，不触发） ----
static const char kDbgHookKey[] = "envlog.dbg.hook";
static void hookStateTable(lua_State* L) {           // 压入 {hook, mask, count} 表
    lua_pushstring(L, kDbgHookKey);
    lua_rawget(L, LUA_REGISTRYINDEX);
    if (!lua_istable(L, -1)) {
        lua_pop(L, 1);
        lua_newtable(L);
        lua_pushstring(L, "mask");  lua_pushstring(L, ""); lua_rawset(L, -3);
        lua_pushstring(L, "count"); lua_pushinteger(L, 0); lua_rawset(L, -3);
        lua_pushstring(L, kDbgHookKey);
        lua_pushvalue(L, -2);
        lua_rawset(L, LUA_REGISTRYINDEX);
    }
}

static int recDbgSethook(lua_State* L) {
    int arg = 1;
    if (lua_isthread(L, 1)) arg = 2;                 // 接受 thread 参数（记录器按单线程记录一份状态）
    bool clear = lua_isnoneornil(L, arg);            // 必须先于压入状态表判断
    const char* mask = nullptr;
    int count = 0;
    if (!clear) {
        luaL_checktype(L, arg, LUA_TFUNCTION);
        mask = luaL_checkstring(L, arg + 1);
        count = (int)luaL_optinteger(L, arg + 2, 0);
    }
    int tbl;
    hookStateTable(L);
    tbl = lua_gettop(L);
    if (clear) {                                     // 清除 hook
        lua_pushstring(L, "hook");  lua_pushnil(L);      lua_rawset(L, tbl);
        lua_pushstring(L, "mask");  lua_pushstring(L, ""); lua_rawset(L, tbl);
        lua_pushstring(L, "count"); lua_pushinteger(L, 0); lua_rawset(L, tbl);
        lua_pop(L, 1);
        logEvent("DEBUG_SETHOOK", "sethook() 已清除（记录器不实际触发 hook）");
        return 0;
    }
    lua_pushstring(L, "hook");  lua_pushvalue(L, arg);   lua_rawset(L, tbl);
    lua_pushstring(L, "mask");  lua_pushstring(L, mask); lua_rawset(L, tbl);
    lua_pushstring(L, "count"); lua_pushinteger(L, count); lua_rawset(L, tbl);
    lua_pop(L, 1);
    logEvent("DEBUG_SETHOOK", "sethook(<function>, \"" + std::string(mask) + "\", " + std::to_string(count) + ")（仅记录，不触发 hook）");
    return 0;
}

static int recDbgGetHook(lua_State* L) {
    int tbl;
    hookStateTable(L);
    tbl = lua_gettop(L);
    lua_pushstring(L, "hook");  lua_rawget(L, tbl);
    lua_pushstring(L, "mask");  lua_rawget(L, tbl);
    lua_pushstring(L, "count"); lua_rawget(L, tbl);
    std::string maskStr = lua_tostring(L, -2) ? lua_tostring(L, -2) : "";
    lua_Integer cnt = luaL_optinteger(L, -1, 0);
    logEvent("DEBUG_GETHOOK", "gethook() => hook=" + std::string(lua_isfunction(L, -3) ? "<function>" : "nil") + ", mask=\"" + maskStr + "\", count=" + std::to_string((int)cnt));
    lua_remove(L, tbl);                              // [.., hook, mask, count]
    return 3;
}

// ---- getregistry（返回空哑表；真实 registry 含记录器内部状态，不外泄） ----
static int recDbgGetRegistry(lua_State* L) {
    logEvent("DEBUG_GETREGISTRY", "getregistry() => dummy table（记录器不暴露真实 registry）");
    lua_newtable(L);
    return 1;
}

// ---- getmetatable / setmetatable（5.1：无视 __metatable；仅表/userdata/基础类型的全局元表） ----
static int recDbgGetMetatable(lua_State* L) {
    luaL_checkany(L, 1);
    bool has = lua_getmetatable(L, 1) != 0;          // 命中时元表已被压栈
    logEvent("DEBUG_GETMETATABLE", std::string("getmetatable(") + renderValue(L, 1) + ") => " + (has ? "table" : "nil"));
    if (!has) lua_pushnil(L);
    return 1;
}

static int recDbgSetMetatable(lua_State* L) {
    luaL_checkany(L, 1);
    int t = lua_type(L, 2);
    luaL_argcheck(L, t == LUA_TNIL || t == LUA_TTABLE, 2, "nil or table expected");
    std::string objStr = renderValue(L, 1);
    lua_settop(L, 2);                                // [obj, metatable]
    lua_setmetatable(L, 1);                          // 弹 metatable；obj 保留
    logEvent("DEBUG_SETMETATABLE", "setmetatable(" + objStr + ", <metatable>)");
    if (t == LUA_TNIL) { lua_pushnil(L); return 1; }  // 5.1：设 nil 后返回原对象（此处 Lua 值已为 nil，返回 nil）
    lua_pushvalue(L, 1);                             // 返回原对象
    return 1;
}

// ---- debug.debug（交互控制台未实现；必须立即返回，绝不阻塞） ----
static int recDbgDebug(lua_State* L) {
    logEvent("DEBUG_DEBUG", "debug.debug() 调用（未进入交互控制台，直接返回）");
    return 0;
}

// ==================== 完善 os 库（合成缺失成员） ====================
static int recOsGetenv(lua_State* L) {
    const char* name = lua_tostring(L, 1);           // 宽松处理（不抛错）
    std::string var = name ? std::string(name) : renderValue(L, 1);
    logEvent("OS", "os.getenv(\"" + var + "\") => nil（记录器恒返回 nil，不泄露宿主机环境变量）");
    lua_pushnil(L);
    return 1;
}

static int recOsExit(lua_State* L) {
    int n = lua_gettop(L);
    std::string args = n >= 1 ? renderArgs(L, 1, n) : std::string();
    logEvent("OS", "os.exit(" + args + ")（blocked：不终止进程，不执行退出）");
    return 0;
}

static int recOsLocale(lua_State* L) {
    int n = lua_gettop(L);
    std::string args = n >= 1 ? renderArgs(L, 1, n) : std::string();
    logEvent("OS", "os.setlocale(" + args + ") => \"C\"");
    lua_pushstring(L, "C");
    return 1;
}

static int recOsTmpname(lua_State* L) {
    logEvent("OS", "os.tmpname() => \"/tmp/envlog-fake-tmpname\"（假路径，不触碰文件系统）");
    lua_pushstring(L, "/tmp/envlog-fake-tmpname");
    return 1;
}

static int recOsTmpfile(lua_State* L) {
    logEvent("OS", "os.tmpfile() => nil（blocked：不创建文件）");
    lua_pushnil(L);
    lua_pushstring(L, "operation blocked by envlog");
    return 2;
}

static int recOsRemove(lua_State* L) {
    int n = lua_gettop(L);
    std::string args = n >= 1 ? renderArgs(L, 1, n) : std::string();
    logEvent("OS", "os.remove(" + args + ") => false（blocked：不删除文件）");
    lua_pushboolean(L, 0);
    lua_pushstring(L, "operation blocked by envlog");
    return 2;
}

static int recOsRename(lua_State* L) {
    int n = lua_gettop(L);
    std::string args = n >= 1 ? renderArgs(L, 1, n) : std::string();
    logEvent("OS", "os.rename(" + args + ") => false（blocked：不重命名文件）");
    lua_pushboolean(L, 0);
    lua_pushstring(L, "operation blocked by envlog");
    return 2;
}

// ==================== 事件泵（task.wait 触发帧事件） ====================
// Roblox 每帧会调度 RenderStepped/Heartbeat/Stepped 回调；Voltils 用“帧是否推进”
// 做环境判定。这里在 task.wait 时泵一次帧事件，模拟真实调度。
static int g_pumpBudget = 48;

static void pumpEventCallbacks(lua_State* L) {
    if (g_pumpBudget <= 0) return;
    regPushTable(L, kCallbacksKey);            // [.., callbacks]
    int tbl = lua_gettop(L);
    int n = (int)lua_objlen(L, tbl);
    for (int i = 1; i <= n && g_pumpBudget > 0; i++) {
        lua_rawgeti(L, tbl, i);                // [.., callbacks, fn]
        if (!lua_isfunction(L, -1)) { lua_pop(L, 1); continue; }
        int fn = lua_gettop(L);
        regPushTable(L, kPathsKey);            // [.., callbacks, fn, paths]
        lua_pushvalue(L, fn);
        lua_rawget(L, -2);                     // [.., callbacks, fn, paths, owner]
        size_t olen = 0;
        const char* owner = lua_tolstring(L, -1, &olen);
        std::string ownerStr = owner ? std::string(owner, olen) : std::string("");
        lua_pop(L, 2);                         // 弹 owner 和 paths → [.., callbacks, fn]
        std::string low = ownerStr;
        toLowerStr(low);
        bool isFrameEvent = low.find("renderstepped") != std::string::npos
                         || low.find("heartbeat") != std::string::npos
                         || low.find("stepped") != std::string::npos;
        if (!isFrameEvent) { lua_pop(L, 1); continue; }
        g_pumpBudget--;
        logEvent("PUMP", ownerStr);
        g_watchdog.startEpoch = nowSeconds();
        g_watchdog.fired = false;
        lua_pushnumber(L, 0.016);              // deltaTime（秒）
        int status = lua_pcall(L, 1, 0, 0);
        if (status != 0) {
            std::string err = renderValue(L, -1);
            logEvent("PUMP_ERROR", ownerStr + ": " + err);
            lua_pop(L, 1);
        }
    }
    lua_pop(L, 1);                             // 弹 callbacks
}

static int recTaskWait(lua_State* L) {
    double t = lua_isnumber(L, 1) ? lua_tonumber(L, 1) : 0.03;
    if (g_verbose) logEvent("CALL", "task.wait(" + std::to_string(t) + ")");
    int pumps = (int)(t / 0.016) + 1;
    if (pumps < 1) pumps = 1;
    if (pumps > 4) pumps = 4;
    for (int p = 0; p < pumps; p++) pumpEventCallbacks(L);
    lua_pushnumber(L, t);                      // 返回等待的秒数（number）
    return 1;
}

static int recTaskDelay(lua_State* L) {
    double t = lua_isnumber(L, 1) ? lua_tonumber(L, 1) : 0.1;
    std::string args = renderArgs(L, 2, lua_gettop(L));
    logEvent("CALL", "task.delay(" + std::to_string(t) + ", " + args + ")");
    registerCallbackArg(L, 2, "task.delay");   // 登记闭包，收尾时触发一次
    return 0;
}

static int recTaskSpawn(lua_State* L) {
    std::string args = renderArgs(L, 1, lua_gettop(L));
    logEvent("CALL", "task.spawn(" + args + ")");
    registerCallbackArg(L, 1, "task.spawn");
    return 0;
}

static int recTaskDefer(lua_State* L) {
    std::string args = renderArgs(L, 1, lua_gettop(L));
    logEvent("CALL", "task.defer(" + args + ")");
    registerCallbackArg(L, 1, "task.defer");
    return 0;
}

static int recTaskCancel(lua_State* L) {
    logEvent("CALL", "task.cancel(" + renderArgs(L, 1, lua_gettop(L)) + ")");
    return 0;
}

// ==================== 回调自动触发 ====================
static void fireCallbacks(lua_State* L) {
    if (g_callbackBudget <= 0) return;
    regPushTable(L, kCallbacksKey);            // [callbacks]
    int tbl = lua_gettop(L);
    int n = (int)lua_objlen(L, tbl);
    for (int i = 1; i <= n && g_callbackBudget > 0; i++) {
        lua_rawgeti(L, tbl, i);                // [.., fn]
        if (!lua_isfunction(L, -1)) { lua_pop(L, 1); continue; }
        int fn = lua_gettop(L);
        // 读取闭包 owner 标签（调试用）
        regPushTable(L, kPathsKey);
        lua_pushvalue(L, fn);
        lua_rawget(L, -2);
        size_t olen = 0; const char* owner = lua_tolstring(L, -1, &olen);
        std::string ownerStr = owner ? std::string(owner, olen) : std::string("callback");
        lua_pop(L, 2);
        // 探测参数个数
        lua_Debug ar;
        lua_pushvalue(L, fn);
        int nparams = 0;
        if (lua_getinfo(L, -1, "a", &ar)) nparams = ar.nparams;
        lua_pop(L, 1);
        int argc = nparams > 0 ? nparams : 1;
        // 造代理实参
        std::string base = "cb" + std::to_string(i);
        for (int a = 1; a <= argc; a++) {
            std::string p = ownerStr + "/" + std::to_string(a);
            makeResultHandle(L, p);            // [.., fn, args...]
        }
        g_callbackBudget--;
        logEvent("CALLBACK_FIRE", ownerStr + "(" + std::to_string(argc) + " 个代理实参)");
        // 每个回调独立计时（前一个回调耗尽 fuel 不应让后续回调失去看门狗保护）
        g_watchdog.startEpoch = nowSeconds();
        g_watchdog.fired = false;
        int status = lua_pcall(L, argc, 0, 0);
        if (status != 0) {
            std::string err = renderValue(L, -1);
            logEvent("CALLBACK_ERROR", ownerStr + ": " + err);
            lua_pop(L, 1);
        }
    }
    lua_pop(L, 1);
}

// ==================== loadstring / load（保持可用，并记录） ====================
struct LoadSpec { const char* kind; };

static int recLoadString(lua_State* L) {
    lua_setsafeenv(L, LUA_ENVIRONINDEX, false);   // 与 stock CLI(loadstring/load) 完全一致：加载的代码走动态导入路径
    size_t len = 0;
    const char* src = lua_tolstring(L, 1, &len);
    if (!src) { luaL_error(L, "loadstring: string expected"); }
    std::string source(src, len);
    if (const char* dump = getenv("ENVLOG_DUMP")) { FILE* f = fopen(dump, "wb"); if (f) { fwrite(source.data(), 1, source.size(), f); fclose(f); } }
    if (g_noExec) {  // 与 stock loadstring 编译失败语义一致：返回 nil + 错误信息（不抛错）
        logEvent("LOADSTRING", "!blocked: 源码已记录（ENVLOG_DUMP 落盘），按 --no-exec 不编译不执行");
        lua_pushnil(L);
        lua_pushstring(L, "loadstring: execution blocked by --no-exec");
        return 2;
    }
    Luau::CompileOptions opts;
    opts.optimizationLevel = 1;
    opts.debugLevel = 1;
    std::string bytecode = Luau::compile(source, opts);
    std::string snippet = source.substr(0, 120);
    int status = luau_load(L, "=loadstring", bytecode.data(), bytecode.size(), 0);
    if (status != 0) {
        const char* msg = lua_tostring(L, -1);
        logEvent("LOADSTRING", "!err: " + std::string(msg ? msg : "?"));
        lua_pushnil(L);
        lua_insert(L, -2); // nil, err（stock loadstring 语义）
        return 2;
    }
    logEvent("LOADSTRING", "\"" + snippet + (source.size() > 120 ? "…" : "") + "\" => function");
    return 1;
}

static int recLoad(lua_State* L) {
    lua_setsafeenv(L, LUA_ENVIRONINDEX, false);   // 与 stock CLI(loadstring/load) 完全一致：加载的代码走动态导入路径
    size_t len = 0;
    const char* src = lua_tolstring(L, 1, &len);
    if (!src) { luaL_error(L, "load: string expected"); }
    const char* chunkname = lua_tostring(L, 2);
    std::string source(src, len);
    std::string bc;
    bool isBytecode = len >= 4 && (unsigned char)src[0] == 0x1B; // \27Luau / \27Lua 魔数
    if (g_noExec) {
        if (const char* dump = getenv("ENVLOG_DUMP")) { FILE* f = fopen(dump, "wb"); if (f) { fwrite(source.data(), 1, source.size(), f); fclose(f); } }
        logEvent("LOAD", "!blocked: 源码已记录（ENVLOG_DUMP 落盘），按 --no-exec 不编译不执行");
        lua_pushnil(L);
        lua_pushstring(L, "load: execution blocked by --no-exec");
        return 2;
    }
    if (isBytecode) bc = source;
    else {
        Luau::CompileOptions opts;
        opts.optimizationLevel = 1;
        opts.debugLevel = 1;
        bc = Luau::compile(source, opts);
    }
    int status = luau_load(L, chunkname ? chunkname : "=load", bc.data(), bc.size(), 0);
    if (status != 0) {
        const char* msg = lua_tostring(L, -1);
        logEvent("LOAD", "!err: " + std::string(msg ? msg : "?"));
        lua_pushnil(L);
        lua_insert(L, -2); // nil, err（stock load 语义）
        return 2;
    }
    logEvent("LOAD", std::string(chunkname ? chunkname : "=load") + (isBytecode ? " (字节码)" : " (源码)"));
    return 1;
}

// ==================== 看门狗（防死循环反调试） ====================
static void watchdogInterrupt(lua_State* L, int /*gc*/) {
    if (g_watchdog.fired) return;
    double elapsed = nowSeconds() - g_watchdog.startEpoch;
    if (elapsed > g_watchdog.budgetSec) {
        g_watchdog.fired = true;
        logEvent("FUEL_EXCEEDED", "执行超过 " + std::to_string((int)g_watchdog.budgetSec) + " 秒（疑似死循环反调试），强制中断");
        lua_pushliteral(L, "envlog: execution budget exceeded");
        lua_error(L);
    }
}

// ==================== 环境搭建 ====================
static void makeRegistryTable(lua_State* L, const char* key) {
    lua_newtable(L);
    lua_pushstring(L, key);
    lua_pushvalue(L, -2);
    lua_rawset(L, LUA_REGISTRYINDEX);
    lua_pop(L, 1);
}

static void registerWrap(lua_State* L, const char* name, const WrapSpec* spec) {
    // 原始表中必须存在该名字才注册包装器
    lua_getref(L, g_origGlobalsRef);
    lua_pushstring(L, name);
    lua_rawget(L, -2);
    bool present = !lua_isnil(L, -1);
    lua_pop(L, 2);
    if (!present) return;
    pushWrapper(L, g_origGlobalsRef, name, spec, name);
    std::string wrapKey = std::string("envlog.wrap.") + name;
    lua_pushstring(L, wrapKey.c_str());
    lua_pushvalue(L, -2);
    lua_rawset(L, LUA_REGISTRYINDEX);
    lua_pop(L, 1);
}

static bool g_dbgEnv = getenv("ENVLOG_DEBUG") != nullptr;
#define EBEACON(msg) do { if (g_dbgEnv) { fprintf(stderr, "[setup] %s\n", msg); fflush(stderr); } } while (0)

static bool envNoWrap() {
    const char* v = getenv("ENVLOG_NOWRAP");
    return v && v[0] == '1';
}

static void setupEnvironment(lua_State* L) {
    EBEACON("openlibs");
    luaL_openlibs(L);
    EBEACON("openlibs done");

    EBEACON("registry tables");
    // registry 辅助表
    makeRegistryTable(L, kPathsKey);
    makeRegistryTable(L, kSlotsKey);
    makeRegistryTable(L, kCallbacksKey);
    makeRegistryTable(L, kProxyCacheKey);

    EBEACON("origGlobals ref");
    // 保存原始全局表（readonly 语义，脚本不可见我们的引用）
    lua_pushvalue(L, LUA_GLOBALSINDEX);
    g_origGlobalsRef = lua_ref(L, lua_gettop(L));
    lua_pop(L, 1);

    EBEACON("env proxy");
    // 环境代理表 + 记录型元表
    lua_newtable(L);                              // env proxy（栈位置 1）
    lua_newtable(L);                              // its metatable（栈位置 2）
    int mtIdx = lua_gettop(L);
    EBEACON("proxy+mt tables created");
    setMetaField(L, mtIdx, "__index", &recIndex, "__index");
    setMetaField(L, mtIdx, "__newindex", &recNewIndex, "__newindex");
    EBEACON("__index/__newindex set");
    lua_pushstring(L, "__metatable");
    lua_pushboolean(L, 0);
    lua_rawset(L, mtIdx);                         // mt.__metatable = false
    EBEACON("mt.__metatable false");
    lua_setmetatable(L, -2);                      // proxy 的元表 = mt
    EBEACON("metatable attached");
    lua_replace(L, LUA_GLOBALSINDEX);             // 全局环境替换为代理
    EBEACON("globals replaced");
    lua_pushvalue(L, LUA_GLOBALSINDEX);
    g_envRef = lua_ref(L, lua_gettop(L));
    lua_pop(L, 1);
    EBEACON("env ref taken");
    lua_setsafeenv(L, LUA_GLOBALSINDEX, true);
    EBEACON("safeenv enabled");

    EBEACON("safeenv done");
    // 通用代理对象元表
    buildProxyMetatable(L, /*callable=*/true, &g_proxyMtRef);
    buildProxyMetatable(L, /*callable=*/false, &g_proxyObjMtRef);
    EBEACON("proxy metatable built");

    EBEACON("wrapping globals");
    if (envNoWrap()) { EBEACON("nowrap: 跳过全部包装器"); return; }
    // 全局白名单包装器（保持 [C] 身份与语义；记录边界副作用）
    registerWrap(L, "print", &SPEC_PRINT);
    registerWrap(L, "warn", &SPEC_WARN);
    registerWrap(L, "pcall", &SPEC_PCALL);
    registerWrap(L, "xpcall", &SPEC_XPCALL);
    registerWrap(L, "error", &SPEC_ERROR);
    // getfenv 用专用记录器（返回快照，stock 可迭代语义）；保留 registerWrap 的 orig 校验（必须存在 getfenv）
    {
        lua_getref(L, g_origGlobalsRef);
        lua_pushstring(L, "getfenv");
        lua_rawget(L, -2);
        bool present = !lua_isnil(L, -1);
        lua_pop(L, 2);
        if (present) {
            lua_pushstring(L, "envlog.wrap.getfenv");
            lua_pushcfunction(L, &recGetfenv, "getfenv");
            lua_rawset(L, LUA_REGISTRYINDEX);
        }
    }
    registerWrap(L, "setfenv", &SPEC_SETFENV);
    registerWrap(L, "getmetatable", &SPEC_GETMT);
    registerWrap(L, "setmetatable", &SPEC_SETMT);
    registerWrap(L, "rawget", &SPEC_RAWGET);
    registerWrap(L, "rawset", &SPEC_RAWSET);
    registerWrap(L, "rawequal", &SPEC_RAWEQ);
    registerWrap(L, "rawlen", &SPEC_RAWLEN);
    registerWrap(L, "collectgarbage", &SPEC_GC);

    EBEACON("globals wrapped");
    // 受记录的 debug / os 表
    lua_getref(L, g_origGlobalsRef);
    lua_pushstring(L, "debug");
    lua_rawget(L, -2);
    g_debugOrigRef = lua_ref(L, lua_gettop(L));
    lua_pop(L, 2);
    lua_getref(L, g_origGlobalsRef);
    lua_pushstring(L, "os");
    lua_rawget(L, -2);
    g_osOrigRef = lua_ref(L, lua_gettop(L));
    lua_pop(L, 2);

    static const std::pair<const char*, const WrapSpec*> dbgEntries[] = {
        {"info", &SPEC_DBGINFO},
        {"getinfo", &SPEC_DBGGETINFO},
        {"getlocal", &SPEC_DBGGETLOCAL},
        {"setlocal", &SPEC_DBGSETLOCAL},
        {"getupvalue", &SPEC_DBGGETUPVALUE},
        {"gethook", &SPEC_DBGGETHOOK},
        {"sethook", &SPEC_DBGSETHOOK},
        {"traceback", &SPEC_DBGTRACEBACK},
    };
    EBEACON("debug table wrapping");
    buildWrappedTable(L, g_debugOrigRef, "debug", dbgEntries, sizeof(dbgEntries) / sizeof(dbgEntries[0]), &g_debugWrapRef);
    EBEACON("debug table wrapped");

    static const std::pair<const char*, const WrapSpec*> osEntries[] = {
        {"time", &SPEC_OSTIME},
        {"clock", &SPEC_OSCLOCK},
        {"date", &SPEC_OSDATE},
        {"difftime", &SPEC_OSDIFF},
    };
    buildWrappedTable(L, g_osOrigRef, "os", osEntries, sizeof(osEntries) / sizeof(osEntries[0]), &g_osWrapRef);
    EBEACON("os table wrapped");

    // 完善：补齐缺失成员（股票 Luau 之外的 Lua 5.1 / 执行器生态表面）
    addSynthetic(L, g_debugWrapRef, "getinfo",     &recDbgGetInfo,     "debug.getinfo");
    addSynthetic(L, g_debugWrapRef, "getlocal",    &recDbgGetLocal,    "debug.getlocal");
    addSynthetic(L, g_debugWrapRef, "setlocal",    &recDbgSetLocal,    "debug.setlocal");
    addSynthetic(L, g_debugWrapRef, "getupvalue",  &recDbgGetUpvalue,  "debug.getupvalue");
    addSynthetic(L, g_debugWrapRef, "setupvalue",  &recDbgSetupValue,  "debug.setupvalue");
    // sethook/gethook：股票 Luau 与 Roblox 执行器均不提供该 API；
    // 本记录器无法派发 Lua hook（Luau VM 无 hook 回调链），合成的“装得上、永不触发”的 hook
    // 会把样本反调试完整性检查送进 CPU 自旋分支（实测 KRYX 样本死循环）。默认保持缺省（nil），
    // 与目标环境一致；仅 --debug-hooks 时合成（record-only），用于确实需要“hook 已安装”语义的实验。
    if (g_debugHooks) {
        addSynthetic(L, g_debugWrapRef, "sethook",     &recDbgSethook,     "debug.sethook");
        addSynthetic(L, g_debugWrapRef, "gethook",     &recDbgGetHook,     "debug.gethook");
    }
    addSynthetic(L, g_debugWrapRef, "getregistry", &recDbgGetRegistry, "debug.getregistry");
    addSynthetic(L, g_debugWrapRef, "getmetatable", &recDbgGetMetatable, "debug.getmetatable");
    addSynthetic(L, g_debugWrapRef, "setmetatable", &recDbgSetMetatable, "debug.setmetatable");
    addSynthetic(L, g_debugWrapRef, "debug",       &recDbgDebug,       "debug.debug");
    addSynthetic(L, g_osWrapRef, "getenv",         &recOsGetenv,       "os.getenv");
    addSynthetic(L, g_osWrapRef, "exit",           &recOsExit,         "os.exit");
    addSynthetic(L, g_osWrapRef, "setlocale",      &recOsLocale,       "os.setlocale");
    addSynthetic(L, g_osWrapRef, "tmpname",        &recOsTmpname,      "os.tmpname");
    addSynthetic(L, g_osWrapRef, "tmpfile",        &recOsTmpfile,      "os.tmpfile");
    addSynthetic(L, g_osWrapRef, "remove",         &recOsRemove,       "os.remove");
    addSynthetic(L, g_osWrapRef, "rename",         &recOsRename,       "os.rename");
    // _ENV 与 getfenv 快照一致：_ENV.debug/_ENV.os 也返回包装表（同一身份）
    lua_pushstring(L, "envlog.wrap.debug");
    lua_getref(L, g_debugWrapRef);
    lua_rawset(L, LUA_REGISTRYINDEX);
    lua_pushstring(L, "envlog.wrap.os");
    lua_getref(L, g_osWrapRef);
    lua_rawset(L, LUA_REGISTRYINDEX);
    EBEACON("synthetic debug/os members added");

    EBEACON("build getfenv snapshot");
    // 构建 getfenv 快照普通表：与 _ENV 的读取结果一致（包装器优先，引用共享），
    // 使 pairs/next/rawget 迭代可见（stock 语义）；_G/_ENV 自引用
    lua_getref(L, g_origGlobalsRef);              // [.., orig]
    int origIdx = lua_gettop(L);
    lua_newtable(L);                              // [.., orig, E]
    int E = lua_gettop(L);
    // 遍历 orig 的全部键（nil 值键不会出现）——绝对索引，避免相对索引错位
    lua_pushnil(L);                               // [.., orig, E, nil]
    while (true) {
        int rn = lua_next(L, origIdx);
        if (rn != 1) break;
        int kIdx = lua_gettop(L) - 1, vIdx = kIdx + 1;
        const char* ks = lua_type(L, kIdx) == LUA_TSTRING ? lua_tostring(L, kIdx) : nullptr;
        bool hasWrap = false;
        if (ks) {
            std::string wrapKey = std::string("envlog.wrap.") + ks;
            lua_pushlstring(L, wrapKey.data(), wrapKey.size());
            lua_rawget(L, LUA_REGISTRYINDEX);     // [.., k, v, wrapper|nil]
            hasWrap = !lua_isnil(L, -1);
        } else {
            lua_pushnil(L);                       // [.., k, v, nil]（统一槽形）
        }
        int wIdx = lua_gettop(L);                 // wrapper|nil 的绝对索引
        if (hasWrap) {
            lua_pushvalue(L, E);
            lua_pushvalue(L, kIdx);
            lua_pushvalue(L, wIdx);               // E, k, wrapper
            lua_rawset(L, -3);                    // E[k] = wrapper
        } else {
            lua_pushvalue(L, E);
            lua_pushvalue(L, kIdx);
            lua_pushvalue(L, vIdx);               // E, k, v
            lua_rawset(L, -3);                    // E[k] = v
        }
        lua_pop(L, 3);                            // 弹掉 E、v 和 wrapper|nil → [.., k]
    }
    // mock 优先于预置画像（与 recIndex 一致）：用同一个 pushMock 生成同一驻留对象
    for (const auto& kv : g_mocks) {
        lua_pushvalue(L, E);                      // [.., E]
        makeObjectOrScalarForSnapshot(L, kv.second);   // 与 pushMock 相同的对象来源
        lua_setfield(L, -2, kv.first.c_str());
    }
    if (g_persona >= 1) {
        // 根对象名单（与 isKnownExternalRoot 保持一致）——直接调用它做判定
        static const char* extraRoots[] = {
            "game", "workspace", "script", "shared", "plugin", "Instance", "Enum",
            "Vector3", "Vector2", "CFrame", "Color3", "UDim", "UDim2", "BrickColor",
            "Ray", "TweenInfo", "NumberRange", "NumberSequence", "ColorSequence",
            "Rect", "Region3", "Font", "task", "getreg", "gethui", "hookfunction",
            "hookmetamethod", "syn", "Drawing", "WebSocket", "HttpService", "cloneref",
            "newproxy", "loadfile", "spawn", "delay", "restorefunction", "isfunctionhooked",
            "clonefunction", "setclipboard", "isfolder", "isfile", "isrbxasset", "request",
            "http_request", "fluxus", "rconsoleprint", "rconsolewarn", "rconsoleinfo",
            "rconsoleerr", "rconsoletitle", "getrawmetatable", "sethiddenproperty",
            "getnamecallmethod", "getcallingscript", "protectgui", "setreadonly",
            "isreadonly", "getconnections", "firesignal", "getsenv", "identifyexecutor",
            "setexecutorname", "tick", "ColorSequenceKeypoint", "NumberSequenceKeypoint",
            "Random", "DateTime", "RaycastParams",
        };
        for (const char* name : extraRoots) {
            if (!isKnownExternalRoot(name)) continue;
            lua_pushvalue(L, E);                  // [.., E]
            lua_pushstring(L, name);
            lua_rawget(L, -2);                    // E[name]
            bool exists = !lua_isnil(L, -1);
            lua_pop(L, 2);
            if (exists) continue;                 // 脚本/包装器已有 → 保留
            lua_pushvalue(L, E);
            makeResultHandle(L, name);            // 驻留：与 recIndex vivify 同一对象
            lua_setfield(L, -2, name);
        }
    }
    // task（Roblox 专属库）：仅 roblox/autovivify 画像注入真实 wait/delay/spawn/defer/cancel
    if (g_persona >= 1) {
        lua_pushvalue(L, E);
        lua_newtable(L);
        lua_pushcfunction(L, &recTaskWait, "task.wait");
        lua_setfield(L, -2, "wait");
        lua_pushcfunction(L, &recTaskDelay, "task.delay");
        lua_setfield(L, -2, "delay");
        lua_pushcfunction(L, &recTaskSpawn, "task.spawn");
        lua_setfield(L, -2, "spawn");
        lua_pushcfunction(L, &recTaskDefer, "task.defer");
        lua_setfield(L, -2, "defer");
        lua_pushcfunction(L, &recTaskCancel, "task.cancel");
        lua_setfield(L, -2, "cancel");
        lua_setfield(L, -2, "task");
    }
    // typeof（Roblox 专属全局）：仅 roblox/autovivify 画像注入
    if (g_persona >= 1) {
        lua_pushvalue(L, E);
        lua_pushcfunction(L, &recTypeOf, "typeof");
        lua_setfield(L, -2, "typeof");
    }
    // warn / newcclosure（Roblox 全局/执行器生态）：仅 roblox/autovivify 画像注入
    if (g_persona >= 1) {
        lua_pushvalue(L, E);
        lua_pushcfunction(L, &recWarn, "warn");
        lua_setfield(L, -2, "warn");
        lua_pushvalue(L, E);
        lua_pushcfunction(L, &recNewCClosure, "newcclosure");
        lua_setfield(L, -2, "newcclosure");
    }
    // 执行器闭包判断（isexecutorclosure 等）：仅 roblox/autovivify 画像注入
    if (g_persona >= 1) {
        lua_pushvalue(L, E);
        lua_pushcfunction(L, &recIsExecClosure, "isexecutorclosure");
        lua_setfield(L, -2, "isexecutorclosure");
        lua_pushvalue(L, E);
        lua_pushcfunction(L, &recIsLuaClosure, "islclosure");
        lua_setfield(L, -2, "islclosure");
        lua_pushvalue(L, E);
        lua_pushcfunction(L, &recIsCClosure, "iscclosure");
        lua_setfield(L, -2, "iscclosure");
        lua_pushvalue(L, E);
        lua_pushcfunction(L, &recIsSynapseFn, "is_synapse_function");
        lua_setfield(L, -2, "is_synapse_function");
    }
    // getthreadidentity / crypt（Roblox 执行器生态）：仅 roblox/autovivify 画像注入
    if (g_persona >= 1) {
        lua_pushvalue(L, E);
        lua_pushcfunction(L, &recGetThreadIdentity, "getthreadidentity");
        lua_setfield(L, -2, "getthreadidentity");
        lua_pushvalue(L, E);
        lua_newtable(L);
        lua_pushcfunction(L, &recBase64Encode, "crypt.base64encode");
        lua_setfield(L, -2, "base64encode");
        lua_pushcfunction(L, &recBase64Decode, "crypt.base64decode");
        lua_setfield(L, -2, "base64decode");
        lua_setfield(L, -2, "crypt");
    }
    // getgenv / getrenv（roblox 画像）：与 recIndex 返回同样的函数身份（记忆化）
    if (g_persona >= 1) {
        lua_pushvalue(L, E);
        if (g_getgenvMemoRef == LUA_NOREF) { lua_pushstring(L, "getgenv"); lua_pushcclosure(L, &recGetEnvFn, "getgenv", 1); g_getgenvMemoRef = lua_ref(L, -1); lua_pop(L, 1); }
        lua_getref(L, g_getgenvMemoRef);
        lua_setfield(L, -2, "getgenv");
        lua_pushvalue(L, E);
        lua_getref(L, g_getgenvMemoRef);          // 同一身份（getrenv 通常与 getgenv 同对象语义之一）
        lua_setfield(L, -2, "getrenv");
    }
    // debug / os 用包装表替换原始库（与 recIndex 一致）
    lua_pushvalue(L, E);
    lua_getref(L, g_debugWrapRef);
    lua_setfield(L, -2, "debug");
    lua_pushvalue(L, E);
    lua_getref(L, g_osWrapRef);
    lua_setfield(L, -2, "os");
    // require / loadstring / load 记忆化闭包
    lua_pushvalue(L, E);
    memoClosure(L, g_requireMemoRef, &recRequire, "require");
    lua_setfield(L, -2, "require");
    lua_pushvalue(L, E);
    memoClosure(L, g_loadstringMemoRef, &recLoadString, "loadstring");
    lua_setfield(L, -2, "loadstring");
    lua_pushvalue(L, E);
    memoClosure(L, g_loadMemoRef, &recLoad, "load");
    lua_setfield(L, -2, "load");
    // _G / _ENV 自引用
    lua_pushvalue(L, E);
    lua_pushvalue(L, E);
    lua_setfield(L, -2, "_G");
    lua_pushvalue(L, E);
    lua_pushvalue(L, E);
    lua_setfield(L, -2, "_ENV");
    if (getenv("ENVLOG_E_MISS")) {
        lua_pushvalue(L, E);          // [.., E]
        lua_newtable(L);              // [.., E, mt]
        lua_pushcfunction(L, &recSnapshotMiss, "snapshot-miss");
        lua_setfield(L, -2, "__index");
        lua_setmetatable(L, -2);      // setmetatable(E, mt)（弹 mt）
        lua_pop(L, 1);                // 弹掉 E 副本
    } else {
        // 默认：缺失键回退到活体环境（recIndex 完整逻辑）——getfenv(0) 与 stock 一致返回完整环境
        lua_pushvalue(L, E);          // [.., E]
        lua_newtable(L);              // [.., E, mt]
        lua_pushcfunction(L, &recSnapshotFallback, "snapshot-fallback");
        lua_setfield(L, -2, "__index");
        lua_pushboolean(L, 0);        // getmetatable 返回 false（与环境代理一致的防护）
        lua_setfield(L, -2, "__metatable");
        lua_setmetatable(L, -2);      // setmetatable(E, mt)（弹 mt）
        lua_pop(L, 1);                // 弹掉 E 副本
    }
    g_envSnapshotRef = lua_ref(L, E);
    lua_remove(L, E);                       // 移除 E
    lua_remove(L, origIdx);                 // 移除 orig
    EBEACON("snapshot built");
}

// ==================== 主流程 ====================
static std::string readFileAll(const char* path, bool* ok) {
    FILE* f = fopen(path, "rb");
    if (!f) { *ok = false; return std::string(); }
    fseek(f, 0, SEEK_END);
    long size = ftell(f);
    fseek(f, 0, SEEK_SET);
    std::string buf;
    buf.resize((size_t)size);
    size_t rd = size > 0 ? fread(&buf[0], 1, (size_t)size, f) : 0;
    buf.resize(rd);
    fclose(f);
    *ok = true;
    return buf;
}

static void usage(const char* argv0) {
    fprintf(stderr,
        "用法: %s [选项] <文件.lua>\n"
        "  --fuel SEC       看门狗时限（默认 15 秒）\n"
        "  --jsonl PATH     JSONL 事件日志（默认 ./envlog.jsonl；--no-jsonl 关闭）\n"
        "  --no-callbacks   不自动触发作为参数传入的闭包\n"
        "  --verbose        记录属性读取/算术等高噪音事件\n"
        "  --roblox         Roblox 画像：game/workspace/script 等实体化为代理，getgenv 生效\n"
        "  --autovivify     所有未知全局都实体化为代理（信息最多，可能触发蜜罐）\n"        "  --no-exec        loadstring/load 收到源码后只记录并 ENVLOG_DUMP 落盘，然后报错；不编译、不执行（只报错不运行）\n"
        "  --http-response PATH  伪造 HTTP(S) 请求：game:HttpGet 等返回该文件内容\n"
        "                   （样本随后 loadstring 该字符串，ENVLOG_DUMP 可落盘；注意转储的是注入的假内容）\n"
        "  --debug-hooks    合成 debug.sethook/gethook（只记录、永不触发 hook；股票 Luau/执行器无此 API，\n"
        "                   对含 sethook 完整性自检的反调试样本可能改变行为分支，默认关闭）\n"
        "  --mock K=V       mock 一个全局（可多次）；V: nil|true|false|num:N|str:S|obj|obj:成员,...|objx:成员,...|fn:true|fn:false|fn:num:N\n"
        "                   obj=可索引真值子代理（auto-vivify）；obj:a,b=白名单外成员返回 nil；objx:a,b=白名单外成员报错；fn: 前缀=该成员返回 function\n"
        "                   obj=真值可索引但不可裸调用的对象代理（模拟 Enum/game 等 Roblox 对象）\n"
        "                   例：--mock isfunctionhooked=fn:false --mock Enum=obj:Material,Font\n"
        "  --quiet          不打印 » 事件行（程序 stdout 仍可见）\n",
        argv0);
}

static bool g_debug = getenv("ENVLOG_DEBUG") != nullptr;
#define BEACON(msg) do { if (g_debug) { fprintf(stderr, "[beacon] %s\n", msg); fflush(stderr); } } while (0)

int main(int argc, char** argv) {
    const char* input = nullptr;
    const char* jsonlPath = "envlog.jsonl";
    for (int i = 1; i < argc; i++) {
        const char* a = argv[i];
        if (strcmp(a, "--fuel") == 0 && i + 1 < argc) { g_watchdog.budgetSec = atof(argv[++i]); continue; }
        if (strcmp(a, "--jsonl") == 0 && i + 1 < argc) { jsonlPath = argv[++i]; continue; }
        if (strcmp(a, "--no-jsonl") == 0) { jsonlPath = nullptr; continue; }
        if (strcmp(a, "--no-callbacks") == 0) { g_callbacks = false; continue; }
        if (strcmp(a, "--verbose") == 0) { g_verbose = true; continue; }
        if (strcmp(a, "--no-exec") == 0) { g_noExec = true; continue; }
        if (strcmp(a, "--debug-hooks") == 0) { g_debugHooks = true; continue; }
        if (strcmp(a, "--mock") == 0 && i + 1 < argc) { parseMockArg(argv[++i]); continue; }
        if (strcmp(a, "--autovivify") == 0) { g_persona = 2; continue; }
        if (strcmp(a, "--roblox") == 0) { g_persona = 1; continue; }
        if (strcmp(a, "--http-response") == 0 && i + 1 < argc) {
            bool ok = false; std::string body = readFileAll(argv[++i], &ok);
            if (!ok) { fprintf(stderr, "envlog: 无法读取 --http-response 文件: %s\n", argv[i]); return 2; }
            g_httpResponseBody = std::move(body); g_httpResponseSet = true; continue;
        }
        if (strcmp(a, "--quiet") == 0) { g_quiet = true; continue; }
        if (strcmp(a, "--help") == 0 || strcmp(a, "-h") == 0) { usage(argv[0]); return 0; }
        if (a[0] == '-') { fprintf(stderr, "未知选项: %s\n", a); usage(argv[0]); return 2; }
        input = a;
    }
    if (!input) { usage(argv[0]); return 2; }
    if (jsonlPath) g_jsonl = fopen(jsonlPath, "w");

    bool ok = false;
    std::string source = readFileAll(input, &ok);
    if (!ok) { fprintf(stderr, "envlog: 无法读取 %s\n", input); return 2; }

    BEACON("state created");
    lua_State* L = luaL_newstate();
    if (!L) { fprintf(stderr, "envlog: 无法创建 Lua 状态\n"); return 2; }

    double t0 = nowSeconds();
    setupEnvironment(L);
    BEACON("environment set up");

    g_watchdog.startEpoch = nowSeconds();
    lua_Callbacks* cb = lua_callbacks(L);
    cb->userdata = &g_watchdog;
    cb->interrupt = &watchdogInterrupt;

    Luau::CompileOptions opts;
    opts.optimizationLevel = 1;
    opts.debugLevel = 2;  // 需要局部变量名（调试用；不影响语义）
    opts.typeInfoLevel = 0;
    opts.coverageLevel = 0;
    BEACON("compiling");
    std::string bytecode = Luau::compile(source, opts);
    BEACON("compiled");

    std::string chunkname = std::string("@") + input;
    BEACON("loading (imports resolved here)");
    int status = luau_load(L, chunkname.c_str(), bytecode.data(), bytecode.size(), 0);
    BEACON("loaded");
    if (status != 0) {
        const char* msg = lua_tostring(L, -1);
        fprintf(stderr, "envlog: 加载失败: %s\n", msg ? msg : "?");
        if (g_jsonl) fclose(g_jsonl);
        lua_close(L);
        return 1;
    }

    lua_State* T = lua_newthread(L);
    lua_pushvalue(L, -2);
    lua_xmove(L, T, 1);
    BEACON("resuming");
    int runStatus = lua_resume(T, NULL, 0);
    BEACON("resumed");
    int exitCode = 0;
    if (runStatus != 0) {
        const char* msg = lua_tostring(T, -1);
        logEvent("ERROR", msg ? msg : "未知错误");
        fprintf(stderr, "envlog: 运行出错: %s\n", msg ? msg : "?");
        if (g_debug) {
            fprintf(stderr, "=== 崩溃时刻的调用栈 ===\n");
            lua_Debug ar;
            for (int level = 0; lua_getinfo(T, level, "sln", &ar); level++) {
                fprintf(stderr, "  [%d] what=%s source=%s line=%d name=%s\n", level,
                        ar.what ? ar.what : "?", ar.short_src ? ar.short_src : "?",
                        ar.currentline, ar.name ? ar.name : "?");
                // upvalue 转储：lua_getinfo("f") 把该层的闭包压栈，逐个读 upvalue
                if (lua_getinfo(T, level, "f", &ar) == 1) {
                    int fidx = lua_gettop(T);
                    for (int i = 1;; i++) {
                        const char* uname = lua_getupvalue(T, fidx, i);
                        if (!uname) break;
                        int ut = lua_type(T, -1);
                        std::string uv = renderValue(T, -1);
                        if (lua_isstring(T, -1) && lua_objlen(T, -1) > 120) {
                            size_t sLen = 0; lua_tolstring(T, -1, &sLen);
                            uv = "<string " + std::to_string(sLen) + " bytes>";
                        }
                        fprintf(stderr, "       upval[%d] %-12s : %s (type=%s)\n", i, uname, uv.c_str(), lua_typename(T, ut));
                        lua_pop(T, 1);
                    }
                    lua_pop(T, 1); // 弹掉闭包
                }
                for (int i = 1;; i++) {
                    const char* localName = lua_getlocal(T, level, i);
                    if (!localName) break;
                    int lt = lua_type(T, -1);
                    if (level == 0 && lua_isstring(T, -1) && lua_objlen(T, -1) > 400) {
                        size_t sLen = 0; lua_tolstring(T, -1, &sLen);
                        fprintf(stderr, "       local[%d] %-12s : <string %zu bytes> UPVALUE-CANDIDATE\n", i, localName, sLen);
                        const char* sp = lua_tostring(T, -1);
                        if (getenv("ENVLOG_DUMP_LOCALS")) {
                            char path[256]; snprintf(path, sizeof(path), "/tmp/local-%d-%s.bin", i, localName);
                            FILE* f = fopen(path, "wb"); if (f) { fwrite(sp, 1, sLen, f); fclose(f); fprintf(stderr, "          -> dumped to %s\n", path); }
                        }
                    } else {
                        std::string v = renderValue(T, -1);
                        fprintf(stderr, "       local[%d] %-12s : %s (type=%s)\n", i, localName, v.c_str(), lua_typename(T, lt));
                    }
                    lua_pop(T, 1);
                    if (i > 24) break;
                }
            }
        }
        if (g_debug) {
            fprintf(stderr, "=== 崩溃时刻的环境全局表（env proxy）内容 ===\n");
            lua_getref(L, g_envRef);
            int envIdx = lua_gettop(L);
            lua_pushnil(L);
            while (lua_next(L, envIdx) == 1) {
                std::string k = renderValue(L, -2);
                std::string v = renderValue(L, -1);
                int t = lua_type(L, -1);
                int tag = (t == LUA_TUSERDATA) ? lua_userdatatag(L, -1) : -1;
                const void* ptr = lua_topointer(L, -1);
                fprintf(stderr, "  [t=%d/tag=%d/ptr=%p] %-6s -> t=%d tag=%d %s\n",
                        lua_type(L, -2), -1, (void*)0, k.c_str(), t, tag, v.c_str());
                fprintf(stderr, "       ptr=%p typeName=%s\n", ptr, lua_typename(L, t));
                lua_pop(L, 1);
            }
            lua_pop(L, 1);
        }
        exitCode = 1;
    }
    lua_pop(L, 1); // 弹掉 thread（其内部栈随状态保留）

    if (g_callbacks) fireCallbacks(L);

    double elapsed = nowSeconds() - t0;
    logEvent("DONE", "status=" + std::to_string(runStatus) +
                      " events=" + std::to_string(g_eventCount) +
                      " time=" + std::to_string(elapsed) + "s");
    if (g_jsonl) fclose(g_jsonl);
    fprintf(stderr, "envlog: 完成（%ld 个事件，%.3fs，日志 %s）\n", g_eventCount, elapsed, jsonlPath ? jsonlPath : "<已关闭>");
    lua_close(L);
    return exitCode;
}
