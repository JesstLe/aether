use std::collections::{BTreeMap, BTreeSet};

use aether_diag::Span;
use aether_syntax::*;
use aether_types::{CheckedProgram, ConstVal, Ty};
use aether_verify::VerificationReport;

use crate::ir::*;

/// Lowers a typed, verified Aether program into clean SSA IR with:
/// - Unboxed stack-allocated structs, enums, tuples, fixed arrays (ZERO heap alloc!)
/// - Evidence-Passing lowering for Executable Algebraic Effects (`effect`/`perform`/`handle`/`resume`)
/// - Deterministic RAII drop insertion on scope exit, early `return`, `break`, and effect aborts!
/// - Static proof propagation (`bounds_elided`, `div0_elided`, `overflow_elided`, `exact_div_elided`)
pub fn lower_to_ssa(checked: &CheckedProgram, verify: &VerificationReport) -> SsaModule {
    let mut mod_ctx = ModuleLowerer {
        checked,
        verify,
        strings: Vec::new(),
        str_map: BTreeMap::new(),
        globals: Vec::new(),
        structs: BTreeMap::new(),
        enums: BTreeMap::new(),
        effect_ids: BTreeMap::new(),
        functions: Vec::new(),
        extra_functions: Vec::new(),
        tests: Vec::new(),
        closure_counter: 0,
        handler_counter: 0,
        raii_drops: 0,
    };

    mod_ctx.build_layouts();
    mod_ctx.lower_all();

    let mut all_fns = mod_ctx.extra_functions;
    all_fns.extend(mod_ctx.functions);

    let mut stats = OptStats::default();
    stats.bounds_elided = verify.bounds_elided.len();
    stats.div0_elided = verify.div0_elided.len();
    stats.overflow_elided = verify.overflow_elided.len();
    stats.exact_div_elided = verify.exact_div_elided.len();
    stats.raii_drops_inserted = mod_ctx.raii_drops;

    SsaModule {
        strings: mod_ctx.strings,
        globals: mod_ctx.globals,
        structs: mod_ctx.structs,
        enums: mod_ctx.enums,
        effect_ids: mod_ctx.effect_ids,
        functions: all_fns,
        tests: mod_ctx.tests,
        stats,
    }
}

pub fn ty_to_ssa(ty: &Ty) -> SsaTy {
    match ty {
        Ty::Unit | Ty::Never => SsaTy::Void,
        Ty::Float(_) => SsaTy::F64,
        Ty::Bool => SsaTy::Bool,
        Ty::Int(_) | Ty::Char => SsaTy::I64,
        Ty::Str
        | Ty::OwnedStr
        | Ty::Ptr
        | Ty::Ref { .. }
        | Ty::Slice { .. }
        | Ty::Array { .. }
        | Ty::Tuple(_)
        | Ty::Struct { .. }
        | Ty::Enum { .. }
        | Ty::Vec(_)
        | Ty::Bytes
        | Ty::Map(_, _)
        | Ty::BinaryHeap(_)
        | Ty::JsonDoc
        | Ty::StringBuilder
        | Ty::Arena
        | Ty::Chan(_)
        | Ty::JoinHandle(_)
        | Ty::Fn { .. } => SsaTy::Ptr,
        Ty::TypeParam(_) | Ty::Unknown | Ty::Error => SsaTy::I64,
    }
}

fn ty_to_drop_kind(ty: &Ty) -> Option<DropKind> {
    match ty {
        Ty::Vec(_) => Some(DropKind::Vec),
        Ty::Bytes => Some(DropKind::Bytes),
        Ty::Map(_, _) => Some(DropKind::Map),
        Ty::BinaryHeap(_) => Some(DropKind::BinaryHeap),
        Ty::JsonDoc => Some(DropKind::JsonDoc),
        Ty::StringBuilder => Some(DropKind::StringBuilder),
        Ty::Arena => Some(DropKind::Arena),
        Ty::OwnedStr => Some(DropKind::OwnedStr),
        Ty::Chan(_) => Some(DropKind::Chan),
        _ => None,
    }
}

struct ModuleLowerer<'a> {
    checked: &'a CheckedProgram,
    verify: &'a VerificationReport,
    strings: Vec<String>,
    str_map: BTreeMap<String, u32>,
    globals: Vec<GlobalVar>,
    structs: BTreeMap<String, StructLayout>,
    enums: BTreeMap<String, EnumLayout>,
    effect_ids: BTreeMap<(String, String), (u32, u32)>,
    functions: Vec<SsaFunction>,
    extra_functions: Vec<SsaFunction>,
    tests: Vec<(String, String)>,
    closure_counter: u32,
    handler_counter: u32,
    raii_drops: usize,
}

impl<'a> ModuleLowerer<'a> {
    fn intern_str(&mut self, s: &str) -> u32 {
        if let Some(&id) = self.str_map.get(s) {
            return id;
        }
        let id = self.strings.len() as u32;
        self.strings.push(s.to_string());
        self.str_map.insert(s.to_string(), id);
        id
    }

    fn build_layouts(&mut self) {
        // Assign deterministic (effect_id, op_id) pairs
        for (ei, (ename, einfo)) in self.checked.effects.iter().enumerate() {
            for (oi, op) in einfo.ops.iter().enumerate() {
                self.effect_ids
                    .insert((ename.clone(), op.name.clone()), (ei as u32 + 1, oi as u32 + 1));
            }
        }
        // Build flat 8-byte-aligned unboxed struct layouts
        for (sname, sinfo) in &self.checked.structs {
            let mut fields = Vec::new();
            let mut off = 0u32;
            for (fname, fty) in &sinfo.fields {
                fields.push((fname.clone(), off, ty_to_ssa(fty)));
                off += 8;
            }
            self.structs.insert(
                sname.clone(),
                StructLayout {
                    name: sname.clone(),
                    size_bytes: off.max(8),
                    fields,
                },
            );
        }
        // Build flat tagged-union enum layouts: offset 0 = tag (i64), offset 8+ = payload fields
        for (ename, einfo) in &self.checked.enums {
            let mut max_sz = 8u32;
            let mut variants = Vec::new();
            for v in &einfo.variants {
                let mut vfields = Vec::new();
                let mut off = 8u32;
                for (fnm, fty) in &v.fields {
                    vfields.push((fnm.clone(), off, ty_to_ssa(fty)));
                    off += 8;
                }
                max_sz = max_sz.max(off);
                variants.push((v.name.clone(), v.tag, vfields));
            }
            self.enums.insert(
                ename.clone(),
                EnumLayout {
                    name: ename.clone(),
                    size_bytes: max_sz,
                    variants,
                },
            );
        }
    }

    fn lower_all(&mut self) {
        // Globals
        for item in &self.checked.program.items {
            if let ItemKind::Static(st) = &item.kind {
                let ty = self
                    .checked
                    .expr_types
                    .get(&(st.value.span.file_id, st.value.span.start, st.value.span.end))
                    .map(ty_to_ssa)
                    .unwrap_or(SsaTy::I64);
                let (init_i64, init_f64, init_str) = match &st.value.kind {
                    ExprKind::Int(v) => (*v, 0.0, None),
                    ExprKind::Float(v) => (0, *v, None),
                    ExprKind::Bool(b) => (if *b { 1 } else { 0 }, 0.0, None),
                    ExprKind::Str(s) => (0, 0.0, Some(self.intern_str(s))),
                    _ => (0, 0.0, None),
                };
                self.globals.push(GlobalVar {
                    name: st.name.clone(),
                    ty,
                    init_i64,
                    init_f64,
                    init_str,
                });
            }
        }

        // Functions, impl methods, and inline `test` blocks
        let items = self.checked.program.items.clone();
        for item in &items {
            match &item.kind {
                ItemKind::Fn(f) => {
                    let ssa_fn = self.lower_fn(&f.name, f, None, f.is_pub);
                    self.functions.push(ssa_fn);
                }
                ItemKind::Impl(im) => {
                    for m in &im.methods {
                        let full_name = format!("{}__{}", im.target_name, m.name);
                        let ssa_fn = self.lower_fn(&full_name, m, Some(&im.target_name), m.is_pub);
                        self.functions.push(ssa_fn);
                    }
                }
                ItemKind::Test(t) => {
                    let tfn_name = format!("__test_{}", self.tests.len());
                    self.tests.push((t.name.clone(), tfn_name.clone()));
                    let synthetic = FnDecl {
                        name: tfn_name.clone(),
                        is_pub: false,
                        generics: vec![],
                        params: vec![],
                        ret: TypeExpr {
                            kind: TypeKind::Named {
                                name: "i64".into(),
                                args: vec![],
                            },
                            span: t.span,
                        },
                        effects: vec![],
                        is_pure: false,
                        requires: vec![],
                        ensures: vec![],
                        body: t.body.clone(),
                        span: t.span,
                    };
                    let ssa_fn = self.lower_fn(&tfn_name, &synthetic, None, false);
                    self.functions.push(ssa_fn);
                }
                _ => {}
            }
        }
    }

    fn lower_fn(
        &mut self,
        fn_name: &str,
        f: &FnDecl,
        self_type_name: Option<&str>,
        is_pub: bool,
    ) -> SsaFunction {
        let sig = self.checked.fn_sigs.get(fn_name).cloned();
        let params_typed: Vec<(String, Ty)> = if let Some(s) = &sig {
            s.params.clone()
        } else {
            f.params
                .iter()
                .map(|p| {
                    let ty = match p.self_kind {
                        SelfKind::None => Ty::i64(),
                        SelfKind::Value => Ty::Struct {
                            name: self_type_name.unwrap_or("").into(),
                            args: vec![],
                        },
                        SelfKind::Ref => Ty::Ref {
                            is_mut: false,
                            inner: Box::new(Ty::Struct {
                                name: self_type_name.unwrap_or("").into(),
                                args: vec![],
                            }),
                        },
                        SelfKind::MutRef => Ty::Ref {
                            is_mut: true,
                            inner: Box::new(Ty::Struct {
                                name: self_type_name.unwrap_or("").into(),
                                args: vec![],
                            }),
                        },
                    };
                    (p.name.clone(), ty)
                })
                .collect()
        };
        let ret_ty_ast = sig.as_ref().map(|s| s.ret.clone()).unwrap_or(Ty::Unit);
        let ret_ty = if fn_name.starts_with("__test_") {
            SsaTy::I64
        } else {
            ty_to_ssa(&ret_ty_ast)
        };
        let ssa_params: Vec<(String, SsaTy)> = params_typed
            .iter()
            .map(|(n, t)| (n.clone(), ty_to_ssa(t)))
            .collect();

        let mut fl = FnLowerer {
            mod_ctx: self,
            fn_name: fn_name.to_string(),
            ret_ty,
            slots: Vec::new(),
            blocks: Vec::new(),
            cur_bb: BlockId(0),
            next_val: 0,
            scopes: vec![BTreeMap::new()],
            raii_stack: Vec::new(),
            loop_stack: Vec::new(),
            capture_env: None,
            is_handler_fn: false,
            handler_is_abortive: false,
            active_effect_frames: 0,
        };

        let entry = fl.new_block("entry");
        fl.cur_bb = entry;

        // Allocate parameter slots (params arrive as Val(0..N))
        for (i, ((pname, pty), (_, sty))) in params_typed.iter().zip(ssa_params.iter()).enumerate() {
            let pval = Val(i as u32);
            fl.next_val = (i + 1) as u32;
            let slot = fl.alloc_slot(pname, *sty, 8);
            fl.emit_void(InstKind::StoreSlot { slot, val: pval });
            fl.bind_var(pname, slot, pty.clone(), *sty);
        }

        let body_val = fl.lower_block(&f.body, true);

        if !fl.is_terminated() {
            if fn_name.starts_with("__test_") {
                fl.emit_drops_from(0, None);
                let z = fl.emit(SsaTy::I64, InstKind::ConstInt(0));
                fl.terminate(Terminator::Return(Some(z)));
            } else if ret_ty == SsaTy::Void {
                fl.emit_drops_from(0, None);
                fl.terminate(Terminator::Return(None));
            } else {
                let rv = body_val.unwrap_or_else(|| fl.zero_val(ret_ty));
                fl.emit_drops_from(0, Some(rv));
                fl.terminate(Terminator::Return(Some(rv)));
            }
        }

        SsaFunction {
            name: fn_name.to_string(),
            params: ssa_params,
            ret_ty,
            is_pub,
            is_exported: is_pub || fn_name == "main",
            slots: fl.slots,
            blocks: fl.blocks,
            next_val: fl.next_val,
        }
    }
}

#[derive(Debug, Clone)]
struct LocalBinding {
    slot: Slot,
    ast_ty: Ty,
    ssa_ty: SsaTy,
    /// If non-None, this variable is an unboxed stack aggregate whose address is `AddrOfSlot(data_slot)`
    #[allow(dead_code)]
    is_aggregate_slot: bool,
    /// If inside a closure/handler, byte offset inside `__env` pointer
    captured_offset: Option<i32>,
}

struct LoopTargets {
    continue_bb: BlockId,
    break_bb: BlockId,
    raii_mark: usize,
}

