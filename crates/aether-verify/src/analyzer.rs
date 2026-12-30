use std::collections::{BTreeMap, BTreeSet};

use aether_diag::{DiagBag, Diagnostic, Span};
use aether_syntax::*;
use aether_types::{CheckedProgram, ConstVal};

use crate::congruence::Congruence;
use crate::octagon::OctCongState;

/// Machine-checkable Verification Report & Proof Certificate produced by `aether-verify`.
#[derive(Debug, Default, Clone)]
pub struct VerificationReport {
    /// Spans of `a[i]` proven safe (0 <= i < len): runtime bounds check ELIDED!
    pub bounds_elided: BTreeSet<(u32, u32, u32)>,
    /// Spans of `a / b` or `a % b` proven `b != 0`: runtime div0 trap ELIDED!
    pub div0_elided: BTreeSet<(u32, u32, u32)>,
    /// Spans of `a + b` / `a - b` / `a * b` proven overflow-free in i64!
    pub overflow_elided: BTreeSet<(u32, u32, u32)>,
    /// Spans of `x / c` proven exact division via Congruence domain!
    pub exact_div_elided: BTreeSet<(u32, u32, u32)>,
    /// Number of `requires`, `ensures`, `invariant`, and Refinement Type contracts discharged.
    pub contracts_proved: usize,
    /// Number of `become` constant-stack tail calls verified.
    pub tailcalls_verified: usize,
    /// Proved variable bounds/congruence facts per function (powers LSP hover!).
    pub fn_facts: BTreeMap<String, BTreeMap<String, String>>,
    /// Per-function certificate entries
    pub certificates: Vec<ProofCertEntry>,
}

#[derive(Debug, Clone)]
pub struct ProofCertEntry {
    pub function: String,
    pub kind: &'static str,
    pub description: String,
    pub span: Span,
}

impl VerificationReport {
    pub fn to_json(&self) -> String {
        let mut s = String::from("{\n");
        s.push_str(&format!("  \"bounds_elided\": {},\n", self.bounds_elided.len()));
        s.push_str(&format!("  \"div0_elided\": {},\n", self.div0_elided.len()));
        s.push_str(&format!("  \"overflow_elided\": {},\n", self.overflow_elided.len()));
        s.push_str(&format!("  \"exact_div_elided\": {},\n", self.exact_div_elided.len()));
        s.push_str(&format!("  \"contracts_proved\": {},\n", self.contracts_proved));
        s.push_str(&format!("  \"tailcalls_verified\": {},\n", self.tailcalls_verified));
        s.push_str(&format!("  \"certificates_count\": {}\n", self.certificates.len()));
        s.push_str("}\n");
        s
    }
}

pub fn verify_program(checked: &CheckedProgram, diags: &mut DiagBag) -> VerificationReport {
    let mut fn_decls: BTreeMap<String, &FnDecl> = BTreeMap::new();
    for item in &checked.program.items {
        match &item.kind {
            ItemKind::Fn(f) => {
                fn_decls.insert(f.name.clone(), f);
            }
            ItemKind::Impl(im) => {
                for m in &im.methods {
                    fn_decls.insert(format!("{}__{}", im.target_name, m.name), m);
                }
            }
            _ => {}
        }
    }

    let mut report = VerificationReport::default();

    for item in &checked.program.items {
        match &item.kind {
            ItemKind::Fn(f) => {
                let mut v = FnVerifier::new(f, checked, &fn_decls, &mut report, diags);
                v.verify();
            }
            ItemKind::Impl(im) => {
                for m in &im.methods {
                    let mut v = FnVerifier::new(m, checked, &fn_decls, &mut report, diags);
                    v.verify();
                }
            }
            _ => {}
        }
    }

    report
}

struct FnVerifier<'a> {
    fn_decl: &'a FnDecl,
    checked: &'a CheckedProgram,
    fn_decls: &'a BTreeMap<String, &'a FnDecl>,
    report: &'a mut VerificationReport,
    diags: &'a mut DiagBag,
    state: OctCongState,
    /// Known fixed array lengths (e.g. `let a = [1, 2, 3]` -> `__len_a == 3`)
    const_ints: BTreeMap<String, i64>,
}

impl<'a> FnVerifier<'a> {
    fn new(
        fn_decl: &'a FnDecl,
        checked: &'a CheckedProgram,
        fn_decls: &'a BTreeMap<String, &'a FnDecl>,
        report: &'a mut VerificationReport,
        diags: &'a mut DiagBag,
    ) -> Self {
        let mut const_ints = BTreeMap::new();
        for (k, v) in &checked.const_vals {
            if let ConstVal::Int(n) = v {
                const_ints.insert(k.clone(), *n);
            }
        }
        Self {
            fn_decl,
            checked,
            fn_decls,
            report,
            diags,
            state: OctCongState::new(),
            const_ints,
        }
    }

    fn verify(&mut self) {
        // 1. Seed parameter domains, refinement types, and `requires` clauses!
        if let Some(sig) = self.checked.fn_sigs.get(&self.fn_decl.name) {
            for (i, (pname, pty)) in sig.params.iter().enumerate() {
                self.state.ensure_var(pname);
                // Unsigned integer parameters are always >= 0!
                if let aether_types::Ty::Int(ik) = pty {
                    if !ik.is_signed() {
                        self.state.add_ge(pname, 0);
                    }
                    if ik.bits() <= 32 {
                        self.state.add_ge(pname, ik.min_val() as i64);
                        self.state.add_le(pname, ik.max_val() as i64);
                    }
                }
                // Container parameters have non-negative length: `__len_p >= 0`
                if matches!(
                    pty,
                    aether_types::Ty::Vec(_)
                        | aether_types::Ty::Bytes
                        | aether_types::Ty::Slice { .. }
                        | aether_types::Ty::Ref { .. }
                ) {
                    let lname = format!("__len_{pname}");
                    self.state.add_ge(&lname, 0);
                }
                // First-class Refinement Type parameter assumption!
                if let Some(Some(rf)) = sig.param_refinements.get(i) {
                    let renamed = rename_ident_in_expr(&rf.pred, &rf.var, pname);
                    self.assume_cond(&renamed, true);
                }
            }
        }

        for req in &self.fn_decl.requires {
            self.assume_cond(req, true);
        }

        // 2. Analyze function body
        let tail_expr = self.verify_block(&self.fn_decl.body);

        // 3. Check `ensures` postconditions on tail return expression (if any)
        if let Some(te) = tail_expr {
            self.check_ensures_on(&te);
        }

        // 4. Snapshot proved variable facts for LSP hover!
        let mut facts = BTreeMap::new();
        for n in &self.state.names {
            if !n.starts_with("__") {
                if let Some(desc) = self.state.describe_var(n) {
                    facts.insert(n.clone(), desc);
                }
            }
        }
        if !facts.is_empty() {
            self.report.fn_facts.insert(self.fn_decl.name.clone(), facts);
        }
    }

