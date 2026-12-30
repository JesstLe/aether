# Aether 1.0 Language Specification (`v1.1.0`)

Every capability listed below is implemented in **100% pure Aether** ([`compiler/*.ae`](../compiler/) + [`std/*.ae`](../std/) + [`tools/flywheel.ae`](../tools/flywheel.ae), `11,907` LOC, zero Rust/C/MSVC/Clang/LLVM) and verified end-to-end by [`tests/audit_25.ps1`](../tests/audit_25.ps1) (**25/25 PASS**), [`examples/tour.ae`](../examples/tour.ae), [`examples/verify_showcase.ae`](../examples/verify_showcase.ae), [`examples/concurrency.ae`](../examples/concurrency.ae), [`tests/stdlib_diff.ae`](../tests/stdlib_diff.ae), and [`site/app.ae`](../site/app.ae).

## 1. Architecture & Eight Core Guarantees

1. **100% Pure-Aether Self-Hosted Direct Native x86_64+SSE2 Backend (`--backend=x64` / `--backend=elf64` / `--jit`).** Compiles Aether directly through a register-allocating x86_64+SSE2 code generator (`RBX/R12..R15`, `XMM6..XMM15`, direct-flag branches, inline `sqrtsd`, inline Octagon-elided indexing, O(1) `become` TCO) into standalone **Windows PE32+ `.exe`** (importing only 30 `kernel32.dll` APIs), **Linux ELF64**, and an **in-process Native x86_64 JIT** (`VirtualAlloc`) — requiring **zero Rust, zero C, zero `clang`, zero `MSVC`, zero LLVM, and zero external linker**.
2. **Direct Zero-Dependency Wasm32 Binary Backend (`--backend=wasm32`) + Built-in Spec VM (`aether wasm-run`).** Pure-Aether [`compiler/wasm.ae`](../compiler/wasm.ae) emits compact WebAssembly 1.0 binaries (`site/aether_site.wasm` in `5 ms`) validated by both our built-in Wasm32 Spec VM and real Node.js V8 (`WebAssembly.validate == true`).
3. **100% Pure-Aether Standard Library (`std/runtime.ae`, `std/ui.ae`, `std/math.ae`).** Open-addressed `Map`, 8-ary Floyd `BinaryHeap`, Quicksort (`sort.asc`/`is_sorted`), strict RFC 8259 JSON validator/parser (rejects all 9/9 invalid JSON classes), NIST FIPS 180-4 SHA-256, RFC 4648 Base64, Castagnoli CRC-32C, and declarative Wasm32 DOM/CSSOM/Canvas UI — verified to **0 leaked allocations**.
4. **TRUE Executable Algebraic Effects (`effect`, `perform`, `handle`, `resume`).** Compiled directly to x86_64 evidence-stack calls:
   - Tail-resumptive handlers (`State`, `Yield`, `Reader`, `Counter`) execute directly without heap allocation;
   - Abortive handlers (`Fail`) unwind deterministically to handler landing pads while executing every local LIFO RAII drop (**0 leaked allocations**);
   - Unhandled effects (`E0401`) and impure calls inside `with pure` (`E0402`) are statically rejected at compile time.
5. **Reduced-Product Static Verifier (`Octagon DBM × Granger Congruence` + Counterexamples).**
   - Dynamic arbitrary-$N$ $2N \times 2N$ Integer Octagon DBM with in-place growth, Floyd-Warshall strong closure & integer tightening;
   - Granger Congruence domain ($a\mathbb{Z}+b$) mutually tightened with Octagon (statically proves `2 * k + 1 != 0` for unbounded `k`, and proves exact divisibility `(2 * k) / 2`);
   - Kleene fixpoint loop analysis with widening ($\nabla$) and `invariant` checking (`V0004`);
   - First-class **Refinement Types** (`type Positive = { x: i64 | x > 0 }`, `type Percent = { p: i64 | 0 <= p && p <= 100 }`), `requires` (`V0001`), `ensures` (`V0003`), and **automatic concrete counterexample synthesis** (`= counterexample: ...`);
   - Elides bounds checks (`bounds_elided`) and division-by-zero traps (`div0_elided`), exporting proof certificates (`aether verify --json`) and LSP hover invariants.