struct FnLowerer<'a, 'b> {
    mod_ctx: &'a mut ModuleLowerer<'b>,
    #[allow(dead_code)]
    fn_name: String,
    ret_ty: SsaTy,
    slots: Vec<SlotInfo>,
    blocks: Vec<BasicBlock>,
    cur_bb: BlockId,
    next_val: u32,
    scopes: Vec<BTreeMap<String, LocalBinding>>,
    /// Deterministic LIFO RAII drop stack: (slot, drop_kind, moved_flag)
    raii_stack: Vec<(Slot, DropKind, bool)>,
    loop_stack: Vec<LoopTargets>,
    capture_env: Option<Val>,
    is_handler_fn: bool,
    #[allow(dead_code)]
    handler_is_abortive: bool,
    active_effect_frames: u32,
}

impl<'a, 'b> FnLowerer<'a, 'b> {
    fn new_block(&mut self, prefix: &str) -> BlockId {
        let id = BlockId(self.blocks.len() as u32);
        self.blocks.push(BasicBlock {
            id,
            label: format!("{prefix}_{}", id.0),
            insts: Vec::new(),
            term: Terminator::Unreachable,
        });
        id
    }

    fn is_terminated(&self) -> bool {
        !matches!(self.blocks[self.cur_bb.0 as usize].term, Terminator::Unreachable)
    }

    fn terminate(&mut self, term: Terminator) {
        if !self.is_terminated() {
            self.blocks[self.cur_bb.0 as usize].term = term;
        }
    }

    fn emit(&mut self, ty: SsaTy, kind: InstKind) -> Val {
        let v = Val(self.next_val);
        self.next_val += 1;
        self.blocks[self.cur_bb.0 as usize].insts.push(Inst {
            dst: Some(v),
            ty,
            kind,
        });
        v
    }

    fn emit_void(&mut self, kind: InstKind) {
        self.blocks[self.cur_bb.0 as usize].insts.push(Inst {
            dst: None,
            ty: SsaTy::Void,
            kind,
        });
    }

    fn alloc_slot(&mut self, name: &str, ty: SsaTy, size_bytes: u32) -> Slot {
        let id = Slot(self.slots.len() as u32);
        self.slots.push(SlotInfo {
            id,
            name: name.to_string(),
            ty,
            size_bytes: size_bytes.max(8),
        });
        id
    }

    fn zero_val(&mut self, ty: SsaTy) -> Val {
        match ty {
            SsaTy::F64 => self.emit(SsaTy::F64, InstKind::ConstFloat(0.0)),
            SsaTy::Bool => self.emit(SsaTy::Bool, InstKind::ConstBool(false)),
            _ => self.emit(ty, InstKind::ConstInt(0)),
        }
    }

    fn expr_ty(&self, e: &Expr) -> Ty {
        self.mod_ctx
            .checked
            .expr_types
            .get(&(e.span.file_id, e.span.start, e.span.end))
            .cloned()
            .unwrap_or(Ty::i64())
    }

    fn bind_var(&mut self, name: &str, slot: Slot, ast_ty: Ty, ssa_ty: SsaTy) {
        self.scopes.last_mut().unwrap().insert(
            name.to_string(),
            LocalBinding {
                slot,
                ast_ty,
                ssa_ty,
                is_aggregate_slot: false,
                captured_offset: None,
            },
        );
    }

    fn lookup_var(&self, name: &str) -> Option<LocalBinding> {
        for sc in self.scopes.iter().rev() {
            if let Some(b) = sc.get(name) {
                return Some(b.clone());
            }
        }
        None
    }

    fn emit_drops_from(&mut self, mark: usize, skip_val: Option<Val>) {
        // Check if skip_val came directly from LoadSlot(s) so we don't free returned values!
        let skip_slot = skip_val.and_then(|sv| {
            self.blocks[self.cur_bb.0 as usize].insts.iter().rev().find_map(|inst| {
                if inst.dst == Some(sv) {
                    if let InstKind::LoadSlot(sl) = inst.kind {
                        return Some(sl);
                    }
                }
                None
            })
        });
        let entries: Vec<(Slot, DropKind, bool)> = self.raii_stack[mark..].to_vec();
        for (slot, kind, moved) in entries.into_iter().rev() {
            if moved || skip_slot == Some(slot) {
                continue;
            }
            let v = self.emit(SsaTy::Ptr, InstKind::LoadSlot(slot));
            self.emit_void(InstKind::Drop { val: v, kind });
            self.mod_ctx.raii_drops += 1;
        }
    }

    fn mark_slot_moved(&mut self, slot: Slot) {
        for entry in self.raii_stack.iter_mut().rev() {
            if entry.0 == slot {
                entry.2 = true;
                break;
            }
        }
    }

    fn lower_block(&mut self, block: &Block, is_fn_tail: bool) -> Option<Val> {
        self.scopes.push(BTreeMap::new());
        let raii_mark = self.raii_stack.len();

        for stmt in &block.stmts {
            if self.is_terminated() {
                break;
            }
            match &stmt.kind {
                StmtKind::Let { pat, init, .. } => {
                    let init_ty = self.expr_ty(init);
                    let val = self.lower_expr(init);
                    self.bind_pattern_val(pat, val, &init_ty, true);
                }
                StmtKind::Expr(e) => {
                    let _ = self.lower_expr(e);
                }
                StmtKind::Assert { cond, .. } => {
                    let c = self.lower_expr(cond);
                    self.emit_void(InstKind::Builtin {
                        name: "assert".into(),
                        args: vec![c],
                        proof_elided: false,
                    });
                }
                StmtKind::Item(_) => {}
            }
        }

        let res = if !self.is_terminated() {
            block.tail.as_ref().map(|t| self.lower_expr(t))
        } else {
            None
        };

        if !self.is_terminated() && !is_fn_tail {
            self.emit_drops_from(raii_mark, res);
        }
        if !is_fn_tail {
            self.raii_stack.truncate(raii_mark);
        }
        self.scopes.pop();
        res
    }

