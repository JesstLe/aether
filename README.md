# Aether 1.0 (`.ae`)

**A provably safe, effectful, zero-GC native systems programming language with direct zero-dependency x86_64 machine-code generation, reduced-product static verification, executable algebraic effects, NLL borrow checking, native multi-core concurrency, built-in LSP/REPL/Formatter, and a bit-for-bit self-hosted native PE64 fixed point.**

- **Compiler & Toolchain**: 10-crate modular Rust workspace (`21,062` LOC across `crates/`), zero compiler warnings in `--release`.
- **Self-Hosted Compiler**: Pure-Aether native x86_64 PE64 compiler ([`selfhost/aetherc.ae`](selfhost/aetherc.ae), `1,890` LOC) emitting standalone Windows PE32+ `.exe` binaries directly from Aether source with **zero external compiler or linker** — verified bit-for-bit machine-code fixed point (`SHA-256(Stage-2.exe) == SHA-256(Stage-3.exe)`).
- **Anti-Cheat Soundness, Safety, Leak & Tooling Audit**: **25/25 PASSED, 0 FAILED** ([`tests/audit_25.ps1`](tests/audit_25.ps1)).
- **Performance (Intel Core i5-14600K, 14C/20T, 6/6 bit-exact checksum parity)**:
  - **Scalar AOT**: **1.11× faster than MSVC C `/O2`**, **1.20× faster than Go 1.26**, **0.80× Rust 1.98 `-C opt-level=3`** (tying Rust `1.00×` on `nbody`, beating C `1.05×` & Rust `1.01×` on 50M `sieve`).
  - **Multi-Core `parallel_for`**: **7.12× real multi-core speedup** on 20 threads (`48.84 ms` vs `347.71 ms` single-core Mandelbrot — **6.91× faster than single-core C** and **6.74× faster than single-core Rust**).
  - **Compile Speed (Direct zero-dep x86_64 PE64)**: **59.06 ms** vs `333.66 ms` (`rustc`), `366.30 ms` (`go`), `2083.65 ms` (`MSVC cl`).

---

## Architecture

| Crate | Role |
|---|---|
| [`crates/aether-diag`](crates/aether-diag) | Multi-span colored Elm/Rust diagnostics with concrete counterexample rendering (`= counterexample: ...`) |
| [`crates/aether-syntax`](crates/aether-syntax) | Lexer (newline-aware optional semicolons, hex/bin/oct/float/f-strings), Pratt/RD parser, AST, canonical formatter (`aether fmt`) |
| [`crates/aether-types`](crates/aether-types) | Cycle-safe multi-file `use` loader, type & trait checker, algebraic effect row & `with pure` checker, Maranget-style pattern exhaustiveness checker, and **NLL Affine Ownership & Borrow Checker** (`E0301`–`E0306`) |
| [`crates/aether-verify`](crates/aether-verify) | **Dynamic arbitrary-$N$ `i128` $2N \times 2N$ Octagon DBM $\times$ Granger Congruence ($a\mathbb{Z}+b$)** reduced product, Kleene widening ($\nabla$) + narrowing ($\Delta$), first-class refinement types, overflow & exact-div elision, concrete counterexample synthesis, JSON proof certificates |
| [`crates/aether-ssa`](crates/aether-ssa) | Typed CFG SSA IR, Evidence-Passing algebraic effect lowering (allocation-free tail-resumptive + RAII-safe abortive unwind), unboxed stack structs/enums/tuples/arrays, deterministic LIFO RAII drops, constant folding, strength reduction, GVN/CSE, DCE |
| [`crates/aether-backend-x64`](crates/aether-backend-x64) | Direct Intel SDM x86_64 encoder (GPR + SSE2 `f64` including `sqrtsd`), standalone **Windows PE32+ `.exe`** emitter (imports only `kernel32.dll`, zero linker), standalone **Linux ELF64** emitter, and **in-process Native x86_64 JIT** |
| [`crates/aether-backend-wasm`](crates/aether-backend-wasm) | Direct zero-dependency **WebAssembly 1.0 (`.wasm`)** binary emitter (zero `wasm-ld`) + built-in **Wasm32 Spec Interpreter VM** (`aether wasm-run`) |
| [`crates/aether-backend-aot`](crates/aether-backend-aot) | Native-`double` C23 optimizing emitter + Opaque-Pointer LLVM IR emitter (`--llvm`) + leak-tracked systems runtime (SwissTable `Map`, 8-ary Floyd `BinaryHeap`, 11-bit LSD Radix Sort, strict RFC 8259 JSON, FIPS 180-4 SHA-256, RFC 4648 Base64, CRC-32C, native OS threads `spawn`/`Chan[T]`/`parallel_for`) |
| [`crates/aether-lsp`](crates/aether-lsp) | Real JSON-RPC 2.0 Language Server (`initialize`, `didOpen`, `didChange`, `publishDiagnostics`, Octagon$\times$Congruence `hover`, `definition`, `documentSymbol`, `completion`) |
| [`crates/aether-cli`](crates/aether-cli) | Unified `aether` CLI (`build`, `run`, `test`, `check`, `verify`, `fmt`, `inspect`, `repl`, `wasm-run`, `lsp`) |

