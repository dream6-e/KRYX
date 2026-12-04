// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
//! Luraph 风格后端总控（样例模仿 §7 复刻要点）：
//! 虚拟机结构（外壳槽表 + 构建链 + 工厂状态机 + 二分派发 + 引擎表/密钥表 + 反调试错误路径
//! + 返回协议 + 展开器/协程桥）与加密算法（LPH blob + base-85 + 'z' 噪声 + LEB128 偏置
//! + %4 常数缓存 + 回绕/浮点读取器）的一次性装配。
//!
//! 语义不变式：指令流/常数/名字与旧管线同构（builtin 替换、全局池去重、%4 分解），
//! 由 Opcodes::generate_handlers 生成同一套 handler 体（protocol 门控仅改返回出口形态）。

pub mod builders;
pub mod decrypt;
pub mod interp;
pub mod junk;
pub mod naming;
pub mod serialize;
pub mod shell;

use crate::rng::{rng, StdRng};
use crate::VM::Opcodes::builtins;
use crate::VM::VM_Backend::Context::VmContext;
use crate::VM::VM_Backend::GenSupport::CipherKeys;
use crate::BytecodeCompiler::ir::chunk::Chunk;
use naming::NamePool;
use serialize::{BlobImage, SerLayout};
use std::collections::HashMap;

/// 运行表 u 的全部角色槽（样例 u[1..62] 同规模）
const U_ROLES: &[&str] = &[
    "SELECT", "SUB", "P53", "JUNKFN", "P32", "ENGINE", "GSUB", "UNPACK", "BXOR", "BCREATE",
    "WU32", "BU8", "BU16", "BU32", "BF64", "SBYTE", "CHAR", "MATCH", "ERROR", "PCALL",
    "TYPE", "TOSTRING", "TC", "CWRAP", "CYIELD", "GETFENV", "SETFENV", "P31", "CACHE", "SP",
    "NP", "BLOB", "CUR", "DEC", "DECRES", "VCNT", "EXP", "FACT", "BREG", "BCH", "ADDF", "REC", "CONCAT",
    "HEART", "NILTRAP", "POOL", "R1", "R2", "R4", "R8", "RW", "RSTR", "RVAR", "UB", "SB", "UBC",
    "SBC", "UBA", "SBA", "SENT", "TOSTR2", "MT",
];

/// 引擎表 u[6] 角色槽（样例 16/30 槽两档）
const E_ROLES: &[&str] = &[
    "EBOR", "EBAND", "EBXOR", "EBNOT", "ELSHIFT", "ERSHIFT", "ELROT", "ERROT", "ECLZ", "ECRZ",
    "EUNPACK", "EDI_ERR", "EDI_PCALL", "EDI_GETFENV", "EDI_SETFENV", "EGRP1", "EGRP2", "EST1",
    "EST2", "EST3",
];

/// 参数表 J 的流下标角色（样例 8–13 条流；这里 12 条）
const J_ROLES: &[&str] = &[
    "LINES", "OPS", "AS", "BS", "CS", "CONSTS", "PROTOS", "PARAMS", "REGCNT", "NUPS",
    "ISVARARG", "NAME",
];

pub struct LS {
    pub np: NamePool,
    pub n_u: String,
    pub n_m: String,
    pub n_fx: String,
    pub n_f: String,
    pub n_fact: String,
    // 槽位键（稳定格式化字符串 + 数值）
    pub us_fmt: HashMap<String, String>,
    pub us_num: HashMap<String, u32>,
    pub es_fmt: HashMap<String, String>,
    pub es_num: HashMap<String, u32>,
    pub sub1_fmt: HashMap<String, String>,
    pub sub2_fmt: HashMap<String, String>,
    pub sub1_num: HashMap<String, u32>,
    pub sub2_num: HashMap<String, u32>,
    pub jm_fmt: HashMap<String, String>,
    pub jm_num: HashMap<String, u32>,
    pub memo_fmt: Vec<String>,
    // 值
    pub biases: [i64; 3],
    pub keytab: Vec<u64>,
    pub tags: Vec<i64>,
    pub sent_val: u64,
    pub hb: Vec<u64>,
    pub cmp_consts: Vec<u64>,
    pub op_values: Vec<u32>,
    pub builtin_value: Vec<u32>,
    pub slot_perm: Vec<usize>,
    pub blob: BlobImage,
    pub keys: CipherKeys,
    pub e_grp1: u32,
    pub e_grp2: u32,
    pub e9: u32,
    pub eb: u32,
    pub seed: u64,
}

