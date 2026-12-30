# Aether `v1.2.0` — Comprehensive Landscape Comparison & Head-to-Head Scorecard

This document compares **Aether `v1.2.0`** (`JesstLe/aether`, 100% pure-Aether self-hosted, zero external toolchain) against:

1. **Mainstream Systems Languages**: **C / C++**, **Rust**, **Go**, and **Zig**
2. **Emerging / Next-Generation Systems Languages**: **Rattle** (`anthropics/rattle`), **Blood** (`jkindrix/blood`), and **Ichor** (`yetone/ichor` / `ichorc`)

Every benchmark figure for Aether, MSVC C, Rust, and Go is empirically measured on the same host (`Intel Core i5-14600K`, 14C/20T, Windows x86_64, 1 warmup + 5 cyclic-interleaved rounds, median, **6/6 bit-exact checksum parity**; raw data in [`bench/results.json`](../bench/results.json)).

---

## Executive Head-to-Head Scorecard — Who Wins & By How Much?

### 1. Empirical Same-Host Benchmarks (`Aether v1.2.0` ZERO C/LLVM vs C / Rust / Go)

| Track | Winner | Exact Margin (Measured) | Notes |
|---|---|---|---|
| **Compile Speed (`bench`)** | **Aether `v1.2.0`** (`25.71 ms`) | **`11.7×` faster than Rust** (`299.7 ms`) · **`12.4×` faster than Go** (`319.6 ms`) · **`68.3×` faster than MSVC C** (`1,755.6 ms`) | Includes static verification + PE64 linking; full 15-module self-compile takes **`110 ms`** |
| **Pure Scalar `collatz`** (`1..2M`) | **Aether `v1.2.0`** (`202.96 ms`) | **`1.03×` faster than Rust LLVM `-O`** (`209.1 ms`) · **`1.49×` faster than Go** (`303.0 ms`) · **`1.68×` faster than MSVC C** (`341.5 ms`) | Branchless `cmov` + `lea` + `test` + loop inversion |
| **Pure Scalar `nbody`** (`5M f64`) | **Rust `-O`** (`72.05 ms`) | Rust beats Aether (`86.56 ms`) by `20%`; C (`74.90 ms`) by `16%`; **Aether beats Go (`141.72 ms`) by `1.64×` (`+64%`)** | Leaf 12-XMM pinning + `movapd` + `.rdata` f64 pool + inline `sqrtsd` |
| **Pure Scalar `tail_lcg`** (`50M`) | **Rust `-O`** (`12.03 ms`*) | Rust LLVM unrolls LCG ILP (`4.0×`); **Aether (`48.71 ms`) beats MSVC C (`49.04 ms`, `1.01×`) & Go (`49.22 ms`, `1.01×`)** | O(1) `become` `jmp` at 5-cycle serial LCG hardware floor |
| **Pure Scalar `mandelbrot`** (`2000²`) | **Rust `-O`** (`332.48 ms`) | Rust beats Aether (`366.65 ms`) by `10%`; C (`336.27 ms`) by `9%`; Go (`343.76 ms`) by `7%` | Within 6–10% of LLVM/MSVC/Go with zero LLVM |
| **Pure Scalar `sieve`** (`50M`) | **MSVC C** (`292.43 ms`) | C/Rust/Go (`~293 ms`) beat Aether (`317.12 ms`) by `7–8%` | All 3/3 `flags` bounds checks statically elided by Octagon+`isqrt` |
| **Pure Scalar `quicksort`** (`2M`) | **MSVC C** (`115.92 ms`) | C (`115.9 ms`) beats Aether (`130.77 ms`) by `13%`; Go/Rust (`~119 ms`) by `10%` | Out-of-line cold bounds traps + 312B L1 frame + auto-TCO (100% bounds-safe!) |
| **6-Kernel Scalar Geomean** | **1st: Rust (`1.35×` vs Aether)**<br>**2nd: Aether `v1.2.0`**<br>**3rd: MSVC C `/O2`**<br>**4th: Go 1.26** | **Aether beats MSVC C `/O2` by `1.02×` (`+2%`)**<br>**Aether beats Go 1.26 by `1.12×` (`+12%`)**<br>Rust `-O` leads Aether by `1.35×` (LLVM `tail_lcg` unroll) | **ZERO C, ZERO LLVM, ZERO MSVC, ZERO Rust** — 100% pure-Aether native x86_64+SSE2! |
| **20-Thread `parallel_for`** (`2000²`) | **Aether `v1.2.0`** (`48.34 ms`) | **`6.96×` faster than single-core C** · **`6.88×` vs Rust** · **`7.11×` vs Go** | Built-in data-race-checked (`E0306`) Win32 thread pool, bit-exact `188259895` |

---

## Part 1 — Aether `v1.2.0` vs Mainstream Systems Languages (C/C++, Rust, Go, Zig)

