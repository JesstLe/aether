use std::collections::BTreeMap;

use crate::codegen::CompiledX64;
use crate::enc::RelocKind;

const BASE_VADDR: u64 = 0x0040_0000;
const PAGE: u64 = 0x1000;

fn align_up(v: u64, a: u64) -> u64 {
    (v + a - 1) & !(a - 1)
}

/// Emits a 100% standalone Linux x86_64 ELF64 binary (direct syscalls, ZERO libc, ZERO linker!).
pub fn emit_elf64(compiled: &CompiledX64) -> Result<Vec<u8>, String> {
    let mut text = compiled.asm.code.clone();
    if text.is_empty() {
        text.push(0xC3);
    }

    let text_off: u64 = PAGE;
    let text_vaddr = BASE_VADDR + text_off;

    let mut rodata = Vec::new();
    let mut str_vaddrs = Vec::new();
    for s in &compiled.strings {
        str_vaddrs.push(rodata.len() as u64);
        rodata.extend_from_slice(s.as_bytes());
        rodata.push(0);
    }
    let rodata_off = align_up(text_off + text.len() as u64, PAGE);
    let rodata_vaddr = BASE_VADDR + rodata_off;
    for v in &mut str_vaddrs {
        *v += rodata_vaddr;
    }

    let mut data = Vec::new();
    let mut global_vaddrs = BTreeMap::new();
    for g in &compiled.globals {
        global_vaddrs.insert(g.name.clone(), data.len() as u64);
        let bits = if g.ty == aether_ssa::SsaTy::F64 {
            g.init_f64.to_bits()
        } else {
            g.init_i64 as u64
        };
        data.extend_from_slice(&bits.to_le_bytes());
    }
    let mut data_sym_vaddrs = BTreeMap::new();
    for (name, sz) in &compiled.data_syms {
        while data.len() % 8 != 0 {
            data.push(0);
        }
        data_sym_vaddrs.insert(name.clone(), data.len() as u64);
        data.resize(data.len() + *sz, 0);
    }
    if data.is_empty() {
        data.resize(16, 0);
    }
    let data_off = align_up(rodata_off + rodata.len().max(1) as u64, PAGE);
    let data_vaddr = BASE_VADDR + data_off;
    for v in global_vaddrs.values_mut() {
        *v += data_vaddr;
    }
    for v in data_sym_vaddrs.values_mut() {
        *v += data_vaddr;
    }

    for rel in &compiled.asm.relocs {
        let next_rip = text_vaddr + rel.offset as u64 + 4;
        let target: u64 = match &rel.kind {
            RelocKind::CallRel32(n) | RelocKind::FnAddrRel32(n) => {
                let &off = compiled
                    .fn_offsets
                    .get(n)
                    .ok_or_else(|| format!("ELF64 link error: undefined symbol `{n}`"))?;
                text_vaddr + off as u64
            }
            RelocKind::StringRel32(sid) => *str_vaddrs
                .get(*sid as usize)
                .ok_or_else(|| format!("ELF64 link error: bad string id {sid}"))?,
            RelocKind::GlobalRel32(n) => *global_vaddrs
                .get(n)
                .ok_or_else(|| format!("ELF64 link error: undefined global `{n}`"))?,
            RelocKind::DataSymRel32(n) => *data_sym_vaddrs
                .get(n)
                .ok_or_else(|| format!("ELF64 link error: undefined data sym `{n}`"))?,
            RelocKind::IatCallRel32(imp) => {
                return Err(format!("ELF64 cannot resolve Win32 import `{imp}`"));
            }
        };
        let disp = (target as i64 - next_rip as i64) as i32;
        text[rel.offset..rel.offset + 4].copy_from_slice(&disp.to_le_bytes());
    }

    let entry_vaddr = text_vaddr + *compiled.fn_offsets.get("_start").unwrap_or(&0) as u64;
    let total_size = (data_off + data.len() as u64) as usize;
    let mut out = vec![0u8; total_size];

    // ELF64 Header (64 bytes)
    out[0..4].copy_from_slice(b"\x7FELF");
    out[4] = 2; // 64-bit
    out[5] = 1; // Little-endian
    out[6] = 1; // ELF version
    out[16..18].copy_from_slice(&2u16.to_le_bytes()); // ET_EXEC
    out[18..20].copy_from_slice(&62u16.to_le_bytes()); // EM_X86_64
    out[20..24].copy_from_slice(&1u32.to_le_bytes());
    out[24..32].copy_from_slice(&entry_vaddr.to_le_bytes());
    out[32..40].copy_from_slice(&64u64.to_le_bytes()); // e_phoff
    out[52..54].copy_from_slice(&64u16.to_le_bytes()); // e_ehsize
    out[54..56].copy_from_slice(&56u16.to_le_bytes()); // e_phentsize
    out[56..58].copy_from_slice(&2u16.to_le_bytes()); // e_phnum = 2 (RX text+rodata, RW data)

    // Program Header 0: PT_LOAD RX (header + text + rodata)
    write_phdr(
        &mut out[64..120],
        5, // PF_R | PF_X
        0,
        BASE_VADDR,
        rodata_off + rodata.len().max(1) as u64,
    );
    // Program Header 1: PT_LOAD RW (data)
    write_phdr(
        &mut out[120..176],
        6, // PF_R | PF_W
        data_off,
        data_vaddr,
        data.len() as u64,
    );

    out[text_off as usize..text_off as usize + text.len()].copy_from_slice(&text);
    out[rodata_off as usize..rodata_off as usize + rodata.len()].copy_from_slice(&rodata);
    out[data_off as usize..data_off as usize + data.len()].copy_from_slice(&data);

    Ok(out)
}

fn write_phdr(buf: &mut [u8], flags: u32, offset: u64, vaddr: u64, size: u64) {
    buf[0..4].copy_from_slice(&1u32.to_le_bytes()); // PT_LOAD
    buf[4..8].copy_from_slice(&flags.to_le_bytes());
    buf[8..16].copy_from_slice(&offset.to_le_bytes());
    buf[16..24].copy_from_slice(&vaddr.to_le_bytes());
    buf[24..32].copy_from_slice(&vaddr.to_le_bytes());
    buf[32..40].copy_from_slice(&size.to_le_bytes());
    buf[40..48].copy_from_slice(&size.to_le_bytes());
    buf[48..56].copy_from_slice(&PAGE.to_le_bytes());
}
