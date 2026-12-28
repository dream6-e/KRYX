// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
pub mod ast;
pub mod codegen;
pub mod lexer;
pub mod library_aliases;
pub mod packer;
pub mod parser;
pub mod renamer;
pub mod scope;
pub mod token;

use crate::compiler::error::{set_active_source, LuaError, LuaResult, SyntaxError};
use ast::VarId;
use rand::{rng, seq::SliceRandom, Rng};
use std::collections::HashMap;
use token::TokenType;

/// 名字池：52 个洗牌单字母在前（优先单字母），之后按 base-52 依次生成多字母组合；
/// 跳过 Lua 关键字与安全全局名。按 next_except 需要懒生成并缓存，保证全局
/// 名字编码空间与 codegen 的 map_string 互不重叠（start_idx 用 pool_counter）。
struct NamePool<'a> {
    letters: &'a [char],
    ren: &'a renamer::Renamer,
    counter: usize,
    generated: Vec<String>,
}

impl<'a> NamePool<'a> {
    fn new(letters: &'a [char], ren: &'a renamer::Renamer) -> Self {
        Self {
            letters,
            ren,
            counter: 0,
            generated: Vec::new(),
        }
    }

    fn generate_next(&mut self) -> String {
        let base = self.letters.len();
        let span = base + base * base;
        loop {
            let index = self.counter % span;
            self.counter = (self.counter + 1) % span;
            let candidate = if index < base {
                self.letters[index].to_string()
            } else {
                let pair = index - base;
                format!("{}{}", self.letters[pair / base], self.letters[pair % base])
            };
            if self.ren.is_keyword(&candidate) || self.ren.is_safe_global(&candidate) {
                continue;
            }
            return candidate;
        }
    }

    fn next_except(&mut self, banned: &std::collections::HashSet<&str>) -> String {
        let mut idx = 0;
        loop {
            if idx == self.generated.len() {
                let name = self.generate_next();
                self.generated.push(name);
            }
            if !banned.contains(self.generated[idx].as_str()) {
                return self.generated[idx].clone();
            }
            idx += 1;
        }
    }
}

pub struct Compressor;

