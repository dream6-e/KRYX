// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
use super::ast::{Block, Call, Expr, PrefixExpr, Stmt, TableField, Var, VarId};
use super::codegen::CodegenContext;
use super::renamer::Renamer;
use super::token::{Token, TokenType};
use rand::{rng, seq::SliceRandom};
use std::collections::{HashMap, HashSet};

fn library_root(name: &str) -> bool {
    matches!(
        name,
        "buffer"
            | "bit32"
            | "bit"
            | "string"
            | "math"
            | "table"
            | "coroutine"
            | "utf8"
            | "os"
            | "debug"
            | "io"
    )
}

fn direct_library_function(prefix: &PrefixExpr) -> Option<(String, String)> {
    if let PrefixExpr::Var(Var::Member(root, member)) = prefix {
        if let PrefixExpr::Var(Var::Name(name, VarId(0))) = root.as_ref() {
            if library_root(name) {
                return Some((name.clone(), member.clone()));
            }
        }
    }
    None
}

fn visit_prefix(prefix: &PrefixExpr, found: &mut HashSet<String>) {
    match prefix {
        PrefixExpr::Var(var) => visit_var(var, found),
        PrefixExpr::Call(call) => visit_call(call, found),
        PrefixExpr::Paren(expr) => visit_expr(expr, found),
    }
}

fn visit_var(var: &Var, found: &mut HashSet<String>) {
    match var {
        Var::Name(..) => {}
        Var::Index(prefix, expr) => {
            visit_prefix(prefix, found);
            visit_expr(expr, found);
        }
        Var::Member(prefix, _) => visit_prefix(prefix, found),
    }
}

fn visit_call(call: &Call, found: &mut HashSet<String>) {
    match call {
        Call::Normal(prefix, args) => {
            if let Some((root, member)) = direct_library_function(prefix) {
                found.insert(format!("{}.{}", root, member));
            }
            visit_prefix(prefix, found);
            for arg in args {
                visit_expr(arg, found);
            }
        }
        Call::Method(prefix, _, args) => {
            visit_prefix(prefix, found);
            for arg in args {
                visit_expr(arg, found);
            }
        }
    }
}

fn visit_expr(expr: &Expr, found: &mut HashSet<String>) {
    match expr {
        Expr::Nil | Expr::Boolean(_) | Expr::Number(_) | Expr::String(_) | Expr::Vararg => {}
        Expr::FuncDef(..) => {} // 函数体属于新的局部作用域
        Expr::Table(fields) => {
            for field in fields {
                match field {
                    TableField::List(e) => visit_expr(e, found),
                    TableField::Rec(k, v) => {
                        visit_expr(k, found);
                        visit_expr(v, found);
                    }
                }
            }
        }
        Expr::BinOp(_, a, b) => {
            visit_expr(a, found);
            visit_expr(b, found);
        }
        Expr::IfExpr(c, t, e) => {
            visit_expr(c, found);
            visit_expr(t, found);
            visit_expr(e, found);
        }
        Expr::UnOp(_, e) => visit_expr(e, found),
        Expr::Prefix(p) => visit_prefix(p, found),
    }
}

fn visit_stmt(stmt: &Stmt, found: &mut HashSet<String>) {
    // 只扫描属于当前 Block 的表达式；子 Block 和函数体会自行收集并声明别名。
    match stmt {
        Stmt::Assign(vars, exprs) => {
            for v in vars {
                match v {
                    Var::Index(p, e) => {
                        visit_prefix(p, found);
                        visit_expr(e, found);
                    }
                    Var::Member(p, _) => visit_prefix(p, found),
                    Var::Name(..) => {}
                }
            }
            for e in exprs {
                visit_expr(e, found);
            }
        }
        Stmt::CompoundAssign(v, _, e) => {
            visit_var(v, found);
            visit_expr(e, found);
        }
        Stmt::Call(call) => visit_call(call, found),
        Stmt::Do(_)
        | Stmt::While(_, _)
        | Stmt::Repeat(_, _)
        | Stmt::For { .. }
        | Stmt::ForIn { .. }
        | Stmt::Function { .. }
        | Stmt::LocalFunction { .. } => match stmt {
            Stmt::While(cond, _) => visit_expr(cond, found),
            Stmt::Repeat(_, cond) => visit_expr(cond, found),
            Stmt::For {
                init, limit, step, ..
            } => {
                visit_expr(init, found);
                visit_expr(limit, found);
                if let Some(s) = step {
                    visit_expr(s, found);
                }
            }
            Stmt::ForIn { exprs, .. } => {
                for e in exprs {
                    visit_expr(e, found);
                }
            }
            _ => {}
        },
        Stmt::If { cond, else_ifs, .. } => {
            visit_expr(cond, found);
            for (c, _) in else_ifs {
                visit_expr(c, found);
            }
        }
        Stmt::LocalAssign(_, exprs) => {
            for e in exprs {
                visit_expr(e, found);
            }
        }
    }
}