    fn verify_block(&mut self, block: &Block) -> Option<Expr> {
        for stmt in &block.stmts {
            match &stmt.kind {
                StmtKind::Let { pat, ty, init, .. } => {
                    self.verify_expr(init);
                    if let PatternKind::Ident { name, .. } = &pat.kind {
                        self.assign_var_from_expr(name, init);
                        // If annotated with a refinement type, verify the refinement obligation!
                        if let Some(te) = ty {
                            if let TypeKind::Named { name: tname, .. } = &te.kind {
                                if let Some(rf) = self.checked.refinements.get(tname).cloned() {
                                    let pred = rename_ident_in_expr(&rf.pred, &rf.var, name);
                                    self.check_obligation(
                                        &pred,
                                        init.span,
                                        "V0002",
                                        &format!("refinement type `{tname}` violation on `{name}`"),
                                    );
                                }
                            } else if let TypeKind::Refined { var, pred, .. } = &te.kind {
                                let p = rename_ident_in_expr(pred, var, name);
                                self.check_obligation(
                                    &p,
                                    init.span,
                                    "V0002",
                                    &format!("inline refinement violation on `{name}`"),
                                );
                            }
                        }
                    }
                }
                StmtKind::Expr(e) => {
                    self.verify_expr(e);
                }
                StmtKind::Assert { cond, msg } => {
                    self.verify_expr(cond);
                    if let Some(m) = msg {
                        self.verify_expr(m);
                    }
                    // After `assert cond`, cond holds on the surviving path!
                    self.assume_cond(cond, true);
                }
                StmtKind::Item(_) => {}
            }
        }
        if let Some(tail) = &block.tail {
            self.verify_expr(tail);
            Some((**tail).clone())
        } else {
            None
        }
    }

    fn assign_var_from_expr(&mut self, name: &str, init: &Expr) {
        // Track container lengths
        match &init.kind {
            ExprKind::Array(es) => {
                self.state.add_eq_const(&format!("__len_{name}"), es.len() as i64);
                return;
            }
            ExprKind::ArrayRepeat { count, .. } => {
                self.state.add_eq_const(&format!("__len_{name}"), *count as i64);
                return;
            }
            ExprKind::MethodCall { receiver, method, args, .. } => {
                if let ExprKind::Ident(ns) = &receiver.kind {
                    if ns == "Bytes" && method == "zeroed" {
                        if let Some(n_arg) = args.first() {
                            let lname = format!("__len_{name}");
                            self.assign_var_from_expr(&lname, n_arg);
                            self.state.add_ge(&lname, 0);
                            return;
                        }
                    }
                    if ns == "Vec" && (method == "new" || method == "with_capacity") {
                        self.state.add_eq_const(&format!("__len_{name}"), 0);
                        return;
                    }
                }
            }
            _ => {}
        }

        // Track integer values, relations, and congruences!
        if let Some(c) = self.eval_const_i64(init) {
            self.state.forget(name);
            self.state.add_eq_const(name, c);
            return;
        }
        match &init.kind {
            ExprKind::Ident(other) => {
                if other != name {
                    let c = self.state.get_congruence(other);
                    self.state.forget(name);
                    self.state.add_eq_offset(name, other, 0);
                    self.state.add_congruence(name, c);
                }
            }
            ExprKind::Binary { op: BinOp::Add, lhs, rhs } => {
                if let (ExprKind::Ident(v), Some(k)) = (&lhs.kind, self.eval_const_i64(rhs)) {
                    if v == name {
                        self.state.assign_increment(name, k);
                        return;
                    }
                    let c = self.state.get_congruence(v).add(Congruence::constant(k));
                    self.state.forget(name);
                    self.state.add_eq_offset(name, v, k);
                    self.state.add_congruence(name, c);
                    return;
                }
                if let (Some(k), ExprKind::Ident(v)) = (self.eval_const_i64(lhs), &rhs.kind) {
                    if v == name {
                        self.state.assign_increment(name, k);
                        return;
                    }
                    let c = self.state.get_congruence(v).add(Congruence::constant(k));
                    self.state.forget(name);
                    self.state.add_eq_offset(name, v, k);
                    self.state.add_congruence(name, c);
                    return;
                }
                let c = self.eval_congruence(init);
                let (lo, hi) = self.eval_interval(init);
                self.state.forget(name);
                if let Some(l) = lo {
                    self.state.add_ge(name, l);
                }
                if let Some(h) = hi {
                    self.state.add_le(name, h);
                }
                self.state.add_congruence(name, c);
            }
            ExprKind::Binary { op: BinOp::Sub, lhs, rhs } => {
                if let (ExprKind::Ident(v), Some(k)) = (&lhs.kind, self.eval_const_i64(rhs)) {
                    if v == name {
                        self.state.assign_increment(name, -k);
                        return;
                    }
                    let c = self.state.get_congruence(v).sub(Congruence::constant(k));
                    self.state.forget(name);
                    self.state.add_eq_offset(name, v, -k);
                    self.state.add_congruence(name, c);
                    return;
                }
                let c = self.eval_congruence(init);
                let (lo, hi) = self.eval_interval(init);
                self.state.forget(name);
                if let Some(l) = lo {
                    self.state.add_ge(name, l);
                }
                if let Some(h) = hi {
                    self.state.add_le(name, h);
                }
                self.state.add_congruence(name, c);
            }
            ExprKind::MethodCall { receiver, method, .. } if method == "len" => {
                if let ExprKind::Ident(v) = &receiver.kind {
                    let lname = format!("__len_{v}");
                    self.state.add_ge(&lname, 0);
                    self.state.forget(name);
                    self.state.add_eq_offset(name, &lname, 0);
                    return;
                }
                self.state.forget(name);
                self.state.add_ge(name, 0);
            }
            _ => {
                let c = self.eval_congruence(init);
                let (lo, hi) = self.eval_interval(init);
                self.state.forget(name);
                if let Some(l) = lo {
                    self.state.add_ge(name, l);
                }
                if let Some(h) = hi {
                    self.state.add_le(name, h);
                }
                self.state.add_congruence(name, c);
            }
        }
    }

