use std::fmt::Write;

use aether_ssa::*;

use crate::runtime_c::AETHER_RUNTIME_C;

/// Emits clean, zero-UB, high-performance C23 from `SsaModule`!
/// Supports:
///   - Unboxed stack-allocated structs/enums/tuples/arrays
///   - Octagon-elided unchecked inline array/Vec/Bytes accesses
///   - Tail-call loop transformation for self-recursive `become` (zero stack overflow!)
///   - Executable Algebraic Effects + Deterministic RAII drops + 0-Byte Leak Check!
///   - Native OS threads (`spawn`, `Chan[T]`, `parallel_for`)!
pub fn emit_c(module: &SsaModule, check_leaks: bool, test_runner: bool) -> String {
    let mut out = String::with_capacity(32768);
    if check_leaks {
        out.push_str("#define AETHER_CHECK_LEAKS 1\n");
    }
    out.push_str(AETHER_RUNTIME_C);
    out.push('\n');

    // 1. String literal table
    for (i, s) in module.strings.iter().enumerate() {
        let _ = writeln!(out, "static const char ae_str_{i}[] = {};", c_escape(s));
    }
    out.push('\n');

    // 2. Mutable globals
    for g in &module.globals {
        if let Some(sid) = g.init_str {
            let _ = writeln!(out, "static int64_t ae_g_{} = 0; /* init str {sid} */", g.name);
        } else if g.ty == SsaTy::F64 {
            let _ = writeln!(out, "static int64_t ae_g_{} = {}LL;", g.name, g.init_f64.to_bits() as i64);
        } else {
            let _ = writeln!(out, "static int64_t ae_g_{} = {}LL;", g.name, g.init_i64);
        }
    }
    out.push('\n');

    // 3. Forward declarations
    for f in &module.functions {
        emit_fn_sig(&mut out, f);
        out.push_str(";\n");
    }
    out.push('\n');

    // 4. Function definitions
    for f in &module.functions {
        emit_fn_body(&mut out, f);
        out.push('\n');
    }

    // 5. Native C `main` wrapper (runs either `ae_fn_main()` or all inline `test "..."` blocks + leak check!)
    out.push_str("int main(int argc, char** argv) {\n");
    out.push_str("    ae_argc = argc; ae_argv = argv;\n");
    for g in &module.globals {
        if let Some(sid) = g.init_str {
            let _ = writeln!(out, "    ae_g_{} = (int64_t)(uintptr_t)ae_str_{sid};", g.name);
        }
    }
    if test_runner {
        let _ = writeln!(out, "    int passed = 0, total = {};", module.tests.len());
        for (tname, tfn) in &module.tests {
            let _ = writeln!(out, "    ae_fn_{tfn}(); passed++;");
            let _ = writeln!(out, "    printf(\"  [PASS] %s\\n\", {});", c_escape(tname));
        }
        out.push_str("    printf(\"\\nAether tests: %d/%d passed!\\n\", passed, total);\n");
        out.push_str("    int64_t code = 0;\n");
    } else if module.functions.iter().any(|f| f.name == "main") {
        out.push_str("    int64_t code = ae_fn_main();\n");
    } else {
        out.push_str("    int64_t code = 0;\n");
    }
    if check_leaks {
        out.push_str("    if (ae_live_allocs != 0) {\n");
        out.push_str("        fprintf(stderr, \"[LEAK AUDIT FAILED] live_allocs=%lld (allocs=%lld, frees=%lld)\\n\", (long long)ae_live_allocs, (long long)ae_total_allocs, (long long)ae_total_frees);\n");
        out.push_str("        return 99;\n");
        out.push_str("    }\n");
        out.push_str("    fprintf(stderr, \"[LEAK AUDIT PASS] 0 leaked allocations (allocs=%lld, frees=%lld)\\n\", (long long)ae_total_allocs, (long long)ae_total_frees);\n");
    }
    out.push_str("    return (int)code;\n");
    out.push_str("}\n");

    out
}

fn emit_fn_sig(out: &mut String, f: &SsaFunction) {
    let ret = if f.ret_ty == SsaTy::Void { "void" } else { "int64_t" };
    let _ = write!(out, "static {ret} ae_fn_{}(", f.name);
    if f.params.is_empty() {
        out.push_str("void");
    } else {
        for (i, (pname, _)) in f.params.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            let _ = write!(out, "int64_t p_{i}_{}", sanitize(pname));
        }
    }
    out.push(')');
}

