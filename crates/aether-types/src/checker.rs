use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use aether_diag::{DiagBag, Diagnostic, SourceMap, Span};
use aether_syntax::*;

use crate::borrow::BorrowChecker;
use crate::exhaust::check_match_exhaustiveness;
use crate::ty::*;

/// Fully checked, resolved, and module-linked program ready for verification and SSA lowering.
#[derive(Debug, Clone)]
pub struct CheckedProgram {
    pub program: Program,
    pub structs: BTreeMap<String, StructInfo>,
    pub enums: BTreeMap<String, EnumInfo>,
    pub effects: BTreeMap<String, EffectInfo>,
    pub traits: BTreeMap<String, TraitInfo>,
    pub trait_impls: BTreeMap<(String, String), Vec<String>>, // (trait, type) -> method names
    pub fn_sigs: BTreeMap<String, FnSig>,
    pub method_sigs: BTreeMap<(String, String), FnSig>, // (type_name, method) -> sig
    pub refinements: BTreeMap<String, RefinementInfo>,
    pub const_vals: BTreeMap<String, ConstVal>,
    pub expr_types: BTreeMap<(u32, u32, u32), Ty>, // (file_id, start, end) -> Ty
    pub symbols: Vec<SymbolEntry>,
}

#[derive(Debug, Clone)]
pub enum ConstVal {
    Int(i64),
    Float(f64),
    Bool(bool),
    Str(String),
}

pub fn check_program(
    mut program: Program,
    base_dir: Option<&Path>,
    sm: &mut SourceMap,
    diags: &mut DiagBag,
) -> CheckedProgram {
    // 1. Resolve multi-file `use` imports (cycle-safe!)
    let mut loaded_files = BTreeSet::new();
    if let Some(dir) = base_dir {
        resolve_imports(&mut program, dir, &mut loaded_files, sm, diags);
    }

    let mut tc = TypeChecker {
        structs: BTreeMap::new(),
        enums: BTreeMap::new(),
        effects: BTreeMap::new(),
        traits: BTreeMap::new(),
        trait_impls: BTreeMap::new(),
        fn_sigs: BTreeMap::new(),
        method_sigs: BTreeMap::new(),
        refinements: BTreeMap::new(),
        type_aliases: BTreeMap::new(),
        const_vals: BTreeMap::new(),
        expr_types: BTreeMap::new(),
        symbols: Vec::new(),
        scopes: vec![BTreeMap::new()],
        diags,
        current_ret: Ty::Unit,
        current_effects: BTreeSet::new(),
        current_is_pure: false,
        handled_effects: Vec::new(),
        current_resume_ty: None,
        current_self_ty: None,
        current_generic_params: BTreeMap::new(),
        monomorph_fns: Vec::new(),
        _monomorph_seen: BTreeSet::new(),
    };

    tc.register_builtins();
    tc.collect_decls(&program);
    tc.check_all_items(&program);

    // Append any monomorphized concrete functions created during checking
    for mfn in tc.monomorph_fns.drain(..) {
        let sp = mfn.span;
        program.items.push(Item {
            kind: ItemKind::Fn(mfn),
            span: sp,
            is_pub: false,
        });
    }

    CheckedProgram {
        program,
        structs: tc.structs,
        enums: tc.enums,
        effects: tc.effects,
        traits: tc.traits,
        trait_impls: tc.trait_impls,
        fn_sigs: tc.fn_sigs,
        method_sigs: tc.method_sigs,
        refinements: tc.refinements,
        const_vals: tc.const_vals,
        expr_types: tc.expr_types,
        symbols: tc.symbols,
    }
}

fn resolve_imports(
    program: &mut Program,
    base_dir: &Path,
    loaded: &mut BTreeSet<PathBuf>,
    sm: &mut SourceMap,
    diags: &mut DiagBag,
) {
    let uses: Vec<UseDecl> = program
        .items
        .iter()
        .filter_map(|it| match &it.kind {
            ItemKind::Use(u) => Some(u.clone()),
            _ => None,
        })
        .collect();

    let mut extra_items = Vec::new();
    for u in uses {
        if u.path.first().map(|s| s.as_str()) == Some("std") {
            // Built-in standard modules are provided by runtime + std/ if present
            let rel = u.path.join("/") + ".ae";
            let candidates = [
                base_dir.join(&rel),
                PathBuf::from(&rel),
            ];
            for cand in candidates {
                if cand.exists() {
                    if let Ok(canon) = cand.canonicalize() {
                        if loaded.insert(canon.clone()) {
                            if let Ok(src) = std::fs::read_to_string(&canon) {
                                let fid = sm.add_file(canon.display().to_string(), src.clone());
                                let mut sub = parse(fid, &src, diags);
                                resolve_imports(&mut sub, canon.parent().unwrap_or(base_dir), loaded, sm, diags);
                                extra_items.extend(sub.items);
                            }
                        }
                    }
                    break;
                }
            }
            continue;
        }

        let rel = u.path.join("/") + ".ae";
        let cand = base_dir.join(&rel);
        if cand.exists() {
            if let Ok(canon) = cand.canonicalize() {
                if loaded.insert(canon.clone()) {
                    if let Ok(src) = std::fs::read_to_string(&canon) {
                        let fid = sm.add_file(canon.display().to_string(), src.clone());
                        let mut sub = parse(fid, &src, diags);
                        resolve_imports(&mut sub, canon.parent().unwrap_or(base_dir), loaded, sm, diags);
                        let mod_prefix = u.alias.clone().unwrap_or_else(|| u.path.last().cloned().unwrap_or_default());
                        for mut it in sub.items {
                            // Namespace private functions or add module-qualified aliases
                            if let ItemKind::Fn(ref mut f) = it.kind {
                                if !u.items.is_empty() && !u.items.contains(&f.name) && !f.is_pub {
                                    f.name = format!("__mod_{mod_prefix}__{}", f.name);
                                } else if !f.is_pub {
                                    f.name = format!("__mod_{mod_prefix}__{}", f.name);
                                } else if u.items.is_empty() && u.alias.is_some() {
                                    // Keep both qualified and unqualified for convenience
                                    let mut qual = f.clone();
                                    qual.name = format!("{mod_prefix}__{}", f.name);
                                    extra_items.push(Item {
                                        kind: ItemKind::Fn(qual),
                                        span: it.span,
                                        is_pub: true,
                                    });
                                }
                            }
                            extra_items.push(it);
                        }
                    }
                }
            }
        }
    }

    if !extra_items.is_empty() {
        let mut combined = extra_items;
        combined.append(&mut program.items);
        program.items = combined;
    }
}

struct TypeChecker<'a> {
    structs: BTreeMap<String, StructInfo>,
    enums: BTreeMap<String, EnumInfo>,
    effects: BTreeMap<String, EffectInfo>,
    traits: BTreeMap<String, TraitInfo>,
    trait_impls: BTreeMap<(String, String), Vec<String>>,
    fn_sigs: BTreeMap<String, FnSig>,
    method_sigs: BTreeMap<(String, String), FnSig>,
    refinements: BTreeMap<String, RefinementInfo>,
    type_aliases: BTreeMap<String, Ty>,
    const_vals: BTreeMap<String, ConstVal>,
    expr_types: BTreeMap<(u32, u32, u32), Ty>,
    symbols: Vec<SymbolEntry>,
    scopes: Vec<BTreeMap<String, (Ty, bool, Span)>>,
    diags: &'a mut DiagBag,
    current_ret: Ty,
    current_effects: BTreeSet<String>,
    current_is_pure: bool,
    handled_effects: Vec<BTreeSet<String>>,
    current_resume_ty: Option<Ty>,
    current_self_ty: Option<Ty>,
    current_generic_params: BTreeMap<String, Vec<String>>,
    monomorph_fns: Vec<FnDecl>,
    _monomorph_seen: BTreeSet<String>,
}

impl<'a> TypeChecker<'a> {
    fn register_builtins(&mut self) {
        // Built-in Option[T] and Result[T, E] (can be overridden by user declarations)
        self.enums.insert(
            "Option".into(),
            EnumInfo {
                name: "Option".into(),
                generics: vec!["T".into()],
                variants: vec![
                    VariantInfo {
                        name: "Some".into(),
                        tag: 0,
                        fields: vec![("0".into(), Ty::TypeParam("T".into()))],
                        is_struct: false,
                        span: Span::DUMMY,
                    },
                    VariantInfo {
                        name: "None".into(),
                        tag: 1,
                        fields: vec![],
                        is_struct: false,
                        span: Span::DUMMY,
                    },
                ],
                span: Span::DUMMY,
            },
        );
        self.enums.insert(
            "Result".into(),
            EnumInfo {
                name: "Result".into(),
                generics: vec!["T".into(), "E".into()],
                variants: vec![
                    VariantInfo {
                        name: "Ok".into(),
                        tag: 0,
                        fields: vec![("0".into(), Ty::TypeParam("T".into()))],
                        is_struct: false,
                        span: Span::DUMMY,
                    },
                    VariantInfo {
                        name: "Err".into(),
                        tag: 1,
                        fields: vec![("0".into(), Ty::TypeParam("E".into()))],
                        is_struct: false,
                        span: Span::DUMMY,
                    },
                ],
                span: Span::DUMMY,
            },
        );

        // Builtin print / println / eprintln / __fmt_to_str
        for name in ["print", "println", "eprintln"] {
            self.fn_sigs.insert(
                name.into(),
                FnSig {
                    name: name.into(),
                    generics: vec![],
                    generic_bounds: BTreeMap::new(),
                    params: vec![("val".into(), Ty::Unknown)],
                    param_refinements: vec![None],
                    ret: Ty::Unit,
                    ret_refinement: None,
                    effects: BTreeSet::new(),
                    is_pure: false,
                    span: Span::DUMMY,
                },
            );
        }
        self.fn_sigs.insert(
            "__fmt_to_str".into(),
            FnSig {
                name: "__fmt_to_str".into(),
                generics: vec![],
                generic_bounds: BTreeMap::new(),
                params: vec![("v".into(), Ty::Unknown)],
                param_refinements: vec![None],
                ret: Ty::Str,
                ret_refinement: None,
                effects: BTreeSet::new(),
                is_pure: true,
                span: Span::DUMMY,
            },
        );
        self.fn_sigs.insert(
            "panic".into(),
            FnSig {
                name: "panic".into(),
                generics: vec![],
                generic_bounds: BTreeMap::new(),
                params: vec![("msg".into(), Ty::Str)],
                param_refinements: vec![None],
                ret: Ty::Never,
                ret_refinement: None,
                effects: BTreeSet::new(),
                is_pure: false,
                span: Span::DUMMY,
            },
        );
    }

