pub mod emit_c;
pub mod emit_llvm;
pub mod runtime_c;

pub use emit_c::emit_c;
pub use emit_llvm::emit_llvm_ir;

use std::path::Path;
use std::process::Command;

/// Compiles generated C23 code to a native optimized executable using system MSVC `cl.exe` or `clang`/`gcc`.
pub fn compile_c_to_native(c_path: &Path, out_exe: &Path, portable: bool) -> Result<(), String> {
    // 1. Try Clang if in PATH
    if Command::new("clang").arg("--version").output().is_ok() {
        let mut cmd = Command::new("clang");
        cmd.arg("-O3")
            .arg("-ffp-contract=off")
            .arg(c_path)
            .arg("-o")
            .arg(out_exe)
            .arg("-lm");
        if portable {
            cmd.arg("-DAETHER_PORTABLE=1");
        }
        let st = cmd.output().map_err(|e| format!("failed to run clang: {e}"))?;
        if st.status.success() {
            return Ok(());
        }
        return Err(format!("clang failed:\n{}", String::from_utf8_lossy(&st.stderr)));
    }

    // 2. Locate MSVC `vcvars64.bat` on Windows!
    #[cfg(windows)]
    {
        let vcvars_candidates = [
            r"D:\DEV\VisualStudio\BuildTools\VC\Auxiliary\Build\vcvars64.bat",
            r"C:\Program Files\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat",
            r"C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat",
            r"C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat",
        ];
        let vcvars = vcvars_candidates
            .iter()
            .find(|p| Path::new(p).exists())
            .copied()
            .ok_or_else(|| "no C compiler (`clang` or MSVC `vcvars64.bat`) found for `--backend=aot`; use default `--backend=x64` (zero external dependencies!)".to_string())?;

        let port_flag = if portable { "/DAETHER_PORTABLE=1" } else { "" };
        let obj_path = out_exe.with_extension("obj");
        let bat_path = out_exe.with_extension("build.cmd");
        let bat = format!(
            "@echo off\r\ncall \"{vcvars}\" >nul 2>&1\r\ncl /nologo /O2 /Oi /Ot /fp:precise {port_flag} /Fo\"{}\" /Fe\"{}\" \"{}\"\r\n",
            obj_path.display(),
            out_exe.display(),
            c_path.display(),
        );
        let _ = std::fs::write(&bat_path, &bat);
        let out = Command::new("cmd")
            .args(["/c", &bat_path.display().to_string()])
            .output()
            .map_err(|e| format!("failed to invoke MSVC cl: {e}"))?;
        let _ = std::fs::remove_file(&obj_path);
        let _ = std::fs::remove_file(&bat_path);
        if out.status.success() {
            return Ok(());
        }
        return Err(format!(
            "MSVC cl failed:\n{}\n{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ));
    }

    #[cfg(not(windows))]
    Err("no C compiler found; use default --backend=x64".into())
}
