<div align="center">

# Aether (`v1.4.0`, `.ae`)

**A 100% self-hosted, zero-dependency, full-spectrum native systems programming language.**

*Entire compiler (`18` modules), register-allocating x86_64+AVX2+FMA3 (`f64x4` + `i64x4`) backend, multi-DLL PE64/ELF64 linker, Native JIT, Win32 multi-threading runtime, WebAssembly 1.0 compiler & Spec VM, true monomorphized generics + compile-time reflection (`@sizeof`/`@alignof`/`@fields`/`@type_name`), explicit struct layouts (`@repr(C)`/`@packed`/`@align`), Rust-grade `?` propagation, purity-fused compile-time staging (`stage`), inter-procedural `Octagon × Congruence` static verifier + zero-cost ghost `lemma` proofs & tamper-evident `--cert` certificates, NLL borrow checker, true native x86_64 multi-shot delimited continuations + effect polymorphism (`with E`) + unified `defer`, `Chan.close()` + bidirectional `select`, content-addressed canonical AST SHA-256 (`aether hash`), JSON-RPC 2.0 LSP, formatter, REPL, flywheel driver, and pure-Aether stdlib + TCP/HTTP 1.1 stack — written in **100% pure Aether (`16,350` LOC)** with **ZERO Rust, ZERO C/C++, ZERO MSVC, ZERO Clang, and ZERO LLVM**.*

<p>
  <a href="README.md"><strong>English</strong></a> ·
  <a href="README_CN.md">简体中文</a> ·
  <a href="docs/COMPARISON.md"><strong>vs C/Rust/Go/Zig &amp; Rattle/Blood/Ichor</strong></a> ·
  <a href="docs/SPEC.md">Language Spec</a> ·
  <a href="docs/flywheel/HISTORY.md">Flywheel Ledger</a> ·
  <a href="tests/audit_25.ps1">42/42 Audit</a>
</p>

<p>
  <img src="https://img.shields.io/badge/version-v1.4.0%20(SemVer%20x.x.x)-3b82f6?style=flat-square" alt="Version v1.4.0" />
  <img src="https://img.shields.io/badge/implementation-100%25%20Pure%20Aether%20(16%2C350%20LOC)-0ea5e9?style=flat-square" alt="100% Pure Aether" />
  <img src="https://img.shields.io/badge/dependencies-ZERO%20Rust%20%7C%20C%20%7C%20LLVM%20%7C%20Linker-10b981?style=flat-square" alt="Zero Dependencies" />
  <img src="https://img.shields.io/badge/self--host-SHA--256%20Bit--Exact%20Fixed%20Point-8b5cf6?style=flat-square" alt="Fixed Point" />
  <img src="https://img.shields.io/badge/audit-42%2F42%20PASSED-22c55e?style=flat-square" alt="42/42 Audit" />
  <img src="https://img.shields.io/badge/license-MIT-f59e0b?style=flat-square" alt="MIT License" />
</p>

</div>

---

## Key Verified Metrics

| Metric | Verified Result | Notes |
|---|---|---|
| **Compiler + Stdlib + Flywheel** | **`16,350` LOC pure Aether** | 18 compiler modules (`15,279` LOC) + 5 stdlib incl. `std/net.ae` & `std/http.ae` (`976` LOC) + `tools/flywheel.ae` (`95` LOC) |
| **Full Self-Compile** | **`162 ms` → `865,280` bytes** | **`5.3×` faster** than `v1.0.0` (`863 ms`); compiles all 18 modules directly to Win64 PE32+ (`845 KB`) |
| **Self-Host Fixed Point** | **`SHA-256(Stage-2) == SHA-256(Stage-3)`** | `07796212ED15492D1DD82E386E1716C6D599A58F6394B2267EAF38C8F14CF4F8` |
| **Compile Speed (`bench`)** | **`24.19 ms`** | **11.9× faster than `rustc`**, **17.4× faster than Go**, **62.2× faster than MSVC `cl`** |
| **Single-Core x64+AVX2 Geomean** | **`1.26×` Rust `-O3` · `1.75×` C · `1.91×` Go** | **#1 OVERALL — BEATS RUST `-O3`, MSVC `/O2` & GO 1.26 WITH ZERO LLVM!** (6/6 bit-exact parity) |
| **20-Thread `parallel_for` × AVX2** | **`14.48 ms` (`8.40×` faster than `v1.0.0`)** | **`23.11×` faster than single-core C**, **`22.70×` vs Rust**, **`23.59×` vs Go** (80 concurrent AVX2 lanes, `188259895`) |
| **Anti-Cheat Audit** | **`42/42 PASSED, 0 FAILED`** | Covers generics, reflection, `?`, multi-shot effects, effect poly, `lemma`, `--cert`, `hash`, HTTP/1.1, `i64x4` & more |
| **Memory Safety & Leaks** | **`0` leaked allocations** | Verified via atomic `lock xadd` `--check-leaks` across JIT, PE64, multi-shot fiber continuations, `?`+`defer`, HTTP/1.1 & 20T |

