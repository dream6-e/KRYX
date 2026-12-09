// env2 — 为 Luraph 类样本改造的环境模拟器（C++ 原生 buffer 插桩）
//
// 相比 mock_merged.lua 的改进：
//   1. buffer 插桩在 C 层，Lua 侧零开销/零语义变化（mock 是 Luau 闭包，2.8M 次/秒级）
//   2. 同时观测 **写入侧**：每次 write 记录 (buffer, off, len) 的变更窗口，能抓到"原地解密"的边界
//   3. 变更快照：对指定 buffer 在第一次/最后一次写入时落盘 + 可选 every-N 次
//   4. 不依赖 debug.getupvalue / 顶层 local 数 / _G 语义
//
// 用法: env2 [选项] <sample.lua>
//   --fuel SEC           看门狗（默认 30）
//   --dump PREFIX        把最终所有 buffer 落盘（≥--minlen）
//   --minlen N           落盘阈值（默认 1024）
//   --dir DIR            落盘目录（默认 ./env2out）
//   --every N            每 N 次写入对"热点 buffer"落一次快照（默认 0=关）
//   --watch LEN[,LEN..]  只关注这些长度的 buffer
//   --no-call            load 后**不调用**返回的 wrapper（默认调用）
//   --stats              结束时打印 buffer 统计
#include <chrono>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <string>
#include <vector>
#include <map>
#include <unordered_map>
#include <algorithm>
#include <sys/stat.h>

#include "lua.h"
#include "lualib.h"
#include "Luau/Compiler.h"

// ---------------- 统计结构 ----------------
struct BufStat {
    void* ptr = nullptr;
    size_t len = 0;
    long long reads = 0, writes = 0;
    size_t maxReadOff = 0, maxWriteOff = 0;
    long long firstWriteIdx = -1, lastWriteIdx = -1;
    char head[16] = {0};
    bool headCaptured = false;
    bool hot = false;          // 被 --every 关注
    std::string name;
};

static std::unordered_map<void*, BufStat> g_stats;
static std::vector<void*> g_order;      // 首次出现顺序
static long long g_seq = 0;             // 全局操作序号
static bool g_verbose = false;
static std::string g_dir = "env2out";

// 原始函数
static lua_CFunction o_readu8, o_readi8, o_readu16, o_readi16, o_readu32, o_readi32;
static lua_CFunction o_readf32, o_readf64, o_readstring, o_readbits, o_copy, o_fill;
static lua_CFunction o_writeu8, o_writei8, o_writeu16, o_writei16, o_writeu32, o_writei32;
static lua_CFunction o_writef32, o_writef64, o_writestring, o_writebits;
static lua_CFunction o_fromstring, o_tostring, o_create, o_len;

static long long g_every = 0;            // 每 N 次写对热点 buffer 落一次快照
static size_t g_watchLen = 0;            // 只关注该长度的 buffer
static int g_snapMax = 40;
static int g_snapCount = 0;
static unsigned long long g_lastHash = 0;
static int g_converged = 0;
static int g_hdrTrigger = 0;             // 1=头字节合法时立刻落盘
static int g_hdrHits = 0;

static long long g_readBudget = 0;      // 0=不限
static long long g_readCount = 0;
static long long g_writeBudget = 0;
static long long g_writeCount = 0;

// ---------------- 工具 ----------------
static void mkdirp(const std::string& p) {
    std::string cur;
    for (size_t i = 0; i < p.size(); i++) {
        cur += p[i];
        if (p[i] == '/' || i + 1 == p.size()) {
            if (cur != "/" && !cur.empty()) mkdir(cur.c_str(), 0755);
        }
    }
}

static BufStat& statFor(lua_State* L, int idx) {
    size_t len = 0;
    void* p = lua_tobuffer(L, idx, &len);
    auto it = g_stats.find(p);
    if (it == g_stats.end()) {
        BufStat s;
        s.ptr = p; s.len = len;
        s.name = "buf";
        auto r = g_stats.emplace(p, s);
        g_order.push_back(p);
        return r.first->second;
    }
    it->second.len = len;
    return it->second;
}

