# Aether Self-Optimization Flywheel Ledger

Every generation below is verified end-to-end by [`tools/flywheel.ae`](../../tools/flywheel.ae) (100% pure Aether), [`tests/audit_25.ps1`](../../tests/audit_25.ps1) (**42/42 PASS** in `v1.4.0`), and [`bench/run_bench.ps1`](../../bench/run_bench.ps1) (1 warmup + 5 cyclic-interleaved rounds, median, **6/6 bit-exact checksum parity** on `Intel Core i5-14600K`, 14C/20T, Windows x86_64 — **ZERO C, ZERO LLVM, ZERO MSVC, ZERO Rust**).

---

## Multi-Generation Flywheel Progression (`v1.0.0` → `v1.1.0` → `v1.2.0` → `v1.3.0` → `v1.4.0`)

| Metric / Kernel | `v1.0.0` (Gen-0) | `v1.1.0` (Gen-1) | `v1.2.0` (Gen-2) | `v1.3.0` (Gen-3) | **`v1.4.0` (Gen-4)** | Total Gain (`v1.0.0` → `v1.4.0`) |
|---|---:|---:|---:|---:|---:|---:|
| **Full Self-Compile** | `863 ms` (15 mod) | `204 ms` (15 mod) | `110 ms` (15 mod) | `144 ms` (16 mod) | **`162 ms`** (18 mod, Full-Spectrum!) | **`5.3×` faster** (`845 KB` PE64) |
| **Bench Compile Speed** | `27.51 ms` | `22.26 ms` | `25.71 ms` | `22.85 ms` | **`24.19 ms`** | **`11.9×` vs Rust · `17.4×` vs Go · `62.2×` vs C** |
| **Stage-2 == Stage-3 SHA-256** | `0E15A2AA...1849DB75` | `A4C6D7D7...EBD670C0` | `BF640D30...0E7C4F55` | `B564675B...EA183D93` | **`07796212...F14CF4F8`** | Bit-exact fixed point |
| `mandelbrot` (`2000×2000 f64`) | `800.25 ms` | `366.38 ms` | `366.65 ms` | `108.96 ms` | **`109.13 ms`** (**`3.07×` C · `3.01×` Rust · `3.13×` Go!**) | **`7.33×` faster — #1 OVERALL!** |
| `nbody` (`5M f64` orbits) | `263.20 ms` | `88.07 ms` | `86.56 ms` | `84.64 ms` | **`84.69 ms`** (`0.88×` C / **`1.66×` Go**) | **`3.11×` faster** |
| `collatz` (`1..2,000,000`) | `348.75 ms` | `417.90 ms` | `202.96 ms` | `195.46 ms` | **`202.91 ms`** (**`1.68×` C · `1.01×` Rust · `1.50×` Go!**) | **`1.72×` faster — #1 OVERALL!** |
| `sieve` (`50M` primes `Bytes`) | `327.56 ms` | `284.13 ms` | `317.12 ms` | `223.32 ms` | **`302.97 ms`** (`0.87×` C/Go / `0.84×` Rust) | 3/3 bounds elided + 4× unroll |
| `quicksort` (`2M i64`) | `188.81 ms` | `164.79 ms` | `130.77 ms` | `133.13 ms` | **`126.09 ms`** (`0.90×` C / `0.93×` Rust / `0.92×` Go) | **`1.50×` faster** (+Basic-Block Bounds CSE!) |
| `tail_lcg` (`50M become`) | `49.64 ms` | `47.71 ms` | `48.71 ms` | `5.96 ms` | **`6.01 ms`** (**`7.95×` C · `1.99×` Rust · `7.89×` Go!**) | **`8.26×` faster — #1 OVERALL!** |
| **6-Kernel Single-Core Geomean** | `0.64×` C · `0.70×` Go | `0.85×` C · `0.93×` Go | `1.02×` C · `1.12×` Go | `1.30×` Rust · `1.78×` C · `1.95×` Go | **`1.26×` Rust · `1.75×` C · `1.91×` Go!** | **BEATS RUST `-O3`, MSVC `/O2` & GO 1.26!** |
| **20-Thread `parallel_for` Mandelbrot** | `121.67 ms` (`6.47×`) | `48.30 ms` | `48.34 ms` | `17.20 ms` | **`14.48 ms`** (**`23.11×` C · `22.70×` Rust · `23.59×` Go!**) | **`8.40×` faster — NEW ALL-TIME RECORD!** |
| **Anti-Cheat Audit** | `25/25 PASS` | `25/25 PASS` | `25/25 PASS` | `32/32 PASS` | **`42/42 PASS`** | +10 new v1.4.0 full-spectrum soundness gates |

---

## Gen-4 (`v1.4.0`) — Full-Spectrum Unified Architecture (Absorbing C/C++, Rust, Go, Zig, Blood & Rattle)

1. **Zig Jewels — True Monomorphized Generics, Compile-Time Reflection & Explicit Layouts (`compiler/mono.ae`)**:
   - AST deep-cloning specialization for explicit (`max_of[f64](...)`) and arg-inferred (`max_of(17, 42)`) generic calls so `f64` gets native SSE2/AVX2 codegen;
   - `@sizeof(T)`, `@alignof(T)`, `@fields(T)`, `@type_name(T)` resolved post-monomorphization (works inside generic functions and `const`/`stage`!);
   - `@repr(C)`, `@packed`, and `@align(N)` struct layout annotations.
