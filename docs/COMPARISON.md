# Aether `v1.4.1` — Comprehensive Landscape Comparison & Head-to-Head Scorecard

This document compares **Aether `v1.4.1`** (`JesstLe/aether`, 100% pure-Aether self-hosted, Full-Spectrum Unified Architecture + Gen-5 Optimizer, zero external toolchain) against:

1. **Mainstream Systems Languages**: **C / C++**, **Rust**, **Go**, **Zig**, and **Node.js** (real-world HTTP/scanner app)
2. **Emerging / Next-Generation Systems Languages**: **Rattle** (`anthropics/rattle`), **Blood** (`jkindrix/blood`), and **Ichor** (`yetone/ichor` / `ichorc`)

Every benchmark figure for Aether, MSVC C, Rust, Go, and Node.js is empirically measured on the same host (`Intel Core i5-14600K`, 14C/20T, Windows x86_64, 1 warmup + 5 cyclic-interleaved rounds, median, **bit-exact parity**; raw data in [`bench/results.json`](../bench/results.json) and [`bench/app_bench/results.json`](../bench/app_bench/results.json)).

---

## Executive Head-to-Head Scorecard — Who Wins & By How Much?

### 1. Empirical Same-Host Core Benchmarks (`Aether v1.4.1` ZERO C/LLVM vs C / Rust / Go)

| Track | Winner | Exact Margin (Measured) | Notes |
|---|---|---|---|
| **Compile Speed (`bench`)** | **Aether `v1.4.1`** (`26.07 ms`) | **`11.0×` faster than Rust** (`286.0 ms`) · **`14.3×` faster than Go** (`373.8 ms`) · **`63.7×` faster than MSVC C** (`1,660.6 ms`) | Includes monomorphization, staging, verification & PE64 linking; full 18-module self-compile takes **`174 ms`** |
| **Single-Core `mandelbrot`** (`2000²`) | **Aether `v1.4.1`** (`110.72 ms`) | **`3.00×` faster than Rust `-O3`** (`332.4 ms`) · **`3.05×` faster than MSVC C `/O2`** (`337.5 ms`) · **`3.15×` faster than Go** (`348.3 ms`) | Direct 4-wide 256-bit AVX2 VEX auto-vectorization, bit-exact `188259895` |
| **Single-Core `tail_lcg`** (`50M`) | **Aether `v1.4.1`** (`5.95 ms`) | **`2.00×` faster than Rust `-O3`** (`11.90 ms`) · **`8.00×` faster than MSVC C `/O2`** (`47.65 ms`) · **`8.04×` faster than Go** (`47.84 ms`) | Exact 8× algebraic affine recurrence unrolling mod $2^k$, bit-exact `2060502201` |
| **Single-Core `collatz`** (`1..2M`) | **Aether `v1.4.1`** (`202.08 ms`) | **`1.03×` faster than Rust `-O3`** (`207.6 ms`) · **`1.48×` faster than Go** (`298.2 ms`) · **`1.67×` faster than MSVC C `/O2`** (`338.2 ms`) | Branchless `cmov` + `lea` + `test` + loop inversion |
| **Single-Core `sieve`** (`50M`) | **Go 1.26** (`231.57 ms`) | **Aether (`241.72 ms`) beats Rust `-O3` (`242.31 ms`, `1.00×`)**, within `4%` of Go (`231.6 ms`) & C (`233.1 ms`) | 3/3 `flags` bounds elided + 4× strided unroll + branchless 4× prime counter |
| **Single-Core `quicksort`** (`2M`) | **MSVC C** (`113.01 ms`) | C (`113.0 ms`), Go (`114.7 ms`), Rust (`116.6 ms`) lead Aether (`125.07 ms`) by `7–10%` | Basic-block bounds-check CSE + out-of-line cold bounds traps + 312B L1 frame + auto-TCO (100% bounds-safe!) |
| **Single-Core `nbody`** (`5M f64`) | **Rust `-O3`** (`71.88 ms`) | Rust beats Aether (`85.79 ms`) by `19%`; C (`74.59 ms`) by `15%`; **Aether beats Go (`141.52 ms`) by `1.65×` (`+65%`)** | Leaf 12-XMM + 3-operand AVX (`vsubsd`/`vmulsd`) + inline `sqrtsd` |
| **6-Kernel Single-Core GEOMEAN** | **#1: Aether `v1.4.1` (ZERO LLVM!)**<br>#2: Rust 1.98 `-O3`<br>#3: MSVC C `/O2`<br>#4: Go 1.26 | **Aether beats Rust `-O3` by `1.30×` (`+30%`)!**<br>**Aether beats MSVC C `/O2` by `1.77×` (`+77%`)!**<br>**Aether beats Go 1.26 by `1.95×` (`+95%`)!** | **ZERO C, ZERO LLVM, ZERO MSVC, ZERO Rust** — 100% pure-Aether native x86_64+AVX2! |
| **20-Thread `parallel_for` × AVX2** (`2000²`) | **Aether `v1.4.1`** (`15.30 ms` Flywheel / `21.57 ms` `results.json`) | **`15.6×–22.1×` faster than single-core C** · **`15.4×–21.7×` vs Rust** · **`16.1×–22.8×` vs Go** | 80 concurrent `f64` lanes (20 Win32 threads × 4-wide AVX2), race-checked (`E0306`), bit-exact `188259895` |

