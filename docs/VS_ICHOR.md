# Aether `v1.1.0` vs Ichor 0.1.0 — Forensic Architectural & Empirical Comparison

This document compares **Aether `v1.1.0`** (`100%` pure-Aether self-hosted) directly against **Ichor 0.1.0** (`github.com/yetone/ichor`), based exclusively on direct source inspection of both repositories and verified command executions on the same Windows x86_64 machine (`Intel Core i5-14600K`, 14C/20T, no `clang` in PATH).

---

## Side-by-Side Technical Matrix

| Dimension | Ichor 0.1.0 (Verified from Source) | Aether `v1.1.0` (100% Pure-Aether, Verified in This Repo) |
|---|---|---|
| **Compiler Implementation** | Single 8,227-line monolithic file (`compiler/ichorc.ichor`) that prints LLVM IR text and relies on external `clang` | **15 modular pure-Aether compiler modules** (`11,068` LOC) + **3 pure-Aether stdlib modules** (`744` LOC) + **`tools/flywheel.ae`** (`95` LOC) = **`11,907` LOC**, **ZERO Rust, ZERO C/MSVC/Clang/LLVM, ZERO external linker** |
| **Zero-External-Compiler Native Backend** | None. Prints LLVM IR text and shells out to `system("clang -O3 ...")`; fails outright when `clang` is missing (including stock Windows) | **Register-allocating Intel SDM x86_64+SSE2 encoder & codegen** (7 GPRs `RBX/RSI/RDI/R12..R15` + 10 XMMs `XMM6..XMM15`, 0-cycle `movapd`, RIP-relative `.rdata` f64 pool, lazy XMM saves, inline `sqrtsd`, direct-flag branches, O(1) `become` TCO) emitting standalone **Windows PE32+ `.exe`**, **Linux ELF64**, and **in-process Native `VirtualAlloc` JIT** in **`22.26 ms`** |
| **Self-Hosting Proof** | `Stage-1 == Stage-2` compares **LLVM IR `.ll` text** (still relies on external `clang` + `gzip` to produce native binaries) | **True full-compiler native PE64 machine-code fixed point**: all 15 compiler modules compile themselves directly into a `572,928`-byte native PE64 binary in **`204 ms`** (`4.23×` faster than `v1.0.0`) with `SHA-256(Stage-2) == SHA-256(Stage-3) == A4C6D7D7F8CD7DCF2CEC75AB4DB22A0C8169D7D233977A572BB74DA3EBD670C0` (**zero `clang`/MSVC/Rust/linker**) |
| **Static Verifier Domain** | Octagon DBM hard-capped at `OCT_MAX_V = 24` variables; drops loop-mutated variables via `oct_invalidate_loop_mutated`; no congruence domain; no refinement types; no counterexamples | **Dynamic arbitrary-$N$ $2N \times 2N$ Octagon DBM $\times$ Granger Congruence ($a\mathbb{Z}+b$)** reduced product written in pure Aether (`compiler/verify.ae`), Kleene widening, first-class **Refinement Types** (`type Percent = { p: i64 \| 0 <= p && p <= 100 }`), `requires`/`ensures`/`invariant`, **Concrete Counterexample Synthesis** (`= counterexample: p = 150`), `--json` certificates |
| **Algebraic Effects** | Static capability-annotation lint only (`with pure` / `fs.Read`); **no `effect` / `perform` / `handle` / `resume` runtime semantics** | **True executable algebraic effects** (`effect` / `perform` / `handle` / `resume`) compiled to native x86_64 evidence-stack calls: allocation-free tail-resumptive handlers + RAII-safe abortive landing pads + static `E0401`/`E0402` effect-row & `with pure` checking |
| **Memory Model & Borrow Checker** | Heap-allocates (`malloc`) every user `struct` and `enum`; no `&T` / `&mut T` borrow checker; `str.concat` permanently leaks | **Unboxed stack structs, enums, tuples, arrays**; **NLL Affine Ownership & Borrow Checker** (`E0301` use-after-move, `E0302` immutability, `E0303` XOR mutability, `E0304` mutate-while-borrowed, `E0305` dangling ref return, `E0306` data race); **deterministic LIFO RAII drops verified at 0 leaked allocations** across JIT, PE64, Effect Aborts, Stdlib, and 20-thread Concurrency |
| **Multi-Core Concurrency** | Single-threaded only (`1.00×` ceiling) | Pure x86_64 Win32 native threads (`CreateThread`/`WaitForSingleObject`), `Chan[T]` (`CRITICAL_SECTION`+`CONDITION_VARIABLE`), and **`parallel_for`** (`GetSystemInfo` worker pool) with static data-race checking (`E0306`) — measured **`6.47×` speedup** (`121.67 ms` on 20 threads — **`2.73×` faster than single-core Rust `-O`** and **`2.75×` faster than MSVC C `/O2`**!) |
| **WebAssembly Backend** | Emits Wasm32 via LLVM / `wasm-ld` toolchain | **Pure-Aether direct zero-dep WebAssembly 1.0 binary emitter** (`site/aether_site.wasm`, `7,294` bytes, **`5 ms`**, zero `wasm-ld`) + **built-in Wasm32 Spec VM** (`aether wasm-run`), verified by Node.js v24 V8 `WebAssembly.validate == true` and live Chromium rendering |
| **Developer Experience (DX / AX)** | CLI build only; no LSP, no REPL, no formatter, no inline unit test runner | All written in pure Aether: **JSON-RPC 2.0 LSP** (`compiler/lsp.ae` with Octagon$\times$Congruence hover, diagnostics+counterexamples, documentSymbol), **Native x86_64 JIT REPL** (`aether repl`), **canonical formatter** (`compiler/fmt.ae`), inline `test "..."` runner (`aether test`), `--x64` inspector |
| **Soundness & Anti-Cheat Audit** | 14/14 checks | **25/25 checks passing** ([`tests/audit_25.ps1`](../tests/audit_25.ps1)) running 100% on pure-Aether `bin/aether.exe` (zero Rust/Cargo/C/MSVC/Clang): Kampfer mutations, PE64 == JIT parity, ELF64 headers, Octagon/Congruence/Refinement counterexamples, NLL borrow errors, algebraic effects, 0-byte leak checks, strict RFC 8259 JSON (9/9 invalid rejected), V8 Wasm32 validation, 20-thread concurrency, LSP hover, and full 15-module Stage-2 == Stage-3 native PE64 fixed point |

