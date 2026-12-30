<div align="center">

# Aether 1.0 (`.ae`)

**A 100% self-hosted, zero-dependency, provably safe, effectful native systems programming language.**

*Entire compiler, register-allocating x86_64+SSE2 backend, PE64/ELF64 linker, Native JIT, Win32 multi-threading runtime, WebAssembly 1.0 compiler & Spec VM, reduced-product static verifier, NLL borrow checker, algebraic effects, JSON-RPC 2.0 LSP, formatter, REPL, self-optimization flywheel driver, and standard library — written in **100% pure Aether (`12,653` LOC)** with **ZERO Rust, ZERO C/C++, ZERO MSVC, ZERO Clang, and ZERO LLVM**.*

<p>
  <a href="README.md"><strong>English</strong></a> ·
  <a href="README_CN.md">简体中文</a> ·
  <a href="docs/COMPARISON.md"><strong>vs C/Rust/Go/Zig &amp; Rattle/Blood/Ichor</strong></a> ·
  <a href="docs/SPEC.md">Language Spec</a> ·
  <a href="docs/flywheel/HISTORY.md">Flywheel Ledger</a> ·
  <a href="tests/audit_25.ps1">25/25 Audit</a>
</p>

<p>
  <img src="https://img.shields.io/badge/version-v1.2.0%20(SemVer%20x.x.x)-3b82f6?style=flat-square" alt="Version v1.2.0" />
  <img src="https://img.shields.io/badge/implementation-100%25%20Pure%20Aether%20(12%2C653%20LOC)-0ea5e9?style=flat-square" alt="100% Pure Aether" />
  <img src="https://img.shields.io/badge/dependencies-ZERO%20Rust%20%7C%20C%20%7C%20LLVM%20%7C%20Linker-10b981?style=flat-square" alt="Zero Dependencies" />
  <img src="https://img.shields.io/badge/self--host-SHA--256%20Bit--Exact%20Fixed%20Point-8b5cf6?style=flat-square" alt="Fixed Point" />
  <img src="https://img.shields.io/badge/audit-25%2F25%20PASSED-22c55e?style=flat-square" alt="25/25 Audit" />
  <img src="https://img.shields.io/badge/license-MIT-f59e0b?style=flat-square" alt="MIT License" />
</p>

</div>

---

## Key Verified Metrics

| Metric | Verified Result | Notes |
|---|---|---|
| **Compiler + Stdlib + Flywheel** | **`12,653` LOC pure Aether** | 15 compiler modules (`11,814` LOC) + 3 stdlib (`744` LOC) + `tools/flywheel.ae` (`95` LOC); zero Rust/C/LLVM |
| **Full Self-Compile** | **`110 ms` → `628,224` bytes** | **`7.85×` faster** than `v1.0.0` (`863 ms`); compiles all 15 modules directly to Win64 PE32+ (`kernel32.dll` only) |
| **Self-Host Fixed Point** | **`SHA-256(Stage-2) == SHA-256(Stage-3)`** | `BF640D30F1DCFAA430D61CA73D23166BDBDA7CDF0D6BF86FAEB73AE90E7C4F55` |
| **Compile Speed (`bench`)** | **`25.71 ms`** | **11.7× faster than `rustc`**, **12.4× faster than Go**, **68.3× faster than MSVC `cl`** |
| **Pure-Aether Scalar x64** | **`1.02×` MSVC `/O2` · `1.12×` Go geomean** | **BEATS BOTH MSVC C `/O2` & Go 1.26** (beats Rust `-O` `1.03×` on `collatz`, Go `1.64×` on `nbody`, ZERO LLVM!) |
| **20-Thread `parallel_for`** | **`48.34 ms` (`2.52×` faster than `v1.0.0`)** | **`6.96×` faster than single-core C**, **`6.88×` vs Rust**, **`7.11×` vs Go** (bit-exact `188259895`) |
| **Anti-Cheat Audit** | **`25/25 PASSED, 0 FAILED`** | Executed standalone by `bin/aether.exe` with zero Rust/Cargo/C/MSVC/Clang installed |
| **Memory Safety & Leaks** | **`0` leaked allocations** | Verified via atomic `lock xadd` `--check-leaks` across JIT, PE64, Effect Aborts, Stdlib & 20T threads |

