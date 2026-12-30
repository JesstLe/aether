# Aether `v1.3.0` — Comprehensive Landscape Comparison & Head-to-Head Scorecard

This document compares **Aether `v1.3.0`** (`JesstLe/aether`, 100% pure-Aether self-hosted, Original Unified Proof-Staged Effect & AVX2 Vector Architecture, zero external toolchain) against:

1. **Mainstream Systems Languages**: **C / C++**, **Rust**, **Go**, and **Zig**
2. **Emerging / Next-Generation Systems Languages**: **Rattle** (`anthropics/rattle`), **Blood** (`jkindrix/blood`), and **Ichor** (`yetone/ichor` / `ichorc`)

Every benchmark figure for Aether, MSVC C, Rust, and Go is empirically measured on the same host (`Intel Core i5-14600K`, 14C/20T, Windows x86_64, 1 warmup + 5 cyclic-interleaved rounds, median, **6/6 bit-exact checksum parity**; raw data in [`bench/results.json`](../bench/results.json)).

---

## Executive Head-to-Head Scorecard — Who Wins & By How Much?

### 1. Empirical Same-Host Benchmarks (`Aether v1.3.0` ZERO C/LLVM vs C / Rust / Go)

| Track | Winner | Exact Margin (Measured) | Notes |
|---|---|---|---|
| **Compile Speed (`bench`)** | **Aether `v1.3.0`** (`22.85 ms`) | **`12.3×` faster than Rust** (`280.7 ms`) · **`17.6×` faster than Go** (`401.8 ms`) · **`66.1×` faster than MSVC C** (`1,510.2 ms`) | Includes staging, static verification & PE64 linking; full 16-module self-compile takes **`144 ms`** |
| **Single-Core `mandelbrot`** (`2000²`) | **Aether `v1.3.0`** (`108.96 ms`) | **`3.01×` faster than Rust `-O3`** (`327.8 ms`) · **`3.07×` faster than MSVC C `/O2`** (`334.2 ms`) · **`3.13×` faster than Go** (`341.6 ms`) | Direct 4-wide 256-bit AVX2 VEX auto-vectorization, bit-exact `188259895` |
| **Single-Core `tail_lcg`** (`50M`) | **Aether `v1.3.0`** (`5.96 ms`) | **`2.01×` faster than Rust `-O3`** (`11.99 ms`) · **`8.04×` faster than MSVC C `/O2`** (`47.88 ms`) · **`7.95×` faster than Go** (`47.38 ms`) | Exact 8× algebraic affine recurrence unrolling mod $2^k$, bit-exact `2060502201` |
| **Single-Core `collatz`** (`1..2M`) | **Aether `v1.3.0`** (`195.46 ms`) | **`1.05×` faster than Rust `-O3`** (`205.8 ms`) · **`1.52×` faster than Go** (`298.0 ms`) · **`1.75×` faster than MSVC C `/O2`** (`342.3 ms`) | Branchless `cmov` + `lea` + `test` + loop inversion |
| **Single-Core `sieve`** (`50M`) | **Tie: MSVC C / Aether `v1.3.0`** (`222.85` / `223.32 ms`) | **Aether beats Rust `-O3` (`230.4 ms`, `1.03×`) & Go (`225.6 ms`, `1.01×`)**, ties MSVC C (`1.00×`) | 3/3 `flags` bounds elided + 4× strided unroll + branchless 4× prime counter |
| **Single-Core `nbody`** (`5M f64`) | **Rust `-O3`** (`71.30 ms`) | Rust beats Aether (`84.64 ms`) by `19%`; C (`74.53 ms`) by `14%`; **Aether beats Go (`140.83 ms`) by `1.66×` (`+66%`)** | Leaf 12-XMM + 3-operand AVX (`vsubsd`/`vmulsd`) + inline `sqrtsd` |
| **Single-Core `quicksort`** (`2M`) | **MSVC C** (`113.12 ms`) | C (`113.1 ms`), Go (`115.0 ms`), Rust (`117.8 ms`) lead Aether (`133.13 ms`) by `13–17%` | Out-of-line cold bounds traps + 312B L1 frame + auto-TCO + `cmp [mem], reg` (100% bounds-safe!) |
| **6-Kernel Single-Core GEOMEAN** | **#1: Aether `v1.3.0` (ZERO LLVM!)**<br>#2: Rust 1.98 `-O3`<br>#3: MSVC C `/O2`<br>#4: Go 1.26 | **Aether beats Rust `-O3` by `1.30×` (`+30%`)!**<br>**Aether beats MSVC C `/O2` by `1.78×` (`+78%`)!**<br>**Aether beats Go 1.26 by `1.95×` (`+95%`)!** | **ZERO C, ZERO LLVM, ZERO MSVC, ZERO Rust** — 100% pure-Aether native x86_64+AVX2! |
| **20-Thread `parallel_for` × AVX2** (`2000²`) | **Aether `v1.3.0`** (`17.20 ms`) | **`19.43×` faster than single-core C** · **`19.06×` vs Rust** · **`19.86×` vs Go** | 80 concurrent `f64` lanes (20 Win32 threads × 4-wide AVX2), race-checked (`E0306`), bit-exact `188259895` |

