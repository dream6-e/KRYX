// cff compiler: state, container construction and shared node builders.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::ast::{Ast, ElseIfStmt, Kind, NodeId, ScopeId, Span, SymId};
use crate::bind;
use crate::rng::Rng;
use crate::Error;

use super::Opts;

pub const POS_REGISTER: i64 = -1;
pub const RETURN_REGISTER: i64 = -2;
pub const VAR_REGISTER: i64 = -3;
// numreturns sentinel: pass every value through
pub const RETURN_ALL: i32 = 0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RegState {
    Temp,
    Var,
}

#[derive(Clone)]
pub struct Stat {
    pub stmt: Option<NodeId>,
    pub writes: HashSet<i64>,
    pub reads: HashSet<i64>,
    pub uses_upvals: bool,
    pub is_cleanup: bool,
}

pub struct UpvalCtx {
    pub depth: usize,
    pub top: bool,
    pub ids: HashMap<(ScopeId, u32), i64>,
    pub entries: Vec<NodeId>,
    pub used_regs: Vec<i64>,
}

#[derive(Clone, Copy, Default)]
pub struct ClosureVar {
    pub sym: SymId,
    pub lit: NodeId,
}

#[derive(Clone, Copy, Default)]
pub struct Vars {
    pub env: SymId,
    pub getfenv: SymId,
    pub setfenv: SymId,
    pub call_function: SymId,
    pub container_func: SymId,
    pub unpack: SymId,
    pub pack: SymId,
    pub unpack_packed: SymId,
    pub newproxy: SymId,
    pub setmetatable: SymId,
    pub getmetatable: SymId,
    pub select: SymId,
    pub tonumber: SymId,
    pub error: SymId,
    pub arg: SymId,
    pub pos: SymId,
    pub args: SymId,
    pub current_upvalues: SymId,
    pub detect_gc_collect: SymId,
    pub current_env: SymId,
    pub return_var: SymId,
    pub upvalues_table: SymId,
    pub upvalues_refcounts: SymId,
    pub alloc_upval: SymId,
    pub current_upval_id: SymId,
    pub upvalues_proxy_func: SymId,
    pub upvalues_gc_func: SymId,
    pub free_upvalue: SymId,
    pub create_vararg_closure: SymId,
}

pub struct Compiler<'a> {
    pub ast: &'a mut Ast,
    pub rng: &'a mut Rng,
    pub source_map: bool,
    pub native_expressions: HashSet<NodeId>,
    pub native_results: HashMap<NodeId, NodeId>,

    pub blocks: Vec<super::block::Block>,
    pub active: Option<usize>,
    pub used_block_ids: HashSet<i64>,
    pub start_block_id: i64,

    pub registers: HashMap<i64, RegState>,
    pub used_registers: i64,
    pub max_used_register: i64,
    pub register_vars: HashMap<i64, SymId>,

    pub registers_for_var: HashMap<ScopeId, HashMap<u32, i64>>,
    pub scope_fn_depths: HashMap<ScopeId, usize>,
    pub upval_vars: HashSet<(ScopeId, u32)>,
    pub upval_stack: Vec<UpvalCtx>,

    pub start_blocks: HashMap<NodeId, i64>,
    pub continue_blocks: HashMap<NodeId, i64>,
    pub final_blocks: HashMap<NodeId, i64>,

    pub vararg_reg: Option<i64>,
    pub register_usage_stack: Vec<(i64, HashMap<i64, RegState>)>,

    pub create_closure_vars: BTreeMap<usize, ClosureVar>,
    pub upvals_proxy_len_return: i64,

    pub current_origin: Option<Span>,
    pub v: Vars,

    // encoded dispatch tables (rank <-> block id), tables built at the
    // top level of the dressed function; see emit.rs / enc_table_init
    pub enc_t: Option<SymId>,
    pub enc_r: Option<SymId>,
    pub enc_rank_of: HashMap<i64, usize>,
    pub enc_rank_local: Option<SymId>,
}

