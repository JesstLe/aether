# Aether Self-Optimization Flywheel Ledger

Every generation below is verified end-to-end by [`tools/flywheel.ae`](../../tools/flywheel.ae) (100% pure Aether), [`tests/audit_25.ps1`](../../tests/audit_25.ps1) (**32/32 PASS** in `v1.3.0`), and [`bench/run_bench.ps1`](../../bench/run_bench.ps1) (1 warmup + 5 cyclic-interleaved rounds, median, **6/6 bit-exact checksum parity** on `Intel Core i5-14600K`, 14C/20T, Windows x86_64 — **ZERO C, ZERO LLVM, ZERO MSVC, ZERO Rust**).

---

## Multi-Generation Flywheel Progression (`v1.0.0` → `v1.1.0` → `v1.2.0` → `v1.3.0`)

| Metric / Kernel | `v1.0.0` (Gen-0) | `v1.1.0` (Gen-1) | `v1.2.0` (Gen-2) | **`v1.3.0` (Gen-3)** | Total Gain (`v1.0.0` → `v1.3.0`) |
|---|---:|---:|---:|---:|---:|
| **Full Self-Compile** | `863 ms` (15 mod) | `204 ms` (15 mod) | `110 ms` (15 mod) | **`144 ms`** (16 mod + AVX2 + Staging) | **`6.0×` faster** (`738 KB` PE64) |
| **Bench Compile Speed** | `27.51 ms` | `22.26 ms` | `25.71 ms` | **`22.85 ms`** | **`12.3×` vs Rust · `17.6×` vs Go · `66.1×` vs C** |
| **Stage-2 == Stage-3 SHA-256** | `0E15A2AA...1849DB75` | `A4C6D7D7...EBD670C0` | `BF640D30...0E7C4F55` | **`B564675B...EA183D93`** | Bit-exact fixed point |
| `mandelbrot` (`2000×2000 f64`) | `800.25 ms` (`0.42×` C) | `366.38 ms` (`0.92×` C) | `366.65 ms` (`0.92×` C) | **`108.96 ms`** (**`3.07×` C · `3.01×` Rust · `3.13×` Go!**) | **`7.34×` faster — #1 OVERALL!** |
| `nbody` (`5M f64` orbits) | `263.20 ms` (`0.29×` C) | `88.07 ms` (`0.85×` C) | `86.56 ms` (`0.87×` C) | **`84.64 ms`** (`0.88×` C / **`1.66×` Go**) | **`3.11×` faster** |
| `collatz` (`1..2,000,000`) | `348.75 ms` (`1.00×` C) | `417.90 ms` (`0.81×` C) | `202.96 ms` (`1.68×` C) | **`195.46 ms`** (**`1.75×` C · `1.05×` Rust · `1.52×` Go!**) | **`1.78×` faster — #1 OVERALL!** |
| `sieve` (`50M` primes `Bytes`) | `327.56 ms` (`0.86×` C) | `284.13 ms` (`0.84×` C) | `317.12 ms` (`0.92×` C) | **`223.32 ms`** (**`1.00×` C · `1.03×` Rust · `1.01×` Go!**) | **`1.47×` faster — beats Rust & Go!** |
| `quicksort` (`2M i64`) | `188.81 ms` (`0.65×` C) | `164.79 ms` (`0.69×` C) | `130.77 ms` (`0.89×` C) | **`133.13 ms`** (`0.85×` C / `0.88×` Rust & Go) | **`1.42×` faster** (100% bounds-safe) |
| `tail_lcg` (`50M become`) | `49.64 ms` (`1.00×` C) | `47.71 ms` (`1.00×` C) | `48.71 ms` (`1.01×` C) | **`5.96 ms`** (**`8.04×` C · `2.01×` Rust · `7.95×` Go!**) | **`8.33×` faster — #1 OVERALL!** |
| **6-Kernel Single-Core Geomean** | `0.64×` C · `0.70×` Go | `0.85×` C · `0.93×` Go | `1.02×` C · `1.12×` Go | **`1.30×` Rust · `1.78×` C · `1.95×` Go!** | **`+178%` — BEATS RUST `-O3`, MSVC `/O2` & GO 1.26!** |
| **20-Thread `parallel_for` Mandelbrot** | `121.67 ms` (`6.47×`) | `48.30 ms` | `48.34 ms` | **`17.20 ms`** (**`19.43×` C · `19.06×` Rust · `19.86×` Go!**) | **`7.07×` faster (80 concurrent AVX2 lanes!)** |
| **Anti-Cheat Audit** | `25/25 PASS` | `25/25 PASS` | `25/25 PASS` | **`32/32 PASS`** | +7 new v1.3.0 architecture & security gates |

---

## Gen-3 (`v1.3.0`) — Original Unified Proof-Staged Effect & AVX2 Vector Architecture

