<div align="center">

# Aether 1.0 (`.ae`)

**A 100% self-hosted, zero-dependency, provably safe, effectful native systems programming language.**

*Entire compiler, register-allocating x86_64+AVX2+FMA3 backend, multi-DLL PE64/ELF64 linker, Native JIT, Win32 multi-threading runtime, WebAssembly 1.0 compiler & Spec VM, purity-fused compile-time staging (`stage`), inter-procedural `Octagon × Congruence` static verifier, NLL borrow checker, executable algebraic effects + unified `defer`, `select`, JSON-RPC 2.0 LSP, formatter, REPL, self-optimization flywheel driver, and pure-Aether stdlib + TCP networking — written in **100% pure Aether (`13,917` LOC)** with **ZERO Rust, ZERO C/C++, ZERO MSVC, ZERO Clang, and ZERO LLVM**.*

<p>
  <a href="README.md"><strong>English</strong></a> ·
  <a href="README_CN.md">简体中文</a> ·
  <a href="docs/COMPARISON.md"><strong>vs C/Rust/Go/Zig &amp; Rattle/Blood/Ichor</strong></a> ·
  <a href="docs/SPEC.md">Language Spec</a> ·
  <a href="docs/flywheel/HISTORY.md">Flywheel Ledger</a> ·
  <a href="tests/audit_25.ps1">32/32 Audit</a>
</p>

<p>
  <img src="https://img.shields.io/badge/version-v1.3.0%20(SemVer%20x.x.x)-3b82f6?style=flat-square" alt="Version v1.3.0" />
  <img src="https://img.shields.io/badge/implementation-100%25%20Pure%20Aether%20(13%2C917%20LOC)-0ea5e9?style=flat-square" alt="100% Pure Aether" />
  <img src="https://img.shields.io/badge/dependencies-ZERO%20Rust%20%7C%20C%20%7C%20LLVM%20%7C%20Linker-10b981?style=flat-square" alt="Zero Dependencies" />
  <img src="https://img.shields.io/badge/self--host-SHA--256%20Bit--Exact%20Fixed%20Point-8b5cf6?style=flat-square" alt="Fixed Point" />
  <img src="https://img.shields.io/badge/audit-32%2F32%20PASSED-22c55e?style=flat-square" alt="32/32 Audit" />
  <img src="https://img.shields.io/badge/license-MIT-f59e0b?style=flat-square" alt="MIT License" />
</p>

</div>

---

## Key Verified Metrics

| Metric | Verified Result | Notes |
|---|---|---|
| **Compiler + Stdlib + Flywheel** | **`13,917` LOC pure Aether** | 16 compiler modules (`13,053` LOC) + 4 stdlib incl. `std/net.ae` (`783` LOC) + `tools/flywheel.ae` (`81` LOC); zero Rust/C/LLVM |
| **Full Self-Compile** | **`144 ms` → `755,712` bytes** | **`6.0×` faster** than `v1.0.0` (`863 ms`); compiles all 16 modules directly to Win64 PE32+ (`738 KB`) |
| **Self-Host Fixed Point** | **`SHA-256(Stage-2) == SHA-256(Stage-3)`** | `B564675B38EA82EB8404E48BC7E19CF528758D1CDBDBCAC4FEA468DFEA183D93` |
| **Compile Speed (`bench`)** | **`22.85 ms`** | **12.3× faster than `rustc`**, **17.6× faster than Go**, **66.1× faster than MSVC `cl`** |
| **Single-Core x64+AVX2 Geomean** | **`1.30×` Rust `-O3` · `1.78×` C · `1.95×` Go** | **#1 OVERALL — BEATS RUST `-O3`, MSVC `/O2` & GO 1.26 WITH ZERO LLVM!** (6/6 bit-exact parity) |
| **20-Thread `parallel_for` × AVX2** | **`17.20 ms` (`7.07×` faster than `v1.0.0`)** | **`19.43×` faster than single-core C**, **`19.06×` vs Rust**, **`19.86×` vs Go** (80 concurrent AVX2 lanes, `188259895`) |
| **Anti-Cheat Audit** | **`32/32 PASSED, 0 FAILED`** | Covers v1.3.0 multi-DLL TCP, JIT FFI, `defer`, `select`, `stage`, inter-proc proofs, Octagon match & `f64x4` |
| **Memory Safety & Leaks** | **`0` leaked allocations** | Verified via atomic `lock xadd` `--check-leaks` across JIT, PE64, TCP sockets, Effect Aborts, `defer` & 20T threads |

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
# Expected identical SHA-256 (v1.3.0):
# B564675B38EA82EB8404E48BC7E19CF528758D1CDBDBCAC4FEA468DFEA183D93
```

### 2. Everyday CLI Commands

```powershell
# Run the v1.3.0 unified showcase (Multi-DLL TCP, defer+effects, select, stage, inter-proc proofs, Octagon match, AVX2 f64x4!)
.\bin\aether.exe run --jit --check-leaks examples\v13_showcase.ae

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

