# Aether `v1.3.0` vs Ichor 0.1.0 — Forensic Architectural & Empirical Comparison

This document compares **Aether `v1.3.0`** (`100%` pure-Aether self-hosted, Original Unified Proof-Staged Effect & AVX2 Vector Architecture) directly against **Ichor 0.1.0** (`github.com/yetone/ichor`), based exclusively on direct source inspection of both repositories and verified command executions on the same Windows x86_64 machine (`Intel Core i5-14600K`, 14C/20T, no `clang` in PATH).

---

## Side-by-Side Technical Matrix

| Dimension | Ichor 0.1.0 (Verified from Source) | Aether `v1.3.0` (100% Pure-Aether, Verified in This Repo) |
|---|---|---|
| **Compiler Implementation** | Single 8,227-line monolithic file (`compiler/ichorc.ichor`) that prints LLVM IR text and relies on external `clang` | **16 modular pure-Aether compiler modules** (`13,053` LOC) + **4 pure-Aether stdlib modules** incl. `std/net.ae` (`783` LOC) + **`tools/flywheel.ae`** (`81` LOC) = **`13,917` LOC**, **ZERO Rust, ZERO C/MSVC/Clang/LLVM, ZERO external linker** |
| **Zero-External-Compiler Native Backend** | None. Prints LLVM IR text and shells out to `system("clang -O3 ...")`; fails outright when `clang` is missing | **Register-allocating Intel SDM x86_64+AVX2+FMA3 encoder & codegen** (`f64x4`, 4-wide AVX2 auto-vec, 8× affine unroll, branchless `cmov`/counting, loop inversion, LICM, out-of-line cold traps, auto-TCO) emitting standalone **multi-DLL PE64**, **ELF64**, **Native JIT**, and **Wasm32** in **`22.85 ms`** (**`1.30×` Rust `-O3` · `1.78×` C · `1.95×` Go!**) |
| **Self-Hosting Proof** | `Stage-1 == Stage-2` compares **LLVM IR `.ll` text** (still relies on external `clang` + `gzip` for native binaries) | **True full-compiler native PE64 machine-code fixed point**: all 16 compiler modules compile themselves directly into a `755,712`-byte (`738 KB`) native PE64 binary in **`144 ms`** with `SHA-256(Stage-2) == SHA-256(Stage-3) == B564675B38EA82EB8404E48BC7E19CF528758D1CDBDBCAC4FEA468DFEA183D93` |
| **Static Verifier & Compile-Time Staging** | Octagon DBM hard-capped at `OCT_MAX_V = 24` variables; wipes loop-mutated vars; no congruence, no staging, no refinement types, no counterexamples | **Purity-Fused `stage`** feeding **Inter-Procedural Dynamic `Octagon DBM × Granger Congruence`**, Kleene widening, **Octagon-proven bounded exhaustive `match`**, symbolic `stage assert` (`V0005`), Refinement Types, `requires`/`ensures`/`invariant`, **Concrete Counterexamples**, `--json` certificates |
| **Algebraic Effects, `defer` & FFI** | Static capability-annotation lint only (`with pure` / `fs.Read`); **no runtime effects, no `defer`, no FFI/net** | **Executable algebraic effects** unified with **LIFO `defer`/RAII unwind** (`0` leaks across abortive effects!) + **Capability-Typed Multi-DLL `extern "<dll>"`** (`E0401`/`E0402`) + pure-Aether TCP networking (`std/net.ae` over `ws2_32.dll`) |
| **Memory Model & Borrow Checker** | Heap-allocates (`malloc`) every user `struct`/`enum`; no `&T`/`&mut T` borrow checker; `str.concat` leaks | **Unboxed stack structs, enums, `f64x4`, tuples, arrays**; **NLL Borrow Checker** (`E0301`–`E0306`); **0 leaked allocations** verified across JIT, PE64, TCP sockets, Effect Aborts, `defer`, Stdlib, and 20-thread Concurrency |
| **Multi-Core Concurrency** | Single-threaded only (`1.00×` ceiling) | Pure x86_64 Win32 native threads (`spawn`/`join`), `Chan[T]`, **`select`** (`timeout`/`default`), and 20-thread × 4-wide AVX2 **`parallel_for`** (`E0306` race-checked) — **`17.20 ms`** (**`19.43×` faster than single-core C**, **`19.06×` vs Rust `-O3`**, **`19.86×` vs Go!**) |
| **WebAssembly Backend** | Emits Wasm32 via LLVM / `wasm-ld` toolchain | **Pure-Aether direct zero-dep WebAssembly 1.0 binary emitter** (`site/aether_site.wasm`, `7,294` bytes, **`3 ms`**, zero `wasm-ld`) + **built-in Wasm32 Spec VM** (`aether wasm-run`), verified by Node.js v24 V8 & Chromium |
| **Developer Experience (DX / AX)** | CLI build only; no LSP, no REPL, no formatter, no inline unit test runner | **JSON-RPC 2.0 LSP** (Octagon$\times$Congruence hover + counterexamples), **Native x86_64 JIT REPL**, **canonical formatter**, inline `test "..."` runner, `--x64` inspector, pure-Aether **flywheel** |
| **Soundness & Anti-Cheat Audit** | 14/14 checks | **32/32 checks passing** ([`tests/audit_25.ps1`](../tests/audit_25.ps1)) running 100% on pure-Aether `bin/aether.exe` (zero Rust/Cargo/C/MSVC/Clang) |