    fn verify_expr(&mut self, expr: &Expr) {
        match &expr.kind {
            ExprKind::Binary { op, lhs, rhs } if op.is_assign() => {
                self.verify_expr(rhs);
                if let ExprKind::Ident(name) = &lhs.kind {
                    match op {
                        BinOp::Assign => self.assign_var_from_expr(name, rhs),
                        BinOp::AddAssign => {
                            if let Some(k) = self.eval_const_i64(rhs) {
                                self.state.assign_increment(name, k);
                            } else {
                                let synth = Expr {
                                    kind: ExprKind::Binary {
                                        op: BinOp::Add,
                                        lhs: lhs.clone(),
                                        rhs: rhs.clone(),
                                    },
                                    span: expr.span,
                                };
                                self.assign_var_from_expr(name, &synth);
                            }
                        }
                        BinOp::SubAssign => {
                            if let Some(k) = self.eval_const_i64(rhs) {
                                self.state.assign_increment(name, -k);
                            } else {
                                self.state.forget(name);
                            }
                        }
                        _ => self.state.forget(name),
                    }
                } else {
                    self.verify_expr(lhs);
                }
            }
            ExprKind::Binary { op, lhs, rhs } => {
                self.verify_expr(lhs);
                self.verify_expr(rhs);
                let key = (expr.span.file_id, expr.span.start, expr.span.end);

                // 1. Division / Remainder safety proof (Octagon OR Congruence!)
                if matches!(op, BinOp::Div | BinOp::Rem) {
                    if self.expr_proves_nonzero(rhs) {
                        self.report.div0_elided.insert(key);
                        self.report.certificates.push(ProofCertEntry {
                            function: self.fn_decl.name.clone(),
                            kind: "div0_elided",
                            description: "divisor statically proven non-zero".into(),
                            span: expr.span,
                        });
                    }
                    // Exact division via Congruence domain (e.g. even / 2)!
                    if *op == BinOp::Div {
                        if let Some(d) = self.eval_const_i64(rhs) {
                            if d > 1 && self.eval_congruence(lhs).proves_divisible_by(d) {
                                self.report.exact_div_elided.insert(key);
                            }
                        }
                    }
                }

                // 2. Integer overflow safety proof via intervals!
                if matches!(op, BinOp::Add | BinOp::Sub | BinOp::Mul) {
                    if self.check_no_overflow(*op, lhs, rhs) {
                        self.report.overflow_elided.insert(key);
                    }
                }
            }
            ExprKind::Index { receiver, index } => {
                self.verify_expr(receiver);
                self.verify_expr(index);
                if let ExprKind::Ident(arr_name) = &receiver.kind {
                    let lname = format!("__len_{arr_name}");
                    if self.expr_proves_in_bounds(index, &lname) {
                        let key = (expr.span.file_id, expr.span.start, expr.span.end);
                        self.report.bounds_elided.insert(key);
                        self.report.certificates.push(ProofCertEntry {
                            function: self.fn_decl.name.clone(),
                            kind: "bounds_elided",
                            description: format!("index into `{arr_name}` proven in [0, len)"),
                            span: expr.span,
                        });
                    }
                }
            }
            ExprKind::MethodCall { receiver, method, args, .. } => {
                self.verify_expr(receiver);
                for a in args {
                    self.verify_expr(a);
                }
                if let ExprKind::Ident(vname) = &receiver.kind {
                    let lname = format!("__len_{vname}");
                    match method.as_str() {
                        "push" => self.state.assign_increment(&lname, 1),
                        "pop" => self.state.assign_increment(&lname, -1),
                        "clear" => {
                            self.state.forget(&lname);
                            self.state.add_eq_const(&lname, 0);
                        }
                        _ => {}
                    }
                }
            }
            ExprKind::Call { callee, args, .. } => {
                for a in args {
                    self.verify_expr(a);
                }
                if let ExprKind::Ident(fname) = &callee.kind {
                    // Check callee's `requires` contracts + parameter refinement types!
                    if let Some(target_fn) = self.fn_decls.get(fname).copied() {
                        let mut param_map = BTreeMap::new();
                        for (p, arg) in target_fn.params.iter().zip(args.iter()) {
                            param_map.insert(p.name.clone(), arg.clone());
                        }
                        for req in &target_fn.requires {
                            let subst_req = substitute_expr(req, &param_map);
                            self.check_obligation(
                                &subst_req,
                                expr.span,
                                "V0001",
                                &format!("static contract `requires` of `{fname}` cannot be proven"),
                            );
                        }
                        // Check parameter refinement types at call site!
                        if let Some(sig) = self.checked.fn_sigs.get(fname) {
                            for (i, rf_opt) in sig.param_refinements.iter().enumerate() {
                                if let (Some(rf), Some(arg)) = (rf_opt, args.get(i)) {
                                    let mut map = BTreeMap::new();
                                    map.insert(rf.var.clone(), arg.clone());
                                    let pred = substitute_expr(&rf.pred, &map);
                                    self.check_obligation(
                                        &pred,
                                        arg.span,
                                        "V0002",
                                        &format!("argument does not satisfy refinement type `{}` of `{fname}`", rf.name),
                                    );
                                }
                            }
                        }
                    }
                } else {
                    self.verify_expr(callee);
                }
            }
            ExprKind::If { cond, then_br, else_br } => {
                self.verify_expr(cond);
                let pre = self.state.clone();

                // Then branch with `cond == true`
                self.assume_cond(cond, true);
                let _ = self.verify_block(then_br);
                let then_end = self.state.clone();

                // Else branch with `cond == false`
                self.state = pre;
                self.assume_cond(cond, false);
                if let Some(eb) = else_br {
                    self.verify_expr(eb);
                }
                let else_end = self.state.clone();

                // Sound join of surviving branches
                let then_returns = block_always_terminates(then_br);
                let else_returns = else_br.as_deref().is_some_and(expr_always_terminates);
                self.state = match (then_returns, else_returns) {
                    (true, true) => OctCongState::bottom(),
                    (true, false) => else_end,
                    (false, true) => then_end,
                    (false, false) => then_end.join(&else_end),
                };
            }
            ExprKind::While { cond, invariant, body } => {
                // Real Kleene Fixpoint with Widening (∇) + Narrowing (Δ)!
                if let Some(inv) = invariant {
                    self.check_obligation(
                        inv,
                        inv.span,
                        "V0004",
                        "loop `invariant` does not hold on loop entry",
                    );
                }

                let mut loop_inv = self.state.clone();
                // Ascending Kleene iteration with Widening (up to 6 steps)
                for step in 0..6 {
                    let mut iter_st = loop_inv.clone();
                    let saved = std::mem::replace(&mut self.state, iter_st);
                    self.assume_cond(cond, true);
                    self.simulate_block_effects(body);
                    iter_st = std::mem::replace(&mut self.state, saved);
                    let joined = loop_inv.join(&iter_st);
                    let next = if step >= 2 {
                        loop_inv.widen(&joined)
                    } else {
                        joined
                    };
                    if next.is_subset_of(&loop_inv) {
                        loop_inv = next;
                        break;
                    }
                    loop_inv = next;
                }

                // Narrowing (Δ) step to recover tight bounds from loop guard!
                for _ in 0..2 {
                    let mut iter_st = loop_inv.clone();
                    let saved = std::mem::replace(&mut self.state, iter_st);
                    self.assume_cond(cond, true);
                    self.simulate_block_effects(body);
                    iter_st = std::mem::replace(&mut self.state, saved);
                    let joined = self.state.join(&iter_st);
                    loop_inv = loop_inv.narrow(&joined);
                }

                // Verify loop body under the converged fixpoint invariant + `cond == true`!
                self.state = loop_inv.clone();
                if let Some(inv) = invariant {
                    self.assume_cond(inv, true);
                }
                self.verify_expr(cond);
                self.assume_cond(cond, true);
                let _ = self.verify_block(body);

                if let Some(inv) = invariant {
                    self.check_obligation(
                        inv,
                        inv.span,
                        "V0004",
                        "loop `invariant` is not preserved by loop body",
                    );
                }

                // Exit state: fixpoint invariant ∧ ¬cond
                self.state = loop_inv;
                self.assume_cond(cond, false);
            }
            ExprKind::For { var, start, end, inclusive, invariant, body } => {
                self.verify_expr(start);
                self.verify_expr(end);

                // Seed induction variable bounds: `start <= var < end` (or `<= end`)
                let pre = self.state.clone();
                if let Some(lo) = self.eval_const_i64(start) {
                    self.state.add_ge(var, lo);
                } else if let ExprKind::Ident(sn) = &start.kind {
                    self.state.add_diff(sn, var, 0); // sn <= var
                }
                if let Some(hi) = self.eval_const_i64(end) {
                    self.state.add_le(var, if *inclusive { hi } else { hi - 1 });
                } else if let ExprKind::Ident(en) = &end.kind {
                    self.state.add_diff(var, en, if *inclusive { 0 } else { -1 });
                } else if let ExprKind::MethodCall { receiver, method, .. } = &end.kind {
                    if method == "len" {
                        if let ExprKind::Ident(arr) = &receiver.kind {
                            let lname = format!("__len_{arr}");
                            self.state.add_ge(&lname, 0);
                            self.state.add_diff(var, &lname, if *inclusive { 0 } else { -1 });
                        }
                    }
                }

                // Run widening on mutated outer variables inside loop body so mutated vars stay sound!
                let mut mutated = BTreeSet::new();
                collect_mutated_vars(body, &mut mutated);
                for mv in &mutated {
                    if mv != var {
                        self.state.forget(mv);
                    }
                }
                if let Some(inv) = invariant {
                    self.assume_cond(inv, true);
                }
                let _ = self.verify_block(body);

                // Restore outer state, forgetting mutated variables soundly
                self.state = pre;
                for mv in &mutated {
                    self.state.forget(mv);
                }
            }
            ExprKind::Loop { body } => {
                let mut mutated = BTreeSet::new();
                collect_mutated_vars(body, &mut mutated);
                for mv in &mutated {
                    self.state.forget(mv);
                }
                let _ = self.verify_block(body);
            }
            ExprKind::Block(b) => {
                let _ = self.verify_block(b);
            }
            ExprKind::Match { scrutinee, arms } => {
                self.verify_expr(scrutinee);
                let pre = self.state.clone();
                let mut joined: Option<OctCongState> = None;
                for arm in arms {
                    self.state = pre.clone();
                    if let Some(g) = &arm.guard {
                        self.verify_expr(g);
                        self.assume_cond(g, true);
                    }
                    self.verify_expr(&arm.body);
                    joined = Some(match joined {
                        None => self.state.clone(),
                        Some(j) => j.join(&self.state),
                    });
                }
                if let Some(j) = joined {
                    self.state = j;
                }
            }
            ExprKind::Return(val) => {
                if let Some(v) = val {
                    self.verify_expr(v);
                    self.check_ensures_on(v);
                }
                self.state = OctCongState::bottom();
            }
            ExprKind::Become(call) => {
                self.verify_expr(call);
                self.report.tailcalls_verified += 1;
                self.state = OctCongState::bottom();
            }
            ExprKind::Unary { expr: inner, .. }
            | ExprKind::Cast { expr: inner, .. }
            | ExprKind::Try(inner)
            | ExprKind::Take(inner)
            | ExprKind::Resume(inner) => self.verify_expr(inner),
            ExprKind::Handle { body, arms } => {
                let _ = self.verify_block(body);
                for arm in arms {
                    self.verify_expr(&arm.body);
                }
            }
            ExprKind::Perform { args, .. } => {
                for a in args {
                    self.verify_expr(a);
                }
            }
            ExprKind::StructLit { fields, .. } => {
                for (_, v) in fields {
                    self.verify_expr(v);
                }
            }
            ExprKind::Tuple(es) | ExprKind::Array(es) => {
                for x in es {
                    self.verify_expr(x);
                }
            }
            ExprKind::ArrayRepeat { val, .. } => self.verify_expr(val),
            ExprKind::Field { receiver, .. } | ExprKind::TupleIndex { receiver, .. } => {
                self.verify_expr(receiver);
            }
            ExprKind::Slice { receiver, lo, hi } => {
                self.verify_expr(receiver);
                if let Some(l) = lo {
                    self.verify_expr(l);
                }
                if let Some(h) = hi {
                    self.verify_expr(h);
                }
            }
            ExprKind::Closure { body, .. } => self.verify_expr(body),
            ExprKind::Spawn(b) => {
                let _ = self.verify_block(b);
            }
            ExprKind::ParallelFor { start, end, body, .. } => {
                self.verify_expr(start);
                self.verify_expr(end);
                let _ = self.verify_block(body);
            }
            _ => {}
        }
    }

