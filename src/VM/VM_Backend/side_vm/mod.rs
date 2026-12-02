// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
//! 副 VM（栈式门禁虚拟机）。
//!
//! 当前进度：**阶段 0 —— 线格式**。尚未接入 `impl_generator.rs` 的 `parts` 数组，
//! 因此不影响任何现有产物。设计见 `AI必读/副VM拆分方案.md`。
//!
//! 模块划分：
//! - [`wire`] —— 段表/段体的 Rust 侧编解码与单测（方案 §4）
//! - [`lua_wire`] —— 同一格式的 Lua 侧读取器生成（方案 §4）
//! - [`isa`] —— 22 条栈式指令、操作码随机映射、汇编器（方案 §5）
//! - [`interp`] —— 分派器源码生成（方案 §5/§6 阶段 1）

pub mod interp;
pub mod isa;
pub mod lua_wire;
pub mod wire;

pub use interp::build_dispatcher;
pub use isa::{Assembler, Op, OpMap};
pub use lua_wire::LuaWire;
pub use wire::{Seg, SegIds, WireBuilder};