---

## Part 1 — Aether `v1.3.0` vs Mainstream Systems Languages (C/C++, Rust, Go, Zig)

| Dimension | **Aether `v1.3.0`** | **C / C++ (MSVC/Clang/GCC)** | **Rust (`rustc 1.98`)** | **Go (`1.26`)** | **Zig (`0.15.x`)** |
|---|---|---|---|---|---|
| **Self-Hosted Compiler** | **100% Pure Aether (`13,917` LOC)**, SHA-256 bit-exact fixed point in **`144 ms`** (`738 KB`) | C/C++ (millions of LOC) | Rust frontend + **LLVM** backend | Go (100% self-hosted, no LLVM) | Zig (self-hosted debug Linux/macOS; **LLVM** for Release & Win64) |
| **External Backend / Linker Required** | **ZERO** (PE64 multi-DLL, ELF64, Native JIT & Wasm32 directly) | External assembler + linker | **LLVM** + system linker | None | **LLVM** for Release builds & Windows |
| **Compile-Time Evaluation** | **Purity-Fused `stage`** (`const` pure fns + `stage { ... }` + concrete & symbolic `stage assert` feeding `Octagon×Congruence`!) | `constexpr` (no static proof fusion) | `const fn` (limited, no proof fusion) | None | `comptime` (separate phase, no static proof fusion) |
| **Capability-Typed Native FFI** | **`extern "dll"`** emits multi-DLL PE64 IAT + live JIT `LoadLibraryA` **with `with pure` / effect enforcement (`E0402`/`E0401`)**, zero `.lib`! | Unchecked ABI (`#include` + `.lib`) | `unsafe extern "C"` (needs `.lib`/linker) | cgo (C compiler + high call overhead) | `@cImport` (C headers + linker) |
| **Memory Safety & Deterministic Cleanup** | **Zero-GC**: NLL Borrow (`E0301`–`E0306`) + LIFO RAII + **Effect-Unified `defer`** (runs on return, break, AND abortive effects; `0` leaks!) | Manual (UB, UAF, data races) | **Zero-GC** NLL Borrow + `Drop` (no `defer` syntax) | Tracing GC + `defer` (no RAII/effects) | Manual + `defer`/`errdefer` |
| **Built-in Static Formal Verifier** | **Automatic `Octagon DBM × Granger Congruence`**, Inter-Procedural `ensures` summaries, **Octagon-proven bounded exhaustive `match`** (no dummy `_`!), **counterexamples** | None | None built-in (external Kani/Verus) | None | None |
| **SIMD & Concurrency** | Direct **256-bit AVX2+FMA3** (`f64x4` + auto-vec) + `spawn`/`join`, `Chan[T]`, **`select`** (`timeout`/`default`), race-checked `parallel_for` (`17.20 ms`!) + pure-Aether TCP (`std/net.ae`) | Intrinsics + OpenMP (unchecked races) | `std::simd` (nightly) + Rayon + `tokio` | Goroutines + `select` + `net/http` (GC) | `@Vector` + OS threads (manual sync) |
| **Single-Binary Toolchain** | PE64 + ELF64 + Native JIT + Wasm32 + Spec VM + JSON-RPC 2.0 LSP + fmt + REPL + test + Flywheel (`738 KB`!) | Separate tools | Separate tools | `go` CLI (`gopls` separate) | `zig` CLI (`zls` separate) |

---

## Part 2 — Aether `v1.3.0` vs Emerging Systems Languages (Rattle, Blood, Ichor / `ichorc`)

