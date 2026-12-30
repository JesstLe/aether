# Aether 1.0 Language Specification

Every capability listed below is implemented, machine-verified, and tested end-to-end by [`tests/audit_25.ps1`](../tests/audit_25.ps1) (**25/25 PASS**), [`examples/tour.ae`](../examples/tour.ae), [`examples/verify_showcase.ae`](../examples/verify_showcase.ae), [`examples/concurrency.ae`](../examples/concurrency.ae), and [`selfhost/aetherc.ae`](../selfhost/aetherc.ae).

## 1. Architecture & Eight Core Guarantees

1. **Zero-Dependency Direct Native x86_64 Machine Code Backend (`--backend=x64` / `--backend=elf64` / `--jit`).** Compiles Aether through a full optimizing SSA IR (constant folding, strength reduction, GVN/CSE, DCE) directly to standalone **Windows PE32+ `.exe`** (importing only `kernel32.dll`), **Linux ELF64** (direct syscalls), and an **in-process Native x86_64 JIT** (`VirtualAlloc`) — requiring **zero `clang`, zero `MSVC`, zero `gcc`, and zero external linker**.
2. **Direct Zero-Dependency Wasm32 Binary Backend (`--backend=wasm32`) + Built-in Spec VM (`aether wasm-run`).** Emits compact WebAssembly 1.0 binaries validated by both our built-in Wasm32 VM and real V8 (`WebAssembly.validate`).
3. **Optimizing Native AOT Backend (`--backend=aot`) + Opaque-Pointer LLVM IR (`--emit-llvm`).** Emits zero-UB, unboxed-stack C23 with native OS multi-threading, hardware SSE4.2 CRC-32C (plus `--portable` scalar fallback), SwissTable HashMap, 8-ary Floyd BinaryHeap, 11-bit LSD Radix Sort, FIPS 180-4 SHA-256, RFC 4648 Base64, and strict RFC 8259 JSON.
4. **TRUE Executable Algebraic Effects (`effect`, `perform`, `handle`, `resume`).** Compiled via **Typed Evidence-Passing Transformation**:
   - Tail-resumptive handlers (`State`, `Yield`, `Reader`, `Counter`) execute directly without heap allocation or stack switching;
   - Abortive handlers (`Fail`) unwind deterministically while executing every local RAII drop (**0 leaked allocations**);
   - Unhandled effects (`E0401`) and impure calls inside `with pure` (`E0402`) are statically rejected at compile time.
5. **Reduced-Product Static Verifier (`Octagon DBM × Granger Congruence` + Counterexamples).**
   - Arbitrary-size dynamic $2N \times 2N$ Integer Octagon DBM using overflow-free `i128` Floyd-Warshall strong closure & integer tightening;
   - Granger Congruence domain ($a\mathbb{Z}+b$) mutually tightened with Octagon (statically proves `2 * k + 1 != 0` even when sign of `k` is unknown, and proves exact division `x / 2` under `(x & 1) == 0`);
   - Kleene fixpoint loop analysis with Widening ($\nabla$) and Narrowing ($\Delta$), plus `invariant` checking;
   - First-class **Refinement Types** (`type Positive = { x: i64 | x > 0 }`, `type Percent = { p: i64 | 0 <= p && p <= 100 }`), `requires`, `ensures`, and **automatic concrete counterexample synthesis** when an obligation fails;
   - Eliminates bounds checks (`bounds_elided`), division-by-zero traps (`div0_elided`), integer overflows (`overflow_elided`), and exact divisions (`exact_div_elided`), exporting machine-checkable proof certificates (`aether verify --json`).
6. **Zero-GC Value Semantics + NLL Affine Ownership & Borrow Checker (`&T`, `&mut T`).**
   - Stack-allocated unboxed `struct`, `enum`, tuples `(A, B)`, fixed arrays `[T; N]`, and zero-copy slices `&[T]`;
   - Non-lexical lifetime (NLL) borrow checker enforcing use-after-move (`E0301`), immutability (`E0302`), XOR mutability (`E0303`), no mutation while borrowed (`E0304`), no dangling local references (`E0305`), and data-race-free `Send` concurrency (`E0306`);
   - Deterministic LIFO RAII drops verified to **0 leaked allocations** via `--check-leaks`.
7. **Structured Multi-Core Concurrency.** Native OS `spawn { ... }` / `handle.join()`, typed thread-safe `Chan[T]` (`send`/`recv`), and data-race-checked `parallel_for i in lo..hi { ... }` scaling across all hardware CPU cores.
8. **True Zero-External-Compiler Self-Hosting (`Stage-2.exe == Stage-3.exe`).** [`selfhost/aetherc.ae`](../selfhost/aetherc.ae) compiles itself directly to standalone native x86_64 PE32+ `.exe` machine code with bit-for-bit identical SHA-256 checksums across stages.

## 2. Language Surface Quick Reference

| Feature | Syntax |
|---|---|
| Bindings & Globals | `let x = 1` (immutable) / `var x: i64 = 0` (mutable) / `const PI: f64 = ...` / `static mut g: i64 = 0` |
| Primitives & Casts | `i8, i16, i32, i64, u8, u16, u32, u64, usize, f32, f64, bool, char, str, String, Ptr`; explicit `as T` |
| Refinement Types | `type Positive = { x: i64 \| x > 0 }` · `type Percent = { p: i64 \| 0 <= p && p <= 100 }` |
| Algebraic Effects | `effect State { fn get() -> i64; fn put(v: i64) }` · `perform State.get()` · `handle { ... } with { State.get() => resume(s) }` |
| Traits & Generics | `trait Area { fn area(&self) -> f64 }` · `impl Area for Shape { ... }` · `fn f[T: Ord](a: T, b: T) -> T` |
| Unboxed Aggregates | `struct Vec2 { x: i64, y: i64 }` · `enum Shape { Point, Circle(f64), Rect { w: f64, h: f64 } }` · `(A, B)` · `[T; N]` · `&[T]` |
| Deep Pattern Matching | `match x { 0 => ..., 1..=9 if x % 2 == 0 => ..., 10 \| 20 => ..., Shape::Rect { w, h } => ..., _ => ... }` |
| Ownership & Borrowing | `&x`, `&mut x`, `*r`, `take x` (explicit move) |
| Ergonomics & Control | `x \|> f \|> g`, `expr?`, `f"val = {x}"`, `become tail_fn(...)`, `if`, `while ... invariant ...`, `for i in 0..n`, `loop` |
| Concurrency | `spawn { ... }`, `h.join()`, `Chan.new(cap)`, `ch.send(v)`, `ch.recv()`, `parallel_for i in 0..n { ... }` |
| Inline Tests | `test "name" { assert ... }` (`aether test`) |

## 3. CLI Toolchain (`aether`)

```text
aether build <file.ae> [-o out] [--backend=x64|aot|wasm32|elf64] [--check-leaks] [--portable]
aether run <file.ae> [--jit | --backend=x64|aot] [--check-leaks]
aether test <file.ae> [--jit | --aot] [--check-leaks]
aether check <file.ae>
aether verify <file.ae> [--json]
aether fmt <file.ae> [--write]
aether inspect <file.ae> [--ssa | --llvm | --c | --x64]
aether repl
aether wasm-run <file.wasm> [fn_name] [args...]
aether lsp
aether --version
```