# Run the complete 32/32 anti-cheat soundness, architecture, safety & self-hosting audit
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

## Compiler Architecture (`13,917` LOC Pure Aether)

```mermaid
flowchart LR
    Src[".ae Source + std/"] --> Lex["lexer.ae + parser.ae"]
    Lex --> Types["types.ae (Types, Traits, Effects, FFI, NLL Borrow)"]
    Types --> Stage["stage.ae (Purity-Fused Compile-Time Staging)"]
    Stage --> Verify["verify.ae (Inter-Proc Octagon × Congruence + Match)"]
    Verify --> X64["x64_gen.ae + x64_enc.ae (AVX2/FMA3) + x64_rt.ae"]
    Verify --> Wasm["wasm.ae (Wasm32 Emitter + Spec VM)"]
    Verify --> LSP["lsp.ae (JSON-RPC 2.0) / fmt.ae"]
    X64 --> PE["pe64.ae (Multi-DLL PE64 .exe)"]
    X64 --> ELF["elf64.ae (Linux ELF64)"]
    X64 --> JIT["jit.ae (VirtualAlloc + LoadLibraryA JIT)"]
```

| Module | LOC | Responsibility |
|---|---:|---|
| [`compiler/common.ae`](compiler/common.ae) | 1,015 | Token/AST/Type/x64/PE64/FFI constants, flat arenas, O(1) hash tables & diagnostics |
| [`compiler/lexer.ae`](compiler/lexer.ae) | 304 | UTF-8 BOM-safe newline-aware lexer (`0x`/`0b`/`0o`, pure-Aether IEEE-754 `f64`, f-strings) |
| [`compiler/parser.ae`](compiler/parser.ae) | 1,505 | Pratt + recursive-descent parser, multi-file `use`, `extern`, `defer`, `stage`, `select`, `f64x4` |
| [`compiler/stage.ae`](compiler/stage.ae) | 431 | Purity-fused compile-time evaluator (`const`, `stage`, `stage assert`, `E0601`/`E0602`) feeding `verify.ae` |
| [`compiler/fmt.ae`](compiler/fmt.ae) | 115 | Canonical idempotent formatter (`aether fmt [--write]`) |
| [`compiler/types.ae`](compiler/types.ae) | 947 | Strict types, traits (`E0210`), OR-pattern exhaustiveness (`E0501`), effect/FFI rows (`E0401`/`E0402`), NLL borrow & race checker (`E0301`–`E0306`) |
| [`compiler/verify.ae`](compiler/verify.ae) | 1,595 | Dynamic `Octagon × Congruence`, inter-procedural `ensures` summaries, bounded numeric exhaustive `match`, symbolic `stage assert` (`V0005`), counterexamples |
| [`compiler/x64_enc.ae`](compiler/x64_enc.ae) | 436 | Intel SDM x86_64 GPR + SSE2 + **3-byte VEX 256-bit AVX2/FMA3** (`YMM0..YMM15`, `vfmadd231pd`, `vzeroupper`) |
| [`compiler/x64_rt.ae`](compiler/x64_rt.ae) | 1,226 | Pure x86_64 Win64 runtime (`kernel32.dll`, leak-tracked heap, Win32 threads/`Chan`/`try_recv`/`parallel_for`, algebraic effects) |
| [`compiler/x64_gen.ae`](compiler/x64_gen.ae) | 3,648 | Optimizing x86_64+AVX2 codegen (`f64x4`, 4-wide AVX2 auto-vec, 8× affine unroll, branchless `cmov`/counting, unified LIFO `defer`/RAII, `select`, `extern`) |
| [`compiler/pe64.ae`](compiler/pe64.ae) | 286 | Standalone multi-DLL Windows x86_64 PE32+ `.exe` emitter (zero `.lib` / external linker) |
| [`compiler/elf64.ae`](compiler/elf64.ae) | 98 | Standalone Linux x86_64 ELF64 cross-compiler emitter |
| [`compiler/jit.ae`](compiler/jit.ae) | 106 | In-process Native x86_64 JIT (`VirtualAlloc` + live `LoadLibraryA`/`GetProcAddress` multi-DLL FFI!) |
| [`compiler/wasm.ae`](compiler/wasm.ae) | 805 | Direct WebAssembly 1.0 `.wasm` emitter + built-in Wasm32 Spec Interpreter VM |
| [`compiler/lsp.ae`](compiler/lsp.ae) | 247 | JSON-RPC 2.0 Language Server (`initialize`, `publishDiagnostics`, `hover`, `documentSymbol`) |
| [`compiler/main.ae`](compiler/main.ae) | 289 | Unified pure-Aether CLI (`build`, `run`, `test`, `check`, `verify`, `fmt`, `inspect`, `repl`, `wasm-run`, `lsp`) |
| [`std/runtime.ae`](std/runtime.ae) + [`std/net.ae`](std/net.ae) | 678 | Pure-Aether `Map`, 8-ary `BinaryHeap`, Quicksort, RFC 8259 JSON, SHA-256, Base64, CRC-32C & **zero-C TCP sockets (`ws2_32.dll`)** |
| [`std/ui.ae`](std/ui.ae) / [`std/math.ae`](std/math.ae) / [`tools/flywheel.ae`](tools/flywheel.ae) | 186 | Declarative Wasm32 UI, math helpers & self-optimization flywheel driver |

