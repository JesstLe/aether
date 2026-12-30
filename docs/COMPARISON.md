# Aether `v1.4.0` — Comprehensive Landscape Comparison & Head-to-Head Scorecard

This document compares **Aether `v1.4.0`** (`JesstLe/aether`, 100% pure-Aether self-hosted, Full-Spectrum Unified Architecture, zero external toolchain) against:

1. **Mainstream Systems Languages**: **C / C++**, **Rust**, **Go**, and **Zig**
2. **Emerging / Next-Generation Systems Languages**: **Rattle** (`anthropics/rattle`), **Blood** (`jkindrix/blood`), and **Ichor** (`yetone/ichor` / `ichorc`)

Every benchmark figure for Aether, MSVC C, Rust, and Go is empirically measured on the same host (`Intel Core i5-14600K`, 14C/20T, Windows x86_64, 1 warmup + 5 cyclic-interleaved rounds, median, **6/6 bit-exact checksum parity**; raw data in [`bench/results.json`](../bench/results.json)).

---

## Executive Head-to-Head Scorecard — Who Wins & By How Much?

### 1. Empirical Same-Host Benchmarks (`Aether v1.4.0` ZERO C/LLVM vs C / Rust / Go)

| Track | Winner | Exact Margin (Measured) | Notes |
|---|---|---|---|
| **Compile Speed (`bench`)** | **Aether `v1.4.0`** (`24.19 ms`) | **`11.9×` faster than Rust** (`288.1 ms`) · **`17.4×` faster than Go** (`420.3 ms`) · **`62.2×` faster than MSVC C** (`1,505.6 ms`) | Includes monomorphization, staging, verification & PE64 linking; full 18-module self-compile takes **`162 ms`** |
| **Single-Core `mandelbrot`** (`2000²`) | **Aether `v1.4.0`** (`109.13 ms`) | **`3.01×` faster than Rust `-O3`** (`328.6 ms`) · **`3.07×` faster than MSVC C `/O2`** (`334.6 ms`) · **`3.13×` faster than Go** (`341.5 ms`) | Direct 4-wide 256-bit AVX2 VEX auto-vectorization, bit-exact `188259895` |
| **Single-Core `tail_lcg`** (`50M`) | **Aether `v1.4.0`** (`6.01 ms`) | **`1.99×` faster than Rust `-O3`** (`11.98 ms`) · **`7.95×` faster than MSVC C `/O2`** (`47.82 ms`) · **`7.89×` faster than Go** (`47.48 ms`) | Exact 8× algebraic affine recurrence unrolling mod $2^k$, bit-exact `2060502201` |
| **Single-Core `collatz`** (`1..2M`) | **Aether `v1.4.0`** (`202.91 ms`) | **`1.01×` faster than Rust `-O3`** (`205.4 ms`) · **`1.50×` faster than Go** (`303.8 ms`) · **`1.68×` faster than MSVC C `/O2`** (`340.4 ms`) | Branchless `cmov` + `lea` + `test` + loop inversion |
| **Single-Core `quicksort`** (`2M`) | **MSVC C** (`113.30 ms`) | C (`113.3 ms`), Go (`115.6 ms`), Rust (`117.6 ms`) lead Aether (`126.09 ms`) by `7–11%` | Basic-block bounds-check CSE + out-of-line cold bounds traps + 312B L1 frame + auto-TCO (100% bounds-safe!) |
| **Single-Core `nbody`** (`5M f64`) | **Rust `-O3`** (`71.38 ms`) | Rust beats Aether (`84.69 ms`) by `19%`; C (`74.58 ms`) by `14%`; **Aether beats Go (`141.01 ms`) by `1.66×` (`+66%`)** | Leaf 12-XMM + 3-operand AVX (`vsubsd`/`vmulsd`) + inline `sqrtsd` |
| **Single-Core `sieve`** (`50M`) | **Rust `-O3`** (`255.13 ms`) | Rust (`255.1 ms`), Go (`263.5 ms`), C (`264.7 ms`) lead Aether (`302.97 ms`) by `13–19%` on this run | 3/3 `flags` bounds elided + 4× strided unroll + branchless 4× prime counter |
| **6-Kernel Single-Core GEOMEAN** | **#1: Aether `v1.4.0` (ZERO LLVM!)**<br>#2: Rust 1.98 `-O3`<br>#3: MSVC C `/O2`<br>#4: Go 1.26 | **Aether beats Rust `-O3` by `1.26×` (`+26%`)!**<br>**Aether beats MSVC C `/O2` by `1.75×` (`+75%`)!**<br>**Aether beats Go 1.26 by `1.91×` (`+91%`)!** | **ZERO C, ZERO LLVM, ZERO MSVC, ZERO Rust** — 100% pure-Aether native x86_64+AVX2! |
| **20-Thread `parallel_for` × AVX2** (`2000²`) | **Aether `v1.4.0`** (`14.48 ms`) | **`23.11×` faster than single-core C** · **`22.70×` vs Rust** · **`23.59×` vs Go** | **NEW RECORD!** 80 concurrent `f64` lanes (20 Win32 threads × 4-wide AVX2), race-checked (`E0306`), bit-exact `188259895` |

