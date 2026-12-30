<div align="center">

# Aether (`v1.4.1`, `.ae`)

**A 100% self-hosted, zero-dependency, full-spectrum native systems programming language.**

*Entire compiler (`18` modules), register-allocating x86_64+AVX2+FMA3 (`f64x4` + `i64x4` + leaf auto-inlining + hardware `ror32`/`mov32`/`bswap32`) backend, multi-DLL PE64/ELF64 linker, Native JIT, Win32 multi-threading runtime, WebAssembly 1.0 compiler & Spec VM, true monomorphized generics + compile-time reflection (`@sizeof`/`@alignof`/`@fields`/`@type_name`), explicit struct layouts (`@repr(C)`/`@packed`/`@align`), Rust-grade `?` propagation, purity-fused compile-time staging (`stage`), inter-procedural `Octagon × Congruence` static verifier + zero-cost ghost `lemma` proofs & tamper-evident `--cert` certificates, NLL borrow checker, true native x86_64 multi-shot delimited continuations + effect polymorphism (`with E`) + unified `defer`, `Chan.close()` + bidirectional `select`, content-addressed canonical AST SHA-256 (`aether hash`), JSON-RPC 2.0 LSP, formatter, REPL, flywheel driver, pure-Aether stdlib + FS/TCP/Keep-Alive HTTP 1.1 stack, and production [`AetherScope`](apps/aetherscope/) web analyzer — written in **100% pure Aether (`16,973` LOC core + `1,149` LOC `AetherScope`)** with **ZERO Rust, ZERO C/C++, ZERO MSVC, ZERO Clang, and ZERO LLVM**.*

<p>
  <a href="README.md"><strong>English</strong></a> ·
  <a href="README_CN.md">简体中文</a> ·
  <a href="docs/COMPARISON.md"><strong>vs C/Rust/Go/Zig &amp; Rattle/Blood/Ichor</strong></a> ·
  <a href="docs/SPEC.md">Language Spec</a> ·
  <a href="docs/flywheel/HISTORY.md">Flywheel Ledger</a> ·
  <a href="tests/audit_25.ps1">45/45 Audit</a>
</p>

<p>
  <img src="https://img.shields.io/badge/version-v1.4.1%20(SemVer%20x.x.x)-3b82f6?style=flat-square" alt="Version v1.4.1" />
  <img src="https://img.shields.io/badge/implementation-100%25%20Pure%20Aether%20(16%2C973%20LOC)-0ea5e9?style=flat-square" alt="100% Pure Aether" />
  <img src="https://img.shields.io/badge/dependencies-ZERO%20Rust%20%7C%20C%20%7C%20LLVM%20%7C%20Linker-10b981?style=flat-square" alt="Zero Dependencies" />
  <img src="https://img.shields.io/badge/self--host-SHA--256%20Bit--Exact%20Fixed%20Point-8b5cf6?style=flat-square" alt="Fixed Point" />
  <img src="https://img.shields.io/badge/audit-45%2F45%20PASSED-22c55e?style=flat-square" alt="45/45 Audit" />
  <img src="https://img.shields.io/badge/license-MIT-f59e0b?style=flat-square" alt="MIT License" />
</p>

</div>

---

## Key Verified Metrics

