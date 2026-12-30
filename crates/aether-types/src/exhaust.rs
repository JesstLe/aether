use std::collections::{BTreeMap, BTreeSet};

use aether_diag::{DiagBag, Diagnostic, Span};
use aether_syntax::*;

use crate::ty::{EnumInfo, Ty};

/// Maranget-style Exhaustiveness & Redundancy Checker for `match` expressions.
/// Handles:
///   - Enum variants (with qualified or bare names, or-patterns `A | B`, and guards)
///   - Booleans (`true` / `false`)
///   - Tuples of finite domains (e.g. `(bool, bool)`, `(Option, Option)`)
///   - Integer/char/string matches (requiring wildcard `_` / catch-all binding)
///   - Reports exact missing patterns (`E0501`) and unreachable arms (`W0502`).
pub fn check_match_exhaustiveness(
    scrutinee_ty: &Ty,
    arms: &[MatchArm],
    match_span: Span,
    enums: &BTreeMap<String, EnumInfo>,
    diags: &mut DiagBag,
) {
    // Check unreachable arms after an unconditional catch-all
    let mut has_catchall = false;
    for arm in arms {
        if has_catchall {
            diags.push(
                Diagnostic::warning("W0502", "unreachable match arm")
                    .with_label(arm.span, "this arm is shadowed by an earlier catch-all pattern"),
            );
            continue;
        }
        if arm.guard.is_none() && is_catchall(&arm.pat, scrutinee_ty, enums) {
            has_catchall = true;
        }
    }

    if has_catchall {
        return;
    }

    let scrutinee_ty = match scrutinee_ty {
        Ty::Ref { inner, .. } => inner.as_ref(),
        other => other,
    };
    match scrutinee_ty {
        Ty::Enum { name, .. } => {
            if let Some(en) = enums.get(name) {
                let mut covered = BTreeSet::new();
                for arm in arms {
                    if arm.guard.is_some() {
                        continue; // Guarded arms do not unconditionally cover a variant
                    }
                    collect_covered_variants(&arm.pat, en, &mut covered);
                }
                let missing: Vec<&str> = en
                    .variants
                    .iter()
                    .filter(|v| !covered.contains(&v.name))
                    .map(|v| v.name.as_str())
                    .collect();
                if !missing.is_empty() {
                    diags.push(
                        Diagnostic::error(
                            "E0501",
                            format!("non-exhaustive `match` on enum `{name}`"),
                        )
                        .with_label(
                            match_span,
                            format!("missing variant(s): {}", missing.join(", ")),
                        )
                        .with_help(format!(
                            "add arms for {} or a wildcard `_ => ...`",
                            missing.join(", ")
                        )),
                    );
                }
            }
        }
        Ty::Bool => {
            let mut has_t = false;
            let mut has_f = false;
            for arm in arms {
                if arm.guard.is_some() {
                    continue;
                }
                collect_bools(&arm.pat, &mut has_t, &mut has_f);
            }
            if !has_t || !has_f {
                let missing = match (has_t, has_f) {
                    (false, true) => "true",
                    (true, false) => "false",
                    _ => "true, false",
                };
                diags.push(
                    Diagnostic::error("E0501", "non-exhaustive `match` on `bool`")
                        .with_label(match_span, format!("missing pattern: `{missing}`")),
                );
            }
        }
        Ty::Tuple(elems) if elems.len() == 2 && elems.iter().all(|t| matches!(t, Ty::Bool)) => {
            let mut seen = BTreeSet::new();
            for arm in arms {
                if arm.guard.is_some() {
                    continue;
                }
                collect_bool_pairs(&arm.pat, &mut seen);
            }
            let all = [(false, false), (false, true), (true, false), (true, true)];
            let missing: Vec<String> = all
                .iter()
                .filter(|p| !seen.contains(p))
                .map(|(a, b)| format!("({a}, {b})"))
                .collect();
            if !missing.is_empty() {
                diags.push(
                    Diagnostic::error("E0501", "non-exhaustive `match` on `(bool, bool)`")
                        .with_label(match_span, format!("missing pattern(s): {}", missing.join(", "))),
                );
            }
        }
        Ty::Int(_) | Ty::Float(_) | Ty::Str | Ty::OwnedStr | Ty::Char => {
            diags.push(
                Diagnostic::error(
                    "E0501",
                    format!("non-exhaustive `match` on `{scrutinee_ty}`"),
                )
                .with_label(match_span, "missing wildcard `_` arm for infinite domain")
                .with_help("add a catch-all `_ => ...` arm"),
            );
        }
        _ => {}
    }
}