fn short_alias_candidate(mut index: usize, letters: &[char]) -> String {
    let base = letters.len();
    if index < base {
        return letters[index].to_string();
    }
    index -= base;
    format!("{}{}", letters[index / base], letters[index % base])
}

pub fn begin_block(block: &Block, ctx: &CodegenContext) -> Vec<(String, String, String)> {
    let mut found = HashSet::new();
    for stmt in &block.stmts {
        visit_stmt(stmt, &mut found);
    }
    let mut keys: Vec<String> = found.into_iter().collect();
    keys.sort();
    keys.shuffle(&mut rng());
    let mut scope = HashMap::new();
    let mut declarations = Vec::new();
    let ren = Renamer::new();
    for key in keys {
        let alias = {
            let mut letters: Vec<char> = ('a'..='z').chain('A'..='Z').collect();
            letters.shuffle(&mut rng());
            let mut counter = ctx.library_alias_counter.borrow_mut();
            let mut used = ctx.library_alias_used.borrow_mut();
            loop {
                let candidate = short_alias_candidate(*counter % 2704, &letters);
                *counter = (*counter + 1) % 2704;
                let conflicts_mapping = ctx.mapping.values().any(|name| name == &candidate);
                if !used.contains(&candidate)
                    && !conflicts_mapping
                    && !matches!(candidate.as_str(), "_" | "a" | "b" | "c" | "d")
                    && !ren.is_keyword(&candidate)
                    && !ren.is_safe_global(&candidate)
                {
                    used.insert(candidate.clone());
                    break candidate;
                }
            }
        };
        let Some((root, member)) = key
            .split_once('.')
            .map(|(a, b)| (a.to_string(), b.to_string()))
        else {
            continue;
        };
        scope.insert(key, alias.clone());
        declarations.push((alias, root, member));
    }
    ctx.library_scopes.borrow_mut().push(scope);
    declarations
}

pub fn end_block(ctx: &CodegenContext) {
    ctx.library_scopes.borrow_mut().pop();
}

pub fn lookup(prefix: &PrefixExpr, ctx: &CodegenContext) -> Option<String> {
    let (root, member) = direct_library_function(prefix)?;
    let key = format!("{}.{}", root, member);
    ctx.library_scopes
        .borrow()
        .iter()
        .rev()
        .find_map(|s| s.get(&key).cloned())
}

fn push(tokens: &mut Vec<Token>, text: &str, token_type: TokenType) {
    tokens.push(Token {
        text: text.to_string(),
        token_type,
    });
}

pub fn emit_declarations(decls: &[(String, String, String)], tokens: &mut Vec<Token>) {
    if decls.is_empty() {
        return;
    }
    push(tokens, "local", TokenType::Keyword);
    for (i, (alias, _, _)) in decls.iter().enumerate() {
        if i > 0 {
            push(tokens, ",", TokenType::Symbol);
        }
        push(tokens, alias, TokenType::Identifier);
    }
    push(tokens, "=", TokenType::Symbol);
    for (i, (_, root, member)) in decls.iter().enumerate() {
        if i > 0 {
            push(tokens, ",", TokenType::Symbol);
        }
        push(tokens, root, TokenType::Identifier);
        push(tokens, ".", TokenType::Symbol);
        push(tokens, member, TokenType::Identifier);
    }
}
