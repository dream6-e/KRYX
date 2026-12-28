// emit scattered data, startup reconstruction, and a generated interpreter.

use crate::ast::{Ast, Kind, NodeId, SymId};
use crate::lex::LuaVersion;
use crate::parse::Parser;
use crate::rng::Rng;
use crate::Error;

use super::data;
use super::instruction_mutation;
use super::layout::Layout;
use super::opcodes::Weights;
use super::runtime;
use super::Proto;

fn body_of(ast: &Ast, id: NodeId) -> Result<NodeId, Error> {
    match &ast.node(id).kind {
        Kind::Top { body } => Ok(*body),
        _ => Err(Error::General("vm: expected a top node".into())),
    }
}

fn stmts_of(ast: &Ast, id: NodeId) -> Result<Vec<NodeId>, Error> {
    match &ast.node(id).kind {
        Kind::Block { stmts } => Ok(stmts.clone()),
        _ => Err(Error::General("vm: expected a block".into())),
    }
}

// The binary-search dispatcher and its bad-op path share this local state.
fn keep_dispatch_state_name(ast: &mut Ast, first_runtime_sym: usize) -> Result<SymId, Error> {
    let mut state = None;
    for (id, sym) in ast.syms.iter().enumerate().skip(first_runtime_sym) {
        if sym.name == "opcode" {
            if state.replace(id as u32).is_some() {
                return Err(Error::General(
                    "vm: runtime has multiple opcode state symbols".into(),
                ));
            }
        }
    }
    let state =
        state.ok_or_else(|| Error::General("vm: runtime has no opcode state symbol".into()))?;
    let symbol = &mut ast.syms[state as usize];
    symbol.name = "_".into();
    symbol.keep_name = true;
    Ok(state)
}

// Replace the literal threshold on every `opcode <= split` comparison in the
// dispatch tree with `d(t[split])`, where `t` is a per-build mask table
// (split -> affine-masked id, parameters from the layout) and `d` inverts
// the mask: `local function d(v) return ((v - B) % M) * INV % M end`.
// Both names are keep_name so the emitted code reads literally
// `if _ <= d(t[538983]) then`. Leaf `== id` tests stay as they are.
fn install_opcode_mask(
    ast: &mut Ast,
    top: NodeId,
    opcode_sym: SymId,
    layout: &Layout,
) -> Result<(), Error> {
    let mut loop_body = None;
    for n in ast.collect(top) {
        if let Kind::LocalFuncDecl { sym, body, .. } = &ast.node(n).kind {
            if ast.sym_name(*sym) == "loop" {
                if loop_body.replace(*body).is_some() {
                    return Err(Error::General("vm: multiple loop functions".into()));
                }
            }
        }
    }
    let loop_body = loop_body.ok_or_else(|| Error::General("vm: no loop function".into()))?;
    // (node, lhs, split id) for every threshold comparison in the tree
    let mut splits: Vec<(NodeId, NodeId, i64)> = Vec::new();
    for n in ast.collect(loop_body) {
        if let Kind::Le { lhs, rhs } = &ast.node(n).kind {
            let (l, r) = (*lhs, *rhs);
            let is_opcode = matches!(ast.kind(l), Kind::Var { sym } if *sym == opcode_sym);
            if is_opcode {
                if let Kind::Number {
                    value: crate::ast::Num::F(v),
                } = ast.kind(r)
                {
                    splits.push((n, l, *v as i64));
                }
            }
        }
    }
    if splits.is_empty() {
        return Ok(());
    }
    let mut ids: Vec<i64> = splits.iter().map(|&(_, _, s)| s).collect();
    ids.sort_unstable();
    ids.dedup();

    let t_sym = ast.fresh_sym();
    ast.syms[t_sym as usize].name = "t".into();
    ast.syms[t_sym as usize].keep_name = true;
    let d_sym = ast.fresh_sym();
    ast.syms[d_sym as usize].name = "d".into();
    ast.syms[d_sym as usize].keep_name = true;
    let v_sym = ast.fresh_sym();
    ast.syms[v_sym as usize].name = "v".into();

    let mut entries = Vec::new();
    for id in &ids {
        let key = ast.int(*id);
        let value = ast.int(layout.mask_enc(*id));
        entries.push(ast.add(Kind::KeyedEntry { key, value }));
    }
    let table = ast.add(Kind::Table { entries });
    let t_decl = ast.add(Kind::LocalDecl {
        syms: vec![t_sym],
        exprs: vec![table],
        ids: Vec::new(),
    });

    let modulus = layout.line_base;
    let v_node = ast.var(v_sym);
    let b_node = ast.int(layout.mask_add);
    let sub = ast.add(Kind::Sub { lhs: v_node, rhs: b_node });
    let mod_node = ast.int(modulus);
    let m1 = ast.add(Kind::Mod { lhs: sub, rhs: mod_node });
    let inv_node = ast.int(layout.mask_inv);
    let mul = ast.add(Kind::Mul { lhs: m1, rhs: inv_node });
    let mod_node2 = ast.int(modulus);
    let expr = ast.add(Kind::Mod { lhs: mul, rhs: mod_node2 });
    let ret = ast.add(Kind::Return { args: vec![expr] });
    let fn_body = ast.block(vec![ret]);
    let v_arg = ast.var(v_sym);
    let d_decl = ast.add(Kind::LocalFuncDecl {
        sym: d_sym,
        args: vec![v_arg],
        body: fn_body,
    });

    match &mut ast.node_mut(loop_body).kind {
        Kind::Block { stmts } => {
            stmts.insert(0, d_decl);
            stmts.insert(0, t_decl);
        }
        _ => return Err(Error::General("vm: loop body is not a block".into())),
    }

    for (le_node, lhs, split) in splits {
        let t_var = ast.var(t_sym);
        let key = ast.int(split);
        let idx = ast.index_bracket(t_var, key);
        let d_var = ast.var(d_sym);
        let call = ast.call(d_var, vec![idx]);
        *ast.kind_mut(le_node) = Kind::Le { lhs, rhs: call };
    }
    Ok(())
}