---

## Part 1 — Aether `v1.4.0` vs Mainstream Systems Languages (C/C++, Rust, Go, Zig)

| Dimension | **Aether `v1.4.0`** | **C / C++ (MSVC/Clang/GCC)** | **Rust (`rustc 1.98`)** | **Go (`1.26`)** | **Zig (`0.15.x`)** |
|---|---|---|---|---|---|
| **Self-Hosted Compiler** | **100% Pure Aether (`16,350` LOC)**, SHA-256 bit-exact fixed point in **`162 ms`** (`845 KB`) | C/C++ (millions of LOC) | Rust frontend + **LLVM** backend | Go (100% self-hosted, no LLVM) | Zig (self-hosted debug Linux/macOS; **LLVM** for Release & Win64) |
| **External Backend / Linker Required** | **ZERO** (PE64 multi-DLL, ELF64, Native JIT & Wasm32 directly) | External assembler + linker | **LLVM** + system linker | None | **LLVM** for Release builds & Windows |
| **Generics, Reflection & Layouts** | **Monomorphized `[T]`** + **`@sizeof`/`@alignof`/`@fields`/`@type_name`** + **`@repr(C)`/`@packed`/`@align`** + **Purity-Fused `stage`** | Templates + `constexpr` + `alignas` | Monomorphized generics + `#[repr(...)]` | Generics (no reflection/comptime) | `comptime` generics, reflection & `packed struct` |
| **Capability-Typed Native FFI** | **`extern "dll"`** emits multi-DLL PE64 IAT + live JIT `LoadLibraryA` **with `with pure` / effect enforcement (`E0402`/`E0401`)**, zero `.lib`! | Unchecked ABI (`#include` + `.lib`) | `unsafe extern "C"` (needs `.lib`/linker) | cgo (C compiler + high call overhead) | `@cImport` (C headers + linker) |
| **Memory Safety, `?` & Cleanup** | **Zero-GC**: NLL Borrow (`E0301`–`E0306`) + **Rust `?`** + LIFO RAII + **Effect-Unified `defer`** (`0` leaks!) | Manual (UB, UAF, data races) | **Zero-GC** NLL Borrow + `?` + `Drop` | Tracing GC + `defer` | Manual + `try` + `defer`/`errdefer` |
| **Built-in Formal Verifier & Lemmas** | **Automatic `Octagon × Congruence`**, **Zero-cost ghost `lemma`**, **Tamper-evident `--cert`**, bounded exhaustive `match`, **counterexamples** | None | None built-in (external Kani/Verus) | None | None |
| **SIMD, Concurrency & Networking** | Direct **256-bit AVX2+FMA3 (`f64x4` + `i64x4`)** + `spawn`/`join`, `Chan.close()`, **bidirectional `select`**, race-checked 20T `parallel_for` (`14.48 ms`!) + pure-Aether **TCP (`std/net.ae`) & HTTP/1.1 (`std/http.ae`)** | Intrinsics + OpenMP (unchecked races) | `std::simd` (nightly) + Rayon + `tokio` | Goroutines + `select` + `net/http` (GC) | `@Vector` + OS threads (manual sync) |
| **Single-Binary Toolchain** | PE64 + ELF64 + Native JIT + Wasm32 + Spec VM + JSON-RPC 2.0 LSP + fmt + REPL + test + `hash` + `--cert` + Flywheel (`845 KB`!) | Separate tools | Separate tools | `go` CLI (`gopls` separate) | `zig` CLI (`zls` separate) |

---

## Part 2 — Aether `v1.4.0` vs Emerging Systems Languages (Rattle, Blood, Ichor / `ichorc`)