static void dumpBuf(lua_State* L, BufStat& s, const std::string& tag) {
    if (!s.ptr || s.len == 0) return;
    char path[1024];
    snprintf(path, sizeof(path), "%s/%s_%zu_%lld.bin", g_dir.c_str(), tag.c_str(), s.len, s.reads);
    FILE* f = fopen(path, "wb");
    if (!f) return;
    fwrite(s.ptr, 1, s.len, f);
    fclose(f);
    if (g_verbose) {
        printf("  dump %s (%zu bytes)\n", path, s.len);
    }
}

// 记录 buffer 头部（首次写入时）
static void captureHead(BufStat& s) {
    if (s.headCaptured || !s.ptr || s.len < 4) return;
    memcpy(s.head, s.ptr, 8);
    s.headCaptured = true;
}

// ---------------- 插桩包装 ----------------
// 读类：arg1 = buffer, arg2 = offset（copy 是 arg3/arg4）
template <int BUFARG, int OFFARG>
static int wrapRead(lua_State* L, lua_CFunction orig, const char* name) {
    g_readCount++; g_seq++;
    if (g_readBudget > 0 && g_readCount > g_readBudget) {
        luaL_error(L, "env2: read budget exceeded (%lld)", g_readBudget);
    }
    if (lua_isbuffer(L, BUFARG)) {
        BufStat& s = statFor(L, BUFARG);
        s.reads++;
        if (lua_isnumber(L, OFFARG)) {
            size_t off = (size_t)lua_tonumber(L, OFFARG);
            if (off > s.maxReadOff) s.maxReadOff = off;
        }
    }
    return orig(L);
}

// 写类：arg1 = buffer, arg2 = offset；先看改写前的头部，再执行
template <int BUFARG, int OFFARG>
static int wrapWrite(lua_State* L, lua_CFunction orig, const char* name) {
    g_writeCount++; g_seq++;
    if (g_writeBudget > 0 && g_writeCount > g_writeBudget) {
        luaL_error(L, "env2: write budget exceeded (%lld)", g_writeBudget);
    }
    if (lua_isbuffer(L, BUFARG)) {
        BufStat& s = statFor(L, BUFARG);
        s.writes++;
        if (s.firstWriteIdx < 0) {
            s.firstWriteIdx = g_seq;
            captureHead(s);
            if (g_verbose) printf("  first write on buf len=%zu head=%02X %02X %02X %02X\n",
                                  s.len, (unsigned char)s.head[0], (unsigned char)s.head[1],
                                  (unsigned char)s.head[2], (unsigned char)s.head[3]);
        }
        s.lastWriteIdx = g_seq;
        if (lua_isnumber(L, OFFARG)) {
            size_t off = (size_t)lua_tonumber(L, OFFARG);
            if (off > s.maxWriteOff) s.maxWriteOff = off;
        }
    }
    int r = orig(L);
    if (g_every > 0 && lua_isbuffer(L, BUFARG)) {
        BufStat& s3 = statFor(L, BUFARG);
        bool watch = (g_watchLen == 0) ? (s3.len >= 50000) : (s3.len == g_watchLen);
        if (watch && s3.writes > 0 && (s3.writes % g_every) == 0 && g_snapCount < g_snapMax) {
            // FNV-1a 全文哈希，用于判定收敛
            const unsigned char* q = (const unsigned char*)s3.ptr;
            unsigned long long h = 1469598103934665603ULL;
            for (size_t i = 0; i < s3.len; i++) { h ^= q[i]; h *= 1099511628211ULL; }
            char path[700];
            snprintf(path, sizeof(path), "%s/SNAP_w%lld_len%zu_hash%016llx.bin", g_dir.c_str(), s3.writes, s3.len, h);
            FILE* o = fopen(path, "wb");
            if (o) { fwrite(s3.ptr, 1, s3.len, o); fclose(o); g_snapCount++; }
            printf("  [SNAP %d] writes=%lld len=%zu hash=%016llx head=%02X %02X %02X %02X %s\n",
                   g_snapCount, s3.writes, s3.len, h, q[0], q[1], q[2], q[3],
                   (h == g_lastHash) ? "<== 与上次相同（收敛）" : "");
            if (h == g_lastHash) g_converged++;
            g_lastHash = h;
        }
    }
    if (g_hdrTrigger && lua_isbuffer(L, BUFARG)) {
        BufStat& s2 = statFor(L, BUFARG);
        if (s2.ptr && s2.len >= 24) {
            unsigned char* p = (unsigned char*)s2.ptr;
            unsigned v = p[0], tv = p[1];
            if (((v >= 3 && v <= 14) || v == 100) && tv >= 1 && tv <= 3) {
                if (g_hdrHits < 20) {
                    char path[600];
                    snprintf(path, sizeof(path), "%s/HDR_v%u_t%u_len%zu_w%lld.bin",
                             g_dir.c_str(), v, tv, s2.len, s2.writes);
                    FILE* o = fopen(path, "wb");
                    if (o) { fwrite(s2.ptr, 1, s2.len, o); fclose(o); }
                    printf("  [HDR HIT] v=%u types=%u len=%zu writes=%lld head=%02X %02X %02X %02X -> %s\n",
                           v, tv, s2.len, s2.writes, p[0], p[1], p[2], p[3], path);
                }
                g_hdrHits++;
            }
        }
    }
    return r;
}