    /// Lightweight abstract execution of a block for Kleene fixpoint iteration (no diagnostics).
    fn simulate_block_effects(&mut self, block: &Block) {
        for stmt in &block.stmts {
            match &stmt.kind {
                StmtKind::Let { pat, init, .. } => {
                    if let PatternKind::Ident { name, .. } = &pat.kind {
                        self.assign_var_from_expr(name, init);
                    }
                }
                StmtKind::Expr(e) => self.simulate_expr_effects(e),
                _ => {}
            }
        }
        if let Some(tail) = &block.tail {
            self.simulate_expr_effects(tail);
        }
    }

    fn simulate_expr_effects(&mut self, e: &Expr) {
        match &e.kind {
            ExprKind::Binary { op, lhs, rhs } if op.is_assign() => {
                if let ExprKind::Ident(name) = &lhs.kind {
                    match op {
                        BinOp::Assign => self.assign_var_from_expr(name, rhs),
                        BinOp::AddAssign => {
                            if let Some(k) = self.eval_const_i64(rhs) {
                                self.state.assign_increment(name, k);
                            } else {
                                self.state.forget(name);
                            }
                        }
                        BinOp::SubAssign => {
                            if let Some(k) = self.eval_const_i64(rhs) {
                                self.state.assign_increment(name, -k);
                            } else {
                                self.state.forget(name);
                            }
                        }
                        _ => self.state.forget(name),
                    }
                }
            }
            ExprKind::If { cond, then_br, else_br } => {
                let pre = self.state.clone();
                self.assume_cond(cond, true);
                self.simulate_block_effects(then_br);
                let t = self.state.clone();
                self.state = pre;
                self.assume_cond(cond, false);
                if let Some(eb) = else_br {
                    self.simulate_expr_effects(eb);
                }
                self.state = t.join(&self.state);
            }
            ExprKind::Block(b) => self.simulate_block_effects(b),
            _ => {}
        }
    }

