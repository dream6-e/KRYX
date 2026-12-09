// runner: 极简 Luau 宿主（只跑我写的驱动脚本，不跑目标样本）
#include <cstdio>
#include <vector>
#include <string>
#include "lua.h"
#include "lualib.h"
#include "Luau/Compiler.h"
static int writefile_l(lua_State* L){ const char* p=luaL_checkstring(L,1); size_t n; const char* d=luaL_checklstring(L,2,&n);
  FILE* f=fopen(p,"wb"); if(!f){ lua_pushboolean(L,0); return 1;} fwrite(d,1,n,f); fclose(f); lua_pushboolean(L,1); return 1; }
static int readfile_l(lua_State* L){ const char* p=luaL_checkstring(L,1); FILE* f=fopen(p,"rb");
  if(!f){ lua_pushnil(L); lua_pushstring(L,"no file"); return 2;} fseek(f,0,SEEK_END); long n=ftell(f); fseek(f,0,SEEK_SET);
  std::vector<char> b(n); if(fread(b.data(),1,n,f)!=(size_t)n){fclose(f);lua_pushnil(L);return 1;} fclose(f);
  lua_pushlstring(L,b.data(),n); return 1; }
int main(int argc,char**argv){
  if(argc<2){fprintf(stderr,"usage: runner driver.lua [arg]\n");return 2;}
  lua_State* L=luaL_newstate(); luaL_openlibs(L);
  lua_pushcfunction(L, writefile_l, "writefile"); lua_setglobal(L,"writefile");
  lua_pushcfunction(L, readfile_l, "readfile"); lua_setglobal(L,"readfile");
  lua_pushcfunction(L, readfile_l, "hostread"); lua_setglobal(L,"hostread");
  lua_pushcfunction(L, writefile_l, "hostwrite"); lua_setglobal(L,"hostwrite");
  // 最小 executor 面：getgenv=全局表
  lua_pushcfunction(L, [](lua_State* L)->int { lua_pushvalue(L, LUA_GLOBALSINDEX); return 1; }, "getgenv");
  lua_setglobal(L,"getgenv");
  // loadstring 面（Luau 的 loadstring 在 Globals 里没有，需要自己提供）
  lua_getglobal(L,"loadstring"); // 可能是 nil
  if (lua_isnil(L,-1)) { lua_pop(L,1);
    // 用 Luau 的 luau_load 实现一个 loadstring
    lua_pushcfunction(L, [](lua_State* L)->int {
      size_t n; const char* s = luaL_checklstring(L,1,&n);
      const char* chunk = luaL_optstring(L,2,"=stdin");
      Luau::CompileOptions o; o.optimizationLevel = 0; std::string bc = Luau::compile(std::string(s,n), o);
      if (luau_load(L, chunk, bc.data(), bc.size(), 0) != 0) { lua_pushnil(L); lua_insert(L,-2); return 2; }
      return 1;
    }, "loadstring");
    lua_setglobal(L,"loadstring");
  } else lua_pop(L,1);
  FILE* f=fopen(argv[1],"rb"); fseek(f,0,SEEK_END); long n=ftell(f); fseek(f,0,SEEK_SET);
  std::vector<char> b(n+1,0); if(fread(b.data(),1,n,f)!=(size_t)n) return 2; fclose(f);
  Luau::CompileOptions o; std::string bc=Luau::compile(std::string(b.data(),n),o);
  if(luau_load(L,"@driver",bc.data(),bc.size(),0)!=0){ printf("compile/load err: %s\n", lua_tostring(L,-1)); return 1; }
  // 传参
  for(int i=2;i<argc;i++) lua_pushstring(L,argv[i]);
  if(lua_pcall(L,argc-2,1,0)!=0){ printf("runtime err: %s\n", lua_tostring(L,-1)); return 1; }
  if(lua_isstring(L,-1)) printf("%s\n", lua_tostring(L,-1));
  return 0;
}