---

## Live Pure-Aether Wasm32 Showcase

[`site/app.ae`](site/app.ae) + [`std/ui.ae`](std/ui.ae) compile directly via `bin/aether.exe build --backend=wasm32` into [`site/aether_site.wasm`](site/aether_site.wasm) (`7,294` bytes, **`2 ms`**, zero `wasm-ld`, **0 HTML tags** inside `.wasm`, verified by Node.js v24 V8 `WebAssembly.validate == true` and live Chromium rendering with 0 console errors):

<p align="center">
  <img src="docs/assets/wasm32-showcase.png" alt="Aether 1.0 Live Pure-Aether Wasm32 Declarative UI & Mandelbrot Fractal Showcase" width="760" />
</p>

---

## Quick Start (Zero External Dependencies)

[`bin/aether.exe`](bin/aether.exe) is the verified self-hosted compiler binary (Windows x86_64, importing only 30 `kernel32.dll` APIs — no Rust, C compiler, MSVC, Clang, LLVM, or linker required).

### 1. Run the Pure-Aether Self-Optimization Flywheel & Verify Fixed Point

```powershell
# Run the 100% pure-Aether flywheel driver (3-stage bootstrap + pure-Aether SHA-256 + benchmarks!)
.\bin\aether.exe build tools\flywheel.ae -o build\flywheel.exe
.\build\flywheel.exe

# Or step through manually:
mkdir build -Force | Out-Null
.\bin\aether.exe build --profile compiler\main.ae -o build\aether_s1.exe
.\build\aether_s1.exe build --profile compiler\main.ae -o build\aether_s2.exe
.\build\aether_s2.exe build --profile compiler\main.ae -o build\aether_s3.exe

(Get-FileHash build\aether_s2.exe -Algorithm SHA256).Hash
(Get-FileHash build\aether_s3.exe -Algorithm SHA256).Hash
# Expected identical SHA-256 (v1.2.0):
# BF640D30F1DCFAA430D61CA73D23166BDBDA7CDF0D6BF86FAEB73AE90E7C4F55
```

### 2. Everyday CLI Commands

```powershell
# Run instantly via in-process Native x86_64 JIT with 0-byte memory leak audit
.\bin\aether.exe run --jit --check-leaks examples\tour.ae

# Build a standalone Windows PE64 .exe (zero external compiler/linker)
.\bin\aether.exe build examples\tour.ae -o build\tour.exe --check-leaks
.\build\tour.exe

# Run native Win32 20-thread concurrency (spawn, Chan[T], parallel_for, 0 leaks)
.\bin\aether.exe build examples\concurrency.ae -o build\conc.exe --check-leaks
.\build\conc.exe

# Cross-compile standalone Linux x86_64 ELF64 binary directly from Windows
.\bin\aether.exe build --backend=elf64 examples\tour.ae -o build\tour_linux

# Compile directly to WebAssembly 1.0 (zero wasm-ld) and run on built-in Spec VM
.\bin\aether.exe build --backend=wasm32 examples\wasm_compute.ae -o build\compute.wasm
.\bin\aether.exe wasm-run build\compute.wasm fib 20

# Export static verification proof certificates (Octagon x Congruence)
.\bin\aether.exe verify --json examples\verify_showcase.ae

# Run inline unit tests, canonical formatter, x64 inspector, JIT REPL, or JSON-RPC 2.0 LSP
.\bin\aether.exe test examples\unit_tests.ae
.\bin\aether.exe fmt examples\tour.ae
.\bin\aether.exe inspect --x64 examples\tour.ae
.\bin\aether.exe repl
.\bin\aether.exe lsp

# Run the complete 25/25 anti-cheat soundness, safety & self-hosting audit
pwsh -NoProfile -ExecutionPolicy Bypass -File tests\audit_25.ps1
```