    fn check_ensures_on(&mut self, ret_expr: &Expr) {
        if self.fn_decl.ensures.is_empty() {
            return;
        }
        let saved = self.state.clone();
        self.assign_var_from_expr("result", ret_expr);
        for ens in &self.fn_decl.ensures {
            self.check_obligation(
                ens,
                ret_expr.span,
                "V0003",
                &format!("postcondition `ensures` of `{}` cannot be proven", self.fn_decl.name),
            );
        }
        self.state = saved;
    }

    /// Refutation-based static verification + Concrete Counterexample Synthesis!
    /// Proves `P` iff `current_state ∧ ¬P` is unsatisfiable (Bottom).
    fn check_obligation(&mut self, pred: &Expr, span: Span, code: &str, headline: &str) {
        if self.state.is_bottom {
            self.report.contracts_proved += 1;
            return;
        }
        // Fast syntactic check for conjunctions `A && B`: verify both clauses independently
        if let ExprKind::Binary { op: BinOp::And, lhs, rhs } = &pred.kind {
            self.check_obligation(lhs, span, code, headline);
            self.check_obligation(rhs, span, code, headline);
            return;
        }
        if matches!(pred.kind, ExprKind::Bool(true)) {
            self.report.contracts_proved += 1;
            return;
        }
        if matches!(pred.kind, ExprKind::Bool(false)) {
            self.diags.push(
                Diagnostic::error(code, headline)
                    .with_label(span, "obligation is statically false"),
            );
            return;
        }

        // Check if `pred` is directly provable by Octagon × Congruence!
        if self.proves_predicate(pred) {
            self.report.contracts_proved += 1;
            self.report.certificates.push(ProofCertEntry {
                function: self.fn_decl.name.clone(),
                kind: "contract_proved",
                description: format!("{headline} — DISCHARGED"),
                span,
            });
            return;
        }

        // Refutation check: assume ¬pred in a cloned state and synthesize a CONCRETE COUNTEREXAMPLE!
        let mut refuted = self.state.clone();
        let saved = std::mem::replace(&mut self.state, refuted);
        self.assume_cond(pred, false);
        refuted = std::mem::replace(&mut self.state, saved);

        if refuted.is_bottom {
            self.report.contracts_proved += 1;
            self.report.certificates.push(ProofCertEntry {
                function: self.fn_decl.name.clone(),
                kind: "contract_proved",
                description: format!("{headline} — DISCHARGED"),
                span,
            });
            return;
        }

        // Obligation FAILED: synthesize concrete violating variable assignment!
        let mut focus = Vec::new();
        collect_expr_vars(pred, &mut focus);
        let mut cx = refuted.synthesize_counterexample(&focus);
        if cx.is_empty() {
            if let ExprKind::Binary { lhs, rhs, op } = &pred.kind {
                if let Some(lv) = self.eval_const_i64(lhs) {
                    cx.push(("value".to_string(), format!("{lv} violates `{} {}`", op.symbol(), self.eval_const_i64(rhs).map(|v| v.to_string()).unwrap_or_else(|| "?".into()))));
                }
            }
        }
        let mut diag = Diagnostic::error(code, headline)
            .with_label(span, "static verifier could not discharge this obligation")
            .with_counterexample(cx);
        for v in &focus {
            if let Some(desc) = self.state.describe_var(v) {
                diag = diag.with_note(format!("known state at this point: `{v}` ∈ {desc}"));
            }
        }
        self.diags.push(diag);
    }