impl Compressor {
    pub fn compress(input: &str) -> LuaResult<String> {
        set_active_source(input.to_string());

        let processed_input = input.to_string();

        let mut lex = lexer::Lexer::new(&processed_input);
        let mut tokens = lex.tokenize();
        for tok in &mut tokens {
            if matches!(
                tok.text.as_str(),
                "and"
                    | "break"
                    | "do"
                    | "else"
                    | "elseif"
                    | "end"
                    | "false"
                    | "for"
                    | "function"
                    | "if"
                    | "in"
                    | "local"
                    | "nil"
                    | "not"
                    | "or"
                    | "repeat"
                    | "return"
                    | "then"
                    | "true"
                    | "until"
                    | "while"
            ) {
                tok.token_type = TokenType::Keyword;
            }
        }

        let mut pars = parser::Parser::new(tokens);
        let mut root_block = pars.parse_block()?;

        let mut resolver = scope::ScopeResolver::new();
        root_block.resolve(&mut resolver);

        let ren = renamer::Renamer::new();
        let mut mapping = HashMap::new();

        let mut rng = rng();
        let mut wave1 = Vec::with_capacity(26);
        let mut wave2 = Vec::with_capacity(26);
        // 保留 a/b/c/d 给 entry 常量局部变量（它们永远不重命名，判断式里直接出现 a>b 之类）
        let reserved_consts: [char; 4] = ['a', 'b', 'c', 'd'];
        let mut alphabets: Vec<(char, char)> = (b'a'..=b'z')
            .zip(b'A'..=b'Z')
            .map(|(lower, upper)| (lower as char, upper as char))
            .filter(|(l, _)| !reserved_consts.contains(l))
            .collect();

        alphabets.shuffle(&mut rng);
        for (lower, upper) in alphabets {
            if rng.random_bool(0.5) {
                wave1.push(lower);
                wave2.push(upper);
            } else {
                wave1.push(upper);
                wave2.push(lower);
            }
        }

        let mut single_letters = wave1;
        single_letters.extend(wave2);
        let base = single_letters.len();

        // 活跃区间染色重命名：
        // 1) 优先单字母（52 个洗牌字母优先分配），不够时再用多字母组合；
        // 2) 活跃区间 [定义位置, 最后使用位置] 不重叠的变量复用同一个名字
        //    —— 不同作用域/生存期不相交的变量共用名字（安全：词法作用域按声明点绑定）。
        let mut live_vars: Vec<(VarId, usize, usize, usize)> = Vec::new();
        for (&id, &usage) in &resolver.var_usage {
            if usage == 0 {
                continue;
            }
            if let Some(&(def, last)) = resolver.intervals.get(&id) {
                live_vars.push((id, usage, def, last));
            }
        }
        // 使用次数多的变量优先拿名字（单字母优先）
        live_vars.sort_by(|a, b| b.1.cmp(&a.1).then(a.2.cmp(&b.2)));

        let mut name_pool = NamePool::new(&single_letters, &ren);
        let mut assigned: Vec<(usize, usize, String)> = Vec::new();
        let pair_base = single_letters.len();
        let mut pair_cursor = 0usize;
        for (id, _usage, def, last) in live_vars {
            let mut banned: std::collections::HashSet<String> = std::collections::HashSet::new();
            for (d2, l2, n2) in &assigned {
                if !(*l2 < def || *d2 > last) {
                    banned.insert(n2.clone());
                }
            }
            // 非参数变量固定使用双字母，把单字母命名空间留给参数，避免捕获。
            let name = loop {
                let idx = pair_cursor;
                pair_cursor += 1;
                let candidate = format!(
                    "{}{}",
                    single_letters[(idx / pair_base) % pair_base],
                    single_letters[idx % pair_base]
                );
                if ren.is_keyword(&candidate) || ren.is_safe_global(&candidate) { continue; }
                if !banned.contains(&candidate) { break candidate; }
            };
            mapping.insert(id, name.clone());
            assigned.push((def, last, name));
        }
        for (&id, &usage) in &resolver.var_usage {
            if usage == 0 {
                mapping.insert(id, "\x01".to_string());
            }
        }

        // 参数统一使用共享的单字母序列：不同函数反复出现 a,b,c / a,b / a,b,c,d 等形态。
        // 未使用参数也写入单字母映射，避免 codeGen 再生成较长的 UNUSED 名称。
        let alphabet: Vec<char> = ('a'..='z').chain('A'..='Z').collect();
        let param_ids: std::collections::HashSet<VarId> = resolver
            .param_lists
            .iter()
            .flat_map(|ps| ps.iter().copied())
            .collect();
        for (list_index, params) in resolver.param_lists.iter().enumerate() {
            let mut used_here: std::collections::HashSet<String> = resolver.param_ancestors[list_index]
                .iter()
                .filter_map(|pid| mapping.get(pid).cloned())
                .collect();
            let current_mapping = mapping.clone();
            for (i, &pid) in params.iter().enumerate() {
                let preferred = alphabet[i % alphabet.len()];
                let mut candidates = vec![preferred];
                candidates.extend(alphabet.iter().copied().filter(|&c| c != preferred));
                let mut selected = None;
                for candidate in candidates {
                    let cs = candidate.to_string();
                    if used_here.contains(&cs) { continue; }
                    selected = Some(cs);
                    break;
                }
                let selected = selected.unwrap_or_else(|| preferred.to_string());
                used_here.insert(selected.clone());
                mapping.insert(pid, selected);
            }
        }

        let pool_counter = name_pool.counter;
        let ctx = codegen::CodegenContext {
            mapping,
            shuffled_chars: single_letters,
            map_string_start_idx: pool_counter,
            library_scopes: std::cell::RefCell::new(Vec::new()),
            library_alias_counter: std::cell::RefCell::new(0),
            library_alias_used: std::cell::RefCell::new(std::collections::HashSet::new()),
        };

        let mut gen_tokens = Vec::new();
        root_block.to_tokens(&ctx, &mut gen_tokens);

        Ok(packer::Packer::pack(gen_tokens))
    }
}