impl LS {
    pub fn uslot(&self, role: &str) -> String {
        match self.us_fmt.get(role) {
            Some(v) => v.clone(),
            None => panic!("LuraphStyle: 未分配的运行表槽 role={}", role),
        }
    }
    pub fn unum(&self, role: &str) -> u32 {
        self.us_num.get(role).cloned().unwrap_or(0)
    }
    pub fn eslot(&self, role: &str) -> String {
        self.es_fmt.get(role).cloned().unwrap_or_else(|| role.to_string())
    }
    pub fn sub1(&self, role: &str) -> String {
        self.sub1_fmt.get(role).cloned().unwrap_or_else(|| role.to_string())
    }
    pub fn sub2(&self, role: &str) -> String {
        self.sub2_fmt.get(role).cloned().unwrap_or_else(|| role.to_string())
    }
    pub fn jslot(&self, role: &str) -> String {
        self.jm_fmt.get(role).cloned().unwrap_or_else(|| role.to_string())
    }
    /// 记忆化缓存键（第 i 个，稳定格式化）
    pub fn memo(&self, i: usize) -> String {
        self.memo_fmt.get(i % self.memo_fmt.len()).cloned().unwrap_or_else(|| "1".into())
    }
}

fn shuffle_u32(r: &mut StdRng, v: &mut [u32]) {
    for i in (1..v.len()).rev() {
        let j = r.below(i + 1);
        v.swap(i, j);
    }
}

