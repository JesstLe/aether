/// Direct x86_64 binary machine-code assembler (Intel SDM compliant).
/// Zero external assembler, zero LLVM, zero C dependencies.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Reg {
    Rax = 0,
    Rcx = 1,
    Rdx = 2,
    Rbx = 3,
    Rsp = 4,
    Rbp = 5,
    Rsi = 6,
    Rdi = 7,
    R8 = 8,
    R9 = 9,
    R10 = 10,
    R11 = 11,
    R12 = 12,
    R13 = 13,
    R14 = 14,
    R15 = 15,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Xmm {
    Xmm0 = 0,
    Xmm1 = 1,
    Xmm2 = 2,
    Xmm3 = 3,
    Xmm4 = 4,
    Xmm5 = 5,
    Xmm6 = 6,
    Xmm7 = 7,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Cond {
    E = 0x4,  // ==
    Ne = 0x5, // !=
    L = 0xC,  // < (signed)
    Ge = 0xD, // >= (signed)
    Le = 0xE, // <= (signed)
    G = 0xF,  // > (signed)
    B = 0x2,  // < (unsigned / float)
    Ae = 0x3, // >= (unsigned / float)
    Be = 0x6, // <= (unsigned / float)
    A = 0x7,  // > (unsigned / float)
}

#[derive(Debug, Clone)]
pub enum RelocKind {
    /// PC-relative 32-bit call/jmp target to a function name
    CallRel32(String),
    /// PC-relative 32-bit call to an IAT slot (PE64 import name)
    IatCallRel32(String),
    /// PC-relative 32-bit LEA to string index in `.rdata`
    StringRel32(u32),
    /// PC-relative 32-bit LEA to global variable in `.data`
    GlobalRel32(String),
    /// PC-relative 32-bit LEA to a function's address (for fn pointers / closures / handlers)
    FnAddrRel32(String),
    /// PC-relative 32-bit LEA to internal `.data` scratch symbol (e.g. effect stack)
    DataSymRel32(String),
}

#[derive(Debug, Clone)]
pub struct Reloc {
    pub offset: usize, // offset of the 4-byte disp32 to patch
    pub kind: RelocKind,
}

#[derive(Debug, Default, Clone)]
pub struct Asm {
    pub code: Vec<u8>,
    pub relocs: Vec<Reloc>,
    pub labels: Vec<(String, usize)>,
}

impl Asm {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn pos(&self) -> usize {
        self.code.len()
    }

    pub fn emit(&mut self, b: u8) {
        self.code.push(b);
    }

    pub fn emit_bytes(&mut self, bs: &[u8]) {
        self.code.extend_from_slice(bs);
    }

    pub fn emit_u32(&mut self, v: u32) {
        self.code.extend_from_slice(&v.to_le_bytes());
    }

    pub fn emit_i32(&mut self, v: i32) {
        self.code.extend_from_slice(&v.to_le_bytes());
    }

    pub fn emit_u64(&mut self, v: u64) {
        self.code.extend_from_slice(&v.to_le_bytes());
    }

    pub fn patch_i32(&mut self, at: usize, v: i32) {
        self.code[at..at + 4].copy_from_slice(&v.to_le_bytes());
    }

    #[inline]
    fn rex(&mut self, w: bool, r: u8, x: u8, b: u8) {
        let val = 0x40
            | if w { 0x08 } else { 0 }
            | if r >= 8 { 0x04 } else { 0 }
            | if x >= 8 { 0x02 } else { 0 }
            | if b >= 8 { 0x01 } else { 0 };
        if val != 0x40 {
            self.emit(val);
        }
    }

    #[inline]
    fn rex_w(&mut self, r: Reg, b: Reg) {
        self.rex(true, r as u8, 0, b as u8);
    }

    #[inline]
    fn modrm(md: u8, reg: u8, rm: u8) -> u8 {
        ((md & 3) << 6) | ((reg & 7) << 3) | (rm & 7)
    }

    pub fn push(&mut self, r: Reg) {
        let rv = r as u8;
        if rv >= 8 {
            self.emit(0x41);
        }
        self.emit(0x50 + (rv & 7));
    }

    pub fn pop(&mut self, r: Reg) {
        let rv = r as u8;
        if rv >= 8 {
            self.emit(0x41);
        }
        self.emit(0x58 + (rv & 7));
    }

    pub fn ret(&mut self) {
        self.emit(0xC3);
    }

    pub fn nop(&mut self) {
        self.emit(0x90);
    }

    pub fn syscall(&mut self) {
        self.emit_bytes(&[0x0F, 0x05]);
    }

    pub fn ud2(&mut self) {
        self.emit_bytes(&[0x0F, 0x0B]);
    }

    /// `mov dst, src`
    pub fn mov_rr(&mut self, dst: Reg, src: Reg) {
        if dst == src {
            return;
        }
        self.rex_w(src, dst);
        self.emit(0x89);
        self.emit(Self::modrm(3, src as u8, dst as u8));
    }

    /// `mov dst, imm64`
    pub fn mov_ri64(&mut self, dst: Reg, imm: i64) {
        if imm == 0 {
            // `xor r32, r32` (2-3 bytes, zero-extends to 64-bit!)
            self.rex(false, dst as u8, 0, dst as u8);
            self.emit(0x31);
            self.emit(Self::modrm(3, dst as u8, dst as u8));
            return;
        }
        if imm >= 0 && imm <= u32::MAX as i64 {
            // `mov r32, imm32` (zero-extends to 64-bit)
            self.rex(false, 0, 0, dst as u8);
            self.emit(0xB8 + (dst as u8 & 7));
            self.emit_u32(imm as u32);
            return;
        }
        if imm >= i32::MIN as i64 && imm <= i32::MAX as i64 {
            // `mov r64, sign-extended imm32`
            self.rex(true, 0, 0, dst as u8);
            self.emit(0xC7);
            self.emit(Self::modrm(3, 0, dst as u8));
            self.emit_i32(imm as i32);
            return;
        }
        self.rex(true, 0, 0, dst as u8);
        self.emit(0xB8 + (dst as u8 & 7));
        self.emit_u64(imm as u64);
    }

    /// Always emits 10-byte `mov dst, imm64` (used when patching 64-bit absolute JIT pointers!)
    pub fn mov_ri64_abs(&mut self, dst: Reg, imm: u64) -> usize {
        self.rex(true, 0, 0, dst as u8);
        self.emit(0xB8 + (dst as u8 & 7));
        let off = self.pos();
        self.emit_u64(imm);
        off
    }

    /// `mov dst, [base + disp32]` (8 bytes)
    pub fn mov_rm64(&mut self, dst: Reg, base: Reg, disp: i32) {
        self.rex_w(dst, base);
        self.emit(0x8B);
        self.emit_mem_disp(dst as u8, base, disp);
    }

    /// `mov [base + disp32], src` (8 bytes)
    pub fn mov_mr64(&mut self, base: Reg, disp: i32, src: Reg) {
        self.rex_w(src, base);
        self.emit(0x89);
        self.emit_mem_disp(src as u8, base, disp);
    }

    /// `movzx dst, byte [base + disp32]`
    pub fn movzx_rm8(&mut self, dst: Reg, base: Reg, disp: i32) {
        self.rex_w(dst, base);
        self.emit_bytes(&[0x0F, 0xB6]);
        self.emit_mem_disp(dst as u8, base, disp);
    }

    /// `mov byte [base + disp32], src_low8`
    pub fn mov_mr8(&mut self, base: Reg, disp: i32, src: Reg) {
        // Need REX prefix even for SIL/DIL/BPL/SPL!
        let val = 0x40 | if (src as u8) >= 8 { 4 } else { 0 } | if (base as u8) >= 8 { 1 } else { 0 };
        self.emit(val);
        self.emit(0x88);
        self.emit_mem_disp(src as u8, base, disp);
    }

    /// `mov dword [base + disp32], src32`
    pub fn mov_mr32(&mut self, base: Reg, disp: i32, src: Reg) {
        self.rex(false, src as u8, 0, base as u8);
        self.emit(0x89);
        self.emit_mem_disp(src as u8, base, disp);
    }

    /// `mov eax, dword [base + disp32]` (zero-extends to 64-bit)
    pub fn mov_rm32(&mut self, dst: Reg, base: Reg, disp: i32) {
        self.rex(false, dst as u8, 0, base as u8);
        self.emit(0x8B);
        self.emit_mem_disp(dst as u8, base, disp);
    }

    /// `lea dst, [base + disp32]`
    pub fn lea_rm(&mut self, dst: Reg, base: Reg, disp: i32) {
        self.rex_w(dst, base);
        self.emit(0x8D);
        self.emit_mem_disp(dst as u8, base, disp);
    }

    fn emit_mem_disp(&mut self, reg: u8, base: Reg, disp: i32) {
        let b = base as u8;
        let b_low = b & 7;
        if disp == 0 && b_low != 5 {
            self.emit(Self::modrm(0, reg, b_low));
            if b_low == 4 {
                self.emit(0x24); // SIB for RSP/R12
            }
        } else if (-128..=127).contains(&disp) {
            self.emit(Self::modrm(1, reg, b_low));
            if b_low == 4 {
                self.emit(0x24);
            }
            self.emit(disp as i8 as u8);
        } else {
            self.emit(Self::modrm(2, reg, b_low));
            if b_low == 4 {
                self.emit(0x24);
            }
            self.emit_i32(disp);
        }
    }

    /// `lea dst, [rip + rel32]` with relocation
    pub fn lea_rip_reloc(&mut self, dst: Reg, kind: RelocKind) {
        self.rex(true, dst as u8, 0, 0);
        self.emit(0x8D);
        self.emit(Self::modrm(0, dst as u8, 5));
        let off = self.pos();
        self.emit_i32(0);
        self.relocs.push(Reloc { offset: off, kind });
    }

    /// `call [rip + rel32]` (for Win64 PE64 IAT calls!)
    pub fn call_iat(&mut self, import_name: &str) {
        self.emit_bytes(&[0xFF, 0x15]);
        let off = self.pos();
        self.emit_i32(0);
        self.relocs.push(Reloc {
            offset: off,
            kind: RelocKind::IatCallRel32(import_name.to_string()),
        });
    }

    /// `call rel32` to a named function
    pub fn call_fn(&mut self, name: &str) {
        self.emit(0xE8);
        let off = self.pos();
        self.emit_i32(0);
        self.relocs.push(Reloc {
            offset: off,
            kind: RelocKind::CallRel32(name.to_string()),
        });
    }

    /// `jmp rel32` to a named function (for guaranteed tail calls `become`!)
    pub fn jmp_fn(&mut self, name: &str) {
        self.emit(0xE9);
        let off = self.pos();
        self.emit_i32(0);
        self.relocs.push(Reloc {
            offset: off,
            kind: RelocKind::CallRel32(name.to_string()),
        });
    }

    /// `call r64`
    pub fn call_r(&mut self, r: Reg) {
        self.rex(false, 0, 0, r as u8);
        self.emit(0xFF);
        self.emit(Self::modrm(3, 2, r as u8));
    }

    /// Returns patch offset for `jmp rel32`
    pub fn jmp_rel32(&mut self) -> usize {
        self.emit(0xE9);
        let off = self.pos();
        self.emit_i32(0);
        off
    }

    /// Returns patch offset for `jcc rel32`
    pub fn jcc_rel32(&mut self, cc: Cond) -> usize {
        self.emit(0x0F);
        self.emit(0x80 + cc as u8);
        let off = self.pos();
        self.emit_i32(0);
        off
    }

    pub fn patch_rel32(&mut self, patch_at: usize, target: usize) {
        let rel = (target as isize) - ((patch_at + 4) as isize);
        self.patch_i32(patch_at, rel as i32);
    }

    // ALU ops: dst = dst OP src
    pub fn add_rr(&mut self, dst: Reg, src: Reg) {
        self.rex_w(src, dst);
        self.emit(0x01);
        self.emit(Self::modrm(3, src as u8, dst as u8));
    }

    pub fn sub_rr(&mut self, dst: Reg, src: Reg) {
        self.rex_w(src, dst);
        self.emit(0x29);
        self.emit(Self::modrm(3, src as u8, dst as u8));
    }

    pub fn and_rr(&mut self, dst: Reg, src: Reg) {
        self.rex_w(src, dst);
        self.emit(0x21);
        self.emit(Self::modrm(3, src as u8, dst as u8));
    }

    pub fn or_rr(&mut self, dst: Reg, src: Reg) {
        self.rex_w(src, dst);
        self.emit(0x09);
        self.emit(Self::modrm(3, src as u8, dst as u8));
    }

    pub fn xor_rr(&mut self, dst: Reg, src: Reg) {
        self.rex_w(src, dst);
        self.emit(0x31);
        self.emit(Self::modrm(3, src as u8, dst as u8));
    }

    pub fn cmp_rr(&mut self, lhs: Reg, rhs: Reg) {
        self.rex_w(rhs, lhs);
        self.emit(0x39);
        self.emit(Self::modrm(3, rhs as u8, lhs as u8));
    }

    pub fn test_rr(&mut self, lhs: Reg, rhs: Reg) {
        self.rex_w(rhs, lhs);
        self.emit(0x85);
        self.emit(Self::modrm(3, rhs as u8, lhs as u8));
    }

    pub fn add_ri32(&mut self, dst: Reg, imm: i32) {
        self.rex(true, 0, 0, dst as u8);
        if (-128..=127).contains(&imm) {
            self.emit(0x83);
            self.emit(Self::modrm(3, 0, dst as u8));
            self.emit(imm as i8 as u8);
        } else {
            self.emit(0x81);
            self.emit(Self::modrm(3, 0, dst as u8));
            self.emit_i32(imm);
        }
    }

    pub fn sub_ri32(&mut self, dst: Reg, imm: i32) {
        self.rex(true, 0, 0, dst as u8);
        if (-128..=127).contains(&imm) {
            self.emit(0x83);
            self.emit(Self::modrm(3, 5, dst as u8));
            self.emit(imm as i8 as u8);
        } else {
            self.emit(0x81);
            self.emit(Self::modrm(3, 5, dst as u8));
            self.emit_i32(imm);
        }
    }

    pub fn cmp_ri32(&mut self, dst: Reg, imm: i32) {
        self.rex(true, 0, 0, dst as u8);
        if (-128..=127).contains(&imm) {
            self.emit(0x83);
            self.emit(Self::modrm(3, 7, dst as u8));
            self.emit(imm as i8 as u8);
        } else {
            self.emit(0x81);
            self.emit(Self::modrm(3, 7, dst as u8));
            self.emit_i32(imm);
        }
    }

    pub fn imul_rr(&mut self, dst: Reg, src: Reg) {
        self.rex_w(dst, src);
        self.emit_bytes(&[0x0F, 0xAF]);
        self.emit(Self::modrm(3, dst as u8, src as u8));
    }

    pub fn cqo(&mut self) {
        self.emit_bytes(&[0x48, 0x99]);
    }

    pub fn idiv_r(&mut self, divisor: Reg) {
        self.rex(true, 0, 0, divisor as u8);
        self.emit(0xF7);
        self.emit(Self::modrm(3, 7, divisor as u8));
    }

    pub fn div_r(&mut self, divisor: Reg) {
        self.rex(true, 0, 0, divisor as u8);
        self.emit(0xF7);
        self.emit(Self::modrm(3, 6, divisor as u8));
    }

    pub fn neg_r(&mut self, r: Reg) {
        self.rex(true, 0, 0, r as u8);
        self.emit(0xF7);
        self.emit(Self::modrm(3, 3, r as u8));
    }

    pub fn not_r(&mut self, r: Reg) {
        self.rex(true, 0, 0, r as u8);
        self.emit(0xF7);
        self.emit(Self::modrm(3, 2, r as u8));
    }

    pub fn shl_cl(&mut self, r: Reg) {
        self.rex(true, 0, 0, r as u8);
        self.emit(0xD3);
        self.emit(Self::modrm(3, 4, r as u8));
    }

    pub fn sar_cl(&mut self, r: Reg) {
        self.rex(true, 0, 0, r as u8);
        self.emit(0xD3);
        self.emit(Self::modrm(3, 7, r as u8));
    }

    pub fn shl_imm(&mut self, r: Reg, imm: u8) {
        self.rex(true, 0, 0, r as u8);
        self.emit(0xC1);
        self.emit(Self::modrm(3, 4, r as u8));
        self.emit(imm);
    }

    pub fn sar_imm(&mut self, r: Reg, imm: u8) {
        self.rex(true, 0, 0, r as u8);
        self.emit(0xC1);
        self.emit(Self::modrm(3, 7, r as u8));
        self.emit(imm);
    }

    /// Sets `dst` to 1 if `cc` holds, else 0.
    pub fn setcc_r64(&mut self, cc: Cond, dst: Reg) {
        // Need REX for SPL/BPL/SIL/DIL/R8B..R15B
        let val = 0x40 | if (dst as u8) >= 8 { 1 } else { 0 };
        self.emit(val);
        self.emit(0x0F);
        self.emit(0x90 + cc as u8);
        self.emit(Self::modrm(3, 0, dst as u8));
        // movzx dst, dst_low8
        self.rex_w(dst, dst);
        self.emit_bytes(&[0x0F, 0xB6]);
        self.emit(Self::modrm(3, dst as u8, dst as u8));
    }

    // =========================================================================
    // SSE2 Double-Precision (`f64`) Machine Instructions
    // =========================================================================

    /// `movq xmm, r64` (bitwise transfer)
    pub fn movq_xr(&mut self, dst: Xmm, src: Reg) {
        self.emit(0x66);
        self.rex(true, dst as u8, 0, src as u8);
        self.emit_bytes(&[0x0F, 0x6E]);
        self.emit(Self::modrm(3, dst as u8, src as u8));
    }

    /// `movq r64, xmm` (bitwise transfer)
    pub fn movq_rx(&mut self, dst: Reg, src: Xmm) {
        self.emit(0x66);
        self.rex(true, src as u8, 0, dst as u8);
        self.emit_bytes(&[0x0F, 0x7E]);
        self.emit(Self::modrm(3, src as u8, dst as u8));
    }

    pub fn addsd(&mut self, dst: Xmm, src: Xmm) {
        self.emit_bytes(&[0xF2, 0x0F, 0x58, Self::modrm(3, dst as u8, src as u8)]);
    }

    pub fn subsd(&mut self, dst: Xmm, src: Xmm) {
        self.emit_bytes(&[0xF2, 0x0F, 0x5C, Self::modrm(3, dst as u8, src as u8)]);
    }

    pub fn mulsd(&mut self, dst: Xmm, src: Xmm) {
        self.emit_bytes(&[0xF2, 0x0F, 0x59, Self::modrm(3, dst as u8, src as u8)]);
    }

    pub fn divsd(&mut self, dst: Xmm, src: Xmm) {
        self.emit_bytes(&[0xF2, 0x0F, 0x5E, Self::modrm(3, dst as u8, src as u8)]);
    }

    pub fn sqrtsd(&mut self, dst: Xmm, src: Xmm) {
        self.emit_bytes(&[0xF2, 0x0F, 0x51, Self::modrm(3, dst as u8, src as u8)]);
    }

    pub fn ucomisd(&mut self, a: Xmm, b: Xmm) {
        self.emit_bytes(&[0x66, 0x0F, 0x2E, Self::modrm(3, a as u8, b as u8)]);
    }

    /// `cvtsi2sd xmm, r64` (i64 -> f64)
    pub fn cvtsi2sd(&mut self, dst: Xmm, src: Reg) {
        self.emit(0xF2);
        self.rex(true, dst as u8, 0, src as u8);
        self.emit_bytes(&[0x0F, 0x2A]);
        self.emit(Self::modrm(3, dst as u8, src as u8));
    }

    /// `cvttsd2si r64, xmm` (f64 -> i64 truncating)
    pub fn cvttsd2si(&mut self, dst: Reg, src: Xmm) {
        self.emit(0xF2);
        self.rex(true, dst as u8, 0, src as u8);
        self.emit_bytes(&[0x0F, 0x2C]);
        self.emit(Self::modrm(3, dst as u8, src as u8));
    }
}