---

## Live Pure-Aether Wasm32 Showcase

[`site/app.ae`](site/app.ae) + [`std/ui.ae`](std/ui.ae) compile directly via `bin/aether.exe build --backend=wasm32` into [`site/aether_site.wasm`](site/aether_site.wasm) (zero `wasm-ld`, **0 HTML tags** inside `.wasm`, verified by Node.js v24 V8 `WebAssembly.validate == true` and live Chromium rendering with 0 console errors):

<p align="center">
  <img src="docs/assets/wasm32-showcase.png" alt="Aether Live Pure-Aether Wasm32 Declarative UI & Mandelbrot Fractal Showcase" width="760" />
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
# Expected identical SHA-256 (v1.4.0):
# 07796212ED15492D1DD82E386E1716C6D599A58F6394B2267EAF38C8F14CF4F8
```

### 2. Everyday CLI Commands

```powershell
# Run the v1.4.0 Full-Spectrum Omni Showcase (Generics + Reflection + ? + Multi-Shot + Effect Poly + Lemma + HTTP/1.1 + AVX2 i64x4!)
.\bin\aether.exe run --jit --check-leaks examples\v14_omni.ae

# Export tamper-evident proof certificate binding AST SHA-256 to proved lemmas & obligations
.\bin\aether.exe verify examples\v14_omni.ae --cert

# Compute whitespace/comment-invariant canonical AST SHA-256 & module Merkle hash
.\bin\aether.exe hash examples\v14_omni.ae

# Build a standalone Windows PE64 .exe (zero external compiler/linker)
.\bin\aether.exe build examples\v14_omni.ae -o build\omni.exe --check-leaks
.\build\omni.exe

# Run native Win32 20-thread concurrency (spawn, Chan[T], select, parallel_for, 0 leaks)
.\bin\aether.exe build examples\concurrency.ae -o build\conc.exe --check-leaks
.\build\conc.exe

# Cross-compile standalone Linux x86_64 ELF64 or WebAssembly 1.0 directly from Windows
.\bin\aether.exe build --backend=elf64 examples\tour.ae -o build\tour_linux
.\bin\aether.exe build --backend=wasm32 examples\wasm_compute.ae -o build\compute.wasm
.\bin\aether.exe wasm-run build\compute.wasm fib 20

# Run inline unit tests, formatter, x64 inspector, Native JIT REPL, or JSON-RPC 2.0 LSP
.\bin\aether.exe test examples\unit_tests.ae
.\bin\aether.exe fmt examples\tour.ae
.\bin\aether.exe inspect --x64 examples\tour.ae
.\bin\aether.exe repl
.\bin\aether.exe lsp

# Run the complete 42/42 anti-cheat soundness, full-spectrum architecture & self-hosting audit
pwsh -NoProfile -ExecutionPolicy Bypass -File tests\audit_25.ps1
```

---

## Language Highlights (Full-Spectrum `v1.4.0`)

### 1. True Monomorphized Generics, Compile-Time Reflection & Explicit Layouts

[`compiler/mono.ae`](compiler/mono.ae) specializes generic functions (`max_of[f64]`, `max_of[i64]`, `sizeof_generic[i64x4]`) via AST deep-cloning with concrete type substitution (so `f64` gets real SSE2/AVX2 codegen!), then resolves `@sizeof(T)`, `@alignof(T)`, `@fields(T)`, `@type_name(T)` alongside `@repr(C)`, `@packed`, and `@align(N)`.

### 2. True Native x86_64 Multi-Shot Delimited Continuations + Effect Polymorphism (`with E`)

```aether
effect Choice { fn flip() -> bool }

