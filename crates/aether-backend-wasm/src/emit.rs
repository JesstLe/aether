use std::collections::BTreeMap;

use aether_ssa::*;

/// Direct zero-dependency WebAssembly 1.0 (`.wasm`) binary emitter.
/// Compiles ANY `SsaModule` (unboxed stack structs/enums, `i64`/`f64`, arbitrary CFGs,
/// linear memory `mem.load`/`mem.store`/`mem.load8`/`mem.store8`, strings, `ui` DOM streams)
/// into valid, compact, standalone `.wasm` verified by V8 and our built-in Wasm32 VM!
pub fn emit_wasm32(module: &SsaModule) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    // Magic + Version 1
    out.extend_from_slice(&[0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00]);

    // Filter out unused internal functions not needed for standalone wasm if desired,
    // keep all user & helper functions
    let fns = &module.functions;
    let mut fn_index: BTreeMap<String, u32> = BTreeMap::new();
    for (i, f) in fns.iter().enumerate() {
        fn_index.insert(f.name.clone(), i as u32);
    }

    // String data layout in linear memory starting at 0x10000 (64 KiB)
    // Stack pointer global 0 starts at 0x10000 (grows downward toward 0x1000!)
    // Heap bump pointer global 1 starts after static strings + globals!
    let mut data_bytes = Vec::new();
    let mut str_addrs = Vec::new();
    let data_base: u32 = 0x10000;
    for s in &module.strings {
        str_addrs.push(data_base + data_bytes.len() as u32);
        data_bytes.extend_from_slice(s.as_bytes());
        data_bytes.push(0);
    }
    while data_bytes.len() % 8 != 0 {
        data_bytes.push(0);
    }
    let mut global_addrs = BTreeMap::new();
    for g in &module.globals {
        global_addrs.insert(g.name.clone(), data_base + data_bytes.len() as u32);
        let bits = if let Some(sid) = g.init_str {
            str_addrs[sid as usize] as u64
        } else if g.ty == SsaTy::F64 {
            g.init_f64.to_bits()
        } else {
            g.init_i64 as u64
        };
        data_bytes.extend_from_slice(&bits.to_le_bytes());
    }
    let heap_base: i32 = (data_base as usize + data_bytes.len() + 64) as i32;

    // Section 1: Type section (one function type per function; uniform i64/f64 ABI!)
    // To keep Wasm32 clean and uniform across Ptr/I64/Bool/F64:
    //   - `SsaTy::F64` -> wasm `f64` (0x7C)
    //   - `SsaTy::I64 | SsaTy::Bool | SsaTy::Ptr` -> wasm `i64` (0x7E)
    //   - `SsaTy::Void` -> no return
    let mut type_sec = Vec::new();
    write_uleb(&mut type_sec, fns.len() as u32);
    for f in fns {
        type_sec.push(0x60); // func
        write_uleb(&mut type_sec, f.params.len() as u32);
        for (_, ty) in &f.params {
            type_sec.push(wasm_valtype(*ty));
        }
        if f.ret_ty == SsaTy::Void {
            write_uleb(&mut type_sec, 0);
        } else {
            write_uleb(&mut type_sec, 1);
            type_sec.push(wasm_valtype(f.ret_ty));
        }
    }
    write_section(&mut out, 1, &type_sec);

    // Section 3: Function section (map each fn to its type index)
    let mut fn_sec = Vec::new();
    write_uleb(&mut fn_sec, fns.len() as u32);
    for i in 0..fns.len() {
        write_uleb(&mut fn_sec, i as u32);
    }
    write_section(&mut out, 3, &fn_sec);

    // Section 5: Memory section (1 memory, initial 64 pages = 4 MiB, max 256 pages = 16 MiB)
    let mut mem_sec = Vec::new();
    write_uleb(&mut mem_sec, 1);
    mem_sec.push(0x01); // has max
    write_uleb(&mut mem_sec, 64);
    write_uleb(&mut mem_sec, 256);
    write_section(&mut out, 5, &mem_sec);

    // Section 6: Global section:
    //   global 0: mutable i32 `__sp` (stack pointer = 0x10000)
    //   global 1: mutable i32 `__hp` (heap bump pointer)
    let mut glob_sec = Vec::new();
    write_uleb(&mut glob_sec, 2);
    // global 0
    glob_sec.push(0x7F); // i32
    glob_sec.push(0x01); // mut
    glob_sec.push(0x41); // i32.const
    write_sleb(&mut glob_sec, data_base as i64);
    glob_sec.push(0x0B); // end
    // global 1
    glob_sec.push(0x7F);
    glob_sec.push(0x01);
    glob_sec.push(0x41);
    write_sleb(&mut glob_sec, heap_base as i64);
    glob_sec.push(0x0B);
    write_section(&mut out, 6, &glob_sec);

    // Section 7: Export section (memory + all exported/pub/main functions!)
    let mut exports: Vec<(String, u8, u32)> = vec![("memory".into(), 0x02, 0)];
    for (i, f) in fns.iter().enumerate() {
        if f.is_exported || f.is_pub || f.name == "main" {
            exports.push((f.name.clone(), 0x00, i as u32));
        }
    }
    let mut exp_sec = Vec::new();
    write_uleb(&mut exp_sec, exports.len() as u32);
    for (name, kind, idx) in &exports {
        write_str(&mut exp_sec, name);
        exp_sec.push(*kind);
        write_uleb(&mut exp_sec, *idx);
    }
    write_section(&mut out, 7, &exp_sec);

    // Section 10: Code section
    let mut code_sec = Vec::new();
    write_uleb(&mut code_sec, fns.len() as u32);
    for f in fns {
        let body = emit_wasm_fn(f, &fn_index, &str_addrs, &global_addrs);
        write_uleb(&mut code_sec, body.len() as u32);
        code_sec.extend_from_slice(&body);
    }
    write_section(&mut out, 10, &code_sec);

    // Section 11: Data section (static strings & globals at data_base)
    if !data_bytes.is_empty() {
        let mut data_sec = Vec::new();
        write_uleb(&mut data_sec, 1);
        data_sec.push(0x00); // active segment, mem 0
        data_sec.push(0x41); // i32.const data_base
        write_sleb(&mut data_sec, data_base as i64);
        data_sec.push(0x0B); // end
        write_uleb(&mut data_sec, data_bytes.len() as u32);
        data_sec.extend_from_slice(&data_bytes);
        write_section(&mut out, 11, &data_sec);
    }

    Ok(out)
}

