# Aether Language Specification (`v1.4.1`)

Every capability listed below is implemented in **100% pure Aether** ([`compiler/*.ae`](../compiler/) + [`std/*.ae`](../std/) + [`tools/flywheel.ae`](../tools/flywheel.ae), `16,973` LOC across 25 core files + `1,149` LOC production app [`apps/aetherscope/`](../apps/aetherscope/), zero Rust/C/MSVC/Clang/LLVM) and verified end-to-end by [`tests/audit_25.ps1`](../tests/audit_25.ps1) (**45/45 PASS**), [`apps/aetherscope/main.ae`](../apps/aetherscope/main.ae), [`examples/v14_omni.ae`](../examples/v14_omni.ae), [`examples/v13_showcase.ae`](../examples/v13_showcase.ae), [`examples/tour.ae`](../examples/tour.ae), [`examples/verify_showcase.ae`](../examples/verify_showcase.ae), [`examples/concurrency.ae`](../examples/concurrency.ae), [`tests/stdlib_diff.ae`](../tests/stdlib_diff.ae), and [`site/app.ae`](../site/app.ae).

## 1. Full-Spectrum Unified Architecture (12 Core Guarantees)

1. **100% Pure-Aether Direct x86_64 + 256-Bit AVX2/FMA3 (`f64x4` + `i64x4`) Native Backend.** Compiles Aether directly through a register-allocating x86_64 + SSE2 + 3-byte VEX AVX2/FMA3 backend (`f64x4` + integer `i64x4` SIMD, 4-wide AVX2 auto-vectorization, 8× algebraic affine recurrence unrolling, pure-scalar leaf auto-inlining, hardware `ror32`/`mov32`/`bswap32` (`mem.load32_be`), branchless `cmov`, basic-block bounds-check CSE, loop inversion, out-of-line cold traps, O(1) `become` TCO) into standalone **Windows PE32+ `.exe`**, **Linux ELF64**, and an **in-process Native x86_64 JIT** — **zero Rust, zero C, zero `clang`, zero `MSVC`, zero LLVM, zero external linker**.
2. **True Monomorphized Generics, Compile-Time Reflection & Explicit Struct Layouts (`compiler/mono.ae`).** Specializes generic functions (`fn max_of[T](a: T, b: T) -> T`) on explicit `max_of[f64](...)` or arg-inferred calls via AST deep-cloning with concrete type substitution; resolves `@sizeof(T)`, `@alignof(T)`, `@fields(T)`, `@type_name(T)` after substitution; supports `@repr(C)`, `@packed`, and `@align(N)` struct layout annotations.
3. **True Native x86_64 Multi-Shot Delimited Continuations + Effect Polymorphism (`with E`) + Effect-Unified LIFO `defer`.**
   - Tail-resumptive handlers run allocation-free on the OS stack; abortive handlers unwind deterministically executing BOTH local RAII destructors AND `defer` blocks in strict LIFO order;
   - Multi-shot (`Choice.flip() => resume(true) + resume(false)`) and non-tail (`Yield.emit(x) => x + resume(0)`) handlers automatically run on 64 KiB heap-allocated delimited fiber stacks with `Cont` snapshots freed deterministically on handler return (**0 leaked allocations**, arbitrary nesting!);
   - Effect polymorphism (`fn apply[E](f: fn(i64) -> i64, x: i64) -> i64 with E`) propagates closure effects cleanly to callers while `with pure` callees statically reject effectful closures (`E0402`).
4. **Zero-Cost Ghost `lemma` Verification + Tamper-Evident Proof Certificates (`aether verify --cert`).**
   - `lemma name(...) requires ... ensures ... { ... }` is verified statically by `Octagon × Congruence` (false lemmas fail with `V0003` + concrete counterexample), injects its instantiated `ensures` facts into caller proof states on call, and is **erased to 0 bytes of runtime machine code**;
   - `aether verify <file.ae> --cert` exports `aether-proof-cert-v1` binding each verified function/lemma's canonical AST SHA-256 to proved obligations with an overall `certificate_sha256`.