| Metric | Verified Result | Notes |
|---|---|---|
| **Compiler + Stdlib + Flywheel** | **`16,973` LOC pure Aether** (`+1,149` LOC `AetherScope`) | 18 compiler modules (`15,529` LOC) + 6 stdlib incl. `std/fs.ae`, `std/net.ae`, `std/http.ae` (`1,349` LOC) + `tools/flywheel.ae` (`95` LOC) |
| **Full Self-Compile** | **`174 ms` → `911,360` bytes** | **`5.0×` faster** than `v1.0.0` (`863 ms`); compiles all 18 modules directly to Win64 PE32+ (`890 KB`) |
| **Self-Host Fixed Point** | **`SHA-256(Stage-2) == SHA-256(Stage-3)`** | `B19E35F7CFA0D6104331CC5331D3947003EB1A0D0E3AEEC113B60D0175AEDA05` |
| **Compile Speed (`bench` / `AetherScope`)** | **`26.07 ms` / `32.98 ms`** | **11.0×–32.2× faster than `rustc`**, **14.3×–60.2× faster than Go**, **63.7× faster than MSVC `cl`** |
| **Single-Core x64+AVX2 Geomean** | **`1.30×` Rust `-O3` · `1.77×` C · `1.95×` Go** | **#1 OVERALL — BEATS RUST `-O3`, MSVC `/O2` & GO 1.26 WITH ZERO LLVM!** (6/6 bit-exact parity) |
| **Real-World `AetherScope` App** | **`#1` HTTP Keep-Alive (`2,469 req/s`) · `143 KB` · `16.88 ms` scan** | Beats Go, Node & Rust `-O3` on Keep-Alive HTTP/1.1 & cold first-200 (`34.1 ms`); **`4.02×`** Gen-5 scan speedup! |
| **Anti-Cheat Audit** | **`45/45 PASSED, 0 FAILED`** | Covers Gen-5 `ror32`/`bswap32`/inlining, `std/fs.ae`, HTTP/1.1 Keep-Alive, `AetherScope` PE64, generics, multi-shot, lemmas & more |
| **Memory Safety & Leaks** | **`0` leaked allocations** | Verified via atomic `lock xadd` `--check-leaks` across JIT, PE64, multi-shot fibers, `?`+`defer`, 24-worker HTTP/1.1 & 20T |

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
# Expected identical SHA-256 (v1.4.1):
# B19E35F7CFA0D6104331CC5331D3947003EB1A0D0E3AEEC113B60D0175AEDA05
```

### 2. Everyday CLI Commands & Real-World `AetherScope` App

```powershell
# Build & launch AetherScope — 100% pure-Aether 20-thread codebase analyzer + live Keep-Alive HTTP/1.1 Web Dashboard (143 KB, 0 leaks!)
.\bin\aether.exe build apps\aetherscope\main.ae -o bin\aetherscope.exe
.\bin\aetherscope.exe --dir . --port 8780
# Or run the 4-language AetherScope app benchmark (Aether 1.4.1 vs Rust 1.98 -O3 vs Go 1.26 vs Node.js v24):
pwsh -NoProfile -ExecutionPolicy Bypass -File bench\app_bench\run_app_bench.ps1

# Run the v1.4.x Full-Spectrum Omni Showcase (Generics + Reflection + ? + Multi-Shot + Effect Poly + Lemma + HTTP/1.1 + AVX2 i64x4!)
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

# Run the complete 45/45 anti-cheat soundness, Gen-5 optimizer, production app & self-hosting audit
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