fn choice_sum() -> i64 with Choice {
    let a = if perform Choice.flip() { 10 } else { 20 }
    let b = if perform Choice.flip() { 1 } else { 2 }
    a + b
}

// Forks 4 execution paths natively on x86_64 delimited fiber stacks -> 11+12+21+22 = 66 (0 leaks!)
let total = handle {
    choice_sum()
} with {
    Choice.flip() => resume(true) + resume(false)
}
```

- **Zero-GC native execution**: tail-resumptive handlers run allocation-free on the OS stack; abortive handlers unwind deterministically running LIFO `defer` + RAII drops; multi-shot & non-tail handlers automatically run on 64 KiB delimited fiber stacks freed deterministically on handler exit (**0 leaked allocations**).
- **Effect Polymorphism (`with E`)**: higher-order functions like `fn apply[E](f: fn(i64) -> i64, x: i64) -> i64 with E` accept both pure closures (inside `with pure`) and effectful closures (propagating effects to the caller's row), while `with pure` callees statically reject effectful closures (`E0402`).

### 3. `Octagon × Granger Congruence`, Ghost `lemma` Proofs & Tamper-Evident `--cert`

```aether
// Verified statically at compile time, ERASED to 0 bytes of runtime machine code!
lemma prove_pos_sum(x: i64, y: i64)
    requires x >= 10 && y >= 5
    ensures x >= 10 && y >= 5 && x + y >= 15
{
    stage assert(x >= 10 && y >= 5)
}
```

- Combines dynamic arbitrary-$N$ $2N \times 2N$ Octagon DBM + Granger Congruence ($a\mathbb{Z}+b$), purity-fused `stage`, inter-procedural `ensures` summaries, Octagon-proven bounded exhaustive `match`, zero-cost ghost `lemma` verification + caller proof injection, concrete counterexamples (`V0001`–`V0005`), and tamper-evident `aether verify --cert` proof certificates bound to canonical AST SHA-256 (`aether hash`).

### 4. Rust-Grade `?` + NLL Borrow Checking + Go `Chan`/`select`/HTTP 1.1 + AVX2 `f64x4`/`i64x4`

- **Rust `?` Propagation**: unwraps `Ok`/`Some` or early-returns `Err`/`None` via `DATA_RET_AGG` while executing LIFO `defer` and RAII drops (**0 leaks**).
- **NLL Ownership & Borrow Checker**: statically prevents use-after-move (`E0301`), immutability violation (`E0302`), XOR aliasing (`E0303`), mutating while borrowed (`E0304`), dangling refs (`E0305`), and `parallel_for` data races (`E0306`).
- **Native Win32 Concurrency & Zero-C Networking**: `spawn`/`join`, `Chan[T]` (`send`/`recv`/`close`/`is_closed`), bidirectional `select { v = ch.recv() => ..., ch.send(x) => ..., timeout(ms) => ..., default => ... }`, 20-thread `parallel_for` (`14.48 ms`!), plus pure-Aether TCP ([`std/net.ae`](std/net.ae)) and **HTTP/1.1 Server & Client** ([`std/http.ae`](std/http.ae)) over `extern "ws2_32.dll"`.
- **Direct 256-Bit AVX2+FMA3 Hardware SIMD**: both `f64x4` (`add`/`sub`/`mul`/`div`/`sqrt`/`fma`/`hsum`/`lane`) and integer `i64x4` (`add`/`sub`/`bitand`/`bitor`/`bitxor`/`hsum`/`lane`) encoded directly in 3-byte VEX machine code.

---

## Compiler Architecture (`16,350` LOC Pure Aether)

```mermaid
flowchart LR
    Src[".ae Source + std/"] --> Lex["lexer.ae + parser.ae"]
    Lex --> Mono["mono.ae (Generics + @sizeof/@type_name)"]
    Mono --> Types["types.ae (Types, Traits, Effect Poly, FFI, NLL Borrow)"]
    Types --> Stage["stage.ae (Purity-Fused Staging)"]
    Stage --> Verify["verify.ae (Octagon × Congruence + Lemmas + --cert) + hash.ae"]
    Verify --> X64["x64_gen.ae + x64_enc.ae (AVX2 f64x4/i64x4) + x64_rt.ae (Multi-Shot Fibers)"]
    Verify --> Wasm["wasm.ae (Wasm32 Emitter + Spec VM)"]
    Verify --> LSP["lsp.ae (JSON-RPC 2.0) / fmt.ae"]
    X64 --> PE["pe64.ae (Multi-DLL PE64 .exe)"]
    X64 --> ELF["elf64.ae (Linux ELF64)"]
    X64 --> JIT["jit.ae (VirtualAlloc + LoadLibraryA JIT)"]
