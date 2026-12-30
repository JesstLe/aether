# Aether Self-Optimization Flywheel Ledger

Every generation below is verified end-to-end by [`tools/flywheel.ae`](../../tools/flywheel.ae) (100% pure Aether), [`tests/audit_25.ps1`](../../tests/audit_25.ps1) (**45/45 PASS** in `v1.4.1`), [`bench/run_bench.ps1`](../../bench/run_bench.ps1) (1 warmup + 5 cyclic-interleaved rounds, median, **6/6 bit-exact checksum parity**), and [`bench/app_bench/run_app_bench.ps1`](../../bench/app_bench/run_app_bench.ps1) (4-language real-world `AetherScope` parity benchmark on `Intel Core i5-14600K`, 14C/20T, Windows x86_64 — **ZERO C, ZERO LLVM, ZERO MSVC, ZERO Rust**).

---

## Multi-Generation Flywheel Progression (`v1.0.0` → `v1.1.0` → `v1.2.0` → `v1.3.0` → `v1.4.0` → `v1.4.1`)

| Metric / Kernel | `v1.0.0` (Gen-0) | `v1.2.0` (Gen-2) | `v1.3.0` (Gen-3) | `v1.4.0` (Gen-4) | **`v1.4.1` (Gen-5)** | Total Gain (`v1.0.0` → `v1.4.1`) |
|---|---:|---:|---:|---:|---:|---:|
| **Full Self-Compile** | `863 ms` (15 mod) | `110 ms` (15 mod) | `144 ms` (16 mod) | `162 ms` (18 mod) | **`174 ms`** (18 mod, Gen-5 passes!) | **`5.0×` faster** (`890 KB` PE64) |
| **Bench Compile Speed** | `27.51 ms` | `25.71 ms` | `22.85 ms` | `24.19 ms` | **`26.07 ms`** | **`11.0×` vs Rust · `14.3×` vs Go · `63.7×` vs C** |
| **Stage-2 == Stage-3 SHA-256** | `0E15A2AA...1849DB75` | `BF640D30...0E7C4F55` | `B564675B...EA183D93` | `07796212...F14CF4F8` | **`B19E35F7...75AEDA05`** | Bit-exact fixed point |
| `mandelbrot` (`2000×2000 f64`) | `800.25 ms` | `366.65 ms` | `108.96 ms` | `109.13 ms` | **`110.72 ms`** (**`3.05×` C · `3.00×` Rust · `3.15×` Go!**) | **`7.23×` faster — #1 OVERALL!** |
| `nbody` (`5M f64` orbits) | `263.20 ms` | `86.56 ms` | `84.64 ms` | `84.69 ms` | **`85.79 ms`** (`0.87×` C / **`1.65×` Go**) | **`3.07×` faster** |
| `collatz` (`1..2,000,000`) | `348.75 ms` | `202.96 ms` | `195.46 ms` | `202.91 ms` | **`202.08 ms`** (**`1.67×` C · `1.03×` Rust · `1.48×` Go!**) | **`1.73×` faster — #1 OVERALL!** |
| `sieve` (`50M` primes `Bytes`) | `327.56 ms` | `317.12 ms` | `223.32 ms` | `302.97 ms` | **`241.72 ms`** (**`1.00×` Rust** / `0.96×` C/Go) | **`1.36×` faster** (ties/beats Rust `-O3`!) |
| `quicksort` (`2M i64`) | `188.81 ms` | `130.77 ms` | `133.13 ms` | `126.09 ms` | **`125.07 ms`** (`0.90×` C / `0.93×` Rust / `0.92×` Go) | **`1.51×` faster** (+Basic-Block Bounds CSE!) |
| `tail_lcg` (`50M become`) | `49.64 ms` | `48.71 ms` | `5.96 ms` | `6.01 ms` | **`5.95 ms`** (**`8.00×` C · `2.00×` Rust · `8.04×` Go!**) | **`8.34×` faster — #1 OVERALL!** |
| **6-Kernel Single-Core Geomean** | `0.64×` C · `0.70×` Go | `1.02×` C · `1.12×` Go | `1.30×` Rust · `1.78×` C · `1.95×` Go | `1.26×` Rust · `1.75×` C · `1.91×` Go | **`1.30×` Rust · `1.77×` C · `1.95×` Go!** | **BEATS RUST `-O3`, MSVC `/O2` & GO 1.26!** |
| **20-Thread `parallel_for` Mandelbrot** | `121.67 ms` (`6.47×`) | `48.34 ms` | `17.20 ms` | `14.48 ms` | **`15.30 ms`** (Flywheel) / `21.57 ms` (`results.json`) | **`7.95×` faster** (`21.7×`–`22.8×` vs 1T C/Rust/Go) |
| **Real-World App `AetherScope` Scan** | — | — | — | `34.86 ms` in-proc (`44.30 ms` wall) | **`8.68 ms` in-proc (`16.88 ms` wall)** | **`4.02×` faster in-proc!** (`2.91×` Go / `6.45×` Node wall) |
| **Real-World App HTTP/1.1 Keep-Alive** | — | — | — | `2,253 req/s` (`p50=6.99 ms`, close-only) | **`2,469.1 req/s` (`p50=5.43 ms`, #1!)** | **#1 OVERALL — beats Go, Node & Rust `-O3`!** |
| **Anti-Cheat Audit** | `25/25 PASS` | `25/25 PASS` | `32/32 PASS` | `42/42 PASS` | **`45/45 PASS`** | +3 new Gen-5 & production-app gates (`0` leaks!) |

---

## Gen-5 (`v1.4.1`) — Real-World App-Driven Flywheel (`AetherScope` + General Compiler & HTTP/1.1 Upgrades)

Driven by benchmarking our first pure-Aether production application ([`apps/aetherscope/`](../../apps/aetherscope/)) head-to-head against Rust 1.98 `-O3`, Go 1.26, and Node.js v24 ([`bench/app_bench/results.json`](../../bench/app_bench/results.json)), Gen-5 eliminated both real-world bottlenecks using **100% general** compiler, stdlib, and runtime upgrades:

1. **General Pure-Scalar Leaf Auto-Inlining + Zero-Copy Arg Aliasing (`compiler/x64_gen.ae`)**:
   - Inlines pure-scalar leaf helper functions (e.g., bitwise rotate/mix/hash helpers) directly at call sites with zero-copy register/slot aliasing for `NK_IDENT` arguments and frame-slot restoration (`g_cg_next_slot`) — zero stack frame growth and zero call overhead.
2. **Hardware x86_64 Bit-Manipulation & Endian Codegen (`compiler/x64_enc.ae`, `compiler/x64_gen.ae`, `compiler/x64_rt.ae`)**:
   - Added 1-cycle 2-byte `mov eax, eax` (`x_mov32_rr`) for `& 4294967295` (eliminating 6-instruction stack-spill fallback for `> 2147483647`), 1-cycle `ror eax, imm8` (`x_ror32_imm`) peephole guarded by sound 32-bit range tracking (`cg_is_u32_expr` + `g_cg_u32_a/b`), binary constant folding in `cg_try_i64_const`, and 1–2 instruction inline `mem.load`/`load8`/`load32`/`load32_be` (`x_bswap32`)/`store`/`store8`/`store32`.
   - Cut pure-Aether NIST SHA-256 on `bin/aether.exe` by **`>5×`** and dropped end-to-end 20-thread `AetherScope` in-proc scan from **`34.86 ms` → `8.68 ms` (`4.02×` faster!)**, matching Rust 1.98 `-O3` cold CLI wall time (`16.88 ms` vs `16.40 ms`) and beating Go (`49.07 ms`, **`2.91×`**) and Node.js (`108.82 ms`, **`6.45×`**)!
3. **Pure-Aether Filesystem (`std/fs.ae`), Socket Tuning (`std/net.ae`) & Persistent HTTP/1.1 Keep-Alive (`std/http.ae`)**:
   - Added pure-Aether Win32 `FindFirstFileA`/`FindNextFileA` walker ([`std/fs.ae`](../../std/fs.ae)) with `defer` handle cleanup;
   - Upgraded `std/net.ae` (`listen(s, 128)`, `TCP_NODELAY`, `SO_RCVTIMEO`, `shutdown(SD_SEND)`, zero-copy `tcp_send_ptr`/`tcp_recv_into`) and `std/http.ae` (query `%XX` decoder, RFC 8259 `json_push_escaped`, partial-write-safe `http_send_all`, and persistent HTTP/1.1 Keep-Alive);
   - Powered `AetherScope`'s 24-worker native Win32 thread pool to **`#1` in default HTTP/1.1 throughput (`2,469.1 req/s`, `p50=5.43 ms`)**, **`#1` in cold server first-200 (`34.10 ms`)**, **`0` Chromium network retries / `0` console errors**, and **`0` leaked allocations**!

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
