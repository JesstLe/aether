# Aether 1.0 Language Specification (`v1.3.0`)

Every capability listed below is implemented in **100% pure Aether** ([`compiler/*.ae`](../compiler/) + [`std/*.ae`](../std/) + [`tools/flywheel.ae`](../tools/flywheel.ae), `13,917` LOC across 21 files, zero Rust/C/MSVC/Clang/LLVM) and verified end-to-end by [`tests/audit_25.ps1`](../tests/audit_25.ps1) (**32/32 PASS**), [`examples/v13_showcase.ae`](../examples/v13_showcase.ae), [`examples/tour.ae`](../examples/tour.ae), [`examples/verify_showcase.ae`](../examples/verify_showcase.ae), [`examples/concurrency.ae`](../examples/concurrency.ae), [`tests/stdlib_diff.ae`](../tests/stdlib_diff.ae), and [`site/app.ae`](../site/app.ae).

## 1. Unified Proof-Staged Effect & Vector Architecture (10 Core Guarantees)

1. **100% Pure-Aether Direct x86_64 + 256-Bit AVX2/FMA3 Native Backend (`--backend=x64` / `--backend=elf64` / `--jit`).** Compiles Aether directly through a register-allocating x86_64 + SSE2 + 3-byte VEX AVX2/FMA3 backend (`f64x4` SIMD, 4-wide AVX2 auto-vectorization, 8× algebraic affine recurrence unrolling, branchless `cmov`, loop inversion, out-of-line cold bounds traps, O(1) `become` TCO) into standalone **Windows PE32+ `.exe`**, **Linux ELF64**, and an **in-process Native x86_64 JIT** — **zero Rust, zero C, zero `clang`, zero `MSVC`, zero LLVM, zero external linker**.
2. **Capability-Typed Native Multi-DLL FFI (`extern "<dll>"`) + Zero-C TCP Networking (`std/net.ae`).** Emits arbitrary multi-DLL PE32+ Import Address Tables directly from Aether source (and resolves live in Native JIT via `LoadLibraryA`/`GetProcAddress`) with **zero `.lib` files and zero C glue**, while enforcing `with pure` (`E0402`) and algebraic effect capability boundaries (`E0401`). [`std/net.ae`](../std/net.ae) implements real TCP sockets purely in Aether over `extern "ws2_32.dll"` with **0 leaked allocations**.
3. **Purity-Fused Compile-Time Staging (`stage`, `stage assert`, Pure `const`).** [`compiler/stage.ae`](../compiler/stage.ae) evaluates pure `const` initializers, `stage { ... }` blocks, and concrete `stage assert` (`E0601`/`E0602`) at compile time **before verification**, feeding exact constants directly into `Octagon×Congruence`; symbolic `stage assert` is proved universally by `Octagon×Congruence` (`V0005`, zero runtime instructions).
4. **Reduced-Product Inter-Procedural Static Verifier (`Octagon DBM × Granger Congruence` + Counterexamples).**
   - Dynamic arbitrary-$N$ $2N \times 2N$ Octagon DBM + Granger Congruence ($a\mathbb{Z}+b$), Kleene widening, block projection, incremental strong closure, and `isqrt` bounds;
   - **Inter-Procedural `ensures` Contract Summaries**: callee verified postconditions automatically instantiate into callers' `Octagon×Congruence` domain;
   - **Octagon-Proven Bounded Exhaustive `match`**: bounded `i64` domains (e.g. Refinement Types) are statically proved exhaustive without dummy `_` wildcards (`E0501` with exact missing value counterexample otherwise);
   - First-class Refinement Types, `requires` (`V0001`), `ensures` (`V0003`), `invariant` (`V0004`), symbolic `stage assert` (`V0005`), proof elision (`bounds_elided`, `div0_elided`), and `--json` proof certificates.