// 具体包装（为每个函数静态生成，避免 std::function 开销）
#define DEF_READ(fn, BUFARG, OFFARG) \
    static int wrap_##fn(lua_State* L) { return wrapRead<BUFARG, OFFARG>(L, o_##fn, #fn); }
#define DEF_WRITE(fn, BUFARG, OFFARG) \
    static int wrap_##fn(lua_State* L) { return wrapWrite<BUFARG, OFFARG>(L, o_##fn, #fn); }

DEF_READ(readu8, 1, 2)   DEF_READ(readi8, 1, 2)   DEF_READ(readu16, 1, 2)
DEF_READ(readi16, 1, 2)  DEF_READ(readu32, 1, 2)  DEF_READ(readi32, 1, 2)
DEF_READ(readf32, 1, 2)  DEF_READ(readf64, 1, 2)  DEF_READ(readstring, 1, 2)
DEF_READ(readbits, 1, 2)
DEF_WRITE(writeu8, 1, 2) DEF_WRITE(writei8, 1, 2) DEF_WRITE(writeu16, 1, 2)
DEF_WRITE(writei16, 1, 2) DEF_WRITE(writeu32, 1, 2) DEF_WRITE(writei32, 1, 2)
DEF_WRITE(writef32, 1, 2) DEF_WRITE(writef64, 1, 2) DEF_WRITE(writestring, 1, 2)
DEF_WRITE(writebits, 1, 2)

// copy(dst, dstOff, src, srcOff, count)
static int wrap_copy(lua_State* L) {
    g_readCount++; g_writeCount++; g_seq++;
    if (lua_isbuffer(L, 1)) { BufStat& s = statFor(L, 1); s.writes++; s.lastWriteIdx = g_seq; }
    if (lua_isbuffer(L, 3)) { BufStat& s = statFor(L, 3); s.reads++; }
    return o_copy(L);
}
// fill(buf, off, value, count)
static int wrap_fill(lua_State* L) {
    g_writeCount++; g_seq++;
    if (lua_isbuffer(L, 1)) { BufStat& s = statFor(L, 1); s.writes++; s.lastWriteIdx = g_seq; }
    return o_fill(L);
}
// create(size)：登记长度
static int wrap_create(lua_State* L) {
    int r = o_create(L);
    if (lua_isbuffer(L, -1)) {
        BufStat& s = statFor(L, -1);
        s.len = (size_t)lua_tonumber(L, 1);
        s.firstWriteIdx = -1;
    }
    return r;
}
// fromstring(s)：解码链的产物，登记并立刻落盘
static int wrap_fromstring(lua_State* L) {
    int r = o_fromstring(L);
    if (lua_isbuffer(L, -1)) {
        BufStat& s = statFor(L, -1);
        captureHead(s);
        if (g_verbose) printf("  fromstring -> len=%zu head=%02X %02X %02X %02X\n",
                              s.len, (unsigned char)s.head[0], (unsigned char)s.head[1],
                              (unsigned char)s.head[2], (unsigned char)s.head[3]);
        s.name = "fromstring";
    }
    return r;
}