---

## Language Highlights

### 1. Reduced-Product Static Verification (`Octagon DBM × Granger Congruence`) & Counterexamples

Aether's pure-Aether verifier ([`compiler/verify.ae`](compiler/verify.ae)) combines a dynamic arbitrary-$N$ $2N \times 2N$ Octagon Difference-Bound Matrix with a Granger Congruence domain ($a\mathbb{Z}+b$), Kleene widening, first-class refinement types, and concrete counterexample synthesis:

```aether
type Percent = { p: i64 | 0 <= p && p <= 100 }

fn safe_div(a: i64, b: i64) -> i64
    requires b > 0
{
    a / b   // div0_elided statically!
}

// Impossible in Octagon-only verifiers: k is unbounded ([-inf, +inf]),
// yet Granger Congruence proves (2*k + 1) ∈ 2Z+1 -> NEVER 0 -> div0_elided!
fn divide_by_odd(a: i64, k: i64) -> i64 {
    let denom = 2 * k + 1
    a / denom
}
```

When an obligation fails (`safe_div(42, 0)` or `apply_discount(150)`), Aether rejects compilation (`V0001`/`V0002`) and synthesizes a concrete counterexample (`= counterexample: p = 150`). In editors, `aether lsp` surfaces reduced-product invariants (`[-∞, +∞] ∩ 2Z+1`) directly on hover.

### 2. True Executable Algebraic Effects (`effect` / `perform` / `handle` / `resume`)

```aether
effect State {
    op get() -> i64
    op put(v: i64) -> ()
}

fn bump() -> i64 with State {
    let cur = perform State.get()
    perform State.put(cur + 10)
    perform State.get()
}

var s: i64 = 32
let r = handle { bump() } with {
    State.get() => resume(s),
    State.put(v) => { s = v; resume(()) }
}
```

- **Compile-time effect safety**: unhandled effects (`E0401`) and impure calls inside `with pure` (`E0402`) are rejected statically.
- **Zero-GC native execution**: tail-resumptive handlers run allocation-free over a native x86_64 evidence stack; abortive handlers unwind deterministically to handler landing pads while executing every local LIFO RAII destructor (**0 leaked allocations**).

### 3. NLL Borrow Checking, Unboxed Stack Values & Race-Free Multi-Core Concurrency

- **NLL Ownership & Borrow Checker** ([`compiler/types.ae`](compiler/types.ae)): statically prevents use-after-move (`E0301`), immutability violation (`E0302`), XOR aliasing `&x` + `&mut x` (`E0303`), mutating while borrowed (`E0304`), returning dangling local references (`E0305`), and unsynchronized writes inside `parallel_for` (`E0306`).
- **Zero-GC Value Semantics**: `struct`, `enum`, tuples `(A, B)`, and fixed arrays `[T; N]` live unboxed on the stack; heap containers (`Vec`, `Bytes`, `Map`, `BinaryHeap`, `Chan`, `OwnedStr`, `StringBuilder`, `Arena`) are freed deterministically via LIFO RAII drops.
- **Native Win32 Multi-Threading** ([`compiler/x64_rt.ae`](compiler/x64_rt.ae)): `spawn { ... }` / `handle.join()`, `CRITICAL_SECTION` + `CONDITION_VARIABLE` `Chan[T]`, and `GetSystemInfo`-scaled `parallel_for i in lo..hi { ... }` emitted directly in x86_64 machine code with zero C/OpenMP runtime.

---

## Compiler Architecture (`12,653` LOC Pure Aether)

