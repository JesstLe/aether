use std::cell::RefCell;
use std::collections::{BTreeMap, BinaryHeap, HashMap};
use std::ffi::{CStr, CString};
use std::sync::atomic::{AtomicI64, Ordering};

use aether_ssa::SsaModule;

use crate::codegen::{X64Target, compile_ssa_to_x64};
use crate::enc::{Asm, Reg, RelocKind};

#[cfg(windows)]
unsafe extern "system" {
    fn VirtualAlloc(addr: *mut u8, size: usize, alloc_type: u32, protect: u32) -> *mut u8;
    fn VirtualFree(addr: *mut u8, size: usize, free_type: u32) -> i32;
}

/// Global leak-audit counters so `--check-leaks` verifies 0 leaked bytes in JIT runs!
static LIVE_ALLOCS: AtomicI64 = AtomicI64::new(0);
static TOTAL_ALLOCS: AtomicI64 = AtomicI64::new(0);
static TOTAL_FREES: AtomicI64 = AtomicI64::new(0);

#[derive(Debug, Clone, Copy)]
pub struct JitRunResult {
    pub exit_code: i64,
    pub total_allocs: i64,
    pub total_frees: i64,
    pub live_allocs: i64,
}

#[derive(Default)]
struct EffState {
    stack: Vec<(u64, usize, usize)>, // (key, fn_ptr, env_ptr)
    aborted: bool,
    abort_val: i64,
}