| Dimension | **Aether `v1.2.0`** | **C / C++ (MSVC/Clang/GCC)** | **Rust (`rustc 1.98`)** | **Go (`1.26`)** | **Zig (`0.15.x`)** |
|---|---|---|---|---|---|
| **Self-Hosted Compiler** | **100% Pure Aether (`12,653` LOC)**, SHA-256 bit-exact fixed point in **`110 ms`** | C/C++ (millions of LOC) | Rust frontend + **LLVM** backend | Go (100% self-hosted, no LLVM) | Zig (self-hosted x86_64 debug on Linux/macOS; **LLVM** for Release & Windows) |
| **External Backend / Linker Required** | **ZERO** (PE64, ELF64, Native JIT & Wasm32 directly; imports only 30 `kernel32.dll` APIs) | External assembler + linker (`link.exe`/`lld`) | **LLVM** + system linker | None (native compiler/linker) | **LLVM** for Release builds & Windows targets |
| **Memory Safety Model** | **Zero-GC**: NLL Borrow Checker (`E0301`–`E0306`) + unboxed stack structs/enums + LIFO RAII + atomic `--check-leaks` (`0` leaks) | Manual (UB, UAF, data races possible) | **Zero-GC**: Industry-standard NLL borrow checker + `Send`/`Sync` | **Tracing GC** (runtime pauses, heap escape) | Manual (explicit allocators, runtime safety checks in Debug/ReleaseSafe) |
| **Built-in Static Formal Verifier** | **Automatic `Octagon DBM × Granger Congruence (aZ+b)`**, Refinement Types, `requires`/`ensures`/`invariant`, **concrete counterexamples** | None built-in | None built-in (external tools: Kani/Verus/Prusti) | None | None |
| **Executable Algebraic Effects** | **Yes** (`effect`/`perform`/`handle`/`resume`, tail-resumptive + RAII-safe abortive unwind + `with pure`) | No | No | No | No |
| **Multi-Core Concurrency** | Native Win32 `spawn`/`join`, `Chan[T]`, data-race-checked `parallel_for` (`E0306`) | `std::thread` / OpenMP (unchecked races) | `std::thread` / Rayon (compile-time `Send`/`Sync`) | Goroutines + channels (runtime race detector) | OS threads / async I/O (manual sync) |
| **WebAssembly + Built-in VM** | Direct zero-`wasm-ld` Wasm32 emitter (`2 ms`) + **built-in Wasm32 Spec VM** | Requires LLVM/`emsdk`/`wasm-ld` | Requires LLVM + `wasm-ld` | Native Wasm/WASI target (includes GC runtime) | LLVM/self-hosted Wasm target (no built-in Spec VM) |
| **Built-in Toolchain (Single Binary)** | PE64 + ELF64 + Native JIT + Wasm32 + Spec VM + JSON-RPC 2.0 LSP + Formatter + JIT REPL + Unit Tests + Flywheel (`613 KB` total!) | Separate tools (`cl`, `clangd`, `clang-format`, `lldb`) | Separate tools (`rustc`, `cargo`, `rust-analyzer`, `rustfmt`) | Unified `go` CLI (`gopls` separate) | Unified `zig` CLI (`zls` separate) |
| **Ecosystem & Production Maturity** | Early `v1.2.0` systems toolchain (Win64 host) | Decades of production libraries & hardware targets | Massive crates.io ecosystem, LLVM `-O3` peak throughput | Huge cloud/network stdlib & tooling | Growing systems/C-interop ecosystem, `comptime` |

---

## Part 2 — Aether `v1.2.0` vs Emerging Systems Languages (Rattle, Blood, Ichor / `ichorc`)