---

## Quick Start

### Build the Toolchain

```powershell
cargo build --release
.\target\release\aether.exe --version
```

### Everyday CLI Commands

```powershell
# Run instantly via in-process Native x86_64 JIT (with 0-byte memory leak audit)
.\target\release\aether.exe run --jit --check-leaks examples\tour.ae

# Build a standalone Windows PE64 .exe with ZERO external compiler or linker
.\target\release\aether.exe build --backend=x64 examples\tour.ae -o build\tour.exe
.\build\tour.exe

# Build a standalone Linux x86_64 ELF64 binary (cross-compiled from Windows, zero linker)
.\target\release\aether.exe build --backend=elf64 examples\tour.ae -o build\tour_linux

# Build an optimizing native AOT executable with 0-byte leak verification
.\target\release\aether.exe build --backend=aot --check-leaks examples\concurrency.ae -o build\conc.exe
.\build\conc.exe

# Build & run WebAssembly 1.0 directly (zero wasm-ld) via built-in Spec VM
.\target\release\aether.exe build --backend=wasm32 examples\wasm_compute.ae -o build\compute.wasm
.\target\release\aether.exe wasm-run build\compute.wasm fib 20

# Inspect Static Verification Proof Certificates (Octagon x Congruence)
.\target\release\aether.exe verify --json examples\verify_showcase.ae

# Run inline `test "..."` blocks, format code, inspect IR, or launch JIT REPL / LSP
.\target\release\aether.exe test examples\unit_tests.ae
.\target\release\aether.exe fmt examples\tour.ae
.\target\release\aether.exe inspect --llvm examples\tour.ae
.\target\release\aether.exe repl
.\target\release\aether.exe lsp
```

---

## Language Highlights

### 1. Reduced-Product Static Verification (`Octagon DBM × Granger Congruence`) + Refinement Types

```aether
type Percent = { p: i64 | 0 <= p && p <= 100 }

fn safe_div(a: i64, b: i64) -> i64
    requires b > 0
{
    a / b   // div0_elided statically!
}

// Impossible in Octagon-only verifiers: k is unbounded, so 2*k + 1 is in [-inf, +inf],
// yet Granger Congruence proves (2*k + 1) in 2Z+1 -> NEVER 0 -> div0_elided!
fn divide_by_odd(a: i64, k: i64) -> i64 {
    let denom = 2 * k + 1
    a / denom
}
```

When an obligation fails (e.g., `safe_div(42, 0)` or `apply_discount(150)`), Aether synthesizes a concrete counterexample directly in the diagnostic (`= counterexample: p = 150`) and surfaces inferred invariants (`[-∞, +∞] ∩ 2Z+1`) on LSP hover.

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

