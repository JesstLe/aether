use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Instant;

use aether_backend_aot::{compile_c_to_native, emit_c, emit_llvm_ir};
use aether_backend_wasm::{WasmVal, WasmVm, emit_wasm32};
use aether_backend_x64::{X64Target, compile_ssa_to_x64, emit_elf64, emit_pe64, run_jit};
use aether_diag::{DiagBag, SourceMap};
use aether_ssa::{SsaModule, lower_to_ssa, optimize_module};
use aether_syntax::{format_program, parse};
use aether_types::{CheckedProgram, check_program};
use aether_verify::{VerificationReport, verify_program};

const VERSION: &str = "1.0.0";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        print_help();
        return ExitCode::SUCCESS;
    }

    match args[1].as_str() {
        "--version" | "-V" | "version" => {
            println!("aether {VERSION} (x86_64 PE64/ELF64/JIT + Wasm32 + Optimizing AOT + Octagon×Congruence Verifier + Algebraic Effects)");
            ExitCode::SUCCESS
        }
        "--help" | "-h" | "help" => {
            print_help();
            ExitCode::SUCCESS
        }
        "check" => cmd_check(&args[2..]),
        "verify" => cmd_verify(&args[2..]),
        "build" => cmd_build(&args[2..]),
        "run" => cmd_run(&args[2..]),
        "test" => cmd_test(&args[2..]),
        "fmt" => cmd_fmt(&args[2..]),
        "inspect" => cmd_inspect(&args[2..]),
        "repl" => cmd_repl(),
        "wasm-run" => cmd_wasm_run(&args[2..]),
        "lsp" => {
            if let Err(e) = aether_lsp::run_lsp_stdio() {
                eprintln!("lsp error: {e}");
                return ExitCode::FAILURE;
            }
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("unknown subcommand `{other}`. Run `aether --help`.");
            ExitCode::FAILURE
        }
    }
}

fn print_help() {
    println!(
        "Aether {VERSION} — Provably Safe, Effectful, Zero-GC Systems Language\n\n\
         USAGE:\n\
         \x20 aether build <file.ae> [-o out] [--backend=x64|aot|wasm32|elf64] [--check-leaks] [--portable]\n\
         \x20 aether run <file.ae> [--jit | --backend=x64|aot] [--check-leaks]\n\
         \x20 aether test <file.ae> [--jit | --backend=aot] [--check-leaks]\n\
         \x20 aether check <file.ae>\n\
         \x20 aether verify <file.ae> [--json]\n\
         \x20 aether fmt <file.ae> [--write]\n\
         \x20 aether inspect <file.ae> [--ssa | --llvm | --c | --x64]\n\
         \x20 aether repl                        Start Native x86_64 JIT interactive REPL\n\
         \x20 aether wasm-run <file.wasm> [fn]   Execute Wasm32 in built-in Spec VM\n\
         \x20 aether lsp                         Start JSON-RPC 2.0 Language Server\n\
         \x20 aether --version"
    );
}

fn compile_frontend(
    path: &Path,
) -> Result<(SourceMap, CheckedProgram, VerificationReport, SsaModule), (SourceMap, DiagBag)> {
    let src = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            let sm = SourceMap::new();
            let mut diags = DiagBag::new();
            diags.push(aether_diag::Diagnostic::error(
                "E0000",
                format!("failed to read `{}`: {e}", path.display()),
            ));
            return Err((sm, diags));
        }
    };
    compile_frontend_str(&path.display().to_string(), &src, path.parent())
}

fn compile_frontend_str(
    name: &str,
    src: &str,
    base_dir: Option<&Path>,
) -> Result<(SourceMap, CheckedProgram, VerificationReport, SsaModule), (SourceMap, DiagBag)> {
    let mut sm = SourceMap::new();
    let fid = sm.add_file(name.to_string(), src.to_string());
    let mut diags = DiagBag::new();
    let prog = parse(fid, src, &mut diags);
    if diags.has_errors() {
        return Err((sm, diags));
    }
    let checked = check_program(prog, base_dir, &mut sm, &mut diags);
    if diags.has_errors() {
        return Err((sm, diags));
    }
    let verify = verify_program(&checked, &mut diags);
    if diags.has_errors() {
        return Err((sm, diags));
    }
    let mut ssa = lower_to_ssa(&checked, &verify);
    optimize_module(&mut ssa);
    Ok((sm, checked, verify, ssa))
}