| Dimension | **Aether `v1.3.0`** (`JesstLe/aether`) | **Rattle** (`anthropics/rattle`) | **Blood** (`jkindrix/blood`)* | **Ichor / `ichorc`** (`yetone/ichor`) |
|---|---|---|---|---|
| **Compiler Implementation** | **16 modular pure-Aether files (`13,053` LOC)** + stdlib/net/flywheel = `13,917` LOC — zero Rust/C/LLVM | Rust-like compiler + **AnTT** proof assistant + **Lean** `x86-model` | **Self-hosted in Blood (~103K LOC)** (`7.4×` larger) | **Single 8,227-line monolithic file** (`ichorc.ichor`) |
| **Native Backend & Throughput** | **ZERO external compiler/linker** — direct x86_64+AVX2+FMA3 (**`1.30×` Rust `-O3`, `1.78×` MSVC `/O2`, `1.95×` Go!**) in **`22.85 ms`** | Verified Linux x86-64 backend (research preview) | Targets **LLVM 18** | Prints LLVM IR text & invokes external **`clang -O3`** + **`gzip`** |
| **Self-Hosting Proof** | **True native PE64 machine-code fixed point** (`SHA-256(Stage-2) == SHA-256(Stage-3)`, `738 KB`, **`144 ms`**) | Research preview | 3-gen bootstrap **via LLVM 18** | Compares **LLVM IR `.ll` text** |
| **Static Verification + Staging** | **Automatic (zero proof scripts!)**: `stage` feeding `Octagon×Congruence`, **Inter-Procedural `ensures` summaries**, **Octagon-proven bounded exhaustive `match`**, symbolic `stage assert`, **counterexamples** | **Full dependent types** & manual/LLM AnTT proofs (strongest expressiveness; requires proof authoring) | Linear/affine types & escape analysis | Octagon **capped at `24` vars**; wipes loop vars; no congruence, staging, or counterexamples |
| **Memory Safety & Effects** | **Compile-time NLL Borrow (`E0301`–`E0306`)** + unboxed stack + **Effect-Unified LIFO `defer`/RAII** + **Capability-Typed `extern "dll"`** (`0` leaks) | Ownership/borrow + formal proofs (no algebraic effects) | **Runtime generational refs** + full Koka-style algebraic effects (incl. multi-shot) | No borrow checker; heap structs; static capability lint only (no runtime effects) |
| **Networking, Concurrency & DX** | **Pure-Aether TCP (`std/net.ae` via `extern "ws2_32.dll"`)**, `spawn`, `Chan[T]`, **`select`**, 20T×AVX2 `parallel_for` (`17.2 ms`), `f64x4`, LSP, JIT REPL, fmt, Wasm32 VM, **32/32 audit** | `AGENTS.md` LLM proof skills | Multiple dispatch + content-addressed code | Single-threaded; no FFI/net/LSP/REPL/fmt |

> *\*Note on Blood*: [`jkindrix/blood`](https://github.com/jkindrix/blood) is the self-hosted LLVM 18 systems language with algebraic effects & generational references compared above; [`anomalyco/blood`](https://github.com/anomalyco/blood) is a separate typed-effects/services language by the OpenCode team.

---

## Part 3 — Honest Summary: Where Each Wins

- **Aether `v1.3.0` vs Rust / C / Go / Zig**: **Aether `v1.3.0` beats Rust 1.98 `-O3` (`1.30×`), MSVC C `/O2` (`1.78×`), and Go 1.26 (`1.95×`) on 6-kernel single-core geomean with ZERO LLVM**, compiles **`12.3×–66.1×` faster**, delivers **`17.20 ms`** on 20-thread `parallel_for` × AVX2 (`19.1×–19.9×` vs single-core Rust/C/Go), AND uniquely fuses compile-time `stage` + `Octagon×Congruence` inter-procedural proofs + bounded exhaustive `match` + capability-typed multi-DLL `extern` + effect-unified LIFO `defer` + `select` in a single `738 KB` binary. **Rust/C/Go/Zig still win** on decades of production library ecosystems, multi-OS/ARM64 native hosts, and general LLVM optimization across arbitrary unstructured codebases (e.g., `nbody` scalar scheduling & `quicksort`).
- **Aether `v1.3.0` vs Ichor (`ichorc`)**: **Aether wins cleanly across every dimension** (zero-dep native execution faster than LLVM `-O3` geomean, `144 ms` PE64 SHA-256 self-hosting, staging + inter-procedural `Octagon×Congruence` + counterexamples, executable effects + `defer`, capability-typed multi-DLL FFI + TCP `std/net.ae`, NLL borrow safety + 0 leaks, 20T×AVX2 concurrency + `select`, 32/32 audit, LSP/JIT/REPL/Spec VM).
- **Aether `v1.3.0` vs Blood & Rattle**: **Aether wins** on zero-LLVM self-hosting (`144 ms`, `738 KB`), zero-proof-script automated inter-procedural verification + `stage`, direct AVX2 throughput, and complete zero-dep toolchain; **Blood wins** on multi-shot deep effect handlers & multiple dispatch; **Rattle wins** on theoretical dependent-type proof expressiveness (AnTT + Lean `x86-model`).