### 2. Real-World Full-Stack Application Benchmark (`AetherScope`: 20T Repo Scan + NIST SHA-256 + Live HTTP/1.1 Server)

Parity-exact implementations in **Aether `v1.4.1`** ([`apps/aetherscope/`](../apps/aetherscope/)), **Rust 1.98 `-O3`**, **Go 1.26**, and **Node.js v24** ([`bench/app_bench/`](../bench/app_bench/)) scanning the entire `E:\bc` repository (`66` files, `20,697` code LOC, `767` functions, bit-exact SHA-256 on `911 KB` `bin/aether.exe` — **4/4 exact match**):

| Real-World Metric | **Aether `v1.4.1`** | **Rust 1.98 `-O3`** | **Go 1.26** | **Node.js v24** | Winner & Margin |
|---|---:|---:|---:|---:|---|
| **Compile Time** | **`32.98 ms`** | `1,063.35 ms` | `1,986.12 ms` | N/A | **Aether (`32.2×` vs Rust · `60.2×` vs Go)** |
| **Standalone Binary Size** | **`143.0 KB`** | `329.0 KB` | `8,651.5 KB` | `90,649.8 KB` rt | **Aether (`2.3×` vs Rust · `60.5×` vs Go · `634×` vs Node)** |
| **Cold CLI Scan Wall (5-rd med)** | **`16.88 ms`** (`8.68 ms` in-proc) | **`16.40 ms`** (`5.38 ms` in-proc) | `49.07 ms` (`3.28 ms` SHA-NI) | `108.82 ms` (`15.62 ms`) | **Rust / Aether virtual tie (`0.48 ms` apart); Aether `2.91×` Go & `6.45×` Node!** |
| **Cold Server First-200** | **`34.10 ms`** | `35.38 ms` | `57.42 ms` | `102.63 ms` | **Aether #1** (`1.68×` Go · `3.01×` Node) |
| **HTTP/1.1 Keep-Alive (`default`)** | **`2,469.1 req/s`** (`p50=5.43 ms`) | `2,301.1 req/s` (`p50=5.98 ms`) | `2,447.7 req/s` (`p50=6.66 ms`) | `2,421.7 req/s` (`p50=5.90 ms`) | **Aether #1 OVERALL!** (beats Go, Node & Rust `-O3`!) |
| **HTTP/1.1 `Connection: close`** | `2,517.7 req/s` (`p50=5.64 ms`) | `2,471.9 req/s` (`p50=5.69 ms`) | `2,099.4 req/s` (`p50=6.74 ms`) | **`2,545.9 req/s`** (`p50=5.22 ms`) | Node / Aether within `1.1%`; Aether beats Rust & Go (`1.20×`) |
| **Peak Working Set (RSS)** | **`5.97 MB`** | **`5.67 MB`** | `16.24 MB` | `58.39 MB` | Rust (`5.67 MB`) & Aether (`5.97 MB`): **`2.7×` leaner than Go · `9.8×` leaner than Node** |

---

## Part 1 — Aether `v1.4.1` vs Mainstream Systems Languages (C/C++, Rust, Go, Zig)

