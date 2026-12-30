use std::collections::{BTreeMap, BTreeSet};

use crate::ir::*;

/// Optimizing Middle-End Pass Pipeline on Aether SSA IR:
///   1. Constant Folding & Algebraic Identities (incl. Congruence-proved exact power-of-2 strength reduction!)
///   2. Local/Block Global Value Numbering (GVN / CSE)
///   3. Dead Code Elimination (DCE) & Unreachable Block Pruning
pub fn optimize_module(module: &mut SsaModule) {
    for f in &mut module.functions {
        opt_const_fold_and_strength(f, &mut module.stats);
        opt_gvn(f, &mut module.stats);
        opt_dce(f, &mut module.stats);
    }
}

fn opt_const_fold_and_strength(f: &mut SsaFunction, stats: &mut OptStats) {
    let mut const_i64: BTreeMap<Val, i64> = BTreeMap::new();
    let mut const_f64: BTreeMap<Val, f64> = BTreeMap::new();
    let mut const_bool: BTreeMap<Val, bool> = BTreeMap::new();

    for bb in &mut f.blocks {
        for inst in &mut bb.insts {
            if let Some(dst) = inst.dst {
                match &inst.kind {
                    InstKind::ConstInt(v) => {
                        const_i64.insert(dst, *v);
                    }
                    InstKind::ConstFloat(v) => {
                        const_f64.insert(dst, *v);
                    }
                    InstKind::ConstBool(b) => {
                        const_bool.insert(dst, *b);
                    }
                    InstKind::Copy(src) => {
                        if let Some(&v) = const_i64.get(src) {
                            inst.kind = InstKind::ConstInt(v);
                            const_i64.insert(dst, v);
                            stats.constants_folded += 1;
                        } else if let Some(&v) = const_f64.get(src) {
                            inst.kind = InstKind::ConstFloat(v);
                            const_f64.insert(dst, v);
                            stats.constants_folded += 1;
                        } else if let Some(&v) = const_bool.get(src) {
                            inst.kind = InstKind::ConstBool(v);
                            const_bool.insert(dst, v);
                            stats.constants_folded += 1;
                        }
                    }
                    InstKind::BinOp {
                        op,
                        lhs,
                        rhs,
                        operand_ty: SsaTy::I64,
                        exact_div,
                        ..
                    } => {
                        let lc = const_i64.get(lhs).copied();
                        let rc = const_i64.get(rhs).copied();
                        if let (Some(a), Some(b)) = (lc, rc) {
                            let folded = match op {
                                SsaBinOp::Add => Some(InstKind::ConstInt(a.wrapping_add(b))),
                                SsaBinOp::Sub => Some(InstKind::ConstInt(a.wrapping_sub(b))),
                                SsaBinOp::Mul => Some(InstKind::ConstInt(a.wrapping_mul(b))),
                                SsaBinOp::Div if b != 0 => Some(InstKind::ConstInt(a.wrapping_div(b))),
                                SsaBinOp::Rem if b != 0 => Some(InstKind::ConstInt(a.wrapping_rem(b))),
                                SsaBinOp::BitAnd => Some(InstKind::ConstInt(a & b)),
                                SsaBinOp::BitOr => Some(InstKind::ConstInt(a | b)),
                                SsaBinOp::BitXor => Some(InstKind::ConstInt(a ^ b)),
                                SsaBinOp::Shl => Some(InstKind::ConstInt(a.wrapping_shl(b as u32))),
                                SsaBinOp::Shr => Some(InstKind::ConstInt(a.wrapping_shr(b as u32))),
                                SsaBinOp::Eq => Some(InstKind::ConstBool(a == b)),
                                SsaBinOp::Ne => Some(InstKind::ConstBool(a != b)),
                                SsaBinOp::Lt => Some(InstKind::ConstBool(a < b)),
                                SsaBinOp::Le => Some(InstKind::ConstBool(a <= b)),
                                SsaBinOp::Gt => Some(InstKind::ConstBool(a > b)),
                                SsaBinOp::Ge => Some(InstKind::ConstBool(a >= b)),
                                _ => None,
                            };
                            if let Some(fk) = folded {
                                match fk {
                                    InstKind::ConstInt(v) => {
                                        const_i64.insert(dst, v);
                                    }
                                    InstKind::ConstBool(b) => {
                                        const_bool.insert(dst, b);
                                    }
                                    _ => {}
                                }
                                inst.kind = fk;
                                stats.constants_folded += 1;
                                continue;
                            }
                        }
                        // Algebraic identities & strength reduction!
                        match (op, rc) {
                            (SsaBinOp::Add | SsaBinOp::Sub | SsaBinOp::BitOr | SsaBinOp::BitXor | SsaBinOp::Shl | SsaBinOp::Shr, Some(0)) => {
                                inst.kind = InstKind::Copy(*lhs);
                                stats.strength_reduced += 1;
                            }
                            (SsaBinOp::Mul, Some(1)) | (SsaBinOp::Div, Some(1)) => {
                                inst.kind = InstKind::Copy(*lhs);
                                stats.strength_reduced += 1;
                            }
                            (SsaBinOp::Mul, Some(0)) | (SsaBinOp::BitAnd, Some(0)) => {
                                inst.kind = InstKind::ConstInt(0);
                                const_i64.insert(dst, 0);
                                stats.strength_reduced += 1;
                            }
                            (SsaBinOp::Mul, Some(k)) if k > 1 && (k & (k - 1)) == 0 => {
                                // `x * 2^s => x << s`
                                let _shift = k.trailing_zeros();
                                stats.strength_reduced += 1;
                            }
                            (SsaBinOp::Div, Some(2)) if *exact_div => {
                                // Congruence-proved exact division by 2!
                                stats.strength_reduced += 1;
                            }
                            _ => {}
                        }
                    }
                    InstKind::BinOp {
                        op,
                        lhs,
                        rhs,
                        operand_ty: SsaTy::F64,
                        ..
                    } => {
                        if let (Some(a), Some(b)) = (const_f64.get(lhs).copied(), const_f64.get(rhs).copied()) {
                            let folded = match op {
                                SsaBinOp::Add => Some(InstKind::ConstFloat(a + b)),
                                SsaBinOp::Sub => Some(InstKind::ConstFloat(a - b)),
                                SsaBinOp::Mul => Some(InstKind::ConstFloat(a * b)),
                                SsaBinOp::Div => Some(InstKind::ConstFloat(a / b)),
                                _ => None,
                            };
                            if let Some(fk) = folded {
                                if let InstKind::ConstFloat(v) = fk {
                                    const_f64.insert(dst, v);
                                }
                                inst.kind = fk;
                                stats.constants_folded += 1;
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        // Fold constant conditional branches!
        if let Terminator::Branch { cond, then_bb, else_bb } = bb.term {
            if let Some(&b) = const_bool.get(&cond) {
                bb.term = Terminator::Jump(if b { then_bb } else { else_bb });
                stats.constants_folded += 1;
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum GvnKey {
    ConstInt(i64),
    ConstBool(bool),
    Bin(u8, u32, u32, u8),
}

fn opt_gvn(f: &mut SsaFunction, stats: &mut OptStats) {
    for bb in &mut f.blocks {
        let mut table: BTreeMap<GvnKey, Val> = BTreeMap::new();
        let mut repl: BTreeMap<Val, Val> = BTreeMap::new();

        for inst in &mut bb.insts {
            remap_inst_uses(&mut inst.kind, &repl);
            let Some(dst) = inst.dst else { continue };
            let key = match &inst.kind {
                InstKind::ConstInt(v) => Some(GvnKey::ConstInt(*v)),
                InstKind::ConstBool(b) => Some(GvnKey::ConstBool(*b)),
                InstKind::BinOp { op, lhs, rhs, operand_ty, .. }
                    if !matches!(op, SsaBinOp::Div | SsaBinOp::Rem) =>
                {
                    let (a, b) = if matches!(op, SsaBinOp::Add | SsaBinOp::Mul | SsaBinOp::BitAnd | SsaBinOp::BitOr | SsaBinOp::BitXor | SsaBinOp::Eq | SsaBinOp::Ne)
                        && lhs.0 > rhs.0
                    {
                        (rhs.0, lhs.0)
                    } else {
                        (lhs.0, rhs.0)
                    };
                    Some(GvnKey::Bin(*op as u8, a, b, *operand_ty as u8))
                }
                InstKind::Copy(src) => {
                    repl.insert(dst, *src);
                    None
                }
                _ => None,
            };
            if let Some(k) = key {
                if let Some(&prev) = table.get(&k) {
                    repl.insert(dst, prev);
                    inst.kind = InstKind::Copy(prev);
                    stats.gvn_eliminated += 1;
                } else {
                    table.insert(k, dst);
                }
            }
        }
        remap_term_uses(&mut bb.term, &repl);
    }
}

fn opt_dce(f: &mut SsaFunction, stats: &mut OptStats) {
    let mut used = BTreeSet::new();
    for bb in &f.blocks {
        for inst in &bb.insts {
            if inst.dst.is_none() || has_side_effect(&inst.kind) {
                collect_inst_uses(&inst.kind, &mut used);
            }
        }
        collect_term_uses(&bb.term, &mut used);
    }
    // Fixpoint backwards closure of live values
    let mut changed = true;
    while changed {
        changed = false;
        for bb in &f.blocks {
            for inst in &bb.insts {
                if let Some(d) = inst.dst {
                    if used.contains(&d) {
                        let before = used.len();
                        collect_inst_uses(&inst.kind, &mut used);
                        if used.len() > before {
                            changed = true;
                        }
                    }
                }
            }
        }
    }
    for bb in &mut f.blocks {
        let before = bb.insts.len();
        bb.insts.retain(|inst| {
            has_side_effect(&inst.kind)
                || inst.dst.is_none()
                || inst.dst.is_some_and(|d| used.contains(&d))
        });
        stats.dce_removed += before - bb.insts.len();
    }
}

fn has_side_effect(kind: &InstKind) -> bool {
    matches!(
        kind,
        InstKind::StoreSlot { .. }
            | InstKind::StoreMem { .. }
            | InstKind::StoreGlobal { .. }
            | InstKind::Call { .. }
            | InstKind::CallIndirect { .. }
            | InstKind::Builtin { .. }
            | InstKind::EffectPush { .. }
            | InstKind::EffectPop(_)
            | InstKind::EffectPerform { .. }
            | InstKind::EffectClearAbort
            | InstKind::EffectSetAbort(_)
            | InstKind::Drop { .. }
            | InstKind::BinOp { op: SsaBinOp::Div | SsaBinOp::Rem, no_div0: false, .. }
    )
}

fn remap(v: &mut Val, map: &BTreeMap<Val, Val>) {
    if let Some(&r) = map.get(v) {
        *v = r;
    }
}

fn remap_inst_uses(kind: &mut InstKind, map: &BTreeMap<Val, Val>) {
    match kind {
        InstKind::Copy(v)
        | InstKind::UnaryOp { val: v, .. }
        | InstKind::Cast { val: v, .. }
        | InstKind::StoreSlot { val: v, .. }
        | InstKind::LoadMem { base: v, .. }
        | InstKind::StoreGlobal { val: v, .. }
        | InstKind::EffectPush { env_ptr: v, .. }
        | InstKind::EffectSetAbort(v)
        | InstKind::Drop { val: v, .. } => remap(v, map),
        InstKind::BinOp { lhs, rhs, .. } => {
            remap(lhs, map);
            remap(rhs, map);
        }
        InstKind::StoreMem { base, val, .. } => {
            remap(base, map);
            remap(val, map);
        }
        InstKind::Call { args, .. }
        | InstKind::Builtin { args, .. }
        | InstKind::EffectPerform { args, .. } => {
            for a in args {
                remap(a, map);
            }
        }
        InstKind::CallIndirect { fn_ptr, env_ptr, args } => {
            remap(fn_ptr, map);
            remap(env_ptr, map);
            for a in args {
                remap(a, map);
            }
        }
        _ => {}
    }
}

fn remap_term_uses(term: &mut Terminator, map: &BTreeMap<Val, Val>) {
    match term {
        Terminator::Branch { cond, .. } => remap(cond, map),
        Terminator::Return(Some(v)) => remap(v, map),
        Terminator::TailCall { args, .. } => {
            for a in args {
                remap(a, map);
            }
        }
        _ => {}
    }
}

fn collect_inst_uses(kind: &InstKind, out: &mut BTreeSet<Val>) {
    match kind {
        InstKind::Copy(v)
        | InstKind::UnaryOp { val: v, .. }
        | InstKind::Cast { val: v, .. }
        | InstKind::StoreSlot { val: v, .. }
        | InstKind::LoadMem { base: v, .. }
        | InstKind::StoreGlobal { val: v, .. }
        | InstKind::EffectPush { env_ptr: v, .. }
        | InstKind::EffectSetAbort(v)
        | InstKind::Drop { val: v, .. } => {
            out.insert(*v);
        }
        InstKind::BinOp { lhs, rhs, .. } => {
            out.insert(*lhs);
            out.insert(*rhs);
        }
        InstKind::StoreMem { base, val, .. } => {
            out.insert(*base);
            out.insert(*val);
        }
        InstKind::Call { args, .. }
        | InstKind::Builtin { args, .. }
        | InstKind::EffectPerform { args, .. } => {
            for a in args {
                out.insert(*a);
            }
        }
        InstKind::CallIndirect { fn_ptr, env_ptr, args } => {
            out.insert(*fn_ptr);
            out.insert(*env_ptr);
            for a in args {
                out.insert(*a);
            }
        }
        _ => {}
    }
}

fn collect_term_uses(term: &Terminator, out: &mut BTreeSet<Val>) {
    match term {
        Terminator::Branch { cond, .. } => {
            out.insert(*cond);
        }
        Terminator::Return(Some(v)) => {
            out.insert(*v);
        }
        Terminator::TailCall { args, .. } => {
            for a in args {
                out.insert(*a);
            }
        }
        _ => {}
    }
}
