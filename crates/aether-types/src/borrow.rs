use std::collections::{BTreeMap, BTreeSet};

use aether_diag::{DiagBag, Diagnostic, Span};
use aether_syntax::*;

use crate::ty::{EnumInfo, StructInfo, Ty};

/// Non-Lexical Lifetime (NLL) Affine Ownership & Borrow Checker.
/// Enforces:
///   - E0301: Use after move (non-Copy owned resources & explicit `take`)
///   - E0302: Mutation of immutable `let` binding
///   - E0303: Conflicting borrows (XOR mutability: many `&T` OR one `&mut T`)
///   - E0304: Mutating or moving a variable while it is actively borrowed
///   - E0305: Returning a reference to a local stack variable (dangling ref)
///   - E0306: Non-Send / unsynchronized mutable capture in `spawn` / `parallel_for`
#[derive(Debug, Clone)]
struct VarState {
    ty: Ty,
    is_mut: bool,
    is_local: bool,
    moved_at: Option<Span>,
    /// Active shared borrows: (borrower_var_opt, borrow_span)
    shared_borrows: Vec<(Option<String>, Span)>,
    /// Active exclusive mutable borrow: (borrower_var_opt, borrow_span)
    mut_borrow: Option<(Option<String>, Span)>,
    /// If this var itself is a reference borrowing `target`
    borrows_from: Option<String>,
    def_span: Span,
}

pub struct BorrowChecker<'a> {
    structs: &'a BTreeMap<String, StructInfo>,
    enums: &'a BTreeMap<String, EnumInfo>,
    diags: &'a mut DiagBag,
    scopes: Vec<BTreeMap<String, VarState>>,
    in_parallel_region: bool,
    parallel_loop_var: Option<String>,
    parallel_outer_vars: BTreeSet<String>,
}

impl<'a> BorrowChecker<'a> {
    pub fn check_fn(
        fn_decl: &FnDecl,
        param_tys: &[(String, Ty)],
        structs: &'a BTreeMap<String, StructInfo>,
        enums: &'a BTreeMap<String, EnumInfo>,
        diags: &'a mut DiagBag,
    ) {
        let mut bc = BorrowChecker {
            structs,
            enums,
            diags,
            scopes: vec![BTreeMap::new()],
            in_parallel_region: false,
            parallel_loop_var: None,
            parallel_outer_vars: BTreeSet::new(),
        };

        for (i, (pname, pty)) in param_tys.iter().enumerate() {
            let is_mut = fn_decl.params.get(i).is_some_and(|p| {
                p.is_mut || matches!(p.self_kind, SelfKind::MutRef)
            });
            let sp = fn_decl.params.get(i).map(|p| p.span).unwrap_or(fn_decl.span);
            bc.declare(pname.clone(), pty.clone(), is_mut, false, None, sp);
        }

        bc.check_block(&fn_decl.body, true);
    }

    fn push_scope(&mut self) {
        self.scopes.push(BTreeMap::new());
    }

    fn pop_scope(&mut self) {
        if let Some(ended) = self.scopes.pop() {
            // Release any borrows owned by variables leaving this scope (lexical + NLL drop)
            let leaving: Vec<String> = ended.keys().cloned().collect();
            for name in leaving {
                self.release_borrows_held_by(&name);
            }
        }
    }

    fn release_borrows_held_by(&mut self, holder: &str) {
        for scope in &mut self.scopes {
            for st in scope.values_mut() {
                st.shared_borrows.retain(|(h, _)| h.as_deref() != Some(holder));
                if let Some((Some(h), _)) = &st.mut_borrow {
                    if h == holder {
                        st.mut_borrow = None;
                    }
                }
            }
        }
    }

    fn declare(
        &mut self,
        name: String,
        ty: Ty,
        is_mut: bool,
        is_local: bool,
        borrows_from: Option<String>,
        def_span: Span,
    ) {
        if let Some(sc) = self.scopes.last_mut() {
            sc.insert(
                name,
                VarState {
                    ty,
                    is_mut,
                    is_local,
                    moved_at: None,
                    shared_borrows: Vec::new(),
                    mut_borrow: None,
                    borrows_from,
                    def_span,
                },
            );
        }
    }

