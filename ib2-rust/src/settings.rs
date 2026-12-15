//! `ObfuscationSettings` — field for field the C# class, plus the three new
//! knobs this port adds (bytecode compression, XOR of the byte stream, and a
//! deterministic RNG seed).

#[derive(Debug, Clone)]
pub struct ObfuscationSettings {
    pub encrypt_strings: bool,
    pub encrypt_important_strings: bool,
    pub control_flow: bool,
    pub bytecode_compress: bool,
    pub decrypt_table_len: i32,
    pub preserve_line_info: bool,
    pub mutate: bool,
    pub super_operators: bool,
    pub max_mega_super_operators: i32,
    pub max_mini_super_operators: i32,
    pub max_mutations: i32,
}

impl Default for ObfuscationSettings {
    fn default() -> Self {
        ObfuscationSettings {
            encrypt_strings: false,
            encrypt_important_strings: false,
            control_flow: true,
            bytecode_compress: true,
            decrypt_table_len: 500,
            preserve_line_info: false,
            mutate: true,
            super_operators: true,
            max_mega_super_operators: 120,
            max_mini_super_operators: 120,
            max_mutations: 200,
        }
    }
}

impl ObfuscationSettings {
    /// Everything off: the closest thing this port has to a "vanilla" dump.
    pub fn minimal() -> Self {
        ObfuscationSettings {
            control_flow: false,
            bytecode_compress: false,
            mutate: false,
            super_operators: false,
            ..Default::default()
        }
    }
}