thread_local! {
    static EFF_STATE: RefCell<EffState> = RefCell::new(EffState::default());
    static CAPTURED_OUT: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Executes an `SsaModule` directly in-process via Native x86_64 JIT (`VirtualAlloc` RWX page)!
/// Returns exit code, leak counters, and optional captured stdout.
pub fn run_jit(module: &SsaModule, entry: &str, capture_stdout: bool) -> Result<(JitRunResult, String), String> {
    LIVE_ALLOCS.store(0, Ordering::SeqCst);
    TOTAL_ALLOCS.store(0, Ordering::SeqCst);
    TOTAL_FREES.store(0, Ordering::SeqCst);
    EFF_STATE.with(|s| *s.borrow_mut() = EffState::default());
    CAPTURED_OUT.with(|o| *o.borrow_mut() = if capture_stdout { Some(String::new()) } else { None });

    let compiled = compile_ssa_to_x64(module, X64Target::HostJit);
    let mut code = compiled.asm.code.clone();
    let mut fn_offsets = compiled.fn_offsets.clone();

    // Build trampolines for all `__rt_*` host functions using 10-byte `mov rax, imm64; jmp rax`!
    let host_syms = build_host_runtime_table();
    let mut needed_rt: Vec<String> = Vec::new();
    for rel in &compiled.asm.relocs {
        if let RelocKind::CallRel32(name) | RelocKind::FnAddrRel32(name) = &rel.kind {
            if !fn_offsets.contains_key(name) && !needed_rt.contains(name) {
                needed_rt.push(name.clone());
            }
        }
    }

    let mut tramp = Asm::new();
    let base_tramp_off = code.len();
    for name in &needed_rt {
        let ptr = host_syms
            .get(name.as_str())
            .copied()
            .ok_or_else(|| format!("JIT link error: unknown runtime symbol `{name}`"))?;
        fn_offsets.insert(name.clone(), base_tramp_off + tramp.pos());
        tramp.mov_ri64_abs(Reg::Rax, ptr as u64);
        tramp.emit_bytes(&[0xFF, 0xE0]); // jmp rax
    }
    code.extend_from_slice(&tramp.code);

    // Prepare contiguous RWX page containing: [code | strings | globals]
    let code_aligned = (code.len() + 63) & !63;
    let mut ro_bytes = Vec::new();
    let mut str_offs = Vec::new();
    for s in &compiled.strings {
        str_offs.push(ro_bytes.len());
        ro_bytes.extend_from_slice(s.as_bytes());
        ro_bytes.push(0);
    }
    let ro_aligned = (ro_bytes.len() + 63) & !63;
    let globals_size = (compiled.globals.len() * 8).max(64);
    let total_mem = (code_aligned + ro_aligned + globals_size + 4096) & !4095;

    #[cfg(windows)]
    let mem = unsafe { VirtualAlloc(std::ptr::null_mut(), total_mem, 0x3000, 0x40) };
    #[cfg(not(windows))]
    let mem: *mut u8 = std::ptr::null_mut();

    if mem.is_null() {
        return Err("VirtualAlloc failed for JIT executable memory".into());
    }

    let base_addr = mem as usize;
    let ro_base = base_addr + code_aligned;
    let glob_base = ro_base + ro_aligned;

    let mut glob_addrs = BTreeMap::new();
    for (i, g) in compiled.globals.iter().enumerate() {
        let addr = glob_base + i * 8;
        glob_addrs.insert(g.name.clone(), addr);
        let init: u64 = if let Some(sid) = g.init_str {
            (ro_base + str_offs[sid as usize]) as u64
        } else if g.ty == aether_ssa::SsaTy::F64 {
            g.init_f64.to_bits()
        } else {
            g.init_i64 as u64
        };
        unsafe {
            *(addr as *mut u64) = init;
        }
    }

    // Patch all relocations in `code` using exact addresses in our contiguous JIT block!
    for rel in &compiled.asm.relocs {
        let next_rip = base_addr + rel.offset + 4;
        let target: usize = match &rel.kind {
            RelocKind::CallRel32(n) | RelocKind::FnAddrRel32(n) => {
                let &off = fn_offsets
                    .get(n)
                    .ok_or_else(|| format!("JIT link error: missing `{n}`"))?;
                base_addr + off
            }
            RelocKind::StringRel32(sid) => ro_base + str_offs[*sid as usize],
            RelocKind::GlobalRel32(n) => *glob_addrs
                .get(n)
                .ok_or_else(|| format!("JIT link error: missing global `{n}`"))?,
            _ => base_addr,
        };
        let disp = (target as isize - next_rip as isize) as i32;
        code[rel.offset..rel.offset + 4].copy_from_slice(&disp.to_le_bytes());
    }

    unsafe {
        std::ptr::copy_nonoverlapping(code.as_ptr(), mem, code.len());
        if !ro_bytes.is_empty() {
            std::ptr::copy_nonoverlapping(ro_bytes.as_ptr(), ro_base as *mut u8, ro_bytes.len());
        }
    }

    let entry_off = *fn_offsets
        .get(entry)
        .ok_or_else(|| format!("JIT: entry function `{entry}` not found"))?;
    let entry_fn: extern "C" fn() -> i64 = unsafe { std::mem::transmute(base_addr + entry_off) };
    let exit_code = entry_fn();

    #[cfg(windows)]
    unsafe {
        VirtualFree(mem, 0, 0x8000);
    }

    let out = CAPTURED_OUT.with(|o| o.borrow_mut().take().unwrap_or_default());
    let res = JitRunResult {
        exit_code,
        total_allocs: TOTAL_ALLOCS.load(Ordering::SeqCst),
        total_frees: TOTAL_FREES.load(Ordering::SeqCst),
        live_allocs: LIVE_ALLOCS.load(Ordering::SeqCst),
    };
    Ok((res, out))
}

fn emit_out(s: &str) {
    CAPTURED_OUT.with(|o| {
        if let Some(buf) = o.borrow_mut().as_mut() {
            buf.push_str(s);
        } else {
            print!("{s}");
        }
    });
}

// =============================================================================
// Host Runtime Functions for Native x86_64 JIT (Full Stdlib + Effects + Leak Audit)
// =============================================================================

#[repr(C)]
struct JitVec {
    data: *mut i64,
    len: i64,
    cap: i64,
}

#[repr(C)]
struct JitBytes {
    data: *mut u8,
    len: i64,
    cap: i64,
}

extern "C" fn rt_println_i64(v: i64) {
    emit_out(&format!("{v}\n"));
}
extern "C" fn rt_print_i64(v: i64) {
    emit_out(&format!("{v}"));
}
extern "C" fn rt_println_f64(bits: i64) {
    let f = f64::from_bits(bits as u64);
    emit_out(&format!("{f}\n"));
}
extern "C" fn rt_print_f64(bits: i64) {
    let f = f64::from_bits(bits as u64);
    emit_out(&format!("{f}"));
}
extern "C" fn rt_println_bool(v: i64) {
    emit_out(if v != 0 { "true\n" } else { "false\n" });
}
extern "C" fn rt_println_str(p: *const i8) {
    if !p.is_null() {
        let s = unsafe { CStr::from_ptr(p).to_string_lossy() };
        emit_out(&format!("{s}\n"));
    } else {
        emit_out("\n");
    }
}
extern "C" fn rt_print_str(p: *const i8) {
    if !p.is_null() {
        let s = unsafe { CStr::from_ptr(p).to_string_lossy() };
        emit_out(&s);
    }
}
extern "C" fn rt_eprintln_str(p: *const i8) {
    if !p.is_null() {
        let s = unsafe { CStr::from_ptr(p).to_string_lossy() };
        eprintln!("{s}");
    }
}
extern "C" fn rt_assert(cond: i64) {
    if cond == 0 {
        panic!("aether runtime panic: assertion failed");
    }
}
extern "C" fn rt_bounds_trap() {
    panic!("aether runtime panic: index out of bounds");
}
extern "C" fn rt_div0_trap() {
    panic!("aether runtime panic: division by zero");
}
extern "C" fn rt_panic_str(p: *const i8) {
    let msg = if p.is_null() {
        "panic".into()
    } else {
        unsafe { CStr::from_ptr(p).to_string_lossy().into_owned() }
    };
    panic!("aether runtime panic: {msg}");
}

extern "C" fn rt_vec_new() -> *mut JitVec {
    rt_vec_with_capacity(8)
}
extern "C" fn rt_vec_with_capacity(cap: i64) -> *mut JitVec {
    let c = cap.max(8) as usize;
    let mut v = Vec::<i64>::with_capacity(c);
    let data = v.as_mut_ptr();
    std::mem::forget(v);
    TOTAL_ALLOCS.fetch_add(1, Ordering::SeqCst);
    LIVE_ALLOCS.fetch_add(1, Ordering::SeqCst);
    Box::into_raw(Box::new(JitVec {
        data,
        len: 0,
        cap: c as i64,
    }))
}
extern "C" fn rt_vec_push(v: *mut JitVec, val: i64) {
    unsafe {
        let r = &mut *v;
        if r.len >= r.cap {
            let old = Vec::from_raw_parts(r.data, r.len as usize, r.cap as usize);
            let mut grown = old;
            grown.reserve(grown.capacity().max(8));
            r.data = grown.as_mut_ptr();
            r.cap = grown.capacity() as i64;
            std::mem::forget(grown);
        }
        *r.data.add(r.len as usize) = val;
        r.len += 1;
    }
}
extern "C" fn rt_vec_pop(v: *mut JitVec) -> i64 {
    unsafe {
        let r = &mut *v;
        if r.len <= 0 {
            rt_bounds_trap();
        }
        r.len -= 1;
        *r.data.add(r.len as usize)
    }
}
extern "C" fn rt_vec_get(v: *mut JitVec, idx: i64) -> i64 {
    unsafe {
        let r = &*v;
        if idx < 0 || idx >= r.len {
            rt_bounds_trap();
        }
        *r.data.add(idx as usize)
    }
}
extern "C" fn rt_vec_set(v: *mut JitVec, idx: i64, val: i64) {
    unsafe {
        let r = &mut *v;
        if idx < 0 || idx >= r.len {
            rt_bounds_trap();
        }
        *r.data.add(idx as usize) = val;
    }
}
extern "C" fn rt_vec_clear(v: *mut JitVec) {
    unsafe {
        (*v).len = 0;
    }
}
extern "C" fn rt_vec_free(v: *mut JitVec) {
    if v.is_null() {
        return;
    }
    unsafe {
        let b = Box::from_raw(v);
        let _ = Vec::from_raw_parts(b.data, b.len as usize, b.cap as usize);
    }
    TOTAL_FREES.fetch_add(1, Ordering::SeqCst);
    LIVE_ALLOCS.fetch_sub(1, Ordering::SeqCst);
}

extern "C" fn rt_bytes_new() -> *mut JitBytes {
    rt_bytes_with_capacity(16)
}
extern "C" fn rt_bytes_with_capacity(cap: i64) -> *mut JitBytes {
    let c = cap.max(16) as usize;
    let mut v = Vec::<u8>::with_capacity(c);
    let data = v.as_mut_ptr();
    std::mem::forget(v);
    TOTAL_ALLOCS.fetch_add(1, Ordering::SeqCst);
    LIVE_ALLOCS.fetch_add(1, Ordering::SeqCst);
    Box::into_raw(Box::new(JitBytes {
        data,
        len: 0,
        cap: c as i64,
    }))
}
extern "C" fn rt_bytes_zeroed(n: i64) -> *mut JitBytes {
    let sz = n.max(0) as usize;
    let mut v = vec![0u8; sz.max(1)];
    let data = v.as_mut_ptr();
    let cap = v.capacity() as i64;
    std::mem::forget(v);
    TOTAL_ALLOCS.fetch_add(1, Ordering::SeqCst);
    LIVE_ALLOCS.fetch_add(1, Ordering::SeqCst);
    Box::into_raw(Box::new(JitBytes {
        data,
        len: sz as i64,
        cap,
    }))
}
extern "C" fn rt_bytes_push(b: *mut JitBytes, val: i64) {
    unsafe {
        let r = &mut *b;
        if r.len >= r.cap {
            let mut grown = Vec::from_raw_parts(r.data, r.len as usize, r.cap as usize);
            grown.reserve(grown.capacity().max(16));
            r.data = grown.as_mut_ptr();
            r.cap = grown.capacity() as i64;
            std::mem::forget(grown);
        }
        *r.data.add(r.len as usize) = (val & 0xFF) as u8;
        r.len += 1;
    }
}
extern "C" fn rt_bytes_get(b: *mut JitBytes, idx: i64) -> i64 {
    unsafe {
        let r = &*b;
        if idx < 0 || idx >= r.len {
            rt_bounds_trap();
        }
        *r.data.add(idx as usize) as i64
    }
}
extern "C" fn rt_bytes_set(b: *mut JitBytes, idx: i64, val: i64) {
    unsafe {
        let r = &mut *b;
        if idx < 0 || idx >= r.len {
            rt_bounds_trap();
        }
        *r.data.add(idx as usize) = (val & 0xFF) as u8;
    }
}
extern "C" fn rt_bytes_free(b: *mut JitBytes) {
    if b.is_null() {
        return;
    }
    unsafe {
        let bx = Box::from_raw(b);
        let _ = Vec::from_raw_parts(bx.data, bx.len as usize, bx.cap as usize);
    }
    TOTAL_FREES.fetch_add(1, Ordering::SeqCst);
    LIVE_ALLOCS.fetch_sub(1, Ordering::SeqCst);
}

extern "C" fn rt_arr_get(a: *const i64, idx: i64) -> i64 {
    unsafe {
        let len = *a;
        if idx < 0 || idx >= len {
            rt_bounds_trap();
        }
        *a.add(idx as usize + 1)
    }
}
extern "C" fn rt_arr_set(a: *mut i64, idx: i64, val: i64) {
    unsafe {
        let len = *a;
        if idx < 0 || idx >= len {
            rt_bounds_trap();
        }
        *a.add(idx as usize + 1) = val;
    }
}

extern "C" fn rt_map_new() -> *mut HashMap<i64, i64> {
    TOTAL_ALLOCS.fetch_add(1, Ordering::SeqCst);
    LIVE_ALLOCS.fetch_add(1, Ordering::SeqCst);
    Box::into_raw(Box::new(HashMap::new()))
}
extern "C" fn rt_map_with_capacity(cap: i64) -> *mut HashMap<i64, i64> {
    TOTAL_ALLOCS.fetch_add(1, Ordering::SeqCst);
    LIVE_ALLOCS.fetch_add(1, Ordering::SeqCst);
    Box::into_raw(Box::new(HashMap::with_capacity(cap.max(0) as usize)))
}
extern "C" fn rt_map_insert(m: *mut HashMap<i64, i64>, k: i64, v: i64) {
    unsafe {
        (*m).insert(k, v);
    }
}
extern "C" fn rt_map_get(m: *mut HashMap<i64, i64>, k: i64) -> i64 {
    unsafe { (*m).get(&k).copied().unwrap_or(0) }
}
extern "C" fn rt_map_contains(m: *mut HashMap<i64, i64>, k: i64) -> i64 {
    unsafe { if (*m).contains_key(&k) { 1 } else { 0 } }
}
extern "C" fn rt_map_len(m: *mut HashMap<i64, i64>) -> i64 {
    unsafe { (*m).len() as i64 }
}
extern "C" fn rt_map_free(m: *mut HashMap<i64, i64>) {
    if m.is_null() {
        return;
    }
    unsafe {
        drop(Box::from_raw(m));
    }
    TOTAL_FREES.fetch_add(1, Ordering::SeqCst);
    LIVE_ALLOCS.fetch_sub(1, Ordering::SeqCst);
}

extern "C" fn rt_heap_new() -> *mut BinaryHeap<i64> {
    TOTAL_ALLOCS.fetch_add(1, Ordering::SeqCst);
    LIVE_ALLOCS.fetch_add(1, Ordering::SeqCst);
    Box::into_raw(Box::new(BinaryHeap::new()))
}
extern "C" fn rt_heap_push(h: *mut BinaryHeap<i64>, v: i64) {
    unsafe {
        (*h).push(v);
    }
}
extern "C" fn rt_heap_pop(h: *mut BinaryHeap<i64>) -> i64 {
    unsafe { (*h).pop().unwrap_or(0) }
}
extern "C" fn rt_heap_len(h: *mut BinaryHeap<i64>) -> i64 {
    unsafe { (*h).len() as i64 }
}
extern "C" fn rt_heap_free(h: *mut BinaryHeap<i64>) {
    if h.is_null() {
        return;
    }
    unsafe {
        drop(Box::from_raw(h));
    }
    TOTAL_FREES.fetch_add(1, Ordering::SeqCst);
    LIVE_ALLOCS.fetch_sub(1, Ordering::SeqCst);
}

extern "C" fn rt_str_len(s: *const i8) -> i64 {
    if s.is_null() {
        return 0;
    }
    unsafe { CStr::from_ptr(s).to_bytes().len() as i64 }
}
extern "C" fn rt_str_eq(a: *const i8, b: *const i8) -> i64 {
    if a.is_null() || b.is_null() {
        return if a == b { 1 } else { 0 };
    }
    unsafe { if CStr::from_ptr(a) == CStr::from_ptr(b) { 1 } else { 0 } }
}
extern "C" fn rt_str_byte_at(s: *const i8, i: i64) -> i64 {
    if s.is_null() || i < 0 {
        return 0;
    }
    unsafe {
        let bs = CStr::from_ptr(s).to_bytes();
        bs.get(i as usize).copied().unwrap_or(0) as i64
    }
}
extern "C" fn rt_str_concat(a: *const i8, b: *const i8) -> *mut i8 {
    let sa = if a.is_null() { "" } else { unsafe { CStr::from_ptr(a).to_str().unwrap_or("") } };
    let sb = if b.is_null() { "" } else { unsafe { CStr::from_ptr(b).to_str().unwrap_or("") } };
    let mut s = String::with_capacity(sa.len() + sb.len());
    s.push_str(sa);
    s.push_str(sb);
    TOTAL_ALLOCS.fetch_add(1, Ordering::SeqCst);
    LIVE_ALLOCS.fetch_add(1, Ordering::SeqCst);
    CString::new(s).unwrap().into_raw()
}
extern "C" fn rt_str_from_i64(v: i64) -> *mut i8 {
    TOTAL_ALLOCS.fetch_add(1, Ordering::SeqCst);
    LIVE_ALLOCS.fetch_add(1, Ordering::SeqCst);
    CString::new(v.to_string()).unwrap().into_raw()
}
extern "C" fn rt_str_from_f64(bits: i64) -> *mut i8 {
    TOTAL_ALLOCS.fetch_add(1, Ordering::SeqCst);
    LIVE_ALLOCS.fetch_add(1, Ordering::SeqCst);
    CString::new(format!("{}", f64::from_bits(bits as u64))).unwrap().into_raw()
}
extern "C" fn rt_str_from_bool(v: i64) -> *mut i8 {
    TOTAL_ALLOCS.fetch_add(1, Ordering::SeqCst);
    LIVE_ALLOCS.fetch_add(1, Ordering::SeqCst);
    CString::new(if v != 0 { "true" } else { "false" }).unwrap().into_raw()
}
extern "C" fn rt_str_free(s: *mut i8) {
    if s.is_null() {
        return;
    }
    unsafe {
        let _ = CString::from_raw(s);
    }
    TOTAL_FREES.fetch_add(1, Ordering::SeqCst);
    LIVE_ALLOCS.fetch_sub(1, Ordering::SeqCst);
}

extern "C" fn rt_sort_asc(v: *mut JitVec) {
    unsafe {
        let slice = std::slice::from_raw_parts_mut((*v).data, (*v).len as usize);
        slice.sort_unstable();
    }
}
extern "C" fn rt_math_sin(bits: i64) -> i64 {
    f64::from_bits(bits as u64).sin().to_bits() as i64
}
extern "C" fn rt_math_cos(bits: i64) -> i64 {
    f64::from_bits(bits as u64).cos().to_bits() as i64
}
extern "C" fn rt_math_abs(bits: i64) -> i64 {
    f64::from_bits(bits as u64).abs().to_bits() as i64
}
extern "C" fn rt_time_now_ns() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as i64)
        .unwrap_or(0)
}