## Compiler Architecture (`16,973` LOC Pure Aether Core + `1,149` LOC `AetherScope`)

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
| [`compiler/x64_enc.ae`](compiler/x64_enc.ae) | 521 | Intel SDM x86_64 GPR (`mov32`, `ror32`, `bswap32`) + SSE2 + **3-byte VEX 256-bit AVX2/FMA3** (`f64x4` + `i64x4`) |
| [`compiler/x64_rt.ae`](compiler/x64_rt.ae) | 1,531 | Pure x86_64 Win64 runtime (`kernel32.dll`, leak-tracked heap, Win32 threads/`Chan.close`/`parallel_for`, **native x86_64 multi-shot delimited fiber continuations**) |
| [`compiler/x64_gen.ae`](compiler/x64_gen.ae) | 4,333 | Optimizing x86_64+AVX2 codegen (`f64x4`+`i64x4`, 4-wide AVX2 auto-vec, 8× affine unroll, **leaf auto-inlining**, **`ror32`/`mov32`/`bswap32`**, branchless `cmov`, bounds-check CSE, `?` + `DATA_RET_AGG`, ghost lemma erasure, multi-shot handlers, bidirectional `select`) |
| [`compiler/pe64.ae`](compiler/pe64.ae) | 314 | Standalone multi-DLL Windows x86_64 PE32+ `.exe` emitter (zero `.lib` / external linker) |
| [`compiler/elf64.ae`](compiler/elf64.ae) | 106 | Standalone Linux x86_64 ELF64 cross-compiler emitter |
| [`compiler/jit.ae`](compiler/jit.ae) | 112 | In-process Native x86_64 JIT (`VirtualAlloc` + live `LoadLibraryA`/`GetProcAddress` multi-DLL FFI) |
| [`compiler/wasm.ae`](compiler/wasm.ae) | 835 | Direct WebAssembly 1.0 `.wasm` emitter + built-in Wasm32 Spec Interpreter VM |
| [`compiler/lsp.ae`](compiler/lsp.ae) | 264 | JSON-RPC 2.0 Language Server (`initialize`, `publishDiagnostics`, `hover`, `documentSymbol`) |
| [`compiler/main.ae`](compiler/main.ae) | 328 | Unified pure-Aether CLI (`build`, `run`, `test`, `check`, `verify [--cert]`, `hash`, `fmt`, `inspect`, `repl`, `wasm-run`, `lsp`) |
| [`std/`](std/) (`6` files) + [`tools/flywheel.ae`](tools/flywheel.ae) | 1,444 | Pure-Aether `Map`, 8-ary `BinaryHeap`, Quicksort, RFC 8259 JSON, SHA-256, Base64, CRC-32C, **FS (`std/fs.ae`)**, **TCP (`std/net.ae`)**, **Keep-Alive HTTP/1.1 (`std/http.ae`)**, Wasm32 UI & flywheel driver |
| [`apps/aetherscope/`](apps/aetherscope/) (`3` files) | 1,149 | Production pure-Aether 20-thread repo analyzer + NIST SHA-256 + 24-worker Keep-Alive HTTP/1.1 Web Dashboard (`143 KB` standalone `.exe`, `0` leaks!) |

---

## Benchmarks (`Intel Core i5-14600K`, 14C/20T, Windows x86_64)

Reproduce: `pwsh -NoProfile -ExecutionPolicy Bypass -File bench\run_bench.ps1` ([`bench/results.json`](bench/results.json)) and `pwsh -NoProfile -ExecutionPolicy Bypass -File bench\app_bench\run_app_bench.ps1` ([`bench/app_bench/results.json`](bench/app_bench/results.json)).
Methodology: Identical algorithms across all 4 languages, 1 warmup + 5 cyclic-interleaved rounds, median reported, **strict bit-exact checksum & SHA-256 verification on every round**. **Aether `v1.4.1` runs 100% through its own pure-Aether x86_64+AVX2 backend (`bin/aether.exe`) with ZERO C/MSVC/Clang/LLVM/Rust.**

### Compile Times (`bench/bench_aether.ae` vs Rust / Go / MSVC C)

| Toolchain | Compile Time | Relative Speed | Notes |
|---|---:|---:|---|
| **Aether `v1.4.1` (`bin/aether.exe`, Pure x64+AVX2)** | **26.07 ms** | **1.0× (baseline)** | **Zero external compiler/linker** (`174 ms` full 18-mod self-host) |
| Rust 1.98 (`rustc -C opt-level=3`) | 285.99 ms | 11.0× slower | LLVM backend |
| Go 1.26 (`go build`) | 373.77 ms | 14.3× slower | Native Go compiler |
| MSVC C 19.44 (`cl /O2 /Oi /Ot /fp:precise`) | 1,660.56 ms | 63.7× slower | `vcvars64` + `cl.exe` + `link.exe` |

### Track A — Single-Core Kernels (Pure-Aether Direct x86_64+AVX2 vs C/Rust/Go, 6/6 Bit-Exact)

