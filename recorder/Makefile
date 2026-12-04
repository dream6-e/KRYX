# envlog — 通用 Luau 环境记录器（基于 luau-0.735 源码 + C++ 宿主层）
LUAU := ../Environment/vendor/luau-0.735
BUILD := build
CXX ?= g++
CXXFLAGS := -O2 -std=c++17 -DNDEBUG -Wno-unused -Wno-maybe-uninitialized -fno-math-errno
VM_CXXFLAGS := -O2 -std=c++11 -DNDEBUG -Wno-unused -fno-math-errno
INCLUDES := -I$(LUAU)/Common/include -I$(LUAU)/Ast/include -I$(LUAU)/Bytecode/include -I$(LUAU)/Compiler/include -I$(LUAU)/VM/include
VM_SOURCES := $(wildcard $(LUAU)/VM/src/*.cpp)
LIB_SOURCES := $(wildcard $(LUAU)/Common/src/*.cpp) $(wildcard $(LUAU)/Ast/src/*.cpp) $(wildcard $(LUAU)/Bytecode/src/*.cpp) $(wildcard $(LUAU)/Compiler/src/*.cpp)
VM_OBJECTS := $(patsubst $(LUAU)/VM/src/%.cpp,$(BUILD)/vm/%.o,$(VM_SOURCES))
LIB_OBJECTS := $(patsubst $(LUAU)/%.cpp,$(BUILD)/lib/%.o,$(LIB_SOURCES))
OBJECTS := $(VM_OBJECTS) $(LIB_OBJECTS) $(BUILD)/envlog.o
envlog: $(OBJECTS)
	$(CXX) $^ -o $@
$(BUILD)/vm/%.o: $(LUAU)/VM/src/%.cpp
	@mkdir -p $(dir $@)
	$(CXX) $< $(VM_CXXFLAGS) $(INCLUDES) -c -o $@
$(BUILD)/lib/%.o: $(LUAU)/%.cpp
	@mkdir -p $(dir $@)
	$(CXX) $< $(CXXFLAGS) $(INCLUDES) -c -o $@
$(BUILD)/envlog.o: envlog.cpp
	@mkdir -p $(BUILD)
	$(CXX) $< $(CXXFLAGS) $(INCLUDES) -c -o $@
clean:
	rm -rf $(BUILD) envlog envlog.jsonl
.PHONY: clean
