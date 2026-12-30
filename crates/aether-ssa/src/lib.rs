pub mod ir;
pub mod lower;
pub mod opt;

pub use ir::*;
pub use lower::{lower_to_ssa, ty_to_ssa};
pub use opt::optimize_module;
