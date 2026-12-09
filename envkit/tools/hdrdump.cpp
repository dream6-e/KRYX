#include <cstdio>
#include <string>
#include <vector>
#include "Luau/Compiler.h"
#include "Luau/BytecodeBuilder.h"
int main(){
    std::string src = "local a=1 local b='x' local function f(x,y) return x+y end return f(a,b)";
    Luau::CompileOptions o;
    std::string bc = Luau::compile(src, o);
    printf("bytecode size = %zu\n", bc.size());
    printf("first 16 bytes:");
    for (size_t i=0;i<16 && i<bc.size();i++) printf(" %02X", (unsigned char)bc[i]);
    printf("\n");
    return 0;
}