pub fn run(
    ast: &mut Ast,
    root: NodeId,
    opts: &Opts,
    rng: &mut Rng,
) -> Result<(NodeId, HashMap<NodeId, NodeId>), Error> {
    let mut c = Compiler::new(ast, rng, opts);
    let out = c.compile(root)?;
    Ok((out, std::mem::take(&mut c.native_results)))
}

impl<'a> Compiler<'a> {
    pub fn new(ast: &'a mut Ast, rng: &'a mut Rng, opts: &Opts) -> Compiler<'a> {
        Compiler {
            ast,
            rng,
            source_map: opts.source_map,
            native_expressions: opts.native.clone(),
            native_results: HashMap::new(),
            blocks: Vec::new(),
            active: None,
            used_block_ids: HashSet::new(),
            start_block_id: 0,
            registers: HashMap::new(),
            used_registers: 0,
            max_used_register: 0,
            register_vars: HashMap::new(),
            registers_for_var: HashMap::new(),
            scope_fn_depths: HashMap::new(),
            upval_vars: HashSet::new(),
            upval_stack: Vec::new(),
            start_blocks: HashMap::new(),
            continue_blocks: HashMap::new(),
            final_blocks: HashMap::new(),
            vararg_reg: None,
            register_usage_stack: Vec::new(),
            create_closure_vars: BTreeMap::new(),
            upvals_proxy_len_return: 0,
            current_origin: None,
            v: Vars::default(),
            enc_t: None,
            enc_r: None,
            enc_rank_of: HashMap::new(),
            enc_rank_local: None,
        }
    }

    // node builders

    pub fn n(&mut self, k: Kind) -> NodeId {
        self.ast.add(k)
    }

    pub fn var(&mut self, s: SymId) -> NodeId {
        self.ast.var(s)
    }

    pub fn num(&mut self, x: i64) -> NodeId {
        self.ast.num(x as f64)
    }

    pub fn numf(&mut self, x: f64) -> NodeId {
        self.ast.num(x)
    }

    pub fn strv(&mut self, s: &str) -> NodeId {
        self.ast.str_expr(s)
    }

    pub fn nilv(&mut self) -> NodeId {
        self.ast.nil()
    }

    pub fn boolv(&mut self, b: bool) -> NodeId {
        self.ast.boolean(b)
    }

    pub fn varg(&mut self) -> NodeId {
        self.ast.vararg()
    }

    pub fn table(&mut self, entries: Vec<NodeId>) -> NodeId {
        self.ast.add(Kind::Table { entries })
    }

    pub fn tentry(&mut self, value: NodeId) -> NodeId {
        self.ast.add(Kind::TableEntry { value })
    }

    pub fn kentry(&mut self, key: NodeId, value: NodeId) -> NodeId {
        self.ast.add(Kind::KeyedEntry { key, value })
    }

    pub fn callx(&mut self, base: NodeId, args: Vec<NodeId>) -> NodeId {
        self.ast.call(base, args)
    }

    pub fn callstm(&mut self, base: NodeId, args: Vec<NodeId>) -> NodeId {
        self.ast.call_stmt(base, args)
    }

    pub fn index(&mut self, base: NodeId, key: NodeId) -> NodeId {
        self.ast.index(base, key)
    }

    pub fn index_str(&mut self, base: NodeId, key: &str) -> NodeId {
        self.ast.index_str(base, key)
    }

    pub fn func(&mut self, args: Vec<NodeId>, body: NodeId) -> NodeId {
        self.ast.add(Kind::FuncLit { args, body })
    }

    pub fn block(&mut self, stmts: Vec<NodeId>) -> NodeId {
        self.ast.block(stmts)
    }

    pub fn assign(&mut self, lhs: Vec<NodeId>, rhs: Vec<NodeId>) -> NodeId {
        self.ast.add(Kind::Assign { lhs, rhs })
    }

    pub fn local_decl(&mut self, syms: Vec<SymId>, exprs: Vec<NodeId>) -> NodeId {
        self.ast.add(Kind::LocalDecl {
            syms,
            exprs,
            ids: Vec::new(),
        })
    }

    pub fn ret(&mut self, args: Vec<NodeId>) -> NodeId {
        self.ast.add(Kind::Return { args })
    }

    pub fn if_stmt(
        &mut self,
        cond: NodeId,
        body: NodeId,
        elseifs: Vec<ElseIfStmt>,
        elsebody: Option<NodeId>,
    ) -> NodeId {
        self.ast.add(Kind::If {
            cond,
            body,
            elseifs,
            elsebody,
        })
    }

    pub fn while_stmt(&mut self, body: NodeId, cond: NodeId) -> NodeId {
        self.ast.add(Kind::While { body, cond })
    }

    pub fn and_(&mut self, l: NodeId, r: NodeId) -> NodeId {
        self.ast.add(Kind::And { lhs: l, rhs: r })
    }

    pub fn or_(&mut self, l: NodeId, r: NodeId) -> NodeId {
        self.ast.add(Kind::Or { lhs: l, rhs: r })
    }

    pub fn lt(&mut self, l: NodeId, r: NodeId) -> NodeId {
        self.ast.add(Kind::Lt { lhs: l, rhs: r })
    }

    pub fn gt(&mut self, l: NodeId, r: NodeId) -> NodeId {
        self.ast.add(Kind::Gt { lhs: l, rhs: r })
    }

    pub fn le(&mut self, l: NodeId, r: NodeId) -> NodeId {
        self.ast.add(Kind::Le { lhs: l, rhs: r })
    }

    pub fn ge(&mut self, l: NodeId, r: NodeId) -> NodeId {
        self.ast.add(Kind::Ge { lhs: l, rhs: r })
    }

    pub fn ne(&mut self, l: NodeId, r: NodeId) -> NodeId {
        self.ast.add(Kind::Ne { lhs: l, rhs: r })
    }

    pub fn eq(&mut self, l: NodeId, r: NodeId) -> NodeId {
        self.ast.add(Kind::Eq { lhs: l, rhs: r })
    }

    pub fn add_(&mut self, l: NodeId, r: NodeId) -> NodeId {
        self.ast.add(Kind::Add { lhs: l, rhs: r })
    }

    pub fn sub_(&mut self, l: NodeId, r: NodeId) -> NodeId {
        self.ast.add(Kind::Sub { lhs: l, rhs: r })
    }

    pub fn not_(&mut self, x: NodeId) -> NodeId {
        self.ast.add(Kind::Not { rhs: x })
    }

    pub fn neg(&mut self, x: NodeId) -> NodeId {
        self.ast.add(Kind::Negate { rhs: x })
    }

    pub fn len_(&mut self, x: NodeId) -> NodeId {
        self.ast.add(Kind::Len { rhs: x })
    }

    // upvalues

    pub fn get_upvalue_id(&mut self, scope: ScopeId, id: u32) -> Result<i64, Error> {
        let last = self.upval_stack.len() - 1;
        self.upval_id_at(last, scope, id)
    }

    fn upval_id_at(&mut self, idx: usize, scope: ScopeId, id: u32) -> Result<i64, Error> {
        let top = self.upval_stack[idx].top;
        let key = if top { (0, id) } else { (scope, id) };
        if let Some(v) = self.upval_stack[idx].ids.get(&key) {
            return Ok(*v);
        }
        let sd = match self.scope_fn_depths.get(&scope).copied() {
            Some(d) => d,
            None => {
                return Err(Error::General(
                    "unresolved upvalue, this error should not occur!".into(),
                ))
            }
        };
        let cdepth = self.upval_stack[idx].depth;
        let expr;
        if sd == cdepth {
            let base = self.var(self.v.alloc_upval);
            expr = self.callx(base, Vec::new());
        } else if sd + 1 == cdepth {
            let vr = self.get_var_register(scope, id, Some(sd), None);
            self.upval_stack[idx].used_regs.push(vr);
            expr = self.reg(vr);
        } else {
            if idx == 0 {
                return Err(Error::General(
                    "unresolved upvalue, this error should not occur!".into(),
                ));
            }
            let higher = self.upval_id_at(idx - 1, scope, id)?;
            let base = self.var(self.v.current_upvalues);
            let keyn = self.num(higher);
            expr = self.index(base, keyn);
        }
        let entry = self.ast.add(Kind::TableEntry { value: expr });
        self.upval_stack[idx].entries.push(entry);
        let uid = self.upval_stack[idx].entries.len() as i64;
        self.upval_stack[idx].ids.insert(key, uid);
        Ok(uid)
    }

    pub fn push_register_usage_info(&mut self) {
        let regs = std::mem::take(&mut self.registers);
        self.register_usage_stack.push((self.used_registers, regs));
        self.used_registers = 0;
    }

    pub fn pop_register_usage_info(&mut self) -> Result<(), Error> {
        let (u, r) = self
            .register_usage_stack
            .pop()
            .ok_or_else(|| Error::General("register usage stack underflow".into()))?;
        self.used_registers = u;
        self.registers = r;
        Ok(())
    }

    pub fn closure_environment(&mut self, inherited: SymId) -> NodeId {
        let gf = self.var(self.v.getfenv);
        let gf2 = self.var(self.v.getfenv);
        let one = self.num(1);
        let call = self.callx(gf2, vec![one]);
        let and = self.and_(gf, call);
        let inh = self.var(inherited);
        self.or_(and, inh)
    }

    pub fn inherit_closure_environment(&mut self, func_var: SymId, env_var: SymId) -> NodeId {
        let cond = self.var(self.v.setfenv);
        let setf = self.var(self.v.setfenv);
        let fv = self.var(func_var);
        let ev = self.var(env_var);
        let call = self.callstm(setf, vec![fv, ev]);
        let body = self.block(vec![call]);
        self.if_stmt(cond, body, Vec::new(), None)
    }

    // full compilation of one TopNode subtree

    pub fn compile(&mut self, root: NodeId) -> Result<NodeId, Error> {
        self.current_origin = None;
        bind::analyze_root(self.ast, root)?;

        self.blocks.clear();
        self.registers.clear();
        self.active = None;
        self.registers_for_var.clear();
        self.scope_fn_depths.clear();
        self.max_used_register = 0;
        self.used_registers = 0;
        self.register_vars.clear();
        self.used_block_ids.clear();
        self.upval_vars.clear();
        self.register_usage_stack.clear();
        self.start_blocks.clear();
        self.continue_blocks.clear();
        self.final_blocks.clear();
        self.create_closure_vars.clear();
        self.vararg_reg = None;

        self.upvals_proxy_len_return = self.rng.range(-(1i64 << 22), 1i64 << 22);

        self.v = self.make_vars();
        self.enc_t = Some(self.ast.fresh_sym());
        self.enc_r = Some(self.ast.fresh_sym());
        self.enc_rank_of = HashMap::new();
        let cc_pos = self.ast.fresh_sym();
        let cc_upvals = self.ast.fresh_sym();
        let cc_env = self.ast.fresh_sym();
        let cc_proxy = self.ast.fresh_sym();
        let cc_func = self.ast.fresh_sym();

        self.upval_stack = vec![UpvalCtx {
            depth: 0,
            top: true,
            ids: HashMap::new(),
            entries: Vec::new(),
            used_regs: Vec::new(),
        }];

        self.compile_top_node(root)?;

        let unpack_values = self.ast.fresh_sym();
        let call_func_var = self.ast.fresh_sym();
        let call_env_var = self.ast.fresh_sym();
        let level_var = self.ast.fresh_sym();

        let mut pairs: Vec<(NodeId, NodeId)> = Vec::new();

        let call_lit = self.build_call_function_lit(call_func_var, call_env_var, level_var);
        pairs.push((
            self.ast.add(Kind::AssignVar {
                sym: self.v.call_function,
            }),
            call_lit,
        ));

        let pack_lit = self.build_pack_lit();
        pairs.push((self.ast.add(Kind::AssignVar { sym: self.v.pack }), pack_lit));

        let up_lit = self.build_unpack_packed_lit(unpack_values);
        pairs.push((
            self.ast.add(Kind::AssignVar {
                sym: self.v.unpack_packed,
            }),
            up_lit,
        ));

        let body = self.emit_container_func_body()?;
        let p_pos = self.var(self.v.pos);
        let p_args = self.var(self.v.args);
        let p_upv = self.var(self.v.current_upvalues);
        let p_gc = self.var(self.v.detect_gc_collect);
        let p_env = self.var(self.v.current_env);
        let container = self.func(vec![p_pos, p_args, p_upv, p_gc, p_env], body);
        pairs.push((
            self.ast.add(Kind::AssignVar {
                sym: self.v.container_func,
            }),
            container,
        ));

        let vararg_closure =
            self.build_vararg_closure(cc_pos, cc_upvals, cc_env, cc_proxy, cc_func);
        pairs.push((
            self.ast.add(Kind::AssignVar {
                sym: self.v.create_vararg_closure,
            }),
            vararg_closure,
        ));

        let tbl_empty = self.table(Vec::new());
        pairs.push((
            self.ast.add(Kind::AssignVar {
                sym: self.v.upvalues_table,
            }),
            tbl_empty,
        ));

        let rcf_empty = self.table(Vec::new());
        pairs.push((
            self.ast.add(Kind::AssignVar {
                sym: self.v.upvalues_refcounts,
            }),
            rcf_empty,
        ));

        let alloc = self.create_alloc_upval_function();
        pairs.push((
            self.ast.add(Kind::AssignVar {
                sym: self.v.alloc_upval,
            }),
            alloc,
        ));

        let zero = self.num(0);
        pairs.push((
            self.ast.add(Kind::AssignVar {
                sym: self.v.current_upval_id,
            }),
            zero,
        ));

        let proxy = self.create_upvalues_proxy_func();
        pairs.push((
            self.ast.add(Kind::AssignVar {
                sym: self.v.upvalues_proxy_func,
            }),
            proxy,
        ));

        let gc = self.create_upvalues_gc_func();
        pairs.push((
            self.ast.add(Kind::AssignVar {
                sym: self.v.upvalues_gc_func,
            }),
            gc,
        ));

        let free = self.create_free_upvalue_func();
        pairs.push((
            self.ast.add(Kind::AssignVar {
                sym: self.v.free_upvalue,
            }),
            free,
        ));

        let mut tbl = vec![
            self.var(self.v.call_function),
            self.var(self.v.pack),
            self.var(self.v.unpack_packed),
            self.var(self.v.container_func),
            self.var(self.v.create_vararg_closure),
            self.var(self.v.upvalues_table),
            self.var(self.v.upvalues_refcounts),
            self.var(self.v.alloc_upval),
            self.var(self.v.current_upval_id),
            self.var(self.v.upvalues_proxy_func),
            self.var(self.v.upvalues_gc_func),
            self.var(self.v.free_upvalue),
        ];
        let closures: Vec<ClosureVar> = self.create_closure_vars.values().copied().collect();
        for cv in closures {
            pairs.push((self.ast.add(Kind::AssignVar { sym: cv.sym }), cv.lit));
            tbl.push(self.var(cv.sym));
        }

        self.rng.shuffle(&mut pairs);
        let mut assign_lhs = Vec::with_capacity(pairs.len());
        let mut assign_rhs = Vec::with_capacity(pairs.len());
        for (l, r) in pairs {
            assign_lhs.push(l);
            assign_rhs.push(r);
        }
        let assigns = self.assign(assign_lhs, assign_rhs);

        let ids: Vec<usize> = self.rng.shuffled(&[1usize, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]);

        let items = vec![
            self.var(self.v.env),
            self.var(self.v.unpack),
            self.var(self.v.newproxy),
            self.var(self.v.setmetatable),
            self.var(self.v.getmetatable),
            self.var(self.v.select),
            self.var(self.v.arg),
            self.var(self.v.tonumber),
            self.var(self.v.error),
            self.var(self.v.getfenv),
            self.var(self.v.setfenv),
        ];
        let ast_items = self.build_ast_items();

        let start = self.start_block_id;
        let upvals_tbl = {
            let e: Vec<NodeId> = self.upval_stack[0].entries.clone();
            self.table(e)
        };
        let maker_fn = self.var(self.v.create_vararg_closure);
        let enc_t_sym = self.enc_t.expect("enc table allocated");
        let enc_r_sym = self.enc_r.expect("enc table allocated");
        let start_rank = self.enc_rank_of[&start];
        let start_num = {
            let base = self.var(enc_t_sym);
            let key = self.num(start_rank as i64);
            self.ast.add(Kind::Index {
                base,
                index: key,
                dot: false,
            })
        };
        let envv = self.var(self.v.env);
        let maker = self.callx(maker_fn, vec![start_num, upvals_tbl, envv]);
        let argv = self.var(self.v.arg);
        let unpacked = {
            let uf = self.unpack_p();
            self.callx(uf, vec![argv])
        };
        let ret_call = self.callx(maker, vec![unpacked]);

        let mut params: Vec<NodeId> = ids.iter().map(|i| items[i - 1]).collect();
        self.rng.shuffle(&mut tbl);
        params.extend(tbl);

        let fn_ret = self.ret(vec![ret_call]);
        let enc_n = self.enc_rank_of.len();
        let mut fn_stmts = crate::steps::enc_table_init(
            self.ast,
            self.rng,
            enc_n,
            enc_t_sym,
            enc_r_sym,
        );
        fn_stmts.push(assigns);
        fn_stmts.push(fn_ret);
        let fn_body = self.block(fn_stmts);
        let fn_node = self.func(params, fn_body);

        let outer_args: Vec<NodeId> = ids.iter().map(|i| ast_items[i - 1]).collect();
        let outer_call = self.callx(fn_node, outer_args);
        let outer_ret = self.ret(vec![outer_call]);
        let top_body = self.block(vec![outer_ret]);
        let top = self.ast.add(Kind::Top { body: top_body });
        let span = self.ast.generated_span("Cff");
        self.ast.fill(top, Some(span));
        Ok(top)
    }

    fn make_vars(&mut self) -> Vars {
        Vars {
            env: self.ast.fresh_sym(),
            getfenv: self.ast.fresh_sym(),
            setfenv: self.ast.fresh_sym(),
            call_function: self.ast.fresh_sym(),
            container_func: self.ast.fresh_sym(),
            unpack: self.ast.fresh_sym(),
            pack: self.ast.fresh_sym(),
            unpack_packed: self.ast.fresh_sym(),
            newproxy: self.ast.fresh_sym(),
            setmetatable: self.ast.fresh_sym(),
            getmetatable: self.ast.fresh_sym(),
            select: self.ast.fresh_sym(),
            tonumber: self.ast.fresh_sym(),
            error: self.ast.fresh_sym(),
            arg: self.ast.fresh_sym(),
            pos: self.ast.fresh_sym(),
            args: self.ast.fresh_sym(),
            current_upvalues: self.ast.fresh_sym(),
            detect_gc_collect: self.ast.fresh_sym(),
            current_env: self.ast.fresh_sym(),
            return_var: self.ast.fresh_sym(),
            upvalues_table: self.ast.fresh_sym(),
            upvalues_refcounts: self.ast.fresh_sym(),
            alloc_upval: self.ast.fresh_sym(),
            current_upval_id: self.ast.fresh_sym(),
            upvalues_proxy_func: self.ast.fresh_sym(),
            upvalues_gc_func: self.ast.fresh_sym(),
            free_upvalue: self.ast.fresh_sym(),
            create_vararg_closure: self.ast.fresh_sym(),
        }
    }

    fn build_ast_items(&mut self) -> Vec<NodeId> {
        let mut out = Vec::new();

        let gf = self.ast.global("getfenv");
        let gf2 = self.ast.global("getfenv");
        let gf_call = self.callx(gf2, Vec::new());
        let and = self.and_(gf, gf_call);
        let env_global = self.ast.global("_ENV");
        out.push(self.or_(and, env_global));

        let unpack_g = self.ast.global("unpack");
        let table_g = self.ast.global("table");
        let table_unpack = self.index_str(table_g, "unpack");
        out.push(self.or_(unpack_g, table_unpack));

        out.push(self.ast.global("newproxy"));
        out.push(self.ast.global("setmetatable"));
        out.push(self.ast.global("getmetatable"));
        out.push(self.ast.global("select"));

        let select_g = self.ast.global("select");
        let hash = self.strv("#");
        let va1 = self.varg();
        let n = self.callx(select_g, vec![hash, va1]);
        let n_key = self.strv("n");
        let n_entry = self.kentry(n_key, n);
        let va2 = self.varg();
        let te = self.tentry(va2);
        out.push(self.table(vec![n_entry, te]));

        out.push(self.ast.global("tonumber"));
        out.push(self.ast.global("error"));
        out.push(self.ast.global("getfenv"));
        out.push(self.ast.global("setfenv"));
        out
    }

    fn build_call_function_lit(
        &mut self,
        call_func_var: SymId,
        call_env_var: SymId,
        level_var: SymId,
    ) -> NodeId {
        let gf = self.var(self.v.getfenv);
        let cf = self.var(call_func_var);
        let gf2 = self.var(self.v.getfenv);
        let eq = self.eq(cf, gf2);
        let and = self.and_(gf, eq);
        let body = {
            let va = self.varg();
            let ld = self.local_decl(vec![level_var], vec![va]);
            let l1 = self.var(level_var);
            let nil = self.nilv();
            let l2 = self.var(level_var);
            let one = self.num(1);
            let e1 = self.eq(l1, nil);
            let e2 = self.eq(l2, one);
            let or = self.or_(e1, e2);
            let ce = self.var(call_env_var);
            let ret = self.ret(vec![ce]);
            let rbody = self.block(vec![ret]);
            let inner = self.if_stmt(or, rbody, Vec::new(), None);
            self.block(vec![ld, inner])
        };
        let outer = self.if_stmt(and, body, Vec::new(), None);
        let cf2 = self.var(call_func_var);
        let va = self.varg();
        let call = self.callx(cf2, vec![va]);
        let ret = self.ret(vec![call]);
        let fbody = self.block(vec![outer, ret]);
        let p1 = self.var(call_func_var);
        let p2 = self.var(call_env_var);
        let p3 = self.ast.vararg();
        self.func(vec![p1, p2, p3], fbody)
    }

    fn build_pack_lit(&mut self) -> NodeId {
        let sel = self.var(self.v.select);
        let hash = self.strv("#");
        let va1 = self.varg();
        let n = self.callx(sel, vec![hash, va1]);
        let n_key = self.strv("n");
        let ne = self.kentry(n_key, n);
        let va2 = self.varg();
        let te = self.tentry(va2);
        let tbl = self.table(vec![ne, te]);
        let ret = self.ret(vec![tbl]);
        let body = self.block(vec![ret]);
        {
            let pv = self.varg();
            self.func(vec![pv], body)
        }
    }

    fn build_unpack_packed_lit(&mut self, unpack_values: SymId) -> NodeId {
        let uv1 = self.var(unpack_values);
        let uv2 = self.var(unpack_values);
        let one = self.num(1);
        let n = self.index_str(uv2, "n");
        let uv_fn = self.var(self.v.unpack);
        let call = self.callx(uv_fn, vec![uv1, one, n]);
        let ret = self.ret(vec![call]);
        let body = self.block(vec![ret]);
        {
            let pv = self.var(unpack_values);
            self.func(vec![pv], body)
        }
    }

    fn build_vararg_closure(
        &mut self,
        pos: SymId,
        upvals: SymId,
        env: SymId,
        proxy: SymId,
        func: SymId,
    ) -> NodeId {
        let proxy_fn = self.var(self.v.upvalues_proxy_func);
        let upvals_v = self.var(upvals);
        let proxy_call = self.callx(proxy_fn, vec![upvals_v]);
        let proxy_decl = self.local_decl(vec![proxy], vec![proxy_call]);

        let packed = {
            let va = self.varg();
            self.pack(vec![va])
        };
        let container_fn = self.var(self.v.container_func);
        let pos_v = self.var(pos);
        let upvals_v2 = self.var(upvals);
        let proxy_v = self.var(proxy);
        let cenv = self.closure_environment(env);
        let container_call =
            self.callx(container_fn, vec![pos_v, packed, upvals_v2, proxy_v, cenv]);
        let ret = self.ret(vec![container_call]);
        let inner_va = self.ast.vararg();
        let inner_block = self.block(vec![ret]);
        let inner = self.func(vec![inner_va], inner_block);
        let func_decl = self.local_decl(vec![func], vec![inner]);
        let inherit = self.inherit_closure_environment(func, env);
        let fv = self.var(func);
        let ret2 = self.ret(vec![fv]);
        let body = self.block(vec![proxy_decl, func_decl, inherit, ret2]);
        let p1 = self.var(pos);
        let p2 = self.var(upvals);
        let p3 = self.var(env);
        self.func(vec![p1, p2, p3], body)
    }

    pub fn get_create_closure_var(&mut self, arg_count: usize) -> SymId {
        if let Some(cv) = self.create_closure_vars.get(&arg_count) {
            return cv.sym;
        }
        let var = self.ast.fresh_sym();
        let pos = self.ast.fresh_sym();
        let upvals = self.ast.fresh_sym();
        let env = self.ast.fresh_sym();
        let proxy = self.ast.fresh_sym();
        let func = self.ast.fresh_sym();

        let mut args_tb = Vec::new();
        let mut args_tb2 = Vec::new();
        for _ in 0..arg_count {
            let a = self.ast.fresh_sym();
            let av = self.var(a);
            args_tb.push(av);
            let av2 = self.var(a);
            let te = self.tentry(av2);
            args_tb2.push(te);
        }
        let n = self.num(arg_count as i64);
        let n_key = self.strv("n");
        let ne = self.kentry(n_key, n);
        args_tb2.push(ne);

        let proxy_fn = self.var(self.v.upvalues_proxy_func);
        let upvals_v = self.var(upvals);
        let proxy_call = self.callx(proxy_fn, vec![upvals_v]);
        let proxy_decl = self.local_decl(vec![proxy], vec![proxy_call]);

        let container_fn = self.var(self.v.container_func);
        let pos_v = self.var(pos);
        let args_tbl = self.table(args_tb2);
        let upvals_v2 = self.var(upvals);
        let proxy_v = self.var(proxy);
        let cenv = self.closure_environment(env);
        let container_call = self.callx(
            container_fn,
            vec![pos_v, args_tbl, upvals_v2, proxy_v, cenv],
        );
        let ret = self.ret(vec![container_call]);
        let inner_block = self.block(vec![ret]);
        let inner = self.func(args_tb, inner_block);
        let func_decl = self.local_decl(vec![func], vec![inner]);
        let inherit = self.inherit_closure_environment(func, env);
        let fv = self.var(func);
        let ret2 = self.ret(vec![fv]);
        let body = self.block(vec![proxy_decl, func_decl, inherit, ret2]);
        let p1 = self.var(pos);
        let p2 = self.var(upvals);
        let p3 = self.var(env);
        let lit = self.func(vec![p1, p2, p3], body);
        self.create_closure_vars
            .insert(arg_count, ClosureVar { sym: var, lit });
        var
    }
}