| Dimension | **Aether `v1.2.0`** (`JesstLe/aether`) | **Rattle** (`anthropics/rattle`) | **Blood** (`jkindrix/blood`)* | **Ichor / `ichorc`** (`yetone/ichor`) |
|---|---|---|---|---|
| **Compiler Implementation** | **15 modular pure-Aether files (`11,814` LOC)** + stdlib/flywheel = `12,653` LOC — zero Rust/C/LLVM | Rust-like compiler + **AnTT** proof assistant (230k+ Mathlib theorems) + **Lean/AnTT** `x86-model` | **Self-hosted in Blood (~103K LOC)**, 3-generation byte-identical bootstrap (`8.1×` larger) | **Single 8,227-line monolithic file** (`compiler/ichorc.ichor`) with ~90 globals |
| **Native Backend & External Dependencies** | **ZERO external compiler or linker** — direct register-allocating x86_64+SSE2 (`1.02×` C / `1.12×` Go scalar!) in **`25.7 ms`** | Aims at verified self-hosted $O_3$ x86-64 Linux backend refined against formal `x86-model` | Targets **LLVM 18** on host | Prints LLVM IR text and invokes external **`clang -O3`** + **`gzip`** (fails if `clang` is missing) |
| **Self-Hosting Proof** | **True native PE64 machine-code fixed point** (`SHA-256(Stage-2) == SHA-256(Stage-3)`, `613 KB`, **`110 ms`**) | Research preview (verified backend in progress) | 3-gen byte-identical bootstrap **via LLVM 18** | `Stage-1 == Stage-2` compares **LLVM IR `.ll` text** (needs `clang` for binaries) |
| **Static Verification Approach** | **Fully automatic (zero proof scripts!)**: Dynamic arbitrary-$N$ `Octagon DBM × Granger Congruence (aZ+b)`, Kleene widening, block projection, incremental closure, `isqrt` bounds, Refinement Types, **automatic counterexamples** | **Full dependent types & manual/LLM-authored formal proofs** in AnTT (strongest theoretical expressiveness; requires proof authoring) | Linear/affine type checking & escape analysis (no Octagon/Congruence or theorem prover) | Octagon DBM **capped at `OCT_MAX_V = 24`**; wipes loop-mutated vars; **no congruence** (cannot prove `2*k+1 != 0`); no refinement types; no counterexamples |
| **Memory Safety Model** | **Compile-time NLL Borrow Checker (`E0301`–`E0306`)** + unboxed stack structs/enums + LIFO RAII (**0 runtime overhead**, **0 leaks**) | Rust-style ownership & borrow checker + formal verification | **Runtime generational references** (catches UAF at runtime; escape analysis elides stack checks) + linear/affine types | No `&T`/`&mut T` borrow checker; heap-allocates (`malloc`) every user struct/enum; `str.concat` leaks |
| **Algebraic Effects** | **Executable native x86_64 evidence stack**: tail-resumptive (zero alloc) + abortive RAII unwind (0 leaks) + static `E0401`/`E0402` (`with pure`) | No algebraic effects | **Full Koka-inspired algebraic effects** (including multi-shot/deep handlers) | **Static capability lint only** (`with pure` / `fs.Read`) — **no runtime `effect`/`perform`/`handle`/`resume`** |
| **Multi-Core Concurrency** | **Native Win32 threads**: `spawn`/`join`, `Chan[T]`, data-race-checked `parallel_for` (`48.34 ms` on 20 threads) | Systems concurrency under formal verification | Effect-based concurrency | Single-threaded only (`1.00×` ceiling) |
| **Developer Tooling (DX / AX)** | Built-in **JSON-RPC 2.0 LSP** (`Octagon×Congruence` hover + counterexamples), **Native JIT REPL**, **Formatter**, **`test` runner**, **Wasm32 Spec VM**, **`--profile`**, **Pure-Aether Flywheel** | `AGENTS.md` / Agent Skills designed for LLM-assisted proof authoring | Golden test suite & CLI compiler | CLI build + Python soundness audit (`tests/soundness_audit.py`); no LSP/REPL/formatter |
| **Audit & Status** | Active `v1.2.0` SemVer, **25/25 anti-cheat audit passing**, `613 KB` runnable binary in repo | Unmaintained research preview (not for production) | Pre-release one-person research compiler | `v0.1.0` (`14/14` soundness audit) |

> *\*Note on Blood*: [`jkindrix/blood`](https://github.com/jkindrix/blood) is the self-hosted LLVM 18 systems language with algebraic effects & generational references compared above; [`anomalyco/blood`](https://github.com/anomalyco/blood) is a separate typed-effects/services language by the OpenCode team.

---

## Part 3 — Honest Summary: Where Each Wins

- **Aether `v1.2.0` vs Ichor (`ichorc`)**: **Aether wins 9–1** (only loses if `clang` is installed and you benchmark LLVM `-O3` LCG unrolling; Aether wins on zero-dep native execution, `110 ms` binary SHA-256 self-hosting, dynamic `Octagon×Congruence` + counterexamples, executable algebraic effects, NLL borrow checking + 0 leaks, 20-thread concurrency, modular architecture, 25/25 audit, and built-in LSP/JIT/REPL/Spec VM).
- **Aether `v1.2.0` vs Blood (`jkindrix/blood`)**: **Aether wins** on zero-LLVM self-hosting (`8.1×` smaller codebase, `110 ms` self-compile), zero-runtime-overhead NLL borrow safety, automatic `Octagon×Congruence` verification, and built-in LSP/JIT/Wasm32 VM; **Blood wins** on paradigm breadth (multi-shot deep handlers, multiple dispatch, content-addressed code) and LLVM 18 peak optimization.
- **Aether `v1.2.0` vs Rattle (`anthropics/rattle`)**: **Rattle wins** on theoretical theorem-proving expressiveness (full Cubical dependent types in AnTT + formal Lean `x86-model`); **Aether wins** on zero-proof-script full automation, executable algebraic effects, active `v1.2.0` runnable zero-dep self-hosted binary, and complete IDE/Wasm32/JIT toolchain.
- **Aether `v1.2.0` vs C / Rust / Go / Zig**: **Aether beats MSVC C `/O2` (`1.02×`) and Go 1.26 (`1.12×`) on pure scalar geomean with ZERO LLVM**, beats Rust/Go/C compile speed by **`11.7×–68.3×`**, and beats Rust `-O` on `collatz` (`1.03×`); **Rust/C/Zig/Go win** on production ecosystem maturity, multi-OS/ARM64 targets, and (for Rust/LLVM) peak auto-vectorized scalar throughput.
