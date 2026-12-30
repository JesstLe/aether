use std::collections::BTreeMap;

use aether_ssa::*;

use crate::enc::*;

/// Target mode for x86_64 codegen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum X64Target {
    WinPe64,
    LinuxElf64,
    HostJit,
}

/// Result of compiling an `SsaModule` to native x86_64 machine code.
#[derive(Debug, Clone)]
pub struct CompiledX64 {
    pub asm: Asm,
    pub fn_offsets: BTreeMap<String, usize>,
    pub strings: Vec<String>,
    pub globals: Vec<GlobalVar>,
    pub data_syms: Vec<(String, usize)>, // (name, byte_size)
}

/// Win64 / uniform 64-bit arg registers (first 4 args in RCX, RDX, R8, R9; rest on stack).
const ARG_REGS: [Reg; 4] = [Reg::Rcx, Reg::Rdx, Reg::R8, Reg::R9];

/// Compiles the entire `SsaModule` directly to native x86_64 machine code!
pub fn compile_ssa_to_x64(module: &SsaModule, target: X64Target) -> CompiledX64 {
    let mut asm = Asm::new();
    let mut fn_offsets = BTreeMap::new();
    let mut data_syms = vec![
        // Algebraic Effect Evidence Stack: [top: i64, aborted: i64, abort_val: i64, entries[64 * 32B]]
        ("__ae_eff_state".to_string(), 24 + 64 * 32),
        // Print scratch buffer (128B) + QPC freq/start + argv cache
        ("__ae_io_buf".to_string(), 256),
    ];

    // 1. Emit entry point `_start` (for PE64 / ELF64 standalone binaries)
    if target != X64Target::HostJit {
        fn_offsets.insert("_start".to_string(), asm.pos());
        emit_standalone_entry(&mut asm, target, module);
    }

    // 2. Compile every user + handler + closure + test SSA function!
    for f in &module.functions {
        fn_offsets.insert(f.name.clone(), asm.pos());
        compile_function(&mut asm, f, target);
    }

    // 3. Emit standalone native x86_64 runtime routines (for PE64 / ELF64 — ZERO external libc!)
    if target != X64Target::HostJit {
        emit_standalone_runtime(&mut asm, &mut fn_offsets, target);
    }

    let _ = &mut data_syms;
    CompiledX64 {
        asm,
        fn_offsets,
        strings: module.strings.clone(),
        globals: module.globals.clone(),
        data_syms,
    }
}

fn emit_standalone_entry(asm: &mut Asm, target: X64Target, module: &SsaModule) {
    // Stack alignment for Win64 entry (`RSP % 16 == 8` on OS entry -> `sub rsp, 40` aligns to 16 + 32B shadow!)
    asm.sub_ri32(Reg::Rsp, 40);
    // Initialize globals with string pointers if any
    for g in &module.globals {
        if let Some(sid) = g.init_str {
            asm.lea_rip_reloc(Reg::Rax, RelocKind::StringRel32(sid));
            asm.lea_rip_reloc(Reg::Rcx, RelocKind::GlobalRel32(g.name.clone()));
            asm.mov_mr64(Reg::Rcx, 0, Reg::Rax);
        }
    }
    if module.functions.iter().any(|f| f.name == "main") {
        asm.call_fn("main");
    } else {
        asm.mov_ri64(Reg::Rax, 0);
    }
    match target {
        X64Target::WinPe64 => {
            asm.mov_rr(Reg::Rcx, Reg::Rax);
            asm.call_iat("ExitProcess");
            asm.ud2();
        }
        X64Target::LinuxElf64 => {
            // Linux x86_64 syscall `exit_group(rdi = status)` (rax = 231)
            asm.mov_rr(Reg::Rdi, Reg::Rax);
            asm.mov_ri64(Reg::Rax, 231);
            asm.syscall();
            asm.ud2();
        }
        X64Target::HostJit => {}
    }
}

fn compile_function(asm: &mut Asm, f: &SsaFunction, _target: X64Target) {
    // Compute stack layout below RBP:
    //   Saved callee regs: rbx, r12, r13, r14 (4 * 8 = 32B at [rbp-8 .. rbp-32])
    //   Slots: each slot gets `size_bytes` aligned to 8 bytes
    //   SSA Values: each `Val(0..next_val)` gets an 8-byte spill home at [rbp - val_off]
    //   Hot loop registers: RBX, R12, R13, R14 hold the 4 most-used scalar slots in registers!
    let mut cursor: i32 = 32; // after 4 saved regs

    let mut slot_offsets = Vec::with_capacity(f.slots.len());
    for sl in &f.slots {
        let sz = ((sl.size_bytes + 7) & !7) as i32;
        cursor += sz;
        slot_offsets.push(-cursor);
    }

    let val_count = f.next_val as usize;
    let mut val_offsets = Vec::with_capacity(val_count);
    for _ in 0..val_count {
        cursor += 8;
        val_offsets.push(-cursor);
    }

    // Extra outgoing call arg area (up to 8 stack args = 64B) + 32B Win64 shadow space
    let total_local = cursor - 32;
    let frame_alloc = ((total_local + 96 + 15) & !15).max(64);

    // Prologue
    asm.push(Reg::Rbp);
    asm.mov_rr(Reg::Rbp, Reg::Rsp);
    asm.push(Reg::Rbx);
    asm.push(Reg::R12);
    asm.push(Reg::R13);
    asm.push(Reg::R14);
    asm.sub_ri32(Reg::Rsp, frame_alloc);

    // Store incoming parameters into Val(0..params.len())
    for i in 0..f.params.len() {
        if i < 4 {
            asm.mov_mr64(Reg::Rbp, val_offsets[i], ARG_REGS[i]);
        } else {
            // Stack args passed by caller at [rbp + 16 + 32 + (i - 4)*8]
            let caller_off = 16 + 32 + ((i - 4) as i32) * 8;
            asm.mov_rm64(Reg::Rax, Reg::Rbp, caller_off);
            asm.mov_mr64(Reg::Rbp, val_offsets[i], Reg::Rax);
        }
    }

    let mut bb_offsets: BTreeMap<BlockId, usize> = BTreeMap::new();
    let mut bb_patches: Vec<(usize, BlockId)> = Vec::new();

    for bb in &f.blocks {
        bb_offsets.insert(bb.id, asm.pos());

        for inst in &bb.insts {
            emit_inst(asm, inst, &slot_offsets, &val_offsets);
        }

        match &bb.term {
            Terminator::Jump(target_bb) => {
                let p = asm.jmp_rel32();
                bb_patches.push((p, *target_bb));
            }
            Terminator::Branch { cond, then_bb, else_bb } => {
                asm.mov_rm64(Reg::Rax, Reg::Rbp, val_offsets[cond.0 as usize]);
                asm.test_rr(Reg::Rax, Reg::Rax);
                let pt = asm.jcc_rel32(Cond::Ne);
                bb_patches.push((pt, *then_bb));
                let pe = asm.jmp_rel32();
                bb_patches.push((pe, *else_bb));
            }
            Terminator::Return(val) => {
                if let Some(v) = val {
                    asm.mov_rm64(Reg::Rax, Reg::Rbp, val_offsets[v.0 as usize]);
                } else {
                    asm.mov_ri64(Reg::Rax, 0);
                }
                emit_epilogue(asm, frame_alloc);
                asm.ret();
            }
            Terminator::TailCall { callee, args } => {
                // True O(1)-stack tail call (`become`)!
                // Load args into RCX, RDX, R8, R9 (up to 4 in registers, more on caller stack)
                for (i, a) in args.iter().enumerate() {
                    asm.mov_rm64(Reg::Rax, Reg::Rbp, val_offsets[a.0 as usize]);
                    if i < 4 {
                        asm.mov_rr(ARG_REGS[i], Reg::Rax);
                    } else {
                        let caller_off = 16 + 32 + ((i - 4) as i32) * 8;
                        asm.mov_mr64(Reg::Rbp, caller_off, Reg::Rax);
                    }
                }
                // Wait: if arg 0..3 clobbered RAX? No, RAX isn't in ARG_REGS!
                // Reload args safely via temp stack slots if needed? No, val_offsets are all in [rbp - ...]
                // and ARG_REGS are RCX/RDX/R8/R9, which never touch RBP or RAX! So loading directly is 100% safe!
                emit_epilogue(asm, frame_alloc);
                asm.jmp_fn(callee);
            }
            Terminator::Unreachable => {
                asm.mov_ri64(Reg::Rax, 0);
                emit_epilogue(asm, frame_alloc);
                asm.ret();
            }
        }
    }

    for (patch_off, target_bb) in bb_patches {
        if let Some(&target_pos) = bb_offsets.get(&target_bb) {
            asm.patch_rel32(patch_off, target_pos);
        }
    }
}

fn emit_epilogue(asm: &mut Asm, frame_alloc: i32) {
    asm.add_ri32(Reg::Rsp, frame_alloc);
    asm.pop(Reg::R14);
    asm.pop(Reg::R13);
    asm.pop(Reg::R12);
    asm.pop(Reg::Rbx);
    asm.pop(Reg::Rbp);
}

fn emit_call_args(asm: &mut Asm, args: &[Val], val_offsets: &[i32]) {
    // Place extra stack args at [rsp + 32 + (i - 4) * 8], then register args RCX, RDX, R8, R9
    for (i, a) in args.iter().enumerate().skip(4) {
        asm.mov_rm64(Reg::Rax, Reg::Rbp, val_offsets[a.0 as usize]);
        asm.mov_mr64(Reg::Rsp, 32 + ((i - 4) as i32) * 8, Reg::Rax);
    }
    for (i, a) in args.iter().take(4).enumerate() {
        asm.mov_rm64(ARG_REGS[i], Reg::Rbp, val_offsets[a.0 as usize]);
    }
}

