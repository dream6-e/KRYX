// call and return lowering, ported from vm/calls.lua

use crate::ast::{Kind, NodeId};
use crate::Error;

use super::compiler::Compiler;
use super::opcodes::Op;
use super::{l, n, Arg, KConst};

fn call_op(arity: usize) -> Op {
    match arity {
        0 => Op::Call0,
        1 => Op::Call1,
        2 => Op::Call2,
        _ => Op::Call3,
    }
}

fn tail_call_op(arity: usize) -> Op {
    match arity {
        0 => Op::TailCall0,
        1 => Op::TailCall1,
        2 => Op::TailCall2,
        _ => Op::TailCall3,
    }
}

fn return_op(count: usize) -> Op {
    match count {
        0 => Op::Return0,
        1 => Op::Return1,
        2 => Op::Return2,
        _ => Op::Return3,
    }
}

impl<'a> Compiler<'a> {
    fn release_call(
        &mut self,
        registers: &[u32],
        owned: &[bool],
        tuple: u32,
        function: u32,
        function_owned: bool,
        fixed: bool,
    ) {
        if fixed {
            for (reg, is_owned) in registers.iter().zip(owned.iter()) {
                if *is_owned {
                    self.free(*reg);
                }
            }
        } else {
            self.free(tuple);
        }
        if function_owned {
            self.free(function);
        }
    }

    pub(crate) fn call(&mut self, node: NodeId, count: i64, tail: bool) -> Result<Vec<u32>, Error> {
        let (pass_self, base, name, args) = match self.ast.node(node).kind.clone() {
            Kind::Call { base, args } | Kind::CallStmt { base, args } => {
                (false, base, String::new(), args)
            }
            Kind::PassSelfCall { base, name, args }
            | Kind::PassSelfCallStmt { base, name, args } => (true, base, name, args),
            _ => return Err(Error::General("vm: not a call node".into())),
        };
        let arity = args.len() + if pass_self { 1 } else { 0 };
        let last_expandable = args.last().map(|a| self.expandable(*a)).unwrap_or(false);
        let fixed = arity <= 3 && !last_expandable;
        let mut prefix: Vec<u32> = Vec::new();
        let mut owned_prefix: Vec<bool> = Vec::new();
        let function;
        let function_owned;
        if pass_self {
            let (object, object_owned) = if fixed {
                let (reg, owned) = self.eval_operand(base)?;
                (reg, owned)
            } else {
                (self.expression(base, 1)?[0], true)
            };
            let key = self.load(Some(KConst::Str(name.into_bytes())));
            function = self.alloc();
            function_owned = true;
            self.emit(Op::GetTable, &[n(function), n(object), n(key)]);
            self.emit(Op::CheckMethod, &[n(function), n(object), n(key)]);
            self.free(key);
            prefix.push(object);
            owned_prefix.push(object_owned);
        } else if fixed {
            let (reg, owned) = self.eval_operand(base)?;
            function = reg;
            function_owned = owned;
        } else {
            function = self.expression(base, 1)?[0];
            function_owned = true;
        }
        let mut registers = prefix.clone();
        let mut owned = owned_prefix;
        let mut tuple = 0u32;
        if fixed {
            for argument in &args {
                let (reg, is_owned) = self.eval_operand(*argument)?;
                registers.push(reg);
                owned.push(is_owned);
            }
        } else {
            tuple = self.pack_list(&args, &prefix)?;
        }
        if tail {
            if fixed {
                self.emit(tail_call_op(arity), &[n(function), l(&registers)]);
            } else {
                self.emit(Op::TailCall, &[n(function), n(tuple)]);
            }
            self.release_call(&registers, &owned, tuple, function, function_owned, fixed);
            return Ok(Vec::new());
        }
        let mode: i64 = if count == 0 {
            0
        } else if count == 1 {
            1
        } else {
            -1
        };
        let result = if count != 0 { self.alloc() } else { 0 };
        if result != 0 {
            debug_assert!(result != function, "call result aliases function");
            if fixed {
                debug_assert!(
                    !registers.contains(&result),
                    "call result aliases an argument"
                );
            } else {
                debug_assert!(result != tuple, "call result aliases the argument tuple");
            }
        }
        if fixed {
            self.emit(
                call_op(arity),
                &[n(result), n(function), l(&registers), n(mode)],
            );
        } else {
            self.emit(Op::Call, &[n(result), n(function), n(tuple), n(mode)]);
        }
        self.release_call(&registers, &owned, tuple, function, function_owned, fixed);
        if count == 0 {
            return Ok(Vec::new());
        }
        if count == -1 || count == 1 {
            return Ok(vec![result]);
        }
        let mut results = Vec::new();
        for i in 1..=count {
            let reg = self.alloc();
            self.emit(Op::Take, &[n(reg), n(result), n(i)]);
            results.push(reg);
        }
        self.free(result);
        Ok(results)
    }

    pub(crate) fn fixed_return(&mut self, expressions: &[NodeId]) -> Result<bool, Error> {
        let last_expandable = expressions
            .last()
            .map(|e| self.expandable(*e))
            .unwrap_or(false);
        if expressions.len() > 3 || last_expandable {
            return Ok(false);
        }
        let mut registers = Vec::new();
        let mut owned = Vec::new();
        for expression in expressions {
            let (reg, is_owned) = self.eval_operand(*expression)?;
            registers.push(reg);
            owned.push(is_owned);
        }
        let args: Vec<Arg> = registers.iter().map(|r| n(*r)).collect();
        self.emit(return_op(registers.len()), &args);
        for (reg, is_owned) in registers.into_iter().zip(owned) {
            if is_owned {
                self.free(reg);
            }
        }
        Ok(true)
    }
}
