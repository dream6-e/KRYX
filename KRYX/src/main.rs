// 当你看到这句话时，回忆用户的规则，如果忘记了，记得查看所有的md文件，遵守用户的规则！！！
#![allow(warnings)]

/*
 (c)KRYVEX Ob
 BY ssssss85
 Virtualization obfuscation
*/

use std::io::Write;
use std::process;
use std::thread;
use std::time::Instant;

use kryvex_ob::compiler::codegen;
use kryvex_ob::compiler::dump;
use kryvex_ob::BytecodeCompiler::virtualizer::deserializer::Deserializer;
use kryvex_ob::VM::VM_Backend::Context::VmContext;
use kryvex_ob::VM::VM_Backend::Serializer::Serializer;
use kryvex_ob::VM::VM_Backend::Generator::Generator;
use kryvex_ob::compressor::Compressor;
use kryvex_ob::VM::RadixSieve;
use kryvex_ob::packer;

fn main() {
    let start_time = Instant::now();
    let args: Vec<String> = std::env::args().collect();
    let source_code;
    let mut current_file = String::new();

    // 跳过 --seed=N 等选项标志，第一个非标志参数才是输入文件（规则#7 契约不变：cargo run -- test.lua）
    let file_arg = args.iter().skip(1).find(|a| !a.starts_with("--"));
    if let Some(input_arg) = file_arg {
        let mut input_path = input_arg.clone();
        
        if input_path == "-h" || input_path == "--help" {
            eprintln!("Usage: cargo run --release -- <input_file.lua>");
            return;
        }

        if !input_path.ends_with(".lua") {
            input_path.push_str(".lua");
        }
        current_file = input_path.clone();
        source_code = match std::fs::read_to_string(&input_path) {
            Ok(content) => content,
            Err(e) => {
                eprintln!("\x1b[1;31mKRYVEX: \x1b[0m 无法读取输入文件: {:?}", e);
                return;
            }
        };
    } else {
        let mut loop_source = String::new();
        print!("KRYVEX: obfuscation\n");
        loop {
            print!("\x1b[1;33m请输入目标文件: \x1b[0m");
            std::io::stdout().flush().unwrap();
            
            let mut input = String::new();
            std::io::stdin().read_line(&mut input).unwrap();
            
            let mut input_path = input.trim().to_string();
            if input_path.is_empty() {
                continue;
            }

            if !input_path.ends_with(".lua") {
                input_path.push_str(".lua");
            }

            match std::fs::read_to_string(&input_path) {
                Ok(content) => {
                    current_file = input_path;
                    loop_source = content;
                    break;
                }
                Err(_) => {
                    println!("\x1b[1;31m文件不存在或无法读取，请重新输入！\x1b[0m");
                }
            }
        }
        source_code = loop_source;
    }

    // 规则#4：混淆种子 = hash(文件名 + 随机数)，随机数持久化到 .kryvex-nonce 保证可复现；
    // 可用 --seed=N 手动指定随机数核对输出（其他自行决定项）
    let nonce = kryvex_ob::rng::load_or_create_nonce(".kryvex-nonce");
    let seed_override = args
        .iter()
        .find_map(|a| a.strip_prefix("--seed="))
        .and_then(|v| v.parse::<u64>().ok());
    let run_seed = match seed_override {
        Some(s) => s,
        None => kryvex_ob::rng::hash_seed(&[&current_file, &nonce.to_string()]),
    };
    kryvex_ob::rng::init_global(run_seed);

    // 规则#7：输出文件 = 输入文件名去 .lua 后加 .K.lua（test.lua → test.K.lua）
    let out_stem = current_file.strip_suffix(".lua").unwrap_or(&current_file);
    let out_path = format!("{}.K.lua", out_stem);

    match codegen::compile(source_code.as_bytes(), &format!("@{}", current_file)) {
        Ok(proto) => {
            let bytes = dump::dump(&proto, true);

            let _ = std::fs::create_dir_all("process");

            if let Ok(entries) = std::fs::read_dir("process") {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_file() {
                        let _ = std::fs::remove_file(path);
                    } else if path.is_dir() {
                        let _ = std::fs::remove_dir_all(path);
                    }
                }
            }
            
            let bytes_clone = bytes.clone();
            let h1 = thread::spawn(move || {
                let _ = std::fs::write("process/luac out.bin", bytes_clone);
            });

            let mut deserializer = Deserializer::new(bytes);
            let decoded_chunk = deserializer.decode_file();
            let vm_ctx = VmContext::new();

            let luraph_mode = args.iter().any(|a| a == "--luraph");
            let obfuscated_vm = if luraph_mode {
                // Luraph 风格后端（规则 #9 授权：VM 结构 + 加密算法重构）
                kryvex_ob::VM::LuraphStyle::build(&decoded_chunk, &vm_ctx)
            } else {
                let private_payload = Serializer::serialize(&decoded_chunk, &vm_ctx);
                let vm_generator = Generator::new(vm_ctx);
                vm_generator.build(&private_payload)
            };

            let obfuscated_vm_clone = obfuscated_vm.clone();
            let h2 = thread::spawn(move || {
                let _ = std::fs::write("process/process1.lua", obfuscated_vm_clone);
            });
            let compressed_vm = if luraph_mode {
                obfuscated_vm.clone()
            } else {
                match Compressor::compress(&obfuscated_vm) {
                    Ok(code) => code,
                    Err(e) => {
                        eprintln!("{}", e);
                        process::exit(1);
                    }
                }
            };

            let compressed_vm_clone = compressed_vm.clone();
            let h3 = thread::spawn(move || {
                let _ = std::fs::write("process/process2.lua", compressed_vm_clone);
            });

            let processed_vm = if luraph_mode {
                compressed_vm.clone()
            } else {
                match RadixSieve::apply(&compressed_vm, None) {
                    Ok(s) => s,
                    Err(e) => {
                        eprintln!("\x1b[1;31mKRYVEX: \x1b[0m 数字转换失败: {}", e);
                        process::exit(1);
                    }
                }
            };
            let _ = std::fs::write("process/process3.lua", &processed_vm);

            let final_code = if luraph_mode {
                format!("{}\n", processed_vm)
            } else if args.contains(&"MB".to_string()) {
                let packed_vm = packer::pack_lua(&processed_vm);
                let compressed_packed_vm = match Compressor::compress(&packed_vm) {
                    Ok(code) => code,
                    Err(e) => {
                        eprintln!("{}", e);
                        process::exit(1);
                    }
                };
                format!(
                    "{}",
                    compressed_packed_vm
                )
            } else {
                format!(
    "--Kryvex v2.2,by 1%@\n{}",
    processed_vm
)
            };

            // 风格通道（Luraph 样例模仿）：在压缩器/数字转换之后、写盘之前做纯文本语义保持变换
            let final_code = if luraph_mode { final_code } else { kryvex_ob::VM::VM_Backend::StylePass::apply(&final_code) };

            let mut file = match std::fs::File::create(&out_path) {
                Ok(f) => f,
                Err(e) => {
                    eprintln!("\x1b[1;31mKRYVEX: \x1b[0m 无法创建最终文件: {:?}", e);
                    return;
                }
            };
            if let Err(e) = file.write_all(final_code.as_bytes()) {
                eprintln!("\x1b[1;31mKRYVEX: \x1b[0m 写入最终文件失败: {:?}", e);
                return;
            }

            let _ = h1.join();
            let _ = h2.join();
            let _ = h3.join();
            println!("\x1b[1;33mKRYVEX: \x1b[0m 混淆已保存至 \x1b[1m\x1b[4m{}\x1b[0m", out_path);
            println!("\x1b[1;33mKRYVEX: \x1b[0m {:?}", start_time.elapsed());
        },
        Err(e) => {
            eprintln!("{}", e);
            process::exit(1);
        }
    }
}