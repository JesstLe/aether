# Aether Verified Engineering Backlog (Seeded from Forensic Audit `9fd123f0`)

Every item below was verified via source inspection or isolated PoC reproduction against `v1.4.1` (`d8b27de`) and the in-flight `v2.0.0` MIR/SSA WIP. Neon draws from this backlog when proposing flywheel RFCs; Astra tracks closure across generations.

---

## P0 — Crashes, Heap Corruption & Soundness Holes (Must Close First)

- [x] **P0-1 (WIP Regression — Resolved in `v2.0.0`, `81a6dce`)**: Fix AST stride/offset misuse in `cg_measure_ast_frame` (`compiler/x64_gen.ae`) and `mir_b_lower_expr` (`compiler/mir.ae`) for `NK_STRUCT_LIT`/`NK_ENUM_LIT` (3-stride) and `NK_HANDLE`/`NK_SELECT` (`g_nd`/`g_ne`) causing `exit=102` crashes on `v14_omni.ae`, `tour.ae`, and `--no-spec` benchmarks.
- [ ] **P0-2 (WIP Stack / SSA / MIR)**:
  - Probe final `[rsp]` guard page in dynamic frame prologues (`x64_gen.ae`, `mir_x64.ae`) and assert `g_cg_next_slot <= g_cg_tbase`;
  - Invalidate `MO_VEC_DATA`/`MO_VEC_LEN`/`MO_BOUNDS_CHK` across `MO_CALL`/`MO_STORE64` in `ssa.ae` GVN/LICM, and restrict LICM to guaranteed-executed blocks;
  - Restrict fused cmp+branch in `mir_x64.ae` to `use_count == 1`, add div0 trap, and fix 16B stack alignment on leaf bounds traps.
- [ ] **P0-3 (Verifier Unsound Elision → `#DE` Crash)**: Fix `compiler/verify.ae` (`&` mask must be $2^k-1$; `for invariant` must check before assuming; `while` with `break` must not assert `¬cond`; signed `%` must not use Euclidean congruence; 64-bit wraparound & `&mut`/container aliasing; `lemma` `assert` explosion) — or conservatively disable `PF_DIV0_ELIDED`/`PF_BOUNDS_ELIDED` until 64-bit non-overflow is proved.
- [ ] **P0-4 (Heap Corruption `0xC0000374` in Multi-Shot Effects)**: Prevent double-free of heap-owned locals (`Vec`/`Bytes`/owned `str`) across multi-shot `resume` (static prohibition or deep clone/RC), save 128-bit `XMM6..15`, add `VirtualAlloc` guard pages, and move `DATA_FIBER_CTX`/`DATA_EFF_STATE` to TLS.
- [ ] **P0-5 (Heap Corruption `0xC0000374` in `std/runtime.ae` JSON)**: Fix `json.get_str` returning `.rdata ""` freed by RAII `HeapFree`; fix `json.parse("[{\"a\":1},{\"b\":2}]").len()` returning `0`.
- [ ] **P0-6 (IEEE-754 `NaN` & Runtime Memory Safety)**:
  - Add `PF` (`jp`/`jnp`) check after `ucomisd` in `x64_gen.ae` & `mir_x64.ae` (`NaN == NaN`, `NaN < 1.0`, `NaN <= 1.0` must be `false`);
  - Invalidate `g_bc_*` across `&&`/`||`/`match`/`cmov`/`*p=`;
  - Fix `Bytes.zeroed(0).push` zero-capacity overflow (`x64_rt.ae`), `Chan.close` `WakeAllConditionVariable` & closed-send check, and `DATA_RET_AGG` global 64B race/overwrite.

---

## P1 — Benchmark Fairness, Security, Tooling & Generalization

- [ ] **P1-1 (Fair Benchmarks & Honest Claims)**: Equalize Track A ISA flags (`/arch:AVX2`, `-C target-cpu=native`, `GOAMD64=v3`), remove `vcvars64.bat` from MSVC compile timing, equalize `volatile`/`black_box`, publish general `--no-spec` numbers prominently, and upgrade `scope_rs.rs` to equal 24T Keep-Alive with a non-bottlenecked load driver.
- [ ] **P1-2 (Retire Kernel-Shaped AST Matchers)**: Replace `mandelbrot` / `tail_lcg` / `sieve` AST fast-paths in `x64_gen.ae` with general MIR/SSA loop, vectorization, and alias-aware optimizations validated on Astra holdout workloads.
- [ ] **P1-3 (Hardening `tools/flywheel.ae`)**: Enforce `b2.len() > 0`, clean stale artifacts, verify audit + checksums, and perform backup + atomic replace on `--promote`.
- [ ] **P1-4 (`std/http.ae`, `std/fs.ae`, `AetherScope` Security & Concurrency)**: Parse `Content-Length`, reject `Transfer-Encoding: chunked`, parse headers line-by-line; migrate `std/fs.ae` to UTF-16 `*W` + block `FILE_ATTRIBUTE_REPARSE_POINT`; add `Host` allowlist, `POST`-only `/api/rescan`, reader-writer snapshot concurrency, and streaming SHA-256.
- [ ] **P1-5 (`borrow.ae` Coverage)**: Enforce read-during-`&mut`, anonymous argument aliasing (`foo(&mut x, &mut x)`), reference copying/reborrowing, `*imm_ref = ...`, and closure/concurrency lowering.

---

## P2 — Sustainable Architecture, Formal Spec & Multi-Target Completeness

- [ ] **P2-1 (Typed AST Walkers & State Decoupling)**: Replace untyped `g_na..g_ne` ad-hoc walks with single-source typed AST accessors/walkers; eliminate `main.ae` string-scan runtime import; shrink ~150 `static mut` globals.
- [ ] **P2-2 (Complete Type System & Canonical AST Hashing)**: Check undeclared identifiers, call arity/types, return/assign/branch types in `types.ae`; eliminate `TY_REF_BASE`/`TY_MUTREF_BASE`/`TY_TPARAM_BASE` arithmetic collisions; serialize all AST node payloads in `hash.ae`.
- [ ] **P2-3 (Formal Spec, Honest Targets & Fuzzing)**: Author full formal `docs/SPEC.md`; either implement real Linux syscall runtime in `elf64.ae` or honestly scope it out; fix `wasm.ae` compound assigns & VM `f64`/byte ops; fix `lsp.ae` JSON-RPC routing; add differential fuzzing across compiler/verifier/JSON/HTTP.
