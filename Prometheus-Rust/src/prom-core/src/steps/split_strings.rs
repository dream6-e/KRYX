// Split Strings step

use crate::ast::*;
use crate::lex::LuaVersion;
use crate::parse::Parser;
use crate::pipeline::StepSpec;
use crate::rng::Rng;
use crate::steps::{Setting, Settings, Step, StepCtx};
use crate::visit::{walk, VData, Visitor};
use crate::Error;

const CUSTOM1: &str = r#"function custom(table)
    local stringTable, str = table[#table], "";
    for i=1,#stringTable, 1 do
        str = str .. stringTable[table[i]];
    end
    return str
end"#;

const CUSTOM2: &str = r#"function custom(tb)
	local str = "";
	for i=1, #tb / 2, 1 do
		str = str .. tb[#tb / 2 + tb[i]];
	end
	return str
end"#;

pub struct SplitStrings {
    threshold: f64,
    min_len: i64,
    max_len: i64,
    concat: String,
    custom_type: String,
    local_count: i64,
}

impl SplitStrings {
    pub fn new(spec: &StepSpec) -> Result<SplitStrings, Error> {
        let d = [
            Setting::num("Threshold", 1.0).min(0.0).max(1.0),
            Setting::num("MinLength", 5.0).min(1.0),
            Setting::num("MaxLength", 5.0).min(1.0),
            Setting::enumeration(
                "ConcatenationType",
                "custom",
                &["strcat", "table", "custom"],
            ),
            Setting::enumeration(
                "CustomFunctionType",
                "global",
                &["global", "local", "inline"],
            ),
            Setting::num("CustomLocalFunctionsCount", 2.0).min(1.0),
        ];
        let s = Settings::parse(spec, "Split Strings", &d)?;
        Ok(SplitStrings {
            threshold: s.num("Threshold"),
            min_len: s.num("MinLength") as i64,
            max_len: s.num("MaxLength") as i64,
            concat: s.string("ConcatenationType").to_string(),
            custom_type: s.string("CustomFunctionType").to_string(),
            local_count: s.num("CustomLocalFunctionsCount") as i64,
        })
    }
}

// parse one of the two custom concatenation functions and turn it into a literal
fn custom_literal(ast: &mut Ast, variant: usize, span: Span) -> NodeId {
    let (label, code) = if variant == 1 {
        ("SplitStrings.CustomFunction1", CUSTOM1)
    } else {
        ("SplitStrings.CustomFunction2", CUSTOM2)
    };
    let src = ast.source_internal(label, code.as_bytes().to_vec());
    let saved = ast.root;
    let top = Parser::parse_fragment(ast, code.as_bytes(), src, LuaVersion::Lua51)
        .expect("split strings custom function");
    ast.root = saved;
    let body = match ast.node(top).kind {
        Kind::Top { body } => body,
        _ => unreachable!(),
    };
    let first = match ast.node(body).kind {
        Kind::Block { ref stmts } => stmts[0],
        _ => unreachable!(),
    };
    match ast.node(first).kind.clone() {
        Kind::FuncDecl { args, body, .. } => {
            let lit = ast.add(Kind::FuncLit { args, body });
            ast.fill(lit, Some(span));
            lit
        }
        _ => unreachable!(),
    }
}

fn custom_args(ast: &mut Ast, chunks: &[Vec<u8>], rng: &mut Rng, variant: usize) -> Vec<NodeId> {
    let n = chunks.len();
    let mut shuffled_indices: Vec<i64> = (1..=n as i64).collect();
    rng.shuffle(&mut shuffled_indices);
    let mut shuffled: Vec<Vec<u8>> = vec![Vec::new(); n];
    for (i, v) in shuffled_indices.iter().enumerate() {
        shuffled[*v as usize - 1] = chunks[i].clone();
    }

    let mut args = Vec::new();
    for v in &shuffled_indices {
        args.push(ast.num(*v as f64));
    }
    if variant == 1 {
        let mut entries = Vec::new();
        for chunk in &shuffled {
            let s = ast.string(chunk.clone());
            entries.push(ast.add(Kind::TableEntry { value: s }));
        }
        let tb = ast.add(Kind::Table { entries });
        args.push(tb);
    } else {
        for chunk in &shuffled {
            let s = ast.string(chunk.clone());
            args.push(s);
        }
    }
    let mut entries = Vec::new();
    for v in args {
        entries.push(ast.add(Kind::TableEntry { value: v }));
    }
    vec![ast.add(Kind::Table { entries })]
}

fn strcat_node(ast: &mut Ast, chunks: &[Vec<u8>]) -> NodeId {
    let mut generated = None;
    for chunk in chunks {
        let s = ast.string(chunk.clone());
        generated = Some(match generated {
            Some(prev) => ast.add(Kind::Concat { lhs: prev, rhs: s }),
            None => s,
        });
    }
    generated.unwrap_or_else(|| ast.string(Vec::new()))
}

fn table_node(ast: &mut Ast, chunks: &[Vec<u8>], symbol: SymId) -> NodeId {
    let mut entries = Vec::new();
    for chunk in chunks {
        let s = ast.string(chunk.clone());
        entries.push(ast.add(Kind::TableEntry { value: s }));
    }
    let tb = ast.add(Kind::Table { entries });
    let base = ast.var(symbol);
    ast.call(base, vec![tb])
}

struct LocalFunc {
    symbol: SymId,
    variant: usize,
    used: bool,
}

struct Frame {
    fn_block: bool,
    funcs: Vec<LocalFunc>,
}

struct Data {
    span: Span,
    table_symbol: Option<SymId>,
    global_symbol: Option<SymId>,
    global_variant: usize,
}

struct V<'a> {
    rng: &'a mut Rng,
    threshold: f64,
    min_len: i64,
    max_len: i64,
    concat: String,
    custom_type: String,
    local_count: i64,
    data: Data,
    frames: Vec<Frame>,
}

impl V<'_> {
    fn current_funcs(&mut self) -> Option<&mut Vec<LocalFunc>> {
        let idx = self.frames.iter().rposition(|f| f.fn_block)?;
        Some(&mut self.frames[idx].funcs)
    }
}