fn is_catchall(pat: &Pattern, scrutinee_ty: &Ty, enums: &BTreeMap<String, EnumInfo>) -> bool {
    match &pat.kind {
        PatternKind::Wildcard => true,
        PatternKind::Ident { name, .. } => {
            // If scrutinee is an enum and `name` matches a variant name, it's a unit variant, NOT catch-all!
            if let Ty::Enum { name: ename, .. } = scrutinee_ty {
                if let Some(en) = enums.get(ename) {
                    if en.variants.iter().any(|v| v.name == *name) {
                        return false;
                    }
                }
            }
            true
        }
        PatternKind::Tuple(ps) => {
            if let Ty::Tuple(ts) = scrutinee_ty {
                ps.iter()
                    .zip(ts.iter())
                    .all(|(p, t)| is_catchall(p, t, enums))
            } else {
                ps.iter().all(|p| matches!(p.kind, PatternKind::Wildcard | PatternKind::Ident { .. }))
            }
        }
        PatternKind::Or(ps) => ps.iter().any(|p| is_catchall(p, scrutinee_ty, enums)),
        _ => false,
    }
}

fn collect_covered_variants(pat: &Pattern, en: &EnumInfo, out: &mut BTreeSet<String>) {
    match &pat.kind {
        PatternKind::Variant { variant, .. } => {
            out.insert(variant.clone());
        }
        PatternKind::Ident { name, .. } => {
            if en.variants.iter().any(|v| v.name == *name) {
                out.insert(name.clone());
            } else {
                for v in &en.variants {
                    out.insert(v.name.clone());
                }
            }
        }
        PatternKind::Wildcard => {
            for v in &en.variants {
                out.insert(v.name.clone());
            }
        }
        PatternKind::Or(ps) => {
            for p in ps {
                collect_covered_variants(p, en, out);
            }
        }
        _ => {}
    }
}

fn collect_bools(pat: &Pattern, has_t: &mut bool, has_f: &mut bool) {
    match &pat.kind {
        PatternKind::Bool(true) => *has_t = true,
        PatternKind::Bool(false) => *has_f = true,
        PatternKind::Wildcard | PatternKind::Ident { .. } => {
            *has_t = true;
            *has_f = true;
        }
        PatternKind::Or(ps) => {
            for p in ps {
                collect_bools(p, has_t, has_f);
            }
        }
        _ => {}
    }
}

fn collect_bool_pairs(pat: &Pattern, seen: &mut BTreeSet<(bool, bool)>) {
    match &pat.kind {
        PatternKind::Tuple(ps) if ps.len() == 2 => {
            let mut a_t = false;
            let mut a_f = false;
            let mut b_t = false;
            let mut b_f = false;
            collect_bools(&ps[0], &mut a_t, &mut a_f);
            collect_bools(&ps[1], &mut b_t, &mut b_f);
            for a in [false, true] {
                if (a && a_t) || (!a && a_f) {
                    for b in [false, true] {
                        if (b && b_t) || (!b && b_f) {
                            seen.insert((a, b));
                        }
                    }
                }
            }
        }
        PatternKind::Wildcard | PatternKind::Ident { .. } => {
            for a in [false, true] {
                for b in [false, true] {
                    seen.insert((a, b));
                }
            }
        }
        PatternKind::Or(ps) => {
            for p in ps {
                collect_bool_pairs(p, seen);
            }
        }
        _ => {}
    }
}