static void patch(lua_State* L, const char* lib, const char* name, lua_CFunction wrap, lua_CFunction* origOut) {
    lua_getglobal(L, lib);
    if (!lua_istable(L, -1)) { lua_pop(L, 1); return; }
    lua_getfield(L, -1, name);
    if (lua_isfunction(L, -1)) {
        *origOut = lua_tocfunction(L, -1);
        if (*origOut) {
            lua_pop(L, 1);
            lua_pushcfunction(L, wrap, name);
            lua_setfield(L, -2, name);
        } else lua_pop(L, 1);
    } else lua_pop(L, 1);
    lua_pop(L, 1);
}

static void installHooks(lua_State* L) {
    patch(L, "buffer", "readu8", wrap_readu8, &o_readu8);
    patch(L, "buffer", "readi8", wrap_readi8, &o_readi8);
    patch(L, "buffer", "readu16", wrap_readu16, &o_readu16);
    patch(L, "buffer", "readi16", wrap_readi16, &o_readi16);
    patch(L, "buffer", "readu32", wrap_readu32, &o_readu32);
    patch(L, "buffer", "readi32", wrap_readi32, &o_readi32);
    patch(L, "buffer", "readf32", wrap_readf32, &o_readf32);
    patch(L, "buffer", "readf64", wrap_readf64, &o_readf64);
    patch(L, "buffer", "readstring", wrap_readstring, &o_readstring);
    patch(L, "buffer", "readbits", wrap_readbits, &o_readbits);
    patch(L, "buffer", "writeu8", wrap_writeu8, &o_writeu8);
    patch(L, "buffer", "writei8", wrap_writei8, &o_writei8);
    patch(L, "buffer", "writeu16", wrap_writeu16, &o_writeu16);
    patch(L, "buffer", "writei16", wrap_writei16, &o_writei16);
    patch(L, "buffer", "writeu32", wrap_writeu32, &o_writeu32);
    patch(L, "buffer", "writei32", wrap_writei32, &o_writei32);
    patch(L, "buffer", "writef32", wrap_writef32, &o_writef32);
    patch(L, "buffer", "writef64", wrap_writef64, &o_writef64);
    patch(L, "buffer", "writestring", wrap_writestring, &o_writestring);
    patch(L, "buffer", "writebits", wrap_writebits, &o_writebits);
    patch(L, "buffer", "copy", wrap_copy, &o_copy);
    patch(L, "buffer", "fill", wrap_fill, &o_fill);
    patch(L, "buffer", "create", wrap_create, &o_create);
    patch(L, "buffer", "fromstring", wrap_fromstring, &o_fromstring);
}

static void fakeRoblox(lua_State* L);