fn cmd_check(args: &[String]) -> ExitCode {
    let Some(file) = args.first() else {
        eprintln!("usage: aether check <file.ae>");
        return ExitCode::FAILURE;
    };
    match compile_frontend(Path::new(file)) {
        Ok((_, _, verify, ssa)) => {
            println!(
                "OK: {} (bounds_elided={}, div0_elided={}, overflow_elided={}, exact_div={}, contracts_proved={}, raii_drops={})",
                file,
                verify.bounds_elided.len(),
                verify.div0_elided.len(),
                verify.overflow_elided.len(),
                verify.exact_div_elided.len(),
                verify.contracts_proved,
                ssa.stats.raii_drops_inserted,
            );
            ExitCode::SUCCESS
        }
        Err((sm, diags)) => {
            eprint!("{}", diags.render_all(&sm, true));
            ExitCode::FAILURE
        }
    }
}

fn cmd_verify(args: &[String]) -> ExitCode {
    let mut file = None;
    let mut as_json = false;
    for a in args {
        if a == "--json" {
            as_json = true;
        } else if file.is_none() {
            file = Some(a.as_str());
        }
    }
    let Some(file) = file else {
        eprintln!("usage: aether verify <file.ae> [--json]");
        return ExitCode::FAILURE;
    };
    match compile_frontend(Path::new(file)) {
        Ok((_, _, verify, _)) => {
            if as_json {
                print!("{}", verify.to_json());
            } else {
                println!("=== Aether Formal Verification Proof Certificate ===");
                println!("  File:               {file}");
                println!("  Bounds Elided:      {}", verify.bounds_elided.len());
                println!("  Div-Zero Elided:    {}", verify.div0_elided.len());
                println!("  Overflow Elided:    {}", verify.overflow_elided.len());
                println!("  Exact-Div Elided:   {}", verify.exact_div_elided.len());
                println!("  Contracts Proved:   {}", verify.contracts_proved);
                println!("  Tailcalls Verified: {}", verify.tailcalls_verified);
                if !verify.fn_facts.is_empty() {
                    println!("\n  Proved Reduced-Product (Octagon × Congruence) Variable Invariants:");
                    for (fnm, facts) in &verify.fn_facts {
                        let ps: Vec<String> = facts.iter().map(|(k, v)| format!("{k} ∈ {v}")).collect();
                        println!("    fn {fnm}: {}", ps.join(", "));
                    }
                }
            }
            ExitCode::SUCCESS
        }
        Err((sm, diags)) => {
            eprint!("{}", diags.render_all(&sm, true));
            ExitCode::FAILURE
        }
    }
}