5. **Executable Algebraic Effects + Effect-Unified LIFO `defer`.** Tail-resumptive handlers run allocation-free over a native x86_64 evidence stack; abortive handlers unwind deterministically while executing BOTH local RAII destructors AND **`defer` blocks in strict LIFO order** (**0 leaked allocations** across normal exit, early `return`, `break`/`continue`, and abortive effects!).
6. **Zero-GC Value Semantics + NLL Affine Ownership & Borrow Checker (`&T`, `&mut T`).** Stack-allocated unboxed `struct`, `enum`, `f64x4`, tuples, fixed arrays, and slices; NLL borrow checker (`E0301`–`E0306`); deterministic LIFO RAII verified to **0 leaked allocations** (`--check-leaks`).
7. **Native Win32 Multi-Core Concurrency + Zero-GC `select`.** First-class OS threads (`spawn`/`join`), thread-safe `Chan[T]` (`send`/`recv`/`try_recv`/`try_send`), multi-channel **`select { v = ch.recv() => ..., timeout(ms) => ..., default => ... }`**, and 20-thread × 4-wide AVX2 `parallel_for` (`17.20 ms`, `19.4×` faster than single-core C).
8. **Direct Zero-Dependency Wasm32 Binary Backend (`--backend=wasm32`) + Built-in Spec VM (`aether wasm-run`).** Emits compact WebAssembly 1.0 binaries (`site/aether_site.wasm`, `7,294` bytes in `3 ms`) verified by both built-in Spec VM and Node.js V8.
9. **100% Pure-Aether Standard Library (`std/runtime.ae`, `std/net.ae`, `std/ui.ae`, `std/math.ae`).** Open-addressed `Map`, 8-ary `BinaryHeap`, Quicksort, strict RFC 8259 JSON, NIST FIPS 180-4 SHA-256, Base64, CRC-32C, native TCP sockets, and declarative Wasm32 UI — **0 leaked allocations**.
10. **True Full-Compiler Self-Hosting Fixed Point (`Stage-2 == Stage-3`).** All 16 compiler modules compile themselves into a `755,712`-byte (`738 KB`) native PE64 executable in **`144 ms`** with bit-for-bit identical SHA-256 (`B564675B38EA82EB8404E48BC7E19CF528758D1CDBDBCAC4FEA468DFEA183D93`).

## 2. Language Surface Quick Reference

| Feature | Syntax |
|---|---|
| Bindings & Pure Consts | `let x = 1` / `var x: i64 = 0` / `const FACT10: i64 = fact(10)` / `static mut g: i64 = 0` |
| Primitives & Hardware SIMD | `i8..i64, u8..u64, usize, f32, f64, f64x4, bool, char, str, String, Ptr`; explicit `as T` |
| Compile-Time Staging | `stage { ... }` · `stage expr` · `stage assert cond` (concrete + symbolic Octagon!) |
| Capability-Typed FFI | `extern "ws2_32.dll" { fn socket(...) -> i64 with net }` · `extern "dll" fn f() -> i64 with pure` |
| Refinement & Contracts | `type Tri = { x: i64 \| 0 <= x && x <= 2 }` · `requires ...` · `ensures ...` · `invariant ...` |
| Algebraic Effects & `defer` | `effect Fail { op abort(c: i64) -> i64 }` · `perform` · `handle ... with ...` · `resume` · `defer { ... }` |
| Traits & Generics | `trait Area { fn area(&self) -> f64 }` · `impl Area for Shape { ... }` · `fn f[T: Ord](a: T, b: T) -> T` |
| Deep Exhaustive `match` | `match t { 0 => ..., 1 => ..., 2 => ... }` (Octagon-proved!) · `Red \| Green => ...` · `if guard` |
| Concurrency & `select` | `spawn { ... }`, `h.join()`, `Chan.new(cap)`, `select { v = ch.recv() => ..., timeout(ms) => ..., default => ... }`, `parallel_for` |
| Inline Tests | `test "name" { assert ... }` (`aether test`) |

## 3. CLI Toolchain (`bin/aether.exe`)

```text
aether build <file.ae> [-o out] [--backend=x64|wasm32|elf64] [--check-leaks] [--profile]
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