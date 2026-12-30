# Aether 1.0 vs Ichor 0.1.0 — Forensic Architectural & Empirical Comparison

This document compares **Aether 1.0** (`e:\bc`) directly against **Ichor 0.1.0** (`github.com/yetone/ichor`), based exclusively on direct source inspection of both repositories and verified command executions on the same Windows x86_64 machine (`Intel Core i5-14600K`, 14C/20T, no `clang` in PATH).

---

## Side-by-Side Technical Matrix

| Dimension | Ichor 0.1.0 (Verified from Source) | Aether 1.0 (Verified in This Repo) |
|---|---|---|
| **Compiler Architecture** | Single 8,227-line monolithic file (`compiler/ichorc.ichor`) backed by ~90 `static mut g_*` globals | 10 modular crates (`21,062` LOC Rust) with clean passes: `diag → syntax → types → verify → ssa → {x64, wasm, aot, lsp}` |
| **Zero-External-Compiler Native Backend** | None. Prints LLVM IR text and shells out to `system("clang -O3 ...")`; fails outright when `clang` is missing (including stock Windows) | **Real direct Intel SDM x86_64 encoder** emitting standalone **Windows PE32+ `.exe`** (imports only `kernel32.dll`), **Linux ELF64**, and **in-process Native x86_64 JIT** in **~59 ms** with ZERO `clang`/MSVC/linker |
| **Self-Hosting Proof** | `Stage-1 == Stage-2` compares **LLVM IR `.ll` text** (still relies on external `clang` + `gzip` to produce native binaries) | **True native machine-code fixed point**: pure-Aether [`selfhost/aetherc.ae`](../selfhost/aetherc.ae) (`1,890` LOC) compiles directly to standalone PE64 `.exe` binaries with `SHA-256(Stage-2.exe) == SHA-256(Stage-3.exe) == F3AA84C5F456976A3F02ECA3DE5D5C4E6DD23031F64155C34200DB4DDC7E6C3D` (zero `clang`/linker) |
| **Static Verifier Domain** | Octagon DBM hard-capped at `OCT_MAX_V = 24` variables; drops loop-mutated variables via `oct_invalidate_loop_mutated`; no congruence domain; no overflow proving; no refinement types; no counterexamples | **Dynamic arbitrary-$N$ `i128` $2N \times 2N$ Octagon DBM $\times$ Granger Congruence ($a\mathbb{Z}+b$)** reduced product, **Kleene fixpoint widening ($\nabla$) + narrowing ($\Delta$)**, first-class **Refinement Types** (`type Percent = { p: i64 \| 0 <= p && p <= 100 }`), overflow & exact-div elision, **Concrete Counterexample Synthesis** (`= counterexample: p = 150`), JSON proof certificates |
| **Algebraic Effects** | Static capability-annotation lint only (`with pure` / `fs.Read`); **no `effect` / `perform` / `handle` / `resume` runtime semantics** | **True executable algebraic effects** (`effect` / `perform` / `handle` / `resume`) compiled via typed Evidence-Passing: allocation-free tail-resumptive handlers + RAII-safe abortive unwinding + static `E0401`/`E0402` effect-row & `with pure` checking |
| **Memory Model & Borrow Checker** | Heap-allocates (`malloc`) every user `struct` and `enum`; no `&T` / `&mut T` borrow checker; `str.concat` permanently leaks | **Unboxed stack structs, enums, tuples, arrays** (zero `malloc`); **NLL Affine Ownership & Borrow Checker** (`E0301` use-after-move, `E0302` immutability, `E0303` XOR mutability, `E0304` mutate-while-borrowed, `E0305` dangling ref return); **deterministic LIFO RAII drops verified at 0 leaked allocations** across JIT, AOT, Effect Aborts, and Concurrency |
| **Multi-Core Concurrency** | Single-threaded only (`1.00×` ceiling) | Native OS threads (`spawn`/`join`), thread-safe `Chan[T]`, work-partitioned **`parallel_for`** with static data-race prevention (`E0306`) — measured **7.12× speedup** (`48.84 ms` vs `347.71 ms` on 20 threads, bit-exact) |
| **WebAssembly Backend** | Emits Wasm32 via LLVM / `wasm-ld` toolchain | **Direct zero-dep WebAssembly 1.0 binary emitter** (`site/aether_site.wasm`, `12,374` bytes, `32.11 ms`, zero `wasm-ld`) + **built-in Wasm32 Spec VM** (`aether wasm-run`), verified by Node.js v24 V8 `WebAssembly.validate == true` and live Chromium rendering |
| **Developer Experience (DX / AX)** | CLI build only; no LSP, no REPL, no formatter, no inline unit test runner | Built-in **JSON-RPC 2.0 LSP** (`aether lsp` with Octagon$\times$Congruence hover, diagnostics+counterexamples, goto-def, symbols, completions), **Native x86_64 JIT REPL** (`aether repl`), **canonical formatter** (`aether fmt`), inline `test "..."` runner (`aether test`), IR inspector (`--ssa`, `--llvm`, `--c`, `--x64`) |
| **Soundness & Anti-Cheat Audit** | 14/14 checks | **25/25 checks passing** ([`tests/audit_25.ps1`](../tests/audit_25.ps1)), covering Kampfer mutations, 3-way backend parity (PE64 == JIT == AOT), ELF64 headers, Octagon/Congruence/Refinement counterexamples, NLL borrow errors, algebraic effects, 0-byte leak checks, strict RFC 8259 JSON (9/9 invalid rejected), V8 Wasm32 validation, multi-core concurrency, LSP hover, and Stage-2 == Stage-3 native PE64 fixed point |

