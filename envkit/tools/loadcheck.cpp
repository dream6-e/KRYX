// loadcheck: 用 luau-0.735 的 luau_load 做「字节码合法性判定」——只读不执行
#include <cstdio>
#include <cstdlib>
#include <vector>
#include <string>
#include "lua.h"
#include "lualib.h"
#include "Luau/Compiler.h"
int main(int argc, char** argv) {
    if (argc < 2) { fprintf(stderr, "usage: loadcheck file\n"); return 2; }
    FILE* f = fopen(argv[1], "rb");
    if (!f) { perror("open"); return 2; }
    fseek(f, 0, SEEK_END); long n = ftell(f); fseek(f, 0, SEEK_SET);
    std::vector<char> buf(n + 8, 0);   // 尾部留 8 字节零，避免越界读
    if (fread(buf.data(), 1, n, f) != (size_t)n) { fclose(f); return 2; }
    fclose(f);
    lua_State* L = luaL_newstate();
    luaL_openlibs(L);
    int st = luau_load(L, "@cand", buf.data(), (size_t)n, 0);
    if (st == 0) { printf("OK\tproto=%s\n", lua_tostring(L, -1) ? "?" : "?"); return 0; }
    const char* err = lua_tostring(L, -1);
    printf("FAIL\t%s\n", err ? err : "(no msg)");
    return 1;
}