fn collect_weights(proto: &super::Proto, out: &mut Weights) {
    let count = proto.code.len();
    let mut depth = vec![0u32; count + 1];
    for (index, ins) in proto.code.iter().enumerate() {
        let pc = index + 1;
        let target = match ins.op {
            super::Op::Jmp => ins.args.first().map(|a| a.num()),
            super::Op::JTrue | super::Op::JFalse => ins.args.get(1).map(|a| a.num()),
            super::Op::ForNext => ins.args.get(3).map(|a| a.num()),
            super::Op::IterNext => match ins.args.get(3) {
                Some(super::Arg::L(list)) => {
                    if list.len() > 3 && list[3] > 0 {
                        Some(list[3])
                    } else {
                        list.first().copied()
                    }
                }
                _ => None,
            },
            _ => None,
        };
        if let Some(target) = target {
            if target >= 1 && target <= pc as i64 {
                let start = target as usize;
                for d in &mut depth[start..=pc] {
                    *d += 1;
                }
            }
        }
    }
    for (index, ins) in proto.code.iter().enumerate() {
        let d = depth[index + 1].min(6);
        let weight = 1u64 << (d * 4);
        let slot = ins.op as usize;
        if slot < out.len() {
            out[slot] = out[slot].saturating_add(weight);
        }
    }
    for child in &proto.children {
        collect_weights(child, out);
    }
}

fn opcode_weights(proto: &super::Proto) -> Weights {
    let mut weights = [0u64; super::opcodes::WEIGHT_COUNT];
    collect_weights(proto, &mut weights);
    weights
}