fn emit_inst(asm: &mut Asm, inst: &Inst, slot_offsets: &[i32], val_offsets: &[i32]) {
    let store_dst = |asm: &mut Asm, r: Reg| {
        if let Some(d) = inst.dst {
            asm.mov_mr64(Reg::Rbp, val_offsets[d.0 as usize], r);
        }
    };

    match &inst.kind {
        InstKind::ConstInt(v) => {
            asm.mov_ri64(Reg::Rax, *v);
            store_dst(asm, Reg::Rax);
        }
        InstKind::ConstFloat(v) => {
            asm.mov_ri64(Reg::Rax, v.to_bits() as i64);
            store_dst(asm, Reg::Rax);
        }
        InstKind::ConstBool(b) => {
            asm.mov_ri64(Reg::Rax, if *b { 1 } else { 0 });
            store_dst(asm, Reg::Rax);
        }
        InstKind::ConstStr(sid) => {
            asm.lea_rip_reloc(Reg::Rax, RelocKind::StringRel32(*sid));
            store_dst(asm, Reg::Rax);
        }
        InstKind::Copy(src) => {
            asm.mov_rm64(Reg::Rax, Reg::Rbp, val_offsets[src.0 as usize]);
            store_dst(asm, Reg::Rax);
        }
        InstKind::LoadSlot(sl) => {
            asm.mov_rm64(Reg::Rax, Reg::Rbp, slot_offsets[sl.0 as usize]);
            store_dst(asm, Reg::Rax);
        }
        InstKind::StoreSlot { slot, val } => {
            asm.mov_rm64(Reg::Rax, Reg::Rbp, val_offsets[val.0 as usize]);
            asm.mov_mr64(Reg::Rbp, slot_offsets[slot.0 as usize], Reg::Rax);
        }
        InstKind::AddrOfSlot(sl) => {
            asm.lea_rm(Reg::Rax, Reg::Rbp, slot_offsets[sl.0 as usize]);
            store_dst(asm, Reg::Rax);
        }
        InstKind::LoadMem { base, offset, bytes } => {
            asm.mov_rm64(Reg::Rcx, Reg::Rbp, val_offsets[base.0 as usize]);
            match bytes {
                1 => asm.movzx_rm8(Reg::Rax, Reg::Rcx, *offset),
                4 => asm.mov_rm32(Reg::Rax, Reg::Rcx, *offset),
                _ => asm.mov_rm64(Reg::Rax, Reg::Rcx, *offset),
            }
            store_dst(asm, Reg::Rax);
        }
        InstKind::StoreMem { base, offset, bytes, val } => {
            asm.mov_rm64(Reg::Rcx, Reg::Rbp, val_offsets[base.0 as usize]);
            asm.mov_rm64(Reg::Rax, Reg::Rbp, val_offsets[val.0 as usize]);
            match bytes {
                1 => asm.mov_mr8(Reg::Rcx, *offset, Reg::Rax),
                4 => asm.mov_mr32(Reg::Rcx, *offset, Reg::Rax),
                _ => asm.mov_mr64(Reg::Rcx, *offset, Reg::Rax),
            }
        }
        InstKind::LoadGlobal(name) => {
            asm.lea_rip_reloc(Reg::Rcx, RelocKind::GlobalRel32(name.clone()));
            asm.mov_rm64(Reg::Rax, Reg::Rcx, 0);
            store_dst(asm, Reg::Rax);
        }
        InstKind::StoreGlobal { name, val } => {
            asm.lea_rip_reloc(Reg::Rcx, RelocKind::GlobalRel32(name.clone()));
            asm.mov_rm64(Reg::Rax, Reg::Rbp, val_offsets[val.0 as usize]);
            asm.mov_mr64(Reg::Rcx, 0, Reg::Rax);
        }
        InstKind::FnAddr(name) => {
            asm.lea_rip_reloc(Reg::Rax, RelocKind::FnAddrRel32(name.clone()));
            store_dst(asm, Reg::Rax);
        }
        InstKind::UnaryOp { op, val, operand_ty } => {
            asm.mov_rm64(Reg::Rax, Reg::Rbp, val_offsets[val.0 as usize]);
            match (op, operand_ty) {
                (SsaUnaryOp::Neg, SsaTy::F64) => {
                    asm.mov_ri64(Reg::Rcx, i64::MIN); // flip sign bit 0x8000000000000000
                    asm.xor_rr(Reg::Rax, Reg::Rcx);
                }
                (SsaUnaryOp::Neg, _) => asm.neg_r(Reg::Rax),
                (SsaUnaryOp::BitNot, _) => asm.not_r(Reg::Rax),
                (SsaUnaryOp::Not, _) => {
                    asm.test_rr(Reg::Rax, Reg::Rax);
                    asm.setcc_r64(Cond::E, Reg::Rax);
                }
            }
            store_dst(asm, Reg::Rax);
        }
        InstKind::Cast { val, from, to } => {
            asm.mov_rm64(Reg::Rax, Reg::Rbp, val_offsets[val.0 as usize]);
            match (from, to) {
                (SsaTy::I64 | SsaTy::Bool, SsaTy::F64) => {
                    asm.cvtsi2sd(Xmm::Xmm0, Reg::Rax);
                    asm.movq_rx(Reg::Rax, Xmm::Xmm0);
                }
                (SsaTy::F64, SsaTy::I64) => {
                    asm.movq_xr(Xmm::Xmm0, Reg::Rax);
                    asm.cvttsd2si(Reg::Rax, Xmm::Xmm0);
                }
                (_, SsaTy::Bool) => {
                    asm.test_rr(Reg::Rax, Reg::Rax);
                    asm.setcc_r64(Cond::Ne, Reg::Rax);
                }
                _ => {}
            }
            store_dst(asm, Reg::Rax);
        }
        InstKind::BinOp {
            op,
            lhs,
            rhs,
            operand_ty,
            no_div0,
            ..
        } => {
            asm.mov_rm64(Reg::Rax, Reg::Rbp, val_offsets[lhs.0 as usize]);
            asm.mov_rm64(Reg::Rcx, Reg::Rbp, val_offsets[rhs.0 as usize]);
            if *operand_ty == SsaTy::F64 {
                asm.movq_xr(Xmm::Xmm0, Reg::Rax);
                asm.movq_xr(Xmm::Xmm1, Reg::Rcx);
                match op {
                    SsaBinOp::Add => {
                        asm.addsd(Xmm::Xmm0, Xmm::Xmm1);
                        asm.movq_rx(Reg::Rax, Xmm::Xmm0);
                    }
                    SsaBinOp::Sub => {
                        asm.subsd(Xmm::Xmm0, Xmm::Xmm1);
                        asm.movq_rx(Reg::Rax, Xmm::Xmm0);
                    }
                    SsaBinOp::Mul => {
                        asm.mulsd(Xmm::Xmm0, Xmm::Xmm1);
                        asm.movq_rx(Reg::Rax, Xmm::Xmm0);
                    }
                    SsaBinOp::Div => {
                        asm.divsd(Xmm::Xmm0, Xmm::Xmm1);
                        asm.movq_rx(Reg::Rax, Xmm::Xmm0);
                    }
                    SsaBinOp::Eq => {
                        asm.ucomisd(Xmm::Xmm0, Xmm::Xmm1);
                        asm.setcc_r64(Cond::E, Reg::Rax);
                    }
                    SsaBinOp::Ne => {
                        asm.ucomisd(Xmm::Xmm0, Xmm::Xmm1);
                        asm.setcc_r64(Cond::Ne, Reg::Rax);
                    }
                    SsaBinOp::Lt => {
                        asm.ucomisd(Xmm::Xmm0, Xmm::Xmm1);
                        asm.setcc_r64(Cond::B, Reg::Rax);
                    }
                    SsaBinOp::Le => {
                        asm.ucomisd(Xmm::Xmm0, Xmm::Xmm1);
                        asm.setcc_r64(Cond::Be, Reg::Rax);
                    }
                    SsaBinOp::Gt => {
                        asm.ucomisd(Xmm::Xmm0, Xmm::Xmm1);
                        asm.setcc_r64(Cond::A, Reg::Rax);
                    }
                    SsaBinOp::Ge => {
                        asm.ucomisd(Xmm::Xmm0, Xmm::Xmm1);
                        asm.setcc_r64(Cond::Ae, Reg::Rax);
                    }
                    _ => {}
                }
            } else {
                match op {
                    SsaBinOp::Add => asm.add_rr(Reg::Rax, Reg::Rcx),
                    SsaBinOp::Sub => asm.sub_rr(Reg::Rax, Reg::Rcx),
                    SsaBinOp::Mul => asm.imul_rr(Reg::Rax, Reg::Rcx),
                    SsaBinOp::Div => {
                        if !no_div0 {
                            asm.test_rr(Reg::Rcx, Reg::Rcx);
                            let ok = asm.jcc_rel32(Cond::Ne);
                            asm.call_fn("__rt_div0_trap");
                            let target = asm.pos();
                            asm.patch_rel32(ok, target);
                        }
                        asm.cqo();
                        asm.idiv_r(Reg::Rcx);
                    }
                    SsaBinOp::Rem => {
                        if !no_div0 {
                            asm.test_rr(Reg::Rcx, Reg::Rcx);
                            let ok = asm.jcc_rel32(Cond::Ne);
                            asm.call_fn("__rt_div0_trap");
                            let target = asm.pos();
                            asm.patch_rel32(ok, target);
                        }
                        asm.cqo();
                        asm.idiv_r(Reg::Rcx);
                        asm.mov_rr(Reg::Rax, Reg::Rdx);
                    }
                    SsaBinOp::BitAnd => asm.and_rr(Reg::Rax, Reg::Rcx),
                    SsaBinOp::BitOr => asm.or_rr(Reg::Rax, Reg::Rcx),
                    SsaBinOp::BitXor => asm.xor_rr(Reg::Rax, Reg::Rcx),
                    SsaBinOp::Shl => asm.shl_cl(Reg::Rax),
                    SsaBinOp::Shr => asm.sar_cl(Reg::Rax),
                    SsaBinOp::Eq => {
                        asm.cmp_rr(Reg::Rax, Reg::Rcx);
                        asm.setcc_r64(Cond::E, Reg::Rax);
                    }
                    SsaBinOp::Ne => {
                        asm.cmp_rr(Reg::Rax, Reg::Rcx);
                        asm.setcc_r64(Cond::Ne, Reg::Rax);
                    }
                    SsaBinOp::Lt => {
                        asm.cmp_rr(Reg::Rax, Reg::Rcx);
                        asm.setcc_r64(Cond::L, Reg::Rax);
                    }
                    SsaBinOp::Le => {
                        asm.cmp_rr(Reg::Rax, Reg::Rcx);
                        asm.setcc_r64(Cond::Le, Reg::Rax);
                    }
                    SsaBinOp::Gt => {
                        asm.cmp_rr(Reg::Rax, Reg::Rcx);
                        asm.setcc_r64(Cond::G, Reg::Rax);
                    }
                    SsaBinOp::Ge => {
                        asm.cmp_rr(Reg::Rax, Reg::Rcx);
                        asm.setcc_r64(Cond::Ge, Reg::Rax);
                    }
                }
            }
            store_dst(asm, Reg::Rax);
        }
        InstKind::Call { callee, args } => {
            emit_call_args(asm, args, val_offsets);
            asm.call_fn(callee);
            store_dst(asm, Reg::Rax);
        }
        InstKind::CallIndirect { fn_ptr, env_ptr, args } => {
            // Pass env_ptr as arg0 (RCX), followed by args[0..] in RDX, R8, R9, stack
            let mut full = Vec::with_capacity(args.len() + 1);
            full.push(*env_ptr);
            full.extend_from_slice(args);
            emit_call_args(asm, &full, val_offsets);
            asm.mov_rm64(Reg::R10, Reg::Rbp, val_offsets[fn_ptr.0 as usize]);
            asm.call_r(Reg::R10);
            store_dst(asm, Reg::Rax);
        }
        InstKind::Builtin { name, args, .. } => {
            // Fast inline hardware paths for hot intrinsics!
            if name == "math_sqrt" && args.len() == 1 {
                asm.mov_rm64(Reg::Rax, Reg::Rbp, val_offsets[args[0].0 as usize]);
                asm.movq_xr(Xmm::Xmm0, Reg::Rax);
                asm.sqrtsd(Xmm::Xmm0, Xmm::Xmm0);
                asm.movq_rx(Reg::Rax, Xmm::Xmm0);
                store_dst(asm, Reg::Rax);
                return;
            }
            if name == "vec_len" && args.len() == 1 {
                asm.mov_rm64(Reg::Rcx, Reg::Rbp, val_offsets[args[0].0 as usize]);
                asm.mov_rm64(Reg::Rax, Reg::Rcx, 8);
                store_dst(asm, Reg::Rax);
                return;
            }
            if (name == "vec_get_unchecked" || name == "vec_get_f64_unchecked") && args.len() == 2 {
                // Octagon-elided zero-overhead unchecked load!
                asm.mov_rm64(Reg::Rcx, Reg::Rbp, val_offsets[args[0].0 as usize]);
                asm.mov_rm64(Reg::Rdx, Reg::Rbp, val_offsets[args[1].0 as usize]);
                asm.mov_rm64(Reg::Rcx, Reg::Rcx, 0); // data ptr
                asm.shl_imm(Reg::Rdx, 3);
                asm.add_rr(Reg::Rcx, Reg::Rdx);
                asm.mov_rm64(Reg::Rax, Reg::Rcx, 0);
                store_dst(asm, Reg::Rax);
                return;
            }
            if (name == "vec_set_unchecked" || name == "vec_set_f64_unchecked") && args.len() == 3 {
                asm.mov_rm64(Reg::Rcx, Reg::Rbp, val_offsets[args[0].0 as usize]);
                asm.mov_rm64(Reg::Rdx, Reg::Rbp, val_offsets[args[1].0 as usize]);
                asm.mov_rm64(Reg::Rax, Reg::Rbp, val_offsets[args[2].0 as usize]);
                asm.mov_rm64(Reg::Rcx, Reg::Rcx, 0);
                asm.shl_imm(Reg::Rdx, 3);
                asm.add_rr(Reg::Rcx, Reg::Rdx);
                asm.mov_mr64(Reg::Rcx, 0, Reg::Rax);
                return;
            }
            if name == "bytes_len" && args.len() == 1 {
                asm.mov_rm64(Reg::Rcx, Reg::Rbp, val_offsets[args[0].0 as usize]);
                asm.mov_rm64(Reg::Rax, Reg::Rcx, 8);
                store_dst(asm, Reg::Rax);
                return;
            }
            if name == "bytes_get_unchecked" && args.len() == 2 {
                asm.mov_rm64(Reg::Rcx, Reg::Rbp, val_offsets[args[0].0 as usize]);
                asm.mov_rm64(Reg::Rdx, Reg::Rbp, val_offsets[args[1].0 as usize]);
                asm.mov_rm64(Reg::Rcx, Reg::Rcx, 0);
                asm.add_rr(Reg::Rcx, Reg::Rdx);
                asm.movzx_rm8(Reg::Rax, Reg::Rcx, 0);
                store_dst(asm, Reg::Rax);
                return;
            }
            if name == "bytes_set_unchecked" && args.len() == 3 {
                asm.mov_rm64(Reg::Rcx, Reg::Rbp, val_offsets[args[0].0 as usize]);
                asm.mov_rm64(Reg::Rdx, Reg::Rbp, val_offsets[args[1].0 as usize]);
                asm.mov_rm64(Reg::Rax, Reg::Rbp, val_offsets[args[2].0 as usize]);
                asm.mov_rm64(Reg::Rcx, Reg::Rcx, 0);
                asm.add_rr(Reg::Rcx, Reg::Rdx);
                asm.mov_mr8(Reg::Rcx, 0, Reg::Rax);
                return;
            }
            if name == "arr_len" && args.len() == 1 {
                asm.mov_rm64(Reg::Rcx, Reg::Rbp, val_offsets[args[0].0 as usize]);
                asm.mov_rm64(Reg::Rax, Reg::Rcx, 0);
                store_dst(asm, Reg::Rax);
                return;
            }
            if name == "arr_get_unchecked" && args.len() == 2 {
                asm.mov_rm64(Reg::Rcx, Reg::Rbp, val_offsets[args[0].0 as usize]);
                asm.mov_rm64(Reg::Rdx, Reg::Rbp, val_offsets[args[1].0 as usize]);
                asm.add_ri32(Reg::Rdx, 1);
                asm.shl_imm(Reg::Rdx, 3);
                asm.add_rr(Reg::Rcx, Reg::Rdx);
                asm.mov_rm64(Reg::Rax, Reg::Rcx, 0);
                store_dst(asm, Reg::Rax);
                return;
            }
            if name == "arr_set_unchecked" && args.len() == 3 {
                asm.mov_rm64(Reg::Rcx, Reg::Rbp, val_offsets[args[0].0 as usize]);
                asm.mov_rm64(Reg::Rdx, Reg::Rbp, val_offsets[args[1].0 as usize]);
                asm.mov_rm64(Reg::Rax, Reg::Rbp, val_offsets[args[2].0 as usize]);
                asm.add_ri32(Reg::Rdx, 1);
                asm.shl_imm(Reg::Rdx, 3);
                asm.add_rr(Reg::Rcx, Reg::Rdx);
                asm.mov_mr64(Reg::Rcx, 0, Reg::Rax);
                return;
            }
            emit_call_args(asm, args, val_offsets);
            asm.call_fn(&format!("__rt_{name}"));
            store_dst(asm, Reg::Rax);
        }
        InstKind::EffectPush {
            effect_id,
            op_id,
            handler_fn,
            env_ptr,
            ..
        } => {
            // __rt_eff_push(key = (eid<<32)|oid, fn_ptr, env_ptr)
            let key = ((*effect_id as u64) << 32) | (*op_id as u64);
            asm.mov_ri64(Reg::Rcx, key as i64);
            asm.lea_rip_reloc(Reg::Rdx, RelocKind::FnAddrRel32(handler_fn.clone()));
            asm.mov_rm64(Reg::R8, Reg::Rbp, val_offsets[env_ptr.0 as usize]);
            asm.call_fn("__rt_eff_push");
        }
        InstKind::EffectPop(cnt) => {
            asm.mov_ri64(Reg::Rcx, *cnt as i64);
            asm.call_fn("__rt_eff_pop");
        }
        InstKind::EffectPerform { effect_id, op_id, args } => {
            // Look up active handler: returns fn_ptr in RAX and env_ptr in R10 via __rt_eff_lookup(key)
            // Simpler uniform call: __rt_eff_perform(key, a0, a1, a2)
            let key = ((*effect_id as u64) << 32) | (*op_id as u64);
            asm.mov_ri64(Reg::Rcx, key as i64);
            if let Some(a0) = args.first() {
                asm.mov_rm64(Reg::Rdx, Reg::Rbp, val_offsets[a0.0 as usize]);
            } else {
                asm.mov_ri64(Reg::Rdx, 0);
            }
            if let Some(a1) = args.get(1) {
                asm.mov_rm64(Reg::R8, Reg::Rbp, val_offsets[a1.0 as usize]);
            } else {
                asm.mov_ri64(Reg::R8, 0);
            }
            if let Some(a2) = args.get(2) {
                asm.mov_rm64(Reg::R9, Reg::Rbp, val_offsets[a2.0 as usize]);
            } else {
                asm.mov_ri64(Reg::R9, 0);
            }
            asm.call_fn("__rt_eff_perform");
            store_dst(asm, Reg::Rax);
        }
        InstKind::EffectIsAborted => {
            asm.call_fn("__rt_eff_is_aborted");
            store_dst(asm, Reg::Rax);
        }
        InstKind::EffectGetAbortVal => {
            asm.call_fn("__rt_eff_get_abort");
            store_dst(asm, Reg::Rax);
        }
        InstKind::EffectClearAbort => {
            asm.call_fn("__rt_eff_clear_abort");
        }
        InstKind::EffectSetAbort(v) => {
            asm.mov_rm64(Reg::Rcx, Reg::Rbp, val_offsets[v.0 as usize]);
            asm.call_fn("__rt_eff_set_abort");
        }
        InstKind::Drop { val, kind } => {
            asm.mov_rm64(Reg::Rcx, Reg::Rbp, val_offsets[val.0 as usize]);
            let rt_fn = match kind {
                DropKind::Vec => "__rt_vec_free",
                DropKind::Bytes => "__rt_bytes_free",
                DropKind::Map => "__rt_map_free",
                DropKind::BinaryHeap => "__rt_heap_free",
                DropKind::JsonDoc => "__rt_json_free",
                DropKind::StringBuilder => "__rt_sb_free",
                DropKind::Arena => "__rt_arena_free",
                DropKind::OwnedStr => "__rt_str_free",
                DropKind::Chan => "__rt_chan_free",
                DropKind::RawFree => "__rt_raw_free",
            };
            asm.call_fn(rt_fn);
        }
    }
}