5. **Content-Addressed Canonical AST SHA-256 (`aether hash`, `compiler/hash.ae`).** Computes NIST FIPS 180-4 SHA-256 over canonical AST structure (invariant to whitespace, comments, and formatting; sensitive to any semantic AST edit) plus a `module_merkle_sha256` digest.
6. **Rust-Grade `?` Early-Return Operator + NLL Borrow Checking + Unboxed Value Semantics.** `expr?` unwraps the first enum variant (`Ok`/`Some`) or early-returns the error variant via `DATA_RET_AGG` while running LIFO RAII + `defer` drops (**0 leaks**). NLL borrow checker statically enforces `E0301`–`E0306`.
7. **Purity-Fused Compile-Time Staging (`stage`, `stage assert`, Pure `const`).** [`compiler/stage.ae`](../compiler/stage.ae) folds pure `const`, `stage { ... }`, and concrete `stage assert` (`E0601`/`E0602`) BEFORE verification so exact computed constants feed `Octagon × Congruence`; symbolic `stage assert` is proved universally (`V0005`).
8. **Reduced-Product Inter-Procedural Static Verifier (`Octagon DBM × Granger Congruence`).** Dynamic arbitrary-$N$ $2N \times 2N$ Octagon DBM + Granger Congruence ($a\mathbb{Z}+b$), inter-procedural `ensures` summaries, Octagon-proven bounded exhaustive `match` (`E0501`), first-class Refinement Types (`V0002`), and concrete counterexamples.
9. **Capability-Typed Native Multi-DLL FFI (`extern "<dll>"`) + Zero-C FS (`std/fs.ae`), TCP (`std/net.ae`) & Keep-Alive HTTP/1.1 (`std/http.ae`).** Emits multi-DLL PE32+ Import Tables directly (and resolves live in JIT via `LoadLibraryA`/`GetProcAddress`) while enforcing `with pure` (`E0402`) and algebraic effect boundaries (`E0401`). [`std/fs.ae`](../std/fs.ae), [`std/net.ae`](../std/net.ae) (`TCP_NODELAY`, `SO_RCVTIMEO`, `shutdown`), and [`std/http.ae`](../std/http.ae) deliver a complete zero-C, zero-leak filesystem + persistent HTTP/1.1 Keep-Alive server & client powering [`apps/aetherscope/`](../apps/aetherscope/).
10. **Native Win32 Multi-Core Concurrency + `Chan.close()` + Bidirectional `select`.** OS threads (`spawn`/`join`), `Chan[T]` (`send`/`recv`/`try_send`/`try_recv`/`close`/`is_closed`), bidirectional **`select { v = ch.recv() => ..., ch.send(val) => ..., timeout(ms) => ..., default => ... }`**, and 20-thread × 4-wide AVX2 `parallel_for` (`15.30 ms` Flywheel / `21.57 ms` `results.json`).
11. **Direct Zero-Dependency Wasm32 Binary Backend (`--backend=wasm32`) + Built-in Spec VM (`aether wasm-run`).** Emits compact WebAssembly 1.0 binaries verified by both built-in Spec VM and Node.js V8.
12. **True Full-Compiler Self-Hosting Fixed Point (`Stage-2 == Stage-3`).** All 18 compiler modules compile themselves into a `911,360`-byte (`890 KB`) native PE64 executable in **`174 ms`** with bit-for-bit identical SHA-256 (`B19E35F7CFA0D6104331CC5331D3947003EB1A0D0E3AEEC113B60D0175AEDA05`).

## 2. Language Surface Quick Reference

| Feature | Syntax |
|---|---|
| Bindings & Pure Consts | `let x = 1` / `var x: i64 = 0` / `const FACT10: i64 = fact(10)` / `static mut g: i64 = 0` |
| Primitives & 256-Bit SIMD | `i8..i64, u8..u64, usize, f32, f64, f64x4, i64x4, bool, char, str, String, Ptr`; explicit `as T` |
| Generics, Reflection & Layouts | `fn max_of[T](a: T, b: T) -> T` · `@sizeof(T)` `@alignof(T)` `@fields(T)` `@type_name(T)` · `@repr(C)` `@packed` `@align(64)` |
| Error Propagation (`?`) | `let v = parse_positive(x)?` (runs LIFO RAII + `defer` on early return) |
| Compile-Time Staging | `stage { ... }` · `stage expr` · `stage assert cond` (concrete + symbolic Octagon!) |
| Ghost Lemmas & Contracts | `lemma p(x: i64) requires ... ensures ... { ... }` · `type Tri = { x: i64 \| 0 <= x && x <= 2 }` · `invariant ...` |
| Multi-Shot Effects & `defer` | `effect Choice { fn flip() -> bool }` · `perform` · `handle ... with { Choice.flip() => resume(true) + resume(false) }` · `fn apply[E](...) with E` · `defer { ... }` |
| Capability-Typed FFI | `extern "ws2_32.dll" { fn socket(...) -> i64 with net }` · `extern "dll" fn f() -> i64 with pure` |
| Concurrency & Bidirectional `select` | `spawn { ... }`, `h.join()`, `Chan.new(cap)`, `ch.close()`, `ch.is_closed()`, `select { v = ch.recv() => ..., ch.send(x) => ..., timeout(ms) => ..., default => ... }`, `parallel_for` |
| Inline Tests | `test "name" { assert ... }` (`aether test`) |

## 3. CLI Toolchain (`bin/aether.exe`)

```text
aether build <file.ae> [-o out] [--backend=x64|wasm32|elf64] [--check-leaks] [--profile]
aether run <file.ae> [--jit | --backend=x64] [--check-leaks]
aether test <file.ae> [--jit] [--check-leaks]
aether check <file.ae>
aether verify <file.ae> [--json | --cert]
aether hash <file.ae>
aether fmt <file.ae> [--write]
aether inspect <file.ae> [--x64]
aether repl
aether wasm-run <file.wasm> [fn_name] [args...]
aether lsp
aether --version
```