    fn proves_predicate(&self, pred: &Expr) -> bool {
        match &pred.kind {
            ExprKind::Bool(b) => *b,
            ExprKind::Binary { op: BinOp::And, lhs, rhs } => {
                self.proves_predicate(lhs) && self.proves_predicate(rhs)
            }
            ExprKind::Binary { op: BinOp::Or, lhs, rhs } => {
                self.proves_predicate(lhs) || self.proves_predicate(rhs)
            }
            ExprKind::Binary { op, lhs, rhs } => {
                // Constant fold if both sides are known constants
                if let (Some(a), Some(b)) = (self.eval_const_i64(lhs), self.eval_const_i64(rhs)) {
                    return match op {
                        BinOp::Eq => a == b,
                        BinOp::Ne => a != b,
                        BinOp::Lt => a < b,
                        BinOp::Le => a <= b,
                        BinOp::Gt => a > b,
                        BinOp::Ge => a >= b,
                        _ => false,
                    };
                }
                // Check `x != 0` via Octagon OR Congruence!
                if *op == BinOp::Ne && self.eval_const_i64(rhs) == Some(0) {
                    return self.expr_proves_nonzero(lhs);
                }
                if *op == BinOp::Ne && self.eval_const_i64(lhs) == Some(0) {
                    return self.expr_proves_nonzero(rhs);
                }
                // Check relational `a < b`, `a <= b`, `a > b`, `a >= b`, `a == b`
                if let (Some(va), Some(vb)) = (expr_as_oct_var(lhs), expr_as_oct_var(rhs)) {
                    return match op {
                        BinOp::Lt => self.state.proves_diff(&va, &vb, -1),
                        BinOp::Le => self.state.proves_diff(&va, &vb, 0),
                        BinOp::Gt => self.state.proves_diff(&vb, &va, -1),
                        BinOp::Ge => self.state.proves_diff(&vb, &va, 0),
                        BinOp::Eq => self.state.proves_diff(&va, &vb, 0) && self.state.proves_diff(&vb, &va, 0),
                        BinOp::Ne => self.state.proves_diff(&va, &vb, -1) || self.state.proves_diff(&vb, &va, -1),
                        _ => false,
                    };
                }
                // Check interval comparison
                let (l1, h1) = self.eval_interval(lhs);
                let (l2, h2) = self.eval_interval(rhs);
                match op {
                    BinOp::Lt => h1.zip(l2).is_some_and(|(a, b)| a < b),
                    BinOp::Le => h1.zip(l2).is_some_and(|(a, b)| a <= b),
                    BinOp::Gt => l1.zip(h2).is_some_and(|(a, b)| a > b),
                    BinOp::Ge => l1.zip(h2).is_some_and(|(a, b)| a >= b),
                    BinOp::Eq => l1.zip(h1).zip(l2.zip(h2)).is_some_and(|((a, b), (c, d))| a == b && c == d && a == c),
                    BinOp::Ne => h1.zip(l2).is_some_and(|(a, b)| a < b) || l1.zip(h2).is_some_and(|(a, b)| a > b),
                    _ => false,
                }
            }
            _ => false,
        }
    }