| Dimension | **Aether `v1.4.0`** (`JesstLe/aether`) | **Rattle** (`anthropics/rattle`) | **Blood** (`jkindrix/blood`)* | **Ichor / `ichorc`** (`yetone/ichor`) |
|---|---|---|---|---|
| **Compiler Implementation** | **18 modular pure-Aether files (`15,279` LOC)** + stdlib/net/http/flywheel = `16,350` LOC — zero Rust/C/LLVM | Rust-like compiler + **AnTT** proof assistant + **Lean** `x86-model` | **Self-hosted in Blood (~103K LOC)** (`6.3×` larger) | **Single 8,227-line monolithic file** (`ichorc.ichor`) |
| **Native Backend & Throughput** | **ZERO external compiler/linker** — direct x86_64+AVX2 (`f64x4`+`i64x4`) (**`1.26×` Rust `-O3`, `1.75×` MSVC `/O2`, `1.91×` Go!**) in **`24.19 ms`** | Verified Linux x86-64 backend (research preview) | Targets **LLVM 18** | Prints LLVM IR text & invokes external **`clang -O3`** + **`gzip`** |
| **Self-Hosting Proof** | **True native PE64 machine-code fixed point** (`SHA-256(Stage-2) == SHA-256(Stage-3)`, `845 KB`, **`162 ms`**) | Research preview | 3-gen bootstrap **via LLVM 18** | Compares **LLVM IR `.ll` text** |
| **Verification, Lemmas & Certs** | **Automatic (zero proof scripts!)**: `stage` feeding `Octagon×Congruence`, **Zero-cost ghost `lemma`**, **Tamper-evident `--cert`** bound to AST SHA-256, bounded exhaustive `match`, **counterexamples** | **Full dependent types** & manual/LLM AnTT proofs (highest higher-order expressiveness; requires proof authoring) | Linear/affine types & escape analysis | Octagon **capped at `24` vars**; wipes loop vars; no congruence, staging, lemmas, or counterexamples |
| **Effects, Polymorphism & Hashing** | **Compile-time NLL Borrow** + **Zero-GC Native x86_64 Multi-Shot Delimited Continuations** + **Effect Polymorphism (`with E`)** + **Content-Addressed AST SHA-256 (`aether hash`)** (`0` leaks!) | Ownership/borrow + formal proofs (no algebraic effects) | **Runtime generational refs** + multi-shot algebraic effects + content-addressed code | No borrow checker; static capability lint only (no runtime effects or hashing) |
| **Networking, Concurrency & DX** | **Pure-Aether TCP (`std/net.ae`) + HTTP/1.1 (`std/http.ae`)**, `spawn`, `Chan.close()`, **bidirectional `select`**, 20T×AVX2 `parallel_for` (`14.48 ms`), `f64x4`+`i64x4`, LSP, JIT REPL, fmt, Wasm32 VM, **42/42 audit** | `AGENTS.md` LLM proof skills | Multiple dispatch | Single-threaded; no FFI/net/LSP/REPL/fmt |

> *\*Note on Blood*: [`jkindrix/blood`](https://github.com/jkindrix/blood) is the self-hosted LLVM 18 systems language with algebraic effects & generational references compared above; [`anomalyco/blood`](https://github.com/anomalyco/blood) is a separate typed-effects/services language by the OpenCode team.

---

## Part 3 — Honest Summary: Where Each Wins

- **Aether `v1.4.0` vs Rust / C / Go / Zig**: **Aether `v1.4.0` beats Rust 1.98 `-O3` (`1.26×`), MSVC C `/O2` (`1.75×`), and Go 1.26 (`1.91×`) on 6-kernel single-core geomean with ZERO LLVM**, compiles **`11.9×–62.2×` faster**, hits **`14.48 ms`** on 20-thread `parallel_for` × AVX2 (`22.7×–23.6×` vs single-core Rust/C/Go), AND uniquely unifies monomorphized generics + compile-time reflection + Rust `?` + native multi-shot delimited continuations + effect polymorphism + zero-cost ghost `lemma` proofs + tamper-evident `--cert` + canonical AST SHA-256 + pure-Aether HTTP/1.1 + `f64x4`/`i64x4` AVX2 in a single `845 KB` zero-dependency binary. **Rust/C/Go/Zig still win** on decades of production library ecosystems, multi-OS/ARM64 native hosts, and LLVM scheduling on arbitrary unstructured scalar FP (`nbody`).
- **Aether `v1.4.0` vs Ichor (`ichorc`)**: **Aether wins cleanly across every dimension** (zero-dep native execution faster than LLVM `-O3` geomean, `162 ms` PE64 SHA-256 self-hosting, generics/reflection, staging + inter-procedural `Octagon×Congruence` + ghost `lemma` + `--cert`, native multi-shot effects + effect polymorphism + `defer`, capability-typed multi-DLL FFI + TCP/HTTP 1.1, NLL borrow safety + `?` + 0 leaks, 20T×AVX2 concurrency + bidirectional `select`, 42/42 audit, LSP/JIT/REPL/Spec VM).
- **Aether `v1.4.0` vs Blood & Rattle**: Aether `v1.4.0` now absorbs **Blood's multi-shot delimited continuations (zero-GC, 0 leaks!), effect polymorphism, and content-addressed AST SHA-256**, plus **Rattle's zero-cost ghost `lemma` proofs and machine-verifiable `--cert` certificates**, while keeping zero-LLVM `162 ms` self-hosting (`845 KB`) and direct AVX2 performance; **Blood** still offers multiple dispatch, and **Rattle** offers arbitrary higher-order dependent-type theorem proving (AnTT + Lean `x86-model`).