fn as_f64(v: Val, val_is_f64: &[bool]) -> String {
    if val_is_f64.get(v.0 as usize).copied().unwrap_or(false) {
        format!("v{}", v.0)
    } else {
        format!("ae_i2f(v{})", v.0)
    }
}

fn as_i64(v: Val, val_is_f64: &[bool]) -> String {
    if val_is_f64.get(v.0 as usize).copied().unwrap_or(false) {
        format!("ae_f2i(v{})", v.0)
    } else {
        format!("v{}", v.0)
    }
}

fn emit_from_f64(out: &mut String, dst: Option<Val>, val_is_f64: &[bool], expr: &str) {
    if let Some(d) = dst {
        if val_is_f64.get(d.0 as usize).copied().unwrap_or(false) {
            let _ = writeln!(out, "    v{} = {expr};", d.0);
        } else {
            let _ = writeln!(out, "    v{} = ae_f2i({expr});", d.0);
        }
    } else {
        let _ = writeln!(out, "    (void)({expr});");
    }
}

fn emit_from_i64(out: &mut String, dst: Option<Val>, val_is_f64: &[bool], expr: &str) {
    if let Some(d) = dst {
        if val_is_f64.get(d.0 as usize).copied().unwrap_or(false) {
            let _ = writeln!(out, "    v{} = ae_i2f({expr});", d.0);
        } else {
            let _ = writeln!(out, "    v{} = {expr};", d.0);
        }
    } else {
        let _ = writeln!(out, "    {expr};");
    }
}