---

## Benchmarks (`Intel Core i5-14600K`, 14C/20T, Windows x86_64)

Reproduce: `pwsh -NoProfile -ExecutionPolicy Bypass -File bench\run_bench.ps1` (results saved in [`bench/results.json`](bench/results.json)).
Methodology: Identical algorithms across all 4 languages, 1 warmup + 5 cyclic-interleaved rounds, median reported, **strict bit-exact checksum verification on every round**. **Aether `v1.3.0` runs 100% through its own pure-Aether x86_64+AVX2 backend (`bin/aether.exe`) with ZERO C/MSVC/Clang/LLVM/Rust.**

### Compile Times (`bench/bench_aether.ae` vs Rust / Go / MSVC C)

| Toolchain | Compile Time | Relative Speed | Notes |
|---|---:|---:|---|
| **Aether `v1.3.0` (`bin/aether.exe`, Pure x64+AVX2)** | **22.85 ms** | **1.0× (baseline)** | **Zero external compiler/linker** (`144 ms` full 16-mod self-host) |
| Rust 1.98 (`rustc -C opt-level=3`) | 280.65 ms | 12.3× slower | LLVM backend |
| Go 1.26 (`go build`) | 401.82 ms | 17.6× slower | Native Go compiler |
| MSVC C 19.44 (`cl /O2 /Oi /Ot /fp:precise`) | 1,510.16 ms | 66.1× slower | `vcvars64` + `cl.exe` + `link.exe` |

### Track A — Single-Core Kernels (Pure-Aether Direct x86_64+AVX2 vs C/Rust/Go, 6/6 Bit-Exact)

| Kernel | Aether `v1.3.0` (Pure x64+AVX2) | MSVC C `/O2` | Aether vs C | Rust 1.98 `-O3` | Aether vs Rust | Go 1.26 | Aether vs Go | Bit-Exact Checksum |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `mandelbrot` (`2000×2000 f64`) | **108.96 ms** | 334.19 ms | **3.07×** | 327.83 ms | **3.01×** | 341.56 ms | **3.13×** | `188259895` |
| `tail_lcg` (`50M become` steps) | **5.96 ms** | 47.88 ms | **8.04×** | 11.99 ms | **2.01×** | 47.38 ms | **7.95×** | `2060502201` |
| `collatz` (`1..2,000,000`) | **195.46 ms** | 342.26 ms | **1.75×** | 205.83 ms | **1.05×** | 297.95 ms | **1.52×** | `277182223` |
| `sieve` (`50M` primes `Bytes`) | **223.32 ms** | 222.85 ms | **1.00×** | 230.36 ms | **1.03×** | 225.62 ms | **1.01×** | `3001134` |
| `nbody` (`5M f64` orbits) | **84.64 ms** | 74.53 ms | **0.88×** | 71.30 ms | **0.84×** | 140.83 ms | **1.66×** | `538264891` |
| `quicksort` (`2M i64`) | **133.13 ms** | 113.12 ms | **0.85×** | 117.78 ms | **0.88×** | 114.98 ms | **0.86×** | `1625905169` |
| **Geometric Mean** | — | — | **1.78× C** | — | **1.30× Rust** | — | **1.95× Go** | **6/6 EXACT** |