6. **Zero-GC Value Semantics + NLL Affine Ownership & Borrow Checker (`&T`, `&mut T`).**
   - Stack-allocated unboxed `struct`, `enum`, tuples `(A, B)`, fixed arrays `[T; N]`, and zero-copy slices `&[T]`;
   - Non-lexical lifetime (NLL) borrow checker enforcing use-after-move (`E0301`), immutability (`E0302`), XOR mutability (`E0303`), no mutation while borrowed (`E0304`), no dangling local references (`E0305`), and data-race-free concurrency (`E0306`);
   - Deterministic LIFO RAII drops verified to **0 leaked allocations** via atomic `lock xadd` tracking (`--check-leaks`).
7. **Native Win32 Multi-Core Concurrency (`compiler/x64_rt.ae`).** First-class OS threads (`spawn { ... }` / `handle.join()`), thread-safe `Chan[T]` (`CRITICAL_SECTION` + `CONDITION_VARIABLE`), and `GetSystemInfo`-scaled `parallel_for i in lo..hi { ... }` (`6.47×` speedup on 20 threads, zero C/OpenMP).
8. **True Full-Compiler Self-Hosting Fixed Point (`Stage-2 == Stage-3`).** All 15 modules of [`compiler/main.ae`](../compiler/main.ae) compile themselves into a `572,928`-byte native PE64 executable in **`204 ms`** (`4.23×` faster than `v1.0.0`) with bit-for-bit identical SHA-256 checksums (`A4C6D7D7F8CD7DCF2CEC75AB4DB22A0C8169D7D233977A572BB74DA3EBD670C0`).

## 2. Language Surface Quick Reference

| Feature | Syntax |
|---|---|
| Bindings & Globals | `let x = 1` (immutable) / `var x: i64 = 0` (mutable) / `const PI: f64 = ...` / `static mut g: i64 = 0` |
| Primitives & Casts | `i8, i16, i32, i64, u8, u16, u32, u64, usize, f32, f64, bool, char, str, String, Ptr`; explicit `as T` |
| Refinement Types | `type Positive = { x: i64 \| x > 0 }` · `type Percent = { p: i64 \| 0 <= p && p <= 100 }` |
| Algebraic Effects | `effect State { op get() -> i64; op put(v: i64) -> () }` · `perform State.get()` · `handle { ... } with { State.get() => resume(s) }` |
| Traits & Generics | `trait Area { fn area(&self) -> f64 }` · `impl Area for Shape { ... }` · `fn f[T: Ord](a: T, b: T) -> T` |
| Unboxed Aggregates | `struct Vec2 { x: i64, y: i64 }` · `enum Shape { Point, Circle(f64), Rect { w: f64, h: f64 } }` · `(A, B)` · `[T; N]` · `&[T]` |
| Deep Pattern Matching | `match x { 0 => ..., 1..=9 if x % 2 == 0 => ..., 10 \| 20 => ..., Shape::Rect { w, h } => ..., _ => ... }` |
| Ownership & Borrowing | `&x`, `&mut x`, `*r`, `take x` (explicit move) |
| Ergonomics & Control | `x \|> f \|> g`, `expr?`, `f"val = {x}"`, `become tail_fn(...)`, `if`, `while ... invariant ...`, `for i in 0..n`, `loop` |
| Concurrency | `spawn { ... }`, `h.join()`, `Chan.new(cap)`, `ch.send(v)`, `ch.recv()`, `parallel_for i in 0..n { ... }` |
| Inline Tests | `test "name" { assert ... }` (`aether test`) |

## 3. CLI Toolchain (`bin/aether.exe`)

```text
aether build <file.ae> [-o out] [--backend=x64|wasm32|elf64] [--check-leaks]
aether run <file.ae> [--jit | --backend=x64] [--check-leaks]
aether test <file.ae> [--jit] [--check-leaks]
aether check <file.ae>
aether verify <file.ae> [--json]
aether fmt <file.ae> [--write]
aether inspect <file.ae> [--x64]
aether repl
aether wasm-run <file.wasm> [fn_name] [args...]
aether lsp
aether --version
```