impl Visitor for V<'_> {
    fn pre(&mut self, ast: &mut Ast, id: NodeId, _d: &mut VData) -> crate::visit::Act {
        if let Kind::Block { .. } = ast.node(id).kind {
            let fn_block = ast.node(id).fn_block;
            let mut funcs = Vec::new();
            if self.concat == "custom" && self.custom_type == "local" && fn_block {
                for _ in 0..self.local_count {
                    let symbol = ast.fresh_sym();
                    let variant = self.rng.range(1, 2) as usize;
                    funcs.push(LocalFunc {
                        symbol,
                        variant,
                        used: false,
                    });
                }
            }
            self.frames.push(Frame { fn_block, funcs });
        }
        crate::visit::Act::Continue
    }

    fn post(&mut self, ast: &mut Ast, id: NodeId, _d: &mut VData) -> Option<Vec<NodeId>> {
        if let Kind::Block { .. } = ast.node(id).kind {
            let fn_block = self.frames.last().map(|f| f.fn_block).unwrap_or(false);
            if fn_block {
                let used: Vec<(SymId, usize)> = self
                    .frames
                    .last()
                    .map(|f| {
                        f.funcs
                            .iter()
                            .filter(|l| l.used)
                            .map(|l| (l.symbol, l.variant))
                            .collect()
                    })
                    .unwrap_or_default();
                for (sym, variant) in used {
                    let lit = custom_literal(ast, variant, self.data.span);
                    let decl = ast.add(Kind::LocalDecl {
                        syms: vec![sym],
                        exprs: vec![lit],
                        ids: Vec::new(),
                    });
                    ast.fill(decl, Some(self.data.span));
                    if let Kind::Block { stmts } = &mut ast.node_mut(id).kind {
                        stmts.insert(0, decl);
                    }
                }
            }
            self.frames.pop();
        }

        if ast.node(id).locked {
            return None;
        }
        let value = match ast.node(id).kind.clone() {
            Kind::Str { value } => value,
            _ => return None,
        };

        let mut chunks: Vec<Vec<u8>> = Vec::new();
        let mut i = 0usize;
        while i < value.len() {
            let len = self.rng.range(self.min_len, self.max_len) as usize;
            let end = (i + len).min(value.len());
            chunks.push(value[i..end].to_vec());
            i += len;
        }

        if chunks.len() <= 1 {
            return None;
        }
        if self.rng.f() >= self.threshold {
            return None;
        }

        let node = if self.concat == "strcat" {
            strcat_node(ast, &chunks)
        } else if self.concat == "table" {
            let sym = self.data.table_symbol?;
            table_node(ast, &chunks, sym)
        } else if self.custom_type == "global" {
            let sym = self.data.global_symbol?;
            let args = custom_args(ast, &chunks, self.rng, self.data.global_variant);
            let base = ast.var(sym);
            ast.call(base, args)
        } else if self.custom_type == "local" {
            let count = self
                .frames
                .iter()
                .rev()
                .find(|f| f.fn_block)
                .map(|f| f.funcs.len())
                .unwrap_or(0);
            if count == 0 {
                return None;
            }
            let idx = self.rng.range(1, count as i64) as usize - 1;
            let (sym, variant) = {
                let funcs = self.current_funcs()?;
                funcs[idx].used = true;
                (funcs[idx].symbol, funcs[idx].variant)
            };
            let args = custom_args(ast, &chunks, self.rng, variant);
            let base = ast.var(sym);
            ast.call(base, args)
        } else {
            let variant = self.rng.range(1, 2) as usize;
            let args = custom_args(ast, &chunks, self.rng, variant);
            let lit = custom_literal(ast, variant, self.data.span);
            ast.call(lit, args)
        };
        ast.inherit(node, id);
        let kind = ast.node(node).kind.clone();
        ast.node_mut(id).kind = kind;
        None
    }
}