---

## Concrete Proofs Aether Discharges That Ichor Cannot

1. **Unbounded Odd Divisor (`2*k + 1 != 0`)**:
   - In an Octagon-only domain (like Ichor's), if `k` is unbounded (`k ∈ [-∞, +∞]`), `2*k + 1` is also `[-∞, +∞]`, so division by `2*k + 1` cannot be proven safe.
   - In Aether's pure-Aether reduced product (`Octagon × Congruence`), `2*k + 1 ∈ 2Z + 1`, strictly excluding `0 ∈ 2Z + 0`. Aether elides the division-by-zero check (`div0_elided`) and shows `[-∞, +∞] ∩ 2Z+1` on LSP hover.
2. **Exact Even Division (`(2*k) / 2`)**:
   - Granger Congruence tracks `2*k ∈ 2Z + 0`, proving exact divisibility statically.
3. **First-Class Refinement Types with Concrete Counterexamples**:
   - `type Percent = { p: i64 | 0 <= p && p <= 100 }` rejects `Percent(150)` at compile time (`V0002`) with `= counterexample: p = 150`.
4. **Loop Invariants with Kleene Widening**:
   - Preserves tight lower/upper loop invariants instead of blindly wiping all loop-mutated variables.
5. **Memory Safety, Data-Race Prevention & Zero Leaks**:
   - Statically rejects `E0301`–`E0306`, and dynamically proves `[LEAK AUDIT PASS] 0 leaked allocations` via atomic `lock xadd` tracking in `compiler/x64_rt.ae` across abortive effect unwinds, pure-Aether stdlib (`Map`/`BinaryHeap`/`json`/`sha256`/`base64`/`crc32c`), and 20-thread concurrency.

---

## Empirical Performance Summary (`bench/results.json`)

Measured on `Intel Core i5-14600K` (14C/20T, Windows x86_64), 1 warmup + 5 interleaved rounds, median, **6/6 bit-exact checksum parity**, **100% pure-Aether `bin/aether.exe` (ZERO C/LLVM/MSVC/Rust)**:

- **Compile Speed**: **`22.26 ms`** (`13.8×` faster than Rust `307.50 ms`, `64.7×` faster than Go `1,440.53 ms`, `73.5×` faster than MSVC C `1,635.85 ms`).
- **Pure-Aether Direct x86_64+SSE2 Scalar**: **`0.85×` MSVC C `/O2` / `0.93×` Go 1.26 geomean** across all 6 kernels (`1.61×` faster than Go on `nbody` `88.07 ms`, `0.92×` C / `0.90×` Rust / `0.94×` Go on `mandelbrot` `366.38 ms`, `1.00×` C / `1.01×` Go on `tail_lcg` `47.71 ms`, `0.87×` Rust on 50M `sieve` `284.13 ms`) — with **zero external compiler backend**.
- **Pure-Aether Native Win32 20-Thread `parallel_for` (`2000×2000` Mandelbrot)**: **`48.30 ms`** (**`6.96×` faster than single-core MSVC C `/O2`**, **`6.81×` faster than Rust `-O`**, **`7.10×` faster than Go 1.26**, bit-exact checksum `188259895`).