// Compiled via Evidence-Passing: tail-resumptive handlers run allocation-free,
// abortive handlers unwind deterministically while running all LIFO RAII drops (0-byte leaks).
var s: i64 = 32
let r = handle { bump() } with {
    State.get() => resume(s),
    State.put(v) => { s = v; resume(()) }
}
```

### 3. NLL Borrow Checking, Unboxed Stack Values & Race-Free Multi-Core Concurrency

- Affine ownership (`take` move → `E0301`), immutability (`E0302`), XOR mutability (`&x` + `&mut x` → `E0303`), mutate-while-borrowed (`E0304`), dangling-reference-return prevention (`E0305`), and static data-race prevention in `parallel_for` (`E0306`).
- User `struct` and `enum` values live **unboxed on the stack** (zero `malloc`), while heap containers (`Vec`, `Bytes`, `Map`, `BinaryHeap`, `Chan`, `OwnedStr`) are freed deterministically via LIFO RAII drops.
- First-class OS threads (`spawn` / `join`), mutex+condvar `Chan[T]`, and work-partitioned `parallel_for`.

---

## Verified Benchmarks (`Intel Core i5-14600K`, 14C/20T, Windows x86_64)

Reproduce: `pwsh -NoProfile -ExecutionPolicy Bypass -File bench\run_bench.ps1` (saved in [`bench/results.json`](bench/results.json)).
Methodology: Identical pure scalar algorithms across all 4 languages, 1 warmup + 5 cyclic-interleaved rounds, median reported, **strict bit-exact checksum verification on every round**.

### Compile Times (`bench/bench_aether.ae` vs C / Rust / Go)

| Toolchain | Compile Time | Notes |
|---|---:|---|
| **Aether Direct x86_64 PE64 (`--backend=x64`)** | **59.06 ms** | **Zero external compiler/linker** (`kernel32.dll` only) |
| Rust 1.98 (`rustc -C opt-level=3`) | 333.66 ms | LLVM backend |
| Go 1.26 (`go build`) | 366.30 ms | Native Go compiler |
| Aether Optimizing AOT (`--backend=aot`) | 1997.71 ms | Emits native-`double` C23 + invokes MSVC `/O2 /fp:precise` |
| MSVC C 19.44 (`cl /O2 /Oi /Ot /fp:precise`) | 2083.65 ms | MSVC `vcvars64` + `cl.exe` + `link.exe` |

### Track A — Pure Scalar Kernels (Bit-Exact Parity Across All 4 Languages)

| Kernel | Aether AOT | MSVC C `/O2` | Aether vs C | Rust 1.98 `-O` | Aether vs Rust | Go 1.26 | Aether vs Go | Bit-Exact Checksum |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `mandelbrot` (`2000×2000 f64`) | 349.23 ms | 337.44 ms | 0.97× | 329.30 ms | 0.94× | 344.08 ms | 0.99× | `188259895` |
| `nbody` (`5M f64` orbits) | **71.33 ms** | 75.12 ms | **1.05×** | 71.55 ms | **1.00×** | 141.30 ms | **1.98×** | `538264891` |
| `collatz` (`1..2,000,000`) | 346.92 ms | 340.71 ms | 0.98× | 209.70 ms | 0.60× | 299.96 ms | 0.86× | `277182223` |
| `sieve` (`50M` primes `Bytes`) | **239.98 ms** | 252.64 ms | **1.05×** | 242.25 ms | **1.01×** | 231.44 ms | 0.96× | `3001134` |
| `quicksort` (`2M i64`) | 123.84 ms | 113.44 ms | 0.92× | 117.40 ms | 0.95× | 115.93 ms | 0.94× | `1625905169` |
| `tail_lcg` (`50M become` steps) | **24.05 ms** | 47.70 ms | **1.98×** | 12.06 ms | 0.50× | 47.41 ms | **1.97×** | `2060502201` |
| **Geometric Mean** | — | — | **1.11× C** | — | **0.80× Rust** | — | **1.20× Go** | **6/6 EXACT** |

> *Honest note on Rust `collatz`/`tail_lcg`*: `rustc` uses LLVM, which lowers `if (n & 1) == 0` to branchless `cmov` and unrolls `tail_lcg` with ILP, whereas Aether's `--backend=aot` invoked MSVC `cl.exe` on this host (no `clang` installed in PATH). Aether also supports `--llvm` IR emission (`aether inspect --llvm`).

### Track B — Native Multi-Core `parallel_for` (20 Threads vs Single-Core)

| Mode (`bench/bench_parallel.ae`, `2000×2000` Mandelbrot) | Time | Speedup | Checksum |
|---|---:|---:|---:|
| Single-Core Sequential | 347.71 ms | 1.00× | `188259895` |
| **Aether `parallel_for` (20 hardware threads)** | **48.84 ms** | **7.12×** (**6.91× vs C**, **6.74× vs Rust**) | `188259895` |

### Track C — Zero-Dependency Direct x86_64 PE64 Backend (`--backend=x64`)

Compiled directly to native x86_64 machine code + PE32+ headers in **59.06 ms** (zero MSVC, zero Clang, zero linker) with **6/6 bit-exact checksum parity**:
`mandelbrot` `1120.04 ms` · `nbody` `206.36 ms` (hardware `sqrtsd`) · `collatz` `873.51 ms` · `sieve` `511.72 ms` · `quicksort` `299.83 ms` · `tail_lcg` `126.17 ms`.

---

## Bit-for-Bit Self-Hosted Native Machine-Code Fixed Point

[`selfhost/aetherc.ae`](selfhost/aetherc.ae) (`1,890` LOC of pure Aether) implements a complete lexer, recursive-descent parser, x86_64 machine-code assembler, and Windows PE32+ `.exe` emitter using zero external compilers or linkers:

1. **Stage-0 → Stage-1**: `aether.exe build --backend=x64 selfhost/aetherc.ae -o build/aetherc_stage1.exe` (`120,320` bytes)
2. **Stage-1 → Stage-2**: `aetherc_stage1.exe selfhost/aetherc.ae build/aetherc_stage2.exe` (`98,304` bytes, 92 functions compiled)
3. **Stage-2 → Stage-3**: `aetherc_stage2.exe selfhost/aetherc.ae build/aetherc_stage3.exe` (`98,304` bytes, 92 functions compiled)
4. **Fixed Point**:
   ```text
   SHA-256(aetherc_stage2.exe) == SHA-256(aetherc_stage3.exe)
   == F3AA84C5F456976A3F02ECA3DE5D5C4E6DD23031F64155C34200DB4DDC7E6C3D
   ```
5. **Stage-3 End-to-End Verification**: Stage-3 compiles [`examples/selfhost_target.ae`](examples/selfhost_target.ae) into a standalone `5,120`-byte native PE64 executable that runs and outputs `collatz(27)=111`, `primes(<=10000)=1229`.

---

## Pure-Aether Wasm32 Declarative UI Showcase

[`site/app.ae`](site/app.ae) + [`std/ui.ae`](std/ui.ae) compile directly to [`site/aether_site.wasm`](site/aether_site.wasm) (`12,374` bytes, `32.11 ms`, zero `wasm-ld`) with **0 HTML tags (`<div`/`<section`/`<span`/`</`) inside the `.wasm` binary** and a minimal binary DOM/CSSOM/Canvas bridge in [`site/index.html`](site/index.html). Verified live in both Node.js v24 V8 (`WebAssembly.validate == true`) and Chromium browser (animated Aether Field + live `f64` Mandelbrot pixel shader, interactive Octagon$\times$Congruence prover buttons, and live Wasm32 `Collatz(100k) = 10,753,840`, zero console errors).

---

## Verification & Documentation

- **Full 25/25 Anti-Cheat Audit**: `pwsh -NoProfile -ExecutionPolicy Bypass -File tests\audit_25.ps1`
- **Language Specification**: [`docs/SPEC.md`](docs/SPEC.md)
- **Forensic Comparison vs Ichor 0.1.0**: [`docs/VS_ICHOR.md`](docs/VS_ICHOR.md)

## Honest Scope & Current Boundaries

- **Direct x86_64 backend (`--backend=x64`)** covers standalone PE64/ELF64 and in-process JIT without external tools, using a fast linear stack-slot codegen (~2–3× slower than optimizing AOT, ideal for sub-60ms dev builds and self-hosting); maximum scalar optimization uses `--backend=aot` (C23 → MSVC/Clang) or `--llvm`.
- **Self-hosted compiler (`selfhost/aetherc.ae`)** implements the full core systems subset needed to compile itself and native programs directly to PE64 machine code (functions, structs/globals/arrays, `Vec`/`Bytes`, `while`/`for`, File I/O, PE32+ linking), while the 10-crate Stage-0 toolchain adds the full Octagon$\times$Congruence verifier, NLL borrow checker, algebraic effects, Wasm32 backend, and LSP server.
- **Algebraic effects**: Tail-resumptive and single-shot abortive handlers are fully implemented with deterministic LIFO RAII unwinding (0-byte leaks); multi-shot delimited continuations (`resume` called multiple times per `perform`) are out of scope for v1.0.