    fn bind_pattern_val(&mut self, pat: &Pattern, val: Val, ty: &Ty, register_raii: bool) {
        match &pat.kind {
            PatternKind::Wildcard => {}
            PatternKind::Ident { name, .. } => {
                let sty = ty_to_ssa(ty);
                let slot = self.alloc_slot(name, sty, 8);
                self.emit_void(InstKind::StoreSlot { slot, val });
                self.bind_var(name, slot, ty.clone(), sty);
                if register_raii {
                    if let Some(dk) = ty_to_drop_kind(ty) {
                        self.raii_stack.push((slot, dk, false));
                    }
                }
            }
            PatternKind::Tuple(ps) => {
                for (i, p) in ps.iter().enumerate() {
                    let ety = match ty {
                        Ty::Tuple(ts) => ts.get(i).cloned().unwrap_or(Ty::i64()),
                        _ => Ty::i64(),
                    };
                    let fval = self.emit(
                        ty_to_ssa(&ety),
                        InstKind::LoadMem {
                            base: val,
                            offset: (i * 8) as i32,
                            bytes: 8,
                        },
                    );
                    self.bind_pattern_val(p, fval, &ety, false);
                }
            }
            PatternKind::Variant { enum_name, variant, fields } => {
                let inner_ty = match ty {
                    Ty::Ref { inner, .. } => inner.as_ref(),
                    other => other,
                };
                let layout = match inner_ty {
                    Ty::Enum { name, .. } => self.mod_ctx.enums.get(name).cloned(),
                    _ => enum_name.as_ref().and_then(|n| self.mod_ctx.enums.get(n).cloned()),
                };
                let vfields = layout
                    .and_then(|l| l.variants.into_iter().find(|(vn, _, _)| vn == variant))
                    .map(|(_, _, fs)| fs)
                    .unwrap_or_default();
                match fields {
                    VariantPatternFields::Unit => {}
                    VariantPatternFields::Tuple(ps) => {
                        for (i, p) in ps.iter().enumerate() {
                            let off = vfields.get(i).map(|(_, o, _)| *o).unwrap_or(8 + (i as u32) * 8);
                            let sty = vfields.get(i).map(|(_, _, t)| *t).unwrap_or(SsaTy::I64);
                            let ast_ty = match sty {
                                SsaTy::F64 => Ty::f64(),
                                SsaTy::Bool => Ty::Bool,
                                SsaTy::Ptr => Ty::Str,
                                _ => Ty::i64(),
                            };
                            let fval = self.emit(
                                sty,
                                InstKind::LoadMem {
                                    base: val,
                                    offset: off as i32,
                                    bytes: 8,
                                },
                            );
                            self.bind_pattern_val(p, fval, &ast_ty, false);
                        }
                    }
                    VariantPatternFields::Struct(fs) => {
                        for (fname, p) in fs {
                            let (off, sty) = vfields
                                .iter()
                                .find(|(n, _, _)| n == fname)
                                .map(|(_, o, t)| (*o, *t))
                                .unwrap_or((8, SsaTy::I64));
                            let ast_ty = match sty {
                                SsaTy::F64 => Ty::f64(),
                                SsaTy::Bool => Ty::Bool,
                                _ => Ty::i64(),
                            };
                            let fval = self.emit(
                                sty,
                                InstKind::LoadMem {
                                    base: val,
                                    offset: off as i32,
                                    bytes: 8,
                                },
                            );
                            self.bind_pattern_val(p, fval, &ast_ty, false);
                        }
                    }
                }
            }
            PatternKind::Struct { name, fields, .. } => {
                if let Some(st) = self.mod_ctx.structs.get(name).cloned() {
                    for (fname, p) in fields {
                        if let Some((_, off, sty)) = st.fields.iter().find(|(n, _, _)| n == fname) {
                            let ast_ty = match sty {
                                SsaTy::F64 => Ty::f64(),
                                SsaTy::Bool => Ty::Bool,
                                _ => Ty::i64(),
                            };
                            let fval = self.emit(
                                *sty,
                                InstKind::LoadMem {
                                    base: val,
                                    offset: *off as i32,
                                    bytes: 8,
                                },
                            );
                            self.bind_pattern_val(p, fval, &ast_ty, false);
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn lower_expr(&mut self, expr: &Expr) -> Val {
        let ast_ty = self.expr_ty(expr);
        let ssa_ty = ty_to_ssa(&ast_ty);
        let sp_key = (expr.span.file_id, expr.span.start, expr.span.end);

        match &expr.kind {
            ExprKind::Unit => self.emit(SsaTy::I64, InstKind::ConstInt(0)),
            ExprKind::Int(v) => self.emit(SsaTy::I64, InstKind::ConstInt(*v)),
            ExprKind::Float(v) => self.emit(SsaTy::F64, InstKind::ConstFloat(*v)),
            ExprKind::Bool(b) => self.emit(SsaTy::Bool, InstKind::ConstBool(*b)),
            ExprKind::Char(c) => self.emit(SsaTy::I64, InstKind::ConstInt(*c as i64)),
            ExprKind::Str(s) => {
                let id = self.mod_ctx.intern_str(s);
                self.emit(SsaTy::Ptr, InstKind::ConstStr(id))
            }
            ExprKind::Ident(name) => {
                if let Some(cv) = self.mod_ctx.checked.const_vals.get(name).cloned() {
                    return match cv {
                        ConstVal::Int(v) => self.emit(SsaTy::I64, InstKind::ConstInt(v)),
                        ConstVal::Float(v) => self.emit(SsaTy::F64, InstKind::ConstFloat(v)),
                        ConstVal::Bool(b) => self.emit(SsaTy::Bool, InstKind::ConstBool(b)),
                        ConstVal::Str(s) => {
                            let id = self.mod_ctx.intern_str(&s);
                            self.emit(SsaTy::Ptr, InstKind::ConstStr(id))
                        }
                    };
                }
                if let Some(b) = self.lookup_var(name) {
                    if let (Some(env), Some(off)) = (self.capture_env, b.captured_offset) {
                        // Handler captures by pointer to caller's slot for mutable State[S]!
                        let ptr = self.emit(
                            SsaTy::Ptr,
                            InstKind::LoadMem {
                                base: env,
                                offset: off,
                                bytes: 8,
                            },
                        );
                        return self.emit(
                            b.ssa_ty,
                            InstKind::LoadMem {
                                base: ptr,
                                offset: 0,
                                bytes: 8,
                            },
                        );
                    }
                    return self.emit(b.ssa_ty, InstKind::LoadSlot(b.slot));
                }
                if self.mod_ctx.globals.iter().any(|g| g.name == *name) {
                    let gty = self
                        .mod_ctx
                        .globals
                        .iter()
                        .find(|g| g.name == *name)
                        .map(|g| g.ty)
                        .unwrap_or(SsaTy::I64);
                    return self.emit(gty, InstKind::LoadGlobal(name.clone()));
                }
                if self.mod_ctx.checked.fn_sigs.contains_key(name) {
                    return self.emit(SsaTy::Ptr, InstKind::FnAddr(name.clone()));
                }
                // Bare unit enum variant like `None`
                let found_unit = self.mod_ctx.enums.values().find_map(|en| {
                    en.variants
                        .iter()
                        .find(|(vn, _, fs)| vn == name && fs.is_empty())
                        .map(|(_, tag, _)| (en.size_bytes, *tag))
                });
                if let Some((sz, tag)) = found_unit {
                    let sl = self.alloc_slot("enum_unit", SsaTy::Ptr, sz);
                    let addr = self.emit(SsaTy::Ptr, InstKind::AddrOfSlot(sl));
                    let tv = self.emit(SsaTy::I64, InstKind::ConstInt(tag as i64));
                    self.emit_void(InstKind::StoreMem {
                        base: addr,
                        offset: 0,
                        bytes: 8,
                        val: tv,
                    });
                    return addr;
                }
                self.emit(SsaTy::I64, InstKind::ConstInt(0))
            }
            ExprKind::Path { segments, .. } => {
                if segments.len() == 2 {
                    let ename = &segments[0];
                    let vname = &segments[1];
                    if let Some(en) = self.mod_ctx.enums.get(ename).cloned() {
                        if let Some((_, tag, _)) = en.variants.iter().find(|(vn, _, _)| vn == vname) {
                            let sl = self.alloc_slot("enum_val", SsaTy::Ptr, en.size_bytes);
                            let addr = self.emit(SsaTy::Ptr, InstKind::AddrOfSlot(sl));
                            let tv = self.emit(SsaTy::I64, InstKind::ConstInt(*tag as i64));
                            self.emit_void(InstKind::StoreMem {
                                base: addr,
                                offset: 0,
                                bytes: 8,
                                val: tv,
                            });
                            return addr;
                        }
                    }
                }
                self.emit(SsaTy::I64, InstKind::ConstInt(0))
            }
            ExprKind::Take(inner) => {
                if let ExprKind::Ident(n) = &inner.kind {
                    if let Some(b) = self.lookup_var(n) {
                        self.mark_slot_moved(b.slot);
                    }
                }
                self.lower_expr(inner)
            }
            ExprKind::Unary { op, expr: inner } => match op {
                UnaryOp::Ref | UnaryOp::MutRef => {
                    if let ExprKind::Ident(n) = &inner.kind {
                        if let Some(b) = self.lookup_var(n) {
                            if matches!(b.ast_ty, Ty::Struct { .. } | Ty::Enum { .. } | Ty::Tuple(_) | Ty::Array { .. } | Ty::Vec(_) | Ty::Bytes) {
                                return self.emit(SsaTy::Ptr, InstKind::LoadSlot(b.slot));
                            }
                            return self.emit(SsaTy::Ptr, InstKind::AddrOfSlot(b.slot));
                        }
                    }
                    let v = self.lower_expr(inner);
                    let sl = self.alloc_slot("ref_tmp", SsaTy::I64, 8);
                    self.emit_void(InstKind::StoreSlot { slot: sl, val: v });
                    self.emit(SsaTy::Ptr, InstKind::AddrOfSlot(sl))
                }
                UnaryOp::Deref => {
                    let p = self.lower_expr(inner);
                    let res_ty = if ssa_ty == SsaTy::Void { SsaTy::I64 } else { ssa_ty };
                    self.emit(
                        res_ty,
                        InstKind::LoadMem {
                            base: p,
                            offset: 0,
                            bytes: 8,
                        },
                    )
                }
                UnaryOp::Neg => {
                    let v = self.lower_expr(inner);
                    let ity = ty_to_ssa(&self.expr_ty(inner));
                    self.emit(
                        ity,
                        InstKind::UnaryOp {
                            op: SsaUnaryOp::Neg,
                            val: v,
                            operand_ty: ity,
                        },
                    )
                }
                UnaryOp::Not => {
                    let v = self.lower_expr(inner);
                    self.emit(
                        SsaTy::Bool,
                        InstKind::UnaryOp {
                            op: SsaUnaryOp::Not,
                            val: v,
                            operand_ty: SsaTy::Bool,
                        },
                    )
                }
                UnaryOp::BitNot => {
                    let v = self.lower_expr(inner);
                    self.emit(
                        SsaTy::I64,
                        InstKind::UnaryOp {
                            op: SsaUnaryOp::BitNot,
                            val: v,
                            operand_ty: SsaTy::I64,
                        },
                    )
                }
            },
            ExprKind::Binary { op: BinOp::And, lhs, rhs } => {
                // Short-circuit `lhs && rhs`
                let res_slot = self.alloc_slot("and_tmp", SsaTy::Bool, 8);
                let lv = self.lower_expr(lhs);
                self.emit_void(InstKind::StoreSlot { slot: res_slot, val: lv });
                let rhs_bb = self.new_block("and_rhs");
                let merge_bb = self.new_block("and_end");
                self.terminate(Terminator::Branch {
                    cond: lv,
                    then_bb: rhs_bb,
                    else_bb: merge_bb,
                });
                self.cur_bb = rhs_bb;
                let rv = self.lower_expr(rhs);
                self.emit_void(InstKind::StoreSlot { slot: res_slot, val: rv });
                self.terminate(Terminator::Jump(merge_bb));
                self.cur_bb = merge_bb;
                self.emit(SsaTy::Bool, InstKind::LoadSlot(res_slot))
            }
            ExprKind::Binary { op: BinOp::Or, lhs, rhs } => {
                // Short-circuit `lhs || rhs`
                let res_slot = self.alloc_slot("or_tmp", SsaTy::Bool, 8);
                let lv = self.lower_expr(lhs);
                self.emit_void(InstKind::StoreSlot { slot: res_slot, val: lv });
                let rhs_bb = self.new_block("or_rhs");
                let merge_bb = self.new_block("or_end");
                self.terminate(Terminator::Branch {
                    cond: lv,
                    then_bb: merge_bb,
                    else_bb: rhs_bb,
                });
                self.cur_bb = rhs_bb;
                let rv = self.lower_expr(rhs);
                self.emit_void(InstKind::StoreSlot { slot: res_slot, val: rv });
                self.terminate(Terminator::Jump(merge_bb));
                self.cur_bb = merge_bb;
                self.emit(SsaTy::Bool, InstKind::LoadSlot(res_slot))
            }
            ExprKind::Binary { op, lhs, rhs } if op.is_assign() => {
                let rv = self.lower_expr(rhs);
                self.lower_assign(*op, lhs, rv, expr.span);
                self.emit(SsaTy::I64, InstKind::ConstInt(0))
            }
            ExprKind::Binary { op, lhs, rhs } => {
                let lv = self.lower_expr(lhs);
                let rv = self.lower_expr(rhs);
                let op_ty = ty_to_ssa(&self.expr_ty(lhs));
                let ssa_op = match op {
                    BinOp::Add => SsaBinOp::Add,
                    BinOp::Sub => SsaBinOp::Sub,
                    BinOp::Mul => SsaBinOp::Mul,
                    BinOp::Div => SsaBinOp::Div,
                    BinOp::Rem => SsaBinOp::Rem,
                    BinOp::BitAnd => SsaBinOp::BitAnd,
                    BinOp::BitOr => SsaBinOp::BitOr,
                    BinOp::BitXor => SsaBinOp::BitXor,
                    BinOp::Shl => SsaBinOp::Shl,
                    BinOp::Shr => SsaBinOp::Shr,
                    BinOp::Eq => SsaBinOp::Eq,
                    BinOp::Ne => SsaBinOp::Ne,
                    BinOp::Lt => SsaBinOp::Lt,
                    BinOp::Le => SsaBinOp::Le,
                    BinOp::Gt => SsaBinOp::Gt,
                    BinOp::Ge => SsaBinOp::Ge,
                    _ => SsaBinOp::Add,
                };
                let res_ty = match ssa_op {
                    SsaBinOp::Eq | SsaBinOp::Ne | SsaBinOp::Lt | SsaBinOp::Le | SsaBinOp::Gt | SsaBinOp::Ge => {
                        SsaTy::Bool
                    }
                    _ => op_ty,
                };
                let no_div0 = self.mod_ctx.verify.div0_elided.contains(&sp_key);
                let no_overflow = self.mod_ctx.verify.overflow_elided.contains(&sp_key);
                let exact_div = self.mod_ctx.verify.exact_div_elided.contains(&sp_key);
                self.emit(
                    res_ty,
                    InstKind::BinOp {
                        op: ssa_op,
                        lhs: lv,
                        rhs: rv,
                        operand_ty: op_ty,
                        no_div0,
                        no_overflow,
                        exact_div,
                    },
                )
            }
            ExprKind::Cast { expr: inner, .. } => {
                let from = ty_to_ssa(&self.expr_ty(inner));
                let v = self.lower_expr(inner);
                let to = if ssa_ty == SsaTy::Void { SsaTy::I64 } else { ssa_ty };
                if from == to {
                    v
                } else {
                    self.emit(to, InstKind::Cast { val: v, from, to })
                }
            }
            ExprKind::Try(inner) => {
                let v = self.lower_expr(inner);
                // Option/Result: tag == 0 is Some/Ok, tag != 0 early returns inner!
                let tag = self.emit(
                    SsaTy::I64,
                    InstKind::LoadMem {
                        base: v,
                        offset: 0,
                        bytes: 8,
                    },
                );
                let zero = self.emit(SsaTy::I64, InstKind::ConstInt(0));
                let is_ok = self.emit(
                    SsaTy::Bool,
                    InstKind::BinOp {
                        op: SsaBinOp::Eq,
                        lhs: tag,
                        rhs: zero,
                        operand_ty: SsaTy::I64,
                        no_div0: true,
                        no_overflow: true,
                        exact_div: false,
                    },
                );
                let ok_bb = self.new_block("try_ok");
                let err_bb = self.new_block("try_err");
                self.terminate(Terminator::Branch {
                    cond: is_ok,
                    then_bb: ok_bb,
                    else_bb: err_bb,
                });
                self.cur_bb = err_bb;
                self.emit_drops_from(0, Some(v));
                self.terminate(Terminator::Return(Some(v)));
                self.cur_bb = ok_bb;
                let res_ty = if ssa_ty == SsaTy::Void { SsaTy::I64 } else { ssa_ty };
                self.emit(
                    res_ty,
                    InstKind::LoadMem {
                        base: v,
                        offset: 8,
                        bytes: 8,
                    },
                )
            }
            ExprKind::StructLit { name, fields, .. } => {
                // Enum struct-variant literal: `Shape::Rect { w: 3.5, h: 4.0 }` (unboxed stack!)
                if let Some((ename, vname)) = name.split_once("::") {
                    if let Some(en) = self.mod_ctx.enums.get(ename).cloned() {
                        if let Some((_, tag, vfields)) = en.variants.iter().find(|(vn, _, _)| vn == vname) {
                            let sl = self.alloc_slot(&format!("ev_{vname}"), SsaTy::Ptr, en.size_bytes);
                            let addr = self.emit(SsaTy::Ptr, InstKind::AddrOfSlot(sl));
                            let tv = self.emit(SsaTy::I64, InstKind::ConstInt(*tag as i64));
                            self.emit_void(InstKind::StoreMem {
                                base: addr,
                                offset: 0,
                                bytes: 8,
                                val: tv,
                            });
                            for (idx, (fname, fexpr)) in fields.iter().enumerate() {
                                let fval = self.lower_expr(fexpr);
                                let off = vfields
                                    .iter()
                                    .find(|(n, _, _)| n == fname)
                                    .map(|(_, o, _)| *o)
                                    .unwrap_or(8 + (idx * 8) as u32);
                                self.emit_void(InstKind::StoreMem {
                                    base: addr,
                                    offset: off as i32,
                                    bytes: 8,
                                    val: fval,
                                });
                            }
                            return addr;
                        }
                    }
                }
                // UNBOXED STACK ALLOCATION — ZERO malloc!!
                let layout = self.mod_ctx.structs.get(name).cloned();
                let sz = layout.as_ref().map(|l| l.size_bytes).unwrap_or(fields.len() as u32 * 8).max(8);
                let sl = self.alloc_slot(&format!("st_{name}"), SsaTy::Ptr, sz);
                let addr = self.emit(SsaTy::Ptr, InstKind::AddrOfSlot(sl));
                for (idx, (fname, fexpr)) in fields.iter().enumerate() {
                    let fval = self.lower_expr(fexpr);
                    let off = layout
                        .as_ref()
                        .and_then(|l| l.fields.iter().find(|(n, _, _)| n == fname).map(|(_, o, _)| *o))
                        .unwrap_or((idx * 8) as u32);
                    self.emit_void(InstKind::StoreMem {
                        base: addr,
                        offset: off as i32,
                        bytes: 8,
                        val: fval,
                    });
                }
                addr
            }
            ExprKind::Tuple(es) => {
                let sz = (es.len() as u32 * 8).max(8);
                let sl = self.alloc_slot("tuple", SsaTy::Ptr, sz);
                let addr = self.emit(SsaTy::Ptr, InstKind::AddrOfSlot(sl));
                for (i, e) in es.iter().enumerate() {
                    let v = self.lower_expr(e);
                    self.emit_void(InstKind::StoreMem {
                        base: addr,
                        offset: (i * 8) as i32,
                        bytes: 8,
                        val: v,
                    });
                }
                addr
            }
            ExprKind::Array(es) => {
                // Stack-allocated fixed array `[len, e0, e1, ...]` so `.len()` & indexing work seamlessly!
                let sz = ((es.len() + 1) as u32 * 8).max(16);
                let sl = self.alloc_slot("arr", SsaTy::Ptr, sz);
                let addr = self.emit(SsaTy::Ptr, InstKind::AddrOfSlot(sl));
                let lenv = self.emit(SsaTy::I64, InstKind::ConstInt(es.len() as i64));
                self.emit_void(InstKind::StoreMem {
                    base: addr,
                    offset: 0,
                    bytes: 8,
                    val: lenv,
                });
                for (i, e) in es.iter().enumerate() {
                    let v = self.lower_expr(e);
                    self.emit_void(InstKind::StoreMem {
                        base: addr,
                        offset: ((i + 1) * 8) as i32,
                        bytes: 8,
                        val: v,
                    });
                }
                addr
            }
            ExprKind::ArrayRepeat { val, count } => {
                let sz = ((*count + 1) as u32 * 8).max(16);
                let sl = self.alloc_slot("arr_rep", SsaTy::Ptr, sz);
                let addr = self.emit(SsaTy::Ptr, InstKind::AddrOfSlot(sl));
                let lenv = self.emit(SsaTy::I64, InstKind::ConstInt(*count as i64));
                self.emit_void(InstKind::StoreMem {
                    base: addr,
                    offset: 0,
                    bytes: 8,
                    val: lenv,
                });
                let v = self.lower_expr(val);
                for i in 0..*count {
                    self.emit_void(InstKind::StoreMem {
                        base: addr,
                        offset: ((i + 1) * 8) as i32,
                        bytes: 8,
                        val: v,
                    });
                }
                addr
            }
            ExprKind::Field { receiver, field } => {
                let rty = self.expr_ty(receiver);
                let base = self.lower_expr(receiver);
                let sname = match &rty {
                    Ty::Struct { name, .. } => Some(name.as_str()),
                    Ty::Ref { inner, .. } => match inner.as_ref() {
                        Ty::Struct { name, .. } => Some(name.as_str()),
                        _ => None,
                    },
                    _ => None,
                };
                let (off, fty) = sname
                    .and_then(|sn| self.mod_ctx.structs.get(sn))
                    .and_then(|l| l.fields.iter().find(|(n, _, _)| n == field))
                    .map(|(_, o, t)| (*o, *t))
                    .unwrap_or((0, if ssa_ty == SsaTy::Void { SsaTy::I64 } else { ssa_ty }));
                self.emit(
                    fty,
                    InstKind::LoadMem {
                        base,
                        offset: off as i32,
                        bytes: 8,
                    },
                )
            }
            ExprKind::TupleIndex { receiver, index } => {
                let base = self.lower_expr(receiver);
                let res_ty = if ssa_ty == SsaTy::Void { SsaTy::I64 } else { ssa_ty };
                self.emit(
                    res_ty,
                    InstKind::LoadMem {
                        base,
                        offset: (*index * 8) as i32,
                        bytes: 8,
                    },
                )
            }
            ExprKind::Slice { receiver, lo, hi } => {
                let rv = self.lower_expr(receiver);
                let lv = lo
                    .as_ref()
                    .map(|l| self.lower_expr(l))
                    .unwrap_or_else(|| self.emit(SsaTy::I64, InstKind::ConstInt(0)));
                let hv = hi
                    .as_ref()
                    .map(|h| self.lower_expr(h))
                    .unwrap_or_else(|| {
                        self.emit(
                            SsaTy::I64,
                            InstKind::Builtin {
                                name: "arr_len".into(),
                                args: vec![rv],
                                proof_elided: false,
                            },
                        )
                    });
                // Zero-copy slice fat pointer on stack: [len, data_ptr]
                let sl = self.alloc_slot("slice_fat", SsaTy::Ptr, 16);
                let addr = self.emit(SsaTy::Ptr, InstKind::AddrOfSlot(sl));
                let slen = self.emit(
                    SsaTy::I64,
                    InstKind::BinOp {
                        op: SsaBinOp::Sub,
                        lhs: hv,
                        rhs: lv,
                        operand_ty: SsaTy::I64,
                        no_div0: true,
                        no_overflow: true,
                        exact_div: false,
                    },
                );
                self.emit_void(InstKind::StoreMem {
                    base: addr,
                    offset: 0,
                    bytes: 8,
                    val: slen,
                });
                let shift3 = self.emit(SsaTy::I64, InstKind::ConstInt(3));
                let byte_off = self.emit(
                    SsaTy::I64,
                    InstKind::BinOp {
                        op: SsaBinOp::Shl,
                        lhs: lv,
                        rhs: shift3,
                        operand_ty: SsaTy::I64,
                        no_div0: true,
                        no_overflow: true,
                        exact_div: false,
                    },
                );
                let base_ptr = self.emit(
                    SsaTy::Ptr,
                    InstKind::BinOp {
                        op: SsaBinOp::Add,
                        lhs: rv,
                        rhs: byte_off,
                        operand_ty: SsaTy::I64,
                        no_div0: true,
                        no_overflow: true,
                        exact_div: false,
                    },
                );
                self.emit_void(InstKind::StoreMem {
                    base: addr,
                    offset: 8,
                    bytes: 8,
                    val: base_ptr,
                });
                addr
            }
            ExprKind::Index { receiver, index } => {
                let rty = self.expr_ty(receiver);
                let base_ty = match &rty {
                    Ty::Ref { inner, .. } => inner.as_ref(),
                    other => other,
                };
                let rv = self.lower_expr(receiver);
                let iv = self.lower_expr(index);
                let elided = self.mod_ctx.verify.bounds_elided.contains(&sp_key);
                match base_ty {
                    Ty::Vec(elem) => {
                        let ety = ty_to_ssa(elem);
                        let bname = match (ety, elided) {
                            (SsaTy::F64, true) => "vec_get_f64_unchecked",
                            (SsaTy::F64, false) => "vec_get_f64",
                            (_, true) => "vec_get_unchecked",
                            (_, false) => "vec_get",
                        };
                        self.emit(
                            ety,
                            InstKind::Builtin {
                                name: bname.into(),
                                args: vec![rv, iv],
                                proof_elided: elided,
                            },
                        )
                    }
                    Ty::Bytes => {
                        let bname = if elided { "bytes_get_unchecked" } else { "bytes_get" };
                        self.emit(
                            SsaTy::I64,
                            InstKind::Builtin {
                                name: bname.into(),
                                args: vec![rv, iv],
                                proof_elided: elided,
                            },
                        )
                    }
                    Ty::Array { elem, .. } => {
                        let ety = ty_to_ssa(elem);
                        let bname = if elided { "arr_get_unchecked" } else { "arr_get" };
                        self.emit(
                            ety,
                            InstKind::Builtin {
                                name: bname.into(),
                                args: vec![rv, iv],
                                proof_elided: elided,
                            },
                        )
                    }
                    Ty::Str | Ty::OwnedStr => self.emit(
                        SsaTy::I64,
                        InstKind::Builtin {
                            name: "str_byte_at".into(),
                            args: vec![rv, iv],
                            proof_elided: elided,
                        },
                    ),
                    _ => self.emit(
                        SsaTy::I64,
                        InstKind::Builtin {
                            name: if elided { "vec_get_unchecked" } else { "vec_get" }.into(),
                            args: vec![rv, iv],
                            proof_elided: elided,
                        },
                    ),
                }
            }
            ExprKind::Call { callee, args, .. } => {
                // Enum tuple constructor `Enum::Var(a, b)` or `Some(v)` / `Ok(v)` / `Err(e)`
                if let ExprKind::Path { segments, .. } = &callee.kind {
                    if segments.len() == 2 {
                        if let Some(en) = self.mod_ctx.enums.get(&segments[0]).cloned() {
                            if let Some((_, tag, _)) = en.variants.iter().find(|(vn, _, _)| vn == &segments[1]) {
                                let sl = self.alloc_slot("enum_lit", SsaTy::Ptr, en.size_bytes);
                                let addr = self.emit(SsaTy::Ptr, InstKind::AddrOfSlot(sl));
                                let tv = self.emit(SsaTy::I64, InstKind::ConstInt(*tag as i64));
                                self.emit_void(InstKind::StoreMem {
                                    base: addr,
                                    offset: 0,
                                    bytes: 8,
                                    val: tv,
                                });
                                for (i, a) in args.iter().enumerate() {
                                    let av = self.lower_expr(a);
                                    self.emit_void(InstKind::StoreMem {
                                        base: addr,
                                        offset: ((i + 1) * 8) as i32,
                                        bytes: 8,
                                        val: av,
                                    });
                                }
                                return addr;
                            }
                        }
                    }
                }
                if let ExprKind::Ident(cname) = &callee.kind {
                    if matches!(cname.as_str(), "Some" | "Ok" | "Err") {
                        let tag = if cname == "Err" { 1i64 } else { 0i64 };
                        let sl = self.alloc_slot("opt_res", SsaTy::Ptr, 16);
                        let addr = self.emit(SsaTy::Ptr, InstKind::AddrOfSlot(sl));
                        let tv = self.emit(SsaTy::I64, InstKind::ConstInt(tag));
                        self.emit_void(InstKind::StoreMem {
                            base: addr,
                            offset: 0,
                            bytes: 8,
                            val: tv,
                        });
                        if let Some(a0) = args.first() {
                            let av = self.lower_expr(a0);
                            self.emit_void(InstKind::StoreMem {
                                base: addr,
                                offset: 8,
                                bytes: 8,
                                val: av,
                            });
                        }
                        return addr;
                    }
                    // Built-in print/println/eprintln/__fmt_to_str/panic
                    if matches!(cname.as_str(), "print" | "println" | "eprintln" | "__fmt_to_str" | "panic") {
                        let mut avals = Vec::new();
                        let mut arg0_ty = Ty::i64();
                        for (i, a) in args.iter().enumerate() {
                            if i == 0 {
                                arg0_ty = self.expr_ty(a);
                            }
                            avals.push(self.lower_expr(a));
                        }
                        let bname = match (cname.as_str(), ty_to_ssa(&arg0_ty)) {
                            ("println", SsaTy::Ptr) => "println_str",
                            ("println", SsaTy::F64) => "println_f64",
                            ("println", SsaTy::Bool) => "println_bool",
                            ("println", _) => "println_i64",
                            ("print", SsaTy::Ptr) => "print_str",
                            ("print", SsaTy::F64) => "print_f64",
                            ("print", _) => "print_i64",
                            ("eprintln", _) => "eprintln_str",
                            ("__fmt_to_str", SsaTy::Ptr) => return avals[0],
                            ("__fmt_to_str", SsaTy::F64) => "str_from_f64",
                            ("__fmt_to_str", SsaTy::Bool) => "str_from_bool",
                            ("__fmt_to_str", _) => "str_from_i64",
                            ("panic", _) => "panic_str",
                            _ => "println_i64",
                        };
                        let rty = if cname == "__fmt_to_str" { SsaTy::Ptr } else { SsaTy::Void };
                        if rty == SsaTy::Void {
                            self.emit_void(InstKind::Builtin {
                                name: bname.into(),
                                args: avals,
                                proof_elided: false,
                            });
                            return self.emit(SsaTy::I64, InstKind::ConstInt(0));
                        } else {
                            return self.emit(
                                rty,
                                InstKind::Builtin {
                                    name: bname.into(),
                                    args: avals,
                                    proof_elided: false,
                                },
                            );
                        }
                    }

                    // Direct function call (if not a local closure variable!)
                    if self.lookup_var(cname).is_none() && self.mod_ctx.checked.fn_sigs.contains_key(cname) {
                        let avals: Vec<Val> = args.iter().map(|a| self.lower_expr(a)).collect();
                        let callee_ret = self
                            .mod_ctx
                            .checked
                            .fn_sigs
                            .get(cname)
                            .map(|s| ty_to_ssa(&s.ret))
                            .unwrap_or(ssa_ty);
                        let res = if callee_ret == SsaTy::Void {
                            self.emit_void(InstKind::Call {
                                callee: cname.clone(),
                                args: avals,
                            });
                            self.emit(SsaTy::I64, InstKind::ConstInt(0))
                        } else {
                            self.emit(
                                callee_ret,
                                InstKind::Call {
                                    callee: cname.clone(),
                                    args: avals,
                                },
                            )
                        };
                        // If callee may perform effects, check abort flag to propagate unwind cleanly with RAII drops!
                        let callee_effectful = self
                            .mod_ctx
                            .checked
                            .fn_sigs
                            .get(cname)
                            .is_some_and(|s| !s.effects.is_empty());
                        if callee_effectful {
                            self.emit_abort_propagation_check();
                        }
                        return res;
                    }
                }

                // Indirect closure / function-pointer call: closure is stack pair [fn_ptr, env_ptr]
                let cval = self.lower_expr(callee);
                let avals: Vec<Val> = args.iter().map(|a| self.lower_expr(a)).collect();
                let fn_ptr = self.emit(
                    SsaTy::Ptr,
                    InstKind::LoadMem {
                        base: cval,
                        offset: 0,
                        bytes: 8,
                    },
                );
                let env_ptr = self.emit(
                    SsaTy::Ptr,
                    InstKind::LoadMem {
                        base: cval,
                        offset: 8,
                        bytes: 8,
                    },
                );
                let rty = if ssa_ty == SsaTy::Void { SsaTy::I64 } else { ssa_ty };
                self.emit(
                    rty,
                    InstKind::CallIndirect {
                        fn_ptr,
                        env_ptr,
                        args: avals,
                    },
                )
            }
            ExprKind::MethodCall { receiver, method, args, .. } => {
                self.lower_method_call(receiver, method, args, ssa_ty, expr.span)
            }
            ExprKind::Closure { params, body, .. } => {
                self.lower_closure(params, body, &ast_ty)
            }
            ExprKind::Block(b) => {
                self.lower_block(b, false).unwrap_or_else(|| self.emit(SsaTy::I64, InstKind::ConstInt(0)))
            }
            ExprKind::If { cond, then_br, else_br } => {
                let cv = self.lower_expr(cond);
                let res_ty = if ssa_ty == SsaTy::Void { SsaTy::I64 } else { ssa_ty };
                let res_slot = self.alloc_slot("if_res", res_ty, 8);
                let then_bb = self.new_block("then");
                let else_bb = self.new_block("else");
                let merge_bb = self.new_block("endif");
                self.terminate(Terminator::Branch {
                    cond: cv,
                    then_bb,
                    else_bb,
                });

                self.cur_bb = then_bb;
                let tv = self.lower_block(then_br, false);
                if !self.is_terminated() {
                    if let Some(v) = tv {
                        self.emit_void(InstKind::StoreSlot { slot: res_slot, val: v });
                    }
                    self.terminate(Terminator::Jump(merge_bb));
                }

                self.cur_bb = else_bb;
                if let Some(eb) = else_br {
                    let ev = self.lower_expr(eb);
                    if !self.is_terminated() {
                        self.emit_void(InstKind::StoreSlot { slot: res_slot, val: ev });
                        self.terminate(Terminator::Jump(merge_bb));
                    }
                } else {
                    self.terminate(Terminator::Jump(merge_bb));
                }

                self.cur_bb = merge_bb;
                self.emit(res_ty, InstKind::LoadSlot(res_slot))
            }
            ExprKind::While { cond, body, .. } => {
                let cond_bb = self.new_block("while_cond");
                let body_bb = self.new_block("while_body");
                let end_bb = self.new_block("while_end");
                let rmark = self.raii_stack.len();
                self.terminate(Terminator::Jump(cond_bb));

                self.cur_bb = cond_bb;
                let cv = self.lower_expr(cond);
                self.terminate(Terminator::Branch {
                    cond: cv,
                    then_bb: body_bb,
                    else_bb: end_bb,
                });

                self.cur_bb = body_bb;
                self.loop_stack.push(LoopTargets {
                    continue_bb: cond_bb,
                    break_bb: end_bb,
                    raii_mark: rmark,
                });
                let _ = self.lower_block(body, false);
                self.loop_stack.pop();
                self.terminate(Terminator::Jump(cond_bb));

                self.cur_bb = end_bb;
                self.emit(SsaTy::I64, InstKind::ConstInt(0))
            }
            ExprKind::Loop { body } => {
                let body_bb = self.new_block("loop_body");
                let end_bb = self.new_block("loop_end");
                let rmark = self.raii_stack.len();
                self.terminate(Terminator::Jump(body_bb));
                self.cur_bb = body_bb;
                self.loop_stack.push(LoopTargets {
                    continue_bb: body_bb,
                    break_bb: end_bb,
                    raii_mark: rmark,
                });
                let _ = self.lower_block(body, false);
                self.loop_stack.pop();
                self.terminate(Terminator::Jump(body_bb));
                self.cur_bb = end_bb;
                self.emit(SsaTy::I64, InstKind::ConstInt(0))
            }
            ExprKind::For { var, start, end, inclusive, body, .. } => {
                let lo = self.lower_expr(start);
                let hi = self.lower_expr(end);
                let islot = self.alloc_slot(var, SsaTy::I64, 8);
                let eslot = self.alloc_slot("__for_end", SsaTy::I64, 8);
                self.emit_void(InstKind::StoreSlot { slot: islot, val: lo });
                self.emit_void(InstKind::StoreSlot { slot: eslot, val: hi });

                let cond_bb = self.new_block("for_cond");
                let body_bb = self.new_block("for_body");
                let step_bb = self.new_block("for_step");
                let end_bb = self.new_block("for_end");
                let rmark = self.raii_stack.len();

                self.terminate(Terminator::Jump(cond_bb));
                self.cur_bb = cond_bb;
                let iv = self.emit(SsaTy::I64, InstKind::LoadSlot(islot));
                let hv = self.emit(SsaTy::I64, InstKind::LoadSlot(eslot));
                let cmp = self.emit(
                    SsaTy::Bool,
                    InstKind::BinOp {
                        op: if *inclusive { SsaBinOp::Le } else { SsaBinOp::Lt },
                        lhs: iv,
                        rhs: hv,
                        operand_ty: SsaTy::I64,
                        no_div0: true,
                        no_overflow: true,
                        exact_div: false,
                    },
                );
                self.terminate(Terminator::Branch {
                    cond: cmp,
                    then_bb: body_bb,
                    else_bb: end_bb,
                });

                self.cur_bb = body_bb;
                self.scopes.push(BTreeMap::new());
                self.bind_var(var, islot, Ty::i64(), SsaTy::I64);
                self.loop_stack.push(LoopTargets {
                    continue_bb: step_bb,
                    break_bb: end_bb,
                    raii_mark: rmark,
                });
                let _ = self.lower_block(body, false);
                self.loop_stack.pop();
                self.scopes.pop();
                self.terminate(Terminator::Jump(step_bb));

                self.cur_bb = step_bb;
                let iv2 = self.emit(SsaTy::I64, InstKind::LoadSlot(islot));
                let one = self.emit(SsaTy::I64, InstKind::ConstInt(1));
                let next_i = self.emit(
                    SsaTy::I64,
                    InstKind::BinOp {
                        op: SsaBinOp::Add,
                        lhs: iv2,
                        rhs: one,
                        operand_ty: SsaTy::I64,
                        no_div0: true,
                        no_overflow: true,
                        exact_div: false,
                    },
                );
                self.emit_void(InstKind::StoreSlot { slot: islot, val: next_i });
                self.terminate(Terminator::Jump(cond_bb));

                self.cur_bb = end_bb;
                self.emit(SsaTy::I64, InstKind::ConstInt(0))
            }
            ExprKind::Match { scrutinee, arms } => self.lower_match(scrutinee, arms, ssa_ty),
            ExprKind::Return(val) => {
                let rv = val.as_ref().map(|v| self.lower_expr(v));
                if self.active_effect_frames > 0 {
                    self.emit_void(InstKind::EffectPop(self.active_effect_frames));
                }
                self.emit_drops_from(0, rv);
                if self.ret_ty == SsaTy::Void {
                    self.terminate(Terminator::Return(None));
                } else {
                    let ret_v = match rv {
                        Some(v) => v,
                        None => self.zero_val(self.ret_ty),
                    };
                    self.terminate(Terminator::Return(Some(ret_v)));
                }
                self.emit(SsaTy::I64, InstKind::ConstInt(0))
            }
            ExprKind::Break(_) => {
                if let Some(lt) = self.loop_stack.last() {
                    let bbb = lt.break_bb;
                    let rm = lt.raii_mark;
                    self.emit_drops_from(rm, None);
                    self.terminate(Terminator::Jump(bbb));
                }
                self.emit(SsaTy::I64, InstKind::ConstInt(0))
            }
            ExprKind::Continue => {
                if let Some(lt) = self.loop_stack.last() {
                    let cbb = lt.continue_bb;
                    let rm = lt.raii_mark;
                    self.emit_drops_from(rm, None);
                    self.terminate(Terminator::Jump(cbb));
                }
                self.emit(SsaTy::I64, InstKind::ConstInt(0))
            }
            ExprKind::Become(call_expr) => {
                if let ExprKind::Call { callee, args, .. } = &call_expr.kind {
                    if let ExprKind::Ident(cname) = &callee.kind {
                        let avals: Vec<Val> = args.iter().map(|a| self.lower_expr(a)).collect();
                        self.emit_drops_from(0, None);
                        self.terminate(Terminator::TailCall {
                            callee: cname.clone(),
                            args: avals,
                        });
                        return self.emit(SsaTy::I64, InstKind::ConstInt(0));
                    }
                }
                let rv = self.lower_expr(call_expr);
                self.emit_drops_from(0, Some(rv));
                self.terminate(Terminator::Return(Some(rv)));
                rv
            }
            ExprKind::Perform { effect, op, args } => {
                let (eid, oid) = self
                    .mod_ctx
                    .effect_ids
                    .get(&(effect.clone(), op.clone()))
                    .copied()
                    .unwrap_or((1, 1));
                let avals: Vec<Val> = args.iter().map(|a| self.lower_expr(a)).collect();
                let rty = if ssa_ty == SsaTy::Void { SsaTy::I64 } else { ssa_ty };
                let res = self.emit(
                    rty,
                    InstKind::EffectPerform {
                        effect_id: eid,
                        op_id: oid,
                        args: avals,
                    },
                );
                // If an abortive handler triggered, immediately unwind & drop local RAII resources!
                self.emit_abort_propagation_check();
                res
            }
            ExprKind::Handle { body, arms } => self.lower_handle(body, arms, ssa_ty),
            ExprKind::Resume(val) => {
                let rv = self.lower_expr(val);
                if self.is_handler_fn {
                    self.emit_drops_from(0, Some(rv));
                    self.terminate(Terminator::Return(Some(rv)));
                }
                rv
            }
            ExprKind::Spawn(body) => self.lower_spawn(body),
            ExprKind::ParallelFor { start, end, var, body } => {
                self.lower_parallel_for(start, end, var, body)
            }
        }
    }

    fn emit_abort_propagation_check(&mut self) {
        let aborted = self.emit(SsaTy::Bool, InstKind::EffectIsAborted);
        let unwind_bb = self.new_block("eff_unwind");
        let cont_bb = self.new_block("eff_cont");
        self.terminate(Terminator::Branch {
            cond: aborted,
            then_bb: unwind_bb,
            else_bb: cont_bb,
        });
        self.cur_bb = unwind_bb;
        if self.active_effect_frames == 0 {
            self.emit_drops_from(0, None);
            if self.ret_ty == SsaTy::Void {
                self.terminate(Terminator::Return(None));
            } else {
                let z = self.zero_val(self.ret_ty);
                self.terminate(Terminator::Return(Some(z)));
            }
        } else {
            // Inside an outer `handle`: we let the `handle` catch/pop its own frames!
            self.terminate(Terminator::Jump(cont_bb));
        }
        self.cur_bb = cont_bb;
    }

    /// Evidence-Passing Lowering for `handle { body } with { Eff.op(ps...) => arm_body }`:
    /// - Builds a stack-allocated environment frame holding pointers to captured outer locals!
    /// - Compiles each arm into a specialized handler function (tail-resumptive OR abortive!)
    /// - Pushes evidence frames on entry, pops on exit, and catches abortive unwinds with full RAII safety!
    fn lower_handle(&mut self, body: &Block, arms: &[HandlerArm], res_ty: SsaTy) -> Val {
        let out_ty = if res_ty == SsaTy::Void { SsaTy::I64 } else { res_ty };
        let res_slot = self.alloc_slot("handle_res", out_ty, 8);

        // Collect all outer visible variables so handler arms can read & mutate state (e.g. `State[i64]`)!
        let mut captures: Vec<(String, LocalBinding)> = Vec::new();
        let mut seen = BTreeSet::new();
        for sc in self.scopes.iter().rev() {
            for (name, b) in sc {
                if seen.insert(name.clone()) {
                    captures.push((name.clone(), b.clone()));
                }
            }
        }

        // Stack-allocate capture env holding pointers to each captured variable's slot!
        let env_sz = (captures.len() as u32 * 8).max(8);
        let env_slot = self.alloc_slot("eff_env", SsaTy::Ptr, env_sz);
        let env_ptr = self.emit(SsaTy::Ptr, InstKind::AddrOfSlot(env_slot));
        for (i, (_, b)) in captures.iter().enumerate() {
            let ptr = if let (Some(outer_env), Some(off)) = (self.capture_env, b.captured_offset) {
                self.emit(
                    SsaTy::Ptr,
                    InstKind::LoadMem {
                        base: outer_env,
                        offset: off,
                        bytes: 8,
                    },
                )
            } else {
                self.emit(SsaTy::Ptr, InstKind::AddrOfSlot(b.slot))
            };
            self.emit_void(InstKind::StoreMem {
                base: env_ptr,
                offset: (i * 8) as i32,
                bytes: 8,
                val: ptr,
            });
        }

        // Compile each handler arm as an evidence function `fn(__env: Ptr, arg0: i64, ...) -> i64`
        let n_arms = arms.len() as u32;
        for arm in arms {
            let hid = self.mod_ctx.handler_counter;
            self.mod_ctx.handler_counter += 1;
            let hfn_name = format!("__eff_handler_{}_{}_{hid}", arm.effect, arm.op);
            let has_resume = expr_contains_resume(&arm.body);
            let is_abortive = !has_resume;

            let (eid, oid) = self
                .mod_ctx
                .effect_ids
                .get(&(arm.effect.clone(), arm.op.clone()))
                .copied()
                .unwrap_or((1, 1));

            let op_ret_ty = self
                .mod_ctx
                .checked
                .effects
                .get(&arm.effect)
                .and_then(|ef| ef.ops.iter().find(|o| o.name == arm.op))
                .map(|o| ty_to_ssa(&o.ret))
                .unwrap_or(SsaTy::I64);
            let h_ret_ty = if is_abortive {
                out_ty
            } else if op_ret_ty == SsaTy::Void {
                SsaTy::I64
            } else {
                op_ret_ty
            };

            let mut hparams = vec![("__env".to_string(), SsaTy::Ptr)];
            for p in &arm.params {
                hparams.push((p.clone(), SsaTy::I64));
            }

            let hfn = {
                let mut hfl = FnLowerer {
                    mod_ctx: self.mod_ctx,
                    fn_name: hfn_name.clone(),
                    ret_ty: h_ret_ty,
                    slots: Vec::new(),
                    blocks: Vec::new(),
                    cur_bb: BlockId(0),
                    next_val: hparams.len() as u32,
                    scopes: vec![BTreeMap::new()],
                    raii_stack: Vec::new(),
                    loop_stack: Vec::new(),
                    capture_env: Some(Val(0)),
                    is_handler_fn: true,
                    handler_is_abortive: is_abortive,
                    active_effect_frames: 0,
                };
                let entry = hfl.new_block("entry");
                hfl.cur_bb = entry;
                // Bind captured outer variables by indirect pointer into `__env`
                for (i, (cname, cb)) in captures.iter().enumerate() {
                    hfl.scopes[0].insert(
                        cname.clone(),
                        LocalBinding {
                            slot: Slot(0),
                            ast_ty: cb.ast_ty.clone(),
                            ssa_ty: cb.ssa_ty,
                            is_aggregate_slot: false,
                            captured_offset: Some((i * 8) as i32),
                        },
                    );
                }
                // Bind handler arm params
                hfl.scopes.push(BTreeMap::new());
                for (i, pname) in arm.params.iter().enumerate() {
                    let sl = hfl.alloc_slot(pname, SsaTy::I64, 8);
                    hfl.emit_void(InstKind::StoreSlot {
                        slot: sl,
                        val: Val((i + 1) as u32),
                    });
                    hfl.bind_var(pname, sl, Ty::i64(), SsaTy::I64);
                }

                let av = hfl.lower_expr(&arm.body);
                if !hfl.is_terminated() {
                    if is_abortive {
                        hfl.emit_void(InstKind::EffectSetAbort(av));
                    }
                    hfl.emit_drops_from(0, Some(av));
                    hfl.terminate(Terminator::Return(Some(av)));
                }
                SsaFunction {
                    name: hfn_name.clone(),
                    params: hparams,
                    ret_ty: h_ret_ty,
                    is_pub: false,
                    is_exported: false,
                    slots: hfl.slots,
                    blocks: hfl.blocks,
                    next_val: hfl.next_val,
                }
            };
            self.mod_ctx.extra_functions.push(hfn);

            self.emit_void(InstKind::EffectPush {
                effect_id: eid,
                op_id: oid,
                handler_fn: hfn_name,
                env_ptr,
                is_abortive,
            });
        }

        // Lower handled body
        self.active_effect_frames += n_arms;
        let bval = self.lower_block(body, false);
        self.active_effect_frames -= n_arms;

        if !self.is_terminated() {
            self.emit_void(InstKind::EffectPop(n_arms));
            let aborted = self.emit(SsaTy::Bool, InstKind::EffectIsAborted);
            let ab_bb = self.new_block("handle_abort");
            let ok_bb = self.new_block("handle_ok");
            let end_bb = self.new_block("handle_end");
            self.terminate(Terminator::Branch {
                cond: aborted,
                then_bb: ab_bb,
                else_bb: ok_bb,
            });

            self.cur_bb = ab_bb;
            let ab_val = self.emit(out_ty, InstKind::EffectGetAbortVal);
            self.emit_void(InstKind::EffectClearAbort);
            self.emit_void(InstKind::StoreSlot {
                slot: res_slot,
                val: ab_val,
            });
            self.terminate(Terminator::Jump(end_bb));

            self.cur_bb = ok_bb;
            let bv = bval.unwrap_or_else(|| self.zero_val(out_ty));
            self.emit_void(InstKind::StoreSlot {
                slot: res_slot,
                val: bv,
            });
            self.terminate(Terminator::Jump(end_bb));

            self.cur_bb = end_bb;
        }
        self.emit(out_ty, InstKind::LoadSlot(res_slot))
    }

    fn lower_closure(&mut self, params: &[(String, Option<TypeExpr>)], body: &Expr, ast_ty: &Ty) -> Val {
        let cid = self.mod_ctx.closure_counter;
        self.mod_ctx.closure_counter += 1;
        let cname = format!("__closure_{cid}");

        // Snapshot visible outer locals by value into stack env struct
        let mut captures: Vec<(String, LocalBinding)> = Vec::new();
        let mut seen = BTreeSet::new();
        for sc in self.scopes.iter().rev() {
            for (n, b) in sc {
                if seen.insert(n.clone()) {
                    captures.push((n.clone(), b.clone()));
                }
            }
        }
        let env_sz = (captures.len() as u32 * 8).max(8);
        let env_slot = self.alloc_slot("clos_env", SsaTy::Ptr, env_sz);
        let env_ptr = self.emit(SsaTy::Ptr, InstKind::AddrOfSlot(env_slot));
        for (i, (_, b)) in captures.iter().enumerate() {
            let p = self.emit(SsaTy::Ptr, InstKind::AddrOfSlot(b.slot));
            self.emit_void(InstKind::StoreMem {
                base: env_ptr,
                offset: (i * 8) as i32,
                bytes: 8,
                val: p,
            });
        }

        let (ptys, rty) = match ast_ty {
            Ty::Fn { params: ps, ret, .. } => (ps.clone(), ty_to_ssa(ret)),
            _ => (vec![Ty::i64(); params.len()], SsaTy::I64),
        };
        let mut cparams = vec![("__env".to_string(), SsaTy::Ptr)];
        for ((pn, _), pt) in params.iter().zip(ptys.iter()) {
            cparams.push((pn.clone(), ty_to_ssa(pt)));
        }
        let cfn = {
            let mut cfl = FnLowerer {
                mod_ctx: self.mod_ctx,
                fn_name: cname.clone(),
                ret_ty: if rty == SsaTy::Void { SsaTy::I64 } else { rty },
                slots: Vec::new(),
                blocks: Vec::new(),
                cur_bb: BlockId(0),
                next_val: cparams.len() as u32,
                scopes: vec![BTreeMap::new()],
                raii_stack: Vec::new(),
                loop_stack: Vec::new(),
                capture_env: Some(Val(0)),
                is_handler_fn: false,
                handler_is_abortive: false,
                active_effect_frames: 0,
            };
            let entry = cfl.new_block("entry");
            cfl.cur_bb = entry;
            for (i, (nm, cb)) in captures.iter().enumerate() {
                cfl.scopes[0].insert(
                    nm.clone(),
                    LocalBinding {
                        slot: Slot(0),
                        ast_ty: cb.ast_ty.clone(),
                        ssa_ty: cb.ssa_ty,
                        is_aggregate_slot: false,
                        captured_offset: Some((i * 8) as i32),
                    },
                );
            }
            cfl.scopes.push(BTreeMap::new());
            for (i, ((pn, _), pt)) in params.iter().zip(ptys.iter()).enumerate() {
                let st = ty_to_ssa(pt);
                let sl = cfl.alloc_slot(pn, st, 8);
                cfl.emit_void(InstKind::StoreSlot {
                    slot: sl,
                    val: Val((i + 1) as u32),
                });
                cfl.bind_var(pn, sl, pt.clone(), st);
            }
            let bv = cfl.lower_expr(body);
            if !cfl.is_terminated() {
                cfl.emit_drops_from(0, Some(bv));
                cfl.terminate(Terminator::Return(Some(bv)));
            }
            SsaFunction {
                name: cname.clone(),
                params: cparams,
                ret_ty: cfl.ret_ty,
                is_pub: false,
                is_exported: false,
                slots: cfl.slots,
                blocks: cfl.blocks,
                next_val: cfl.next_val,
            }
        };
        self.mod_ctx.extra_functions.push(cfn);

        // Return unboxed stack fat-pointer closure `[fn_ptr, env_ptr]` (ZERO malloc!)
        let fat = self.alloc_slot("clos_fat", SsaTy::Ptr, 16);
        let fat_ptr = self.emit(SsaTy::Ptr, InstKind::AddrOfSlot(fat));
        let faddr = self.emit(SsaTy::Ptr, InstKind::FnAddr(cname));
        self.emit_void(InstKind::StoreMem {
            base: fat_ptr,
            offset: 0,
            bytes: 8,
            val: faddr,
        });
        self.emit_void(InstKind::StoreMem {
            base: fat_ptr,
            offset: 8,
            bytes: 8,
            val: env_ptr,
        });
        fat_ptr
    }

    fn lower_spawn(&mut self, body: &Block) -> Val {
        // Pack outer captures into a heap env so the spawned OS thread outlives caller stack if needed
        let cid = self.mod_ctx.closure_counter;
        self.mod_ctx.closure_counter += 1;
        let tfn_name = format!("__thread_fn_{cid}");

        let mut captures: Vec<(String, LocalBinding)> = Vec::new();
        let mut seen = BTreeSet::new();
        for sc in self.scopes.iter().rev() {
            for (n, b) in sc {
                if seen.insert(n.clone()) {
                    captures.push((n.clone(), b.clone()));
                }
            }
        }
        let env_sz = self.emit(SsaTy::I64, InstKind::ConstInt(((captures.len() * 8).max(8)) as i64));
        let env_ptr = self.emit(
            SsaTy::Ptr,
            InstKind::Builtin {
                name: "raw_alloc".into(),
                args: vec![env_sz],
                proof_elided: false,
            },
        );
        for (i, (_, b)) in captures.iter().enumerate() {
            let v = self.emit(b.ssa_ty, InstKind::LoadSlot(b.slot));
            self.emit_void(InstKind::StoreMem {
                base: env_ptr,
                offset: (i * 8) as i32,
                bytes: 8,
                val: v,
            });
        }

        let tfn = {
            let mut tfl = FnLowerer {
                mod_ctx: self.mod_ctx,
                fn_name: tfn_name.clone(),
                ret_ty: SsaTy::I64,
                slots: Vec::new(),
                blocks: Vec::new(),
                cur_bb: BlockId(0),
                next_val: 1,
                scopes: vec![BTreeMap::new()],
                raii_stack: Vec::new(),
                loop_stack: Vec::new(),
                capture_env: None,
                is_handler_fn: false,
                handler_is_abortive: false,
                active_effect_frames: 0,
            };
            let entry = tfl.new_block("entry");
            tfl.cur_bb = entry;
            for (i, (nm, cb)) in captures.iter().enumerate() {
                let v = tfl.emit(
                    cb.ssa_ty,
                    InstKind::LoadMem {
                        base: Val(0),
                        offset: (i * 8) as i32,
                        bytes: 8,
                    },
                );
                let sl = tfl.alloc_slot(nm, cb.ssa_ty, 8);
                tfl.emit_void(InstKind::StoreSlot { slot: sl, val: v });
                tfl.bind_var(nm, sl, cb.ast_ty.clone(), cb.ssa_ty);
            }
            let bv = tfl.lower_block(body, true).unwrap_or_else(|| tfl.emit(SsaTy::I64, InstKind::ConstInt(0)));
            if !tfl.is_terminated() {
                tfl.emit_drops_from(0, Some(bv));
                tfl.terminate(Terminator::Return(Some(bv)));
            }
            SsaFunction {
                name: tfn_name.clone(),
                params: vec![("__env".into(), SsaTy::Ptr)],
                ret_ty: SsaTy::I64,
                is_pub: false,
                is_exported: false,
                slots: tfl.slots,
                blocks: tfl.blocks,
                next_val: tfl.next_val,
            }
        };
        self.mod_ctx.extra_functions.push(tfn);
        let faddr = self.emit(SsaTy::Ptr, InstKind::FnAddr(tfn_name));
        self.emit(
            SsaTy::Ptr,
            InstKind::Builtin {
                name: "thread_spawn".into(),
                args: vec![faddr, env_ptr],
                proof_elided: false,
            },
        )
    }

    fn lower_parallel_for(&mut self, start: &Expr, end: &Expr, var: &str, body: &Block) -> Val {
        let lo = self.lower_expr(start);
        let hi = self.lower_expr(end);
        let cid = self.mod_ctx.closure_counter;
        self.mod_ctx.closure_counter += 1;
        let pfn_name = format!("__parfor_fn_{cid}");

        let mut captures: Vec<(String, LocalBinding)> = Vec::new();
        let mut seen = BTreeSet::new();
        for sc in self.scopes.iter().rev() {
            for (n, b) in sc {
                if seen.insert(n.clone()) {
                    captures.push((n.clone(), b.clone()));
                }
            }
        }
        let env_sz = (captures.len() as u32 * 8).max(8);
        let env_slot = self.alloc_slot("par_env", SsaTy::Ptr, env_sz);
        let env_ptr = self.emit(SsaTy::Ptr, InstKind::AddrOfSlot(env_slot));
        for (i, (_, b)) in captures.iter().enumerate() {
            let v = self.emit(b.ssa_ty, InstKind::LoadSlot(b.slot));
            self.emit_void(InstKind::StoreMem {
                base: env_ptr,
                offset: (i * 8) as i32,
                bytes: 8,
                val: v,
            });
        }

        let pfn = {
            let mut pfl = FnLowerer {
                mod_ctx: self.mod_ctx,
                fn_name: pfn_name.clone(),
                ret_ty: SsaTy::Void,
                slots: Vec::new(),
                blocks: Vec::new(),
                cur_bb: BlockId(0),
                next_val: 2, // Val(0) = __env, Val(1) = idx
                scopes: vec![BTreeMap::new()],
                raii_stack: Vec::new(),
                loop_stack: Vec::new(),
                capture_env: None,
                is_handler_fn: false,
                handler_is_abortive: false,
                active_effect_frames: 0,
            };
            let entry = pfl.new_block("entry");
            pfl.cur_bb = entry;
            for (i, (nm, cb)) in captures.iter().enumerate() {
                let v = pfl.emit(
                    cb.ssa_ty,
                    InstKind::LoadMem {
                        base: Val(0),
                        offset: (i * 8) as i32,
                        bytes: 8,
                    },
                );
                let sl = pfl.alloc_slot(nm, cb.ssa_ty, 8);
                pfl.emit_void(InstKind::StoreSlot { slot: sl, val: v });
                pfl.bind_var(nm, sl, cb.ast_ty.clone(), cb.ssa_ty);
            }
            let islot = pfl.alloc_slot(var, SsaTy::I64, 8);
            pfl.emit_void(InstKind::StoreSlot {
                slot: islot,
                val: Val(1),
            });
            pfl.bind_var(var, islot, Ty::i64(), SsaTy::I64);
            let _ = pfl.lower_block(body, true);
            if !pfl.is_terminated() {
                pfl.emit_drops_from(0, None);
                pfl.terminate(Terminator::Return(None));
            }
            SsaFunction {
                name: pfn_name.clone(),
                params: vec![("__env".into(), SsaTy::Ptr), (var.into(), SsaTy::I64)],
                ret_ty: SsaTy::Void,
                is_pub: false,
                is_exported: false,
                slots: pfl.slots,
                blocks: pfl.blocks,
                next_val: pfl.next_val,
            }
        };
        self.mod_ctx.extra_functions.push(pfn);
        let faddr = self.emit(SsaTy::Ptr, InstKind::FnAddr(pfn_name));
        self.emit_void(InstKind::Builtin {
            name: "parallel_for".into(),
            args: vec![lo, hi, faddr, env_ptr],
            proof_elided: false,
        });
        self.emit(SsaTy::I64, InstKind::ConstInt(0))
    }

    fn lower_match(&mut self, scrutinee: &Expr, arms: &[MatchArm], res_ty: SsaTy) -> Val {
        let sty = self.expr_ty(scrutinee);
        let sval = self.lower_expr(scrutinee);
        let out_ty = if res_ty == SsaTy::Void { SsaTy::I64 } else { res_ty };
        let res_slot = self.alloc_slot("match_res", out_ty, 8);
        let end_bb = self.new_block("match_end");

        for arm in arms {
            let body_bb = self.new_block("match_arm");
            let next_bb = self.new_block("match_next");
            let cond = self.lower_pattern_test(&arm.pat, sval, &sty);
            self.terminate(Terminator::Branch {
                cond,
                then_bb: body_bb,
                else_bb: next_bb,
            });

            self.cur_bb = body_bb;
            self.scopes.push(BTreeMap::new());
            self.bind_pattern_val(&arm.pat, sval, &sty, false);
            if let Some(g) = &arm.guard {
                let gv = self.lower_expr(g);
                let gok_bb = self.new_block("guard_ok");
                self.terminate(Terminator::Branch {
                    cond: gv,
                    then_bb: gok_bb,
                    else_bb: next_bb,
                });
                self.cur_bb = gok_bb;
            }
            let av = self.lower_expr(&arm.body);
            self.scopes.pop();
            if !self.is_terminated() {
                self.emit_void(InstKind::StoreSlot { slot: res_slot, val: av });
                self.terminate(Terminator::Jump(end_bb));
            }
            self.cur_bb = next_bb;
        }
        self.terminate(Terminator::Jump(end_bb));
        self.cur_bb = end_bb;
        self.emit(out_ty, InstKind::LoadSlot(res_slot))
    }

    fn lower_pattern_test(&mut self, pat: &Pattern, sval: Val, sty: &Ty) -> Val {
        match &pat.kind {
            PatternKind::Wildcard => self.emit(SsaTy::Bool, InstKind::ConstBool(true)),
            PatternKind::Ident { name, .. } => {
                // Check if this is a unit enum variant name
                let inner_sty = match sty {
                    Ty::Ref { inner, .. } => inner.as_ref(),
                    other => other,
                };
                if let Ty::Enum { name: ename, .. } = inner_sty {
                    if let Some(en) = self.mod_ctx.enums.get(ename).cloned() {
                        if let Some((_, tag, _)) = en.variants.iter().find(|(vn, _, _)| vn == name) {
                            let st = self.emit(
                                SsaTy::I64,
                                InstKind::LoadMem {
                                    base: sval,
                                    offset: 0,
                                    bytes: 8,
                                },
                            );
                            let tv = self.emit(SsaTy::I64, InstKind::ConstInt(*tag as i64));
                            return self.emit(
                                SsaTy::Bool,
                                InstKind::BinOp {
                                    op: SsaBinOp::Eq,
                                    lhs: st,
                                    rhs: tv,
                                    operand_ty: SsaTy::I64,
                                    no_div0: true,
                                    no_overflow: true,
                                    exact_div: false,
                                },
                            );
                        }
                    }
                }
                self.emit(SsaTy::Bool, InstKind::ConstBool(true))
            }
            PatternKind::Int(v) => {
                let c = self.emit(SsaTy::I64, InstKind::ConstInt(*v));
                self.emit(
                    SsaTy::Bool,
                    InstKind::BinOp {
                        op: SsaBinOp::Eq,
                        lhs: sval,
                        rhs: c,
                        operand_ty: SsaTy::I64,
                        no_div0: true,
                        no_overflow: true,
                        exact_div: false,
                    },
                )
            }
            PatternKind::Bool(b) => {
                let c = self.emit(SsaTy::Bool, InstKind::ConstBool(*b));
                self.emit(
                    SsaTy::Bool,
                    InstKind::BinOp {
                        op: SsaBinOp::Eq,
                        lhs: sval,
                        rhs: c,
                        operand_ty: SsaTy::Bool,
                        no_div0: true,
                        no_overflow: true,
                        exact_div: false,
                    },
                )
            }
            PatternKind::Char(ch) => {
                let c = self.emit(SsaTy::I64, InstKind::ConstInt(*ch as i64));
                self.emit(
                    SsaTy::Bool,
                    InstKind::BinOp {
                        op: SsaBinOp::Eq,
                        lhs: sval,
                        rhs: c,
                        operand_ty: SsaTy::I64,
                        no_div0: true,
                        no_overflow: true,
                        exact_div: false,
                    },
                )
            }
            PatternKind::Str(s) => {
                let sid = self.mod_ctx.intern_str(s);
                let sv = self.emit(SsaTy::Ptr, InstKind::ConstStr(sid));
                self.emit(
                    SsaTy::Bool,
                    InstKind::Builtin {
                        name: "str_eq".into(),
                        args: vec![sval, sv],
                        proof_elided: false,
                    },
                )
            }
            PatternKind::Range { lo, hi, inclusive } => {
                let lov = self.emit(SsaTy::I64, InstKind::ConstInt(*lo));
                let hiv = self.emit(SsaTy::I64, InstKind::ConstInt(*hi));
                let c1 = self.emit(
                    SsaTy::Bool,
                    InstKind::BinOp {
                        op: SsaBinOp::Ge,
                        lhs: sval,
                        rhs: lov,
                        operand_ty: SsaTy::I64,
                        no_div0: true,
                        no_overflow: true,
                        exact_div: false,
                    },
                );
                let c2 = self.emit(
                    SsaTy::Bool,
                    InstKind::BinOp {
                        op: if *inclusive { SsaBinOp::Le } else { SsaBinOp::Lt },
                        lhs: sval,
                        rhs: hiv,
                        operand_ty: SsaTy::I64,
                        no_div0: true,
                        no_overflow: true,
                        exact_div: false,
                    },
                );
                self.emit(
                    SsaTy::Bool,
                    InstKind::BinOp {
                        op: SsaBinOp::BitAnd,
                        lhs: c1,
                        rhs: c2,
                        operand_ty: SsaTy::Bool,
                        no_div0: true,
                        no_overflow: true,
                        exact_div: false,
                    },
                )
            }
            PatternKind::Variant { enum_name, variant, .. } => {
                let inner_sty = match sty {
                    Ty::Ref { inner, .. } => inner.as_ref(),
                    other => other,
                };
                let ename = match inner_sty {
                    Ty::Enum { name, .. } => name.as_str(),
                    _ => enum_name.as_deref().unwrap_or(""),
                };
                let tag = self
                    .mod_ctx
                    .enums
                    .get(ename)
                    .and_then(|en| en.variants.iter().find(|(vn, _, _)| vn == variant).map(|(_, t, _)| *t))
                    .unwrap_or(0);
                let st = self.emit(
                    SsaTy::I64,
                    InstKind::LoadMem {
                        base: sval,
                        offset: 0,
                        bytes: 8,
                    },
                );
                let tv = self.emit(SsaTy::I64, InstKind::ConstInt(tag as i64));
                self.emit(
                    SsaTy::Bool,
                    InstKind::BinOp {
                        op: SsaBinOp::Eq,
                        lhs: st,
                        rhs: tv,
                        operand_ty: SsaTy::I64,
                        no_div0: true,
                        no_overflow: true,
                        exact_div: false,
                    },
                )
            }
            PatternKind::Tuple(ps) => {
                let mut acc = self.emit(SsaTy::Bool, InstKind::ConstBool(true));
                for (i, p) in ps.iter().enumerate() {
                    let ety = match sty {
                        Ty::Tuple(ts) => ts.get(i).cloned().unwrap_or(Ty::i64()),
                        _ => Ty::i64(),
                    };
                    let ev = self.emit(
                        ty_to_ssa(&ety),
                        InstKind::LoadMem {
                            base: sval,
                            offset: (i * 8) as i32,
                            bytes: 8,
                        },
                    );
                    let t = self.lower_pattern_test(p, ev, &ety);
                    acc = self.emit(
                        SsaTy::Bool,
                        InstKind::BinOp {
                            op: SsaBinOp::BitAnd,
                            lhs: acc,
                            rhs: t,
                            operand_ty: SsaTy::Bool,
                            no_div0: true,
                            no_overflow: true,
                            exact_div: false,
                        },
                    );
                }
                acc
            }
            PatternKind::Or(ps) => {
                let mut acc = self.emit(SsaTy::Bool, InstKind::ConstBool(false));
                for p in ps {
                    let t = self.lower_pattern_test(p, sval, sty);
                    acc = self.emit(
                        SsaTy::Bool,
                        InstKind::BinOp {
                            op: SsaBinOp::BitOr,
                            lhs: acc,
                            rhs: t,
                            operand_ty: SsaTy::Bool,
                            no_div0: true,
                            no_overflow: true,
                            exact_div: false,
                        },
                    );
                }
                acc
            }
            PatternKind::Struct { .. } => self.emit(SsaTy::Bool, InstKind::ConstBool(true)),
        }
    }

    fn lower_assign(&mut self, op: BinOp, lhs: &Expr, rv: Val, span: Span) {
        let compound_op = match op {
            BinOp::AddAssign => Some(SsaBinOp::Add),
            BinOp::SubAssign => Some(SsaBinOp::Sub),
            BinOp::MulAssign => Some(SsaBinOp::Mul),
            BinOp::DivAssign => Some(SsaBinOp::Div),
            BinOp::RemAssign => Some(SsaBinOp::Rem),
            BinOp::BitAndAssign => Some(SsaBinOp::BitAnd),
            BinOp::BitOrAssign => Some(SsaBinOp::BitOr),
            BinOp::BitXorAssign => Some(SsaBinOp::BitXor),
            BinOp::ShlAssign => Some(SsaBinOp::Shl),
            BinOp::ShrAssign => Some(SsaBinOp::Shr),
            _ => None,
        };
        let sp_key = (span.file_id, span.start, span.end);

        match &lhs.kind {
            ExprKind::Ident(name) => {
                if let Some(b) = self.lookup_var(name) {
                    if let (Some(env), Some(off)) = (self.capture_env, b.captured_offset) {
                        let ptr = self.emit(
                            SsaTy::Ptr,
                            InstKind::LoadMem {
                                base: env,
                                offset: off,
                                bytes: 8,
                            },
                        );
                        let new_v = if let Some(cop) = compound_op {
                            let cur = self.emit(
                                b.ssa_ty,
                                InstKind::LoadMem {
                                    base: ptr,
                                    offset: 0,
                                    bytes: 8,
                                },
                            );
                            self.emit(
                                b.ssa_ty,
                                InstKind::BinOp {
                                    op: cop,
                                    lhs: cur,
                                    rhs: rv,
                                    operand_ty: b.ssa_ty,
                                    no_div0: false,
                                    no_overflow: false,
                                    exact_div: false,
                                },
                            )
                        } else {
                            rv
                        };
                        self.emit_void(InstKind::StoreMem {
                            base: ptr,
                            offset: 0,
                            bytes: 8,
                            val: new_v,
                        });
                        return;
                    }
                    let new_v = if let Some(cop) = compound_op {
                        let cur = self.emit(b.ssa_ty, InstKind::LoadSlot(b.slot));
                        self.emit(
                            b.ssa_ty,
                            InstKind::BinOp {
                                op: cop,
                                lhs: cur,
                                rhs: rv,
                                operand_ty: b.ssa_ty,
                                no_div0: false,
                                no_overflow: false,
                                exact_div: false,
                            },
                        )
                    } else {
                        rv
                    };
                    self.emit_void(InstKind::StoreSlot {
                        slot: b.slot,
                        val: new_v,
                    });
                } else if self.mod_ctx.globals.iter().any(|g| g.name == *name) {
                    let gty = self
                        .mod_ctx
                        .globals
                        .iter()
                        .find(|g| g.name == *name)
                        .map(|g| g.ty)
                        .unwrap_or(SsaTy::I64);
                    let new_v = if let Some(cop) = compound_op {
                        let cur = self.emit(gty, InstKind::LoadGlobal(name.clone()));
                        self.emit(
                            gty,
                            InstKind::BinOp {
                                op: cop,
                                lhs: cur,
                                rhs: rv,
                                operand_ty: gty,
                                no_div0: false,
                                no_overflow: false,
                                exact_div: false,
                            },
                        )
                    } else {
                        rv
                    };
                    self.emit_void(InstKind::StoreGlobal {
                        name: name.clone(),
                        val: new_v,
                    });
                }
            }
            ExprKind::Unary { op: UnaryOp::Deref, expr: ptr_expr } => {
                let ptr = self.lower_expr(ptr_expr);
                let val = if let Some(cop) = compound_op {
                    let cur = self.emit(
                        SsaTy::I64,
                        InstKind::LoadMem {
                            base: ptr,
                            offset: 0,
                            bytes: 8,
                        },
                    );
                    self.emit(
                        SsaTy::I64,
                        InstKind::BinOp {
                            op: cop,
                            lhs: cur,
                            rhs: rv,
                            operand_ty: SsaTy::I64,
                            no_div0: false,
                            no_overflow: false,
                            exact_div: false,
                        },
                    )
                } else {
                    rv
                };
                self.emit_void(InstKind::StoreMem {
                    base: ptr,
                    offset: 0,
                    bytes: 8,
                    val,
                });
            }
            ExprKind::Field { receiver, field } => {
                let rty = self.expr_ty(receiver);
                let base = self.lower_expr(receiver);
                let sname = match &rty {
                    Ty::Struct { name, .. } => Some(name.as_str()),
                    Ty::Ref { inner, .. } => match inner.as_ref() {
                        Ty::Struct { name, .. } => Some(name.as_str()),
                        _ => None,
                    },
                    _ => None,
                };
                let (off, fty) = sname
                    .and_then(|sn| self.mod_ctx.structs.get(sn))
                    .and_then(|l| l.fields.iter().find(|(n, _, _)| n == field))
                    .map(|(_, o, t)| (*o, *t))
                    .unwrap_or((0, SsaTy::I64));
                let val = if let Some(cop) = compound_op {
                    let cur = self.emit(
                        fty,
                        InstKind::LoadMem {
                            base,
                            offset: off as i32,
                            bytes: 8,
                        },
                    );
                    self.emit(
                        fty,
                        InstKind::BinOp {
                            op: cop,
                            lhs: cur,
                            rhs: rv,
                            operand_ty: fty,
                            no_div0: false,
                            no_overflow: false,
                            exact_div: false,
                        },
                    )
                } else {
                    rv
                };
                self.emit_void(InstKind::StoreMem {
                    base,
                    offset: off as i32,
                    bytes: 8,
                    val,
                });
            }
            ExprKind::Index { receiver, index } => {
                let rty = self.expr_ty(receiver);
                let base_ty = match &rty {
                    Ty::Ref { inner, .. } => inner.as_ref(),
                    other => other,
                };
                let base = self.lower_expr(receiver);
                let idx = self.lower_expr(index);
                let idx_key = (lhs.span.file_id, lhs.span.start, lhs.span.end);
                let elided = self.mod_ctx.verify.bounds_elided.contains(&idx_key)
                    || self.mod_ctx.verify.bounds_elided.contains(&sp_key);
                match base_ty {
                    Ty::Vec(elem) => {
                        let ety = ty_to_ssa(elem);
                        let new_v = if let Some(cop) = compound_op {
                            let cur = self.emit(
                                ety,
                                InstKind::Builtin {
                                    name: if ety == SsaTy::F64 { "vec_get_f64" } else { "vec_get" }.into(),
                                    args: vec![base, idx],
                                    proof_elided: elided,
                                },
                            );
                            self.emit(
                                ety,
                                InstKind::BinOp {
                                    op: cop,
                                    lhs: cur,
                                    rhs: rv,
                                    operand_ty: ety,
                                    no_div0: false,
                                    no_overflow: false,
                                    exact_div: false,
                                },
                            )
                        } else {
                            rv
                        };
                        let bname = match (ety, elided) {
                            (SsaTy::F64, true) => "vec_set_f64_unchecked",
                            (SsaTy::F64, false) => "vec_set_f64",
                            (_, true) => "vec_set_unchecked",
                            (_, false) => "vec_set",
                        };
                        self.emit_void(InstKind::Builtin {
                            name: bname.into(),
                            args: vec![base, idx, new_v],
                            proof_elided: elided,
                        });
                    }
                    Ty::Bytes => {
                        let bname = if elided { "bytes_set_unchecked" } else { "bytes_set" };
                        self.emit_void(InstKind::Builtin {
                            name: bname.into(),
                            args: vec![base, idx, rv],
                            proof_elided: elided,
                        });
                    }
                    Ty::Array { .. } => {
                        let bname = if elided { "arr_set_unchecked" } else { "arr_set" };
                        self.emit_void(InstKind::Builtin {
                            name: bname.into(),
                            args: vec![base, idx, rv],
                            proof_elided: elided,
                        });
                    }
                    _ => {
                        self.emit_void(InstKind::Builtin {
                            name: "vec_set".into(),
                            args: vec![base, idx, rv],
                            proof_elided: elided,
                        });
                    }
                }
            }
            _ => {}
        }
    }

    fn lower_method_call(
        &mut self,
        receiver: &Expr,
        method: &str,
        args: &[Expr],
        ssa_ty: SsaTy,
        _span: Span,
    ) -> Val {
        // Static namespace calls (`Vec.with_capacity`, `math.sqrt`, `fs.read_text`, etc.)
        if let ExprKind::Ident(ns) = &receiver.kind {
            if self.lookup_var(ns).is_none() && !self.mod_ctx.globals.iter().any(|g| g.name == *ns) {
                let avals: Vec<Val> = args.iter().map(|a| self.lower_expr(a)).collect();
                // User module alias `gs.area(...)`
                let qual = format!("{ns}__{method}");
                if self.mod_ctx.checked.fn_sigs.contains_key(&qual) {
                    let rty = self
                        .mod_ctx
                        .checked
                        .fn_sigs
                        .get(&qual)
                        .map(|s| ty_to_ssa(&s.ret))
                        .unwrap_or(ssa_ty);
                    return if rty == SsaTy::Void {
                        self.emit_void(InstKind::Call {
                            callee: qual,
                            args: avals,
                        });
                        self.emit(SsaTy::I64, InstKind::ConstInt(0))
                    } else {
                        self.emit(
                            rty,
                            InstKind::Call {
                                callee: qual,
                                args: avals,
                            },
                        )
                    };
                }
                let bname = match (ns.as_str(), method) {
                    ("Vec", "new") => "vec_new",
                    ("Vec", "with_capacity") => "vec_with_capacity",
                    ("Bytes", "new") => "bytes_new",
                    ("Bytes", "with_capacity") => "bytes_with_capacity",
                    ("Bytes", "zeroed") => "bytes_zeroed",
                    ("Bytes", "from_str") => "bytes_from_str",
                    ("Map" | "HashMap", "new") => "map_new",
                    ("Map" | "HashMap", "with_capacity") => "map_with_capacity",
                    ("BinaryHeap", "new") => "heap_new",
                    ("BinaryHeap", "with_capacity") => "heap_with_capacity",
                    ("StringBuilder", "new") => "sb_new",
                    ("StringBuilder", "with_capacity") => "sb_with_capacity",
                    ("Arena", "new") => "arena_new",
                    ("Chan" | "chan", "new") => "chan_new",
                    _ => "",
                };
                let full_bname = if !bname.is_empty() {
                    bname.to_string()
                } else {
                    format!("{ns}_{method}")
                };
                return if ssa_ty == SsaTy::Void {
                    self.emit_void(InstKind::Builtin {
                        name: full_bname,
                        args: avals,
                        proof_elided: false,
                    });
                    self.emit(SsaTy::I64, InstKind::ConstInt(0))
                } else {
                    self.emit(
                        ssa_ty,
                        InstKind::Builtin {
                            name: full_bname,
                            args: avals,
                            proof_elided: false,
                        },
                    )
                };
            }
        }

        let rty = self.expr_ty(receiver);
        let rv = self.lower_expr(receiver);
        let mut avals = vec![rv];
        for a in args {
            avals.push(self.lower_expr(a));
        }

        let base_ty = match &rty {
            Ty::Ref { inner, .. } => inner.as_ref(),
            other => other,
        };

        // User struct / enum impl method!
        if let Ty::Struct { name, .. } | Ty::Enum { name, .. } = base_ty {
            let full_name = format!("{name}__{method}");
            if self.mod_ctx.checked.fn_sigs.contains_key(&full_name) {
                let fret = self
                    .mod_ctx
                    .checked
                    .fn_sigs
                    .get(&full_name)
                    .map(|s| ty_to_ssa(&s.ret))
                    .unwrap_or(ssa_ty);
                return if fret == SsaTy::Void {
                    self.emit_void(InstKind::Call {
                        callee: full_name,
                        args: avals,
                    });
                    self.emit(SsaTy::I64, InstKind::ConstInt(0))
                } else {
                    self.emit(
                        fret,
                        InstKind::Call {
                            callee: full_name,
                            args: avals,
                        },
                    )
                };
            }
        }

        let bname = match base_ty {
            Ty::Vec(elem) => {
                if ty_to_ssa(elem) == SsaTy::F64 && matches!(method, "push" | "pop" | "get" | "set") {
                    format!("vec_{method}_f64")
                } else {
                    format!("vec_{method}")
                }
            }
            Ty::Bytes => format!("bytes_{method}"),
            Ty::Map(_, _) => format!("map_{method}"),
            Ty::BinaryHeap(_) => format!("heap_{method}"),
            Ty::StringBuilder => format!("sb_{method}"),
            Ty::JsonDoc => format!("json_{method}"),
            Ty::Chan(_) => format!("chan_{method}"),
            Ty::JoinHandle(_) => format!("thread_{method}"),
            Ty::Array { .. } | Ty::Slice { .. } => format!("arr_{method}"),
            Ty::Str | Ty::OwnedStr => format!("str_{method}"),
            _ => format!("vec_{method}"),
        };

        if ssa_ty == SsaTy::Void {
            self.emit_void(InstKind::Builtin {
                name: bname,
                args: avals,
                proof_elided: false,
            });
            self.emit(SsaTy::I64, InstKind::ConstInt(0))
        } else {
            self.emit(
                ssa_ty,
                InstKind::Builtin {
                    name: bname,
                    args: avals,
                    proof_elided: false,
                },
            )
        }
    }
}

fn expr_contains_resume(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Resume(_) => true,
        ExprKind::Block(b) => {
            b.stmts.iter().any(|s| match &s.kind {
                StmtKind::Let { init, .. } => expr_contains_resume(init),
                StmtKind::Expr(x) => expr_contains_resume(x),
                StmtKind::Assert { cond, .. } => expr_contains_resume(cond),
                StmtKind::Item(_) => false,
            }) || b.tail.as_deref().is_some_and(expr_contains_resume)
        }
        ExprKind::If { cond, then_br, else_br } => {
            expr_contains_resume(cond)
                || expr_contains_resume(&Expr {
                    kind: ExprKind::Block(then_br.clone()),
                    span: then_br.span,
                })
                || else_br.as_deref().is_some_and(expr_contains_resume)
        }
        ExprKind::Match { arms, .. } => arms.iter().any(|a| expr_contains_resume(&a.body)),
        _ => false,
    }
}