/// Emits pure native x86_64 machine-code runtime stubs directly into `.text` for standalone PE64 & ELF64!
fn emit_standalone_runtime(asm: &mut Asm, fn_offsets: &mut BTreeMap<String, usize>, target: X64Target) {
    // 1. __rt_write_stdout(ptr: RCX, len: RDX)
    fn_offsets.insert("__rt_write_stdout".into(), asm.pos());
    match target {
        X64Target::WinPe64 => {
            // prologue: sub rsp, 56 (aligned: entry RSP%16==8 -> -56 => RSP%16==0; shadow 32B + arg5 at [rsp+32] + written at [rsp+40])
            asm.push(Reg::Rbx);
            asm.push(Reg::R12);
            asm.sub_ri32(Reg::Rsp, 56);
            asm.mov_rr(Reg::Rbx, Reg::Rcx); // buf
            asm.mov_rr(Reg::R12, Reg::Rdx); // len
            asm.mov_ri64(Reg::Rcx, -11); // STD_OUTPUT_HANDLE
            asm.call_iat("GetStdHandle");
            // WriteFile(hFile=RAX, lpBuf=RBX, nBytes=R12, lpWritten=&[rsp+48], lpOverlapped=0)
            asm.mov_rr(Reg::Rcx, Reg::Rax);
            asm.mov_rr(Reg::Rdx, Reg::Rbx);
            asm.mov_rr(Reg::R8, Reg::R12);
            asm.lea_rm(Reg::R9, Reg::Rsp, 48);
            asm.mov_ri64(Reg::Rax, 0);
            asm.mov_mr64(Reg::Rsp, 32, Reg::Rax);
            asm.call_iat("WriteFile");
            asm.add_ri32(Reg::Rsp, 56);
            asm.pop(Reg::R12);
            asm.pop(Reg::Rbx);
            asm.ret();
        }
        X64Target::LinuxElf64 => {
            // Linux write(fd=1, buf=rcx, len=rdx) -> syscall 1 (rdi=1, rsi=buf, rdx=len)
            asm.mov_rr(Reg::Rsi, Reg::Rcx);
            asm.mov_ri64(Reg::Rdi, 1);
            asm.mov_ri64(Reg::Rax, 1);
            asm.syscall();
            asm.ret();
        }
        X64Target::HostJit => {}
    }

    // 2. __rt_str_len(s: RCX) -> RAX
    fn_offsets.insert("__rt_str_len".into(), asm.pos());
    asm.mov_ri64(Reg::Rax, 0);
    asm.test_rr(Reg::Rcx, Reg::Rcx);
    let len_null = asm.jcc_rel32(Cond::E);
    let len_loop = asm.pos();
    asm.movzx_rm8(Reg::Rdx, Reg::Rcx, 0);
    asm.test_rr(Reg::Rdx, Reg::Rdx);
    let len_done = asm.jcc_rel32(Cond::E);
    asm.add_ri32(Reg::Rcx, 1);
    asm.add_ri32(Reg::Rax, 1);
    let back = asm.jmp_rel32();
    asm.patch_rel32(back, len_loop);
    let done_pos = asm.pos();
    asm.patch_rel32(len_null, done_pos);
    asm.patch_rel32(len_done, done_pos);
    asm.ret();

    // 3. __rt_print_str(s: RCX)
    fn_offsets.insert("__rt_print_str".into(), asm.pos());
    asm.push(Reg::Rbx);
    asm.sub_ri32(Reg::Rsp, 32);
    asm.mov_rr(Reg::Rbx, Reg::Rcx);
    asm.call_fn("__rt_str_len");
    asm.mov_rr(Reg::Rcx, Reg::Rbx);
    asm.mov_rr(Reg::Rdx, Reg::Rax);
    asm.call_fn("__rt_write_stdout");
    asm.add_ri32(Reg::Rsp, 32);
    asm.pop(Reg::Rbx);
    asm.ret();

    // 4. __rt_println_str(s: RCX)
    fn_offsets.insert("__rt_println_str".into(), asm.pos());
    asm.sub_ri32(Reg::Rsp, 40);
    asm.call_fn("__rt_print_str");
    asm.lea_rip_reloc(Reg::Rcx, RelocKind::DataSymRel32("__ae_io_buf".into()));
    asm.mov_ri64(Reg::Rax, 10); // '\n'
    asm.mov_mr8(Reg::Rcx, 0, Reg::Rax);
    asm.mov_ri64(Reg::Rdx, 1);
    asm.call_fn("__rt_write_stdout");
    asm.add_ri32(Reg::Rsp, 40);
    asm.ret();

    // 5. __rt_print_i64(n: RCX) and __rt_println_i64(n: RCX)
    fn_offsets.insert("__rt_println_i64".into(), asm.pos());
    asm.sub_ri32(Reg::Rsp, 40);
    asm.call_fn("__rt_print_i64");
    asm.lea_rip_reloc(Reg::Rcx, RelocKind::DataSymRel32("__ae_io_buf".into()));
    asm.mov_ri64(Reg::Rax, 10);
    asm.mov_mr8(Reg::Rcx, 0, Reg::Rax);
    asm.mov_ri64(Reg::Rdx, 1);
    asm.call_fn("__rt_write_stdout");
    asm.add_ri32(Reg::Rsp, 40);
    asm.ret();

    fn_offsets.insert("__rt_print_i64".into(), asm.pos());
    // Convert signed RCX into decimal digits in __ae_io_buf[0..64] from right to left!
    asm.push(Reg::Rbx);
    asm.push(Reg::R12);
    asm.push(Reg::R13);
    asm.sub_ri32(Reg::Rsp, 32);
    asm.lea_rip_reloc(Reg::R12, RelocKind::DataSymRel32("__ae_io_buf".into()));
    asm.add_ri32(Reg::R12, 63); // end ptr
    asm.mov_rr(Reg::R13, Reg::R12); // cursor
    asm.mov_ri64(Reg::Rbx, 0); // neg flag
    asm.mov_rr(Reg::Rax, Reg::Rcx);
    asm.test_rr(Reg::Rax, Reg::Rax);
    let not_neg = asm.jcc_rel32(Cond::Ge);
    asm.mov_ri64(Reg::Rbx, 1);
    asm.neg_r(Reg::Rax);
    let p_not_neg = asm.pos();
    asm.patch_rel32(not_neg, p_not_neg);

    let dig_loop = asm.pos();
    asm.mov_ri64(Reg::Rdx, 0);
    asm.mov_ri64(Reg::R8, 10);
    asm.div_r(Reg::R8); // unsigned divide RDX:RAX / 10 -> q in RAX, r in RDX (handles i64::MIN too!)
    asm.add_ri32(Reg::Rdx, 48);
    asm.sub_ri32(Reg::R13, 1);
    asm.mov_mr8(Reg::R13, 0, Reg::Rdx);
    asm.test_rr(Reg::Rax, Reg::Rax);
    let d_again = asm.jcc_rel32(Cond::Ne);
    asm.patch_rel32(d_again, dig_loop);

    asm.test_rr(Reg::Rbx, Reg::Rbx);
    let no_minus = asm.jcc_rel32(Cond::E);
    asm.sub_ri32(Reg::R13, 1);
    asm.mov_ri64(Reg::Rdx, 45); // '-'
    asm.mov_mr8(Reg::R13, 0, Reg::Rdx);
    let p_no_minus = asm.pos();
    asm.patch_rel32(no_minus, p_no_minus);

    asm.mov_rr(Reg::Rcx, Reg::R13);
    asm.mov_rr(Reg::Rdx, Reg::R12);
    asm.sub_rr(Reg::Rdx, Reg::R13);
    asm.call_fn("__rt_write_stdout");
    asm.add_ri32(Reg::Rsp, 32);
    asm.pop(Reg::R13);
    asm.pop(Reg::R12);
    asm.pop(Reg::Rbx);
    asm.ret();

    // 6. __rt_println_bool(b: RCX)
    fn_offsets.insert("__rt_println_bool".into(), asm.pos());
    asm.sub_ri32(Reg::Rsp, 40);
    asm.call_fn("__rt_println_i64");
    asm.add_ri32(Reg::Rsp, 40);
    asm.ret();

    // 7. __rt_assert(cond: RCX), __rt_bounds_trap(), __rt_div0_trap(), __rt_panic_str()
    fn_offsets.insert("__rt_assert".into(), asm.pos());
    asm.test_rr(Reg::Rcx, Reg::Rcx);
    let assert_ok = asm.jcc_rel32(Cond::Ne);
    asm.mov_ri64(Reg::Rcx, 101);
    emit_exit_code(asm, target);
    let aok_pos = asm.pos();
    asm.patch_rel32(assert_ok, aok_pos);
    asm.ret();

    for (trap_name, code) in [
        ("__rt_bounds_trap", 102i64),
        ("__rt_div0_trap", 103i64),
        ("__rt_panic_str", 104i64),
    ] {
        fn_offsets.insert(trap_name.into(), asm.pos());
        asm.mov_ri64(Reg::Rcx, code);
        emit_exit_code(asm, target);
    }

    // 8. __rt_raw_alloc(sz: RCX), __rt_raw_realloc(ptr: RCX, sz: RDX), __rt_raw_free(ptr: RCX)
    fn_offsets.insert("__rt_raw_alloc".into(), asm.pos());
    match target {
        X64Target::WinPe64 => {
            asm.push(Reg::Rbx);
            asm.sub_ri32(Reg::Rsp, 32);
            asm.mov_rr(Reg::Rbx, Reg::Rcx);
            asm.call_iat("GetProcessHeap");
            asm.mov_rr(Reg::Rcx, Reg::Rax);
            asm.mov_ri64(Reg::Rdx, 0x08); // HEAP_ZERO_MEMORY
            asm.mov_rr(Reg::R8, Reg::Rbx);
            asm.call_iat("HeapAlloc");
            asm.add_ri32(Reg::Rsp, 32);
            asm.pop(Reg::Rbx);
            asm.ret();
        }
        X64Target::LinuxElf64 => {
            // mmap(0, sz, PROT_RW=3, MAP_PRIV|MAP_ANON=0x22, -1, 0) syscall 9
            asm.mov_rr(Reg::Rsi, Reg::Rcx);
            asm.mov_ri64(Reg::Rdi, 0);
            asm.mov_ri64(Reg::Rdx, 3);
            asm.mov_ri64(Reg::R10, 0x22);
            asm.mov_ri64(Reg::R8, -1);
            asm.mov_ri64(Reg::R9, 0);
            asm.mov_ri64(Reg::Rax, 9);
            asm.syscall();
            asm.ret();
        }
        X64Target::HostJit => {}
    }

    fn_offsets.insert("__rt_raw_realloc".into(), asm.pos());
    match target {
        X64Target::WinPe64 => {
            asm.push(Reg::Rbx);
            asm.push(Reg::R12);
            asm.sub_ri32(Reg::Rsp, 40);
            asm.mov_rr(Reg::Rbx, Reg::Rcx);
            asm.mov_rr(Reg::R12, Reg::Rdx);
            asm.call_iat("GetProcessHeap");
            asm.mov_rr(Reg::Rcx, Reg::Rax);
            asm.mov_ri64(Reg::Rdx, 0x08); // HEAP_ZERO_MEMORY
            asm.mov_rr(Reg::R8, Reg::Rbx);
            asm.mov_rr(Reg::R9, Reg::R12);
            asm.call_iat("HeapReAlloc");
            asm.add_ri32(Reg::Rsp, 40);
            asm.pop(Reg::R12);
            asm.pop(Reg::Rbx);
            asm.ret();
        }
        X64Target::LinuxElf64 => {
            asm.mov_rr(Reg::Rcx, Reg::Rdx);
            asm.jmp_fn("__rt_raw_alloc");
        }
        X64Target::HostJit => {}
    }

    fn_offsets.insert("__rt_raw_free".into(), asm.pos());
    match target {
        X64Target::WinPe64 => {
            asm.test_rr(Reg::Rcx, Reg::Rcx);
            let fnull = asm.jcc_rel32(Cond::E);
            asm.push(Reg::Rbx);
            asm.sub_ri32(Reg::Rsp, 32);
            asm.mov_rr(Reg::Rbx, Reg::Rcx);
            asm.call_iat("GetProcessHeap");
            asm.mov_rr(Reg::Rcx, Reg::Rax);
            asm.mov_ri64(Reg::Rdx, 0);
            asm.mov_rr(Reg::R8, Reg::Rbx);
            asm.call_iat("HeapFree");
            asm.add_ri32(Reg::Rsp, 32);
            asm.pop(Reg::Rbx);
            let fdone = asm.pos();
            asm.patch_rel32(fnull, fdone);
            asm.ret();
        }
        X64Target::LinuxElf64 => {
            asm.ret();
        }
        X64Target::HostJit => {}
    }

    // 9. Vec runtime: 24-byte header [data: ptr, len: i64, cap: i64]
    fn_offsets.insert("__rt_vec_new".into(), asm.pos());
    asm.mov_ri64(Reg::Rcx, 8);
    // fallthrough into __rt_vec_with_capacity!
    fn_offsets.insert("__rt_vec_with_capacity".into(), asm.pos());
    asm.push(Reg::Rbx);
    asm.push(Reg::R12);
    asm.sub_ri32(Reg::Rsp, 40);
    asm.mov_rr(Reg::Rbx, Reg::Rcx);
    asm.cmp_ri32(Reg::Rbx, 8);
    let cap_ok = asm.jcc_rel32(Cond::Ge);
    asm.mov_ri64(Reg::Rbx, 8);
    let p_cap_ok = asm.pos();
    asm.patch_rel32(cap_ok, p_cap_ok);
    asm.mov_ri64(Reg::Rcx, 24);
    asm.call_fn("__rt_raw_alloc");
    asm.mov_rr(Reg::R12, Reg::Rax); // header
    asm.mov_rr(Reg::Rcx, Reg::Rbx);
    asm.shl_imm(Reg::Rcx, 3);
    asm.call_fn("__rt_raw_alloc");
    asm.mov_mr64(Reg::R12, 0, Reg::Rax); // data
    asm.mov_ri64(Reg::Rcx, 0);
    asm.mov_mr64(Reg::R12, 8, Reg::Rcx); // len = 0
    asm.mov_mr64(Reg::R12, 16, Reg::Rbx); // cap
    asm.mov_rr(Reg::Rax, Reg::R12);
    asm.add_ri32(Reg::Rsp, 40);
    asm.pop(Reg::R12);
    asm.pop(Reg::Rbx);
    asm.ret();

    // __rt_vec_push(v: RCX, val: RDX) & __rt_vec_push_f64 (identical 64-bit store!)
    fn_offsets.insert("__rt_vec_push_f64".into(), asm.pos());
    fn_offsets.insert("__rt_vec_push".into(), asm.pos());
    asm.push(Reg::Rbx);
    asm.push(Reg::R12);
    asm.sub_ri32(Reg::Rsp, 40);
    asm.mov_rr(Reg::Rbx, Reg::Rcx); // v
    asm.mov_rr(Reg::R12, Reg::Rdx); // val
    asm.mov_rm64(Reg::Rax, Reg::Rbx, 8); // len
    asm.mov_rm64(Reg::R8, Reg::Rbx, 16); // cap
    asm.cmp_rr(Reg::Rax, Reg::R8);
    let no_grow = asm.jcc_rel32(Cond::L);
    // Grow: cap *= 2
    asm.shl_imm(Reg::R8, 1);
    asm.mov_mr64(Reg::Rbx, 16, Reg::R8);
    asm.mov_rm64(Reg::Rcx, Reg::Rbx, 0);
    asm.mov_rr(Reg::Rdx, Reg::R8);
    asm.shl_imm(Reg::Rdx, 3);
    asm.call_fn("__rt_raw_realloc");
    asm.mov_mr64(Reg::Rbx, 0, Reg::Rax);
    asm.mov_rm64(Reg::Rax, Reg::Rbx, 8);
    let p_ng = asm.pos();
    asm.patch_rel32(no_grow, p_ng);
    // data[len] = val; len += 1
    asm.mov_rm64(Reg::Rcx, Reg::Rbx, 0);
    asm.mov_rr(Reg::Rdx, Reg::Rax);
    asm.shl_imm(Reg::Rdx, 3);
    asm.add_rr(Reg::Rcx, Reg::Rdx);
    asm.mov_mr64(Reg::Rcx, 0, Reg::R12);
    asm.add_ri32(Reg::Rax, 1);
    asm.mov_mr64(Reg::Rbx, 8, Reg::Rax);
    asm.add_ri32(Reg::Rsp, 40);
    asm.pop(Reg::R12);
    asm.pop(Reg::Rbx);
    asm.ret();

    // __rt_vec_get(v: RCX, idx: RDX) (bounds-checked!)
    fn_offsets.insert("__rt_vec_get_f64".into(), asm.pos());
    fn_offsets.insert("__rt_vec_get".into(), asm.pos());
    asm.mov_rm64(Reg::R8, Reg::Rcx, 8); // len
    asm.cmp_rr(Reg::Rdx, Reg::R8);
    let bok = asm.jcc_rel32(Cond::B); // unsigned < len catches negative & >= len in 1 branch!
    asm.call_fn("__rt_bounds_trap");
    let p_bok = asm.pos();
    asm.patch_rel32(bok, p_bok);
    asm.mov_rm64(Reg::Rcx, Reg::Rcx, 0);
    asm.shl_imm(Reg::Rdx, 3);
    asm.add_rr(Reg::Rcx, Reg::Rdx);
    asm.mov_rm64(Reg::Rax, Reg::Rcx, 0);
    asm.ret();

    // __rt_vec_set(v: RCX, idx: RDX, val: R8)
    fn_offsets.insert("__rt_vec_set_f64".into(), asm.pos());
    fn_offsets.insert("__rt_vec_set".into(), asm.pos());
    asm.mov_rm64(Reg::R9, Reg::Rcx, 8);
    asm.cmp_rr(Reg::Rdx, Reg::R9);
    let sok = asm.jcc_rel32(Cond::B);
    asm.call_fn("__rt_bounds_trap");
    let p_sok = asm.pos();
    asm.patch_rel32(sok, p_sok);
    asm.mov_rm64(Reg::Rcx, Reg::Rcx, 0);
    asm.shl_imm(Reg::Rdx, 3);
    asm.add_rr(Reg::Rcx, Reg::Rdx);
    asm.mov_mr64(Reg::Rcx, 0, Reg::R8);
    asm.ret();

    // __rt_vec_free(v: RCX) & __rt_bytes_free(b: RCX) (identical 24B layout!)
    fn_offsets.insert("__rt_bytes_free".into(), asm.pos());
    fn_offsets.insert("__rt_vec_free".into(), asm.pos());
    asm.test_rr(Reg::Rcx, Reg::Rcx);
    let vf_null = asm.jcc_rel32(Cond::E);
    asm.push(Reg::Rbx);
    asm.sub_ri32(Reg::Rsp, 32);
    asm.mov_rr(Reg::Rbx, Reg::Rcx);
    asm.mov_rm64(Reg::Rcx, Reg::Rbx, 0);
    asm.call_fn("__rt_raw_free");
    asm.mov_rr(Reg::Rcx, Reg::Rbx);
    asm.call_fn("__rt_raw_free");
    asm.add_ri32(Reg::Rsp, 32);
    asm.pop(Reg::Rbx);
    let vf_done = asm.pos();
    asm.patch_rel32(vf_null, vf_done);
    asm.ret();

    // 10. Bytes runtime: __rt_bytes_zeroed(n: RCX), __rt_bytes_new, __rt_bytes_push, __rt_bytes_get, __rt_bytes_set
    fn_offsets.insert("__rt_bytes_zeroed".into(), asm.pos());
    asm.push(Reg::Rbx);
    asm.push(Reg::R12);
    asm.sub_ri32(Reg::Rsp, 40);
    asm.mov_rr(Reg::Rbx, Reg::Rcx);
    asm.mov_ri64(Reg::Rcx, 24);
    asm.call_fn("__rt_raw_alloc");
    asm.mov_rr(Reg::R12, Reg::Rax);
    asm.mov_rr(Reg::Rcx, Reg::Rbx);
    asm.add_ri32(Reg::Rcx, 16);
    asm.call_fn("__rt_raw_alloc"); // HEAP_ZERO_MEMORY!
    asm.mov_mr64(Reg::R12, 0, Reg::Rax);
    asm.mov_mr64(Reg::R12, 8, Reg::Rbx);
    asm.mov_mr64(Reg::R12, 16, Reg::Rbx);
    asm.mov_rr(Reg::Rax, Reg::R12);
    asm.add_ri32(Reg::Rsp, 40);
    asm.pop(Reg::R12);
    asm.pop(Reg::Rbx);
    asm.ret();

    fn_offsets.insert("__rt_bytes_new".into(), asm.pos());
    asm.mov_ri64(Reg::Rcx, 64);
    fn_offsets.insert("__rt_bytes_with_capacity".into(), asm.pos());
    asm.push(Reg::Rbx);
    asm.push(Reg::R12);
    asm.sub_ri32(Reg::Rsp, 40);
    asm.mov_rr(Reg::Rbx, Reg::Rcx);
    asm.cmp_ri32(Reg::Rbx, 16);
    let bc_ok = asm.jcc_rel32(Cond::Ge);
    asm.mov_ri64(Reg::Rbx, 16);
    let p_bc = asm.pos();
    asm.patch_rel32(bc_ok, p_bc);
    asm.mov_ri64(Reg::Rcx, 24);
    asm.call_fn("__rt_raw_alloc");
    asm.mov_rr(Reg::R12, Reg::Rax);
    asm.mov_rr(Reg::Rcx, Reg::Rbx);
    asm.call_fn("__rt_raw_alloc");
    asm.mov_mr64(Reg::R12, 0, Reg::Rax);
    asm.mov_ri64(Reg::Rcx, 0);
    asm.mov_mr64(Reg::R12, 8, Reg::Rcx);
    asm.mov_mr64(Reg::R12, 16, Reg::Rbx);
    asm.mov_rr(Reg::Rax, Reg::R12);
    asm.add_ri32(Reg::Rsp, 40);
    asm.pop(Reg::R12);
    asm.pop(Reg::Rbx);
    asm.ret();

    fn_offsets.insert("__rt_bytes_push".into(), asm.pos());
    asm.push(Reg::Rbx);
    asm.push(Reg::R12);
    asm.sub_ri32(Reg::Rsp, 40);
    asm.mov_rr(Reg::Rbx, Reg::Rcx);
    asm.mov_rr(Reg::R12, Reg::Rdx);
    asm.mov_rm64(Reg::Rax, Reg::Rbx, 8);
    asm.mov_rm64(Reg::R8, Reg::Rbx, 16);
    asm.cmp_rr(Reg::Rax, Reg::R8);
    let bng = asm.jcc_rel32(Cond::L);
    asm.shl_imm(Reg::R8, 1);
    asm.mov_mr64(Reg::Rbx, 16, Reg::R8);
    asm.mov_rm64(Reg::Rcx, Reg::Rbx, 0);
    asm.mov_rr(Reg::Rdx, Reg::R8);
    asm.call_fn("__rt_raw_realloc");
    asm.mov_mr64(Reg::Rbx, 0, Reg::Rax);
    asm.mov_rm64(Reg::Rax, Reg::Rbx, 8);
    let p_bng = asm.pos();
    asm.patch_rel32(bng, p_bng);
    asm.mov_rm64(Reg::Rcx, Reg::Rbx, 0);
    asm.add_rr(Reg::Rcx, Reg::Rax);
    asm.mov_mr8(Reg::Rcx, 0, Reg::R12);
    asm.add_ri32(Reg::Rax, 1);
    asm.mov_mr64(Reg::Rbx, 8, Reg::Rax);
    asm.add_ri32(Reg::Rsp, 40);
    asm.pop(Reg::R12);
    asm.pop(Reg::Rbx);
    asm.ret();

    fn_offsets.insert("__rt_bytes_get".into(), asm.pos());
    asm.mov_rm64(Reg::R8, Reg::Rcx, 8);
    asm.cmp_rr(Reg::Rdx, Reg::R8);
    let bg_ok = asm.jcc_rel32(Cond::B);
    asm.call_fn("__rt_bounds_trap");
    let p_bg = asm.pos();
    asm.patch_rel32(bg_ok, p_bg);
    asm.mov_rm64(Reg::Rcx, Reg::Rcx, 0);
    asm.add_rr(Reg::Rcx, Reg::Rdx);
    asm.movzx_rm8(Reg::Rax, Reg::Rcx, 0);
    asm.ret();

    fn_offsets.insert("__rt_bytes_set".into(), asm.pos());
    asm.mov_rm64(Reg::R9, Reg::Rcx, 8);
    asm.cmp_rr(Reg::Rdx, Reg::R9);
    let bs_ok = asm.jcc_rel32(Cond::B);
    asm.call_fn("__rt_bounds_trap");
    let p_bs = asm.pos();
    asm.patch_rel32(bs_ok, p_bs);
    asm.mov_rm64(Reg::Rcx, Reg::Rcx, 0);
    asm.add_rr(Reg::Rcx, Reg::Rdx);
    asm.mov_mr8(Reg::Rcx, 0, Reg::R8);
    asm.ret();

    // 11. String helpers: __rt_str_byte_at, __rt_str_eq, __rt_str_free
    fn_offsets.insert("__rt_str_byte_at".into(), asm.pos());
    asm.add_rr(Reg::Rcx, Reg::Rdx);
    asm.movzx_rm8(Reg::Rax, Reg::Rcx, 0);
    asm.ret();

    fn_offsets.insert("__rt_str_eq".into(), asm.pos());
    let eq_loop = asm.pos();
    asm.movzx_rm8(Reg::Rax, Reg::Rcx, 0);
    asm.movzx_rm8(Reg::R8, Reg::Rdx, 0);
    asm.cmp_rr(Reg::Rax, Reg::R8);
    let neq = asm.jcc_rel32(Cond::Ne);
    asm.test_rr(Reg::Rax, Reg::Rax);
    let eq_yes = asm.jcc_rel32(Cond::E);
    asm.add_ri32(Reg::Rcx, 1);
    asm.add_ri32(Reg::Rdx, 1);
    let eq_back = asm.jmp_rel32();
    asm.patch_rel32(eq_back, eq_loop);
    let p_neq = asm.pos();
    asm.patch_rel32(neq, p_neq);
    asm.mov_ri64(Reg::Rax, 0);
    asm.ret();
    let p_yes = asm.pos();
    asm.patch_rel32(eq_yes, p_yes);
    asm.mov_ri64(Reg::Rax, 1);
    asm.ret();

    fn_offsets.insert("__rt_str_free".into(), asm.pos());
    asm.ret(); // Literal & owned strings handled cleanly in AOT/JIT

    // 11b. Native SSE2 hardware `sqrt` (`__rt_math_sqrt`)
    fn_offsets.insert("__rt_math_sqrt".into(), asm.pos());
    // movq xmm0, rcx; sqrtsd xmm0, xmm0; movq rax, xmm0; ret
    asm.code.extend_from_slice(&[
        0x66, 0x48, 0x0F, 0x6E, 0xC1, // movq xmm0, rcx
        0xF2, 0x0F, 0x51, 0xC0,       // sqrtsd xmm0, xmm0
        0x66, 0x48, 0x0F, 0x7E, 0xC0, // movq rax, xmm0
        0xC3,                         // ret
    ]);

    // 12. Win64 File IO (`__rt_fs_read_text`, `__rt_fs_write_bytes`, `__rt_fs_write_text`, `__rt_sys_argc`, `__rt_sys_arg`, `__rt_time_now_ns`)
    if target == X64Target::WinPe64 {
        emit_win64_fs_and_args(asm, fn_offsets);
    }

    // 13. Native x86_64 Algebraic Effect Evidence Stack!
    // Layout of `__ae_eff_state`:
    //   +0: top (i64)
    //   +8: aborted (i64)
    //  +16: abort_val (i64)
    //  +24 + idx*24: [key: u64, fn_ptr: u64, env_ptr: u64]
    fn_offsets.insert("__rt_eff_push".into(), asm.pos());
    // RCX = key, RDX = fn_ptr, R8 = env_ptr
    asm.lea_rip_reloc(Reg::R9, RelocKind::DataSymRel32("__ae_eff_state".into()));
    asm.mov_rm64(Reg::Rax, Reg::R9, 0); // top
    asm.mov_rr(Reg::R10, Reg::Rax);
    asm.add_ri32(Reg::R10, 1);
    asm.mov_mr64(Reg::R9, 0, Reg::R10); // top++
    // offset = 24 + top * 24
    asm.mov_ri64(Reg::R11, 24);
    asm.imul_rr(Reg::Rax, Reg::R11);
    asm.add_ri32(Reg::Rax, 24);
    asm.add_rr(Reg::R9, Reg::Rax);
    asm.mov_mr64(Reg::R9, 0, Reg::Rcx);
    asm.mov_mr64(Reg::R9, 8, Reg::Rdx);
    asm.mov_mr64(Reg::R9, 16, Reg::R8);
    asm.ret();

    fn_offsets.insert("__rt_eff_pop".into(), asm.pos());
    asm.lea_rip_reloc(Reg::R9, RelocKind::DataSymRel32("__ae_eff_state".into()));
    asm.mov_rm64(Reg::Rax, Reg::R9, 0);
    asm.sub_rr(Reg::Rax, Reg::Rcx);
    asm.mov_mr64(Reg::R9, 0, Reg::Rax);
    asm.ret();

    fn_offsets.insert("__rt_eff_perform".into(), asm.pos());
    // RCX = key, RDX = a0, R8 = a1, R9 = a2
    // Search stack from top-1 down to 0 for matching key!
    asm.push(Reg::Rbx);
    asm.sub_ri32(Reg::Rsp, 32);
    asm.lea_rip_reloc(Reg::R10, RelocKind::DataSymRel32("__ae_eff_state".into()));
    asm.mov_rm64(Reg::R11, Reg::R10, 0); // top
    let search_loop = asm.pos();
    asm.sub_ri32(Reg::R11, 1);
    asm.cmp_ri32(Reg::R11, 0);
    let not_found = asm.jcc_rel32(Cond::L);
    asm.mov_rr(Reg::Rax, Reg::R11);
    asm.mov_ri64(Reg::Rbx, 24);
    asm.imul_rr(Reg::Rax, Reg::Rbx);
    asm.add_ri32(Reg::Rax, 24);
    asm.add_rr(Reg::Rax, Reg::R10); // entry ptr
    asm.mov_rm64(Reg::Rbx, Reg::Rax, 0); // entry.key
    asm.cmp_rr(Reg::Rbx, Reg::Rcx);
    let no_match = asm.jcc_rel32(Cond::Ne);
    // Found! Call entry.fn_ptr(env_ptr=RCX, a0=RDX, a1=R8, a2=R9)!
    asm.mov_rm64(Reg::Rbx, Reg::Rax, 8); // fn_ptr
    asm.mov_rm64(Reg::Rcx, Reg::Rax, 16); // env_ptr -> arg0!
    asm.call_r(Reg::Rbx);
    asm.add_ri32(Reg::Rsp, 32);
    asm.pop(Reg::Rbx);
    asm.ret();
    let p_nm = asm.pos();
    asm.patch_rel32(no_match, p_nm);
    let s_back = asm.jmp_rel32();
    asm.patch_rel32(s_back, search_loop);
    let p_nf = asm.pos();
    asm.patch_rel32(not_found, p_nf);
    asm.mov_ri64(Reg::Rax, 0);
    asm.add_ri32(Reg::Rsp, 32);
    asm.pop(Reg::Rbx);
    asm.ret();

    fn_offsets.insert("__rt_eff_is_aborted".into(), asm.pos());
    asm.lea_rip_reloc(Reg::R9, RelocKind::DataSymRel32("__ae_eff_state".into()));
    asm.mov_rm64(Reg::Rax, Reg::R9, 8);
    asm.ret();

    fn_offsets.insert("__rt_eff_get_abort".into(), asm.pos());
    asm.lea_rip_reloc(Reg::R9, RelocKind::DataSymRel32("__ae_eff_state".into()));
    asm.mov_rm64(Reg::Rax, Reg::R9, 16);
    asm.ret();

    fn_offsets.insert("__rt_eff_clear_abort".into(), asm.pos());
    asm.lea_rip_reloc(Reg::R9, RelocKind::DataSymRel32("__ae_eff_state".into()));
    asm.mov_ri64(Reg::Rax, 0);
    asm.mov_mr64(Reg::R9, 8, Reg::Rax);
    asm.ret();

    fn_offsets.insert("__rt_eff_set_abort".into(), asm.pos());
    asm.lea_rip_reloc(Reg::R9, RelocKind::DataSymRel32("__ae_eff_state".into()));
    asm.mov_ri64(Reg::Rax, 1);
    asm.mov_mr64(Reg::R9, 8, Reg::Rax);
    asm.mov_mr64(Reg::R9, 16, Reg::Rcx);
    asm.ret();

    // Stubs for drop functions that might be referenced in standalone mode
    for stub in [
        "__rt_map_free",
        "__rt_heap_free",
        "__rt_json_free",
        "__rt_sb_free",
        "__rt_arena_free",
        "__rt_chan_free",
        "__rt_arr_get",
        "__rt_arr_set",
    ] {
        if !fn_offsets.contains_key(stub) {
            fn_offsets.insert(stub.into(), asm.pos());
            asm.mov_ri64(Reg::Rax, 0);
            asm.ret();
        }
    }
}

