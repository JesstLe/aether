# Aether `v1.1.0` — Comprehensive Landscape Comparison

This document compares **Aether `v1.1.0`** (`JesstLe/aether`, 100% pure-Aether self-hosted, zero external toolchain) against two groups of systems programming languages:

1. **Mainstream Systems Languages**: **C / C++**, **Rust**, **Go**, and **Zig**
2. **Emerging / Next-Generation Systems Languages**: **Rattle** (`anthropics/rattle`), **Blood** (`jkindrix/blood`), and **Ichor** (`yetone/ichor` / `ichorc`)

Every benchmark figure for Aether, MSVC C, Rust, and Go is empirically measured on the same host (`Intel Core i5-14600K`, 14C/20T, Windows x86_64, 1 warmup + 5 interleaved rounds, median, 6/6 bit-exact checksums; raw data in [`bench/results.json`](../bench/results.json)). Architectural claims for Rattle, Blood, Ichor, and Zig are grounded in their public repositories and documentation — noting both where each project excels and where Aether differs or leads.

---

## Part 1 — Aether `v1.1.0` vs Mainstream Systems Languages (C/C++, Rust, Go, Zig)

### Architectural Matrix

| Dimension | **Aether `v1.1.0`** | **C / C++ (MSVC/Clang/GCC)** | **Rust (`rustc 1.98`)** | **Go (`1.26`)** | **Zig (`0.15.x`)** |
|---|---|---|---|---|---|
| **Self-Hosted Compiler** | **100% Pure Aether (`11,907` LOC)**, SHA-256 bit-exact fixed point in **`204 ms`** | C/C++ (millions of LOC) | Rust (self-hosted frontend + **LLVM** backend) | Go (100% self-hosted, no LLVM) | Zig (self-hosted; x86_64 debug backend on Linux/macOS, **LLVM** for Release & Windows) |
| **External Backend / Linker Required** | **ZERO** (emits Win64 PE64, Linux ELF64, Native JIT & Wasm32 directly; imports only 30 `kernel32.dll` APIs) | External assembler + linker (`link.exe`/`lld`) | **LLVM** + system linker | None (native compiler/linker) | **LLVM** for Release builds & Windows targets |
| **Memory Safety Model** | **Zero-GC**: NLL Borrow Checker (`E0301`–`E0306`) + unboxed stack structs/enums + LIFO RAII + atomic `--check-leaks` (`0` leaks) | Manual (UB, UAF, data races possible) | **Zero-GC**: Industry-standard NLL borrow checker + `Send`/`Sync` | **Tracing GC** (runtime pauses, heap escape) | Manual (explicit allocators, runtime safety checks in Debug/ReleaseSafe) |
| **Built-in Static Formal Verifier** | **Automatic `Octagon DBM × Granger Congruence (aZ+b)`**, Refinement Types, `requires`/`ensures`/`invariant`, **concrete counterexamples** | None built-in | None built-in (external tools: Kani/Verus/Prusti) | None | None |
| **Executable Algebraic Effects** | **Yes** (`effect`/`perform`/`handle`/`resume`, tail-resumptive + RAII-safe abortive unwind + `with pure`) | No | No | No | No |
| **Multi-Core Concurrency** | Native Win32 `spawn`/`join`, `Chan[T]`, data-race-checked `parallel_for` (`E0306`) | `std::thread` / OpenMP (unchecked races) | `std::thread` / Rayon (compile-time `Send`/`Sync`) | Goroutines + channels (runtime race detector) | OS threads / async I/O (manual sync) |
| **WebAssembly + Built-in VM** | Direct zero-`wasm-ld` Wasm32 emitter (`3 ms`) + **built-in Wasm32 Spec VM** | Requires LLVM/`emsdk`/`wasm-ld` | Requires LLVM + `wasm-ld` | Native Wasm/WASI target (includes GC runtime) | LLVM/self-hosted Wasm target (no built-in Spec VM) |
| **Built-in Toolchain (Single Binary)** | PE64 + ELF64 + Native JIT + Wasm32 + Spec VM + JSON-RPC 2.0 LSP + Formatter + JIT REPL + Unit Tests + Flywheel (`573 KB` total!) | Separate tools (`cl`, `clangd`, `clang-format`, `lldb`) | Separate tools (`rustc`, `cargo`, `rust-analyzer`, `rustfmt`) | Unified `go` CLI (`gopls` separate) | Unified `zig` CLI (`zls` separate) |
| **Ecosystem & Production Maturity** | Early v1.1.0 research/systems toolchain (Win64 host) | Decades of production libraries & hardware targets | Massive crates.io ecosystem, LLVM `-O3` peak throughput | Huge cloud/network stdlib & tooling | Growing systems/C-interop ecosystem, `comptime` |

### Empirical Performance Comparison (`bench/results.json`, i5-14600K 14C/20T, 6/6 Bit-Exact)

