# Peak-Aether 6-Axis Evaluation Rubric & Anti-Gaming Veto Rules

Canonical state transitions and verdict vocabularies live in [WORKFLOW.md](../../../../docs/flywheel/WORKFLOW.md):
- **Gate A verdicts**: `APPROVE` | `REVISE` | `REJECT` (max 2 rounds)
- **Gate B verdicts**: `APPROVE` | `CHANGES_REQUESTED` | `REJECT` (max 3 rounds)

---

## 1. Severity Levels & Gate Impact

| Severity | Meaning | Gate A Impact | Gate B Impact |
|---|---|---|---|
| **Blocker** | Soundness bug, miscompilation, memory leak, broken 3-stage fixed point, disguised benchmark specialization, weakened/cheated test, unverified provenance, or critical regression | Hard Veto (`REVISE` / `REJECT`) | Hard Veto (`CHANGES_REQUESTED` / `REJECT`) |
| **Major** | Edge-case gap, missing adversarial/holdout/differential test, missing legality proof, unverified claim, major regression on unseen workload, severe coupling debt | Hard Veto (`REVISE`) | Hard Veto (`CHANGES_REQUESTED`) |
| **Minor** | Non-critical clarity, naming, diagnostic polish, small non-regressing optimization miss | Non-blocking | Non-blocking |
| **Suggestion** | Optional idea for future generations | Non-blocking | Non-blocking |

### Hard Veto Triggers (Automatic Gate Failure)
1. **Disguised Specialization**: Any optimization lacking an explicit semantic legality proof, failing semantics-preserving perturbations (e.g., operand reorder, extra neutral statement, renamed vars, altered constants), or failing to improve Astra-selected holdout workloads while claiming general gains.
2. **Missing Differential Correctness**: Any compiler optimization submitted without passing optimization-disabled differential verification (optimized output bit-identical to unoptimized / reference output).
3. **Weakened Gates**: Any deletion, skipping, or relaxation of existing soundness, leak, or audit assertions.
4. **Incomplete or Stale Evidence**: Missing/empty/aliased Stage-2/3 binaries (`size == 0`, same file path, or mismatched SHA-256), stale or failed benchmarks, missing/nonzero/contradictory leak logs, missing Gate A holdout/adversarial coverage, or dirty/uncommitted/renamed candidate code.
5. **Broken Provenance / Drift / Closure Violations**: Mismatched `base_sha`, `candidate_sha`, `design_sha256`, `evidence_sha256`, `stage3_sha256`, or raw-vs-wrapper mismatch; unresolved inherited Blocker/Major on `APPROVE`; contradictory `verdict` vs `promotion_cleared`; duplicate JSON keys; wrong `reasoning_effort`.
6. **Overclaiming**: Unqualified "beats Rust -O3" / "Rust-grade" wording, unfair ISA/threading/timing comparisons, or hiding regressions/limitations.

---

## 2. Canonical Six-Axis Peak-Aether Scorecard (0–10 Scale)

Anchored to the canonical `v1.4.1` baseline in `docs/flywheel/STATE.json` (`composite: 5.58`):

### Axis 1 — `compiler_rigor` *(v1.4.1 baseline: 5.5)*
- **3–4**: Single-pass AST→asm, fixed frames, ad-hoc peepholes.
- **5–6**: Fast direct codegen, but incomplete CFG/SSA IR, no general RegAlloc, and kernel-shaped AST fast paths.
- **7–8**: Real CFG MIR + SSA + alias-safe general passes (SCCP/GVN/DCE/LICM/inlining) + Linear-Scan/Graph-Coloring RegAlloc + dynamic probed stack frames + zero new AST hacks.
- **9–10**: Mature multi-pass SSA optimizer with alias analysis, general loop/SIMD vectorization, zero legacy kernel matchers, clean self-hosting on IR pipeline.

### Axis 2 — `soundness_safety` *(v1.4.1 baseline: 5.5)*
- **3–4**: Syntactic best-effort checks easily bypassed; frequent miscompiles or heap corruption.
- **5–6**: Real Octagon×Congruence domain, but known unsound elisions (wraparound/masks/invariants), NaN/multi-shot heap holes, thin type & borrow coverage.
- **7–8**: Sound 64-bit-aware elisions, IEEE-754 `NaN` correctness, CFG borrow analysis covering read-during-`&mut`/aliasing/closures, safe multi-shot/RAII unwind, strong negative suite.
- **9–10**: Formally specified soundness invariants backed by differential/fuzz testing; zero known soundness holes across types, borrow, effects, verifier, and runtime.

### Axis 3 — `generalization_performance` *(v1.4.1 baseline: 6.0)*
- **3–4**: Only synthetic micro-benchmarks work or show gains.
- **5–6**: Fast compile times and tiny binaries, but wins depend on specialized kernels while general code (`AetherScope` scan, `nbody`, `quicksort`, unseen holdouts) trails LLVM `-O3`.
- **7–8**: General passes deliver measurable gains on Astra holdout workloads, perturbed kernels, and real-world apps (`AetherScope`, JSON, crypto, HTTP) under fair ISA/threading parity.
- **9–10**: Competitive with LLVM `-O2`/`-O3` across broad unseen workloads while preserving fast zero-dep compilation and low memory footprint.

### Axis 4 — `architecture_maintainability` *(v1.4.1 baseline: 5.0)*
- **3–4**: Giant single-file compiler, pervasive `static mut` tables, string-scanning hacks.
- **5–6**: Multi-file split, but 4,000+ LOC monolith backend, ~150 `static mut` globals, untyped `g_na..g_ne` manual walks, string-scan stdlib import.
- **7–8**: Clean pass boundaries, typed single-source AST accessors/walkers, AST-based imports, bounded state contexts, controlled module sizes.
- **9–10**: Clean, idiomatic, modular compiler architecture safely extensible by humans and agents without global-state fragility.

### Axis 5 — `verification_bootstrap` *(v1.4.1 baseline: 6.0)*
- **3–4**: Ad-hoc smoke tests; no fixed-point proof.
- **5–6**: 3-stage PE64 fixed point and ~45 scripted audits, but missing negative soundness/heap/HTTP/empty-file gates and non-atomic promotion.
- **7–8**: Hardened atomic 3-stage bootstrap + 100+ positive/negative/adversarial tests + 3-track zero-leak gates + optimization-disabled differential tests + automatic rollback on failure.
- **9–10**: Hundreds of deterministic unit/integration/negative tests + differential fuzzing + multi-target runtime verification with zero flaky or bypassed gates.

### Axis 6 — `claim_honesty_spec` *(v1.4.1 baseline: 5.5)*
- **3–4**: Marketing superlatives disconnected from measurements; no spec.
- **5–6**: Real measurements exist, but headlines overgeneralize specialized kernels / unequal flags, and `SPEC.md` is a brief feature list.
- **7–8**: Equalized benchmark parity, clear separation of general/holdout/vectorized tracks, transparent reporting of losses and unimplemented targets, honest scoping.
- **9–10**: Complete formal language specification (grammar, typing, borrowing, effects, verification semantics, ABI) paired with scrupulously verifiable documentation.
