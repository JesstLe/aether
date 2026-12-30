use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use aether_diag::Span;
use aether_syntax::Expr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IntKind {
    I8,
    I16,
    I32,
    I64,
    U8,
    U16,
    U32,
    U64,
    Usize,
}

impl IntKind {
    pub fn is_signed(self) -> bool {
        matches!(self, IntKind::I8 | IntKind::I16 | IntKind::I32 | IntKind::I64)
    }

    pub fn bits(self) -> u32 {
        match self {
            IntKind::I8 | IntKind::U8 => 8,
            IntKind::I16 | IntKind::U16 => 16,
            IntKind::I32 | IntKind::U32 => 32,
            IntKind::I64 | IntKind::U64 | IntKind::Usize => 64,
        }
    }

    pub fn min_val(self) -> i128 {
        match self {
            IntKind::I8 => i8::MIN as i128,
            IntKind::I16 => i16::MIN as i128,
            IntKind::I32 => i32::MIN as i128,
            IntKind::I64 => i64::MIN as i128,
            IntKind::U8 | IntKind::U16 | IntKind::U32 | IntKind::U64 | IntKind::Usize => 0,
        }
    }

    pub fn max_val(self) -> i128 {
        match self {
            IntKind::I8 => i8::MAX as i128,
            IntKind::I16 => i16::MAX as i128,
            IntKind::I32 => i32::MAX as i128,
            IntKind::I64 => i64::MAX as i128,
            IntKind::U8 => u8::MAX as i128,
            IntKind::U16 => u16::MAX as i128,
            IntKind::U32 => u32::MAX as i128,
            IntKind::U64 | IntKind::Usize => u64::MAX as i128,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            IntKind::I8 => "i8",
            IntKind::I16 => "i16",
            IntKind::I32 => "i32",
            IntKind::I64 => "i64",
            IntKind::U8 => "u8",
            IntKind::U16 => "u16",
            IntKind::U32 => "u32",
            IntKind::U64 => "u64",
            IntKind::Usize => "usize",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FloatKind {
    F32,
    F64,
}

impl FloatKind {
    pub fn name(self) -> &'static str {
        match self {
            FloatKind::F32 => "f32",
            FloatKind::F64 => "f64",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Ty {
    Unit,
    Never,
    Bool,
    Char,
    Str,
    OwnedStr,
    Ptr,
    Int(IntKind),
    Float(FloatKind),
    Ref {
        is_mut: bool,
        inner: Box<Ty>,
    },
    Slice {
        is_mut: bool,
        inner: Box<Ty>,
    },
    Array {
        elem: Box<Ty>,
        len: usize,
    },
    Tuple(Vec<Ty>),
    Struct {
        name: String,
        args: Vec<Ty>,
    },
    Enum {
        name: String,
        args: Vec<Ty>,
    },
    Vec(Box<Ty>),
    Bytes,
    Map(Box<Ty>, Box<Ty>),
    BinaryHeap(Box<Ty>),
    JsonDoc,
    StringBuilder,
    Arena,
    Chan(Box<Ty>),
    JoinHandle(Box<Ty>),
    Fn {
        params: Vec<Ty>,
        ret: Box<Ty>,
        effects: Vec<String>,
    },
    TypeParam(String),
    Unknown,
    Error,
}

impl Ty {
    pub fn i64() -> Self {
        Ty::Int(IntKind::I64)
    }

    pub fn f64() -> Self {
        Ty::Float(FloatKind::F64)
    }

    pub fn is_int(&self) -> bool {
        matches!(self, Ty::Int(_))
    }

    pub fn is_float(&self) -> bool {
        matches!(self, Ty::Float(_))
    }

    pub fn is_numeric(&self) -> bool {
        self.is_int() || self.is_float()
    }

    /// Whether copying this value duplicates ownership (requires move + deterministic RAII drop).
    pub fn is_owned_resource(&self, structs: &BTreeMap<String, StructInfo>, enums: &BTreeMap<String, EnumInfo>) -> bool {
        match self {
            Ty::Vec(_)
            | Ty::Bytes
            | Ty::Map(_, _)
            | Ty::BinaryHeap(_)
            | Ty::JsonDoc
            | Ty::StringBuilder
            | Ty::Arena
            | Ty::OwnedStr
            | Ty::Chan(_)
            | Ty::JoinHandle(_) => true,
            Ty::Tuple(ts) => ts.iter().any(|t| t.is_owned_resource(structs, enums)),
            Ty::Array { elem, .. } => elem.is_owned_resource(structs, enums),
            Ty::Struct { name, .. } => structs.get(name).is_some_and(|st| {
                st.fields.iter().any(|(_, ft)| ft.is_owned_resource(structs, enums))
            }),
            Ty::Enum { name, .. } => enums.get(name).is_some_and(|en| {
                en.variants.iter().any(|v| {
                    v.fields.iter().any(|(_, ft)| ft.is_owned_resource(structs, enums))
                })
            }),
            _ => false,
        }
    }

    pub fn is_copy(&self, structs: &BTreeMap<String, StructInfo>, enums: &BTreeMap<String, EnumInfo>) -> bool {
        match self {
            Ty::Ref { is_mut: true, .. } | Ty::Slice { is_mut: true, .. } => false,
            _ => !self.is_owned_resource(structs, enums),
        }
    }

    pub fn is_send(&self) -> bool {
        !matches!(self, Ty::Ref { is_mut: true, .. } | Ty::Slice { is_mut: true, .. } | Ty::Ptr)
    }

    pub fn substitute(&self, map: &BTreeMap<String, Ty>) -> Ty {
        match self {
            Ty::TypeParam(n) => map.get(n).cloned().unwrap_or_else(|| self.clone()),
            Ty::Ref { is_mut, inner } => Ty::Ref {
                is_mut: *is_mut,
                inner: Box::new(inner.substitute(map)),
            },
            Ty::Slice { is_mut, inner } => Ty::Slice {
                is_mut: *is_mut,
                inner: Box::new(inner.substitute(map)),
            },
            Ty::Array { elem, len } => Ty::Array {
                elem: Box::new(elem.substitute(map)),
                len: *len,
            },
            Ty::Tuple(ts) => Ty::Tuple(ts.iter().map(|t| t.substitute(map)).collect()),
            Ty::Struct { name, args } => Ty::Struct {
                name: name.clone(),
                args: args.iter().map(|a| a.substitute(map)).collect(),
            },
            Ty::Enum { name, args } => Ty::Enum {
                name: name.clone(),
                args: args.iter().map(|a| a.substitute(map)).collect(),
            },
            Ty::Vec(t) => Ty::Vec(Box::new(t.substitute(map))),
            Ty::Map(k, v) => Ty::Map(Box::new(k.substitute(map)), Box::new(v.substitute(map))),
            Ty::BinaryHeap(t) => Ty::BinaryHeap(Box::new(t.substitute(map))),
            Ty::Chan(t) => Ty::Chan(Box::new(t.substitute(map))),
            Ty::JoinHandle(t) => Ty::JoinHandle(Box::new(t.substitute(map))),
            Ty::Fn { params, ret, effects } => Ty::Fn {
                params: params.iter().map(|p| p.substitute(map)).collect(),
                ret: Box::new(ret.substitute(map)),
                effects: effects.clone(),
            },
            _ => self.clone(),
        }
    }

    pub fn mangle(&self) -> String {
        match self {
            Ty::Unit => "unit".into(),
            Ty::Never => "never".into(),
            Ty::Bool => "bool".into(),
            Ty::Char => "char".into(),
            Ty::Str => "str".into(),
            Ty::OwnedStr => "String".into(),
            Ty::Ptr => "ptr".into(),
            Ty::Int(k) => k.name().into(),
            Ty::Float(k) => k.name().into(),
            Ty::Ref { is_mut: false, inner } => format!("ref_{}", inner.mangle()),
            Ty::Ref { is_mut: true, inner } => format!("mref_{}", inner.mangle()),
            Ty::Slice { is_mut: false, inner } => format!("sl_{}", inner.mangle()),
            Ty::Slice { is_mut: true, inner } => format!("msl_{}", inner.mangle()),
            Ty::Array { elem, len } => format!("arr{}_{}", len, elem.mangle()),
            Ty::Tuple(ts) => {
                let parts: Vec<String> = ts.iter().map(|t| t.mangle()).collect();
                format!("tup_{}", parts.join("_"))
            }
            Ty::Struct { name, args } | Ty::Enum { name, args } => {
                if args.is_empty() {
                    name.clone()
                } else {
                    let parts: Vec<String> = args.iter().map(|a| a.mangle()).collect();
                    format!("{name}__{}", parts.join("_"))
                }
            }
            Ty::Vec(t) => format!("Vec_{}", t.mangle()),
            Ty::Bytes => "Bytes".into(),
            Ty::Map(k, v) => format!("Map_{}_{}", k.mangle(), v.mangle()),
            Ty::BinaryHeap(t) => format!("Heap_{}", t.mangle()),
            Ty::JsonDoc => "JsonDoc".into(),
            Ty::StringBuilder => "StringBuilder".into(),
            Ty::Arena => "Arena".into(),
            Ty::Chan(t) => format!("Chan_{}", t.mangle()),
            Ty::JoinHandle(t) => format!("JoinHandle_{}", t.mangle()),
            Ty::Fn { .. } => "fn".into(),
            Ty::TypeParam(n) => n.clone(),
            Ty::Unknown => "unknown".into(),
            Ty::Error => "err".into(),
        }
    }
}

impl fmt::Display for Ty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Ty::Unit => write!(f, "()"),
            Ty::Never => write!(f, "!"),
            Ty::Bool => write!(f, "bool"),
            Ty::Char => write!(f, "char"),
            Ty::Str => write!(f, "str"),
            Ty::OwnedStr => write!(f, "String"),
            Ty::Ptr => write!(f, "Ptr"),
            Ty::Int(k) => write!(f, "{}", k.name()),
            Ty::Float(k) => write!(f, "{}", k.name()),
            Ty::Ref { is_mut: false, inner } => write!(f, "&{inner}"),
            Ty::Ref { is_mut: true, inner } => write!(f, "&mut {inner}"),
            Ty::Slice { is_mut: false, inner } => write!(f, "&[{inner}]"),
            Ty::Slice { is_mut: true, inner } => write!(f, "&mut [{inner}]"),
            Ty::Array { elem, len } => write!(f, "[{elem}; {len}]"),
            Ty::Tuple(ts) => {
                write!(f, "(")?;
                for (i, t) in ts.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{t}")?;
                }
                write!(f, ")")
            }
            Ty::Struct { name, args } | Ty::Enum { name, args } => {
                write!(f, "{name}")?;
                if !args.is_empty() {
                    write!(f, "[")?;
                    for (i, a) in args.iter().enumerate() {
                        if i > 0 {
                            write!(f, ", ")?;
                        }
                        write!(f, "{a}")?;
                    }
                    write!(f, "]")?;
                }
                Ok(())
            }
            Ty::Vec(t) => write!(f, "Vec[{t}]"),
            Ty::Bytes => write!(f, "Bytes"),
            Ty::Map(k, v) => write!(f, "Map[{k}, {v}]"),
            Ty::BinaryHeap(t) => write!(f, "BinaryHeap[{t}]"),
            Ty::JsonDoc => write!(f, "JsonDoc"),
            Ty::StringBuilder => write!(f, "StringBuilder"),
            Ty::Arena => write!(f, "Arena"),
            Ty::Chan(t) => write!(f, "Chan[{t}]"),
            Ty::JoinHandle(t) => write!(f, "JoinHandle[{t}]"),
            Ty::Fn { params, ret, effects } => {
                write!(f, "fn(")?;
                for (i, p) in params.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{p}")?;
                }
                write!(f, ") -> {ret}")?;
                if !effects.is_empty() {
                    write!(f, " with {}", effects.join(", "))?;
                }
                Ok(())
            }
            Ty::TypeParam(n) => write!(f, "{n}"),
            Ty::Unknown => write!(f, "_"),
            Ty::Error => write!(f, "<error>"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct RefinementInfo {
    pub name: String,
    pub var: String,
    pub base: Ty,
    pub pred: Expr,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct StructInfo {
    pub name: String,
    pub generics: Vec<String>,
    pub generic_bounds: BTreeMap<String, Vec<String>>,
    pub fields: Vec<(String, Ty)>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct VariantInfo {
    pub name: String,
    pub tag: usize,
    pub fields: Vec<(String, Ty)>,
    pub is_struct: bool,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct EnumInfo {
    pub name: String,
    pub generics: Vec<String>,
    pub variants: Vec<VariantInfo>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct EffectOpInfo {
    pub name: String,
    pub params: Vec<(String, Ty)>,
    pub ret: Ty,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct EffectInfo {
    pub name: String,
    pub generics: Vec<String>,
    pub ops: Vec<EffectOpInfo>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct TraitMethodInfo {
    pub name: String,
    pub params: Vec<(String, Ty)>,
    pub ret: Ty,
    pub has_default: bool,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct TraitInfo {
    pub name: String,
    pub methods: Vec<TraitMethodInfo>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct FnSig {
    pub name: String,
    pub generics: Vec<String>,
    pub generic_bounds: BTreeMap<String, Vec<String>>,
    pub params: Vec<(String, Ty)>,
    pub param_refinements: Vec<Option<RefinementInfo>>,
    pub ret: Ty,
    pub ret_refinement: Option<RefinementInfo>,
    pub effects: BTreeSet<String>,
    pub is_pure: bool,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct SymbolEntry {
    pub name: String,
    pub kind: &'static str,
    pub ty_desc: String,
    pub effects: Vec<String>,
    pub def_span: Span,
    pub hover_extra: Option<String>,
}