| Kernel | Aether `v1.4.1` (Pure x64+AVX2) | MSVC C `/O2` | Aether vs C | Rust 1.98 `-O3` | Aether vs Rust | Go 1.26 | Aether vs Go | Bit-Exact Checksum |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `mandelbrot` (`2000×2000 f64`) | **110.72 ms** | 337.52 ms | **3.05×** | 332.36 ms | **3.00×** | 348.26 ms | **3.15×** | `188259895` |
| `tail_lcg` (`50M become` steps) | **5.95 ms** | 47.65 ms | **8.00×** | 11.90 ms | **2.00×** | 47.84 ms | **8.04×** | `2060502201` |
| `collatz` (`1..2,000,000`) | **202.08 ms** | 338.15 ms | **1.67×** | 207.64 ms | **1.03×** | 298.24 ms | **1.48×** | `277182223` |
| `sieve` (`50M` primes `Bytes`) | **241.72 ms** | 233.12 ms | **0.96×** | 242.31 ms | **1.00×** | 231.57 ms | **0.96×** | `3001134` |
| `quicksort` (`2M i64`) | **125.07 ms** | 113.01 ms | **0.90×** | 116.58 ms | **0.93×** | 114.68 ms | **0.92×** | `1625905169` |
| `nbody` (`5M f64` orbits) | **85.79 ms** | 74.59 ms | **0.87×** | 71.88 ms | **0.84×** | 141.52 ms | **1.65×** | `538264891` |
| **Geometric Mean** | — | — | **1.77× C** | — | **1.30× Rust** | — | **1.95× Go** | **6/6 EXACT** |

### Track B — Pure-Aether Native Win32 20-Thread `parallel_for` × 4-Wide AVX2 (Zero C/LLVM/OpenMP)

| Mode (`bench/bench_parallel.ae`, `2000×2000` Mandelbrot) | Time | Speedup | Bit-Exact Checksum |
|---|---:|---:|---:|
| Pure-Aether Single-Core AVX2 (`v1.4.1`) | 108.44 ms | 1.00× (**3.05× vs C · 3.00× vs Rust · 3.15× vs Go**) | `188259895` |
| **Pure-Aether `parallel_for` (20 Win32 threads × AVX2)** | **15.30 ms** (Flywheel) / `21.57 ms` (`results.json`) | **7.19×** (**22.1× faster than single-core C**, **21.7× vs Rust**, **22.8× vs Go**) | `188259895` |

### Track C — Real-World Full-Stack App Benchmark (`AetherScope`: 20T Repo Scan + SHA-256 + Keep-Alive HTTP/1.1)

Parity-verified across all 4 languages (`files=66`, `code_loc=20,697`, `fns=767`, bit-exact `bin/aether.exe` SHA-256):

