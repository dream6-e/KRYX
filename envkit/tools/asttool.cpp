// asttool: 用真 Luau 解析器处理目标文件，输出结构统计（不执行）
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <string>
#include <vector>
#include <map>
#include "Luau/Common.h"
#include "Luau/Ast.h"
#include "Luau/Parser.h"
#include "Luau/ParseOptions.h"

struct V : Luau::AstVisitor {
    int nodes=0, funcs=0, ifs=0, loops=0, tables=0, strs=0;
    long long strBytes=0;
    int maxDepth=0, depth=0;
    std::map<std::string,int> globals;
    std::vector<std::pair<long long,long long>> bigStrings;   // (bytes, location begin)
    bool visit(Luau::AstNode* n) override {
        if (!n) return false;
        nodes++; (void)depth;
        return true;
    }

    bool visit(Luau::AstStatFunction* n) override { funcs++; return true; }
    bool visit(Luau::AstExprFunction* n) override { funcs++; return true; }
    bool visit(Luau::AstStatIf* n) override { ifs++; return true; }
    bool visit(Luau::AstExprIfElse* n) override { ifs++; return true; }
    bool visit(Luau::AstStatWhile* n) override { loops++; return true; }
    bool visit(Luau::AstStatFor* n) override { loops++; return true; }
    bool visit(Luau::AstStatForIn* n) override { loops++; return true; }
    bool visit(Luau::AstStatRepeat* n) override { loops++; return true; }
    bool visit(Luau::AstExprTable* n) override { tables++; return true; }
    bool visit(Luau::AstExprConstantString* n) override {
        strs++; strBytes += (long long)n->value.size;
        if (n->value.size > 1000) bigStrings.push_back(std::make_pair((long long)n->value.size, (long long)n->location.begin.line));
        return true;
    }
    bool visit(Luau::AstExprGlobal* n) override {
        globals[std::string(n->name.value)]++;
        return true;
    }
};

int main(int argc, char** argv) {
    Luau::assertHandler() = +[](const char*, const char*, int, const char*){ return 0; };
    if (argc < 2) { fprintf(stderr, "usage: asttool file.lua\n"); return 2; }
    FILE* f = fopen(argv[1], "rb"); if (!f) { perror("open"); return 2; }
    fseek(f,0,SEEK_END); long n=ftell(f); fseek(f,0,SEEK_SET);
    std::vector<char> buf(n+1, 0);
    if (fread(buf.data(),1,n,f)!=(size_t)n) return 2;
    fclose(f);

    Luau::Allocator namAlloc;
    Luau::AstNameTable names(namAlloc);
    Luau::ParseOptions opts;
    Luau::Allocator alloc;
    Luau::ParseResult res = Luau::Parser::parse(buf.data(), (size_t)n, names, alloc, opts);
    if (!res.errors.empty()) {
        printf("PARSE_ERRORS %zu\n", res.errors.size());
        int shown=0;
        for (auto& e : res.errors) {
            printf("  [line %u col %u offset %u] %s\n", e.getLocation().begin.line, e.getLocation().begin.column, 0u, e.getMessage().c_str());
            if (++shown>=8) break;
        }
        if (!res.root) return 1;
    }
    printf("PARSE_OK\n");
    V v; res.root->visit(&v);
    printf("nodes=%d funcs=%d ifs=%d loops=%d tables=%d strings=%d strBytes=%lld\n",
        v.nodes, v.funcs, v.ifs, v.loops, v.tables, v.strs, v.strBytes);
    printf("globalRefs=%zu\n", v.globals.size());
    for (auto& kv : v.globals) printf("  G %s = %d\n", kv.first.c_str(), kv.second);
    printf("bigStrings=%zu\n", v.bigStrings.size());
    for (auto& p : v.bigStrings) printf("  S %lld bytes at line %lld\n", p.first, p.second);
    return 0;
}