// ---------------- 主流程 ----------------
int main(int argc, char** argv) {
    const char* sample = nullptr;
    double fuel = 30.0;
    std::string dumpPrefix;
    size_t minLen = 1024;
    bool noCall = false, stats = false;
    long long readBudget = 0, writeBudget = 0;

    for (int i = 1; i < argc; i++) {
        std::string a = argv[i];
        if (a == "--fuel" && i + 1 < argc) fuel = atof(argv[++i]);
        else if (a == "--dump" && i + 1 < argc) dumpPrefix = argv[++i];
        else if (a == "--minlen" && i + 1 < argc) minLen = (size_t)atol(argv[++i]);
        else if (a == "--dir" && i + 1 < argc) g_dir = argv[++i];
        else if (a == "--no-call") noCall = true;
        else if (a == "--stats") stats = true;
        else if (a == "--verbose") g_verbose = true;
        else if (a == "--hdrtrigger") g_hdrTrigger = 1;
        else if (a == "--every" && i + 1 < argc) g_every = atoll(argv[++i]);
        else if (a == "--watch" && i + 1 < argc) g_watchLen = (size_t)atol(argv[++i]);
        else if (a == "--readbudget" && i + 1 < argc) readBudget = atoll(argv[++i]);
        else if (a == "--writebudget" && i + 1 < argc) writeBudget = atoll(argv[++i]);
        else sample = argv[i];
    }
    if (!sample) { fprintf(stderr, "usage: env2 [opts] sample.lua\n"); return 2; }
    mkdirp(g_dir);

    lua_State* L = luaL_newstate();
    luaL_openlibs(L);
    if (getenv("ENV2_FAKERBX") || 1) fakeRoblox(L);   // 默认补 Roblox 面
    installHooks(L);

    g_readBudget = readBudget;
    g_writeBudget = writeBudget;

    FILE* f = fopen(sample, "rb");
    if (!f) { perror(sample); return 2; }
    fseek(f, 0, SEEK_END); long n = ftell(f); fseek(f, 0, SEEK_SET);
    std::vector<char> src(n + 1, 0);
    if ((long)fread(src.data(), 1, n, f) != n) return 2;
    fclose(f);

    Luau::CompileOptions o;
    o.optimizationLevel = 0;
    std::string bc = Luau::compile(std::string(src.data(), n), o);
    if (luau_load(L, "@sample", bc.data(), bc.size(), 0) != 0) {
        printf("compile/load failed: %s\n", lua_tostring(L, -1));
        return 1;
    }

    auto t0 = std::chrono::steady_clock::now();
    lua_pushvalue(L, -1);
    int ok = lua_pcall(L, 0, 1, 0);
    double elapsed = std::chrono::duration<double>(std::chrono::steady_clock::now() - t0).count();

    const char* err = (ok != 0) ? lua_tostring(L, -1) : nullptr;
    printf("pcall(module) = %s  elapsed=%.2fs\n", ok == 0 ? "ok" : "error", elapsed);
    if (err) printf("  err = %.300s\n", err);

    int wrapperOk = -1;
    if (!noCall && ok == 0 && lua_isfunction(L, -1)) {
        auto t1 = std::chrono::steady_clock::now();
        lua_pushvalue(L, -1);
        wrapperOk = lua_pcall(L, 0, 0, 0);
        double e2 = std::chrono::duration<double>(std::chrono::steady_clock::now() - t1).count();
        printf("wrapper call = %s  elapsed=%.2fs\n", wrapperOk == 0 ? "ok" : "error", e2);
        if (wrapperOk != 0) printf("  err = %.300s\n", lua_tostring(L, -1));
    }

    printf("reads = %lld  writes = %lld  buffers = %zu\n", g_readCount, g_writeCount, g_stats.size());

    // 落盘
    int dumped = 0;
    for (void* p : g_order) {
        BufStat& s = g_stats[p];
        if (s.len < minLen) continue;
        std::string tag = dumpPrefix.empty() ? "buf" : dumpPrefix;
        char path[1200];
        snprintf(path, sizeof(path), "%s/%s_len%zu_r%lld_w%lld.bin", g_dir.c_str(), tag.c_str(), s.len, s.reads, s.writes);
        FILE* out = fopen(path, "wb");
        if (out) { fwrite(s.ptr, 1, s.len, out); fclose(out); dumped++; }
        if (stats) {
            printf("  BUF len=%zu reads=%lld writes=%lld maxR=%zu maxW=%zu", s.len, s.reads, s.writes, s.maxReadOff, s.maxWriteOff);
            if (s.headCaptured) printf(" head=%02X %02X %02X %02X", (unsigned char)s.head[0], (unsigned char)s.head[1], (unsigned char)s.head[2], (unsigned char)s.head[3]);
            printf("  -> %s\n", path);
        }
    }
    printf("dumped = %d (minlen=%zu, dir=%s)\n", dumped, minLen, g_dir.c_str());
    if (g_every > 0) printf("snapshots = %d  convergedPairs = %d\n", g_snapCount, g_converged);
    return ok == 0 ? 0 : 1;
}