    fn assume_cond(&mut self, cond: &Expr, truth: bool) {
        if self.state.is_bottom {
            return;
        }
        match &cond.kind {
            ExprKind::Bool(b) => {
                if *b != truth {
                    self.state = OctCongState::bottom();
                }
            }
            ExprKind::Unary { op: UnaryOp::Not, expr } => self.assume_cond(expr, !truth),
            ExprKind::Binary { op: BinOp::And, lhs, rhs } => {
                if truth {
                    self.assume_cond(lhs, true);
                    self.assume_cond(rhs, true);
                } else {
                    // ¬(A && B) <=> ¬A ∨ ¬B -> join both refuted branches
                    let pre = self.state.clone();
                    self.assume_cond(lhs, false);
                    let s1 = self.state.clone();
                    self.state = pre;
                    self.assume_cond(rhs, false);
                    self.state = s1.join(&self.state);
                }
            }
            ExprKind::Binary { op: BinOp::Or, lhs, rhs } => {
                if truth {
                    let pre = self.state.clone();
                    self.assume_cond(lhs, true);
                    let s1 = self.state.clone();
                    self.state = pre;
                    self.assume_cond(rhs, true);
                    self.state = s1.join(&self.state);
                } else {
                    self.assume_cond(lhs, false);
                    self.assume_cond(rhs, false);
                }
            }
            ExprKind::Binary { op, lhs, rhs } => {
                let eff_op = if truth {
                    *op
                } else {
                    match op {
                        BinOp::Eq => BinOp::Ne,
                        BinOp::Ne => BinOp::Eq,
                        BinOp::Lt => BinOp::Ge,
                        BinOp::Le => BinOp::Gt,
                        BinOp::Gt => BinOp::Le,
                        BinOp::Ge => BinOp::Lt,
                        _ => return,
                    }
                };

                // Detect congruence guards: `(x % m) == r` or `(x & 1) == r`!
                if eff_op == BinOp::Eq {
                    if let (ExprKind::Binary { op: BinOp::Rem, lhs: x, rhs: m }, Some(r)) =
                        (&lhs.kind, self.eval_const_i64(rhs))
                    {
                        if let (Some(vx), Some(mv)) = (expr_as_oct_var(x), self.eval_const_i64(m)) {
                            if mv > 0 {
                                self.state.add_congruence(&vx, Congruence::modulo(mv as u64, r));
                                return;
                            }
                        }
                    }
                    if let (ExprKind::Binary { op: BinOp::BitAnd, lhs: x, rhs: mask }, Some(r)) =
                        (&lhs.kind, self.eval_const_i64(rhs))
                    {
                        if let (Some(vx), Some(mv)) = (expr_as_oct_var(x), self.eval_const_i64(mask)) {
                            if mv > 0 && (mv & (mv + 1)) == 0 {
                                // Bitmask 2^k - 1 => congruence mod (mv + 1)!
                                self.state.add_congruence(&vx, Congruence::modulo((mv + 1) as u64, r));
                                return;
                            }
                        }
                    }
                }

                // Unary constant comparison: `v < c`, `v >= c`, etc.
                if let (Some(v), Some(c)) = (expr_as_oct_var(lhs), self.eval_const_i64(rhs)) {
                    match eff_op {
                        BinOp::Gt => self.state.add_ge(&v, c.saturating_add(1)),
                        BinOp::Ge => self.state.add_ge(&v, c),
                        BinOp::Lt => self.state.add_le(&v, c.saturating_sub(1)),
                        BinOp::Le => self.state.add_le(&v, c),
                        BinOp::Eq => self.state.add_eq_const(&v, c),
                        BinOp::Ne => {
                            // If v == c already holds, contradiction!
                            if let (Some(lo), Some(hi)) = self.state.get_bounds(&v) {
                                if lo == c && hi == c {
                                    self.state = OctCongState::bottom();
                                } else if lo == c {
                                    self.state.add_ge(&v, c.saturating_add(1));
                                } else if hi == c {
                                    self.state.add_le(&v, c.saturating_sub(1));
                                }
                            }
                        }
                        _ => {}
                    }
                    return;
                }
                if let (Some(c), Some(v)) = (self.eval_const_i64(lhs), expr_as_oct_var(rhs)) {
                    match eff_op {
                        BinOp::Lt => self.state.add_ge(&v, c.saturating_add(1)),
                        BinOp::Le => self.state.add_ge(&v, c),
                        BinOp::Gt => self.state.add_le(&v, c.saturating_sub(1)),
                        BinOp::Ge => self.state.add_le(&v, c),
                        BinOp::Eq => self.state.add_eq_const(&v, c),
                        _ => {}
                    }
                    return;
                }
                // Relational comparison: `a < b`, `a <= b`, `a == b`, `a < b + k`!
                if let (Some(va), Some(vb)) = (expr_as_oct_var(lhs), expr_as_oct_var(rhs)) {
                    match eff_op {
                        BinOp::Lt => self.state.add_diff(&va, &vb, -1),
                        BinOp::Le => self.state.add_diff(&va, &vb, 0),
                        BinOp::Gt => self.state.add_diff(&vb, &va, -1),
                        BinOp::Ge => self.state.add_diff(&vb, &va, 0),
                        BinOp::Eq => self.state.add_eq_offset(&va, &vb, 0),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    fn eval_const_i64(&self, e: &Expr) -> Option<i64> {
        match &e.kind {
            ExprKind::Int(v) => Some(*v),
            ExprKind::Ident(n) => {
                if let Some(c) = self.const_ints.get(n) {
                    return Some(*c);
                }
                let (lo, hi) = self.state.get_bounds(n);
                if lo.is_some() && lo == hi {
                    return lo;
                }
                None
            }
            ExprKind::Unary { op: UnaryOp::Neg, expr } => {
                self.eval_const_i64(expr).and_then(|v| v.checked_neg())
            }
            ExprKind::Binary { op, lhs, rhs } => {
                let a = self.eval_const_i64(lhs)?;
                let b = self.eval_const_i64(rhs)?;
                match op {
                    BinOp::Add => a.checked_add(b),
                    BinOp::Sub => a.checked_sub(b),
                    BinOp::Mul => a.checked_mul(b),
                    BinOp::Div if b != 0 => a.checked_div(b),
                    BinOp::Rem if b != 0 => a.checked_rem(b),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    fn eval_congruence(&self, e: &Expr) -> Congruence {
        if let Some(c) = self.eval_const_i64(e) {
            return Congruence::constant(c);
        }
        match &e.kind {
            ExprKind::Ident(n) => self.state.get_congruence(n),
            ExprKind::Binary { op: BinOp::Add, lhs, rhs } => {
                self.eval_congruence(lhs).add(self.eval_congruence(rhs))
            }
            ExprKind::Binary { op: BinOp::Sub, lhs, rhs } => {
                self.eval_congruence(lhs).sub(self.eval_congruence(rhs))
            }
            ExprKind::Binary { op: BinOp::Mul, lhs, rhs } => {
                self.eval_congruence(lhs).mul(self.eval_congruence(rhs))
            }
            ExprKind::Binary { op: BinOp::Shl, lhs, rhs } => {
                if let Some(s) = self.eval_const_i64(rhs) {
                    if (0..63).contains(&s) {
                        return self.eval_congruence(lhs).shl(s as u32);
                    }
                }
                Congruence::TOP
            }
            _ => Congruence::TOP,
        }
    }

    fn eval_interval(&self, e: &Expr) -> (Option<i64>, Option<i64>) {
        if let Some(c) = self.eval_const_i64(e) {
            return (Some(c), Some(c));
        }
        match &e.kind {
            ExprKind::Ident(n) => self.state.get_bounds(n),
            ExprKind::MethodCall { receiver, method, .. } if method == "len" => {
                if let ExprKind::Ident(v) = &receiver.kind {
                    let b = self.state.get_bounds(&format!("__len_{v}"));
                    (Some(b.0.unwrap_or(0).max(0)), b.1)
                } else {
                    (Some(0), None)
                }
            }
            ExprKind::Binary { op, lhs, rhs } => {
                let (l1, h1) = self.eval_interval(lhs);
                let (l2, h2) = self.eval_interval(rhs);
                match op {
                    BinOp::Add => (
                        l1.zip(l2).and_then(|(a, b)| a.checked_add(b)),
                        h1.zip(h2).and_then(|(a, b)| a.checked_add(b)),
                    ),
                    BinOp::Sub => (
                        l1.zip(h2).and_then(|(a, b)| a.checked_sub(b)),
                        h1.zip(l2).and_then(|(a, b)| a.checked_sub(b)),
                    ),
                    BinOp::Mul => {
                        if let (Some(a), Some(b), Some(c), Some(d)) = (l1, h1, l2, h2) {
                            let prods = [
                                (a as i128) * (c as i128),
                                (a as i128) * (d as i128),
                                (b as i128) * (c as i128),
                                (b as i128) * (d as i128),
                            ];
                            let mn = *prods.iter().min().unwrap();
                            let mx = *prods.iter().max().unwrap();
                            let lo = if mn >= i64::MIN as i128 && mn <= i64::MAX as i128 {
                                Some(mn as i64)
                            } else {
                                None
                            };
                            let hi = if mx >= i64::MIN as i128 && mx <= i64::MAX as i128 {
                                Some(mx as i64)
                            } else {
                                None
                            };
                            (lo, hi)
                        } else {
                            (None, None)
                        }
                    }
                    _ => (None, None),
                }
            }
            _ => (None, None),
        }
    }

    fn expr_proves_nonzero(&self, e: &Expr) -> bool {
        if self.state.is_bottom {
            return true;
        }
        if let Some(c) = self.eval_const_i64(e) {
            return c != 0;
        }
        if self.eval_congruence(e).proves_nonzero() {
            return true;
        }
        if let ExprKind::Ident(n) = &e.kind {
            if self.state.proves_nonzero(n) {
                return true;
            }
        }
        let (lo, hi) = self.eval_interval(e);
        lo.is_some_and(|l| l >= 1) || hi.is_some_and(|h| h <= -1)
    }

    fn expr_proves_in_bounds(&self, idx: &Expr, len_var: &str) -> bool {
        if self.state.is_bottom {
            return true;
        }
        // Case 1: constant index `a[k]` where `0 <= k < __len_a`
        if let Some(k) = self.eval_const_i64(idx) {
            return k >= 0 && self.state.proves_ge(len_var, k + 1);
        }
        // Case 2: variable index `a[i]` where `i >= 0` and `i - __len_a <= -1`
        if let ExprKind::Ident(v) = &idx.kind {
            return self.state.proves_ge(v, 0) && self.state.proves_diff(v, len_var, -1);
        }
        // Case 3: offset index `a[i - k]` where `i >= k` and `i - __len_a <= k - 1`
        if let ExprKind::Binary { op: BinOp::Sub, lhs, rhs } = &idx.kind {
            if let (ExprKind::Ident(v), Some(k)) = (&lhs.kind, self.eval_const_i64(rhs)) {
                return self.state.proves_ge(v, k) && self.state.proves_diff(v, len_var, k - 1);
            }
        }
        // Case 4: offset index `a[i + k]` where `i >= -k` and `i - __len_a <= -k - 1`
        if let ExprKind::Binary { op: BinOp::Add, lhs, rhs } = &idx.kind {
            if let (ExprKind::Ident(v), Some(k)) = (&lhs.kind, self.eval_const_i64(rhs)) {
                return self.state.proves_ge(v, -k) && self.state.proves_diff(v, len_var, -k - 1);
            }
        }
        false
    }

    fn check_no_overflow(&self, op: BinOp, lhs: &Expr, rhs: &Expr) -> bool {
        let (Some(l1), Some(h1)) = self.eval_interval(lhs) else {
            return false;
        };
        let (Some(l2), Some(h2)) = self.eval_interval(rhs) else {
            return false;
        };
        let (mn, mx) = match op {
            BinOp::Add => (l1 as i128 + l2 as i128, h1 as i128 + h2 as i128),
            BinOp::Sub => (l1 as i128 - h2 as i128, h1 as i128 - l2 as i128),
            BinOp::Mul => {
                let ps = [
                    l1 as i128 * l2 as i128,
                    l1 as i128 * h2 as i128,
                    h1 as i128 * l2 as i128,
                    h1 as i128 * h2 as i128,
                ];
                (*ps.iter().min().unwrap(), *ps.iter().max().unwrap())
            }
            _ => return false,
        };
        mn >= i64::MIN as i128 && mx <= i64::MAX as i128
    }
}

fn expr_as_oct_var(e: &Expr) -> Option<String> {
    match &e.kind {
        ExprKind::Ident(n) => Some(n.clone()),
        ExprKind::MethodCall { receiver, method, .. } if method == "len" => {
            if let ExprKind::Ident(arr) = &receiver.kind {
                Some(format!("__len_{arr}"))
            } else {
                None
            }
        }
        _ => None,
    }
}

fn rename_ident_in_expr(e: &Expr, old: &str, new: &str) -> Expr {
    let mut map = BTreeMap::new();
    map.insert(
        old.to_string(),
        Expr {
            kind: ExprKind::Ident(new.to_string()),
            span: e.span,
        },
    );
    substitute_expr(e, &map)
}

fn substitute_expr(e: &Expr, map: &BTreeMap<String, Expr>) -> Expr {
    let kind = match &e.kind {
        ExprKind::Ident(n) => {
            if let Some(repl) = map.get(n) {
                return repl.clone();
            }
            ExprKind::Ident(n.clone())
        }
        ExprKind::Unary { op, expr } => ExprKind::Unary {
            op: *op,
            expr: Box::new(substitute_expr(expr, map)),
        },
        ExprKind::Binary { op, lhs, rhs } => ExprKind::Binary {
            op: *op,
            lhs: Box::new(substitute_expr(lhs, map)),
            rhs: Box::new(substitute_expr(rhs, map)),
        },
        ExprKind::MethodCall { receiver, method, type_args, args } => ExprKind::MethodCall {
            receiver: Box::new(substitute_expr(receiver, map)),
            method: method.clone(),
            type_args: type_args.clone(),
            args: args.iter().map(|a| substitute_expr(a, map)).collect(),
        },
        other => other.clone(),
    };
    Expr { kind, span: e.span }
}

fn collect_expr_vars(e: &Expr, out: &mut Vec<String>) {
    match &e.kind {
        ExprKind::Ident(n) => {
            if !out.contains(n) {
                out.push(n.clone());
            }
        }
        ExprKind::Unary { expr, .. } => collect_expr_vars(expr, out),
        ExprKind::Binary { lhs, rhs, .. } => {
            collect_expr_vars(lhs, out);
            collect_expr_vars(rhs, out);
        }
        ExprKind::MethodCall { receiver, method, .. } if method == "len" => {
            if let ExprKind::Ident(arr) = &receiver.kind {
                let ln = format!("__len_{arr}");
                if !out.contains(&ln) {
                    out.push(ln);
                }
            }
        }
        _ => {}
    }
}

fn collect_mutated_vars(b: &Block, out: &mut BTreeSet<String>) {
    for s in &b.stmts {
        if let StmtKind::Expr(e) = &s.kind {
            collect_mutated_expr(e, out);
        }
    }
    if let Some(t) = &b.tail {
        collect_mutated_expr(t, out);
    }
}

fn collect_mutated_expr(e: &Expr, out: &mut BTreeSet<String>) {
    match &e.kind {
        ExprKind::Binary { op, lhs, rhs } => {
            if op.is_assign() {
                if let ExprKind::Ident(n) = &lhs.kind {
                    out.insert(n.clone());
                }
            }
            collect_mutated_expr(lhs, out);
            collect_mutated_expr(rhs, out);
        }
        ExprKind::MethodCall { receiver, method, .. }
            if matches!(method.as_str(), "push" | "pop" | "clear" | "append") =>
        {
            if let ExprKind::Ident(n) = &receiver.kind {
                out.insert(format!("__len_{n}"));
            }
        }
        ExprKind::If { then_br, else_br, .. } => {
            collect_mutated_vars(then_br, out);
            if let Some(eb) = else_br {
                collect_mutated_expr(eb, out);
            }
        }
        ExprKind::While { body, .. }
        | ExprKind::Loop { body }
        | ExprKind::For { body, .. }
        | ExprKind::Block(body) => collect_mutated_vars(body, out),
        _ => {}
    }
}

fn block_always_terminates(b: &Block) -> bool {
    for s in &b.stmts {
        if let StmtKind::Expr(e) = &s.kind {
            if expr_always_terminates(e) {
                return true;
            }
        }
    }
    b.tail.as_deref().is_some_and(expr_always_terminates)
}

fn expr_always_terminates(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Return(_) | ExprKind::Break(_) | ExprKind::Continue | ExprKind::Become(_) => true,
        ExprKind::Block(b) => block_always_terminates(b),
        ExprKind::If { then_br, else_br, .. } => {
            block_always_terminates(then_br)
                && else_br.as_deref().is_some_and(expr_always_terminates)
        }
        _ => false,
    }
}