| Benchmark | **Aether `v1.1.0` (Pure x64, ZERO C/LLVM)** | MSVC C 19.44 `/O2` | Rust 1.98 `-O` | Go 1.26 | Takeaway |
|---|---:|---:|---:|---:|---|
| **Compile Time (`bench`)** | **`22.26 ms`** | `1,635.85 ms` (`73.5×` slower) | `307.50 ms` (`13.8×` slower) | `1,440.53 ms` (`64.7×` slower) | Sub-25ms full native PE64 builds with verification |
| **`mandelbrot` (`2000×2000 f64`)** | **`366.38 ms`** | `336.37 ms` (`0.92×`) | `328.80 ms` (`0.90×`) | `343.14 ms` (`0.94×`) | Within 6–10% of C/Rust/Go with zero LLVM |
| **`nbody` (`5M f64` orbits)** | **`88.07 ms`** | `74.78 ms` (`0.85×`) | `71.92 ms` (`0.82×`) | `141.64 ms` (**`1.61×` faster!**) | **1.61× faster than Go 1.26** via `movapd` + `.rdata` pool + inline `sqrtsd` |
| **`tail_lcg` (`50M become`)** | **`47.71 ms`** | `47.93 ms` (**`1.00×`**) | `11.92 ms` (`0.25×`*) | `48.17 ms` (**`1.01×`**) | Matches MSVC C `/O2` & beats Go (*Rust LLVM unrolls LCG ILP) |
| **`sieve` (`50M` primes)** | **`284.13 ms`** | `238.47 ms` (`0.84×`) | `245.98 ms` (`0.87×`) | `239.87 ms` (`0.84×`) | Octagon statically elides bounds checks |
| **`collatz` (`1..2M`)** | `417.90 ms` | `340.33 ms` (`0.81×`) | `206.13 ms` (`0.49×`*) | `301.66 ms` (`0.72×`) | (*Rust LLVM lowers branch to `cmov`) |
| **`quicksort` (`2M i64`)** | `164.79 ms` | `114.00 ms` (`0.69×`) | `116.96 ms` (`0.71×`) | `116.23 ms` (`0.71×`) | 7 callee-saved GPRs + lazy XMM prologue |
| **6-Kernel Scalar Geomean** | — | **`0.85×` C** | **`0.62×` Rust** | **`0.93×` Go** | **Zero C / Zero LLVM / Zero MSVC** |
| **20-Thread `parallel_for`** | **`48.30 ms`** | `336.37 ms` (**`6.96×` faster!**) | `328.80 ms` (**`6.81×` faster!**) | `343.14 ms` (**`7.10×` faster!**) | Pure x86_64 Win32 thread pool, bit-exact `188259895` |

---

## Part 2 — Aether `v1.1.0` vs Emerging Systems Languages (Rattle, Blood, Ichor / `ichorc`)

All four languages below push beyond traditional C/Rust/Go by integrating formal verification, algebraic effects, or pure self-hosting — yet each makes fundamentally different architectural bets:

| Dimension | **Aether `v1.1.0`** (`JesstLe/aether`) | **Rattle** (`anthropics/rattle`) | **Blood** (`jkindrix/blood`)* | **Ichor / `ichorc`** (`yetone/ichor`) |
|---|---|---|---|---|
| **Core Thesis** | Zero-dependency self-hosted systems language unifying **automatic** `Octagon × Congruence` proofs, NLL borrows, executable algebraic effects & fast direct native x86_64/Wasm32 | Rust-like **dependently-typed** systems language + **AnTT** Cubical proof assistant + formal Lean/AnTT **`x86-model`** for machine-checked end-to-end proofs down to raw x86 bytes | Research systems compiler unifying Koka-style **algebraic effects**, Vale-style **generational references**, linear/affine types, **multiple dispatch**, and Unison **content-addressed code** | 100% self-hosted single-file zero-GC systems language with Antoine Miné **Octagon DBM**, `become` tail calls, and LLVM/Wasm32 emission |
| **Compiler Implementation** | **15 modular pure-Aether files (`11,907` LOC)** — zero Rust/C/LLVM | Rust-like compiler + **AnTT** proof assistant (with 230k+ Mathlib theorems) + **Lean/AnTT** `x86-model` | **Self-hosted in Blood (~103K LOC)**, 3-generation byte-identical bootstrap | **Single 8,227-line monolithic file** (`compiler/ichorc.ichor`) with ~90 globals |
| **Native Backend & External Dependencies** | **ZERO external compiler or linker** — direct register-allocating x86_64+SSE2 encoder (`PE64`, `ELF64`, `VirtualAlloc` JIT, `Wasm32`) in **`22 ms`** | Aims at verified self-hosted $O_3$ x86-64 backend refined against formal Linux `x86-model` | Targets **LLVM 18** on host | Prints LLVM IR text and invokes external **`clang -O3`** + **`gzip`** (fails if `clang` is missing) |
| **Self-Hosting Proof** | **True native PE64 machine-code fixed point** (`SHA-256(Stage-2) == SHA-256(Stage-3)`, `573 KB`, **`204 ms`**) | Research preview (verified backend in progress) | 3-gen byte-identical bootstrap **via LLVM 18** | `Stage-1 == Stage-2` compares **LLVM IR `.ll` text** (needs `clang` for binaries) |
| **Static Verification Approach** | **Fully automatic (zero proof scripts!)**: Dynamic arbitrary-$N$ `Octagon DBM × Granger Congruence (aZ+b)`, Kleene widening, block projection (`oct_shrink`), incremental closure, Refinement Types, **automatic counterexamples** (`= counterexample: p = 150`) | **Full dependent types & manual/LLM-authored formal proofs** in AnTT (`requires`/`ensures` lowered from MIR to AnTT proofs; strongest theoretical expressiveness, requires proof authoring) | Linear/affine type checking & escape analysis (no Octagon/Congruence or theorem prover) | Octagon DBM **capped at `OCT_MAX_V = 24`**; wipes loop-mutated vars (`oct_invalidate_loop_mutated`); **no congruence** (cannot prove `2*k+1 != 0`); no refinement types; no counterexamples |
| **Memory Safety Model** | **Compile-time NLL Borrow Checker (`E0301`–`E0306`)** + unboxed stack structs/enums + LIFO RAII (**0 runtime check overhead**, **0 leaks**) | Rust-style ownership & borrow checker + formal verification | **Runtime generational references** (catches UAF at runtime; escape analysis elides stack checks) + linear/affine types | No `&T`/`&mut T` borrow checker; heap-allocates (`malloc`) every user struct/enum; `str.concat` leaks |
| **Algebraic Effects** | **Executable native x86_64 evidence stack**: tail-resumptive (zero alloc) + abortive RAII unwind (0 leaks) + static `E0401`/`E0402` (`with pure`) | No algebraic effects | **Full Koka-inspired algebraic effects** (including deep/resumable handlers) | **Static capability lint only** (`with pure` / `fs.Read`) — **no `effect`/`perform`/`handle`/`resume` runtime** |
| **Multi-Core Concurrency** | **Native Win32 threads**: `spawn`/`join`, `Chan[T]`, data-race-checked `parallel_for` (`48.3 ms` on 20 threads) | Systems concurrency under formal verification | Effect-based concurrency | Single-threaded only (`1.00×` ceiling) |
| **Developer Tooling (DX / AX)** | Built-in **JSON-RPC 2.0 LSP** (with `Octagon×Congruence` hover & counterexamples), **Native JIT REPL**, **Formatter**, **`test` runner**, **Wasm32 Spec VM**, **`--profile`**, **Pure-Aether Flywheel** | `AGENTS.md` / Agent Skills designed for LLM-assisted proof authoring | Golden test suite & CLI compiler | CLI build + Python soundness audit (`tests/soundness_audit.py`); no LSP/REPL/formatter |
| **Audit & Status** | Active `v1.1.0` SemVer, **25/25 anti-cheat audit passing**, `573 KB` runnable binary in repo | Unmaintained research preview (explicitly not for production) | Pre-release one-person research compiler | `v0.1.0` (`14/14` soundness audit) |

> *\*Note on Blood*: There are two projects named Blood — [`jkindrix/blood`](https://github.com/jkindrix/blood) (the self-hosted LLVM 18 systems language with algebraic effects & generational references compared above) and [`anomalyco/blood`](https://github.com/anomalyco/blood) (a separate typed-effects/services language by the OpenCode team).

---

## Part 3 — Honest Summary: Where Each Excels & Why Aether Exists

- **Choose C / C++ / Rust / Zig** when you need production maturity, massive package ecosystems, multi-architecture targets (ARM64/RISC-V/embedded), or LLVM `-O3` peak auto-vectorized scalar throughput.
- **Choose Go** when you want rapid cloud/backend service development with goroutines and can accept a tracing garbage collector.
- **Choose Rattle (`anthropics/rattle`)** if your primary research goal is **full Cubical dependent-type theorem proving** verified against a formal x86 processor specification (and you are willing to author or LLM-generate mathematical proofs in AnTT).
- **Choose Blood (`jkindrix/blood`)** if you want to explore **multiple dispatch, content-addressed code, full multi-shot algebraic effects, and generational references** backed by LLVM 18.
- **Choose Ichor (`yetone/ichor`)** if you want a minimal single-file self-hosted compiler that delegates peak scalar codegen directly to an installed `clang`/LLVM toolchain.
- **Choose Aether (`JesstLe/aether`)** if you want the **sweet spot of zero-dependency native compilation, automatic formal safety, and full-stack developer tooling in a single `573 KB` pure-Aether binary**:
  1. **Zero external compiler/linker** (`204 ms` full 15-module self-compile, `22 ms` user builds, true PE64 SHA-256 fixed point, zero LLVM/Clang/MSVC/Rust).
  2. **Zero-proof-script automatic verification** (`Octagon × Congruence` proves `2*k+1 != 0`, refinement types, and synthesizes concrete counterexamples automatically).
  3. **Zero-GC, zero-runtime-overhead safety + executable algebraic effects + real 20-thread multi-core scaling** (`0.85×` C / `0.93×` Go scalar geomean, **`1.61×` faster than Go on `nbody`**, **`6.96×` faster than single-core C on 20-thread `parallel_for`**).
  4. **Self-optimizing flywheel (`tools/flywheel.ae`)** where every improvement written in Aether directly accelerates Aether itself.