```mermaid
flowchart LR
    Src[".ae Source + std/"] --> Lex["lexer.ae + parser.ae"]
    Lex --> Types["types.ae (Types, Traits, Effects, NLL Borrow)"]
    Types --> Verify["verify.ae (Octagon × Congruence + Counterexamples)"]
    Verify --> X64["x64_gen.ae + x64_enc.ae + x64_rt.ae"]
    Verify --> Wasm["wasm.ae (Wasm32 Emitter + Spec VM)"]
    Verify --> LSP["lsp.ae (JSON-RPC 2.0) / fmt.ae"]
    X64 --> PE["pe64.ae (Standalone .exe)"]
    X64 --> ELF["elf64.ae (Linux ELF64)"]
    X64 --> JIT["jit.ae (In-Process VirtualAlloc JIT)"]
```

| Module | LOC | Responsibility |
|---|---:|---|
| [`compiler/common.ae`](compiler/common.ae) | 911 | Token/AST/Type/x64/PE64 constants, flat arenas, diagnostics with counterexamples & LSP diag buffers |
| [`compiler/lexer.ae`](compiler/lexer.ae) | 319 | Newline-aware lexer (`0x`/`0b`/`0o`/dec, pure-Aether IEEE-754 `f64` parser with zero `strtod`, f-strings) |
| [`compiler/parser.ae`](compiler/parser.ae) | 1,437 | Pratt + recursive-descent parser, cycle-safe multi-file `use` loader, full language grammar |
| [`compiler/fmt.ae`](compiler/fmt.ae) | 123 | Canonical idempotent formatter (`aether fmt [--write]`) |
| [`compiler/types.ae`](compiler/types.ae) | 883 | Type checker, traits (`E0210`), exhaustiveness (`E0501`), effect rows (`E0401`/`E0402`), NLL borrow & race checker (`E0301`–`E0306`) |
| [`compiler/verify.ae`](compiler/verify.ae) | 1,194 | Arbitrary-$N$ `Octagon DBM × Granger Congruence` reduced product, Kleene widening, `V0001`–`V0004`, counterexamples, `--json` certificates |
| [`compiler/x64_enc.ae`](compiler/x64_enc.ae) | 309 | Intel SDM x86_64 GPR (`RAX..R15`) + SSE2 (`XMM0..XMM15`, `sqrtsd`, `ucomisd`, `cvtsi2sd`) + `lock xadd` + SIB encoder |
| [`compiler/x64_rt.ae`](compiler/x64_rt.ae) | 1,189 | Pure x86_64 Win64 runtime importing only 30 `kernel32.dll` APIs (leak-tracked heap, `Vec`/`Bytes`/`str`, Win32 threads/`Chan`/`parallel_for`, algebraic effect evidence stack) |
| [`compiler/x64_gen.ae`](compiler/x64_gen.ae) | 2,190 | Register-allocating x86_64+SSE2 codegen (5 GPRs + 10 XMMs, direct-flag branches, inline `sqrtsd`, inline Octagon-elided indexing, O(1) `become` TCO, LIFO RAII, abort landing pads) |
| [`compiler/pe64.ae`](compiler/pe64.ae) | 244 | Standalone Windows x86_64 PE32+ `.exe` emitter (16 MiB stack reserve, zero external linker) |
| [`compiler/elf64.ae`](compiler/elf64.ae) | 97 | Standalone Linux x86_64 ELF64 cross-compiler emitter |
| [`compiler/jit.ae`](compiler/jit.ae) | 88 | In-process Native x86_64 JIT via Win32 `VirtualAlloc` + live IAT resolution |
| [`compiler/wasm.ae`](compiler/wasm.ae) | 835 | Direct WebAssembly 1.0 `.wasm` emitter + built-in Wasm32 Spec Interpreter VM |
| [`compiler/lsp.ae`](compiler/lsp.ae) | 262 | JSON-RPC 2.0 Language Server (`initialize`, `didOpen`/`didChange`, `publishDiagnostics`, `hover`, `documentSymbol`) |
| [`compiler/main.ae`](compiler/main.ae) | 280 | Unified pure-Aether CLI (`build`, `run`, `test`, `check`, `verify`, `fmt`, `inspect`, `repl`, `wasm-run`, `lsp`) |
| [`std/runtime.ae`](std/runtime.ae) | 613 | Pure-Aether `Map`, 8-ary `BinaryHeap`, Quicksort, strict RFC 8259 JSON, FIPS 180-4 SHA-256, RFC 4648 Base64, CRC-32C |
| [`std/ui.ae`](std/ui.ae) / [`std/math.ae`](std/math.ae) | 124 | Pure-Aether declarative Wasm32 DOM/CSSOM/Canvas UI library & math helpers |

