use std::collections::BTreeMap;

use crate::codegen::CompiledX64;
use crate::enc::RelocKind;

const FILE_ALIGN: u32 = 0x200;
const SECT_ALIGN: u32 = 0x1000;
const IMAGE_BASE: u64 = 0x0000_0001_4000_0000;

fn align_up(v: u32, a: u32) -> u32 {
    (v + a - 1) & !(a - 1)
}

/// Emits a 100% standalone, valid Windows x86_64 PE32+ (`.exe`) executable directly from x86_64 machine code!
/// ZERO external linker, ZERO MSVC, ZERO Clang, ZERO libc — imports ONLY `kernel32.dll`!
pub fn emit_pe64(compiled: &CompiledX64) -> Result<Vec<u8>, String> {
    let imports = [
        "ExitProcess",
        "GetStdHandle",
        "WriteFile",
        "ReadFile",
        "CreateFileA",
        "GetFileSizeEx",
        "CloseHandle",
        "GetCommandLineA",
        "GetProcessHeap",
        "HeapAlloc",
        "HeapReAlloc",
        "HeapFree",
        "QueryPerformanceCounter",
        "QueryPerformanceFrequency",
    ];

    let mut text = compiled.asm.code.clone();
    if text.is_empty() {
        text.push(0xC3);
    }

    // Section layout:
    //   Headers: 0x000..0x200 (SizeOfHeaders = 0x200)
    //   .text  : RVA 0x1000
    //   .rdata : RVA align_up(0x1000 + text.len(), 0x1000) — holds strings + Import Directory + IAT
    //   .data  : RVA align_up(rdata_rva + rdata.len(), 0x1000) — holds mutable globals & effect stack
    let text_rva: u32 = SECT_ALIGN;
    let text_vsize: u32 = text.len() as u32;
    let text_raw_size: u32 = align_up(text_vsize, FILE_ALIGN);

    let rdata_rva: u32 = align_up(text_rva + text_vsize, SECT_ALIGN);

    // Build .rdata:
    //   [0..]: NUL-terminated string literals
    //   [import_dir_off..]: IMAGE_IMPORT_DESCRIPTOR (2 * 20 = 40 bytes)
    //   [ilt_off..]: Import Lookup Table ((N+1) * 8 bytes)
    //   [iat_off..]: Import Address Table ((N+1) * 8 bytes)
    //   [dll_name_off..]: "KERNEL32.dll\0"
    //   [hints_off..]: Hint/Name entries (2-byte hint + ASCII name + NUL, aligned to 2)
    let mut rdata: Vec<u8> = Vec::new();
    let mut str_rvas: Vec<u32> = Vec::with_capacity(compiled.strings.len());
    for s in &compiled.strings {
        str_rvas.push(rdata_rva + rdata.len() as u32);
        rdata.extend_from_slice(s.as_bytes());
        rdata.push(0);
    }
    // Align to 8 bytes
    while rdata.len() % 8 != 0 {
        rdata.push(0);
    }

    let import_dir_off = rdata.len() as u32;
    let import_dir_rva = rdata_rva + import_dir_off;
    rdata.resize(rdata.len() + 40, 0); // 1 descriptor + 1 null terminator

    let ilt_off = rdata.len() as u32;
    let ilt_rva = rdata_rva + ilt_off;
    let table_bytes = (imports.len() + 1) * 8;
    rdata.resize(rdata.len() + table_bytes, 0);

    let iat_off = rdata.len() as u32;
    let iat_rva = rdata_rva + iat_off;
    rdata.resize(rdata.len() + table_bytes, 0);

    let dll_name_rva = rdata_rva + rdata.len() as u32;
    rdata.extend_from_slice(b"KERNEL32.dll\0");
    if rdata.len() % 2 != 0 {
        rdata.push(0);
    }

    let mut iat_slot_rvas: BTreeMap<String, u32> = BTreeMap::new();
    for (idx, imp) in imports.iter().enumerate() {
        if rdata.len() % 2 != 0 {
            rdata.push(0);
        }
        let hn_rva = rdata_rva + rdata.len() as u32;
        rdata.extend_from_slice(&0u16.to_le_bytes()); // Hint = 0
        rdata.extend_from_slice(imp.as_bytes());
        rdata.push(0);

        let entry_val = (hn_rva as u64).to_le_bytes();
        let ilt_pos = ilt_off as usize + idx * 8;
        let iat_pos = iat_off as usize + idx * 8;
        rdata[ilt_pos..ilt_pos + 8].copy_from_slice(&entry_val);
        rdata[iat_pos..iat_pos + 8].copy_from_slice(&entry_val);
        iat_slot_rvas.insert((*imp).to_string(), iat_rva + (idx as u32) * 8);
    }

    // Fill IMAGE_IMPORT_DESCRIPTOR (20 bytes):
    //   0: OriginalFirstThunk (ILT RVA)
    //   4: TimeDateStamp = 0
    //   8: ForwarderChain = 0
    //  12: Name (dll_name_rva)
    //  16: FirstThunk (IAT RVA)
    let id_pos = import_dir_off as usize;
    rdata[id_pos..id_pos + 4].copy_from_slice(&ilt_rva.to_le_bytes());
    rdata[id_pos + 12..id_pos + 16].copy_from_slice(&dll_name_rva.to_le_bytes());
    rdata[id_pos + 16..id_pos + 20].copy_from_slice(&iat_rva.to_le_bytes());

    let rdata_vsize = rdata.len() as u32;
    let rdata_raw_size = align_up(rdata_vsize, FILE_ALIGN);

    // Build .data section (globals + internal data symbols like effect stack)
    let data_rva = align_up(rdata_rva + rdata_vsize, SECT_ALIGN);
    let mut data: Vec<u8> = Vec::new();
    let mut global_rvas: BTreeMap<String, u32> = BTreeMap::new();
    for g in &compiled.globals {
        global_rvas.insert(g.name.clone(), data_rva + data.len() as u32);
        let init_bits: u64 = if g.ty == aether_ssa::SsaTy::F64 {
            g.init_f64.to_bits()
        } else {
            g.init_i64 as u64
        };
        data.extend_from_slice(&init_bits.to_le_bytes());
    }
    let mut data_sym_rvas: BTreeMap<String, u32> = BTreeMap::new();
    for (name, sz) in &compiled.data_syms {
        while data.len() % 8 != 0 {
            data.push(0);
        }
        data_sym_rvas.insert(name.clone(), data_rva + data.len() as u32);
        data.resize(data.len() + *sz, 0);
    }
    if data.is_empty() {
        data.resize(16, 0);
    }
    let data_vsize = data.len() as u32;
    let data_raw_size = align_up(data_vsize, FILE_ALIGN);

    // Patch all relocations in `.text`!
    for rel in &compiled.asm.relocs {
        let next_rip_rva = text_rva + (rel.offset as u32) + 4;
        let target_rva: u32 = match &rel.kind {
            RelocKind::CallRel32(name) | RelocKind::FnAddrRel32(name) => {
                let &off = compiled
                    .fn_offsets
                    .get(name)
                    .ok_or_else(|| format!("PE64 link error: undefined symbol `{name}`"))?;
                text_rva + off as u32
            }
            RelocKind::IatCallRel32(imp) => *iat_slot_rvas
                .get(imp)
                .ok_or_else(|| format!("PE64 link error: unknown import `{imp}`"))?,
            RelocKind::StringRel32(sid) => *str_rvas
                .get(*sid as usize)
                .ok_or_else(|| format!("PE64 link error: invalid string id {sid}"))?,
            RelocKind::GlobalRel32(name) => *global_rvas
                .get(name)
                .ok_or_else(|| format!("PE64 link error: undefined global `{name}`"))?,
            RelocKind::DataSymRel32(name) => *data_sym_rvas
                .get(name)
                .ok_or_else(|| format!("PE64 link error: undefined data sym `{name}`"))?,
        };
        let disp = (target_rva as i64 - next_rip_rva as i64) as i32;
        text[rel.offset..rel.offset + 4].copy_from_slice(&disp.to_le_bytes());
    }

    let size_of_headers: u32 = FILE_ALIGN; // 0x200
    let text_raw_ptr = size_of_headers;
    let rdata_raw_ptr = text_raw_ptr + text_raw_size;
    let data_raw_ptr = rdata_raw_ptr + rdata_raw_size;
    let size_of_image = align_up(data_rva + data_vsize, SECT_ALIGN);
    let entry_rva = text_rva + *compiled.fn_offsets.get("_start").unwrap_or(&0) as u32;

    // Assemble complete PE32+ file!
    let total_file_size = (data_raw_ptr + data_raw_size) as usize;
    let mut out = vec![0u8; total_file_size];

    // 1. DOS Header (64 bytes, e_lfanew = 0x80)
    out[0] = b'M';
    out[1] = b'Z';
    out[0x3C..0x40].copy_from_slice(&0x80u32.to_le_bytes());

    // 2. PE Signature + COFF File Header (at 0x80)
    let pe = 0x80usize;
    out[pe..pe + 4].copy_from_slice(b"PE\0\0");
    let coff = pe + 4;
    out[coff..coff + 2].copy_from_slice(&0x8664u16.to_le_bytes()); // Machine: AMD64
    out[coff + 2..coff + 4].copy_from_slice(&3u16.to_le_bytes()); // NumberOfSections = 3
    out[coff + 16..coff + 18].copy_from_slice(&240u16.to_le_bytes()); // SizeOfOptionalHeader = 240
    // Characteristics: EXECUTABLE_IMAGE (0x0002) | LARGE_ADDRESS_AWARE (0x0020) | RELOCS_STRIPPED (0x0001)
    out[coff + 18..coff + 20].copy_from_slice(&0x0023u16.to_le_bytes());

    // 3. Optional Header PE32+ (240 bytes at coff + 20)
    let opt = coff + 20;
    out[opt..opt + 2].copy_from_slice(&0x020Bu16.to_le_bytes()); // Magic: PE32+
    out[opt + 2] = 1; // MajorLinkerVersion
    out[opt + 4..opt + 8].copy_from_slice(&text_raw_size.to_le_bytes()); // SizeOfCode
    out[opt + 8..opt + 12].copy_from_slice(&(rdata_raw_size + data_raw_size).to_le_bytes());
    out[opt + 16..opt + 20].copy_from_slice(&entry_rva.to_le_bytes()); // AddressOfEntryPoint
    out[opt + 20..opt + 24].copy_from_slice(&text_rva.to_le_bytes()); // BaseOfCode
    out[opt + 24..opt + 32].copy_from_slice(&IMAGE_BASE.to_le_bytes()); // ImageBase
    out[opt + 32..opt + 36].copy_from_slice(&SECT_ALIGN.to_le_bytes()); // SectionAlignment
    out[opt + 36..opt + 40].copy_from_slice(&FILE_ALIGN.to_le_bytes()); // FileAlignment
    out[opt + 40..opt + 42].copy_from_slice(&6u16.to_le_bytes()); // MajorOperatingSystemVersion
    out[opt + 48..opt + 50].copy_from_slice(&6u16.to_le_bytes()); // MajorSubsystemVersion
    out[opt + 56..opt + 60].copy_from_slice(&size_of_image.to_le_bytes()); // SizeOfImage
    out[opt + 60..opt + 64].copy_from_slice(&size_of_headers.to_le_bytes()); // SizeOfHeaders
    out[opt + 68..opt + 70].copy_from_slice(&3u16.to_le_bytes()); // Subsystem: CONSOLE
    // DllCharacteristics: NX_COMPAT (0x0100) | TERMINAL_SERVER_AWARE (0x8000) (no DYNAMIC_BASE since RELOCS_STRIPPED)
    out[opt + 70..opt + 72].copy_from_slice(&0x8100u16.to_le_bytes());
    out[opt + 72..opt + 80].copy_from_slice(&(1u64 << 20).to_le_bytes()); // SizeOfStackReserve (1 MiB)
    out[opt + 80..opt + 88].copy_from_slice(&(64u64 << 10).to_le_bytes()); // SizeOfStackCommit
    out[opt + 88..opt + 96].copy_from_slice(&(1u64 << 20).to_le_bytes()); // SizeOfHeapReserve
    out[opt + 96..opt + 104].copy_from_slice(&(64u64 << 10).to_le_bytes()); // SizeOfHeapCommit
    out[opt + 108..opt + 112].copy_from_slice(&16u32.to_le_bytes()); // NumberOfRvaAndSizes = 16

    // Data Directories (starting at opt + 112):
    //   [1] Import Directory (opt + 112 + 8)
    //   [12] IAT (opt + 112 + 12*8)
    let dd = opt + 112;
    out[dd + 8..dd + 12].copy_from_slice(&import_dir_rva.to_le_bytes());
    out[dd + 12..dd + 16].copy_from_slice(&40u32.to_le_bytes());
    out[dd + 12 * 8..dd + 12 * 8 + 4].copy_from_slice(&iat_rva.to_le_bytes());
    out[dd + 12 * 8 + 4..dd + 12 * 8 + 8].copy_from_slice(&(table_bytes as u32).to_le_bytes());

    // 4. Section Headers (3 * 40 = 120 bytes starting at opt + 240 = 0x188; ends at 0x200!)
    let sh = opt + 240;
    write_sect_hdr(
        &mut out[sh..sh + 40],
        b".text\0\0\0",
        text_vsize,
        text_rva,
        text_raw_size,
        text_raw_ptr,
        0x6000_0020, // CODE | EXECUTE | READ
    );
    write_sect_hdr(
        &mut out[sh + 40..sh + 80],
        b".rdata\0\0",
        rdata_vsize,
        rdata_rva,
        rdata_raw_size,
        rdata_raw_ptr,
        0x4000_0040, // INITIALIZED_DATA | READ
    );
    write_sect_hdr(
        &mut out[sh + 80..sh + 120],
        b".data\0\0\0",
        data_vsize,
        data_rva,
        data_raw_size,
        data_raw_ptr,
        0xC000_0040, // INITIALIZED_DATA | READ | WRITE
    );

    // 5. Copy section payloads
    out[text_raw_ptr as usize..text_raw_ptr as usize + text.len()].copy_from_slice(&text);
    out[rdata_raw_ptr as usize..rdata_raw_ptr as usize + rdata.len()].copy_from_slice(&rdata);
    out[data_raw_ptr as usize..data_raw_ptr as usize + data.len()].copy_from_slice(&data);

    Ok(out)
}

fn write_sect_hdr(
    buf: &mut [u8],
    name: &[u8; 8],
    vsize: u32,
    rva: u32,
    raw_size: u32,
    raw_ptr: u32,
    chars: u32,
) {
    buf[0..8].copy_from_slice(name);
    buf[8..12].copy_from_slice(&vsize.to_le_bytes());
    buf[12..16].copy_from_slice(&rva.to_le_bytes());
    buf[16..20].copy_from_slice(&raw_size.to_le_bytes());
    buf[20..24].copy_from_slice(&raw_ptr.to_le_bytes());
    buf[36..40].copy_from_slice(&chars.to_le_bytes());
}
