# Aether Self-Optimization Flywheel Ledger

Every generation below is verified end-to-end by [`tools/flywheel.ae`](../../tools/flywheel.ae) (100% pure Aether), [`tests/audit_25.ps1`](../../tests/audit_25.ps1) (**25/25 PASS**), and [`bench/run_bench.ps1`](../../bench/run_bench.ps1) (1 warmup + 5 cyclic-interleaved rounds, median, **6/6 bit-exact checksum parity** on `Intel Core i5-14600K`, 14C/20T, Windows x86_64 — **ZERO C, ZERO LLVM, ZERO MSVC, ZERO Rust**).

---

## Multi-Generation Flywheel Progression (`v1.0.0` → `v1.1.0` → `v1.2.0`)

| Metric / Kernel | `v1.0.0` (Gen-0 Baseline) | `v1.1.0` (Gen-1) | **`v1.2.0` (Gen-2)** | Total Gain (`v1.0.0` → `v1.2.0`) |
|---|---:|---:|---:|---:|
| **Full Self-Compile (15 modules)** | `863 ms` | `204 ms` | **`110 ms`** | **`7.85×` faster** |
| **Wasm32 Site Compile (`site/app.ae`)** | `5 ms` | `3 ms` | **`2 ms`** | **`2.50×` faster** |
| **Bench Compile Speed** | `27.51 ms` | `22.26 ms` | **`25.71 ms`** | **`11.7×` vs Rust · `12.4×` vs Go · `68.3×` vs C** |
| **Stage-2 == Stage-3 SHA-256** | `0E15A2AA...1849DB75` | `A4C6D7D7...EBD670C0` | **`BF640D30...0E7C4F55`** | Bit-exact fixed point |
| `mandelbrot` (`2000×2000 f64`) | `800.25 ms` (`0.42×` C) | `366.38 ms` (`0.92×` C) | **`366.65 ms`** (`0.92×` C / `0.94×` Go / `0.91×` Rust) | **`2.18×` faster** |
| `nbody` (`5M f64` orbits) | `263.20 ms` (`0.29×` C) | `88.07 ms` (`0.85×` C) | **`86.56 ms`** (`0.87×` C / **`1.64×` Go**) | **`3.04×` faster** |
| `collatz` (`1..2,000,000`) | `348.75 ms` (`1.00×` C) | `417.90 ms` (`0.81×` C) | **`202.96 ms`** (**`1.68×` C / `1.49×` Go / `1.03×` Rust!**) | **`1.72×` faster (beats Rust `-O`!)** |
| `sieve` (`50M` primes `Bytes`) | `327.56 ms` (`0.86×` C) | `284.13 ms` (`0.84×` C) | **`317.12 ms`** (`0.92×` C / `0.93×` Rust & Go) | `bounds_elided=3/3` |
| `quicksort` (`2M i64`) | `188.81 ms` (`0.65×` C) | `164.79 ms` (`0.69×` C) | **`130.77 ms`** (`0.89×` C / `0.91×` Rust & Go) | **`1.44×` faster** |
| `tail_lcg` (`50M become`) | `49.64 ms` (`1.00×` C) | `47.71 ms` (`1.00×` C) | **`48.71 ms`** (**`1.01×` C & Go**) | Beats MSVC `/O2` & Go |
| **6-Kernel Pure Scalar Geomean** | `0.64×` C · `0.70×` Go | `0.85×` C · `0.93×` Go | **`1.02×` C · `1.12×` Go · `0.74×` Rust** | **`+59%` — BEATS BOTH MSVC C `/O2` & Go 1.26 (ZERO LLVM!)** |
| **20-Thread `parallel_for` Mandelbrot** | `121.67 ms` (`6.47×`) | `48.30 ms` | **`48.34 ms`** (**`6.96×` C · `6.88×` Rust · `7.11×` Go**) | **`2.52×` faster** |
| **Anti-Cheat Audit** | `25/25 PASS` | `25/25 PASS` | **`25/25 PASS`** | Zero regressions |

---

## Gen-2 (`v1.2.0`) Root-Cause Optimizations Written in Pure Aether

