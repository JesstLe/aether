---
name: aether-flywheel
description: >-
  Execute the Aether dual-agent flywheel workflow where Neon (antigravity/gemini-4-neon,
  xhigh) designs and implements each generation and Astra (codex/gpt-6.3-astra, xhigh)
  enforces schema-validated, digest-bound Gate A design review and Gate B code,
  soundness, generalization, and claim review before atomic promotion. Use whenever
  the user asks to start, resume, review, verify, or advance an Aether flywheel cycle.
---

# Aether Dual-Agent Flywheel (`Neon ↔ Astra`)

- **Canonical Spec & State Machine**: [docs/flywheel/WORKFLOW.md](../../../docs/flywheel/WORKFLOW.md)
- **Verified Engineering Backlog**: [docs/flywheel/BACKLOG.md](../../../docs/flywheel/BACKLOG.md)
- **State Ledger**: [docs/flywheel/STATE.json](../../../docs/flywheel/STATE.json)
- **Prompt Contracts**: [references/prompts.md](./references/prompts.md)
- **Evaluation Rubric**: [references/rubric.md](./references/rubric.md)
- **CLI Enforcer**: [scripts/flywheel_cycle.ps1](./scripts/flywheel_cycle.ps1)
- **Self-Test Suite**: [scripts/test_flywheel_workflow.ps1](./scripts/test_flywheel_workflow.ps1)

## Model Bindings (Strict)

1. Call `orchestrator_capabilities` once per thread before the first `delegate_task`.
2. **Neon**: `antigravity / gemini-4-neon` (`options: { "thought_level": "xhigh" }`).
3. **Astra**: ALWAYS delegate cross-provider via `delegate_task` to `codex / gpt-6.3-astra` (`options: { "reasoningEffort": "xhigh" }`, `role: "review"`, `mode: "async"`). Never silently substitute another model.
4. Every re-review MUST spawn a **new** `delegate_task` with original brief, prior findings, closure responses, and (for Gate B) both incremental and cumulative diffs.

## 7-Phase Execution Runbook (Phases 0–6)

Follow canonical transitions and verdict vocabularies in [WORKFLOW.md](../../../docs/flywheel/WORKFLOW.md):

1. **Phase 0 (Create Worktree, Status & Atomic Init)**:
   - Create the isolated worktree FIRST (`flywheel/gen-<N>-v<X.Y.Z>`) so one immutable `CHECKOUT_ROOT` stays bound from `init` through `promote`.
   - Run `flywheel_cycle.ps1 status -RepoPath <CHECKOUT_ROOT>`.
   - Run `flywheel_cycle.ps1 init -RepoPath <CHECKOUT_ROOT> -Gen <N> -Version v<X.Y.Z> -Title "<Title>"` (freezes 40-char `base_sha`, acquires `.flywheel.lock`, refuses if another `active_cycle` exists).
2. **Phase 1 (Neon Design RFC)**:
   - Author `01-design-neon.md` with exact `file:line` baselines, anti-hack legality proof, negative/perturbation/differential test plan, and `static mut` budget.
3. **Phase 2 (Gate A — Astra Design Review)**:
   - Delegate Gate A using [references/prompts.md](./references/prompts.md).
   - Persist verbatim Astra response + T3 provenance via `flywheel_cycle.ps1 record-review -RepoPath <CHECKOUT_ROOT> -CycleDir <DIR> -Gate A -RawResponsePath <RAW> -T3TaskId <ID> -T3ChildThreadId <TID> -T3ChildRunId <RID>`.
   - Verify with `flywheel_cycle.ps1 check-gate -RepoPath <CHECKOUT_ROOT> -CycleDir <DIR> -Gate A`.
   - Transitions (canonical): `APPROVE` (on any permitted round) → Phase 3; `REVISE` with `round < max_rounds` and no `OBJECTED` closure → revise RFC & fresh Gate A re-review; `REJECT`, or `REVISE` on the final permitted round (`round >= max_rounds`), or any `OBJECTED` closure → **`escalated-to-user`** (terminal until human `recover`).
4. **Phase 3 (Neon Implementation & Evidence Pack in SAME `CHECKOUT_ROOT`)**:
   - Implement approved design plus EVERY Gate A mandated adversarial test and holdout workload; commit cleanly at `candidate_sha`.
   - Run 3-stage bootstrap dry-run (producing distinct Stage-2 & Stage-3 binaries; NEVER `--promote`), `tests/audit_25.ps1`, adversarial tests, optimization-disabled differential check, all 3 leak tracks (JIT, PE64, `AetherScope`), holdouts, and fresh dual-track benchmarks; save raw logs and fill `evidence/verification-input.json`.
   - Build locked, strictly validated evidence pack:
     `flywheel_cycle.ps1 evidence -RepoPath <CHECKOUT_ROOT> -CycleDir <DIR> -VerificationJson <DIR>\evidence\verification-input.json`.
   - Complete `03-impl-report-neon.md`.
5. **Phase 4 (Gate B — Astra Adversarial Code, Soundness & Claim Review)**:
   - Delegate Gate B using [references/prompts.md](./references/prompts.md) with explicit `CHECKOUT_ROOT`, `base_sha`, `candidate_sha`, `design_sha256`, `evidence_sha256`, and `stage3_sha256`.
   - Persist via `flywheel_cycle.ps1 record-review ... -Gate B ...` and verify via `flywheel_cycle.ps1 check-gate -RepoPath <CHECKOUT_ROOT> -CycleDir <DIR> -Gate Promote -Stage3Binary <STAGE3>`.
6. **Phase 5 (Rework — ONLY on `CHANGES_REQUESTED` with `round < max_rounds` and no `OBJECTED` closure)**:
   - Fix every `Blocker` and `Major`, commit a new clean `candidate_sha`, rebuild `evidence-pack.json`, log closures in `03-impl-report-neon.md`, and run a fresh Gate B re-review.
   - `APPROVE` (on any permitted round) → Phase 6; `REJECT`, or `CHANGES_REQUESTED` on the final permitted round (`round >= max_rounds`), or any `OBJECTED` closure → **`escalated-to-user`** (terminal until human `recover`).
7. **Phase 6 (Transaction-Safe Promotion, Rollback & Human Closeout)**:
   - Run `flywheel_cycle.ps1 promote -RepoPath <CHECKOUT_ROOT> -CycleDir <DIR> -Stage3Binary <STAGE3>` (re-verifies latest Gate A + Gate B + raw-response equality + full evidence pack + clean HEAD + Stage-3 hash; backs up `bin/aether.exe`; swaps atomically; runs committed `tests/audit_25.ps1`; re-verifies target hash; restores prior binary automatically on ANY post-swap failure or exception).
   - Present Astra's clickable T3 thread link + `raw_response_sha256` + `stage3_sha256` to the User; after User authorization, run `flywheel_cycle.ps1 closeout -RepoPath <CHECKOUT_ROOT> -CycleDir <DIR> -UserApprovalNote "<...>"`, update `docs/flywheel/HISTORY.md`, merge to `main`, and push/tag only if authorized.