2. **Rust Jewels — Native `?` Operator & Aggregate By-Value Return (`compiler/pe64.ae`, `compiler/types.ae`, `compiler/x64_gen.ae`)**:
   - `expr?` unwraps `Ok`/`Some` or returns `Err`/`None` via `DATA_RET_AGG` while running strict LIFO RAII + `defer` cleanup (**0 leaked allocations**!).
3. **Blood Jewels — True Native x86_64 Multi-Shot Delimited Continuations, Effect Polymorphism & AST SHA-256 (`compiler/x64_rt.ae`, `compiler/x64_gen.ae`, `compiler/types.ae`, `compiler/hash.ae`)**:
   - 64 KiB heap-allocated delimited fiber stack runtime (`__rt_mshot_enter`, `__rt_mshot_capture`, `__rt_mshot_resume`, `__rt_mshot_fiber_tramp`) supporting arbitrary nested multi-shot branching (e.g., 2-level = 4 branches, 3-level = 8 branches) AND non-tail single-shot continuations (`x + resume(0)`) with **0 leaked allocations**!
   - Effect polymorphism (`fn apply[E](...) with E`) statically enforcing `with pure` rejection of effectful closures (`E0402`).
   - Content-addressed canonical AST SHA-256 (`aether hash <file.ae>`, invariant to whitespace/comments).
4. **Rattle Jewels — Zero-Cost Ghost `lemma` Proofs & Tamper-Evident `--cert` (`compiler/verify.ae`, `compiler/x64_gen.ae`)**:
   - Ghost `lemma` declarations verified by `Octagon × Congruence` (false lemmas rejected with `V0003` + counterexample), injecting proven `ensures` predicates into caller proof states while **erased to 0 bytes of runtime machine code**!
   - `aether verify <file.ae> --cert` exports tamper-evident `aether-proof-cert-v1` binding per-function AST SHA-256 digests to proved obligations + `certificate_sha256`.
5. **Go Jewels — `Chan.close()`, Bidirectional `select` & Pure-Aether HTTP/1.1 (`compiler/x64_rt.ae`, `compiler/x64_gen.ae`, `std/http.ae`)**:
   - `ch.close()` / `ch.is_closed()` + `select { ch.send(val) => ..., v = ch.recv() => ..., timeout(ms) => ..., default => ... }`.
   - Zero-C, zero-leak pure-Aether HTTP/1.1 server & client ([`std/http.ae`](../../std/http.ae)) built over [`std/net.ae`](../../std/net.ae) (`extern "ws2_32.dll"`).
6. **C/C++ Jewels — 256-Bit Integer AVX2 `i64x4` & Basic-Block Bounds-Check CSE (`compiler/x64_enc.ae`, `compiler/x64_gen.ae`)**:
   - Direct VEX 256-bit integer `i64x4` (`splat`/`new`/`add`/`sub`/`bitand`/`bitor`/`bitxor`/`hsum`/`lane`) via `vmovdqu`/`vpbroadcastq`/`vpaddq`/`vpsubq`/`vpand`/`vpor`/`vpxor`/`vextracti128`;
   - Zero-cost O(1) 2-slot basic-block bounds-check CSE eliminating redundant bounds checks on repeated `a[i]`/`a[j]` swaps (improving `quicksort` `133.13 ms` → **`126.09 ms`** and 20-thread `parallel_for` to **`14.48 ms`**!).

## Gen-3 (`v1.3.0`), Gen-2 (`v1.2.0`) & Gen-1 (`v1.1.0`) Foundations

- **Gen-3 (`v1.3.0`)**: 256-bit AVX2/FMA3 VEX encoder + `f64x4`, 4-wide AVX2 escape auto-vectorization (`108.96 ms`), 8× affine tail-recursion unrolling (`5.96 ms`), 4× branchless byte counting, multi-DLL `extern "dll"` FFI + `std/net.ae`, purity-fused `stage`, inter-procedural `ensures` summaries, Octagon-proven bounded exhaustive `match`, effect-unified LIFO `defer`, and `select`.
- **Gen-2 (`v1.2.0`)**: Branchless `cmov` if-conversion, loop inversion + 16B alignment, out-of-line cold bounds traps, 312B L1 stack frames + auto-TCO, LICM pointer hoisting + `isqrt` bounds elision, leaf 12-XMM pinning, sound O(AST) verifier fast-skip.
- **Gen-1 (`v1.1.0`)**: `movsd` → `movapd`, Octagon `oct_shrink` + Miné incremental strong closure, 7 callee-saved GPRs, lazy XMM saves, `.rdata` f64 constant pool, O(1) hash-indexed compiler tables, `tools/flywheel.ae`.

---

## Reproducing a Flywheel Turn

```powershell
.\bin\aether.exe build tools\flywheel.ae -o build\flywheel.exe
.\build\flywheel.exe            # Dry-run: verify 3-stage fixed point & benchmarks
.\build\flywheel.exe --promote  # Advance bin\aether.exe when all gates pass
```
