pub mod codegen;
pub mod elf64;
pub mod enc;
pub mod jit;
pub mod pe64;

pub use codegen::{CompiledX64, X64Target, compile_ssa_to_x64};
pub use elf64::emit_elf64;
pub use jit::{JitRunResult, run_jit};
pub use pe64::emit_pe64;