fn cmd_build(args: &[String]) -> ExitCode {
    let mut file: Option<String> = None;
    let mut out_path: Option<PathBuf> = None;
    let mut backend = "x64".to_string();
    let mut check_leaks = false;
    let mut portable = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" if i + 1 < args.len() => {
                out_path = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--check-leaks" => {
                check_leaks = true;
                i += 1;
            }
            "--portable" => {
                portable = true;
                i += 1;
            }
            "--target" if i + 1 < args.len() => {
                backend = args[i + 1].clone();
                i += 2;
            }
            s if s.starts_with("--backend=") => {
                backend = s["--backend=".len()..].to_string();
                i += 1;
            }
            s if s.starts_with("--target=") => {
                backend = s["--target=".len()..].to_string();
                i += 1;
            }
            "--release" | "--dev" | "--no-lto" => {
                i += 1;
            }
            s => {
                if file.is_none() {
                    file = Some(s.to_string());
                }
                i += 1;
            }
        }
    }
    let Some(file) = file else {
        eprintln!("usage: aether build <file.ae> [-o out] [--backend=x64|aot|wasm32|elf64]");
        return ExitCode::FAILURE;
    };

    let t0 = Instant::now();
    let (_sm, _checked, _verify, ssa) = match compile_frontend(Path::new(&file)) {
        Ok(res) => res,
        Err((sm, diags)) => {
            eprint!("{}", diags.render_all(&sm, true));
            return ExitCode::FAILURE;
        }
    };

    let default_out = match backend.as_str() {
        "wasm32" | "wasm" => Path::new(&file).with_extension("wasm"),
        "elf64" | "linux" => Path::new(&file).with_extension("elf"),
        _ => Path::new(&file).with_extension("exe"),
    };
    let out = out_path.unwrap_or(default_out);
    if let Some(parent) = out.parent() {
        if !parent.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(parent);
        }
    }

    match backend.as_str() {
        "x64" | "pe64" | "native" => {
            let compiled = compile_ssa_to_x64(&ssa, X64Target::WinPe64);
            match emit_pe64(&compiled) {
                Ok(bytes) => {
                    if let Err(e) = std::fs::write(&out, &bytes) {
                        eprintln!("write error: {e}");
                        return ExitCode::FAILURE;
                    }
                    let ms = t0.elapsed().as_secs_f64() * 1000.0;
                    println!(
                        "Built {} ({} bytes, Direct x86_64 PE64, ZERO external compiler/linker, {:.2} ms)",
                        out.display(),
                        bytes.len(),
                        ms
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("x64 PE64 error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "elf64" | "linux" => {
            let compiled = compile_ssa_to_x64(&ssa, X64Target::LinuxElf64);
            match emit_elf64(&compiled) {
                Ok(bytes) => {
                    if let Err(e) = std::fs::write(&out, &bytes) {
                        eprintln!("write error: {e}");
                        return ExitCode::FAILURE;
                    }
                    let ms = t0.elapsed().as_secs_f64() * 1000.0;
                    println!(
                        "Built {} ({} bytes, Direct x86_64 ELF64, ZERO libc/linker, {:.2} ms)",
                        out.display(),
                        bytes.len(),
                        ms
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("x64 ELF64 error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "wasm32" | "wasm" => match emit_wasm32(&ssa) {
            Ok(bytes) => {
                if let Err(e) = std::fs::write(&out, &bytes) {
                    eprintln!("write error: {e}");
                    return ExitCode::FAILURE;
                }
                let ms = t0.elapsed().as_secs_f64() * 1000.0;
                println!(
                    "Built {} ({} bytes, Direct Wasm32, ZERO wasm-ld, {:.2} ms)",
                    out.display(),
                    bytes.len(),
                    ms
                );
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("wasm32 error: {e}");
                ExitCode::FAILURE
            }
        },
        "aot" | "c" => {
            let c_src = emit_c(&ssa, check_leaks, false);
            let c_path = out.with_extension("aether.c");
            if let Err(e) = std::fs::write(&c_path, &c_src) {
                eprintln!("write C error: {e}");
                return ExitCode::FAILURE;
            }
            let res = compile_c_to_native(&c_path, &out, portable);
            let _ = std::fs::remove_file(&c_path);
            match res {
                Ok(()) => {
                    let ms = t0.elapsed().as_secs_f64() * 1000.0;
                    println!("Built {} (Optimizing Native AOT, {:.2} ms)", out.display(), ms);
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("AOT build error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        other => {
            eprintln!("unknown backend `{other}`. Expected `x64`, `aot`, `wasm32`, or `elf64`.");
            ExitCode::FAILURE
        }
    }
}

fn cmd_run(args: &[String]) -> ExitCode {
    let mut file: Option<String> = None;
    let mut mode = "jit".to_string();
    let mut check_leaks = false;
    let mut prog_args: Vec<String> = Vec::new();
    let mut after_sep = false;

    for a in args {
        if after_sep {
            prog_args.push(a.clone());
            continue;
        }
        match a.as_str() {
            "--" => after_sep = true,
            "--jit" => mode = "jit".into(),
            "--check-leaks" => check_leaks = true,
            s if s.starts_with("--backend=") => mode = s["--backend=".len()..].into(),
            s => {
                if file.is_none() {
                    file = Some(s.to_string());
                } else {
                    prog_args.push(s.to_string());
                }
            }
        }
    }
    let Some(file) = file else {
        eprintln!("usage: aether run <file.ae> [--jit | --backend=x64|aot] [--check-leaks]");
        return ExitCode::FAILURE;
    };

    let (_sm, _checked, _verify, ssa) = match compile_frontend(Path::new(&file)) {
        Ok(r) => r,
        Err((sm, diags)) => {
            eprint!("{}", diags.render_all(&sm, true));
            return ExitCode::FAILURE;
        }
    };

    match mode.as_str() {
        "jit" => match run_jit(&ssa, "main", false) {
            Ok((res, _)) => {
                if check_leaks {
                    if res.live_allocs != 0 {
                        eprintln!(
                            "[LEAK AUDIT FAILED] live_allocs={} (allocs={}, frees={})",
                            res.live_allocs, res.total_allocs, res.total_frees
                        );
                        return ExitCode::from(99);
                    }
                    eprintln!(
                        "[LEAK AUDIT PASS] 0 leaked allocations (allocs={}, frees={})",
                        res.total_allocs, res.total_frees
                    );
                }
                ExitCode::from((res.exit_code & 0xFF) as u8)
            }
            Err(e) => {
                eprintln!("JIT error: {e}");
                ExitCode::FAILURE
            }
        },
        "x64" | "pe64" => {
            let tmp_exe = std::env::temp_dir().join(format!("aether_run_{}.exe", std::process::id()));
            let compiled = compile_ssa_to_x64(&ssa, X64Target::WinPe64);
            let bytes = match emit_pe64(&compiled) {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("PE64 error: {e}");
                    return ExitCode::FAILURE;
                }
            };
            if let Err(e) = std::fs::write(&tmp_exe, &bytes) {
                eprintln!("write error: {e}");
                return ExitCode::FAILURE;
            }
            let st = Command::new(&tmp_exe).args(&prog_args).status();
            let _ = std::fs::remove_file(&tmp_exe);
            match st {
                Ok(s) => ExitCode::from(s.code().unwrap_or(1) as u8),
                Err(e) => {
                    eprintln!("exec error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "aot" | "c" => {
            let tmp_c = std::env::temp_dir().join(format!("aether_run_{}.c", std::process::id()));
            let tmp_exe = std::env::temp_dir().join(format!("aether_run_{}.exe", std::process::id()));
            let c_src = emit_c(&ssa, check_leaks, false);
            if let Err(e) = std::fs::write(&tmp_c, &c_src) {
                eprintln!("write C error: {e}");
                return ExitCode::FAILURE;
            }
            if let Err(e) = compile_c_to_native(&tmp_c, &tmp_exe, false) {
                let _ = std::fs::remove_file(&tmp_c);
                eprintln!("AOT error: {e}");
                return ExitCode::FAILURE;
            }
            let _ = std::fs::remove_file(&tmp_c);
            let st = Command::new(&tmp_exe).args(&prog_args).status();
            let _ = std::fs::remove_file(&tmp_exe);
            match st {
                Ok(s) => ExitCode::from(s.code().unwrap_or(1) as u8),
                Err(e) => {
                    eprintln!("exec error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        other => {
            eprintln!("unknown run mode `{other}`");
            ExitCode::FAILURE
        }
    }
}

fn cmd_test(args: &[String]) -> ExitCode {
    let mut file: Option<String> = None;
    let mut use_aot = false;
    let mut check_leaks = false;
    for a in args {
        match a.as_str() {
            "--backend=aot" | "--aot" => use_aot = true,
            "--check-leaks" => check_leaks = true,
            "--jit" => use_aot = false,
            s if file.is_none() => file = Some(s.to_string()),
            _ => {}
        }
    }
    let Some(file) = file else {
        eprintln!("usage: aether test <file.ae> [--jit | --aot] [--check-leaks]");
        return ExitCode::FAILURE;
    };

    let (_sm, _checked, _verify, ssa) = match compile_frontend(Path::new(&file)) {
        Ok(r) => r,
        Err((sm, diags)) => {
            eprint!("{}", diags.render_all(&sm, true));
            return ExitCode::FAILURE;
        }
    };

    if use_aot {
        let tmp_c = std::env::temp_dir().join(format!("aether_test_{}.c", std::process::id()));
        let tmp_exe = std::env::temp_dir().join(format!("aether_test_{}.exe", std::process::id()));
        let c_src = emit_c(&ssa, check_leaks, true);
        let _ = std::fs::write(&tmp_c, &c_src);
        if let Err(e) = compile_c_to_native(&tmp_c, &tmp_exe, false) {
            let _ = std::fs::remove_file(&tmp_c);
            eprintln!("AOT test build failed: {e}");
            return ExitCode::FAILURE;
        }
        let _ = std::fs::remove_file(&tmp_c);
        let st = Command::new(&tmp_exe).status();
        let _ = std::fs::remove_file(&tmp_exe);
        return match st {
            Ok(s) if s.success() => ExitCode::SUCCESS,
            _ => ExitCode::FAILURE,
        };
    }

    println!("Running {} test(s) via Native x86_64 JIT...", ssa.tests.len());
    let mut passed = 0usize;
    for (tname, tfn) in &ssa.tests {
        match run_jit(&ssa, tfn, false) {
            Ok((res, _)) => {
                if check_leaks && res.live_allocs != 0 {
                    eprintln!("  [FAIL] {tname}: leaked {} allocation(s)", res.live_allocs);
                    return ExitCode::FAILURE;
                }
                println!("  [PASS] {tname}");
                passed += 1;
            }
            Err(e) => {
                eprintln!("  [FAIL] {tname}: {e}");
                return ExitCode::FAILURE;
            }
        }
    }
    println!("\nAether JIT tests: {passed}/{} passed!", ssa.tests.len());
    ExitCode::SUCCESS
}

fn cmd_fmt(args: &[String]) -> ExitCode {
    let mut file = None;
    let mut write_back = false;
    for a in args {
        if a == "--write" || a == "-w" {
            write_back = true;
        } else if file.is_none() {
            file = Some(a.as_str());
        }
    }
    let Some(file) = file else {
        eprintln!("usage: aether fmt <file.ae> [--write]");
        return ExitCode::FAILURE;
    };
    let Ok(src) = std::fs::read_to_string(file) else {
        eprintln!("failed to read `{file}`");
        return ExitCode::FAILURE;
    };
    let mut sm = SourceMap::new();
    let fid = sm.add_file(file.to_string(), src.clone());
    let mut diags = DiagBag::new();
    let prog = parse(fid, &src, &mut diags);
    if diags.has_errors() {
        eprint!("{}", diags.render_all(&sm, true));
        return ExitCode::FAILURE;
    }
    let formatted = format_program(&prog);
    if write_back {
        let _ = std::fs::write(file, &formatted);
        println!("Formatted {file}");
    } else {
        print!("{formatted}");
    }
    ExitCode::SUCCESS
}

fn cmd_inspect(args: &[String]) -> ExitCode {
    let mut file = None;
    let mut mode = "ssa";
    for a in args {
        match a.as_str() {
            "--ssa" => mode = "ssa",
            "--llvm" => mode = "llvm",
            "--c" => mode = "c",
            "--x64" => mode = "x64",
            s if file.is_none() => file = Some(s),
            _ => {}
        }
    }
    let Some(file) = file else {
        eprintln!("usage: aether inspect <file.ae> [--ssa | --llvm | --c | --x64]");
        return ExitCode::FAILURE;
    };
    let (_sm, _checked, _verify, ssa) = match compile_frontend(Path::new(file)) {
        Ok(r) => r,
        Err((sm, diags)) => {
            eprint!("{}", diags.render_all(&sm, true));
            return ExitCode::FAILURE;
        }
    };
    match mode {
        "ssa" => print!("{}", ssa.dump()),
        "llvm" => print!("{}", emit_llvm_ir(&ssa)),
        "c" => print!("{}", emit_c(&ssa, false, false)),
        "x64" => {
            let c = compile_ssa_to_x64(&ssa, X64Target::WinPe64);
            println!("; === Aether Direct x86_64 Machine Code ({} bytes) ===", c.asm.code.len());
            for (name, off) in &c.fn_offsets {
                println!("  {name:30} @ 0x{off:04x}");
            }
            println!("\n; Hex dump (first 256 bytes):");
            for (idx, chunk) in c.asm.code.iter().take(256).collect::<Vec<_>>().chunks(16).enumerate() {
                print!("  {:04x}: ", idx * 16);
                for b in chunk {
                    print!("{b:02x} ");
                }
                println!();
            }
        }
        _ => {}
    }
    ExitCode::SUCCESS
}

fn cmd_repl() -> ExitCode {
    println!("Aether {VERSION} Native x86_64 JIT REPL (type `:quit` to exit, `:reset` to clear)");
    let mut decls = String::new();
    let stdin = io::stdin();
    loop {
        print!("aether> ");
        let _ = io::stdout().flush();
        let mut line = String::new();
        if stdin.read_line(&mut line).unwrap_or(0) == 0 {
            break;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed == ":quit" || trimmed == ":q" {
            break;
        }
        if trimmed == ":reset" {
            decls.clear();
            println!("(state cleared)");
            continue;
        }
        if trimmed.starts_with("fn ")
            || trimmed.starts_with("struct ")
            || trimmed.starts_with("enum ")
            || trimmed.starts_with("effect ")
            || trimmed.starts_with("trait ")
            || trimmed.starts_with("impl ")
            || trimmed.starts_with("const ")
            || trimmed.starts_with("type ")
        {
            let cand = format!("{decls}\n{trimmed}\n");
            match compile_frontend_str("<repl>", &cand, None) {
                Ok(_) => {
                    decls = cand;
                    println!("(defined)");
                }
                Err((sm, diags)) => eprint!("{}", diags.render_all(&sm, true)),
            }
            continue;
        }
        let wrapped = format!(
            "{decls}\npub fn __repl_eval() -> i64 {{\n    let __v = {{ {trimmed} }};\n    println(__v);\n    0\n}}\n"
        );
        match compile_frontend_str("<repl>", &wrapped, None) {
            Ok((_, _, _, ssa)) => {
                if let Err(e) = run_jit(&ssa, "__repl_eval", false) {
                    eprintln!("JIT error: {e}");
                }
            }
            Err((sm, diags)) => eprint!("{}", diags.render_all(&sm, true)),
        }
    }
    ExitCode::SUCCESS
}

fn cmd_wasm_run(args: &[String]) -> ExitCode {
    let Some(path) = args.first() else {
        eprintln!("usage: aether wasm-run <file.wasm> [fn_name] [i64_args...]");
        return ExitCode::FAILURE;
    };
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("read error: {e}");
            return ExitCode::FAILURE;
        }
    };
    let mut vm = match WasmVm::load(&bytes) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("wasm decode error: {e}");
            return ExitCode::FAILURE;
        }
    };
    let fn_name = args.get(1).map(|s| s.as_str()).unwrap_or("main");
    let call_args: Vec<WasmVal> = args
        .iter()
        .skip(2)
        .map(|s| WasmVal::I64(s.parse::<i64>().unwrap_or(0)))
        .collect();
    match vm.call(fn_name, &call_args) {
        Ok(Some(v)) => {
            println!("{:?}", v);
            ExitCode::SUCCESS
        }
        Ok(None) => {
            println!("()");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("wasm exec error: {e}");
            ExitCode::FAILURE
        }
    }
}