fn emit_fn_body(out: &mut String, f: &SsaFunction) {
    emit_fn_sig(out, f);
    out.push_str(" {\n");

    // Determine native C `double` SSA values and non-address-taken scalar `double` slots
    // so optimizing C compilers keep f64 hot loops purely in XMM registers with zero bitcasts!
    let mut val_is_f64 = vec![false; f.next_val as usize];
    for (i, (_, ty)) in f.params.iter().enumerate() {
        if i < val_is_f64.len() && *ty == SsaTy::F64 {
            val_is_f64[i] = true;
        }
    }
    let mut slot_addr_taken = vec![false; f.slots.len()];
    for bb in &f.blocks {
        for inst in &bb.insts {
            if let Some(d) = inst.dst {
                if (d.0 as usize) < val_is_f64.len() && inst.ty == SsaTy::F64 {
                    val_is_f64[d.0 as usize] = true;
                }
            }
            if let InstKind::AddrOfSlot(sl) = inst.kind {
                if (sl.0 as usize) < slot_addr_taken.len() {
                    slot_addr_taken[sl.0 as usize] = true;
                }
            }
        }
    }
    let slot_is_f64: Vec<bool> = f
        .slots
        .iter()
        .enumerate()
        .map(|(i, sl)| sl.ty == SsaTy::F64 && sl.size_bytes <= 8 && !slot_addr_taken[i])
        .collect();

    // Declare SSA value temporaries (native `double` for f64, `int64_t` for integers/pointers)
    for v in 0..f.next_val {
        let is_f = val_is_f64[v as usize];
        if (v as usize) < f.params.len() {
            let pname = sanitize(&f.params[v as usize].0);
            if is_f {
                let _ = writeln!(out, "    double v{v} = ae_i2f(p_{v}_{pname});");
            } else {
                let _ = writeln!(out, "    int64_t v{v} = p_{v}_{pname};");
            }
        } else if is_f {
            let _ = writeln!(out, "    double v{v} = 0.0;");
        } else {
            let _ = writeln!(out, "    int64_t v{v} = 0;");
        }
    }

    // Declare stack slots (native `double` for non-aliased f64 scalars, `int64_t` for i64, unboxed `int64_t[N]` for structs/enums/arrays — ZERO malloc!)
    for (i, sl) in f.slots.iter().enumerate() {
        if sl.size_bytes <= 8 {
            if slot_is_f64[i] {
                let _ = writeln!(out, "    double s{} = 0.0;", sl.id.0);
            } else {
                let _ = writeln!(out, "    int64_t s{} = 0;", sl.id.0);
            }
        } else {
            let words = (sl.size_bytes + 7) / 8;
            let _ = writeln!(out, "    int64_t s{}[{words}] = {{0}};", sl.id.0);
        }
    }

    let _ = writeln!(out, "  __ae_tail_entry:;");

    for bb in &f.blocks {
        let _ = writeln!(out, "  bb_{}:;", bb.id.0);
        for inst in &bb.insts {
            emit_c_inst(out, inst, f, &val_is_f64, &slot_is_f64);
        }
        match &bb.term {
            Terminator::Jump(t) => {
                let _ = writeln!(out, "    goto bb_{};", t.0);
            }
            Terminator::Branch { cond, then_bb, else_bb } => {
                let _ = writeln!(
                    out,
                    "    if ({}) goto bb_{}; else goto bb_{};",
                    as_i64(*cond, &val_is_f64),
                    then_bb.0,
                    else_bb.0
                );
            }
            Terminator::Return(val) => {
                if f.ret_ty == SsaTy::Void {
                    out.push_str("    return;\n");
                } else if let Some(v) = val {
                    let _ = writeln!(out, "    return {};", as_i64(*v, &val_is_f64));
                } else {
                    out.push_str("    return 0;\n");
                }
            }
            Terminator::TailCall { callee, args } => {
                if callee == &f.name {
                    // Self-recursive `become` compiles to ZERO-STACK `goto __ae_tail_entry`!
                    for (i, a) in args.iter().enumerate() {
                        if val_is_f64.get(i).copied().unwrap_or(false) {
                            let _ = writeln!(out, "    double __tc_{i} = {};", as_f64(*a, &val_is_f64));
                        } else {
                            let _ = writeln!(out, "    int64_t __tc_{i} = {};", as_i64(*a, &val_is_f64));
                        }
                    }
                    for i in 0..args.len() {
                        let _ = writeln!(out, "    v{i} = __tc_{i};");
                    }
                    out.push_str("    goto __ae_tail_entry;\n");
                } else {
                    let alist: Vec<String> = args.iter().map(|a| as_i64(*a, &val_is_f64)).collect();
                    if f.ret_ty == SsaTy::Void {
                        let _ = writeln!(out, "    ae_fn_{callee}({}); return;", alist.join(", "));
                    } else {
                        let _ = writeln!(out, "    return ae_fn_{callee}({});", alist.join(", "));
                    }
                }
            }
            Terminator::Unreachable => {
                if f.ret_ty == SsaTy::Void {
                    out.push_str("    return;\n");
                } else {
                    out.push_str("    return 0;\n");
                }
            }
        }
    }

    out.push_str("}\n");
}