impl Step for SplitStrings {
    fn name(&self) -> &'static str {
        "SplitStrings"
    }

    fn apply(&mut self, ast: &mut Ast, ctx: &mut StepCtx) -> Result<Option<Ast>, Error> {
        let span = ast.generated_span("SplitStrings");
        let mut data = Data {
            span,
            table_symbol: None,
            global_symbol: None,
            global_variant: 1,
        };
        if self.concat == "table" {
            data.table_symbol = Some(ast.sym("_table_concat"));
        } else if self.concat == "custom" && self.custom_type == "global" {
            data.global_symbol = Some(ast.sym("_custom_concat"));
            data.global_variant = ctx.rng.range(1, 2) as usize;
        }

        let mut v = V {
            rng: ctx.rng,
            threshold: self.threshold,
            min_len: self.min_len,
            max_len: self.max_len,
            concat: self.concat.clone(),
            custom_type: self.custom_type.clone(),
            local_count: self.local_count,
            data,
            frames: Vec::new(),
        };
        walk(ast, &mut v);

        let data = v.data;
        let body = match ast.node(ast.root).kind {
            Kind::Top { body } => body,
            _ => return Ok(None),
        };
        if let Some(sym) = data.table_symbol {
            let base = ast.global("table");
            let idx = ast.str_expr("concat");
            let ix = ast.index(base, idx);
            let decl = ast.add(Kind::LocalDecl {
                syms: vec![sym],
                exprs: vec![ix],
                ids: Vec::new(),
            });
            ast.fill(decl, Some(data.span));
            if let Kind::Block { stmts } = &mut ast.node_mut(body).kind {
                stmts.insert(0, decl);
            }
        } else if let Some(sym) = data.global_symbol {
            let lit = custom_literal(ast, data.global_variant, data.span);
            let decl = ast.add(Kind::LocalDecl {
                syms: vec![sym],
                exprs: vec![lit],
                ids: Vec::new(),
            });
            ast.fill(decl, Some(data.span));
            if let Kind::Block { stmts } = &mut ast.node_mut(body).kind {
                stmts.insert(0, decl);
            }
        }
        Ok(None)
    }
}