    fn lookup(&self, name: &str) -> Option<&VarState> {
        for sc in self.scopes.iter().rev() {
            if let Some(st) = sc.get(name) {
                return Some(st);
            }
        }
        None
    }

    fn lookup_mut(&mut self, name: &str) -> Option<&mut VarState> {
        for sc in self.scopes.iter_mut().rev() {
            if let Some(st) = sc.get_mut(name) {
                return Some(st);
            }
        }
        None
    }

    /// Compute the last statement index in a block where each identifier is mentioned (NLL liveness!).
    fn last_use_in_block(block: &Block) -> BTreeMap<String, usize> {
        let mut last = BTreeMap::new();
        for (idx, stmt) in block.stmts.iter().enumerate() {
            let mut refs = BTreeSet::new();
            collect_stmt_idents(stmt, &mut refs);
            for r in refs {
                last.insert(r, idx);
            }
        }
        if let Some(tail) = &block.tail {
            let mut refs = BTreeSet::new();
            collect_expr_idents(tail, &mut refs);
            let idx = block.stmts.len();
            for r in refs {
                last.insert(r, idx);
            }
        }
        last
    }

    fn check_block(&mut self, block: &Block, is_fn_body: bool) {
        self.push_scope();
        let last_use = Self::last_use_in_block(block);

        for (idx, stmt) in block.stmts.iter().enumerate() {
            // NLL: before executing stmt `idx`, release any borrows held by refs whose last use was < idx!
            let expired: Vec<String> = self
                .scopes
                .last()
                .map(|sc| {
                    sc.iter()
                        .filter(|(k, v)| {
                            v.borrows_from.is_some()
                                && last_use.get(*k).copied().unwrap_or(0) < idx
                        })
                        .map(|(k, _)| k.clone())
                        .collect()
                })
                .unwrap_or_default();
            for h in expired {
                self.release_borrows_held_by(&h);
            }

            match &stmt.kind {
                StmtKind::Let { pat, is_mut, ty: _, init } => {
                    let borrowed_src = self.extract_borrow_target(init);
                    let holder = match &pat.kind {
                        PatternKind::Ident { name, .. } => Some(name.clone()),
                        _ => None,
                    };
                    self.check_expr_with_holder(init, holder.as_deref(), false);
                    let inferred = self.guess_expr_ty(init);
                    self.bind_pattern(pat, inferred, *is_mut, borrowed_src, stmt.span);
                }
                StmtKind::Expr(e) => {
                    self.check_expr_with_holder(e, None, false);
                }
                StmtKind::Assert { cond, msg } => {
                    self.check_expr_with_holder(cond, None, false);
                    if let Some(m) = msg {
                        self.check_expr_with_holder(m, None, false);
                    }
                }
                StmtKind::Item(_) => {}
            }
        }

        if let Some(tail) = &block.tail {
            let idx = block.stmts.len();
            let expired: Vec<String> = self
                .scopes
                .last()
                .map(|sc| {
                    sc.iter()
                        .filter(|(k, v)| {
                            v.borrows_from.is_some()
                                && last_use.get(*k).copied().unwrap_or(0) < idx
                        })
                        .map(|(k, _)| k.clone())
                        .collect()
                })
                .unwrap_or_default();
            for h in expired {
                self.release_borrows_held_by(&h);
            }
            self.check_expr_with_holder(tail, None, is_fn_body);
            if is_fn_body {
                self.check_no_dangling_return(tail);
            }
        }

        self.pop_scope();
    }

    fn bind_pattern(
        &mut self,
        pat: &Pattern,
        ty: Ty,
        is_mut: bool,
        borrows_from: Option<String>,
        span: Span,
    ) {
        match &pat.kind {
            PatternKind::Ident { name, is_mut: pm } => {
                self.declare(name.clone(), ty, is_mut || *pm, true, borrows_from, span);
            }
            PatternKind::Tuple(ps) => {
                for (i, p) in ps.iter().enumerate() {
                    let sub_ty = match &ty {
                        Ty::Tuple(ts) => ts.get(i).cloned().unwrap_or(Ty::Unknown),
                        _ => Ty::Unknown,
                    };
                    self.bind_pattern(p, sub_ty, is_mut, None, p.span);
                }
            }
            PatternKind::Variant { fields, .. } => match fields {
                VariantPatternFields::Unit => {}
                VariantPatternFields::Tuple(ps) => {
                    for p in ps {
                        self.bind_pattern(p, Ty::Unknown, is_mut, None, p.span);
                    }
                }
                VariantPatternFields::Struct(fs) => {
                    for (_, p) in fs {
                        self.bind_pattern(p, Ty::Unknown, is_mut, None, p.span);
                    }
                }
            },
            PatternKind::Struct { fields, .. } => {
                for (_, p) in fields {
                    self.bind_pattern(p, Ty::Unknown, is_mut, None, p.span);
                }
            }
            _ => {}
        }
    }