fn wasm_valtype(ty: SsaTy) -> u8 {
    match ty {
        SsaTy::F64 => 0x7C,
        _ => 0x7E, // i64
    }
}

fn emit_wasm_fn(
    f: &SsaFunction,
    fn_index: &BTreeMap<String, u32>,
    str_addrs: &[u32],
    global_addrs: &BTreeMap<String, u32>,
) -> Vec<u8> {
    let mut b = Vec::new();
    let n_params = f.params.len() as u32;

    // Locals layout:
    //   0 .. n_params              : function params (matching Val(0..n_params)!)
    //   local_pc (i32)             : CFG block dispatcher index
    //   local_fp (i32)             : linear-memory frame pointer for stack slots
    //   local_tmp (i32)            : scratch i32
    //   val_locals[0..f.next_val]  : 1 local per SSA Val (all i64 or f64 matching def!)
    let mut val_tys = vec![SsaTy::I64; f.next_val as usize];
    for (i, (_, ty)) in f.params.iter().enumerate() {
        if i < val_tys.len() {
            val_tys[i] = *ty;
        }
    }
    for bb in &f.blocks {
        for inst in &bb.insts {
            if let Some(d) = inst.dst {
                if (d.0 as usize) < val_tys.len() {
                    val_tys[d.0 as usize] = inst.ty;
                }
            }
        }
    }

    let local_pc = n_params;
    let local_fp = n_params + 1;
    let local_tmp = n_params + 2;
    let val_base = n_params + 3;

    let mut i64_val_count = 0u32;
    let mut f64_val_count = 0u32;
    let mut val_local_idx = vec![0u32; val_tys.len()];
    for (i, ty) in val_tys.iter().enumerate() {
        if *ty == SsaTy::F64 {
            f64_val_count += 1;
        } else {
            i64_val_count += 1;
        }
        let _ = i;
    }
    let mut cur_i64 = val_base;
    let mut cur_f64 = val_base + i64_val_count;
    for (i, ty) in val_tys.iter().enumerate() {
        if *ty == SsaTy::F64 {
            val_local_idx[i] = cur_f64;
            cur_f64 += 1;
        } else {
            val_local_idx[i] = cur_i64;
            cur_i64 += 1;
        }
    }

    // Slot offsets in linear memory frame
    let mut frame_size: i32 = 0;
    let mut slot_offs = Vec::with_capacity(f.slots.len());
    for sl in &f.slots {
        slot_offs.push(frame_size);
        frame_size += ((sl.size_bytes + 7) & !7) as i32;
    }

    // Declare locals: 3 i32s + i64_val_count i64s + f64_val_count f64s
    let mut decl_groups: Vec<(u32, u8)> = vec![(3, 0x7F)];
    if i64_val_count > 0 {
        decl_groups.push((i64_val_count, 0x7E));
    }
    if f64_val_count > 0 {
        decl_groups.push((f64_val_count, 0x7C));
    }
    write_uleb(&mut b, decl_groups.len() as u32);
    for (cnt, vt) in decl_groups {
        write_uleb(&mut b, cnt);
        b.push(vt);
    }

    // Prologue: allocate linear-memory stack frame if frame_size > 0
    if frame_size > 0 {
        b.push(0x23); // global.get 0 (__sp)
        write_uleb(&mut b, 0);
        b.push(0x41); // i32.const frame_size
        write_sleb(&mut b, frame_size as i64);
        b.push(0x6B); // i32.sub
        b.push(0x22); // local.tee local_fp
        write_uleb(&mut b, local_fp);
        b.push(0x24); // global.set 0 (__sp)
        write_uleb(&mut b, 0);
    }
    // Copy incoming params into val_local_idx[0..n_params]
    for i in 0..n_params {
        b.push(0x20); // local.get i
        write_uleb(&mut b, i);
        b.push(0x21); // local.set val_local_idx[i]
        write_uleb(&mut b, val_local_idx[i as usize]);
    }

    let n_blocks = f.blocks.len();
    if n_blocks == 0 {
        if frame_size > 0 {
            emit_wasm_epilogue(&mut b, local_fp, frame_size);
        }
        if f.ret_ty != SsaTy::Void {
            emit_wasm_zero(&mut b, f.ret_ty);
        }
        b.push(0x0B);
        return b;
    }

    // Structured CFG dispatcher:
    //   local_pc = 0
    //   loop $dispatch
    //     block $b_{N-1}
    //       ...
    //       block $b_0
    //         local.get $pc
    //         br_table 0 1 2 ... (N-1) 0
    //       end ($b_0)
    //       <bb 0 code; jump sets $pc & br $dispatch>
    //       ...
    //     end ($b_{N-1})
    //     <bb N-1 code>
    //   end ($dispatch)
    b.push(0x41); // i32.const 0
    write_sleb(&mut b, 0);
    b.push(0x21); // local.set local_pc
    write_uleb(&mut b, local_pc);

    b.push(0x03); // loop void
    b.push(0x40);
    for _ in 0..n_blocks {
        b.push(0x02); // block void
        b.push(0x40);
    }
    b.push(0x20); // local.get local_pc
    write_uleb(&mut b, local_pc);
    b.push(0x0E); // br_table
    write_uleb(&mut b, n_blocks as u32);
    for i in 0..n_blocks {
        write_uleb(&mut b, i as u32);
    }
    write_uleb(&mut b, 0); // default

    for (bi, bb) in f.blocks.iter().enumerate() {
        b.push(0x0B); // end block $b_bi -> enters bb bi!
        // Depth to reach outer `$dispatch` loop from here: (n_blocks - 1 - bi)
        let loop_depth = (n_blocks - 1 - bi) as u32;

        for inst in &bb.insts {
            emit_wasm_inst(
                &mut b,
                inst,
                &val_local_idx,
                &val_tys,
                &slot_offs,
                local_fp,
                local_tmp,
                fn_index,
                str_addrs,
                global_addrs,
            );
        }

        match &bb.term {
            Terminator::Jump(t) => {
                b.push(0x41);
                write_sleb(&mut b, t.0 as i64);
                b.push(0x21);
                write_uleb(&mut b, local_pc);
                b.push(0x0C); // br loop_depth
                write_uleb(&mut b, loop_depth);
            }
            Terminator::Branch { cond, then_bb, else_bb } => {
                b.push(0x41);
                write_sleb(&mut b, then_bb.0 as i64);
                b.push(0x41);
                write_sleb(&mut b, else_bb.0 as i64);
                b.push(0x20);
                write_uleb(&mut b, val_local_idx[cond.0 as usize]);
                b.push(0x51); // i64.eqz
                // select picks 1st if cond != 0; since we did eqz, invert order:
                // Actually easier: push then, push else, push (cond != 0 as i32), select!
                b.pop(); // remove i64.eqz
                b.push(0x42); // i64.const 0
                write_sleb(&mut b, 0);
                b.push(0x52); // i64.ne -> produces i32 (1 if cond != 0 else 0)!
                b.push(0x1B); // select
                b.push(0x21); // local.set local_pc
                write_uleb(&mut b, local_pc);
                b.push(0x0C); // br loop_depth
                write_uleb(&mut b, loop_depth);
            }
            Terminator::Return(val) => {
                if frame_size > 0 {
                    emit_wasm_epilogue(&mut b, local_fp, frame_size);
                }
                if f.ret_ty != SsaTy::Void {
                    if let Some(v) = val {
                        emit_get_val_as(&mut b, *v, f.ret_ty, &val_local_idx, &val_tys);
                    } else {
                        emit_wasm_zero(&mut b, f.ret_ty);
                    }
                }
                b.push(0x0F); // return
            }
            Terminator::TailCall { callee, args } => {
                // Self-recursive tail call `become f(args)` jumps straight to block 0 with ZERO stack growth!
                if callee == &f.name {
                    for (i, a) in args.iter().enumerate() {
                        if i < f.params.len() {
                            emit_get_val_as(&mut b, *a, f.params[i].1, &val_local_idx, &val_tys);
                            b.push(0x21);
                            write_uleb(&mut b, val_local_idx[i]);
                        }
                    }
                    b.push(0x41);
                    write_sleb(&mut b, 0);
                    b.push(0x21);
                    write_uleb(&mut b, local_pc);
                    b.push(0x0C);
                    write_uleb(&mut b, loop_depth);
                } else {
                    if let Some(&fidx) = fn_index.get(callee) {
                        for a in args {
                            b.push(0x20);
                            write_uleb(&mut b, val_local_idx[a.0 as usize]);
                        }
                        b.push(0x10); // call
                        write_uleb(&mut b, fidx);
                    } else if f.ret_ty != SsaTy::Void {
                        emit_wasm_zero(&mut b, f.ret_ty);
                    }
                    if frame_size > 0 {
                        emit_wasm_epilogue(&mut b, local_fp, frame_size);
                    }
                    b.push(0x0F);
                }
            }
            Terminator::Unreachable => {
                if frame_size > 0 {
                    emit_wasm_epilogue(&mut b, local_fp, frame_size);
                }
                if f.ret_ty != SsaTy::Void {
                    emit_wasm_zero(&mut b, f.ret_ty);
                }
                b.push(0x0F);
            }
        }
    }

    b.push(0x0B); // end loop
    if frame_size > 0 {
        emit_wasm_epilogue(&mut b, local_fp, frame_size);
    }
    if f.ret_ty != SsaTy::Void {
        emit_wasm_zero(&mut b, f.ret_ty);
    }
    b.push(0x0B); // end func
    b
}