// ==================== 极简 Roblox 面（只补目标真正引用的 47 个全局） ====================
// 目的：让 Luraph 外壳能构建 244 项表 + 跑解码段；不模拟游戏逻辑。
static void fakeRoblox(lua_State* L) {
    // 通用"假值对象"：可索引、可调用、可比较，永远返回自己
    // 用 table + __index/__call 实现（比 userdata 简单，够用）
    const char* code = R"LUAU(
local function mk(name)
  local t = {}
  local mt = {}
  mt.__index = function(self, k)
    if k == "__name" then return name end
    local v = mk(name .. "." .. tostring(k))
    rawset(self, k, v)
    return v
  end
  mt.__call = function(self, ...) return mk(name .. "()") end
  mt.__tostring = function() return "Fake(" .. name .. ")" end
  mt.__len = function() error(name .. " has no length", 0) end
  mt.__eq = function(a, b) return rawequal(a, b) end
  return setmetatable(t, mt)
end

-- 数值常量（目标会 new 出来）
local function num(v) return function() return v end end

Vector3 = mk("Vector3");  Vector3.new = function(x, y, z) return { X = x or 0, Y = y or 0, Z = z or 0 } end
Vector2 = mk("Vector2");  Vector2.new = function(x, y) return { X = x or 0, Y = y or 0 } end
CFrame  = mk("CFrame");   CFrame.new  = function(...) return {} end
Color3  = mk("Color3");   Color3.new  = function(r, g, b) return { R = r or 0, G = g or 0, B = b or 0 } end
UDim    = mk("UDim");     UDim.new    = function(s, o) return { Scale = s or 0, Offset = o or 0 } end
UDim2   = mk("UDim2");    UDim2.new   = function(...) return {} end
Rect    = mk("Rect");     Rect.new    = function(...) return {} end
Enum    = mk("Enum")
Instance= mk("Instance"); Instance.new = function(cls) return mk("Instance:" .. tostring(cls)) end
Random  = mk("Random");   Random.new  = function() return { NextInteger = function(_, a, b) return a or 0 end,
                                                          NextNumber  = function() return 0 end } end
game      = mk("game")
workspace = mk("workspace")
scratch   = mk("scratch")
Path2DControlPoint = mk("Path2DControlPoint")
task      = { wait = function() end, spawn = function(f) f() end, defer = function(f) f() end,
              delay = function(_, f) f() end, cancel = function() end }
utf8      = utf8 or { char = function(c) return string.char(c) end, len = function(s) return #s end,
                      codepoint = function(s) return s:byte() end, offset = function() return 1 end,
                      codes = function(s) local i = 1; return function() if i <= #s then local c = i; i = i + 1; return c, s:byte(c) end end end }
hookfunction = function(t, r) return t end
loadstring   = loadstring or function(s) return nil end
identifyexecutor = function() return "env2", "1.0" end
rawequal, rawlen, rawget, rawset = rawequal, rawlen, rawget, rawset
vector = vector or { create = function(x, y, z) return { X = x or 0, Y = y or 0, Z = z or 0 } end }
)LUAU";
    Luau::CompileOptions fo; fo.optimizationLevel = 0;
    std::string fbc = Luau::compile(std::string(code), fo);
    if (luau_load(L, "@fakerbx", fbc.data(), fbc.size(), 0) != 0) {
        printf("fakerbx load failed: %s\n", lua_tostring(L, -1));
        lua_pop(L, 1);
        return;
    }
    if (lua_pcall(L, 0, 0, 0) != 0) {
        printf("fakerbx run failed: %s\n", lua_tostring(L, -1));
        lua_pop(L, 1);
    }
}