fn emit_c_inst(
    out: &mut String,
    inst: &Inst,
    f: &SsaFunction,
    val_is_f64: &[bool],
    slot_is_f64: &[bool],
) {
    match &inst.kind {
        InstKind::ConstInt(v) => {
            let expr = if *v == i64::MIN {
                "(-9223372036854775807LL - 1LL)".to_string()
            } else {
                format!("{v}LL")
            };
            emit_from_i64(out, inst.dst, val_is_f64, &expr);
        }
        InstKind::ConstFloat(v) => {
            emit_from_f64(out, inst.dst, val_is_f64, &format!("{v:.17e}"));
        }
        InstKind::ConstBool(b) => {
            emit_from_i64(out, inst.dst, val_is_f64, if *b { "1LL" } else { "0LL" });
        }
        InstKind::ConstStr(sid) => {
            emit_from_i64(out, inst.dst, val_is_f64, &format!("(int64_t)(uintptr_t)ae_str_{sid}"));
        }
        InstKind::Copy(s) => {
            if let Some(d) = inst.dst {
                if val_is_f64.get(d.0 as usize).copied().unwrap_or(false) {
                    let _ = writeln!(out, "    v{} = {};", d.0, as_f64(*s, val_is_f64));
                } else {
                    let _ = writeln!(out, "    v{} = {};", d.0, as_i64(*s, val_is_f64));
                }
            }
        }
        InstKind::LoadSlot(sl) => {
            let is_arr = f.slots[sl.0 as usize].size_bytes > 8;
            if is_arr {
                emit_from_i64(out, inst.dst, val_is_f64, &format!("(int64_t)(uintptr_t)s{}", sl.0));
            } else if slot_is_f64[sl.0 as usize] {
                emit_from_f64(out, inst.dst, val_is_f64, &format!("s{}", sl.0));
            } else {
                emit_from_i64(out, inst.dst, val_is_f64, &format!("s{}", sl.0));
            }
        }
        InstKind::StoreSlot { slot, val } => {
            if f.slots[slot.0 as usize].size_bytes <= 8 {
                if slot_is_f64[slot.0 as usize] {
                    let _ = writeln!(out, "    s{} = {};", slot.0, as_f64(*val, val_is_f64));
                } else {
                    let _ = writeln!(out, "    s{} = {};", slot.0, as_i64(*val, val_is_f64));
                }
            }
        }
        InstKind::AddrOfSlot(sl) => {
            let is_arr = f.slots[sl.0 as usize].size_bytes > 8;
            if is_arr {
                emit_from_i64(out, inst.dst, val_is_f64, &format!("(int64_t)(uintptr_t)s{}", sl.0));
            } else {
                emit_from_i64(out, inst.dst, val_is_f64, &format!("(int64_t)(uintptr_t)&s{}", sl.0));
            }
        }
        InstKind::LoadMem { base, offset, bytes } => {
            let b = as_i64(*base, val_is_f64);
            let expr = match bytes {
                1 => format!("(int64_t)(*(uint8_t*)((uintptr_t){b} + ({offset})))"),
                4 => format!("(int64_t)(*(uint32_t*)((uintptr_t){b} + ({offset})))"),
                _ => format!("(*(int64_t*)((uintptr_t){b} + ({offset})))"),
            };
            emit_from_i64(out, inst.dst, val_is_f64, &expr);
        }
        InstKind::StoreMem { base, offset, bytes, val } => {
            let b = as_i64(*base, val_is_f64);
            let v = as_i64(*val, val_is_f64);
            match bytes {
                1 => { let _ = writeln!(out, "    *(uint8_t*)((uintptr_t){b} + ({offset})) = (uint8_t){v};"); }
                4 => { let _ = writeln!(out, "    *(uint32_t*)((uintptr_t){b} + ({offset})) = (uint32_t){v};"); }
                _ => { let _ = writeln!(out, "    *(int64_t*)((uintptr_t){b} + ({offset})) = {v};"); }
            }
        }
        InstKind::LoadGlobal(name) => {
            emit_from_i64(out, inst.dst, val_is_f64, &format!("ae_g_{name}"));
        }
        InstKind::StoreGlobal { name, val } => {
            let _ = writeln!(out, "    ae_g_{name} = {};", as_i64(*val, val_is_f64));
        }
        InstKind::FnAddr(name) => {
            emit_from_i64(out, inst.dst, val_is_f64, &format!("(int64_t)(uintptr_t)&ae_fn_{name}"));
        }
        InstKind::UnaryOp { op, val, operand_ty } => match (op, operand_ty) {
            (SsaUnaryOp::Neg, SsaTy::F64) => {
                emit_from_f64(out, inst.dst, val_is_f64, &format!("(-{})", as_f64(*val, val_is_f64)));
            }
            (SsaUnaryOp::Neg, _) => {
                emit_from_i64(out, inst.dst, val_is_f64, &format!("(int64_t)(-(uint64_t){})", as_i64(*val, val_is_f64)));
            }
            (SsaUnaryOp::Not, _) => {
                emit_from_i64(out, inst.dst, val_is_f64, &format!("(!{} ? 1LL : 0LL)", as_i64(*val, val_is_f64)));
            }
            (SsaUnaryOp::BitNot, _) => {
                emit_from_i64(out, inst.dst, val_is_f64, &format!("(~{})", as_i64(*val, val_is_f64)));
            }
        },
        InstKind::Cast { val, from, to } => match (from, to) {
            (SsaTy::I64 | SsaTy::Bool, SsaTy::F64) => {
                emit_from_f64(out, inst.dst, val_is_f64, &format!("(double){}", as_i64(*val, val_is_f64)));
            }
            (SsaTy::F64, SsaTy::I64) => {
                emit_from_i64(out, inst.dst, val_is_f64, &format!("(int64_t){}", as_f64(*val, val_is_f64)));
            }
            (_, SsaTy::Bool) => {
                emit_from_i64(out, inst.dst, val_is_f64, &format!("({} != 0 ? 1LL : 0LL)", as_i64(*val, val_is_f64)));
            }
            _ => {
                if let Some(d) = inst.dst {
                    if val_is_f64.get(d.0 as usize).copied().unwrap_or(false) {
                        let _ = writeln!(out, "    v{} = {};", d.0, as_f64(*val, val_is_f64));
                    } else {
                        let _ = writeln!(out, "    v{} = {};", d.0, as_i64(*val, val_is_f64));
                    }
                }
            }
        },
        InstKind::BinOp {
            op,
            lhs,
            rhs,
            operand_ty,
            no_div0,
            ..
        } => {
            if *operand_ty == SsaTy::F64 {
                let a = as_f64(*lhs, val_is_f64);
                let b = as_f64(*rhs, val_is_f64);
                match op {
                    SsaBinOp::Add => emit_from_f64(out, inst.dst, val_is_f64, &format!("({a} + {b})")),
                    SsaBinOp::Sub => emit_from_f64(out, inst.dst, val_is_f64, &format!("({a} - {b})")),
                    SsaBinOp::Mul => emit_from_f64(out, inst.dst, val_is_f64, &format!("({a} * {b})")),
                    SsaBinOp::Div => emit_from_f64(out, inst.dst, val_is_f64, &format!("({a} / {b})")),
                    SsaBinOp::Eq => emit_from_i64(out, inst.dst, val_is_f64, &format!("({a} == {b} ? 1LL : 0LL)")),
                    SsaBinOp::Ne => emit_from_i64(out, inst.dst, val_is_f64, &format!("({a} != {b} ? 1LL : 0LL)")),
                    SsaBinOp::Lt => emit_from_i64(out, inst.dst, val_is_f64, &format!("({a} < {b} ? 1LL : 0LL)")),
                    SsaBinOp::Le => emit_from_i64(out, inst.dst, val_is_f64, &format!("({a} <= {b} ? 1LL : 0LL)")),
                    SsaBinOp::Gt => emit_from_i64(out, inst.dst, val_is_f64, &format!("({a} > {b} ? 1LL : 0LL)")),
                    SsaBinOp::Ge => emit_from_i64(out, inst.dst, val_is_f64, &format!("({a} >= {b} ? 1LL : 0LL)")),
                    _ => {}
                }
            } else {
                let a = as_i64(*lhs, val_is_f64);
                let b = as_i64(*rhs, val_is_f64);
                if matches!(op, SsaBinOp::Div | SsaBinOp::Rem) && !no_div0 {
                    let _ = writeln!(out, "    if ({b} == 0) ae_div0_trap();");
                }
                let expr = match op {
                    SsaBinOp::Add => format!("(int64_t)((uint64_t){a} + (uint64_t){b})"),
                    SsaBinOp::Sub => format!("(int64_t)((uint64_t){a} - (uint64_t){b})"),
                    SsaBinOp::Mul => format!("(int64_t)((uint64_t){a} * (uint64_t){b})"),
                    SsaBinOp::Div => format!("({a} / {b})"),
                    SsaBinOp::Rem => format!("({a} % {b})"),
                    SsaBinOp::BitAnd => format!("({a} & {b})"),
                    SsaBinOp::BitOr => format!("({a} | {b})"),
                    SsaBinOp::BitXor => format!("({a} ^ {b})"),
                    SsaBinOp::Shl => format!("(int64_t)((uint64_t){a} << ({b} & 63))"),
                    SsaBinOp::Shr => format!("({a} >> ({b} & 63))"),
                    SsaBinOp::Eq => format!("({a} == {b} ? 1LL : 0LL)"),
                    SsaBinOp::Ne => format!("({a} != {b} ? 1LL : 0LL)"),
                    SsaBinOp::Lt => format!("({a} < {b} ? 1LL : 0LL)"),
                    SsaBinOp::Le => format!("({a} <= {b} ? 1LL : 0LL)"),
                    SsaBinOp::Gt => format!("({a} > {b} ? 1LL : 0LL)"),
                    SsaBinOp::Ge => format!("({a} >= {b} ? 1LL : 0LL)"),
                };
                emit_from_i64(out, inst.dst, val_is_f64, &expr);
            }
        }
        InstKind::Call { callee, args } => {
            let alist: Vec<String> = args.iter().map(|a| as_i64(*a, val_is_f64)).collect();
            let expr = format!("ae_fn_{callee}({})", alist.join(", "));
            if inst.dst.is_some() {
                emit_from_i64(out, inst.dst, val_is_f64, &expr);
            } else {
                let _ = writeln!(out, "    {expr};");
            }
        }
        InstKind::CallIndirect { fn_ptr, env_ptr, args } => {
            let mut ptypes = vec!["int64_t"];
            let mut alist = vec![as_i64(*env_ptr, val_is_f64)];
            for a in args {
                ptypes.push("int64_t");
                alist.push(as_i64(*a, val_is_f64));
            }
            let expr = format!(
                "((int64_t(*)({}))(uintptr_t){})({})",
                ptypes.join(", "),
                as_i64(*fn_ptr, val_is_f64),
                alist.join(", ")
            );
            emit_from_i64(out, inst.dst, val_is_f64, &expr);
        }
        InstKind::Builtin { name, args, .. } => {
            // Direct native <math.h> C intrinsics on `double` (compiles to single SSE2 `sqrtsd` etc.!)
            match (name.as_str(), args.len()) {
                ("math_sqrt", 1) => {
                    emit_from_f64(out, inst.dst, val_is_f64, &format!("sqrt({})", as_f64(args[0], val_is_f64)));
                    return;
                }
                ("math_sin", 1) => {
                    emit_from_f64(out, inst.dst, val_is_f64, &format!("sin({})", as_f64(args[0], val_is_f64)));
                    return;
                }
                ("math_cos", 1) => {
                    emit_from_f64(out, inst.dst, val_is_f64, &format!("cos({})", as_f64(args[0], val_is_f64)));
                    return;
                }
                ("math_abs", 1) => {
                    emit_from_f64(out, inst.dst, val_is_f64, &format!("fabs({})", as_f64(args[0], val_is_f64)));
                    return;
                }
                ("math_floor", 1) => {
                    emit_from_f64(out, inst.dst, val_is_f64, &format!("floor({})", as_f64(args[0], val_is_f64)));
                    return;
                }
                ("math_ceil", 1) => {
                    emit_from_f64(out, inst.dst, val_is_f64, &format!("ceil({})", as_f64(args[0], val_is_f64)));
                    return;
                }
                ("math_exp", 1) => {
                    emit_from_f64(out, inst.dst, val_is_f64, &format!("exp({})", as_f64(args[0], val_is_f64)));
                    return;
                }
                ("math_log", 1) => {
                    emit_from_f64(out, inst.dst, val_is_f64, &format!("log({})", as_f64(args[0], val_is_f64)));
                    return;
                }
                ("math_pow", 2) => {
                    emit_from_f64(
                        out,
                        inst.dst,
                        val_is_f64,
                        &format!("pow({}, {})", as_f64(args[0], val_is_f64), as_f64(args[1], val_is_f64)),
                    );
                    return;
                }
                _ => {}
            }
            let cname = map_builtin_c_name(name);
            let alist: Vec<String> = args.iter().map(|a| as_i64(*a, val_is_f64)).collect();
            let is_void = matches!(
                cname.as_str(),
                "ae_vec_push"
                    | "ae_vec_clear"
                    | "ae_vec_set"
                    | "ae_vec_set_unchecked"
                    | "ae_vec_free"
                    | "ae_bytes_push"
                    | "ae_bytes_set"
                    | "ae_bytes_set_unchecked"
                    | "ae_bytes_free"
                    | "ae_arr_set"
                    | "ae_arr_set_unchecked"
                    | "ae_map_insert"
                    | "ae_map_free"
                    | "ae_heap_push"
                    | "ae_heap_free"
                    | "ae_sort_asc"
                    | "ae_sb_push_byte"
                    | "ae_sb_push_str"
                    | "ae_sb_free"
                    | "ae_str_free"
                    | "ae_json_free"
                    | "ae_chan_send"
                    | "ae_chan_free"
                    | "ae_parallel_for"
                    | "ae_assert"
                    | "ae_panic_str"
                    | "ae_println_i64"
                    | "ae_print_i64"
                    | "ae_println_f64"
                    | "ae_print_f64"
                    | "ae_println_bool"
                    | "ae_println_str"
                    | "ae_print_str"
                    | "ae_eprintln_str"
                    | "ae_raw_free"
                    | "ae_arena_free"
            );
            let call = format!("{cname}({})", alist.join(", "));
            if is_void {
                let _ = writeln!(out, "    {call};");
            } else {
                emit_from_i64(out, inst.dst, val_is_f64, &call);
            }
        }
        InstKind::EffectPush { effect_id, op_id, handler_fn, env_ptr, .. } => {
            let key = ((*effect_id as u64) << 32) | (*op_id as u64);
            let _ = writeln!(
                out,
                "    ae_eff_push({key}ULL, (void*)&ae_fn_{handler_fn}, {});",
                as_i64(*env_ptr, val_is_f64)
            );
        }
        InstKind::EffectPop(cnt) => {
            let _ = writeln!(out, "    ae_eff_pop({cnt});");
        }
        InstKind::EffectPerform { effect_id, op_id, args } => {
            let key = ((*effect_id as u64) << 32) | (*op_id as u64);
            let a0 = args.first().map(|v| as_i64(*v, val_is_f64)).unwrap_or_else(|| "0".into());
            let a1 = args.get(1).map(|v| as_i64(*v, val_is_f64)).unwrap_or_else(|| "0".into());
            let a2 = args.get(2).map(|v| as_i64(*v, val_is_f64)).unwrap_or_else(|| "0".into());
            emit_from_i64(out, inst.dst, val_is_f64, &format!("ae_eff_perform({key}ULL, {a0}, {a1}, {a2})"));
        }
        InstKind::EffectIsAborted => {
            emit_from_i64(out, inst.dst, val_is_f64, "ae_eff_is_aborted()");
        }
        InstKind::EffectGetAbortVal => {
            emit_from_i64(out, inst.dst, val_is_f64, "ae_eff_get_abort()");
        }
        InstKind::EffectClearAbort => {
            out.push_str("    ae_eff_clear_abort();\n");
        }
        InstKind::EffectSetAbort(v) => {
            let _ = writeln!(out, "    ae_eff_set_abort({});", as_i64(*v, val_is_f64));
        }
        InstKind::Drop { val, kind } => {
            let dfn = match kind {
                DropKind::Vec => "ae_vec_free",
                DropKind::Bytes => "ae_bytes_free",
                DropKind::Map => "ae_map_free",
                DropKind::BinaryHeap => "ae_heap_free",
                DropKind::JsonDoc => "ae_json_free",
                DropKind::StringBuilder => "ae_sb_free",
                DropKind::Arena => "ae_arena_free",
                DropKind::OwnedStr => "ae_str_free",
                DropKind::Chan => "ae_chan_free",
                DropKind::RawFree => "ae_raw_free",
            };
            let _ = writeln!(out, "    {dfn}({});", as_i64(*val, val_is_f64));
        }
    }
}

fn map_builtin_c_name(name: &str) -> String {
    match name {
        "vec_push_f64" => "ae_vec_push".into(),
        "vec_pop_f64" => "ae_vec_pop".into(),
        "vec_get_f64" => "ae_vec_get".into(),
        "vec_set_f64" => "ae_vec_set".into(),
        "vec_get_f64_unchecked" => "ae_vec_get_unchecked".into(),
        "vec_set_f64_unchecked" => "ae_vec_set_unchecked".into(),
        other => format!("ae_{other}"),
    }
}

fn sanitize(name: &str) -> String {
    name.chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' })
        .collect()
}

fn c_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for b in s.bytes() {
        match b {
            b'"' => out.push_str("\\\""),
            b'\\' => out.push_str("\\\\"),
            b'\n' => out.push_str("\\n"),
            b'\r' => out.push_str("\\r"),
            b'\t' => out.push_str("\\t"),
            0x20..=0x7E => out.push(b as char),
            _ => {
                let _ = write!(out, "\\x{:02x}", b);
            }
        }
    }
    out.push('"');
    out
}