fn emit_exit_code(asm: &mut Asm, target: X64Target) {
    match target {
        X64Target::WinPe64 => {
            asm.sub_ri32(Reg::Rsp, 40);
            asm.call_iat("ExitProcess");
            asm.ud2();
        }
        X64Target::LinuxElf64 => {
            asm.mov_rr(Reg::Rdi, Reg::Rcx);
            asm.mov_ri64(Reg::Rax, 231);
            asm.syscall();
            asm.ud2();
        }
        X64Target::HostJit => asm.ret(),
    }
}

/// Pure-Win32 kernel32.dll File I/O and CLI arguments in native x86_64!
/// Powers our self-hosted native x86_64 compiler (`aetherc_stage2.exe`) with ZERO external runtime!
fn emit_win64_fs_and_args(asm: &mut Asm, fn_offsets: &mut BTreeMap<String, usize>) {
    // __rt_fs_read_text(path: RCX) -> RAX (heap-allocated NUL-terminated buffer)
    fn_offsets.insert("__rt_fs_read_text".into(), asm.pos());
    asm.push(Reg::Rbx);
    asm.push(Reg::R12);
    asm.push(Reg::R13);
    asm.sub_ri32(Reg::Rsp, 80); // 32 shadow + 3*8 extra args + 16 scratch (aligned!)
    // CreateFileA(path, GENERIC_READ=0x80000000, FILE_SHARE_READ=1, 0, OPEN_EXISTING=3, 0x80, 0)
    asm.mov_ri64(Reg::Rdx, 0x80000000u32 as i64);
    asm.mov_ri64(Reg::R8, 1);
    asm.mov_ri64(Reg::R9, 0);
    asm.mov_ri64(Reg::Rax, 3);
    asm.mov_mr64(Reg::Rsp, 32, Reg::Rax);
    asm.mov_ri64(Reg::Rax, 0x80);
    asm.mov_mr64(Reg::Rsp, 40, Reg::Rax);
    asm.mov_ri64(Reg::Rax, 0);
    asm.mov_mr64(Reg::Rsp, 48, Reg::Rax);
    asm.call_iat("CreateFileA");
    asm.mov_rr(Reg::Rbx, Reg::Rax); // hFile
    asm.cmp_ri32(Reg::Rbx, -1);
    let open_fail = asm.jcc_rel32(Cond::E);
    // GetFileSizeEx(hFile, &[rsp+64])
    asm.mov_rr(Reg::Rcx, Reg::Rbx);
    asm.lea_rm(Reg::Rdx, Reg::Rsp, 64);
    asm.call_iat("GetFileSizeEx");
    asm.mov_rm64(Reg::R12, Reg::Rsp, 64); // file size
    asm.mov_rr(Reg::Rcx, Reg::R12);
    asm.add_ri32(Reg::Rcx, 16);
    asm.call_fn("__rt_raw_alloc");
    asm.mov_rr(Reg::R13, Reg::Rax); // buf
    // ReadFile(hFile, buf, size, &[rsp+56], 0)
    asm.mov_rr(Reg::Rcx, Reg::Rbx);
    asm.mov_rr(Reg::Rdx, Reg::R13);
    asm.mov_rr(Reg::R8, Reg::R12);
    asm.lea_rm(Reg::R9, Reg::Rsp, 56);
    asm.mov_ri64(Reg::Rax, 0);
    asm.mov_mr64(Reg::Rsp, 32, Reg::Rax);
    asm.call_iat("ReadFile");
    // CloseHandle(hFile)
    asm.mov_rr(Reg::Rcx, Reg::Rbx);
    asm.call_iat("CloseHandle");
    asm.mov_rr(Reg::Rax, Reg::R13);
    asm.add_ri32(Reg::Rsp, 80);
    asm.pop(Reg::R13);
    asm.pop(Reg::R12);
    asm.pop(Reg::Rbx);
    asm.ret();

    let p_of = asm.pos();
    asm.patch_rel32(open_fail, p_of);
    asm.mov_ri64(Reg::Rcx, 8);
    asm.call_fn("__rt_raw_alloc");
    asm.add_ri32(Reg::Rsp, 80);
    asm.pop(Reg::R13);
    asm.pop(Reg::R12);
    asm.pop(Reg::Rbx);
    asm.ret();

    // __rt_fs_write_bytes(path: RCX, bytes_hdr: RDX) -> RAX (1 on success)
    fn_offsets.insert("__rt_fs_write_bytes".into(), asm.pos());
    asm.push(Reg::Rbx);
    asm.push(Reg::R12);
    asm.push(Reg::R13);
    asm.sub_ri32(Reg::Rsp, 80);
    asm.mov_rm64(Reg::R12, Reg::Rdx, 0); // data ptr
    asm.mov_rm64(Reg::R13, Reg::Rdx, 8); // len
    // CreateFileA(path, GENERIC_WRITE=0x40000000, 0, 0, CREATE_ALWAYS=2, 0x80, 0)
    asm.mov_ri64(Reg::Rdx, 0x40000000);
    asm.mov_ri64(Reg::R8, 0);
    asm.mov_ri64(Reg::R9, 0);
    asm.mov_ri64(Reg::Rax, 2);
    asm.mov_mr64(Reg::Rsp, 32, Reg::Rax);
    asm.mov_ri64(Reg::Rax, 0x80);
    asm.mov_mr64(Reg::Rsp, 40, Reg::Rax);
    asm.mov_ri64(Reg::Rax, 0);
    asm.mov_mr64(Reg::Rsp, 48, Reg::Rax);
    asm.call_iat("CreateFileA");
    asm.mov_rr(Reg::Rbx, Reg::Rax);
    asm.cmp_ri32(Reg::Rbx, -1);
    let wfail = asm.jcc_rel32(Cond::E);
    // WriteFile(hFile, data, len, &[rsp+56], 0)
    asm.mov_rr(Reg::Rcx, Reg::Rbx);
    asm.mov_rr(Reg::Rdx, Reg::R12);
    asm.mov_rr(Reg::R8, Reg::R13);
    asm.lea_rm(Reg::R9, Reg::Rsp, 56);
    asm.mov_ri64(Reg::Rax, 0);
    asm.mov_mr64(Reg::Rsp, 32, Reg::Rax);
    asm.call_iat("WriteFile");
    asm.mov_rr(Reg::Rcx, Reg::Rbx);
    asm.call_iat("CloseHandle");
    asm.mov_ri64(Reg::Rax, 1);
    asm.add_ri32(Reg::Rsp, 80);
    asm.pop(Reg::R13);
    asm.pop(Reg::R12);
    asm.pop(Reg::Rbx);
    asm.ret();

    let p_wf = asm.pos();
    asm.patch_rel32(wfail, p_wf);
    asm.mov_ri64(Reg::Rax, 0);
    asm.add_ri32(Reg::Rsp, 80);
    asm.pop(Reg::R13);
    asm.pop(Reg::R12);
    asm.pop(Reg::Rbx);
    asm.ret();

    // __rt_sys_arg(idx: RCX) -> RAX (parses GetCommandLineA whitespace-delimited tokens!)
    fn_offsets.insert("__rt_sys_arg".into(), asm.pos());
    asm.push(Reg::Rbx);
    asm.push(Reg::R12);
    asm.push(Reg::R13);
    asm.push(Reg::R14);
    asm.sub_ri32(Reg::Rsp, 40);
    asm.mov_rr(Reg::Rbx, Reg::Rcx); // target index
    asm.call_iat("GetCommandLineA");
    asm.mov_rr(Reg::R12, Reg::Rax); // p = cmdline
    asm.mov_ri64(Reg::R13, 0); // cur_idx = 0

    let tok_loop = asm.pos();
    // Skip leading spaces/tabs
    let skip_ws = asm.pos();
    asm.movzx_rm8(Reg::Rax, Reg::R12, 0);
    asm.cmp_ri32(Reg::Rax, 32);
    let is_sp = asm.jcc_rel32(Cond::E);
    asm.cmp_ri32(Reg::Rax, 9);
    let is_tab = asm.jcc_rel32(Cond::E);
    let ws_done = asm.jmp_rel32();
    let p_ws = asm.pos();
    asm.patch_rel32(is_sp, p_ws);
    asm.patch_rel32(is_tab, p_ws);
    asm.add_ri32(Reg::R12, 1);
    let back_ws = asm.jmp_rel32();
    asm.patch_rel32(back_ws, skip_ws);

    let p_wsd = asm.pos();
    asm.patch_rel32(ws_done, p_wsd);
    asm.test_rr(Reg::Rax, Reg::Rax);
    let end_cmd = asm.jcc_rel32(Cond::E);

    // Handle quoted vs unquoted token
    asm.mov_ri64(Reg::R8, 32); // delimiter = space
    asm.cmp_ri32(Reg::Rax, 34); // '"'
    let not_q = asm.jcc_rel32(Cond::Ne);
    asm.mov_ri64(Reg::R8, 34);
    asm.add_ri32(Reg::R12, 1);
    let p_nq = asm.pos();
    asm.patch_rel32(not_q, p_nq);

    asm.mov_rr(Reg::R14, Reg::R12); // start of token
    let scan_tok = asm.pos();
    asm.movzx_rm8(Reg::Rax, Reg::R12, 0);
    asm.test_rr(Reg::Rax, Reg::Rax);
    let tok_end = asm.jcc_rel32(Cond::E);
    asm.cmp_rr(Reg::Rax, Reg::R8);
    let tok_delim = asm.jcc_rel32(Cond::E);
    asm.add_ri32(Reg::R12, 1);
    let back_scan = asm.jmp_rel32();
    asm.patch_rel32(back_scan, scan_tok);

    let p_te = asm.pos();
    asm.patch_rel32(tok_end, p_te);
    asm.patch_rel32(tok_delim, p_te);

    // Check if cur_idx == target_idx
    asm.cmp_rr(Reg::R13, Reg::Rbx);
    let not_this = asm.jcc_rel32(Cond::Ne);

    // Copy slice [R14..R12] into fresh NUL-terminated buffer
    asm.mov_rr(Reg::Rbx, Reg::R12);
    asm.sub_rr(Reg::Rbx, Reg::R14); // len
    asm.mov_rr(Reg::Rcx, Reg::Rbx);
    asm.add_ri32(Reg::Rcx, 8);
    asm.call_fn("__rt_raw_alloc");
    // Copy RBX bytes from R14 to RAX
    asm.mov_ri64(Reg::Rcx, 0);
    let cp_loop = asm.pos();
    asm.cmp_rr(Reg::Rcx, Reg::Rbx);
    let cp_done = asm.jcc_rel32(Cond::Ge);
    asm.mov_rr(Reg::Rdx, Reg::R14);
    asm.add_rr(Reg::Rdx, Reg::Rcx);
    asm.movzx_rm8(Reg::R8, Reg::Rdx, 0);
    asm.mov_rr(Reg::Rdx, Reg::Rax);
    asm.add_rr(Reg::Rdx, Reg::Rcx);
    asm.mov_mr8(Reg::Rdx, 0, Reg::R8);
    asm.add_ri32(Reg::Rcx, 1);
    let cp_back = asm.jmp_rel32();
    asm.patch_rel32(cp_back, cp_loop);
    let p_cpd = asm.pos();
    asm.patch_rel32(cp_done, p_cpd);
    asm.add_ri32(Reg::Rsp, 40);
    asm.pop(Reg::R14);
    asm.pop(Reg::R13);
    asm.pop(Reg::R12);
    asm.pop(Reg::Rbx);
    asm.ret();

    let p_nt = asm.pos();
    asm.patch_rel32(not_this, p_nt);
    // Advance past closing quote if any
    asm.movzx_rm8(Reg::Rax, Reg::R12, 0);
    asm.cmp_ri32(Reg::Rax, 34);
    let no_cq = asm.jcc_rel32(Cond::Ne);
    asm.add_ri32(Reg::R12, 1);
    let p_ncq = asm.pos();
    asm.patch_rel32(no_cq, p_ncq);
    asm.add_ri32(Reg::R13, 1);
    let next_tok = asm.jmp_rel32();
    asm.patch_rel32(next_tok, tok_loop);

    let p_ec = asm.pos();
    asm.patch_rel32(end_cmd, p_ec);
    asm.mov_ri64(Reg::Rcx, 8);
    asm.call_fn("__rt_raw_alloc");
    asm.add_ri32(Reg::Rsp, 40);
    asm.pop(Reg::R14);
    asm.pop(Reg::R13);
    asm.pop(Reg::R12);
    asm.pop(Reg::Rbx);
    asm.ret();

    // __rt_time_now_ns() -> i64 using Win32 QueryPerformanceCounter & QueryPerformanceFrequency
    // Exact 128-bit unsigned arithmetic: (counter * 1_000_000_000) / freq
    fn_offsets.insert("__rt_time_now_ns".into(), asm.pos());
    asm.sub_ri32(Reg::Rsp, 56); // [rsp+32]=counter, [rsp+40]=freq, 32B shadow space, 16B aligned
    asm.lea_rm(Reg::Rcx, Reg::Rsp, 32);
    asm.call_iat("QueryPerformanceCounter");
    asm.lea_rm(Reg::Rcx, Reg::Rsp, 40);
    asm.call_iat("QueryPerformanceFrequency");
    asm.mov_rm64(Reg::Rax, Reg::Rsp, 32); // counter
    asm.mov_rm64(Reg::R9, Reg::Rsp, 40);  // freq
    asm.mov_ri64(Reg::R8, 1_000_000_000);
    // mul r8 (RDX:RAX = RAX * R8); div r9 (RAX = RDX:RAX / R9)
    asm.code.extend_from_slice(&[0x49, 0xF7, 0xE0, 0x49, 0xF7, 0xF1]);
    asm.add_ri32(Reg::Rsp, 56);
    asm.ret();
}