| Dimension | **Aether `v1.4.1`** | **C / C++ (MSVC/Clang/GCC)** | **Rust (`rustc 1.98`)** | **Go (`1.26`)** | **Zig (`0.15.x`)** |
|---|---|---|---|---|---|
| **Self-Hosted Compiler** | **100% Pure Aether (`16,973` LOC core)**, SHA-256 bit-exact fixed point in **`174 ms`** (`890 KB`) | C/C++ (millions of LOC) | Rust frontend + **LLVM** backend | Go (100% self-hosted, no LLVM) | Zig (self-hosted debug Linux/macOS; **LLVM** for Release & Win64) |
| **External Backend / Linker Required** | **ZERO** (PE64 multi-DLL, ELF64, Native JIT & Wasm32 directly) | External assembler + linker | **LLVM** + system linker | None | **LLVM** for Release builds & Windows |
| **Generics, Reflection & Layouts** | **Monomorphized `[T]`** + **`@sizeof`/`@alignof`/`@fields`/`@type_name`** + **`@repr(C)`/`@packed`/`@align`** + **Purity-Fused `stage`** | Templates + `constexpr` + `alignas` | Monomorphized generics + `#[repr(...)]` | Generics (no reflection/comptime) | `comptime` generics, reflection & `packed struct` |
| **Capability-Typed Native FFI** | **`extern "dll"`** emits multi-DLL PE64 IAT + live JIT `LoadLibraryA` **with `with pure` / effect enforcement (`E0402`/`E0401`)**, zero `.lib`! | Unchecked ABI (`#include` + `.lib`) | `unsafe extern "C"` (needs `.lib`/linker) | cgo (C compiler + high call overhead) | `@cImport` (C headers + linker) |
| **Memory Safety, `?` & Cleanup** | **Zero-GC**: NLL Borrow (`E0301`–`E0306`) + **Rust `?`** + LIFO RAII + **Effect-Unified `defer`** (`0` leaks!) | Manual (UB, UAF, data races) | **Zero-GC** NLL Borrow + `?` + `Drop` | Tracing GC + `defer` | Manual + `try` + `defer`/`errdefer` |
| **Built-in Formal Verifier & Lemmas** | **Automatic `Octagon × Congruence`**, **Zero-cost ghost `lemma`**, **Tamper-evident `--cert`**, bounded exhaustive `match`, **counterexamples** | None | None built-in (external Kani/Verus) | None | None |
| **SIMD, Concurrency & Networking** | Direct **256-bit AVX2+FMA3 (`f64x4` + `i64x4`)** + `spawn`/`join`, `Chan.close()`, **bidirectional `select`**, race-checked 20T `parallel_for` + pure-Aether **FS (`std/fs.ae`), TCP (`std/net.ae`) & Keep-Alive HTTP/1.1 (`std/http.ae`)** | Intrinsics + OpenMP (unchecked races) | `std::simd` (nightly) + Rayon + `tokio` | Goroutines + `select` + `net/http` (GC) | `@Vector` + OS threads (manual sync) |
| **Single-Binary Toolchain** | PE64 + ELF64 + Native JIT + Wasm32 + Spec VM + JSON-RPC 2.0 LSP + fmt + REPL + test + `hash` + `--cert` + Flywheel (`890 KB`!) | Separate tools | Separate tools | `go` CLI (`gopls` separate) | `zig` CLI (`zls` separate) |

---

## Part 2 — Aether `v1.4.1` vs Emerging Systems Languages (Rattle, Blood, Ichor / `ichorc`)