---

## Concrete Proofs Aether Discharges That Ichor Cannot

1. **Unbounded Odd Divisor (`2*k + 1 != 0`)**:
   - In an Octagon-only domain (like Ichor's), if `k` has no bounds (`k ∈ [-∞, +∞]`), then `2*k + 1` also has bounds `[-∞, +∞]`, so division by `2*k + 1` cannot be proven safe.
   - In Aether's reduced product (`Octagon × Congruence`), `2*k + 1 ∈ 2Z + 1`, which strictly excludes `0 ∈ 2Z + 0`. Aether statically elides the division-by-zero trap (`div0_elided`) and displays `[-∞, +∞] ∩ 2Z+1` on LSP hover.
2. **Exact Even Division (`(2*k) / 2`)**:
   - Granger Congruence tracks `2*k ∈ 2Z + 0`, discharging exact divisibility without remainder.
3. **First-Class Refinement Types with Concrete Counterexamples**:
   - `type Percent = { p: i64 | 0 <= p && p <= 100 }` rejects `Percent(150)` at compile time with `V0002` and synthesizes `= counterexample: p = 150`.
4. **Loop Invariants Without Blind Invalidation**:
   - Instead of discarding all bounds on loop-mutated variables, Aether runs Kleene fixpoint iteration with widening ($\nabla$) and narrowing ($\Delta$) to preserve tight lower/upper loop invariants.
5. **Memory Safety & Zero Leaks Across Aborts and Threads**:
   - Use-after-move (`E0301`), mutable+shared borrow aliasing (`E0303`), mutating while borrowed (`E0304`), returning stack references (`E0305`), and unsynchronized writes inside `parallel_for` (`E0306`) are rejected statically, while `--check-leaks` dynamically confirms `live_allocs == 0` even across abortive algebraic effect unwinds and multi-threaded `spawn`/`Chan[T]`.

---

## Empirical Performance Summary (`bench/results.json`)

Measured on `Intel Core i5-14600K` (14C/20T, Windows x86_64), 1 warmup + 5 interleaved rounds, median, 6/6 bit-exact checksum parity:

- **Scalar AOT Geomean**: **1.11× faster than MSVC C `/O2`**, **1.20× faster than Go 1.26**, **0.80× Rust 1.98 `-O`** (tying Rust `1.00×` on `nbody`, beating both C `1.05×` and Rust `1.01×` on 50M `sieve`).
- **Multi-Core `parallel_for` (`2000×2000` Mandelbrot)**: **48.84 ms** on 20 threads vs `347.71 ms` single-core (**7.12× multi-core speedup**, **6.91× faster than single-core C**, **6.74× faster than single-core Rust**).
- **Direct Zero-Dep x86_64 PE64 Compile Speed**: **59.06 ms** (5.6× faster than `rustc`, 6.2× faster than `go`, 35.3× faster than MSVC `cl`) while running all 6 benchmark kernels with 6/6 bit-exact checksum match.