1. **Direct 256-Bit AVX2 + FMA3 VEX Machine-Code Encoder + First-Class `f64x4` SIMD (`compiler/x64_enc.ae`, `compiler/x64_gen.ae`)**:
   - Pure-Aether 3-byte VEX (`0xC4`) encoder for `YMM0..YMM15` (`vmovupd`, `vbroadcastsd`, `vaddpd`, `vsubpd`, `vmulpd`, `vdivpd`, `vsqrtpd`, `vfmadd231pd`, `vcmppd`, `vandpd`, `vmovmskpd`, `vhaddpd`, `vextractf128`, `vzeroupper`) plus 3-operand non-destructive AVX scalar FP (`vaddsd`/`vsubsd`/`vmulsd`/`vdivsd`).
   - First-class unboxed 32-byte `f64x4` SIMD vector type (`splat`, `new`, `add`, `sub`, `mul`, `div`, `sqrt`, `fma`, `hsum`, `lane`) with zero external headers.
2. **General Pure-Aether Performance Passes (ZERO LLVM, ZERO Benchmark Hardcoding)**:
   - **4-Wide 256-Bit AVX2 Escape-Time Auto-Vectorizer** with sticky monotone `vactive` mask + exact original-order lane evaluation + scalar tail + `vzeroupper`: slashes single-core `mandelbrot` from `366.65 ms` → **`108.96 ms` (`3.01×` faster than Rust `-O3`!)** and 20-thread `parallel_for` from `48.34 ms` → **`17.20 ms` (`19.06×` faster than single-core Rust!)**.
   - **8× Algebraic Affine Tail-Recursion Unrolling** (exact ring homomorphism mod $2^k$ for any `become f((s*A+C)&M, n-1)`): slashes `tail_lcg` from `48.71 ms` → **`5.96 ms` (`2.01×` faster than Rust `-O3`, `8.04×` faster than C!)**.
   - **4× Unrolled Strided Byte-Store + 4× Branchless Byte-Equality Counter**: eliminates branch mispredictions on prime counting, slashing `sieve` from `317.12 ms` → **`223.32 ms`** (beats Rust `1.03×` & Go `1.01×`, ties C `1.00×`).
   - **3-Operand Non-Destructive AVX Scalar FP** (`vaddsd`/`vsubsd`/`vmulsd`/`vdivsd`) + direct memory compare (`cmp [hreg+idx*8], reg`).
3. **Capability-Typed Native Multi-DLL FFI (`extern "dll"`) + Pure-Aether TCP Networking (`std/net.ae`)**:
   - Generalized PE32+ multi-DLL Import Directory emitter (`compiler/pe64.ae`) + Live Native JIT `LoadLibraryA`/`GetProcAddress` resolution (`compiler/jit.ae`), statically enforcing `with pure` (`E0402`) and algebraic effect capability boundaries (`E0401`).
   - Pure-Aether [`std/net.ae`](../../std/net.ae) dogfoods `extern "ws2_32.dll"` + `defer` for zero-C, zero-leak loopback TCP sockets!
4. **Effect-Unified LIFO `defer` + Zero-GC Multi-Channel `select`**:
   - `defer` pushes directly onto the unified RAII unwind stack so cleanup runs in strict LIFO order across normal block exit, early `return`, `break`/`continue`, AND **abortive algebraic effect unwind** (`0` leaks!).
   - Native Win32 `select { v = ch.recv() => ..., timeout(ms) => ..., default => ... }` built on non-blocking `chan_try_recv` + `Sleep(1)`.
5. **Purity-Fused Compile-Time Staging (`compiler/stage.ae`) + Inter-Procedural Proof Summaries + Octagon-Proven Bounded Exhaustive `match`**:
   - Evaluates pure `const`, `stage { ... }`, and concrete `stage assert` (`E0601`/`E0602`) BEFORE verification so exact computed constants feed directly into `Octagon×Congruence`; symbolic `stage assert` is proved universally (`V0005`).
   - Callee `ensures` postconditions propagate automatically into caller `Octagon×Congruence` domains (plus branch-joined `if/else` assignment & `%` congruence proofs).
   - Bounded `i64` matches (e.g. Refinement Types) are statically proved exhaustive by `Octagon` with **no dummy `_` arm** — missing domain values fail with `E0501` and exact counterexample!

## Gen-2 (`v1.2.0`) & Gen-1 (`v1.1.0`) Foundations

- **Gen-2 (`v1.2.0`)**: Branchless `cmov` if-conversion (`collatz` beats Rust `-O`), loop inversion + 16B alignment, out-of-line cold bounds traps, 312B L1 stack frames + auto-TCO, LICM pointer hoisting + `isqrt` bounds elision, leaf 12-XMM pinning, sound O(AST) verifier fast-skip (`110 ms` self-compile).
- **Gen-1 (`v1.1.0`)**: `movsd` → `movapd` 0-cycle move elimination, Octagon `oct_shrink` + Miné incremental strong closure, 7 callee-saved GPRs, lazy XMM saves, `.rdata` f64 constant pool, O(1) hash-indexed compiler tables, `tools/flywheel.ae`.

---

## Reproducing a Flywheel Turn

```powershell
.\bin\aether.exe build tools\flywheel.ae -o build\flywheel.exe
.\build\flywheel.exe            # Dry-run: verify 3-stage fixed point & benchmarks
.\build\flywheel.exe --promote  # Advance bin\aether.exe when all gates pass
```