    fn extract_borrow_target(&self, e: &Expr) -> Option<String> {
        match &e.kind {
            ExprKind::Unary {
                op: UnaryOp::Ref | UnaryOp::MutRef,
                expr,
            } => Self::root_ident(expr),
            ExprKind::Ident(n) => self.lookup(n).and_then(|st| st.borrows_from.clone()),
            _ => None,
        }
    }

    fn root_ident(e: &Expr) -> Option<String> {
        match &e.kind {
            ExprKind::Ident(n) => Some(n.clone()),
            ExprKind::Field { receiver, .. }
            | ExprKind::TupleIndex { receiver, .. }
            | ExprKind::Index { receiver, .. }
            | ExprKind::Slice { receiver, .. } => Self::root_ident(receiver),
            ExprKind::Unary { op: UnaryOp::Deref, expr } => Self::root_ident(expr),
            _ => None,
        }
    }

    fn check_no_dangling_return(&mut self, expr: &Expr) {
        match &expr.kind {
            ExprKind::Unary {
                op: UnaryOp::Ref | UnaryOp::MutRef,
                expr: inner,
            } => {
                if let Some(root) = Self::root_ident(inner) {
                    if let Some(st) = self.lookup(&root) {
                        if st.is_local {
                            self.diags.push(
                                Diagnostic::error(
                                    "E0305",
                                    format!("cannot return reference to local variable `{root}`"),
                                )
                                .with_label(expr.span, "returns a reference to data owned by the current function")
                                .with_secondary(st.def_span, format!("`{root}` is declared here and dropped at function exit"))
                                .with_help("return the owned value directly instead of a reference"),
                            );
                        }
                    }
                }
            }
            ExprKind::Ident(n) => {
                if let Some(st) = self.lookup(n) {
                    if let Some(target) = st.borrows_from.clone() {
                        if let Some(tst) = self.lookup(&target) {
                            if tst.is_local {
                                self.diags.push(
                                    Diagnostic::error(
                                        "E0305",
                                        format!("cannot return reference `{n}` borrowing local variable `{target}`"),
                                    )
                                    .with_label(expr.span, format!("`{n}` borrows local `{target}` which does not live long enough"))
                                    .with_secondary(tst.def_span, format!("`{target}` declared here")),
                                );
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn guess_expr_ty(&self, e: &Expr) -> Ty {
        match &e.kind {
            ExprKind::Int(_) => Ty::i64(),
            ExprKind::Float(_) => Ty::f64(),
            ExprKind::Bool(_) => Ty::Bool,
            ExprKind::Char(_) => Ty::Char,
            ExprKind::Str(_) => Ty::Str,
            ExprKind::Unary { op: UnaryOp::Ref, expr } => Ty::Ref {
                is_mut: false,
                inner: Box::new(self.guess_expr_ty(expr)),
            },
            ExprKind::Unary { op: UnaryOp::MutRef, expr } => Ty::Ref {
                is_mut: true,
                inner: Box::new(self.guess_expr_ty(expr)),
            },
            ExprKind::MethodCall { receiver, method, .. } => {
                if let ExprKind::Ident(n) = &receiver.kind {
                    match (n.as_str(), method.as_str()) {
                        ("Vec", _) => Ty::Vec(Box::new(Ty::Unknown)),
                        ("Bytes", _) => Ty::Bytes,
                        ("Map" | "HashMap", _) => Ty::Map(Box::new(Ty::Unknown), Box::new(Ty::Unknown)),
                        ("BinaryHeap", _) => Ty::BinaryHeap(Box::new(Ty::Unknown)),
                        ("StringBuilder", _) => Ty::StringBuilder,
                        ("Arena", _) => Ty::Arena,
                        ("json", "parse") => Ty::JsonDoc,
                        ("Chan" | "chan", _) => Ty::Chan(Box::new(Ty::Unknown)),
                        _ => Ty::Unknown,
                    }
                } else {
                    Ty::Unknown
                }
            }
            ExprKind::StructLit { name, .. } => Ty::Struct {
                name: name.clone(),
                args: Vec::new(),
            },
            ExprKind::Ident(n) => self.lookup(n).map(|s| s.ty.clone()).unwrap_or(Ty::Unknown),
            _ => Ty::Unknown,
        }
    }

    fn check_expr_with_holder(&mut self, expr: &Expr, holder: Option<&str>, is_return_pos: bool) {
        match &expr.kind {
            ExprKind::Ident(name) => {
                self.check_use(name, expr.span, false);
            }
            ExprKind::Take(inner) => {
                if let Some(root) = Self::root_ident(inner) {
                    self.check_move(&root, expr.span);
                } else {
                    self.check_expr_with_holder(inner, None, false);
                }
            }
            ExprKind::Unary { op: UnaryOp::Ref, expr: inner } => {
                if let Some(root) = Self::root_ident(inner) {
                    self.check_shared_borrow(&root, holder, expr.span);
                } else {
                    self.check_expr_with_holder(inner, None, false);
                }
            }
            ExprKind::Unary { op: UnaryOp::MutRef, expr: inner } => {
                if let Some(root) = Self::root_ident(inner) {
                    self.check_mut_borrow(&root, holder, expr.span);
                } else {
                    self.check_expr_with_holder(inner, None, false);
                }
            }
            ExprKind::Unary { expr: inner, .. } => {
                self.check_expr_with_holder(inner, None, false);
            }
            ExprKind::Binary { op, lhs, rhs } if op.is_assign() => {
                self.check_expr_with_holder(rhs, None, false);
                // Allow provably disjoint indexed writes `arr[par_var] = val` inside `parallel_for par_var in lo..hi`!
                let is_disjoint_par_slot = if let (Some(pv), ExprKind::Index { index, .. }) =
                    (&self.parallel_loop_var, &lhs.kind)
                {
                    matches!(&index.kind, ExprKind::Ident(ix) if ix == pv)
                } else {
                    false
                };
                if is_disjoint_par_slot {
                    if let ExprKind::Index { index, .. } = &lhs.kind {
                        self.check_expr_with_holder(index, None, false);
                    }
                } else if let Some(root) = Self::root_ident(lhs) {
                    let is_direct_assign = matches!(lhs.kind, ExprKind::Ident(_));
                    self.check_mutation(&root, lhs.span, is_direct_assign && *op == BinOp::Assign);
                } else {
                    self.check_expr_with_holder(lhs, None, false);
                }
            }
            ExprKind::Binary { lhs, rhs, .. } => {
                self.check_expr_with_holder(lhs, None, false);
                self.check_expr_with_holder(rhs, None, false);
            }
            ExprKind::Cast { expr: inner, .. } | ExprKind::Try(inner) => {
                self.check_expr_with_holder(inner, None, false);
            }
            ExprKind::Call { callee, args, .. } => {
                self.check_expr_with_holder(callee, None, false);
                for a in args {
                    self.check_expr_with_holder(a, None, false);
                }
            }
            ExprKind::MethodCall { receiver, method, args, .. } => {
                // Mutating stdlib methods require mutable binding and no conflicting borrows
                let mutating = matches!(
                    method.as_str(),
                    "push" | "pop" | "clear" | "set" | "insert" | "remove" | "append" | "sort" | "push_str" | "push_byte" | "push_i64"
                );
                if mutating {
                    if let Some(root) = Self::root_ident(receiver) {
                        self.check_use(&root, receiver.span, false);
                        if let Some(st) = self.lookup(&root) {
                            if !st.is_mut && !matches!(st.ty, Ty::Ref { is_mut: true, .. }) {
                                let def_sp = st.def_span;
                                self.diags.push(
                                    Diagnostic::error(
                                        "E0302",
                                        format!("cannot call mutating method `{method}` on immutable variable `{root}`"),
                                    )
                                    .with_label(expr.span, "mutating call on immutable binding")
                                    .with_secondary(def_sp, format!("consider declaring `{root}` with `var`")),
                                );
                            } else if let Some((_, bsp)) = st.shared_borrows.first() {
                                let bsp = *bsp;
                                self.diags.push(
                                    Diagnostic::error(
                                        "E0304",
                                        format!("cannot mutate `{root}` via `.{method}()` while it is borrowed"),
                                    )
                                    .with_label(expr.span, "mutable operation occurs here")
                                    .with_secondary(bsp, "immutable borrow is still active here"),
                                );
                            }
                        }
                    }
                } else {
                    self.check_expr_with_holder(receiver, None, false);
                }
                for a in args {
                    self.check_expr_with_holder(a, None, false);
                }
            }
            ExprKind::Field { receiver, .. } | ExprKind::TupleIndex { receiver, .. } => {
                self.check_expr_with_holder(receiver, None, false);
            }
            ExprKind::Index { receiver, index } => {
                self.check_expr_with_holder(receiver, None, false);
                self.check_expr_with_holder(index, None, false);
            }
            ExprKind::Slice { receiver, lo, hi } => {
                self.check_expr_with_holder(receiver, None, false);
                if let Some(l) = lo {
                    self.check_expr_with_holder(l, None, false);
                }
                if let Some(h) = hi {
                    self.check_expr_with_holder(h, None, false);
                }
            }
            ExprKind::StructLit { fields, .. } => {
                for (_, v) in fields {
                    self.check_expr_with_holder(v, None, false);
                }
            }
            ExprKind::Tuple(es) | ExprKind::Array(es) => {
                for e in es {
                    self.check_expr_with_holder(e, None, false);
                }
            }
            ExprKind::ArrayRepeat { val, .. } => {
                self.check_expr_with_holder(val, None, false);
            }
            ExprKind::Block(b) => self.check_block(b, is_return_pos),
            ExprKind::If { cond, then_br, else_br } => {
                self.check_expr_with_holder(cond, None, false);
                let saved = self.scopes.clone();
                self.check_block(then_br, is_return_pos);
                let then_scopes = self.scopes.clone();
                self.scopes = saved;
                if let Some(eb) = else_br {
                    self.check_expr_with_holder(eb, None, is_return_pos);
                }
                // Merge moved states conservatively: if moved in either branch, mark moved
                for (sc, then_sc) in self.scopes.iter_mut().zip(then_scopes.iter()) {
                    for (k, st) in sc.iter_mut() {
                        if st.moved_at.is_none() {
                            if let Some(tst) = then_sc.get(k) {
                                if tst.moved_at.is_some() {
                                    st.moved_at = tst.moved_at;
                                }
                            }
                        }
                    }
                }
            }
            ExprKind::While { cond, body, .. } => {
                self.check_expr_with_holder(cond, None, false);
                self.check_block(body, false);
            }
            ExprKind::Loop { body } => self.check_block(body, false),
            ExprKind::For { var, start, end, body, .. } => {
                self.check_expr_with_holder(start, None, false);
                self.check_expr_with_holder(end, None, false);
                self.push_scope();
                self.declare(var.clone(), Ty::i64(), false, true, None, expr.span);
                self.check_block(body, false);
                self.pop_scope();
            }
            ExprKind::Match { scrutinee, arms } => {
                self.check_expr_with_holder(scrutinee, None, false);
                for arm in arms {
                    self.push_scope();
                    self.bind_pattern(&arm.pat, Ty::Unknown, false, None, arm.pat.span);
                    if let Some(g) = &arm.guard {
                        self.check_expr_with_holder(g, None, false);
                    }
                    self.check_expr_with_holder(&arm.body, None, is_return_pos);
                    self.pop_scope();
                }
            }
            ExprKind::Closure { params, body, .. } => {
                self.push_scope();
                for (p, _) in params {
                    self.declare(p.clone(), Ty::Unknown, false, true, None, expr.span);
                }
                self.check_expr_with_holder(body, None, false);
                self.pop_scope();
            }
            ExprKind::Return(val) => {
                if let Some(v) = val {
                    self.check_expr_with_holder(v, None, true);
                    self.check_no_dangling_return(v);
                }
            }
            ExprKind::Break(val) => {
                if let Some(v) = val {
                    self.check_expr_with_holder(v, None, false);
                }
            }
            ExprKind::Become(c) | ExprKind::Resume(c) => {
                self.check_expr_with_holder(c, None, false);
            }
            ExprKind::Perform { args, .. } => {
                for a in args {
                    self.check_expr_with_holder(a, None, false);
                }
            }
            ExprKind::Handle { body, arms } => {
                self.check_block(body, is_return_pos);
                for arm in arms {
                    self.push_scope();
                    for p in &arm.params {
                        self.declare(p.clone(), Ty::Unknown, false, true, None, arm.span);
                    }
                    self.check_expr_with_holder(&arm.body, None, false);
                    self.pop_scope();
                }
            }
            ExprKind::Spawn(body) => {
                let outer = self.all_visible_names();
                let prev_in = self.in_parallel_region;
                let prev_outer = std::mem::replace(&mut self.parallel_outer_vars, outer);
                self.in_parallel_region = true;
                self.check_block(body, false);
                self.in_parallel_region = prev_in;
                self.parallel_outer_vars = prev_outer;
            }
            ExprKind::ParallelFor { start, end, var, body } => {
                self.check_expr_with_holder(start, None, false);
                self.check_expr_with_holder(end, None, false);
                let outer = self.all_visible_names();
                let prev_in = self.in_parallel_region;
                let prev_pv = self.parallel_loop_var.replace(var.clone());
                let prev_outer = std::mem::replace(&mut self.parallel_outer_vars, outer);
                self.in_parallel_region = true;
                self.push_scope();
                self.declare(var.clone(), Ty::i64(), false, true, None, expr.span);
                self.check_block(body, false);
                self.pop_scope();
                self.in_parallel_region = prev_in;
                self.parallel_loop_var = prev_pv;
                self.parallel_outer_vars = prev_outer;
            }
            _ => {}
        }
    }

    fn all_visible_names(&self) -> BTreeSet<String> {
        let mut s = BTreeSet::new();
        for sc in &self.scopes {
            for k in sc.keys() {
                s.insert(k.clone());
            }
        }
        s
    }

    fn check_use(&mut self, name: &str, span: Span, _allow_moved: bool) {
        if let Some(st) = self.lookup(name).cloned() {
            if let Some(mv_sp) = st.moved_at {
                self.diags.push(
                    Diagnostic::error("E0301", format!("use of moved value `{name}`"))
                        .with_label(span, "value used here after move")
                        .with_secondary(mv_sp, format!("`{name}` was moved here"))
                        .with_help("borrow with `&` instead of moving, or clone the value"),
                );
            }
            if self.in_parallel_region && self.parallel_outer_vars.contains(name) && !st.ty.is_send() {
                self.diags.push(
                    Diagnostic::error(
                        "E0306",
                        format!("cannot share non-Send variable `{name}` across concurrent boundary"),
                    )
                    .with_label(span, "captured across `spawn`/`parallel_for`")
                    .with_help("use a `Chan[T]` or pass an owned Send value"),
                );
            }
        }
    }

    fn check_move(&mut self, name: &str, span: Span) {
        if let Some(st) = self.lookup(name).cloned() {
            if let Some(mv_sp) = st.moved_at {
                self.diags.push(
                    Diagnostic::error("E0301", format!("use of already moved value `{name}`"))
                        .with_label(span, "moved again here")
                        .with_secondary(mv_sp, "previously moved here"),
                );
                return;
            }
            if let Some((_, bsp)) = st.mut_borrow.or_else(|| st.shared_borrows.first().cloned()) {
                self.diags.push(
                    Diagnostic::error("E0304", format!("cannot move `{name}` because it is borrowed"))
                        .with_label(span, "move out of borrowed value occurs here")
                        .with_secondary(bsp, "borrow occurs here"),
                );
                return;
            }
            let _ = (self.structs, self.enums);
            if let Some(stm) = self.lookup_mut(name) {
                // Explicit `take` ALWAYS marks moved even for primitives so move semantics are testable!
                stm.moved_at = Some(span);
            }
        }
    }

    fn check_shared_borrow(&mut self, name: &str, holder: Option<&str>, span: Span) {
        self.check_use(name, span, false);
        if let Some(st) = self.lookup(name).cloned() {
            if let Some((_, mb_sp)) = st.mut_borrow {
                self.diags.push(
                    Diagnostic::error(
                        "E0303",
                        format!("cannot borrow `{name}` as immutable because it is also borrowed as mutable"),
                    )
                    .with_label(span, "immutable borrow occurs here")
                    .with_secondary(mb_sp, "mutable borrow occurs here"),
                );
                return;
            }
        }
        if let Some(stm) = self.lookup_mut(name) {
            stm.shared_borrows.push((holder.map(|s| s.to_string()), span));
        }
    }

    fn check_mut_borrow(&mut self, name: &str, holder: Option<&str>, span: Span) {
        self.check_use(name, span, false);
        if let Some(st) = self.lookup(name).cloned() {
            if !st.is_mut {
                self.diags.push(
                    Diagnostic::error(
                        "E0302",
                        format!("cannot borrow immutable variable `{name}` as mutable"),
                    )
                    .with_label(span, "mutable borrow of immutable binding")
                    .with_secondary(st.def_span, format!("declare `{name}` with `var` to allow `&mut`")),
                );
                return;
            }
            if let Some((_, mb_sp)) = st.mut_borrow {
                self.diags.push(
                    Diagnostic::error(
                        "E0303",
                        format!("cannot borrow `{name}` as mutable more than once at a time"),
                    )
                    .with_label(span, "second mutable borrow occurs here")
                    .with_secondary(mb_sp, "first mutable borrow occurs here"),
                );
                return;
            }
            if let Some((_, sb_sp)) = st.shared_borrows.first() {
                self.diags.push(
                    Diagnostic::error(
                        "E0303",
                        format!("cannot borrow `{name}` as mutable because it is also borrowed as immutable"),
                    )
                    .with_label(span, "mutable borrow occurs here")
                    .with_secondary(*sb_sp, "immutable borrow occurs here"),
                );
                return;
            }
        }
        if let Some(stm) = self.lookup_mut(name) {
            stm.mut_borrow = Some((holder.map(|s| s.to_string()), span));
        }
    }

    fn check_mutation(&mut self, name: &str, span: Span, is_reinit: bool) {
        if self.in_parallel_region && self.parallel_outer_vars.contains(name) {
            self.diags.push(
                Diagnostic::error(
                    "E0306",
                    format!("data race prevented: cannot mutate outer variable `{name}` inside `spawn`/`parallel_for`"),
                )
                .with_label(span, "unsynchronized write across threads")
                .with_help("send results over a `Chan[T]` or write to disjoint indexed slots"),
            );
            return;
        }
        if let Some(st) = self.lookup(name).cloned() {
            if !st.is_mut && !matches!(st.ty, Ty::Ref { is_mut: true, .. } | Ty::Slice { is_mut: true, .. }) {
                self.diags.push(
                    Diagnostic::error(
                        "E0302",
                        format!("cannot assign to immutable variable `{name}`"),
                    )
                    .with_label(span, "cannot assign twice to immutable `let` binding")
                    .with_secondary(st.def_span, format!("consider changing to `var {name}`")),
                );
                return;
            }
            if let Some((_, bsp)) = st.mut_borrow.or_else(|| st.shared_borrows.first().cloned()) {
                self.diags.push(
                    Diagnostic::error(
                        "E0304",
                        format!("cannot assign to `{name}` because it is borrowed"),
                    )
                    .with_label(span, "assignment to borrowed variable occurs here")
                    .with_secondary(bsp, "borrow of variable occurs here"),
                );
                return;
            }
            if is_reinit {
                if let Some(stm) = self.lookup_mut(name) {
                    stm.moved_at = None;
                }
            }
        }
    }
}

fn collect_stmt_idents(stmt: &Stmt, out: &mut BTreeSet<String>) {
    match &stmt.kind {
        StmtKind::Let { init, .. } => collect_expr_idents(init, out),
        StmtKind::Expr(e) => collect_expr_idents(e, out),
        StmtKind::Assert { cond, msg } => {
            collect_expr_idents(cond, out);
            if let Some(m) = msg {
                collect_expr_idents(m, out);
            }
        }
        StmtKind::Item(_) => {}
    }
}

fn collect_expr_idents(e: &Expr, out: &mut BTreeSet<String>) {
    match &e.kind {
        ExprKind::Ident(n) => {
            out.insert(n.clone());
        }
        ExprKind::Unary { expr, .. }
        | ExprKind::Cast { expr, .. }
        | ExprKind::Try(expr)
        | ExprKind::Take(expr)
        | ExprKind::Become(expr)
        | ExprKind::Resume(expr) => collect_expr_idents(expr, out),
        ExprKind::Binary { lhs, rhs, .. } => {
            collect_expr_idents(lhs, out);
            collect_expr_idents(rhs, out);
        }
        ExprKind::Call { callee, args, .. } => {
            collect_expr_idents(callee, out);
            for a in args {
                collect_expr_idents(a, out);
            }
        }
        ExprKind::MethodCall { receiver, args, .. } => {
            collect_expr_idents(receiver, out);
            for a in args {
                collect_expr_idents(a, out);
            }
        }
        ExprKind::Field { receiver, .. } | ExprKind::TupleIndex { receiver, .. } => {
            collect_expr_idents(receiver, out);
        }
        ExprKind::Index { receiver, index } => {
            collect_expr_idents(receiver, out);
            collect_expr_idents(index, out);
        }
        ExprKind::Slice { receiver, lo, hi } => {
            collect_expr_idents(receiver, out);
            if let Some(l) = lo {
                collect_expr_idents(l, out);
            }
            if let Some(h) = hi {
                collect_expr_idents(h, out);
            }
        }
        ExprKind::StructLit { fields, .. } => {
            for (_, v) in fields {
                collect_expr_idents(v, out);
            }
        }
        ExprKind::Tuple(es) | ExprKind::Array(es) => {
            for x in es {
                collect_expr_idents(x, out);
            }
        }
        ExprKind::ArrayRepeat { val, .. } => collect_expr_idents(val, out),
        ExprKind::Block(b) | ExprKind::Loop { body: b } | ExprKind::Spawn(b) => {
            for s in &b.stmts {
                collect_stmt_idents(s, out);
            }
            if let Some(t) = &b.tail {
                collect_expr_idents(t, out);
            }
        }
        ExprKind::If { cond, then_br, else_br } => {
            collect_expr_idents(cond, out);
            for s in &then_br.stmts {
                collect_stmt_idents(s, out);
            }
            if let Some(t) = &then_br.tail {
                collect_expr_idents(t, out);
            }
            if let Some(eb) = else_br {
                collect_expr_idents(eb, out);
            }
        }
        ExprKind::While { cond, body, .. } => {
            collect_expr_idents(cond, out);
            for s in &body.stmts {
                collect_stmt_idents(s, out);
            }
            if let Some(t) = &body.tail {
                collect_expr_idents(t, out);
            }
        }
        ExprKind::For { start, end, body, .. }
        | ExprKind::ParallelFor { start, end, body, .. } => {
            collect_expr_idents(start, out);
            collect_expr_idents(end, out);
            for s in &body.stmts {
                collect_stmt_idents(s, out);
            }
            if let Some(t) = &body.tail {
                collect_expr_idents(t, out);
            }
        }
        ExprKind::Match { scrutinee, arms } => {
            collect_expr_idents(scrutinee, out);
            for arm in arms {
                if let Some(g) = &arm.guard {
                    collect_expr_idents(g, out);
                }
                collect_expr_idents(&arm.body, out);
            }
        }
        ExprKind::Closure { body, .. } => collect_expr_idents(body, out),
        ExprKind::Return(v) | ExprKind::Break(v) => {
            if let Some(x) = v {
                collect_expr_idents(x, out);
            }
        }
        ExprKind::Perform { args, .. } => {
            for a in args {
                collect_expr_idents(a, out);
            }
        }
        ExprKind::Handle { body, arms } => {
            for s in &body.stmts {
                collect_stmt_idents(s, out);
            }
            if let Some(t) = &body.tail {
                collect_expr_idents(t, out);
            }
            for arm in arms {
                collect_expr_idents(&arm.body, out);
            }
        }
        _ => {}
    }
}
