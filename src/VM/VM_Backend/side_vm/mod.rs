// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
//! 副 VM（栈式门禁虚拟机）。
//!
//! 当前进度：**阶段 0/1/2/3 已完成**（线格式、栈式 VM 骨架、环境绑定探针、KX1 解密链 IR）。
//! 接入点由 [`emit`] 提供，产物侧由 `impl_generator.rs` 的 `parts` 引用（阶段 1.1）。
//! 设计见 `AI必读/副VM拆分方案.md`，信号见 `AI必读/副VM检测信号清单.md`。
//!
//! 模块划分：
//! - [`wire`] —— 段表/段体的 Rust 侧编解码与单测（方案 §4）
//! - [`lua_wire`] —— 同一格式的 Lua 侧读取器生成（方案 §4）
//! - [`isa`] —— 22 条栈式指令、操作码随机映射、汇编器（方案 §5）
//! - [`interp`] —— 分派器源码生成（方案 §5/§6 阶段 1）
//! - [`probe`] —— 环境绑定探针与 key 字节码（方案 §6 阶段 2）
//! - [`ir`] —— IR 构建器：构建期寄存器风格，产物仍是纯栈字节码
//! - [`kx1_ir`] —— KX1 解密链的 IR 程序（方案 §6 阶段 3）
//! - [`emit`] —— 把分派器 + 字节码编成产物可用的 Lua 段（方案 §6 阶段 1.1）

pub mod chunk_oracle;
pub mod dec_chunk_ir;
pub mod emit;
pub mod interp;
pub mod iter_chunk;
pub mod ir;
pub mod isa;
pub mod kx1_ir;
pub mod lua_wire;
pub mod probe;
pub mod wire;

pub use interp::build_dispatcher;
pub use isa::{Assembler, Op, OpMap};
pub use lua_wire::LuaWire;
pub use probe::{BoundVm, Probes};
pub use wire::{Seg, SegIds, WireBuilder};