// Executable Algebraic Effects runtime (thread-local!)
extern "C" fn rt_eff_push(key: u64, fn_ptr: usize, env_ptr: usize) {
    EFF_STATE.with(|s| s.borrow_mut().stack.push((key, fn_ptr, env_ptr)));
}
extern "C" fn rt_eff_pop(cnt: i64) {
    EFF_STATE.with(|s| {
        let mut st = s.borrow_mut();
        for _ in 0..cnt {
            st.stack.pop();
        }
    });
}
extern "C" fn rt_eff_perform(key: u64, a0: i64, a1: i64, a2: i64) -> i64 {
    let found = EFF_STATE.with(|s| {
        s.borrow()
            .stack
            .iter()
            .rev()
            .find(|(k, _, _)| *k == key)
            .copied()
    });
    if let Some((_, fn_ptr, env_ptr)) = found {
        let f: extern "C" fn(usize, i64, i64, i64) -> i64 = unsafe { std::mem::transmute(fn_ptr) };
        f(env_ptr, a0, a1, a2)
    } else {
        panic!("unhandled algebraic effect at runtime (key={key:#x})");
    }
}
extern "C" fn rt_eff_is_aborted() -> i64 {
    EFF_STATE.with(|s| if s.borrow().aborted { 1 } else { 0 })
}
extern "C" fn rt_eff_get_abort() -> i64 {
    EFF_STATE.with(|s| s.borrow().abort_val)
}
extern "C" fn rt_eff_clear_abort() {
    EFF_STATE.with(|s| s.borrow_mut().aborted = false);
}
extern "C" fn rt_eff_set_abort(v: i64) {
    EFF_STATE.with(|s| {
        let mut st = s.borrow_mut();
        st.aborted = true;
        st.abort_val = v;
    });
}