| Dimension | **Aether `v1.4.1`** (`JesstLe/aether`) | **Rattle** (`anthropics/rattle`) | **Blood** (`jkindrix/blood`)* | **Ichor / `ichorc`** (`yetone/ichor`) |
|---|---|---|---|---|
| **Compiler Implementation** | **18 modular pure-Aether files (`15,529` LOC)** + stdlib/fs/net/http/flywheel = `16,973` LOC (+ `1,149` LOC `AetherScope` app) — zero Rust/C/LLVM | Rust-like compiler + **AnTT** proof assistant + **Lean** `x86-model` | **Self-hosted in Blood (~103K LOC)** (`6.1×` larger) | **Single 8,227-line monolithic file** (`ichorc.ichor`) |
| **Native Backend & Throughput** | **ZERO external compiler/linker** — direct x86_64+AVX2 (`f64x4`+`i64x4`+leaf inline+`ror32`/`bswap32`) (**`1.30×` Rust `-O3`, `1.77×` MSVC `/O2`, `1.95×` Go!**) in **`26.07 ms`** | Verified Linux x86-64 backend (research preview) | Targets **LLVM 18** | Prints LLVM IR text & invokes external **`clang -O3`** + **`gzip`** |
| **Self-Hosting Proof** | **True native PE64 machine-code fixed point** (`SHA-256(Stage-2) == SHA-256(Stage-3)`, `890 KB`, **`174 ms`**) | Research preview | 3-gen bootstrap **via LLVM 18** | Compares **LLVM IR `.ll` text** |
| **Verification, Lemmas & Certs** | **Automatic (zero proof scripts!)**: `stage` feeding `Octagon×Congruence`, **Zero-cost ghost `lemma`**, **Tamper-evident `--cert`** bound to AST SHA-256, bounded exhaustive `match`, **counterexamples** | **Full dependent types** & manual/LLM AnTT proofs (highest higher-order expressiveness; requires proof authoring) | Linear/affine types & escape analysis | Octagon **capped at `24` vars**; wipes loop vars; no congruence, staging, lemmas, or counterexamples |
| **Effects, Polymorphism & Hashing** | **Compile-time NLL Borrow** + **Zero-GC Native x86_64 Multi-Shot Delimited Continuations** + **Effect Polymorphism (`with E`)** + **Content-Addressed AST SHA-256 (`aether hash`)** (`0` leaks!) | Ownership/borrow + formal proofs (no algebraic effects) | **Runtime generational refs** + multi-shot algebraic effects + content-addressed code | No borrow checker; static capability lint only (no runtime effects or hashing) |
| **Networking, Concurrency & DX** | **Pure-Aether FS (`std/fs.ae`), TCP (`std/net.ae`) + Keep-Alive HTTP/1.1 (`std/http.ae`)** + production **`AetherScope`** web app (`#1` HTTP Keep-Alive!), `spawn`, `Chan.close()`, **bidirectional `select`**, 20T×AVX2 `parallel_for`, `f64x4`+`i64x4`, LSP, JIT REPL, fmt, Wasm32 VM, **45/45 audit** | `AGENTS.md` LLM proof skills | Multiple dispatch | Single-threaded; no FFI/net/LSP/REPL/fmt |

> *\*Note on Blood*: [`jkindrix/blood`](https://github.com/jkindrix/blood) is the self-hosted LLVM 18 systems language with algebraic effects & generational references compared above; [`anomalyco/blood`](https://github.com/anomalyco/blood) is a separate typed-effects/services language by the OpenCode team.

---

## Part 3 — Honest Summary: Where Each Wins

- **Aether `v1.4.1` vs Rust / C / Go / Zig / Node.js**: **Aether `v1.4.1` beats Rust 1.98 `-O3` (`1.30×`), MSVC C `/O2` (`1.77×`), and Go 1.26 (`1.95×`) on 6-kernel single-core geomean with ZERO LLVM**, compiles **`11.0×–63.7×` faster**, AND on the real-world `AetherScope` full-stack app benchmark wins **`#1` compile speed (`32.98 ms`, `32.2×` Rust / `60.2×` Go)**, **`#1` binary size (`143.0 KB`, `2.3×` Rust / `60.5×` Go)**, **`#1` cold first-200 (`34.10 ms`)**, and **`#1` HTTP/1.1 Keep-Alive throughput (`2,469.1 req/s`, `p50=5.43 ms`)** while matching Rust `-O3` cold CLI wall time (`16.88 ms` vs `16.40 ms`) and beating Go (`2.91×`) and Node.js (`6.45×`)! **Rust/C/Go/Zig still win** on decades of production library ecosystems, hardware SHA-NI assembly intrinsics (`3.28 ms` Go in-proc), multi-OS/ARM64 native hosts, and LLVM scheduling on arbitrary unstructured scalar FP (`nbody`).
- **Aether `v1.4.1` vs Ichor (`ichorc`)**: **Aether wins cleanly across every dimension** (zero-dep native execution faster than LLVM `-O3` geomean, `174 ms` PE64 SHA-256 self-hosting, generics/reflection, staging + inter-procedural `Octagon×Congruence` + ghost `lemma` + `--cert`, native multi-shot effects + effect polymorphism + `defer`, capability-typed multi-DLL FFI + FS/TCP/Keep-Alive HTTP 1.1 + production `AetherScope` web app, NLL borrow safety + `?` + 0 leaks, 20T×AVX2 concurrency + bidirectional `select`, 45/45 audit, LSP/JIT/REPL/Spec VM).
- **Aether `v1.4.1` vs Blood & Rattle**: Aether `v1.4.1` absorbs **Blood's multi-shot delimited continuations (zero-GC, 0 leaks!), effect polymorphism, and content-addressed AST SHA-256**, plus **Rattle's zero-cost ghost `lemma` proofs and machine-verifiable `--cert` certificates**, while keeping zero-LLVM `174 ms` self-hosting (`890 KB`) and direct AVX2 performance; **Blood** still offers multiple dispatch, and **Rattle** offers arbitrary higher-order dependent-type theorem proving (AnTT + Lean `x86-model`).