pub fn build(chunk: &Chunk, ctx: &VmContext) -> String {
    let mut r = rng();
    let seed = ctx.seed;

    // ---- 命名 ----
    let mut np = NamePool::with_block(naming::HANDLER_INTERNALS);
    let n_u = "u".to_string();
    let n_m = "m".to_string();
    let n_fx = np.next(); // 解释器标识符（随机 1-3 字符，避免与固定名冲突）
    let n_f = np.next(); // 工厂名（样例 J/T/Q 单字符风格）
    let n_fact = np.next(); // VM 工厂标识符名（字符串，供 u[NAME]=fn 与 u[NAME](u) 调用）

    // ---- 运行表 u 槽位分配（1..=U_ROLES 数量 + 富余，样例 u 到 62）----
    let mut uslot_nums: Vec<u32> = (1..=U_ROLES.len() as u32 + 6).collect();
    shuffle_u32(&mut r, &mut uslot_nums);
    let mut us_fmt = HashMap::new();
    let mut us_num = HashMap::new();
    for (i, role) in U_ROLES.iter().enumerate() {
        let n = uslot_nums[i];
        us_fmt.insert(role.to_string(), naming::fmt_num(&mut r, n as i64));
        us_num.insert(role.to_string(), n);
    }
    // 自检：所有被引用的角色必须已分配（调试期防漏）
    for need in [
        "ENGINE", "SENT", "CACHE", "SP", "NP", "REC", "BREG", "CUR", "VCNT",
        "UB", "SB", "UBC", "SBC", "UBA", "RVAR", "R1", "R8", "RSTR", "BCH", "POOL",
        "DEC", "DECRES", "GSUB", "SUB", "SBYTE", "CHAR", "MATCH", "UNPACK",
        "BCREATE", "WU32", "BU8", "BU16", "BU32", "BF64", "TYPE", "ERROR",
        "PCALL", "TOSTRING", "TC", "CWRAP", "CYIELD", "GETFENV", "SETFENV",
        "SELECT", "EXP", "FACT", "HEART", "NILTRAP", "P32", "P31", "CONCAT",
        "TOSTR2", "MT",
    ] {
        assert!(us_fmt.contains_key(need), "U_ROLES 缺 role={}", need);
    }

    // ---- 引擎表槽位 ----
    let mut eslot_nums: Vec<u32> = (1..=E_ROLES.len() as u32 + 4).collect();
    shuffle_u32(&mut r, &mut eslot_nums);
    let mut es_fmt = HashMap::new();
    let mut es_num = HashMap::new();
    for (i, role) in E_ROLES.iter().enumerate() {
        let n = eslot_nums[i];
        es_fmt.insert(role.to_string(), naming::fmt_num(&mut r, n as i64));
        es_num.insert(role.to_string(), n);
    }
    let e_grp1 = es_num["EGRP1"];
    let e_grp2 = es_num["EGRP2"];
    let e9 = es_num["EST1"];
    let eb = es_num["EST2"];

    // ---- 引擎子表键（不透明谓词/数字混淆用 add/bxor/band/rshift）----
    let mut sub1_nums: Vec<u32> = (1..=6).collect();
    shuffle_u32(&mut r, &mut sub1_nums);
    let sub1_roles = ["ADD", "BX", "BA", "BS"];
    let mut sub1_fmt = HashMap::new();
    let mut sub1_num = HashMap::new();
    for (i, role) in sub1_roles.iter().enumerate() {
        sub1_num.insert(role.to_string(), sub1_nums[i]);
        sub1_fmt.insert(role.to_string(), naming::fmt_num(&mut r, sub1_nums[i] as i64));
    }
    let mut sub2_nums: Vec<u32> = (7..=10).collect();
    shuffle_u32(&mut r, &mut sub2_nums);
    let sub2_roles = ["BA2", "BS2"];
    let mut sub2_fmt = HashMap::new();
    let mut sub2_num = HashMap::new();
    for (i, role) in sub2_roles.iter().enumerate() {
        sub2_num.insert(role.to_string(), sub2_nums[i]);
        sub2_fmt.insert(role.to_string(), naming::fmt_num(&mut r, sub2_nums[i] as i64));
    }

    // ---- 参数表 J 下标 ----
    let mut jnums: Vec<u32> = (1..=J_ROLES.len() as u32).collect();
    shuffle_u32(&mut r, &mut jnums);
    let mut jm_fmt = HashMap::new();
    let mut jm_num = HashMap::new();
    for (i, role) in J_ROLES.iter().enumerate() {
        jm_fmt.insert(role.to_string(), naming::fmt_num(&mut r, jnums[i] as i64));
        jm_num.insert(role.to_string(), jnums[i]);
    }

    // ---- 值常数 ----
    let biases = naming::biases(&mut r);
    let keytab = naming::key_table(&mut r);
    let tags = naming::magic_tags(&mut r, 24);
    let memos = naming::memo_keys(&mut r, 12);
    let memo_fmt: Vec<String> = memos.iter().map(|k| naming::fmt_num(&mut r, *k as i64)).collect();
    let sent_val = 100 + r.random::<u32>() as u64 % 156;
    let hb = naming::heartbeat_consts(&mut r);
    let cmp_consts = naming::compare_consts(&mut r, 48);

    // ---- 操作码空间 0x00–0xCB（样例 ~204 种；这里 140 槽各占一个字节值）----
    let mut pool: Vec<u32> = (0..=203).collect();
    shuffle_u32(&mut r, &mut pool);
    let op_values: Vec<u32> = pool[..builtins::TOTAL_OPCODES].to_vec();
    let slot_perm = builtins::slot_permutation(seed);
    let mut builtin_value = vec![0u32; builtins::BUILTIN_NAMES.len()];
    for (i, _) in builtins::BUILTIN_NAMES.iter().enumerate() {
        builtin_value[i] = op_values[builtins::BUILTIN_OP_BASE + slot_perm[i]];
    }

    // ---- 密文镜像 ----
    let layout = SerLayout {
        op_values: op_values.clone(),
        builtin_value: builtin_value.clone(),
        biases,
    };
    let blob = serialize::build_blob_image(chunk, &layout, &mut r);

    // ---- 不透明谓词/数字混淆的键（引擎表两级；数值与安装槽一致）----
    let keys = CipherKeys {
        grp1: e_grp1 as u64,
        grp2: e_grp2 as u64,
        key_bx: sub1_num["BX"] as u64,
        key_ba: sub1_num["BA"] as u64,
        key_add: sub1_num["ADD"] as u64,
        key_bs: sub1_num["BS"] as u64,
        key_ba2: sub2_num["BA2"] as u64,
        key_bs2: sub2_num["BS2"] as u64,
        tbl_p: format!("{}[{}]", n_u, us_fmt["ENGINE"]),
    };

    let mut ls = LS {
        np,
        n_u,
        n_m,
        n_fx,
        n_f,
        n_fact,
        us_fmt,
        us_num,
        es_fmt,
        es_num,
        sub1_fmt,
        sub2_fmt,
        sub1_num,
        sub2_num,
        jm_fmt,
        jm_num,
        memo_fmt,
        biases,
        keytab,
        tags,
        sent_val,
        hb,
        cmp_consts,
        op_values,
        builtin_value,
        slot_perm,
        blob,
        keys,
        e_grp1,
        e_grp2,
        e9,
        eb,
        seed,
    };

    // ---- 组装 ----
    shell::assemble(&ls)
}

// jmap 兼容访问（builders 早期接口）
impl LS {
    pub fn jmap(&self) -> HashMap<String, String> {
        self.jm_fmt.clone()
    }
}