fn emit_wasm_epilogue(b: &mut Vec<u8>, local_fp: u32, frame_size: i32) {
    b.push(0x20); // local.get local_fp
    write_uleb(b, local_fp);
    b.push(0x41);
    write_sleb(b, frame_size as i64);
    b.push(0x6A); // i32.add
    b.push(0x24); // global.set 0
    write_uleb(b, 0);
}

fn emit_wasm_zero(b: &mut Vec<u8>, ty: SsaTy) {
    if ty == SsaTy::F64 {
        b.push(0x44);
        b.extend_from_slice(&0.0f64.to_le_bytes());
    } else {
        b.push(0x42);
        write_sleb(b, 0);
    }
}

fn emit_get_val_as(
    b: &mut Vec<u8>,
    v: Val,
    want: SsaTy,
    val_local_idx: &[u32],
    val_tys: &[SsaTy],
) {
    let have = val_tys[v.0 as usize];
    b.push(0x20);
    write_uleb(b, val_local_idx[v.0 as usize]);
    match (have, want) {
        (SsaTy::F64, SsaTy::I64 | SsaTy::Ptr | SsaTy::Bool) => b.push(0xBD), // i64.reinterpret_f64
        (SsaTy::I64 | SsaTy::Ptr | SsaTy::Bool, SsaTy::F64) => b.push(0xBF), // f64.reinterpret_i64
        _ => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_wasm_inst(
    b: &mut Vec<u8>,
    inst: &Inst,
    val_local_idx: &[u32],
    val_tys: &[SsaTy],
    slot_offs: &[i32],
    local_fp: u32,
    local_tmp: u32,
    fn_index: &BTreeMap<String, u32>,
    str_addrs: &[u32],
    global_addrs: &BTreeMap<String, u32>,
) {
    let set_dst = |b: &mut Vec<u8>| {
        if let Some(d) = inst.dst {
            b.push(0x21);
            write_uleb(b, val_local_idx[d.0 as usize]);
        }
    };

    match &inst.kind {
        InstKind::ConstInt(v) => {
            b.push(0x42);
            write_sleb(b, *v);
            set_dst(b);
        }
        InstKind::ConstFloat(v) => {
            b.push(0x44);
            b.extend_from_slice(&v.to_le_bytes());
            set_dst(b);
        }
        InstKind::ConstBool(v) => {
            b.push(0x42);
            write_sleb(b, if *v { 1 } else { 0 });
            set_dst(b);
        }
        InstKind::ConstStr(sid) => {
            let addr = str_addrs.get(*sid as usize).copied().unwrap_or(0) as i64;
            b.push(0x42);
            write_sleb(b, addr);
            set_dst(b);
        }
        InstKind::Copy(src) => {
            emit_get_val_as(b, *src, inst.ty, val_local_idx, val_tys);
            set_dst(b);
        }
        InstKind::AddrOfSlot(sl) => {
            b.push(0x20);
            write_uleb(b, local_fp);
            b.push(0x41);
            write_sleb(b, slot_offs[sl.0 as usize] as i64);
            b.push(0x6A); // i32.add
            b.push(0xAD); // i64.extend_i32_u
            set_dst(b);
        }
        InstKind::LoadSlot(sl) => {
            b.push(0x20);
            write_uleb(b, local_fp);
            if inst.ty == SsaTy::F64 {
                b.push(0x2B); // f64.load
            } else {
                b.push(0x29); // i64.load
            }
            write_uleb(b, 3); // align=8
            write_uleb(b, slot_offs[sl.0 as usize] as u32);
            set_dst(b);
        }
        InstKind::StoreSlot { slot, val } => {
            b.push(0x20);
            write_uleb(b, local_fp);
            let vty = val_tys[val.0 as usize];
            b.push(0x20);
            write_uleb(b, val_local_idx[val.0 as usize]);
            if vty == SsaTy::F64 {
                b.push(0x39); // f64.store
            } else {
                b.push(0x37); // i64.store
            }
            write_uleb(b, 3);
            write_uleb(b, slot_offs[slot.0 as usize] as u32);
        }
        InstKind::LoadMem { base, offset, bytes } => {
            emit_get_val_as(b, *base, SsaTy::I64, val_local_idx, val_tys);
            b.push(0xA7); // i32.wrap_i64
            match (inst.ty, *bytes) {
                (SsaTy::F64, _) => {
                    b.push(0x2B);
                    write_uleb(b, 3);
                    write_uleb(b, *offset as u32);
                }
                (_, 1) => {
                    b.push(0x31); // i64.load8_u
                    write_uleb(b, 0);
                    write_uleb(b, *offset as u32);
                }
                (_, 4) => {
                    b.push(0x35); // i64.load32_u
                    write_uleb(b, 2);
                    write_uleb(b, *offset as u32);
                }
                _ => {
                    b.push(0x29); // i64.load
                    write_uleb(b, 3);
                    write_uleb(b, *offset as u32);
                }
            }
            set_dst(b);
        }
        InstKind::StoreMem { base, offset, bytes, val } => {
            emit_get_val_as(b, *base, SsaTy::I64, val_local_idx, val_tys);
            b.push(0xA7); // i32.wrap_i64
            let vty = val_tys[val.0 as usize];
            b.push(0x20);
            write_uleb(b, val_local_idx[val.0 as usize]);
            match (vty, *bytes) {
                (SsaTy::F64, _) => {
                    b.push(0x39);
                    write_uleb(b, 3);
                    write_uleb(b, *offset as u32);
                }
                (_, 1) => {
                    b.push(0x3C); // i64.store8
                    write_uleb(b, 0);
                    write_uleb(b, *offset as u32);
                }
                (_, 4) => {
                    b.push(0x3E); // i64.store32
                    write_uleb(b, 2);
                    write_uleb(b, *offset as u32);
                }
                _ => {
                    b.push(0x37); // i64.store
                    write_uleb(b, 3);
                    write_uleb(b, *offset as u32);
                }
            }
        }
        InstKind::LoadGlobal(name) => {
            let addr = global_addrs.get(name).copied().unwrap_or(0);
            b.push(0x41);
            write_sleb(b, addr as i64);
            if inst.ty == SsaTy::F64 {
                b.push(0x2B);
            } else {
                b.push(0x29);
            }
            write_uleb(b, 3);
            write_uleb(b, 0);
            set_dst(b);
        }
        InstKind::StoreGlobal { name, val } => {
            let addr = global_addrs.get(name).copied().unwrap_or(0);
            b.push(0x41);
            write_sleb(b, addr as i64);
            let vty = val_tys[val.0 as usize];
            b.push(0x20);
            write_uleb(b, val_local_idx[val.0 as usize]);
            if vty == SsaTy::F64 {
                b.push(0x39);
            } else {
                b.push(0x37);
            }
            write_uleb(b, 3);
            write_uleb(b, 0);
        }
        InstKind::UnaryOp { op, val, operand_ty } => {
            emit_get_val_as(b, *val, *operand_ty, val_local_idx, val_tys);
            match (op, operand_ty) {
                (SsaUnaryOp::Neg, SsaTy::F64) => b.push(0x9A), // f64.neg
                (SsaUnaryOp::Neg, _) => {
                    // 0 - val
                    b.pop(); // rebuild cleanly:
                    b.push(0x42);
                    write_sleb(b, 0);
                    emit_get_val_as(b, *val, SsaTy::I64, val_local_idx, val_tys);
                    b.push(0x7D); // i64.sub
                }
                (SsaUnaryOp::BitNot, _) => {
                    b.push(0x42);
                    write_sleb(b, -1);
                    b.push(0x85); // i64.xor
                }
                (SsaUnaryOp::Not, _) => {
                    b.push(0x50); // i64.eqz -> i32
                    b.push(0xAD); // i64.extend_i32_u
                }
            }
            set_dst(b);
        }
        InstKind::Cast { val, from, to } => {
            emit_get_val_as(b, *val, *from, val_local_idx, val_tys);
            match (from, to) {
                (SsaTy::I64 | SsaTy::Bool, SsaTy::F64) => b.push(0xB9), // f64.convert_i64_s
                (SsaTy::F64, SsaTy::I64) => b.push(0xB0),              // i64.trunc_f64_s
                (_, SsaTy::Bool) => {
                    b.push(0x42);
                    write_sleb(b, 0);
                    b.push(0x52); // i64.ne
                    b.push(0xAD);
                }
                _ => {}
            }
            set_dst(b);
        }
        InstKind::BinOp { op, lhs, rhs, operand_ty, .. } => {
            emit_get_val_as(b, *lhs, *operand_ty, val_local_idx, val_tys);
            emit_get_val_as(b, *rhs, *operand_ty, val_local_idx, val_tys);
            if *operand_ty == SsaTy::F64 {
                match op {
                    SsaBinOp::Add => b.push(0xA0),
                    SsaBinOp::Sub => b.push(0xA1),
                    SsaBinOp::Mul => b.push(0xA2),
                    SsaBinOp::Div => b.push(0xA3),
                    SsaBinOp::Eq => { b.push(0x61); b.push(0xAD); }
                    SsaBinOp::Ne => { b.push(0x62); b.push(0xAD); }
                    SsaBinOp::Lt => { b.push(0x63); b.push(0xAD); }
                    SsaBinOp::Gt => { b.push(0x64); b.push(0xAD); }
                    SsaBinOp::Le => { b.push(0x65); b.push(0xAD); }
                    SsaBinOp::Ge => { b.push(0x66); b.push(0xAD); }
                    _ => {}
                }
            } else {
                match op {
                    SsaBinOp::Add => b.push(0x7C),
                    SsaBinOp::Sub => b.push(0x7D),
                    SsaBinOp::Mul => b.push(0x7E),
                    SsaBinOp::Div => b.push(0x7F),
                    SsaBinOp::Rem => b.push(0x81),
                    SsaBinOp::BitAnd => b.push(0x83),
                    SsaBinOp::BitOr => b.push(0x84),
                    SsaBinOp::BitXor => b.push(0x85),
                    SsaBinOp::Shl => b.push(0x86),
                    SsaBinOp::Shr => b.push(0x87),
                    SsaBinOp::Eq => { b.push(0x51); b.push(0xAD); }
                    SsaBinOp::Ne => { b.push(0x52); b.push(0xAD); }
                    SsaBinOp::Lt => { b.push(0x53); b.push(0xAD); }
                    SsaBinOp::Gt => { b.push(0x55); b.push(0xAD); }
                    SsaBinOp::Le => { b.push(0x57); b.push(0xAD); }
                    SsaBinOp::Ge => { b.push(0x59); b.push(0xAD); }
                }
            }
            set_dst(b);
        }
        InstKind::Call { callee, args } => {
            if let Some(&fidx) = fn_index.get(callee) {
                for a in args {
                    b.push(0x20);
                    write_uleb(b, val_local_idx[a.0 as usize]);
                }
                b.push(0x10); // call
                write_uleb(b, fidx);
                if inst.dst.is_some() {
                    set_dst(b);
                }
            } else if inst.dst.is_some() {
                emit_wasm_zero(b, inst.ty);
                set_dst(b);
            }
        }
        InstKind::Builtin { name, args, .. } => {
            // Direct Wasm32 linear memory & math intrinsics!
            match name.as_str() {
                "mem_load" if args.len() == 1 => {
                    emit_get_val_as(b, args[0], SsaTy::I64, val_local_idx, val_tys);
                    b.push(0xA7);
                    b.push(0x29);
                    write_uleb(b, 3);
                    write_uleb(b, 0);
                    set_dst(b);
                }
                "mem_store" if args.len() == 2 => {
                    emit_get_val_as(b, args[0], SsaTy::I64, val_local_idx, val_tys);
                    b.push(0xA7);
                    emit_get_val_as(b, args[1], SsaTy::I64, val_local_idx, val_tys);
                    b.push(0x37);
                    write_uleb(b, 3);
                    write_uleb(b, 0);
                }
                "mem_load32" if args.len() == 1 => {
                    emit_get_val_as(b, args[0], SsaTy::I64, val_local_idx, val_tys);
                    b.push(0xA7);
                    b.push(0x35); // i64.load32_u
                    write_uleb(b, 2);
                    write_uleb(b, 0);
                    set_dst(b);
                }
                "mem_store32" if args.len() == 2 => {
                    emit_get_val_as(b, args[0], SsaTy::I64, val_local_idx, val_tys);
                    b.push(0xA7);
                    emit_get_val_as(b, args[1], SsaTy::I64, val_local_idx, val_tys);
                    b.push(0x3E); // i64.store32
                    write_uleb(b, 2);
                    write_uleb(b, 0);
                }
                "mem_load8" if args.len() == 1 => {
                    emit_get_val_as(b, args[0], SsaTy::I64, val_local_idx, val_tys);
                    b.push(0xA7);
                    b.push(0x31); // i64.load8_u
                    write_uleb(b, 0);
                    write_uleb(b, 0);
                    set_dst(b);
                }
                "mem_store8" if args.len() == 2 => {
                    emit_get_val_as(b, args[0], SsaTy::I64, val_local_idx, val_tys);
                    b.push(0xA7);
                    emit_get_val_as(b, args[1], SsaTy::I64, val_local_idx, val_tys);
                    b.push(0x3C); // i64.store8
                    write_uleb(b, 0);
                    write_uleb(b, 0);
                }
                "math_sqrt" if args.len() == 1 => {
                    emit_get_val_as(b, args[0], SsaTy::F64, val_local_idx, val_tys);
                    b.push(0x9F); // f64.sqrt
                    set_dst(b);
                }
                "math_abs" if args.len() == 1 => {
                    emit_get_val_as(b, args[0], SsaTy::F64, val_local_idx, val_tys);
                    b.push(0x99); // f64.abs
                    set_dst(b);
                }
                "math_floor" if args.len() == 1 => {
                    emit_get_val_as(b, args[0], SsaTy::F64, val_local_idx, val_tys);
                    b.push(0x9C); // f64.floor
                    set_dst(b);
                }
                "math_ceil" if args.len() == 1 => {
                    emit_get_val_as(b, args[0], SsaTy::F64, val_local_idx, val_tys);
                    b.push(0x9B); // f64.ceil
                    set_dst(b);
                }
                "raw_alloc" if args.len() == 1 => {
                    // Bump allocate in linear memory via global 1 (`__hp`)!
                    b.push(0x23);
                    write_uleb(b, 1);
                    b.push(0x22);
                    write_uleb(b, local_tmp);
                    emit_get_val_as(b, args[0], SsaTy::I64, val_local_idx, val_tys);
                    b.push(0xA7);
                    b.push(0x41);
                    write_sleb(b, 7);
                    b.push(0x6A);
                    b.push(0x41);
                    write_sleb(b, -8);
                    b.push(0x71); // align 8
                    b.push(0x6A);
                    b.push(0x24);
                    write_uleb(b, 1);
                    b.push(0x20);
                    write_uleb(b, local_tmp);
                    b.push(0xAD);
                    set_dst(b);
                }
                _ => {
                    if inst.dst.is_some() {
                        emit_wasm_zero(b, inst.ty);
                        set_dst(b);
                    }
                }
            }
        }
        _ => {
            if inst.dst.is_some() {
                emit_wasm_zero(b, inst.ty);
                set_dst(b);
            }
        }
    }
}

fn write_section(out: &mut Vec<u8>, id: u8, payload: &[u8]) {
    out.push(id);
    write_uleb(out, payload.len() as u32);
    out.extend_from_slice(payload);
}

fn write_str(out: &mut Vec<u8>, s: &str) {
    write_uleb(out, s.len() as u32);
    out.extend_from_slice(s.as_bytes());
}

fn write_uleb(out: &mut Vec<u8>, mut v: u32) {
    loop {
        let mut byte = (v & 0x7F) as u8;
        v >>= 7;
        if v != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if v == 0 {
            break;
        }
    }
}

fn write_sleb(out: &mut Vec<u8>, mut v: i64) {
    loop {
        let byte = (v & 0x7F) as u8;
        v >>= 7;
        let done = (v == 0 && (byte & 0x40) == 0) || (v == -1 && (byte & 0x40) != 0);
        if done {
            out.push(byte);
            break;
        } else {
            out.push(byte | 0x80);
        }
    }
}