---

## Benchmarks (`Intel Core i5-14600K`, 14C/20T, Windows x86_64)

Reproduce: `pwsh -NoProfile -ExecutionPolicy Bypass -File bench\run_bench.ps1` (results saved in [`bench/results.json`](bench/results.json)).
Methodology: Identical pure scalar algorithms across all 4 languages, 1 warmup + 5 cyclic-interleaved rounds, median reported, **strict bit-exact checksum verification on every round**. **Aether `v1.2.0` runs 100% through its own pure-Aether x86_64+SSE2 backend (`bin/aether.exe`) with ZERO C/MSVC/Clang/LLVM/Rust.**

### Compile Times (`bench/bench_aether.ae` vs Rust / Go / MSVC C)

| Toolchain | Compile Time | Relative Speed | Notes |
|---|---:|---:|---|
| **Aether `v1.2.0` (`bin/aether.exe`, Pure x64)** | **25.71 ms** | **1.0× (baseline)** | **Zero external compiler/linker** (`kernel32.dll` only) |
| Rust 1.98 (`rustc -C opt-level=3`) | 299.71 ms | 11.7× slower | LLVM backend |
| Go 1.26 (`go build`) | 319.60 ms | 12.4× slower | Native Go compiler |
| MSVC C 19.44 (`cl /O2 /Oi /Ot /fp:precise`) | 1,755.55 ms | 68.3× slower | `vcvars64` + `cl.exe` + `link.exe` |

### Track A — Pure Scalar Kernels (Pure-Aether Direct x86_64+SSE2 vs C/Rust/Go, 6/6 Bit-Exact)

| Kernel | Aether `v1.2.0` (Pure x64) | MSVC C `/O2` | Aether vs C | Rust 1.98 `-O` | Aether vs Rust | Go 1.26 | Aether vs Go | Bit-Exact Checksum |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `collatz` (`1..2,000,000`) | **202.96 ms** | 341.50 ms | **1.68×** | 209.11 ms | **1.03×** | 303.00 ms | **1.49×** | `277182223` |
| `nbody` (`5M f64` orbits) | **86.56 ms** | 74.90 ms | **0.87×** | 72.05 ms | **0.83×** | 141.72 ms | **1.64×** | `538264891` |
| `tail_lcg` (`50M become` steps) | **48.71 ms** | 49.04 ms | **1.01×** | 12.03 ms | 0.25× | 49.22 ms | **1.01×** | `2060502201` |
| `mandelbrot` (`2000×2000 f64`) | **366.65 ms** | 336.27 ms | **0.92×** | 332.48 ms | **0.91×** | 343.76 ms | **0.94×** | `188259895` |
| `sieve` (`50M` primes `Bytes`) | **317.12 ms** | 292.43 ms | **0.92×** | 293.64 ms | **0.93×** | 293.75 ms | **0.93×** | `3001134` |
| `quicksort` (`2M i64`) | **130.77 ms** | 115.92 ms | **0.89×** | 119.19 ms | **0.91×** | 118.60 ms | **0.91×** | `1625905169` |
| **Geometric Mean** | — | — | **1.02× C** | — | **0.74× Rust** | — | **1.12× Go** | **6/6 EXACT** |