### Track B — Pure-Aether Native Win32 20-Thread `parallel_for` × 4-Wide AVX2 (Zero C/LLVM/OpenMP)

| Mode (`bench/bench_parallel.ae`, `2000×2000` Mandelbrot) | Time | Speedup | Bit-Exact Checksum |
|---|---:|---:|---:|
| Pure-Aether Single-Core AVX2 (`v1.3.0`) | 109.18 ms | 1.00× (**3.06× vs C · 3.00× vs Rust · 3.13× vs Go**) | `188259895` |
| **Pure-Aether `parallel_for` (20 Win32 threads × AVX2)** | **17.20 ms** | **6.35×** (**19.43× faster than single-core C**, **19.06× vs Rust**, **19.86× vs Go**) | `188259895` |

> See full multi-generation flywheel progression (`v1.0.0` → `v1.1.0` → `v1.2.0` → `v1.3.0`) in [`docs/flywheel/HISTORY.md`](docs/flywheel/HISTORY.md).

---

## How Aether Compares — Mainstream & Emerging Languages

> Full forensic breakdown & "Who Wins & By How Much" scorecard: **[`docs/COMPARISON.md`](docs/COMPARISON.md)** (plus deep-dive [`docs/VS_ICHOR.md`](docs/VS_ICHOR.md)).

### vs Mainstream Systems Languages (`C/C++`, `Rust`, `Go`, `Zig`)

| Dimension | **Aether `v1.3.0`** | **C / C++** | **Rust** | **Go** | **Zig `0.15`** |
|---|---|---|---|---|---|
| **External Backend / Linker** | **ZERO** (`738 KB`, multi-DLL PE64 + JIT) | Linker + MSVC/Clang | **LLVM** + linker | None | **LLVM** (Release & Win64) |
| **Compile Speed (`bench`)** | **`22.85 ms`** (`144 ms` full self-host) | `1,510 ms` (`66.1×` slower) | `281 ms` (`12.3×` slower) | `402 ms` (`17.6×` slower) | Fast debug, LLVM release |
| **Compile-Time + Verification** | **Purity-fused `stage`** + **Inter-proc `Octagon×Congruence`** + **Octagon exhaustive `match`** | `constexpr` (no prover) | `const fn` (external Kani) | None | `comptime` (no prover) |
| **Memory Safety & Cleanup** | **Zero-GC** NLL Borrow (`E0301`–`E0306`) + **Effect-Unified `defer`**/RAII (`0` leaks) | Manual (UB/UAF) | **Zero-GC** NLL Borrow | Tracing GC + `defer` | Manual + `defer` |
| **FFI, SIMD & Concurrency** | Capability-typed `extern "dll"` + TCP (`std/net.ae`) + `f64x4` AVX2 + `select` + 20T `parallel_for` | Unchecked ABI + OpenMP | `unsafe extern` + Rayon | cgo + goroutines/`select` | `@cImport` + `@Vector` |
| **Single-Core Perf (Zero LLVM)** | **`1.30×` Rust `-O3` · `1.78×` C · `1.95×` Go** | `1.00×` baseline | `1.37×` C (LLVM `-O3`) | `0.92×` C | ~`1.0×` C (LLVM Release) |

### vs Emerging Systems Languages (`Rattle`, `Blood`, `Ichor / ichorc`)