pub fn run(
    ast: &mut Ast,
    mut proto: Proto,
    rng: &mut Rng,
    version: LuaVersion,
) -> Result<(), Error> {
    // This pass runs on semantic VM instructions only: it does not touch the
    // AST and keeps one instruction per instruction so control-flow addresses
    // remain stable. The selected variants are then included in dispatch weights
    // and receive randomized ids through the usual layout.
    instruction_mutation::run(&mut proto, rng);
    let layout = Layout::new(rng);
    // Keep dispatch weights based on the compiler's CFG, before bytecode
    // addresses are shuffled and branch operands are tokenized.
    let weights = opcode_weights(&proto);
    super::control_flow::run(&mut proto, rng);
    let (data_source, tables, root) = data::encode(&proto, &layout, rng);
    let initializer = format!("rebuild({},{},{})", data_source, tables, root);
    let chunk = ast
        .sources
        .first()
        .map(|s| {
            s.path
                .rsplit(['/', '\\'])
                .next()
                .unwrap_or(&s.path)
                .to_string()
        })
        .unwrap_or_else(|| "?".to_string());
    let runtime_source = runtime::build(&layout, version, &chunk, ast.host_wrapper, &weights)
        .replacen("__PROTOTYPES__", &initializer, 1);
    let source = format!("{}{}", data::rebuild(&layout), runtime_source);
    let bytes = source.as_bytes().to_vec();
    let src = ast.source_internal("VM", bytes.clone());
    let first_runtime_sym = ast.syms.len();
    let top = Parser::parse_fragment(ast, &bytes, src, version)?;
    let opcode_sym = keep_dispatch_state_name(ast, first_runtime_sym)?;
    install_opcode_mask(ast, top, opcode_sym, &layout)?;

    let body = body_of(ast, top)?;
    let stmts = stmts_of(ast, body)?;
    let last = *stmts
        .last()
        .ok_or_else(|| Error::General("vm: runtime template has no body".into()))?;
    let return_args = match &ast.node(last).kind {
        Kind::Return { args } => args.clone(),
        _ => {
            return Err(Error::General(
                "vm: runtime template is not a return".into(),
            ))
        }
    };
    let invocation = *return_args
        .first()
        .ok_or_else(|| Error::General("vm: runtime template has no invocation".into()))?;
    let (runtime_node, outer_args) = match &ast.node(invocation).kind {
        Kind::Call { base, args } => (*base, args.clone()),
        _ => {
            return Err(Error::General(
                "vm: runtime invocation is not a call".into(),
            ))
        }
    };
    let rebuild = *outer_args
        .first()
        .ok_or_else(|| Error::General("vm: runtime invocation has no rebuild".into()))?;
    let data_node = match &ast.node(rebuild).kind {
        Kind::Call { args, .. } => *args
            .first()
            .ok_or_else(|| Error::General("vm: rebuild has no data".into()))?,
        _ => return Err(Error::General("vm: rebuild is not a call".into())),
    };
    if !matches!(ast.node(runtime_node).kind, Kind::FuncLit { .. }) {
        return Err(Error::General("vm: runtime is not a function".into()));
    }
    if !matches!(ast.node(data_node).kind, Kind::Table { .. }) {
        return Err(Error::General("vm: data is not a table".into()));
    }
    ast.vm_runtime = Some(runtime_node);
    ast.vm_data = Some(data_node);
    crate::bind::analyze(ast)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emit_generates_a_parsed_runtime() {
        let (mut ast, _) = crate::parse_str(
            b"local a = 1\nreturn function(x) return x + a end",
            LuaVersion::Lua51,
        )
        .unwrap();
        let proto = crate::vm::compile(&mut ast).unwrap();
        let mut rng = Rng::new(99);
        run(&mut ast, proto, &mut rng, LuaVersion::Lua51).unwrap();
        let runtime = ast.vm_runtime.expect("runtime node");
        let data = ast.vm_data.expect("data node");
        assert!(matches!(ast.node(runtime).kind, Kind::FuncLit { .. }));
        assert!(matches!(ast.node(data).kind, Kind::Table { .. }));
        assert!(matches!(ast.node(ast.root).kind, Kind::Top { .. }));

        let state = ast
            .syms
            .iter()
            .position(|sym| sym.name == "_" && sym.keep_name)
            .expect("protected VM opcode state");
        let mut names_rng = Rng::new(100);
        let mut generator = crate::names::NameGen::new(crate::names::GenKind::Letters);
        generator.prepare(&mut names_rng);
        crate::names::rename(
            &mut ast,
            &generator,
            "",
            crate::lex::conventions(LuaVersion::Lua51).keywords,
        )
        .unwrap();
        assert_eq!(ast.syms[state].name, "_");

        let mut unparser = crate::unparse::Unparser::new(LuaVersion::Lua51, false, false, false);
        let (output, _) = unparser.unparse(&mut ast, &mut names_rng).unwrap();
        let compact: String = output.chars().filter(|c| !c.is_whitespace()).collect();
        assert!(
            compact.contains("if_<="),
            "VM threshold dispatch must use `_`"
        );
    }
}