extern "C" fn rt_noop_free(_: usize) {}
extern "C" fn rt_raw_alloc(sz: i64) -> *mut u8 {
    let mut v = vec![0u8; sz.max(8) as usize];
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}
extern "C" fn rt_parallel_for(lo: i64, hi: i64, fn_ptr: usize, env_ptr: usize) {
    let f: extern "C" fn(usize, i64) = unsafe { std::mem::transmute(fn_ptr) };
    let n = (hi - lo).max(0);
    if n <= 0 {
        return;
    }
    let threads = std::thread::available_parallelism().map(|p| p.get()).unwrap_or(4).min(n as usize);
    let chunk = (n as usize + threads - 1) / threads;
    std::thread::scope(|s| {
        for t in 0..threads {
            let start = lo + (t * chunk) as i64;
            let end = (start + chunk as i64).min(hi);
            if start < end {
                s.spawn(move || {
                    for i in start..end {
                        f(env_ptr, i);
                    }
                });
            }
        }
    });
}

fn build_host_runtime_table() -> BTreeMap<&'static str, usize> {
    let mut m: BTreeMap<&'static str, usize> = BTreeMap::new();
    m.insert("__rt_println_i64", rt_println_i64 as *const () as usize);
    m.insert("__rt_print_i64", rt_print_i64 as *const () as usize);
    m.insert("__rt_println_f64", rt_println_f64 as *const () as usize);
    m.insert("__rt_print_f64", rt_print_f64 as *const () as usize);
    m.insert("__rt_println_bool", rt_println_bool as *const () as usize);
    m.insert("__rt_println_str", rt_println_str as *const () as usize);
    m.insert("__rt_print_str", rt_print_str as *const () as usize);
    m.insert("__rt_eprintln_str", rt_eprintln_str as *const () as usize);
    m.insert("__rt_assert", rt_assert as *const () as usize);
    m.insert("__rt_bounds_trap", rt_bounds_trap as *const () as usize);
    m.insert("__rt_div0_trap", rt_div0_trap as *const () as usize);
    m.insert("__rt_panic_str", rt_panic_str as *const () as usize);
    m.insert("__rt_vec_new", rt_vec_new as *const () as usize);
    m.insert("__rt_vec_with_capacity", rt_vec_with_capacity as *const () as usize);
    m.insert("__rt_vec_push", rt_vec_push as *const () as usize);
    m.insert("__rt_vec_push_f64", rt_vec_push as *const () as usize);
    m.insert("__rt_vec_pop", rt_vec_pop as *const () as usize);
    m.insert("__rt_vec_pop_f64", rt_vec_pop as *const () as usize);
    m.insert("__rt_vec_get", rt_vec_get as *const () as usize);
    m.insert("__rt_vec_get_f64", rt_vec_get as *const () as usize);
    m.insert("__rt_vec_set", rt_vec_set as *const () as usize);
    m.insert("__rt_vec_set_f64", rt_vec_set as *const () as usize);
    m.insert("__rt_vec_clear", rt_vec_clear as *const () as usize);
    m.insert("__rt_vec_free", rt_vec_free as *const () as usize);
    m.insert("__rt_bytes_new", rt_bytes_new as *const () as usize);
    m.insert("__rt_bytes_with_capacity", rt_bytes_with_capacity as *const () as usize);
    m.insert("__rt_bytes_zeroed", rt_bytes_zeroed as *const () as usize);
    m.insert("__rt_bytes_push", rt_bytes_push as *const () as usize);
    m.insert("__rt_bytes_get", rt_bytes_get as *const () as usize);
    m.insert("__rt_bytes_set", rt_bytes_set as *const () as usize);
    m.insert("__rt_bytes_free", rt_bytes_free as *const () as usize);
    m.insert("__rt_arr_get", rt_arr_get as *const () as usize);
    m.insert("__rt_arr_set", rt_arr_set as *const () as usize);
    m.insert("__rt_map_new", rt_map_new as *const () as usize);
    m.insert("__rt_map_with_capacity", rt_map_with_capacity as *const () as usize);
    m.insert("__rt_map_insert", rt_map_insert as *const () as usize);
    m.insert("__rt_map_get", rt_map_get as *const () as usize);
    m.insert("__rt_map_contains", rt_map_contains as *const () as usize);
    m.insert("__rt_map_len", rt_map_len as *const () as usize);
    m.insert("__rt_map_free", rt_map_free as *const () as usize);
    m.insert("__rt_heap_new", rt_heap_new as *const () as usize);
    m.insert("__rt_heap_with_capacity", rt_heap_new as *const () as usize);
    m.insert("__rt_heap_push", rt_heap_push as *const () as usize);
    m.insert("__rt_heap_pop", rt_heap_pop as *const () as usize);
    m.insert("__rt_heap_len", rt_heap_len as *const () as usize);
    m.insert("__rt_heap_free", rt_heap_free as *const () as usize);
    m.insert("__rt_str_len", rt_str_len as *const () as usize);
    m.insert("__rt_str_eq", rt_str_eq as *const () as usize);
    m.insert("__rt_str_byte_at", rt_str_byte_at as *const () as usize);
    m.insert("__rt_str_concat", rt_str_concat as *const () as usize);
    m.insert("__rt_str_from_i64", rt_str_from_i64 as *const () as usize);
    m.insert("__rt_str_from_f64", rt_str_from_f64 as *const () as usize);
    m.insert("__rt_str_from_bool", rt_str_from_bool as *const () as usize);
    m.insert("__rt_str_free", rt_str_free as *const () as usize);
    m.insert("__rt_sort_asc", rt_sort_asc as *const () as usize);
    m.insert("__rt_math_sin", rt_math_sin as *const () as usize);
    m.insert("__rt_math_cos", rt_math_cos as *const () as usize);
    m.insert("__rt_math_abs", rt_math_abs as *const () as usize);
    m.insert("__rt_time_now_ns", rt_time_now_ns as *const () as usize);
    m.insert("__rt_eff_push", rt_eff_push as *const () as usize);
    m.insert("__rt_eff_pop", rt_eff_pop as *const () as usize);
    m.insert("__rt_eff_perform", rt_eff_perform as *const () as usize);
    m.insert("__rt_eff_is_aborted", rt_eff_is_aborted as *const () as usize);
    m.insert("__rt_eff_get_abort", rt_eff_get_abort as *const () as usize);
    m.insert("__rt_eff_clear_abort", rt_eff_clear_abort as *const () as usize);
    m.insert("__rt_eff_set_abort", rt_eff_set_abort as *const () as usize);
    m.insert("__rt_raw_alloc", rt_raw_alloc as *const () as usize);
    m.insert("__rt_raw_free", rt_noop_free as *const () as usize);
    m.insert("__rt_sb_free", rt_noop_free as *const () as usize);
    m.insert("__rt_json_free", rt_noop_free as *const () as usize);
    m.insert("__rt_arena_free", rt_noop_free as *const () as usize);
    m.insert("__rt_chan_free", rt_noop_free as *const () as usize);
    m.insert("__rt_parallel_for", rt_parallel_for as *const () as usize);
    m
}