---

## Concrete Proofs & Capabilities Aether Delivers That Ichor Cannot

1. **Unbounded Odd Divisor (`2*k + 1 != 0`) & Exact Even Division (`(2*k) / 2`)**: Discharged automatically via Granger Congruence ($a\mathbb{Z}+b$).
2. **Inter-Procedural `ensures` Contract Summaries**: Verified callee postconditions automatically flow into callers' `Octagon×Congruence` domain (eliding downstream division-by-zero checks with zero caller annotations).
3. **Purity-Fused `stage` & Symbolic `stage assert`**: Evaluates pure functions at compile time (`const FACT10 = fact(10)`, `stage { ... }`) before verification AND proves symbolic `stage assert 2 * k + 1 != 0` universally (`V0005`).
4. **Octagon-Proven Bounded Exhaustive `match`**: Proves `match` on bounded Refinement Types exhaustive without dummy `_` wildcards (`E0501` with exact missing value counterexample otherwise).
5. **Capability-Typed Multi-DLL FFI + Unified LIFO `defer` + Zero-GC `select` + 256-Bit AVX2 `f64x4`**: Real pure-Aether TCP networking (`std/net.ae`), effect-safe `defer` cleanup, multi-channel `select`, and direct VEX AVX2/FMA3 vectors with **0 leaked allocations**.

---

## Empirical Performance Summary (`bench/results.json`)

Measured on `Intel Core i5-14600K` (14C/20T, Windows x86_64), 1 warmup + 5 interleaved rounds, median, **6/6 bit-exact checksum parity**, **100% pure-Aether `bin/aether.exe` (ZERO C/LLVM/MSVC/Rust)**:

- **Compile Speed**: **`22.85 ms`** (`12.3×` faster than Rust `280.65 ms`, `17.6×` faster than Go `401.82 ms`, `66.1×` faster than MSVC C `1,510.16 ms`).
- **Pure-Aether Direct x86_64+AVX2 Single-Core**: **`1.30×` faster than Rust 1.98 `-O3`**, **`1.78×` faster than MSVC C `/O2`**, and **`1.95×` faster than Go 1.26** geomean across all 6 kernels (`mandelbrot` `108.96 ms` = **`3.01×` Rust**, `tail_lcg` `5.96 ms` = **`2.01×` Rust / `8.04×` C**, `collatz` `195.46 ms` = **`1.05×` Rust / `1.75×` C**, `sieve` `223.32 ms` = **`1.03×` Rust / `1.00×` C**, `nbody` `84.64 ms` = **`1.66×` Go**) — with **zero external compiler backend**.
- **Pure-Aether Native Win32 20-Thread `parallel_for` × AVX2 (`2000×2000` Mandelbrot)**: **`17.20 ms`** (**`19.43×` faster than single-core MSVC C `/O2`**, **`19.06×` faster than Rust `-O3`**, **`19.86×` faster than Go 1.26**, bit-exact checksum `188259895`).
