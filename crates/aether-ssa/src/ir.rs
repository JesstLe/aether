use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Val(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Slot(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlockId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SsaTy {
    Void,
    I64,
    F64,
    Bool,
    Ptr,
}

impl fmt::Display for SsaTy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SsaTy::Void => write!(f, "void"),
            SsaTy::I64 => write!(f, "i64"),
            SsaTy::F64 => write!(f, "f64"),
            SsaTy::Bool => write!(f, "bool"),
            SsaTy::Ptr => write!(f, "ptr"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SsaBinOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SsaUnaryOp {
    Neg,
    Not,
    BitNot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DropKind {
    Vec,
    Bytes,
    Map,
    BinaryHeap,
    JsonDoc,
    StringBuilder,
    Arena,
    OwnedStr,
    Chan,
    RawFree,
}

#[derive(Debug, Clone)]
pub struct Inst {
    pub dst: Option<Val>,
    pub ty: SsaTy,
    pub kind: InstKind,
}

#[derive(Debug, Clone)]
pub enum InstKind {
    ConstInt(i64),
    ConstFloat(f64),
    ConstBool(bool),
    ConstStr(u32),
    Copy(Val),
    BinOp {
        op: SsaBinOp,
        lhs: Val,
        rhs: Val,
        operand_ty: SsaTy,
        no_div0: bool,
        no_overflow: bool,
        exact_div: bool,
    },
    UnaryOp {
        op: SsaUnaryOp,
        val: Val,
        operand_ty: SsaTy,
    },
    Cast {
        val: Val,
        from: SsaTy,
        to: SsaTy,
    },
    LoadSlot(Slot),
    StoreSlot {
        slot: Slot,
        val: Val,
    },
    AddrOfSlot(Slot),
    LoadMem {
        base: Val,
        offset: i32,
        bytes: u8, // 1, 4, 8
    },
    StoreMem {
        base: Val,
        offset: i32,
        bytes: u8,
        val: Val,
    },
    LoadGlobal(String),
    StoreGlobal {
        name: String,
        val: Val,
    },
    FnAddr(String),
    Call {
        callee: String,
        args: Vec<Val>,
    },
    CallIndirect {
        fn_ptr: Val,
        env_ptr: Val,
        args: Vec<Val>,
    },
    Builtin {
        name: String,
        args: Vec<Val>,
        proof_elided: bool,
    },
    /// Algebraic Effect Evidence-Passing IR instructions!
    EffectPush {
        effect_id: u32,
        op_id: u32,
        handler_fn: String,
        env_ptr: Val,
        is_abortive: bool,
    },
    EffectPop(u32),
    EffectPerform {
        effect_id: u32,
        op_id: u32,
        args: Vec<Val>,
    },
    EffectIsAborted,
    EffectGetAbortVal,
    EffectClearAbort,
    EffectSetAbort(Val),
    /// Deterministic RAII drop instruction!
    Drop {
        val: Val,
        kind: DropKind,
    },
}

#[derive(Debug, Clone)]
pub enum Terminator {
    Jump(BlockId),
    Branch {
        cond: Val,
        then_bb: BlockId,
        else_bb: BlockId,
    },
    Return(Option<Val>),
    TailCall {
        callee: String,
        args: Vec<Val>,
    },
    Unreachable,
}

#[derive(Debug, Clone)]
pub struct BasicBlock {
    pub id: BlockId,
    pub label: String,
    pub insts: Vec<Inst>,
    pub term: Terminator,
}

#[derive(Debug, Clone)]
pub struct SlotInfo {
    pub id: Slot,
    pub name: String,
    pub ty: SsaTy,
    pub size_bytes: u32, // 8 for scalar, >8 for unboxed stack struct/enum/array/env!
}

#[derive(Debug, Clone)]
pub struct SsaFunction {
    pub name: String,
    pub params: Vec<(String, SsaTy)>,
    pub ret_ty: SsaTy,
    pub is_pub: bool,
    pub is_exported: bool,
    pub slots: Vec<SlotInfo>,
    pub blocks: Vec<BasicBlock>,
    pub next_val: u32,
}

#[derive(Debug, Clone)]
pub struct GlobalVar {
    pub name: String,
    pub ty: SsaTy,
    pub init_i64: i64,
    pub init_f64: f64,
    pub init_str: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct StructLayout {
    pub name: String,
    pub size_bytes: u32,
    pub fields: Vec<(String, u32, SsaTy)>, // (name, offset, ty)
}

#[derive(Debug, Clone)]
pub struct EnumLayout {
    pub name: String,
    pub size_bytes: u32, // 8 (tag) + max_payload_fields * 8
    pub variants: Vec<(String, usize, Vec<(String, u32, SsaTy)>)>,
}

#[derive(Debug, Clone, Default)]
pub struct OptStats {
    pub constants_folded: usize,
    pub gvn_eliminated: usize,
    pub dce_removed: usize,
    pub strength_reduced: usize,
    pub bounds_elided: usize,
    pub div0_elided: usize,
    pub overflow_elided: usize,
    pub exact_div_elided: usize,
    pub raii_drops_inserted: usize,
}

#[derive(Debug, Clone)]
pub struct SsaModule {
    pub strings: Vec<String>,
    pub globals: Vec<GlobalVar>,
    pub structs: BTreeMap<String, StructLayout>,
    pub enums: BTreeMap<String, EnumLayout>,
    pub effect_ids: BTreeMap<(String, String), (u32, u32)>,
    pub functions: Vec<SsaFunction>,
    pub tests: Vec<(String, String)>, // (test_name, fn_name)
    pub stats: OptStats,
}

impl SsaModule {
    pub fn dump(&self) -> String {
        let mut s = String::new();
        s.push_str("; === Aether SSA IR ===\n");
        s.push_str(&format!(
            "; stats: const_folded={} gvn={} dce={} strength={} bounds_elided={} div0_elided={} overflow_elided={} raii_drops={}\n\n",
            self.stats.constants_folded,
            self.stats.gvn_eliminated,
            self.stats.dce_removed,
            self.stats.strength_reduced,
            self.stats.bounds_elided,
            self.stats.div0_elided,
            self.stats.overflow_elided,
            self.stats.raii_drops_inserted,
        ));
        for (i, st) in self.strings.iter().enumerate() {
            s.push_str(&format!("@str.{i} = {:?}\n", st));
        }
        if !self.strings.is_empty() {
            s.push('\n');
        }
        for f in &self.functions {
            let ps: Vec<String> = f.params.iter().map(|(n, t)| format!("{n}: {t}")).collect();
            s.push_str(&format!("fn @{}({}) -> {} {{\n", f.name, ps.join(", "), f.ret_ty));
            for sl in &f.slots {
                s.push_str(&format!("  slot %{}: {} ({}B, {})\n", sl.id.0, sl.ty, sl.size_bytes, sl.name));
            }
            for bb in &f.blocks {
                s.push_str(&format!("{}:\n", bb.label));
                for inst in &bb.insts {
                    if let Some(d) = inst.dst {
                        s.push_str(&format!("  v{}: {} = {:?}\n", d.0, inst.ty, inst.kind));
                    } else {
                        s.push_str(&format!("  {:?}\n", inst.kind));
                    }
                }
                s.push_str(&format!("  {:?}\n", bb.term));
            }
            s.push_str("}\n\n");
        }
        s
    }
}