    fn resolve_type(&self, te: &TypeExpr) -> (Ty, Option<RefinementInfo>) {
        match &te.kind {
            TypeKind::Unit => (Ty::Unit, None),
            TypeKind::Never => (Ty::Never, None),
            TypeKind::Infer => (Ty::Unknown, None),
            TypeKind::Refined { var, base, pred } => {
                let (bty, _) = self.resolve_type(base);
                let rf = RefinementInfo {
                    name: format!("{{{var}: {bty}}}"),
                    var: var.clone(),
                    base: bty.clone(),
                    pred: (**pred).clone(),
                    span: te.span,
                };
                (bty, Some(rf))
            }
            TypeKind::Ref { is_mut, inner } => {
                let (it, _) = self.resolve_type(inner);
                (
                    Ty::Ref {
                        is_mut: *is_mut,
                        inner: Box::new(it),
                    },
                    None,
                )
            }
            TypeKind::Slice { is_mut, inner } => {
                let (it, _) = self.resolve_type(inner);
                (
                    Ty::Slice {
                        is_mut: *is_mut,
                        inner: Box::new(it),
                    },
                    None,
                )
            }
            TypeKind::Array { elem, len } => {
                let (et, _) = self.resolve_type(elem);
                (
                    Ty::Array {
                        elem: Box::new(et),
                        len: *len,
                    },
                    None,
                )
            }
            TypeKind::Tuple(ts) => {
                let elems = ts.iter().map(|t| self.resolve_type(t).0).collect();
                (Ty::Tuple(elems), None)
            }
            TypeKind::Fn { params, ret, effects } => {
                let ps = params.iter().map(|p| self.resolve_type(p).0).collect();
                let rt = self.resolve_type(ret).0;
                let effs = effects.iter().map(|e| e.name.clone()).collect();
                (
                    Ty::Fn {
                        params: ps,
                        ret: Box::new(rt),
                        effects: effs,
                    },
                    None,
                )
            }
            TypeKind::DynTrait(tr) => (
                Ty::Struct {
                    name: format!("dyn_{tr}"),
                    args: vec![],
                },
                None,
            ),
            TypeKind::Named { name, args } => {
                if name == "Self" {
                    if let Some(st) = &self.current_self_ty {
                        return (st.clone(), None);
                    }
                }
                if self.current_generic_params.contains_key(name) {
                    return (Ty::TypeParam(name.clone()), None);
                }
                if let Some(rf) = self.refinements.get(name) {
                    return (rf.base.clone(), Some(rf.clone()));
                }
                if let Some(alias) = self.type_aliases.get(name) {
                    return (alias.clone(), None);
                }
                let rargs: Vec<Ty> = args.iter().map(|a| self.resolve_type(a).0).collect();
                let ty = match name.as_str() {
                    "i8" => Ty::Int(IntKind::I8),
                    "i16" => Ty::Int(IntKind::I16),
                    "i32" => Ty::Int(IntKind::I32),
                    "i64" => Ty::Int(IntKind::I64),
                    "u8" => Ty::Int(IntKind::U8),
                    "u16" => Ty::Int(IntKind::U16),
                    "u32" => Ty::Int(IntKind::U32),
                    "u64" => Ty::Int(IntKind::U64),
                    "usize" => Ty::Int(IntKind::Usize),
                    "f32" => Ty::Float(FloatKind::F32),
                    "f64" => Ty::Float(FloatKind::F64),
                    "bool" => Ty::Bool,
                    "char" => Ty::Char,
                    "str" => Ty::Str,
                    "String" => Ty::OwnedStr,
                    "Ptr" => Ty::Ptr,
                    "Vec" => Ty::Vec(Box::new(rargs.into_iter().next().unwrap_or(Ty::i64()))),
                    "Bytes" => Ty::Bytes,
                    "Map" | "HashMap" => {
                        let k = rargs.first().cloned().unwrap_or(Ty::i64());
                        let v = rargs.get(1).cloned().unwrap_or(Ty::i64());
                        Ty::Map(Box::new(k), Box::new(v))
                    }
                    "BinaryHeap" => Ty::BinaryHeap(Box::new(rargs.into_iter().next().unwrap_or(Ty::i64()))),
                    "JsonDoc" => Ty::JsonDoc,
                    "StringBuilder" => Ty::StringBuilder,
                    "Arena" => Ty::Arena,
                    "Chan" => Ty::Chan(Box::new(rargs.into_iter().next().unwrap_or(Ty::i64()))),
                    "JoinHandle" => Ty::JoinHandle(Box::new(rargs.into_iter().next().unwrap_or(Ty::i64()))),
                    _ if self.structs.contains_key(name) => Ty::Struct {
                        name: name.clone(),
                        args: rargs,
                    },
                    _ if self.enums.contains_key(name) => Ty::Enum {
                        name: name.clone(),
                        args: rargs,
                    },
                    _ => Ty::Struct {
                        name: name.clone(),
                        args: rargs,
                    },
                };
                (ty, None)
            }
        }
    }

