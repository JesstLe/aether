pub mod emit;
pub mod vm;

pub use emit::emit_wasm32;
pub use vm::{WasmVal, WasmVm};