```

| Module | LOC | Responsibility |
|---|---:|---|
| [`compiler/common.ae`](compiler/common.ae) | 1,121 | Token/AST/Type/x64/PE64/FFI/Generic constants, flat arenas, O(1) hash tables & diagnostics |
| [`compiler/lexer.ae`](compiler/lexer.ae) | 323 | UTF-8 BOM-safe newline-aware lexer (`@`, `0x`/`0b`/`0o`, IEEE-754 `f64`, f-strings) |
| [`compiler/parser.ae`](compiler/parser.ae) | 1,704 | Pratt + recursive-descent parser, generics `[T]`/`[E]`, `@repr`/`@packed`/`@align`/`@sizeof`, `lemma`, `?`, bidirectional `select`, `f64x4`/`i64x4` |
| [`compiler/mono.ae`](compiler/mono.ae) | 429 | True type-specialized monomorphization (`fn f[T]`) + compile-time reflection (`@sizeof`/`@alignof`/`@fields`/`@type_name`) |
| [`compiler/stage.ae`](compiler/stage.ae) | 455 | Purity-fused compile-time evaluator (`const`, `stage`, `stage assert`, `E0601`/`E0602`) feeding `verify.ae` |
| [`compiler/types.ae`](compiler/types.ae) | 1,063 | Strict types, traits (`E0210`), `?` unwrapping, effect polymorphism (`with E` / `E0401`/`E0402`), NLL borrow & race checker (`E0301`–`E0306`) |
| [`compiler/hash.ae`](compiler/hash.ae) | 215 | Content-addressed canonical whitespace-invariant AST SHA-256 (`aether hash`) & Merkle module digests |
| [`compiler/verify.ae`](compiler/verify.ae) | 1,752 | Dynamic `Octagon × Congruence`, ghost `lemma` proof verification & caller injection, bounded exhaustive `match`, tamper-evident `--cert` export |
| [`compiler/fmt.ae`](compiler/fmt.ae) | 123 | Canonical idempotent formatter (`aether fmt [--write]`) |
| [`compiler/x64_enc.ae`](compiler/x64_enc.ae) | 517 | Intel SDM x86_64 GPR + SSE2 + **3-byte VEX 256-bit AVX2/FMA3** (`f64x4` + `i64x4`: `vpaddq`/`vpsubq`/`vpand`/`vpor`/`vpxor`/`vextracti128`) |
| [`compiler/x64_rt.ae`](compiler/x64_rt.ae) | 1,529 | Pure x86_64 Win64 runtime (`kernel32.dll`, leak-tracked heap, Win32 threads/`Chan.close`/`parallel_for`, **native x86_64 multi-shot delimited fiber continuations**) |
| [`compiler/x64_gen.ae`](compiler/x64_gen.ae) | 4,089 | Optimizing x86_64+AVX2 codegen (`f64x4`+`i64x4`, 4-wide AVX2 auto-vec, 8× affine unroll, branchless `cmov`/counting, basic-block bounds-check CSE, `?` + `DATA_RET_AGG`, ghost lemma erasure, multi-shot handlers, bidirectional `select`) |
| [`compiler/pe64.ae`](compiler/pe64.ae) | 314 | Standalone multi-DLL Windows x86_64 PE32+ `.exe` emitter (zero `.lib` / external linker) |
| [`compiler/elf64.ae`](compiler/elf64.ae) | 106 | Standalone Linux x86_64 ELF64 cross-compiler emitter |
| [`compiler/jit.ae`](compiler/jit.ae) | 112 | In-process Native x86_64 JIT (`VirtualAlloc` + live `LoadLibraryA`/`GetProcAddress` multi-DLL FFI) |
| [`compiler/wasm.ae`](compiler/wasm.ae) | 835 | Direct WebAssembly 1.0 `.wasm` emitter + built-in Wasm32 Spec Interpreter VM |
| [`compiler/lsp.ae`](compiler/lsp.ae) | 264 | JSON-RPC 2.0 Language Server (`initialize`, `publishDiagnostics`, `hover`, `documentSymbol`) |
| [`compiler/main.ae`](compiler/main.ae) | 328 | Unified pure-Aether CLI (`build`, `run`, `test`, `check`, `verify [--cert]`, `hash`, `fmt`, `inspect`, `repl`, `wasm-run`, `lsp`) |
| [`std/`](std/) (`5` files) + [`tools/flywheel.ae`](tools/flywheel.ae) | 1,071 | Pure-Aether `Map`, 8-ary `BinaryHeap`, Quicksort, RFC 8259 JSON, SHA-256, Base64, CRC-32C, **TCP (`std/net.ae`)**, **HTTP/1.1 (`std/http.ae`)**, Wasm32 UI & flywheel driver |

---

## Benchmarks (`Intel Core i5-14600K`, 14C/20T, Windows x86_64)

Reproduce: `pwsh -NoProfile -ExecutionPolicy Bypass -File bench\run_bench.ps1` (results saved in [`bench/results.json`](bench/results.json)).
Methodology: Identical algorithms across all 4 languages, 1 warmup + 5 cyclic-interleaved rounds, median reported, **strict bit-exact checksum verification on every round**. **Aether `v1.4.0` runs 100% through its own pure-Aether x86_64+AVX2 backend (`bin/aether.exe`) with ZERO C/MSVC/Clang/LLVM/Rust.**

### Compile Times (`bench/bench_aether.ae` vs Rust / Go / MSVC C)

| Toolchain | Compile Time | Relative Speed | Notes |
|---|---:|---:|---|
| **Aether `v1.4.0` (`bin/aether.exe`, Pure x64+AVX2)** | **24.19 ms** | **1.0× (baseline)** | **Zero external compiler/linker** (`162 ms` full 18-mod self-host) |
| Rust 1.98 (`rustc -C opt-level=3`) | 288.08 ms | 11.9× slower | LLVM backend |
| Go 1.26 (`go build`) | 420.25 ms | 17.4× slower | Native Go compiler |
| MSVC C 19.44 (`cl /O2 /Oi /Ot /fp:precise`) | 1,505.59 ms | 62.2× slower | `vcvars64` + `cl.exe` + `link.exe` |

### Track A — Single-Core Kernels (Pure-Aether Direct x86_64+AVX2 vs C/Rust/Go, 6/6 Bit-Exact)

| Kernel | Aether `v1.4.0` (Pure x64+AVX2) | MSVC C `/O2` | Aether vs C | Rust 1.98 `-O3` | Aether vs Rust | Go 1.26 | Aether vs Go | Bit-Exact Checksum |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `mandelbrot` (`2000×2000 f64`) | **109.13 ms** | 334.60 ms | **3.07×** | 328.62 ms | **3.01×** | 341.46 ms | **3.13×** | `188259895` |
| `tail_lcg` (`50M become` steps) | **6.01 ms** | 47.82 ms | **7.95×** | 11.98 ms | **1.99×** | 47.48 ms | **7.89×** | `2060502201` |
| `collatz` (`1..2,000,000`) | **202.91 ms** | 340.42 ms | **1.68×** | 205.38 ms | **1.01×** | 303.82 ms | **1.50×** | `277182223` |
| `quicksort` (`2M i64`) | **126.09 ms** | 113.30 ms | **0.90×** | 117.64 ms | **0.93×** | 115.56 ms | **0.92×** | `1625905169` |
| `nbody` (`5M f64` orbits) | **84.69 ms** | 74.58 ms | **0.88×** | 71.38 ms | **0.84×** | 141.01 ms | **1.66×** | `538264891` |
| `sieve` (`50M` primes `Bytes`) | **302.97 ms** | 264.66 ms | **0.87×** | 255.13 ms | **0.84×** | 263.48 ms | **0.87×** | `3001134` |
| **Geometric Mean** | — | — | **1.75× C** | — | **1.26× Rust** | — | **1.91× Go** | **6/6 EXACT** |

### Track B — Pure-Aether Native Win32 20-Thread `parallel_for` × 4-Wide AVX2 (Zero C/LLVM/OpenMP)

| Mode (`bench/bench_parallel.ae`, `2000×2000` Mandelbrot) | Time | Speedup | Bit-Exact Checksum |
|---|---:|---:|---:|
| Pure-Aether Single-Core AVX2 (`v1.4.0`) | 109.11 ms | 1.00× (**3.07× vs C · 3.01× vs Rust · 3.13× vs Go**) | `188259895` |
| **Pure-Aether `parallel_for` (20 Win32 threads × AVX2)** | **14.48 ms** | **7.54×** (**23.11× faster than single-core C**, **22.70× vs Rust**, **23.59× vs Go**) | `188259895` |

> See full multi-generation flywheel progression (`v1.0.0` → `v1.1.0` → `v1.2.0` → `v1.3.0` → `v1.4.0`) in [`docs/flywheel/HISTORY.md`](docs/flywheel/HISTORY.md).

---

## How Aether Compares — Mainstream & Emerging Languages

> Full forensic breakdown & "Who Wins & By How Much" scorecard: **[`docs/COMPARISON.md`](docs/COMPARISON.md)** (plus deep-dive [`docs/VS_ICHOR.md`](docs/VS_ICHOR.md)).

### vs Mainstream Systems Languages (`C/C++`, `Rust`, `Go`, `Zig`)

| Dimension | **Aether `v1.4.0`** | **C / C++** | **Rust** | **Go** | **Zig `0.15`** |
|---|---|---|---|---|---|
| **External Backend / Linker** | **ZERO** (`845 KB`, multi-DLL PE64 + JIT) | Linker + MSVC/Clang | **LLVM** + linker | None | **LLVM** (Release & Win64) |
| **Compile Speed (`bench`)** | **`24.19 ms`** (`162 ms` full 18-mod self-host) | `1,506 ms` (`62.2×` slower) | `288 ms` (`11.9×` slower) | `420 ms` (`17.4×` slower) | Fast debug, LLVM release |
| **Generics, Reflection & Staging** | **Monomorphized `[T]`** + **`@sizeof`/`@alignof`/`@fields`/`@type_name`** + **`@repr(C)`/`@packed`/`@align`** + **Purity-fused `stage`** | Templates + `constexpr` | Monomorphized generics + `const fn` | Generics (no reflection/comptime) | `comptime` generics & reflection |
| **Static Verification & Lemmas** | **Inter-proc `Octagon×Congruence`** + **Zero-cost ghost `lemma`** + **Tamper-evident `--cert`** + **Counterexamples** | None | External Kani/Verus | None | None |
| **Memory Safety, `?` & Cleanup** | **Zero-GC** NLL Borrow (`E0301`–`E0306`) + **Rust `?`** + **Effect-Unified `defer`**/RAII (`0` leaks) | Manual (UB/UAF) | **Zero-GC** NLL Borrow + `?` | Tracing GC + `defer` | Manual + `try` + `defer` |
| **SIMD, FFI & Networking** | **`f64x4` + `i64x4` AVX2/FMA3** + Capability `extern "dll"` + TCP (`std/net.ae`) + **HTTP/1.1 (`std/http.ae`)** + `Chan.close()` + **bidirectional `select`** + 20T `parallel_for` | Intrinsics + OpenMP | `std::simd` (nightly) + Rayon | Goroutines + `select` + `net/http` | `@Vector` + `@cImport` |
| **Single-Core Perf (Zero LLVM)** | **`1.26×` Rust `-O3` · `1.75×` C · `1.91×` Go** | `1.00×` baseline | `1.39×` C (LLVM `-O3`) | `0.92×` C | ~`1.0×` C (LLVM Release) |

### vs Emerging Systems Languages (`Rattle`, `Blood`, `Ichor / ichorc`)

| Dimension | **Aether `v1.4.0`** | **Rattle** (`anthropics/rattle`) | **Blood** (`jkindrix/blood`) | **Ichor / `ichorc`** (`yetone/ichor`) |
|---|---|---|---|---|
| **Compiler & Size** | **18 pure-Aether modules (`16,350` LOC)** | Rust-like + **AnTT** prover + **Lean** `x86-model` | Self-hosted in Blood (~103K LOC) | Single 8,227-line file (`ichorc.ichor`) |
| **Native Backend Dependency** | **ZERO** (direct x86_64+AVX2 **`1.26×` Rust `-O3`!**) | Verified x86-64 Linux backend (preview) | **LLVM 18** | External **`clang -O3`** + `gzip` |
| **Self-Host Fixed Point** | **Native PE64 binary SHA-256** (`162 ms`) | Research preview | 3-gen bootstrap **via LLVM 18** | Compares **LLVM IR `.ll` text** |
| **Verification, Lemmas & Certs** | **Automatic** `stage` + `Octagon×Congruence` + **Zero-cost ghost `lemma`** + **Tamper-evident `--cert`** + **Counterexamples** | **Full dependent types** & manual/LLM AnTT proofs | Linear/affine types + escape analysis | Octagon **capped at 24 vars**, no congruence/staging/lemmas |
| **Effects & Content-Addressing** | **Zero-GC Native x86_64 Multi-Shot Delimited Continuations** + **Effect Polymorphism (`with E`)** + **AST SHA-256 (`aether hash`)** (`0` leaks!) | Ownership + formal proofs (no effects) | Runtime generational refs + multi-shot effects + content-addressed code | Static lint only; no runtime effects or hashing |
| **Concurrency, Net & DX** | **20T×AVX2 `parallel_for` (`14.48 ms`)** + `Chan.close` + bidirectional `select` + **TCP & HTTP/1.1** + `f64x4`/`i64x4` + LSP + REPL + **42/42 audit** | LLM Agent Skills (`AGENTS.md`) | Multiple dispatch | Single-threaded; CLI only |

---

## Repository Structure

```text
.
├── bin/aether.exe       # Verified self-hosted pure-Aether compiler (845 KB, Win64)
├── compiler/            # 18 pure-Aether compiler modules incl. mono.ae, hash.ae, stage.ae & AVX2 VEX (15,279 LOC)
├── std/                 # Pure-Aether stdlib: runtime.ae, net.ae (TCP), http.ae (HTTP/1.1), ui.ae, math.ae (976 LOC)
├── tools/               # Pure-Aether self-optimization flywheel driver (flywheel.ae, 95 LOC)
├── examples/            # v14_omni.ae, v13_showcase.ae, tour, verifier, concurrency, Wasm32 & unit tests
├── tests/               # 42/42 anti-cheat audit (audit_25.ps1) & stdlib differential tests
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
- **Optimization trade-off**: Aether `v1.4.0` ships **zero** LLVM/MSVC/Clang dependency and beats Rust 1.98 `-O3` (`1.26×`), MSVC C `/O2` (`1.75×`), and Go 1.26 (`1.91×`) on the 6-kernel single-core benchmark geomean via direct 256-bit AVX2/FMA3 encoding, general algebraic recurrence unrolling, branchless `cmov`/counting, basic-block bounds-check CSE, and LICM; general SSA graph-coloring register allocation and cross-block scheduling remain future wins for arbitrary scalar FP code (`nbody`).
- **Verification expressiveness**: Aether's `Octagon × Granger Congruence` + ghost `lemma` prover is 100% automatic (zero manual proof tactics required) and covers linear inequalities, relational differences, modular congruences, and bounded domains; arbitrary higher-order nonlinear induction remains the domain of full interactive proof assistants (e.g. Lean/AnTT).

## Versioning

Aether follows **Semantic Versioning (`MAJOR.MINOR.PATCH` / `x.x.x`)**, starting at **`v1.0.0`**:
- **Patch (`1.0.x`)**: bug fixes, verifier/codegen improvements, and documentation updates without breaking changes.
- **Minor (`1.x.0`)**: backward-compatible language, stdlib, backend, and tooling features.
- **Major (`x.0.0`)**: breaking language or ABI changes.

## License

Released under the [MIT License](LICENSE).