### Track B — Pure-Aether Native Win32 20-Thread `parallel_for` (Zero C/LLVM/OpenMP)

| Mode (`bench/bench_parallel.ae`, `2000×2000` Mandelbrot) | Time | Speedup | Bit-Exact Checksum |
|---|---:|---:|---:|
| Pure-Aether Single-Core Sequential (`v1.2.0`) | 366.65 ms | 1.00× | `188259895` |
| **Pure-Aether `parallel_for` (20 Win32 threads)** | **48.34 ms** | **7.58×** (**6.96× faster than single-core C**, **6.88× vs Rust**, **7.11× vs Go**) | `188259895` |

> See full multi-generation flywheel progression (`v1.0.0` → `v1.1.0` → `v1.2.0`) in [`docs/flywheel/HISTORY.md`](docs/flywheel/HISTORY.md).

---

## How Aether Compares — Mainstream & Emerging Languages

> Full forensic breakdown & "Who Wins & By How Much" scorecard: **[`docs/COMPARISON.md`](docs/COMPARISON.md)** (plus deep-dive [`docs/VS_ICHOR.md`](docs/VS_ICHOR.md)).

### vs Mainstream Systems Languages (`C/C++`, `Rust`, `Go`, `Zig`)

| Dimension | **Aether `v1.2.0`** | **C / C++** | **Rust** | **Go** | **Zig `0.15`** |
|---|---|---|---|---|---|
| **External Backend / Linker** | **ZERO** (`613 KB`, `kernel32.dll` only) | Linker + MSVC/Clang | **LLVM** + linker | None | **LLVM** (Release & Win64) |
| **Compile Speed (`bench`)** | **`25.71 ms`** (`110 ms` full self-host) | `1,756 ms` (`68.3×` slower) | `300 ms` (`11.7×` slower) | `320 ms` (`12.4×` slower) | Fast debug (Linux/macOS), LLVM release |
| **Memory Safety** | **Zero-GC** NLL Borrow (`E0301`–`E0306`) + RAII | Manual (UB/UAF) | **Zero-GC** NLL Borrow | Tracing GC | Manual + runtime safety checks |
| **Built-in Static Verifier** | **Automatic `Octagon × Congruence`** + Counterexamples | None | External (Kani/Verus) | None | None |
| **Executable Algebraic Effects** | **Yes** (`effect`/`perform`/`handle`/`resume`) | No | No | No | No |
| **Built-in Wasm32 + Spec VM + LSP + REPL** | **All in 1 binary (`613 KB`)** | Separate tools | Separate tools | Separate `gopls` | Separate `zls` |
| **Scalar Perf (Zero LLVM)** | **`1.02×` C / `1.12×` Go** (beats Rust `1.03×` on `collatz`) | `1.00×` baseline | `1.38×` C (LLVM `-O3`) | `0.91×` C | ~`1.0×` C (LLVM Release) |

### vs Emerging Systems Languages (`Rattle`, `Blood`, `Ichor / ichorc`)