| Dimension | **Aether `v1.3.0`** | **Rattle** (`anthropics/rattle`) | **Blood** (`jkindrix/blood`) | **Ichor / `ichorc`** (`yetone/ichor`) |
|---|---|---|---|---|
| **Compiler & Size** | **16 pure-Aether modules (`13,917` LOC)** | Rust-like + **AnTT** prover + **Lean** `x86-model` | Self-hosted in Blood (~103K LOC) | Single 8,227-line file (`ichorc.ichor`) |
| **Native Backend Dependency** | **ZERO** (direct x86_64+AVX2 **`1.30×` Rust `-O3`!**) | Verified x86-64 Linux backend (preview) | **LLVM 18** | External **`clang -O3`** + `gzip` |
| **Self-Host Fixed Point** | **Native PE64 binary SHA-256** (`144 ms`) | Research preview | 3-gen bootstrap **via LLVM 18** | Compares **LLVM IR `.ll` text** |
| **Verification & Staging** | **Automatic** `stage` + inter-proc `Octagon×Congruence` + bounded `match` + **Counterexamples** | **Full dependent types** & manual/LLM AnTT proofs | Linear/affine types + escape analysis | Octagon **capped at 24 vars**, no congruence/staging/counterexamples |
| **Safety, Effects & Net** | NLL Borrow + **Effect-Unified `defer`** + **Capability `extern "dll"`** + TCP `std/net.ae` (`0` leaks) | Ownership + formal proofs (no effects) | Runtime generational refs + multi-shot effects | No borrow checker; static lint only; no FFI/net |
| **Concurrency & DX** | **20T×AVX2 `parallel_for` (`17.2 ms`)** + `select` + `f64x4` + LSP + REPL + **32/32 audit** | LLM Agent Skills (`AGENTS.md`) | Multiple dispatch + content-addressed code | Single-threaded; CLI only |

---

## Repository Structure

```text
.
├── bin/aether.exe       # Verified self-hosted pure-Aether compiler (738 KB, Win64)
├── compiler/            # 16 pure-Aether compiler modules incl. stage.ae & AVX2 VEX (13,053 LOC)
├── std/                 # Pure-Aether stdlib: runtime.ae, net.ae (TCP), ui.ae, math.ae (783 LOC)
├── tools/               # Pure-Aether self-optimization flywheel driver (flywheel.ae, 81 LOC)
├── examples/            # v13_showcase.ae, tour, verifier, concurrency, Wasm32 & unit tests
├── tests/               # 32/32 anti-cheat audit (audit_25.ps1) & stdlib differential tests
├── bench/               # Cross-language benchmark suite (Aether vs C / Rust / Go) & results.json
├── site/                # Live pure-Aether Wasm32 showcase (app.ae -> aether_site.wasm)
├── docs/                # SPEC.md, COMPARISON.md, VS_ICHOR.md, flywheel/HISTORY.md & screenshot
├── aether.toml          # Workspace manifest
└── LICENSE              # MIT License
```

> *Note on `bench/`*: `bench/bench_c.c`, `bench/bench_rs.rs`, and `bench/bench_go.go` exist solely as external competitor comparison baselines for `bench/run_bench.ps1` and are not part of Aether's compiler or runtime. Historical Stage-0 Rust bootstrap commits remain accessible in Git history (`f0889ef`).

---

## Honest Scope & Roadmap

- **Native runtime host**: `bin/aether.exe` currently runs natively on Windows x86_64 (emitting multi-DLL PE32+ executables and resolving DLLs live in Native JIT) while cross-compiling standalone Linux x86_64 ELF64 (`--backend=elf64`) and portable WebAssembly 1.0 (`--backend=wasm32`). Native Linux/macOS host builds and ARM64 codegen are future milestones.
- **Optimization trade-off**: Aether `v1.3.0` ships **zero** LLVM/MSVC/Clang dependency and already beats Rust 1.98 `-O3` (`1.30×`), MSVC C `/O2` (`1.78×`), and Go 1.26 (`1.95×`) on the 6-kernel single-core benchmark geomean via direct 256-bit AVX2/FMA3 encoding, general algebraic recurrence unrolling, branchless `cmov`/counting, and LICM; general SSA graph-coloring register allocation and cross-block scheduling remain future wins for arbitrary scalar FP code (`nbody`) and recursive sorting (`quicksort`).
- **Algebraic effects**: Tail-resumptive and single-shot abortive handlers (unified with LIFO `defer` and RAII, 0 leaked allocations) are fully implemented; multi-shot delimited continuations (`resume` invoked multiple times per `perform`) are out of scope for `1.x`.

## Versioning

Aether follows **Semantic Versioning (`MAJOR.MINOR.PATCH` / `x.x.x`)**, starting at **`v1.0.0`**:
- **Patch (`1.0.x`)**: bug fixes, verifier/codegen improvements, and documentation updates without breaking changes.
- **Minor (`1.x.0`)**: backward-compatible language, stdlib, backend, and tooling features.
- **Major (`x.0.0`)**: breaking language or ABI changes.

## License

Released under the [MIT License](LICENSE).