1. **Branchless `cmov` If-Conversion + `lea [r + r*2 + 1]` + `test reg, imm32` (`compiler/x64_gen.ae`, `compiler/x64_enc.ae`)**:
   - Eliminated branch misprediction stalls on pure integer `if/else` assignments and ternaries, slashing `collatz` from `417.90 ms` → **`202.96 ms`** (**`1.68×` faster than MSVC C `/O2`**, **`1.49×` faster than Go 1.26**, and **`1.03×` faster than Rust 1.98 LLVM `-O`!**).
2. **Loop Inversion (`while` & `for` Single Macro-Fused Back-Edge) + 16-Byte Aligned Hot Loop Headers (`compiler/x64_gen.ae`)**:
   - Replaced double-branch `cmp+jcc; ...; jmp top` loops with classic inverted single-branch back-edges (`entry guard -> .align 16 -> body -> cmp+jcc top`), eliminating hundreds of millions of unconditional `jmp` instructions across all benchmarks and fixing forward `continue` targets in `for`/`while`.
3. **Out-of-Line Cold Bounds Traps + Compact 312-Byte L1-Friendly Stack Frames + Automatic Tail-Call Optimization (`compiler/x64_gen.ae`)**:
   - Moved cold `call __rt_bounds_trap` stubs after `ret` (zero hot-loop I-cache/BTB pollution while preserving 100% runtime safety), shrunk simple integer function frames from `3,976 B` → `312 B` (fitting recursive `qsort_rec` inside L1d cache), and auto-converted tail-position `if cond { self_call(...) }` into O(1) `jmp`, cutting `quicksort` from `164.79 ms` → **`130.77 ms`** (`0.91×` Rust & Go!).
4. **Loop-Invariant `Bytes`/`Vec` Data-Pointer Hoisting (LICM) + 1-Instruction `mov byte [base+idx], imm8` / `cmp byte [base+idx], imm8` + Sound `isqrt(i*i <= C)` Bounds Proof (`compiler/x64_gen.ae`, `compiler/verify.ae`)**:
   - Hoisted invariant collection `.data` pointers into free callee-saved GPRs across call-free loops and proved `i*i <= limit => i <= floor(sqrt(limit))`, eliding **3/3** `flags[...]` bounds checks in `bench_sieve`.
5. **Leaf-Function 12-XMM Allocation (`XMM6..XMM15` + caller-saved `XMM4, XMM5`) + Fused Memory-Operand SSE2 (`compiler/x64_gen.ae`, `compiler/x64_enc.ae`)**:
   - Pinned all 12 mutable orbital state variables in `bench_nbody` inside XMM registers and fused stack-operand FP ops into single-instruction `addsd/subsd/mulsd/divsd xmm0, [rbp-slot]`.
6. **Sound O(AST) Verifier Fast-Skip (`ver_fn_needs_oct`) (`compiler/verify.ae`)**:
   - Skips Octagon DBM allocation on pure emission functions containing zero contracts, zero refinements, zero divisions, zero invariants, and zero tracked collections (always disabled in LSP mode), slashing `verify` from `168 ms` → **`71 ms`** and full 15-module self-compilation from `204 ms` → **`110 ms` (`7.85×` faster than `v1.0.0`!)**.

## Gen-1 (`v1.1.0`) Root-Cause Optimizations Written in Pure Aether

- `movsd` → `movapd` (`66 0F 28`) 0-cycle hardware move elimination breaking Intel partial-register SSE2 dependency chains (`mandelbrot` `2.18×`, `nbody` `2.99×`, 20T `parallel_for` `2.52×`).
- Exact Octagon existential block projection (`oct_shrink`) + Miné (2006) incremental strong closure (`oct_close_edge`) (`verify` `790 ms` → `168 ms`, self-compile `863 ms` → `204 ms`).
- 7 callee-saved GPRs (`RBX/RSI/RDI/R12..R15`) + lazy XMM prologue/epilogue + register pinning inside `parallel_for` workers + RIP-relative `.rdata` f64 constant pool + O(1) hash-indexed compiler tables + native Win32 `sys.exec` + pure-Aether `tools/flywheel.ae`.

---

## Reproducing a Flywheel Turn

```powershell
.\bin\aether.exe build tools\flywheel.ae -o build\flywheel.exe
.\build\flywheel.exe            # Dry-run: verify 3-stage fixed point & benchmarks
.\build\flywheel.exe --promote  # Advance bin\aether.exe when all gates pass
```