| Metric | **Aether `v1.4.1`** | **Rust 1.98 `-O3`** | **Go 1.26** | **Node.js v24** |
|---|---:|---:|---:|---:|
| **Compile Time** | **`32.98 ms` (#1)** | `1,063.35 ms` (`32.2×`) | `1,986.12 ms` (`60.2×`) | N/A |
| **Standalone Binary** | **`143.0 KB` (#1)** | `329.0 KB` (`2.3×`) | `8,651.5 KB` (`60.5×`) | `90,649.8 KB` rt |
| **Cold CLI Scan (Wall / In-Proc)** | **`16.88 ms` / `8.68 ms`** (`4.02×` Gen-5 gain!) | **`16.40 ms`** / `5.38 ms` | `49.07 ms` / `3.28 ms` (SHA-NI) | `108.82 ms` / `15.62 ms` |
| **Cold Server First-200** | **`34.10 ms` (#1)** | `35.38 ms` | `57.42 ms` | `102.63 ms` |
| **HTTP/1.1 Keep-Alive (`default`)** | **`2,469.1 req/s` (`p50=5.43 ms`, #1!)** | `2,301.1 req/s` | `2,447.7 req/s` | `2,421.7 req/s` |
| **Peak Working Set (RSS)** | **`5.97 MB`** | **`5.67 MB`** | `16.24 MB` | `58.39 MB` |

> See full multi-generation flywheel progression (`v1.0.0` → `v1.4.1`) in [`docs/flywheel/HISTORY.md`](docs/flywheel/HISTORY.md).

---

## How Aether Compares — Mainstream & Emerging Languages

> Full forensic breakdown & "Who Wins & By How Much" scorecard: **[`docs/COMPARISON.md`](docs/COMPARISON.md)** (plus deep-dive [`docs/VS_ICHOR.md`](docs/VS_ICHOR.md)).

### vs Mainstream Systems Languages (`C/C++`, `Rust`, `Go`, `Zig`)

| Dimension | **Aether `v1.4.1`** | **C / C++** | **Rust** | **Go** | **Zig `0.15`** |
|---|---|---|---|---|---|
| **External Backend / Linker** | **ZERO** (`890 KB`, multi-DLL PE64 + JIT) | Linker + MSVC/Clang | **LLVM** + linker | None | **LLVM** (Release & Win64) |
| **Compile Speed (`bench`)** | **`26.07 ms`** (`174 ms` full 18-mod self-host) | `1,661 ms` (`63.7×` slower) | `286 ms` (`11.0×` slower) | `374 ms` (`14.3×` slower) | Fast debug, LLVM release |
| **Generics, Reflection & Staging** | **Monomorphized `[T]`** + **`@sizeof`/`@alignof`/`@fields`/`@type_name`** + **`@repr(C)`/`@packed`/`@align`** + **Purity-fused `stage`** | Templates + `constexpr` | Monomorphized generics + `const fn` | Generics (no reflection/comptime) | `comptime` generics & reflection |
| **Static Verification & Lemmas** | **Inter-proc `Octagon×Congruence`** + **Zero-cost ghost `lemma`** + **Tamper-evident `--cert`** + **Counterexamples** | None | External Kani/Verus | None | None |
| **Memory Safety, `?` & Cleanup** | **Zero-GC** NLL Borrow (`E0301`–`E0306`) + **Rust `?`** + **Effect-Unified `defer`**/RAII (`0` leaks) | Manual (UB/UAF) | **Zero-GC** NLL Borrow + `?` | Tracing GC + `defer` | Manual + `try` + `defer` |
| **SIMD, FFI & Networking** | **`f64x4` + `i64x4` AVX2/FMA3** + Capability `extern "dll"` + FS (`std/fs.ae`) + TCP (`std/net.ae`) + **Keep-Alive HTTP/1.1 (`std/http.ae`)** + `Chan.close()` + **bidirectional `select`** + 20T `parallel_for` | Intrinsics + OpenMP | `std::simd` (nightly) + Rayon | Goroutines + `select` + `net/http` | `@Vector` + `@cImport` |
| **Single-Core Perf (Zero LLVM)** | **`1.30×` Rust `-O3` · `1.77×` C · `1.95×` Go** | `1.00×` baseline | `1.36×` C (LLVM `-O3`) | `0.91×` C | ~`1.0×` C (LLVM Release) |

### vs Emerging Systems Languages (`Rattle`, `Blood`, `Ichor / ichorc`)

| Dimension | **Aether `v1.4.1`** | **Rattle** (`anthropics/rattle`) | **Blood** (`jkindrix/blood`) | **Ichor / `ichorc`** (`yetone/ichor`) |
|---|---|---|---|---|
| **Compiler & Size** | **18 pure-Aether modules (`16,973` LOC core)** | Rust-like + **AnTT** prover + **Lean** `x86-model` | Self-hosted in Blood (~103K LOC) | Single 8,227-line file (`ichorc.ichor`) |
| **Native Backend Dependency** | **ZERO** (direct x86_64+AVX2 **`1.30×` Rust `-O3`!**) | Verified x86-64 Linux backend (preview) | **LLVM 18** | External **`clang -O3`** + `gzip` |
| **Self-Host Fixed Point** | **Native PE64 binary SHA-256** (`174 ms`) | Research preview | 3-gen bootstrap **via LLVM 18** | Compares **LLVM IR `.ll` text** |
| **Verification, Lemmas & Certs** | **Automatic** `stage` + `Octagon×Congruence` + **Zero-cost ghost `lemma`** + **Tamper-evident `--cert`** + **Counterexamples** | **Full dependent types** & manual/LLM AnTT proofs | Linear/affine types + escape analysis | Octagon **capped at 24 vars**, no congruence/staging/lemmas |
| **Effects & Content-Addressing** | **Zero-GC Native x86_64 Multi-Shot Delimited Continuations** + **Effect Polymorphism (`with E`)** + **AST SHA-256 (`aether hash`)** (`0` leaks!) | Ownership + formal proofs (no effects) | Runtime generational refs + multi-shot effects + content-addressed code | Static lint only; no runtime effects or hashing |
| **Concurrency, Net & DX** | **20T×AVX2 `parallel_for`** + `Chan.close` + bidirectional `select` + **FS/TCP/Keep-Alive HTTP/1.1** + **`AetherScope`** + `f64x4`/`i64x4` + LSP + REPL + **45/45 audit** | LLM Agent Skills (`AGENTS.md`) | Multiple dispatch | Single-threaded; CLI only |

---

## Repository Structure

```text
.
├── bin/aether.exe       # Verified self-hosted pure-Aether compiler (890 KB, Win64)
├── compiler/            # 18 pure-Aether compiler modules incl. Gen-5 inliner/ror32/bswap32 & AVX2 VEX (15,529 LOC)
├── std/                 # Pure-Aether stdlib: runtime.ae, fs.ae, net.ae, http.ae (Keep-Alive), ui.ae, math.ae (1,349 LOC)
├── apps/aetherscope/    # Production pure-Aether 20T codebase analyzer + live HTTP/1.1 Web Dashboard (1,149 LOC)
├── tools/               # Pure-Aether self-optimization flywheel driver (flywheel.ae, 95 LOC)
├── examples/            # v14_omni.ae, v13_showcase.ae, tour, verifier, concurrency, Wasm32 & unit tests
├── tests/               # 45/45 anti-cheat audit (audit_25.ps1) & stdlib differential tests
├── bench/               # Core 6-kernel suite & 4-language AetherScope app_bench/ (Aether vs C/Rust/Go/Node)
├── site/                # Live pure-Aether Wasm32 showcase (app.ae -> aether_site.wasm)
├── docs/                # SPEC.md, COMPARISON.md, VS_ICHOR.md, flywheel/HISTORY.md & screenshot
├── aether.toml          # Workspace manifest
└── LICENSE              # MIT License
```

> *Note on `bench/`*: `bench/bench_c.c`, `bench/bench_rs.rs`, and `bench/bench_go.go` exist solely as external competitor comparison baselines for `bench/run_bench.ps1` and are not part of Aether's compiler or runtime. Historical Stage-0 Rust bootstrap commits remain accessible in Git history (`f0889ef`).

---

## Honest Scope & Roadmap

- **Native runtime host**: `bin/aether.exe` currently runs natively on Windows x86_64 (emitting multi-DLL PE32+ executables and resolving DLLs live in Native JIT) while cross-compiling standalone Linux x86_64 ELF64 (`--backend=elf64`) and portable WebAssembly 1.0 (`--backend=wasm32`). Native Linux/macOS host builds and ARM64 codegen are future milestones.
- **Optimization trade-off**: Aether `v1.4.1` ships **zero** LLVM/MSVC/Clang dependency and beats Rust 1.98 `-O3` (`1.30×`), MSVC C `/O2` (`1.77×`), and Go 1.26 (`1.95×`) on the 6-kernel single-core benchmark geomean via direct 256-bit AVX2/FMA3 encoding, general pure-scalar leaf auto-inlining, hardware `ror32`/`mov32`/`bswap32`, general algebraic recurrence unrolling, branchless `cmov`/counting, basic-block bounds-check CSE, and LICM; general SSA graph-coloring register allocation and cross-block scheduling remain future wins for arbitrary scalar FP code (`nbody`) and hardware SHA-NI intrinsics.
- **Verification expressiveness**: Aether's `Octagon × Granger Congruence` + ghost `lemma` prover is 100% automatic (zero manual proof tactics required) and covers linear inequalities, relational differences, modular congruences, and bounded domains; arbitrary higher-order nonlinear induction remains the domain of full interactive proof assistants (e.g. Lean/AnTT).

## Versioning

Aether follows **Semantic Versioning (`MAJOR.MINOR.PATCH` / `x.x.x`)**, starting at **`v1.0.0`**:
- **Patch (`1.0.x`)**: bug fixes, verifier/codegen improvements, and documentation updates without breaking changes.
- **Minor (`1.x.0`)**: backward-compatible language, stdlib, backend, and tooling features.
- **Major (`x.0.0`)**: breaking language or ABI changes.

## License

Released under the [MIT License](LICENSE).