| Dimension | **Aether `v1.2.0`** | **Rattle** (`anthropics/rattle`) | **Blood** (`jkindrix/blood`) | **Ichor / `ichorc`** (`yetone/ichor`) |
|---|---|---|---|---|
| **Compiler & Size** | **15 pure-Aether modules (`12,653` LOC)** | Rust-like + **AnTT** prover + **Lean** `x86-model` | Self-hosted in Blood (~103K LOC) | Single 8,227-line file (`ichorc.ichor`) |
| **Native Backend Dependency** | **ZERO** (direct x86_64+SSE2 **`1.02×` C / `1.12×` Go**) | Verified x86-64 Linux backend (research preview) | **LLVM 18** | External **`clang -O3`** + `gzip` (fails without `clang`) |
| **Self-Host Fixed Point** | **Native PE64 binary SHA-256** (`110 ms`) | Research preview | 3-gen bootstrap **via LLVM 18** | Compares **LLVM IR `.ll` text** |
| **Verification** | **Automatic** dynamic `Octagon × Congruence`, Refinements, **Counterexamples** (no proof scripts) | **Full dependent types** & manual/LLM AnTT proofs (strongest expressiveness) | Linear/affine types + escape analysis | Octagon **capped at 24 vars**, wipes loop vars, no congruence/counterexamples |
| **Memory Safety** | **Zero-cost static NLL Borrow** + unboxed stack + 0 leaks | Ownership/borrow + formal proofs | **Runtime generational refs** (Vale-style) | No borrow checker; heap structs; `str.concat` leaks |
| **Algebraic Effects** | **Executable** native evidence stack + RAII abort | No | **Executable** (Koka-style, multi-shot) | Static capability lint only (**no runtime**) |
| **Multi-Core & DX** | **20T `parallel_for` (`48.3 ms`)** + LSP + REPL + fmt + Flywheel | LLM Agent Skills (`AGENTS.md`) | Multiple dispatch + content-addressed code | Single-threaded; CLI only (no LSP/REPL/fmt) |

---

## Repository Structure

```text
.
├── bin/aether.exe       # Verified self-hosted pure-Aether compiler (613 KB, Win64)
├── compiler/            # 15 pure-Aether compiler modules (11,814 LOC)
├── std/                 # Pure-Aether stdlib: runtime.ae, ui.ae, math.ae (744 LOC)
├── tools/               # Pure-Aether self-optimization flywheel driver (flywheel.ae)
├── examples/            # Tour, verifier showcase, concurrency, Wasm32, unit tests
├── tests/               # 25/25 anti-cheat audit (audit_25.ps1) & stdlib differential tests
├── bench/               # Cross-language benchmark suite (Aether vs C / Rust / Go) & results.json
├── site/                # Live pure-Aether Wasm32 showcase (app.ae -> aether_site.wasm)
├── docs/                # SPEC.md, VS_ICHOR.md, flywheel/HISTORY.md & browser screenshot
├── aether.toml          # Workspace manifest
└── LICENSE              # MIT License
```

> *Note on `bench/`*: `bench/bench_c.c`, `bench/bench_rs.rs`, and `bench/bench_go.go` exist solely as external competitor comparison baselines for `bench/run_bench.ps1` and are not part of Aether's compiler or runtime. Historical Stage-0 Rust bootstrap commits remain accessible in Git history (`f0889ef`).

---

## Honest Scope & Roadmap

- **Native runtime host**: `bin/aether.exe` currently runs natively on Windows x86_64 (importing only `kernel32.dll`) while cross-compiling standalone Linux x86_64 ELF64 (`--backend=elf64`) and portable WebAssembly 1.0 (`--backend=wasm32`). Native Linux/macOS host builds and ARM64 codegen are future milestones.
- **Optimization trade-off**: Aether 1.0 intentionally ships **zero** LLVM/MSVC/Clang dependency — every x86_64+SSE2 instruction is emitted directly by our `2,190`-line pure-Aether codegen in `27.5 ms`. Adding SSA LICM and AVX2/SSE SIMD auto-vectorization is the next performance step for FP-heavy kernels (`mandelbrot`/`nbody`).
- **Algebraic effects**: Tail-resumptive and single-shot abortive handlers are fully implemented with deterministic LIFO RAII unwinding (0 leaked allocations); multi-shot delimited continuations (`resume` invoked multiple times per `perform`) are out of scope for `1.0.x`.

## Versioning

Aether follows **Semantic Versioning (`MAJOR.MINOR.PATCH` / `x.x.x`)**, starting at **`v1.0.0`**:
- **Patch (`1.0.x`)**: bug fixes, verifier/codegen improvements, and documentation updates without breaking changes.
- **Minor (`1.x.0`)**: backward-compatible language, stdlib, backend, and tooling features.
- **Major (`x.0.0`)**: breaking language or ABI changes.

## License

Released under the [MIT License](LICENSE).