    fn collect_decls(&mut self, prog: &Program) {
        // Pass 1: register type names & refinements first
        for item in &prog.items {
            match &item.kind {
                ItemKind::TypeAlias(ta) => {
                    let (ty, rf) = self.resolve_type(&ta.ty);
                    if let Some(mut r) = rf {
                        r.name = ta.name.clone();
                        self.refinements.insert(ta.name.clone(), r);
                    } else {
                        self.type_aliases.insert(ta.name.clone(), ty.clone());
                    }
                    self.symbols.push(SymbolEntry {
                        name: ta.name.clone(),
                        kind: "type",
                        ty_desc: format!("{ty}"),
                        effects: vec![],
                        def_span: ta.span,
                        hover_extra: None,
                    });
                }
                ItemKind::Struct(st) => {
                    self.structs.insert(
                        st.name.clone(),
                        StructInfo {
                            name: st.name.clone(),
                            generics: st.generics.iter().map(|g| g.name.clone()).collect(),
                            generic_bounds: st
                                .generics
                                .iter()
                                .map(|g| (g.name.clone(), g.bounds.clone()))
                                .collect(),
                            fields: Vec::new(),
                            span: st.span,
                        },
                    );
                }
                ItemKind::Enum(en) => {
                    self.enums.insert(
                        en.name.clone(),
                        EnumInfo {
                            name: en.name.clone(),
                            generics: en.generics.iter().map(|g| g.name.clone()).collect(),
                            variants: Vec::new(),
                            span: en.span,
                        },
                    );
                }
                ItemKind::Effect(ef) => {
                    self.effects.insert(
                        ef.name.clone(),
                        EffectInfo {
                            name: ef.name.clone(),
                            generics: ef.generics.iter().map(|g| g.name.clone()).collect(),
                            ops: Vec::new(),
                            span: ef.span,
                        },
                    );
                }
                ItemKind::Trait(tr) => {
                    self.traits.insert(
                        tr.name.clone(),
                        TraitInfo {
                            name: tr.name.clone(),
                            methods: Vec::new(),
                            span: tr.span,
                        },
                    );
                }
                _ => {}
            }
        }

        // Pass 2: populate struct fields, enum variants, effect ops, trait methods, fn/const/static sigs
        for item in &prog.items {
            match &item.kind {
                ItemKind::Struct(st) => {
                    let prev_g = std::mem::take(&mut self.current_generic_params);
                    for g in &st.generics {
                        self.current_generic_params.insert(g.name.clone(), g.bounds.clone());
                    }
                    let fields: Vec<(String, Ty)> = st
                        .fields
                        .iter()
                        .map(|f| (f.name.clone(), self.resolve_type(&f.ty).0))
                        .collect();
                    self.current_generic_params = prev_g;
                    if let Some(info) = self.structs.get_mut(&st.name) {
                        info.fields = fields.clone();
                    }
                    self.symbols.push(SymbolEntry {
                        name: st.name.clone(),
                        kind: "struct",
                        ty_desc: format!("struct {}", st.name),
                        effects: vec![],
                        def_span: st.span,
                        hover_extra: None,
                    });
                }
                ItemKind::Enum(en) => {
                    let prev_g = std::mem::take(&mut self.current_generic_params);
                    for g in &en.generics {
                        self.current_generic_params.insert(g.name.clone(), g.bounds.clone());
                    }
                    let mut variants = Vec::new();
                    for (tag, v) in en.variants.iter().enumerate() {
                        let (fields, is_struct) = match &v.kind {
                            VariantKind::Unit => (vec![], false),
                            VariantKind::Tuple(ts) => (
                                ts.iter()
                                    .enumerate()
                                    .map(|(i, t)| (i.to_string(), self.resolve_type(t).0))
                                    .collect(),
                                false,
                            ),
                            VariantKind::Struct(fs) => (
                                fs.iter()
                                    .map(|f| (f.name.clone(), self.resolve_type(&f.ty).0))
                                    .collect(),
                                true,
                            ),
                        };
                        variants.push(VariantInfo {
                            name: v.name.clone(),
                            tag,
                            fields,
                            is_struct,
                            span: v.span,
                        });
                    }
                    self.current_generic_params = prev_g;
                    if let Some(info) = self.enums.get_mut(&en.name) {
                        info.variants = variants;
                    }
                    self.symbols.push(SymbolEntry {
                        name: en.name.clone(),
                        kind: "enum",
                        ty_desc: format!("enum {}", en.name),
                        effects: vec![],
                        def_span: en.span,
                        hover_extra: None,
                    });
                }
                ItemKind::Effect(ef) => {
                    let prev_g = std::mem::take(&mut self.current_generic_params);
                    for g in &ef.generics {
                        self.current_generic_params.insert(g.name.clone(), g.bounds.clone());
                    }
                    let mut ops = Vec::new();
                    for op in &ef.ops {
                        let params = op
                            .params
                            .iter()
                            .map(|p| (p.name.clone(), self.resolve_type(&p.ty).0))
                            .collect();
                        let ret = self.resolve_type(&op.ret).0;
                        ops.push(EffectOpInfo {
                            name: op.name.clone(),
                            params,
                            ret,
                            span: op.span,
                        });
                    }
                    self.current_generic_params = prev_g;
                    if let Some(info) = self.effects.get_mut(&ef.name) {
                        info.ops = ops;
                    }
                    self.symbols.push(SymbolEntry {
                        name: ef.name.clone(),
                        kind: "effect",
                        ty_desc: format!("effect {}", ef.name),
                        effects: vec![ef.name.clone()],
                        def_span: ef.span,
                        hover_extra: None,
                    });
                }
                ItemKind::Trait(tr) => {
                    let mut methods = Vec::new();
                    for m in &tr.methods {
                        let params = m
                            .params
                            .iter()
                            .map(|p| (p.name.clone(), self.resolve_type(&p.ty).0))
                            .collect();
                        let ret = self.resolve_type(&m.ret).0;
                        methods.push(TraitMethodInfo {
                            name: m.name.clone(),
                            params,
                            ret,
                            has_default: m.default_body.is_some(),
                            span: m.span,
                        });
                    }
                    if let Some(info) = self.traits.get_mut(&tr.name) {
                        info.methods = methods;
                    }
                }
                ItemKind::Const(c) => {
                    let ty = c.ty.as_ref().map(|t| self.resolve_type(t).0).unwrap_or_else(|| match &c.value.kind {
                        ExprKind::Int(_) => Ty::i64(),
                        ExprKind::Float(_) => Ty::f64(),
                        ExprKind::Bool(_) => Ty::Bool,
                        ExprKind::Str(_) => Ty::Str,
                        _ => Ty::i64(),
                    });
                    match &c.value.kind {
                        ExprKind::Int(v) => {
                            self.const_vals.insert(c.name.clone(), ConstVal::Int(*v));
                        }
                        ExprKind::Float(v) => {
                            self.const_vals.insert(c.name.clone(), ConstVal::Float(*v));
                        }
                        ExprKind::Bool(v) => {
                            self.const_vals.insert(c.name.clone(), ConstVal::Bool(*v));
                        }
                        ExprKind::Str(v) => {
                            self.const_vals.insert(c.name.clone(), ConstVal::Str(v.clone()));
                        }
                        _ => {}
                    }
                    self.scopes[0].insert(c.name.clone(), (ty, false, c.span));
                }
                ItemKind::Static(s) => {
                    let (ty, _) = self.resolve_type(&s.ty);
                    self.scopes[0].insert(s.name.clone(), (ty, s.is_mut, s.span));
                }
                ItemKind::Fn(f) => {
                    let sig = self.build_fn_sig(f, None);
                    self.symbols.push(SymbolEntry {
                        name: f.name.clone(),
                        kind: "fn",
                        ty_desc: format_fn_sig(&sig),
                        effects: sig.effects.iter().cloned().collect(),
                        def_span: f.span,
                        hover_extra: None,
                    });
                    self.fn_sigs.insert(f.name.clone(), sig);
                }
                ItemKind::ExternFn(ef) => {
                    let params = ef
                        .params
                        .iter()
                        .map(|p| (p.name.clone(), self.resolve_type(&p.ty).0))
                        .collect();
                    let ret = self.resolve_type(&ef.ret).0;
                    self.fn_sigs.insert(
                        ef.name.clone(),
                        FnSig {
                            name: ef.name.clone(),
                            generics: vec![],
                            generic_bounds: BTreeMap::new(),
                            params,
                            param_refinements: vec![None; ef.params.len()],
                            ret,
                            ret_refinement: None,
                            effects: BTreeSet::new(),
                            is_pure: false,
                            span: ef.span,
                        },
                    );
                }
                ItemKind::Impl(im) => {
                    let prev_g = std::mem::take(&mut self.current_generic_params);
                    for g in &im.generics {
                        self.current_generic_params.insert(g.name.clone(), g.bounds.clone());
                    }
                    let target_ty = if self.enums.contains_key(&im.target_name) {
                        Ty::Enum {
                            name: im.target_name.clone(),
                            args: im.target_args.iter().map(|a| self.resolve_type(a).0).collect(),
                        }
                    } else {
                        Ty::Struct {
                            name: im.target_name.clone(),
                            args: im.target_args.iter().map(|a| self.resolve_type(a).0).collect(),
                        }
                    };
                    self.current_self_ty = Some(target_ty.clone());
                    let mut impl_methods = Vec::new();
                    for m in &im.methods {
                        let sig = self.build_fn_sig(m, Some(&target_ty));
                        impl_methods.push(m.name.clone());
                        self.method_sigs
                            .insert((im.target_name.clone(), m.name.clone()), sig.clone());
                        self.fn_sigs
                            .insert(format!("{}__{}", im.target_name, m.name), sig);
                    }
                    self.current_self_ty = None;
                    self.current_generic_params = prev_g;

                    if let Some(tr_name) = &im.trait_name {
                        // Validate trait conformance!
                        if let Some(tr) = self.traits.get(tr_name).cloned() {
                            for req in &tr.methods {
                                if !req.has_default && !impl_methods.contains(&req.name) {
                                    self.diags.push(
                                        Diagnostic::error(
                                            "E0210",
                                            format!(
                                                "missing method `{}` in `impl {tr_name} for {}`",
                                                req.name, im.target_name
                                            ),
                                        )
                                        .with_label(im.span, format!("trait `{tr_name}` requires method `{}`", req.name)),
                                    );
                                }
                            }
                            self.trait_impls
                                .insert((tr_name.clone(), im.target_name.clone()), impl_methods);
                        } else {
                            self.diags.push(
                                Diagnostic::error("E0211", format!("unknown trait `{tr_name}`"))
                                    .with_label(im.span, "trait not found"),
                            );
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn build_fn_sig(&mut self, f: &FnDecl, self_ty: Option<&Ty>) -> FnSig {
        let prev_g = self.current_generic_params.clone();
        for g in &f.generics {
            self.current_generic_params.insert(g.name.clone(), g.bounds.clone());
        }
        let mut params = Vec::new();
        let mut param_refinements = Vec::new();
        for p in &f.params {
            let (ty, rf) = match p.self_kind {
                SelfKind::Value => (self_ty.cloned().unwrap_or(Ty::Unknown), None),
                SelfKind::Ref => (
                    Ty::Ref {
                        is_mut: false,
                        inner: Box::new(self_ty.cloned().unwrap_or(Ty::Unknown)),
                    },
                    None,
                ),
                SelfKind::MutRef => (
                    Ty::Ref {
                        is_mut: true,
                        inner: Box::new(self_ty.cloned().unwrap_or(Ty::Unknown)),
                    },
                    None,
                ),
                SelfKind::None => self.resolve_type(&p.ty),
            };
            params.push((p.name.clone(), ty));
            param_refinements.push(rf);
        }
        let (ret, ret_refinement) = self.resolve_type(&f.ret);
        let effects: BTreeSet<String> = f.effects.iter().map(|e| e.name.clone()).collect();
        self.current_generic_params = prev_g;

        FnSig {
            name: f.name.clone(),
            generics: f.generics.iter().map(|g| g.name.clone()).collect(),
            generic_bounds: f
                .generics
                .iter()
                .map(|g| (g.name.clone(), g.bounds.clone()))
                .collect(),
            params,
            param_refinements,
            ret,
            ret_refinement,
            effects,
            is_pure: f.is_pure,
            span: f.span,
        }
    }

    fn check_all_items(&mut self, prog: &Program) {
        for item in &prog.items {
            match &item.kind {
                ItemKind::Fn(f) => {
                    if let Some(sig) = self.fn_sigs.get(&f.name).cloned() {
                        self.check_fn(f, &sig, None);
                    }
                }
                ItemKind::Impl(im) => {
                    let target_ty = if self.enums.contains_key(&im.target_name) {
                        Ty::Enum {
                            name: im.target_name.clone(),
                            args: vec![],
                        }
                    } else {
                        Ty::Struct {
                            name: im.target_name.clone(),
                            args: vec![],
                        }
                    };
                    for m in &im.methods {
                        if let Some(sig) = self
                            .method_sigs
                            .get(&(im.target_name.clone(), m.name.clone()))
                            .cloned()
                        {
                            self.check_fn(m, &sig, Some(target_ty.clone()));
                        }
                    }
                }
                ItemKind::Test(t) => {
                    let fake_sig = FnSig {
                        name: format!("test_{}", t.name),
                        generics: vec![],
                        generic_bounds: BTreeMap::new(),
                        params: vec![],
                        param_refinements: vec![],
                        ret: Ty::Unit,
                        ret_refinement: None,
                        effects: BTreeSet::new(),
                        is_pure: false,
                        span: t.span,
                    };
                    self.current_ret = Ty::Unit;
                    self.current_effects = fake_sig.effects;
                    self.current_is_pure = false;
                    self.push_scope();
                    self.check_block(&t.body);
                    self.pop_scope();
                }
                _ => {}
            }
        }
    }

    fn check_fn(&mut self, f: &FnDecl, sig: &FnSig, self_ty: Option<Ty>) {
        let prev_ret = std::mem::replace(&mut self.current_ret, sig.ret.clone());
        let prev_eff = std::mem::replace(&mut self.current_effects, sig.effects.clone());
        let prev_pure = std::mem::replace(&mut self.current_is_pure, sig.is_pure);
        let prev_self = std::mem::replace(&mut self.current_self_ty, self_ty);
        let prev_g = std::mem::replace(&mut self.current_generic_params, sig.generic_bounds.clone());

        self.push_scope();
        for (i, (pname, pty)) in sig.params.iter().enumerate() {
            let is_mut = f.params.get(i).is_some_and(|p| p.is_mut);
            let sp = f.params.get(i).map(|p| p.span).unwrap_or(f.span);
            self.scopes.last_mut().unwrap().insert(pname.clone(), (pty.clone(), is_mut, sp));
        }

        // Type-check requires/ensures expressions
        for req in &f.requires {
            let rty = self.check_expr(req);
            if rty != Ty::Bool && rty != Ty::Unknown && rty != Ty::Error {
                self.diags.push(
                    Diagnostic::error("E0220", format!("`requires` contract must be `bool`, found `{rty}`"))
                        .with_label(req.span, "expected `bool`"),
                );
            }
        }

        let body_ty = self.check_block(&f.body);
        if sig.ret != Ty::Unit && body_ty != Ty::Never && body_ty != Ty::Unknown && !self.types_compatible(&sig.ret, &body_ty) {
            self.diags.push(
                Diagnostic::error(
                    "E0201",
                    format!("mismatched return type in `{}`: expected `{}`, found `{}`", f.name, sig.ret, body_ty),
                )
                .with_label(f.body.span, format!("expected `{}`", sig.ret)),
            );
        }

        // Bind `result` for `ensures` checking
        self.scopes.last_mut().unwrap().insert("result".into(), (sig.ret.clone(), false, f.span));
        for ens in &f.ensures {
            let ety = self.check_expr(ens);
            if ety != Ty::Bool && ety != Ty::Unknown && ety != Ty::Error {
                self.diags.push(
                    Diagnostic::error("E0221", format!("`ensures` contract must be `bool`, found `{ety}`"))
                        .with_label(ens.span, "expected `bool`"),
                );
            }
        }

        self.pop_scope();

        // Run NLL Affine Ownership & Borrow Checker on every function!
        BorrowChecker::check_fn(f, &sig.params, &self.structs, &self.enums, self.diags);

        self.current_ret = prev_ret;
        self.current_effects = prev_eff;
        self.current_is_pure = prev_pure;
        self.current_self_ty = prev_self;
        self.current_generic_params = prev_g;
    }

    fn push_scope(&mut self) {
        self.scopes.push(BTreeMap::new());
    }

    fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    fn lookup_var(&self, name: &str) -> Option<&(Ty, bool, Span)> {
        for sc in self.scopes.iter().rev() {
            if let Some(v) = sc.get(name) {
                return Some(v);
            }
        }
        None
    }

    fn types_compatible(&self, expected: &Ty, got: &Ty) -> bool {
        if expected == got {
            return true;
        }
        if matches!(
            expected,
            Ty::Unknown | Ty::Error | Ty::TypeParam(_)
        ) || matches!(
            got,
            Ty::Unknown | Ty::Error | Ty::Never | Ty::TypeParam(_)
        ) {
            return true;
        }
        match (expected, got) {
            (Ty::Str, Ty::OwnedStr) | (Ty::OwnedStr, Ty::Str) => true,
            (Ty::Int(_), Ty::Int(_)) => true, // Literal coercion / compatible width (checked for f64 vs i64!)
            (Ty::Float(_), Ty::Float(_)) => true,
            (Ty::Vec(a), Ty::Vec(b)) => self.types_compatible(a, b),
            (Ty::Map(k1, v1), Ty::Map(k2, v2)) => {
                self.types_compatible(k1, k2) && self.types_compatible(v1, v2)
            }
            (Ty::Ref { is_mut: m1, inner: a }, Ty::Ref { is_mut: m2, inner: b }) => {
                (!*m1 || *m2) && self.types_compatible(a, b)
            }
            (Ty::Slice { inner: a, .. }, Ty::Slice { inner: b, .. }) => self.types_compatible(a, b),
            (Ty::Slice { inner: a, .. }, Ty::Array { elem: b, .. }) => self.types_compatible(a, b),
            (Ty::Slice { inner: a, .. }, Ty::Ref { inner: b, .. }) => {
                if let Ty::Array { elem, .. } = b.as_ref() {
                    self.types_compatible(a, elem)
                } else {
                    false
                }
            }
            (Ty::Struct { name: n1, .. }, Ty::Struct { name: n2, .. }) => n1 == n2,
            (Ty::Enum { name: n1, .. }, Ty::Enum { name: n2, .. }) => n1 == n2,
            (Ty::Tuple(a), Ty::Tuple(b)) => {
                a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| self.types_compatible(x, y))
            }
            (Ty::Fn { params: p1, ret: r1, .. }, Ty::Fn { params: p2, ret: r2, .. }) => {
                p1.len() == p2.len()
                    && p1.iter().zip(p2.iter()).all(|(x, y)| self.types_compatible(x, y))
                    && self.types_compatible(r1, r2)
            }
            _ => false,
        }
    }

    fn record_ty(&mut self, sp: Span, ty: Ty) -> Ty {
        self.expr_types.insert((sp.file_id, sp.start, sp.end), ty.clone());
        ty
    }

    fn check_block(&mut self, block: &Block) -> Ty {
        self.push_scope();
        let mut diverged = false;
        for stmt in &block.stmts {
            match &stmt.kind {
                StmtKind::Let { pat, is_mut, ty, init } => {
                    let init_ty = self.check_expr(init);
                    let final_ty = if let Some(ann) = ty {
                        let (aty, _) = self.resolve_type(ann);
                        if !self.types_compatible(&aty, &init_ty) {
                            self.diags.push(
                                Diagnostic::error(
                                    "E0201",
                                    format!("mismatched types: expected `{aty}`, found `{init_ty}`"),
                                )
                                .with_label(init.span, format!("expected `{aty}`, found `{init_ty}`")),
                            );
                        }
                        aty
                    } else {
                        init_ty
                    };
                    self.bind_pattern_ty(pat, final_ty, *is_mut);
                }
                StmtKind::Expr(e) => {
                    let ety = self.check_expr(e);
                    if ety == Ty::Never {
                        diverged = true;
                    }
                }
                StmtKind::Assert { cond, msg } => {
                    let cty = self.check_expr(cond);
                    if cty != Ty::Bool && cty != Ty::Unknown && cty != Ty::Error {
                        self.diags.push(
                            Diagnostic::error("E0202", format!("`assert` condition must be `bool`, found `{cty}`"))
                                .with_label(cond.span, "expected `bool`"),
                        );
                    }
                    if let Some(m) = msg {
                        self.check_expr(m);
                    }
                }
                StmtKind::Item(_) => {}
            }
        }
        let res = if let Some(tail) = &block.tail {
            self.check_expr(tail)
        } else if diverged {
            Ty::Never
        } else {
            Ty::Unit
        };
        self.pop_scope();
        res
    }

    fn bind_pattern_ty(&mut self, pat: &Pattern, ty: Ty, is_mut: bool) {
        match &pat.kind {
            PatternKind::Wildcard => {}
            PatternKind::Ident { name, is_mut: pm } => {
                // Skip if it's an enum unit variant in a match arm
                if let Ty::Enum { name: ename, .. } = &ty {
                    if let Some(en) = self.enums.get(ename) {
                        if en.variants.iter().any(|v| v.name == *name) {
                            return;
                        }
                    }
                }
                self.scopes
                    .last_mut()
                    .unwrap()
                    .insert(name.clone(), (ty, is_mut || *pm, pat.span));
            }
            PatternKind::Tuple(ps) => {
                for (i, p) in ps.iter().enumerate() {
                    let elem_ty = match &ty {
                        Ty::Tuple(ts) => ts.get(i).cloned().unwrap_or(Ty::Unknown),
                        _ => Ty::Unknown,
                    };
                    self.bind_pattern_ty(p, elem_ty, is_mut);
                }
            }
            PatternKind::Variant { enum_name, variant, fields } => {
                let inner_ty = match &ty {
                    Ty::Ref { inner, .. } => inner.as_ref(),
                    other => other,
                };
                let (en_opt, type_args) = match inner_ty {
                    Ty::Enum { name, args } => (self.enums.get(name).cloned(), args.clone()),
                    _ => (
                        enum_name.as_ref().and_then(|n| self.enums.get(n).cloned()),
                        vec![],
                    ),
                };
                if let Some(en) = en_opt {
                    let mut subst = BTreeMap::new();
                    for (gp, ga) in en.generics.iter().zip(type_args.iter()) {
                        subst.insert(gp.clone(), ga.clone());
                    }
                    if let Some(v) = en.variants.iter().find(|v| v.name == *variant) {
                        match fields {
                            VariantPatternFields::Unit => {}
                            VariantPatternFields::Tuple(ps) => {
                                for (i, p) in ps.iter().enumerate() {
                                    let fty = v
                                        .fields
                                        .get(i)
                                        .map(|(_, t)| t.substitute(&subst))
                                        .unwrap_or(Ty::Unknown);
                                    self.bind_pattern_ty(p, fty, is_mut);
                                }
                            }
                            VariantPatternFields::Struct(fs) => {
                                for (fname, p) in fs {
                                    let fty = v
                                        .fields
                                        .iter()
                                        .find(|(n, _)| n == fname)
                                        .map(|(_, t)| t.substitute(&subst))
                                        .unwrap_or(Ty::Unknown);
                                    self.bind_pattern_ty(p, fty, is_mut);
                                }
                            }
                        }
                    } else {
                        self.diags.push(
                            Diagnostic::error("E0205", format!("unknown variant `{variant}` on enum `{}`", en.name))
                                .with_label(pat.span, "variant not found"),
                        );
                    }
                }
            }
            PatternKind::Struct { name, fields, .. } => {
                if let Some(st) = self.structs.get(name).cloned() {
                    let type_args = match &ty {
                        Ty::Struct { args, .. } => args.clone(),
                        _ => vec![],
                    };
                    let mut subst = BTreeMap::new();
                    for (gp, ga) in st.generics.iter().zip(type_args.iter()) {
                        subst.insert(gp.clone(), ga.clone());
                    }
                    for (fname, p) in fields {
                        let fty = st
                            .fields
                            .iter()
                            .find(|(n, _)| n == fname)
                            .map(|(_, t)| t.substitute(&subst))
                            .unwrap_or(Ty::Unknown);
                        self.bind_pattern_ty(p, fty, is_mut);
                    }
                }
            }
            PatternKind::Or(ps) => {
                if let Some(first) = ps.first() {
                    self.bind_pattern_ty(first, ty, is_mut);
                }
            }
            _ => {}
        }
    }

    fn is_effect_handled_or_declared(&self, eff: &str) -> bool {
        if self.current_effects.contains(eff) {
            return true;
        }
        for hset in self.handled_effects.iter().rev() {
            if hset.contains(eff) {
                return true;
            }
        }
        false
    }

    fn check_expr(&mut self, expr: &Expr) -> Ty {
        let ty = self.check_expr_inner(expr);
        self.record_ty(expr.span, ty)
    }

    fn check_expr_inner(&mut self, expr: &Expr) -> Ty {
        match &expr.kind {
            ExprKind::Unit => Ty::Unit,
            ExprKind::Int(_) => Ty::i64(),
            ExprKind::Float(_) => Ty::f64(),
            ExprKind::Bool(_) => Ty::Bool,
            ExprKind::Char(_) => Ty::Char,
            ExprKind::Str(_) => Ty::Str,
            ExprKind::Ident(name) => {
                if let Some((ty, _, _)) = self.lookup_var(name) {
                    return ty.clone();
                }
                if let Some(sig) = self.fn_sigs.get(name) {
                    return Ty::Fn {
                        params: sig.params.iter().map(|(_, t)| t.clone()).collect(),
                        ret: Box::new(sig.ret.clone()),
                        effects: sig.effects.iter().cloned().collect(),
                    };
                }
                // Builtin module namespaces / types
                if matches!(
                    name.as_str(),
                    "Vec" | "Bytes" | "Map" | "HashMap" | "BinaryHeap" | "StringBuilder"
                        | "Arena" | "Chan" | "chan" | "str" | "math" | "sort" | "json"
                        | "hash" | "crypto" | "enc" | "fs" | "sys" | "time" | "mem" | "ui"
                        | "thread" | "Option" | "Result"
                ) || self.structs.contains_key(name)
                    || self.enums.contains_key(name)
                {
                    return Ty::Unknown;
                }
                self.diags.push(
                    Diagnostic::error("E0203", format!("undefined variable `{name}`"))
                        .with_label(expr.span, "not found in this scope"),
                );
                Ty::Error
            }
            ExprKind::Path { segments, type_args } => {
                if segments.len() == 2 {
                    let base = &segments[0];
                    let member = &segments[1];
                    if let Some(en) = self.enums.get(base).cloned() {
                        if en.variants.iter().any(|v| v.name == *member) {
                            let rargs: Vec<Ty> = type_args.iter().map(|t| self.resolve_type(t).0).collect();
                            return Ty::Enum {
                                name: base.clone(),
                                args: rargs,
                            };
                        } else {
                            self.diags.push(
                                Diagnostic::error("E0205", format!("unknown variant `{base}::{member}`"))
                                    .with_label(expr.span, "variant not found"),
                            );
                            return Ty::Error;
                        }
                    }
                    let qual = format!("{base}__{member}");
                    if let Some(sig) = self.fn_sigs.get(&qual) {
                        return Ty::Fn {
                            params: sig.params.iter().map(|(_, t)| t.clone()).collect(),
                            ret: Box::new(sig.ret.clone()),
                            effects: sig.effects.iter().cloned().collect(),
                        };
                    }
                }
                Ty::Unknown
            }
            ExprKind::Unary { op, expr: inner } => {
                let it = self.check_expr(inner);
                match op {
                    UnaryOp::Neg => it,
                    UnaryOp::Not => Ty::Bool,
                    UnaryOp::BitNot => it,
                    UnaryOp::Ref => Ty::Ref {
                        is_mut: false,
                        inner: Box::new(it),
                    },
                    UnaryOp::MutRef => Ty::Ref {
                        is_mut: true,
                        inner: Box::new(it),
                    },
                    UnaryOp::Deref => match it {
                        Ty::Ref { inner, .. } => *inner,
                        _ => it,
                    },
                }
            }
            ExprKind::Binary { op, lhs, rhs } => {
                let lt = self.check_expr(lhs);
                let rt = self.check_expr(rhs);
                if op.is_assign() {
                    if !self.types_compatible(&lt, &rt) {
                        self.diags.push(
                            Diagnostic::error(
                                "E0201",
                                format!("mismatched assignment types: cannot assign `{rt}` to `{lt}`"),
                            )
                            .with_label(rhs.span, format!("expected `{lt}`, found `{rt}`")),
                        );
                    }
                    return Ty::Unit;
                }
                // Strict: forbid implicit `f64 + i64` or `i64 + f64`!
                if (lt.is_float() && rt.is_int()) || (lt.is_int() && rt.is_float()) {
                    self.diags.push(
                        Diagnostic::error(
                            "E0204",
                            format!(
                                "cannot apply operator `{}` to `{lt}` and `{rt}` without explicit `as` cast",
                                op.symbol()
                            ),
                        )
                        .with_label(expr.span, "implicit int/float mixing is forbidden")
                        .with_help("use `as f64` or `as i64`"),
                    );
                    return Ty::Error;
                }
                match op {
                    BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge | BinOp::And | BinOp::Or => {
                        Ty::Bool
                    }
                    _ => lt,
                }
            }
            ExprKind::Cast { expr: inner, ty } => {
                self.check_expr(inner);
                self.resolve_type(ty).0
            }
            ExprKind::Try(inner) => {
                let it = self.check_expr(inner);
                match it {
                    Ty::Enum { name, args } if name == "Option" || name == "Result" => {
                        args.into_iter().next().unwrap_or(Ty::Unknown)
                    }
                    _ => it,
                }
            }
            ExprKind::Take(inner) => self.check_expr(inner),
            ExprKind::Call { callee, type_args, args } => {
                let arg_tys: Vec<Ty> = args.iter().map(|a| self.check_expr(a)).collect();
                let explicit_targs: Vec<Ty> = type_args.iter().map(|t| self.resolve_type(t).0).collect();

                // Enum tuple constructor call `Enum::Var(...)` or `Some(v)` / `Ok(v)` / `Err(e)`
                if let ExprKind::Path { segments, type_args: p_targs } = &callee.kind {
                    if segments.len() == 2 {
                        let base = &segments[0];
                        let var = &segments[1];
                        if let Some(en) = self.enums.get(base).cloned() {
                            if let Some(v) = en.variants.iter().find(|v| v.name == *var) {
                                if v.fields.len() != arg_tys.len() {
                                    self.diags.push(
                                        Diagnostic::error(
                                            "E0206",
                                            format!(
                                                "variant `{base}::{var}` expects {} argument(s), found {}",
                                                v.fields.len(),
                                                arg_tys.len()
                                            ),
                                        )
                                        .with_label(expr.span, "wrong number of arguments"),
                                    );
                                }
                                let rargs = if !p_targs.is_empty() {
                                    p_targs.iter().map(|t| self.resolve_type(t).0).collect()
                                } else if !explicit_targs.is_empty() {
                                    explicit_targs
                                } else {
                                    arg_tys
                                };
                                return Ty::Enum {
                                    name: base.clone(),
                                    args: rargs,
                                };
                            }
                        }
                    }
                }

                // Bare enum constructor `Some(x)`, `Ok(x)`, `Err(e)`
                if let ExprKind::Ident(cname) = &callee.kind {
                    if cname == "Some" {
                        return Ty::Enum {
                            name: "Option".into(),
                            args: vec![arg_tys.first().cloned().unwrap_or(Ty::Unknown)],
                        };
                    }
                    if cname == "Ok" {
                        return Ty::Enum {
                            name: "Result".into(),
                            args: vec![arg_tys.first().cloned().unwrap_or(Ty::Unknown), Ty::Unknown],
                        };
                    }
                    if cname == "Err" {
                        return Ty::Enum {
                            name: "Result".into(),
                            args: vec![Ty::Unknown, arg_tys.first().cloned().unwrap_or(Ty::Unknown)],
                        };
                    }
                    if let Some(sig) = self.fn_sigs.get(cname).cloned() {
                        // Arity check
                        if cname != "print" && cname != "println" && cname != "eprintln" && sig.params.len() != arg_tys.len() {
                            self.diags.push(
                                Diagnostic::error(
                                    "E0206",
                                    format!(
                                        "function `{cname}` expects {} argument(s), found {}",
                                        sig.params.len(),
                                        arg_tys.len()
                                    ),
                                )
                                .with_label(expr.span, "wrong number of arguments"),
                            );
                        }
                        // Effect check!
                        for eff in &sig.effects {
                            if !self.is_effect_handled_or_declared(eff) {
                                self.diags.push(
                                    Diagnostic::error(
                                        "E0401",
                                        format!("unhandled algebraic effect `{eff}` required by call to `{cname}`"),
                                    )
                                    .with_label(expr.span, format!("requires effect `{eff}`"))
                                    .with_help(format!("handle `{eff}` in a `handle {{ ... }} with {{ ... }}` block or add `with {eff}` to the function signature")),
                                );
                            }
                        }
                        if self.current_is_pure && !sig.is_pure && !sig.effects.is_empty() {
                            self.diags.push(
                                Diagnostic::error(
                                    "E0402",
                                    format!("pure function cannot call effectful function `{cname}`"),
                                )
                                .with_label(expr.span, "impure call inside `with pure` function"),
                            );
                        }
                        // Infer generic type substitution
                        let mut subst = BTreeMap::new();
                        for (i, gp) in sig.generics.iter().enumerate() {
                            if let Some(ta) = explicit_targs.get(i) {
                                subst.insert(gp.clone(), ta.clone());
                            }
                        }
                        for ((_, pty), aty) in sig.params.iter().zip(arg_tys.iter()) {
                            if let Ty::TypeParam(gp) = pty {
                                subst.entry(gp.clone()).or_insert_with(|| aty.clone());
                            } else {
                                let expected = pty.substitute(&subst);
                                if !self.types_compatible(&expected, aty) {
                                    self.diags.push(
                                        Diagnostic::error(
                                            "E0201",
                                            format!(
                                                "argument type mismatch in `{cname}`: expected `{expected}`, found `{aty}`"
                                            ),
                                        )
                                        .with_label(expr.span, format!("expected `{expected}`, found `{aty}`")),
                                    );
                                }
                            }
                        }
                        // Check trait bounds on generics!
                        for (gp, bounds) in &sig.generic_bounds {
                            if let Some(concrete) = subst.get(gp) {
                                let cname_ty = match concrete {
                                    Ty::Struct { name, .. } | Ty::Enum { name, .. } => Some(name.as_str()),
                                    _ => None,
                                };
                                for b in bounds {
                                    let is_builtin_ok = matches!(b.as_str(), "Ord" | "Eq" | "Hash" | "Copy" | "Display")
                                        && (concrete.is_numeric() || matches!(concrete, Ty::Bool | Ty::Char | Ty::Str));
                                    let has_impl = cname_ty
                                        .is_some_and(|tn| self.trait_impls.contains_key(&(b.clone(), tn.to_string())));
                                    if !is_builtin_ok && !has_impl && !matches!(concrete, Ty::TypeParam(_) | Ty::Unknown) {
                                        self.diags.push(
                                            Diagnostic::error(
                                                "E0212",
                                                format!("type `{concrete}` does not implement trait `{b}`"),
                                            )
                                            .with_label(expr.span, format!("required by bound `{gp}: {b}`")),
                                        );
                                    }
                                }
                            }
                        }
                        return sig.ret.substitute(&subst);
                    }
                }

                // Indirect closure / function-value call
                let cty = self.check_expr(callee);
                match cty {
                    Ty::Fn { ret, effects, .. } => {
                        for eff in effects {
                            if !self.is_effect_handled_or_declared(&eff) {
                                self.diags.push(
                                    Diagnostic::error("E0401", format!("unhandled effect `{eff}` in closure call"))
                                        .with_label(expr.span, format!("requires `{eff}`")),
                                );
                            }
                        }
                        *ret
                    }
                    _ => Ty::Unknown,
                }
            }
            ExprKind::MethodCall { receiver, method, args, .. } => {
                // Module-style calls: `math.sqrt(x)`, `fs.read_text(p)`, `sys.exec(c)`, `str.len(s)`, etc.
                if let ExprKind::Ident(ns) = &receiver.kind {
                    if self.lookup_var(ns).is_none() {
                        let arg_tys: Vec<Ty> = args.iter().map(|a| self.check_expr(a)).collect();
                        // Check `with pure` capability enforcement on IO/OS modules!
                        if self.current_is_pure && matches!(ns.as_str(), "fs" | "sys" | "net") {
                            self.diags.push(
                                Diagnostic::error(
                                    "E0402",
                                    format!("capability violation: `with pure` function cannot call `{ns}.{method}`"),
                                )
                                .with_label(expr.span, format!("`{ns}.{method}` performs external side effects"))
                                .with_help(format!("remove `with pure` or declare capability `with {ns}.{method}`")),
                            );
                        }
                        return self.check_namespace_call(ns, method, &arg_tys, expr.span);
                    }
                }

                let rty = self.check_expr(receiver);
                let _arg_tys: Vec<Ty> = args.iter().map(|a| self.check_expr(a)).collect();
                let base_ty = match &rty {
                    Ty::Ref { inner, .. } => inner.as_ref(),
                    other => other,
                };
                match base_ty {
                    Ty::Vec(elem) => match method.as_str() {
                        "len" | "capacity" => Ty::i64(),
                        "is_empty" => Ty::Bool,
                        "push" | "clear" | "set" | "sort" | "reverse" => Ty::Unit,
                        "pop" | "get" => (**elem).clone(),
                        _ => Ty::Unknown,
                    },
                    Ty::Bytes => match method.as_str() {
                        "len" | "get" => Ty::i64(),
                        "push" | "clear" | "append" | "set" => Ty::Unit,
                        "to_str" => Ty::OwnedStr,
                        "slice" => Ty::Bytes,
                        _ => Ty::Unknown,
                    },
                    Ty::Map(_, v) => match method.as_str() {
                        "len" => Ty::i64(),
                        "insert" | "remove" | "clear" => Ty::Unit,
                        "contains" => Ty::Bool,
                        "get" => (**v).clone(),
                        _ => Ty::Unknown,
                    },
                    Ty::BinaryHeap(elem) => match method.as_str() {
                        "len" => Ty::i64(),
                        "push" => Ty::Unit,
                        "pop" | "peek" => (**elem).clone(),
                        _ => Ty::Unknown,
                    },
                    Ty::StringBuilder => match method.as_str() {
                        "len" => Ty::i64(),
                        "push_str" | "push_byte" | "push_i64" | "push_f64" | "clear" => Ty::Unit,
                        "finish" | "to_str" => Ty::OwnedStr,
                        _ => Ty::Unknown,
                    },
                    Ty::JsonDoc => match method.as_str() {
                        "is_valid" => Ty::Bool,
                        "len" | "get_i64" | "at_get_i64" => Ty::i64(),
                        "get_str" | "at_get_str" => Ty::Str,
                        _ => Ty::Unknown,
                    },
                    Ty::Chan(elem) => match method.as_str() {
                        "send" | "close" => Ty::Unit,
                        "recv" => (**elem).clone(),
                        "len" => Ty::i64(),
                        _ => Ty::Unknown,
                    },
                    Ty::JoinHandle(ret) => match method.as_str() {
                        "join" => (**ret).clone(),
                        _ => Ty::Unknown,
                    },
                    Ty::Slice { .. } | Ty::Array { .. } => match method.as_str() {
                        "len" => Ty::i64(),
                        "is_empty" => Ty::Bool,
                        _ => Ty::Unknown,
                    },
                    Ty::Str | Ty::OwnedStr => match method.as_str() {
                        "len" | "byte_at" | "to_i64" => Ty::i64(),
                        "to_f64" => Ty::f64(),
                        "is_empty" | "eq" | "starts_with" | "ends_with" | "contains" => Ty::Bool,
                        "slice" | "concat" | "trim" => Ty::OwnedStr,
                        _ => Ty::Unknown,
                    },
                    Ty::Struct { name, args: targs } | Ty::Enum { name, args: targs } => {
                        if let Some(sig) = self.method_sigs.get(&(name.clone(), method.clone())).cloned() {
                            let mut subst = BTreeMap::new();
                            let generics = self
                                .structs
                                .get(name)
                                .map(|s| s.generics.clone())
                                .or_else(|| self.enums.get(name).map(|e| e.generics.clone()))
                                .unwrap_or_default();
                            for (g, a) in generics.iter().zip(targs.iter()) {
                                subst.insert(g.clone(), a.clone());
                            }
                            return sig.ret.substitute(&subst);
                        }
                        self.diags.push(
                            Diagnostic::error("E0207", format!("no method `{method}` found on `{name}`"))
                                .with_label(expr.span, "unknown method"),
                        );
                        Ty::Error
                    }
                    _ => Ty::Unknown,
                }
            }
            ExprKind::Field { receiver, field } => {
                let rty = self.check_expr(receiver);
                let base_ty = match &rty {
                    Ty::Ref { inner, .. } => inner.as_ref(),
                    other => other,
                };
                if let Ty::Struct { name, args } = base_ty {
                    if let Some(st) = self.structs.get(name) {
                        let mut subst = BTreeMap::new();
                        for (g, a) in st.generics.iter().zip(args.iter()) {
                            subst.insert(g.clone(), a.clone());
                        }
                        if let Some((_, fty)) = st.fields.iter().find(|(n, _)| n == field) {
                            return fty.substitute(&subst);
                        }
                        self.diags.push(
                            Diagnostic::error("E0208", format!("no field `{field}` on struct `{name}`"))
                                .with_label(expr.span, "unknown struct field"),
                        );
                        return Ty::Error;
                    }
                }
                Ty::Unknown
            }
            ExprKind::TupleIndex { receiver, index } => {
                let rty = self.check_expr(receiver);
                match rty {
                    Ty::Tuple(ts) => ts.get(*index).cloned().unwrap_or(Ty::Error),
                    _ => Ty::Unknown,
                }
            }
            ExprKind::Index { receiver, index } => {
                let rty = self.check_expr(receiver);
                let _ity = self.check_expr(index);
                let base = match rty {
                    Ty::Ref { inner, .. } => *inner,
                    other => other,
                };
                match base {
                    Ty::Vec(elem) => *elem,
                    Ty::Bytes => Ty::i64(),
                    Ty::Array { elem, .. } | Ty::Slice { inner: elem, .. } => *elem,
                    Ty::Map(_, v) => *v,
                    Ty::Str | Ty::OwnedStr => Ty::Int(IntKind::U8),
                    _ => Ty::Unknown,
                }
            }
            ExprKind::Slice { receiver, lo, hi } => {
                let rty = self.check_expr(receiver);
                if let Some(l) = lo {
                    self.check_expr(l);
                }
                if let Some(h) = hi {
                    self.check_expr(h);
                }
                match rty {
                    Ty::Vec(e) | Ty::Array { elem: e, .. } | Ty::Slice { inner: e, .. } => Ty::Slice {
                        is_mut: false,
                        inner: e,
                    },
                    _ => Ty::Unknown,
                }
            }
            ExprKind::StructLit { name, type_args, fields } => {
                // Support enum struct-variant literals: `Shape::Rect { w: 3.5, h: 4.0 }`
                if let Some((ename, vname)) = name.split_once("::") {
                    let rargs: Vec<Ty> = type_args.iter().map(|t| self.resolve_type(t).0).collect();
                    for (_, v) in fields {
                        self.check_expr(v);
                    }
                    if let Some(en) = self.enums.get(ename) {
                        if en.variants.iter().any(|v| v.name == vname) {
                            return Ty::Enum {
                                name: ename.to_string(),
                                args: rargs,
                            };
                        }
                    }
                    self.diags.push(
                        Diagnostic::error("E0205", format!("unknown enum variant `{name}`"))
                            .with_label(expr.span, "variant not found"),
                    );
                    return Ty::Error;
                }
                let mut rargs: Vec<Ty> = type_args.iter().map(|t| self.resolve_type(t).0).collect();
                let fvals: Vec<(String, Ty, Span)> = fields
                    .iter()
                    .map(|(k, v)| (k.clone(), self.check_expr(v), v.span))
                    .collect();
                if let Some(st) = self.structs.get(name).cloned() {
                    let mut subst = BTreeMap::new();
                    for (g, a) in st.generics.iter().zip(rargs.iter()) {
                        subst.insert(g.clone(), a.clone());
                    }
                    // Infer generic args from fields if omitted
                    for (fname, fty, fsp) in &fvals {
                        if let Some((_, expected_raw)) = st.fields.iter().find(|(n, _)| n == fname) {
                            if let Ty::TypeParam(gp) = expected_raw {
                                subst.entry(gp.clone()).or_insert_with(|| fty.clone());
                            } else {
                                let expected = expected_raw.substitute(&subst);
                                if !self.types_compatible(&expected, fty) {
                                    self.diags.push(
                                        Diagnostic::error(
                                            "E0201",
                                            format!("field `{fname}` of `{name}` expects `{expected}`, found `{fty}`"),
                                        )
                                        .with_label(*fsp, format!("expected `{expected}`")),
                                    );
                                }
                            }
                        } else {
                            self.diags.push(
                                Diagnostic::error("E0208", format!("unknown field `{fname}` in struct `{name}`"))
                                    .with_label(*fsp, "no such field"),
                            );
                        }
                    }
                    if rargs.is_empty() && !st.generics.is_empty() {
                        rargs = st
                            .generics
                            .iter()
                            .map(|g| subst.get(g).cloned().unwrap_or(Ty::Unknown))
                            .collect();
                    }
                    Ty::Struct {
                        name: name.clone(),
                        args: rargs,
                    }
                } else {
                    self.diags.push(
                        Diagnostic::error("E0209", format!("unknown struct `{name}`"))
                            .with_label(expr.span, "struct not found"),
                    );
                    Ty::Error
                }
            }
            ExprKind::Tuple(es) => Ty::Tuple(es.iter().map(|e| self.check_expr(e)).collect()),
            ExprKind::Array(es) => {
                let mut elem = Ty::Unknown;
                for e in es {
                    let t = self.check_expr(e);
                    if elem == Ty::Unknown {
                        elem = t;
                    }
                }
                Ty::Array {
                    elem: Box::new(elem),
                    len: es.len(),
                }
            }
            ExprKind::ArrayRepeat { val, count } => {
                let elem = self.check_expr(val);
                Ty::Array {
                    elem: Box::new(elem),
                    len: *count,
                }
            }
            ExprKind::Block(b) => self.check_block(b),
            ExprKind::If { cond, then_br, else_br } => {
                let cty = self.check_expr(cond);
                if cty != Ty::Bool && cty != Ty::Unknown && cty != Ty::Error {
                    self.diags.push(
                        Diagnostic::error("E0202", format!("`if` condition must be `bool`, found `{cty}`"))
                            .with_label(cond.span, "expected `bool`"),
                    );
                }
                let t1 = self.check_block(then_br);
                if let Some(eb) = else_br {
                    let t2 = self.check_expr(eb);
                    if t1 == Ty::Never {
                        t2
                    } else if t2 == Ty::Never {
                        t1
                    } else {
                        t1
                    }
                } else {
                    Ty::Unit
                }
            }
            ExprKind::While { cond, invariant, body } => {
                let cty = self.check_expr(cond);
                if cty != Ty::Bool && cty != Ty::Unknown && cty != Ty::Error {
                    self.diags.push(
                        Diagnostic::error("E0202", format!("`while` condition must be `bool`, found `{cty}`"))
                            .with_label(cond.span, "expected `bool`"),
                    );
                }
                if let Some(inv) = invariant {
                    self.check_expr(inv);
                }
                self.check_block(body);
                Ty::Unit
            }
            ExprKind::Loop { body } => {
                self.check_block(body);
                Ty::Unit
            }
            ExprKind::For { var, start, end, invariant, body, .. } => {
                self.check_expr(start);
                self.check_expr(end);
                self.push_scope();
                self.scopes
                    .last_mut()
                    .unwrap()
                    .insert(var.clone(), (Ty::i64(), false, expr.span));
                if let Some(inv) = invariant {
                    self.check_expr(inv);
                }
                self.check_block(body);
                self.pop_scope();
                Ty::Unit
            }
            ExprKind::Match { scrutinee, arms } => {
                let sty = self.check_expr(scrutinee);
                check_match_exhaustiveness(&sty, arms, expr.span, &self.enums, self.diags);
                let mut res_ty = Ty::Unknown;
                for arm in arms {
                    self.push_scope();
                    self.bind_pattern_ty(&arm.pat, sty.clone(), false);
                    if let Some(g) = &arm.guard {
                        self.check_expr(g);
                    }
                    let aty = self.check_expr(&arm.body);
                    if res_ty == Ty::Unknown && aty != Ty::Never {
                        res_ty = aty;
                    }
                    self.pop_scope();
                }
                res_ty
            }
            ExprKind::Closure { params, ret, body } => {
                self.push_scope();
                let mut ptys = Vec::new();
                for (pname, pty) in params {
                    let t = pty
                        .as_ref()
                        .map(|x| self.resolve_type(x).0)
                        .unwrap_or(Ty::i64());
                    self.scopes
                        .last_mut()
                        .unwrap()
                        .insert(pname.clone(), (t.clone(), false, expr.span));
                    ptys.push(t);
                }
                let bty = self.check_expr(body);
                self.pop_scope();
                let rty = ret
                    .as_ref()
                    .map(|x| self.resolve_type(x).0)
                    .unwrap_or(bty);
                Ty::Fn {
                    params: ptys,
                    ret: Box::new(rty),
                    effects: vec![],
                }
            }
            ExprKind::Return(val) => {
                if let Some(v) = val {
                    let vt = self.check_expr(v);
                    if !self.types_compatible(&self.current_ret, &vt) {
                        self.diags.push(
                            Diagnostic::error(
                                "E0201",
                                format!("mismatched `return` type: expected `{}`, found `{vt}`", self.current_ret),
                            )
                            .with_label(v.span, format!("expected `{}`", self.current_ret)),
                        );
                    }
                }
                Ty::Never
            }
            ExprKind::Break(val) => {
                if let Some(v) = val {
                    self.check_expr(v);
                }
                Ty::Never
            }
            ExprKind::Continue => Ty::Never,
            ExprKind::Become(c) => {
                self.check_expr(c);
                Ty::Never
            }
            ExprKind::Perform { effect, op, args } => {
                let arg_tys: Vec<Ty> = args.iter().map(|a| self.check_expr(a)).collect();
                if !self.is_effect_handled_or_declared(effect) {
                    self.diags.push(
                        Diagnostic::error(
                            "E0401",
                            format!("unhandled algebraic effect `{effect}.{op}`"),
                        )
                        .with_label(expr.span, format!("effect `{effect}` is neither handled nor declared"))
                        .with_help(format!("wrap in `handle {{ ... }} with {{ {effect}.{op}(...) => ... }}` or add `with {effect}`")),
                    );
                }
                if self.current_is_pure && !self.handled_effects.iter().any(|s| s.contains(effect)) {
                    self.diags.push(
                        Diagnostic::error(
                            "E0402",
                            format!("pure function cannot perform unhandled effect `{effect}.{op}`"),
                        )
                        .with_label(expr.span, "effect performed inside `with pure` function"),
                    );
                }
                if let Some(ef) = self.effects.get(effect).cloned() {
                    if let Some(op_info) = ef.ops.iter().find(|o| o.name == *op) {
                        if op_info.params.len() != arg_tys.len() {
                            self.diags.push(
                                Diagnostic::error(
                                    "E0206",
                                    format!(
                                        "effect op `{effect}.{op}` expects {} argument(s), found {}",
                                        op_info.params.len(),
                                        arg_tys.len()
                                    ),
                                )
                                .with_label(expr.span, "argument count mismatch"),
                            );
                        }
                        return op_info.ret.clone();
                    } else {
                        self.diags.push(
                            Diagnostic::error("E0403", format!("unknown operation `{op}` on effect `{effect}`"))
                                .with_label(expr.span, "operation not declared in effect"),
                        );
                    }
                } else {
                    self.diags.push(
                        Diagnostic::error("E0404", format!("unknown algebraic effect `{effect}`"))
                            .with_label(expr.span, "effect not declared"),
                    );
                }
                Ty::Unknown
            }
            ExprKind::Handle { body, arms } => {
                let mut hset = BTreeSet::new();
                for arm in arms {
                    hset.insert(arm.effect.clone());
                }
                self.handled_effects.push(hset);
                let body_ty = self.check_block(body);
                self.handled_effects.pop();

                for arm in arms {
                    let op_info = self
                        .effects
                        .get(&arm.effect)
                        .and_then(|ef| ef.ops.iter().find(|o| o.name == arm.op))
                        .cloned();
                    self.push_scope();
                    let prev_res = self.current_resume_ty.take();
                    if let Some(oi) = op_info {
                        self.current_resume_ty = Some(oi.ret.clone());
                        for (i, pname) in arm.params.iter().enumerate() {
                            let pty = oi.params.get(i).map(|(_, t)| t.clone()).unwrap_or(Ty::Unknown);
                            self.scopes
                                .last_mut()
                                .unwrap()
                                .insert(pname.clone(), (pty, false, arm.span));
                        }
                    } else {
                        self.current_resume_ty = Some(Ty::Unknown);
                        for pname in &arm.params {
                            self.scopes
                                .last_mut()
                                .unwrap()
                                .insert(pname.clone(), (Ty::Unknown, false, arm.span));
                        }
                    }
                    self.check_expr(&arm.body);
                    self.current_resume_ty = prev_res;
                    self.pop_scope();
                }
                body_ty
            }
            ExprKind::Resume(val) => {
                let vty = self.check_expr(val);
                if let Some(expected) = &self.current_resume_ty {
                    if !self.types_compatible(expected, &vty) {
                        self.diags.push(
                            Diagnostic::error(
                                "E0405",
                                format!("`resume` expects `{expected}`, found `{vty}`"),
                            )
                            .with_label(val.span, format!("expected `{expected}`")),
                        );
                    }
                } else {
                    self.diags.push(
                        Diagnostic::error("E0406", "`resume(...)` can only be called inside a `handle` arm")
                            .with_label(expr.span, "not inside an effect handler"),
                    );
                }
                Ty::Unknown
            }
            ExprKind::Spawn(body) => {
                let bty = self.check_block(body);
                Ty::JoinHandle(Box::new(bty))
            }
            ExprKind::ParallelFor { start, end, var, body } => {
                self.check_expr(start);
                self.check_expr(end);
                self.push_scope();
                self.scopes
                    .last_mut()
                    .unwrap()
                    .insert(var.clone(), (Ty::i64(), false, expr.span));
                self.check_block(body);
                self.pop_scope();
                Ty::Unit
            }
        }
    }

    fn check_namespace_call(&mut self, ns: &str, method: &str, _args: &[Ty], _span: Span) -> Ty {
        match ns {
            "Vec" => Ty::Vec(Box::new(Ty::Unknown)),
            "Bytes" => Ty::Bytes,
            "Map" | "HashMap" => Ty::Map(Box::new(Ty::i64()), Box::new(Ty::i64())),
            "BinaryHeap" => Ty::BinaryHeap(Box::new(Ty::i64())),
            "StringBuilder" => Ty::StringBuilder,
            "Arena" => Ty::Arena,
            "Chan" | "chan" => Ty::Chan(Box::new(Ty::i64())),
            "math" => match method {
                "sqrt" | "sin" | "cos" | "abs" | "floor" | "ceil" | "exp" | "log" | "pow" | "min" | "max" | "hypot" => Ty::f64(),
                "abs_i64" | "min_i64" | "max_i64" => Ty::i64(),
                _ => Ty::f64(),
            },
            "str" => match method {
                "len" | "byte_at" | "to_i64" => Ty::i64(),
                "to_f64" => Ty::f64(),
                "eq" | "starts_with" | "ends_with" | "contains" => Ty::Bool,
                "slice" | "concat" | "from_i64" | "from_f64" | "trim" => Ty::OwnedStr,
                _ => Ty::Unknown,
            },
            "sort" => match method {
                "asc" => Ty::Unit,
                "is_sorted" => Ty::Bool,
                "binary_search" => Ty::i64(),
                _ => Ty::Unit,
            },
            "json" => match method {
                "parse" => Ty::JsonDoc,
                _ => Ty::Unknown,
            },
            "hash" => match method {
                "crc32c" | "crc32c_bytes" | "fnv1a" => Ty::i64(),
                _ => Ty::i64(),
            },
            "crypto" => match method {
                "sha256" | "sha256_bytes" => Ty::OwnedStr,
                _ => Ty::OwnedStr,
            },
            "enc" => match method {
                "base64_encode" | "base64_decode" => Ty::OwnedStr,
                _ => Ty::OwnedStr,
            },
            "fs" => match method {
                "read_text" => Ty::OwnedStr,
                "read_bytes" => Ty::Bytes,
                "write_text" | "write_bytes" | "exists" => Ty::Bool,
                _ => Ty::i64(),
            },
            "sys" => match method {
                "argc" | "exec" | "exit" | "cpu_count" => Ty::i64(),
                "arg" => Ty::Str,
                _ => Ty::i64(),
            },
            "time" => Ty::i64(),
            "mem" => match method {
                "load" | "load8" | "load32" => Ty::i64(),
                "store" | "store8" | "store32" => Ty::Unit,
                _ => Ty::i64(),
            },
            "ui" => Ty::i64(),
            _ => {
                // Qualified module call `mod_alias.func(...)`
                let qual = format!("{ns}__{method}");
                if let Some(sig) = self.fn_sigs.get(&qual) {
                    return sig.ret.clone();
                }
                if let Some(sig) = self.method_sigs.get(&(ns.to_string(), method.to_string())) {
                    return sig.ret.clone();
                }
                Ty::Unknown
            }
        }
    }
}

fn format_fn_sig(sig: &FnSig) -> String {
    let ps: Vec<String> = sig.params.iter().map(|(n, t)| format!("{n}: {t}")).collect();
    let mut s = format!("fn({}) -> {}", ps.join(", "), sig.ret);
    if sig.is_pure {
        s.push_str(" with pure");
    } else if !sig.effects.is_empty() {
        let es: Vec<&str> = sig.effects.iter().map(|e| e.as_str()).collect();
        s.push_str(&format!(" with {}", es.join(", ")));
    }
    s
}
