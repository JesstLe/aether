# Prompt Contracts & T3 Code Delegation Payloads (`Neon ↔ Astra`)

Always call `orchestrator_capabilities` once per thread before invoking `delegate_task`.  
Every Gate A and Gate B review MUST instruct Astra to emit **exactly one** fenced ````json ... ```` block (with NO duplicate JSON keys, `reasoning_effort: "xhigh"`, and exact verified digests) matching `docs/flywheel/cycles/_TEMPLATE/gate-<a|b>-review.example.json`.

**Immutable Checkout Rule**: Create the isolated worktree (`flywheel/gen-<N>-v<X.Y.Z>`) **before** `flywheel_cycle.ps1 init`. That single `CHECKOUT_ROOT` stays bound across `init`, Gate A, Phase 3 implementation, `evidence`, Gate B, and `promote`.

---

## 1. Gate A — Astra Design Review (`delegate_task`)

```json
{
  "role": "review",
  "mode": "async",
  "isolation": "shared",
  "title": "Astra Gate A Review (R<ROUND>) — Gen-<N> (<VERSION>)",
  "target": {
    "providerInstanceId": "codex",
    "model": "gpt-6.3-astra",
    "options": { "reasoningEffort": "xhigh" }
  },
  "task": "<Gate A body below>"
}
```

### Gate A Task Body (Round 1)
```markdown
You are **Astra**, the independent adversarial architect and gatekeeper for Aether.
Do NOT modify repository files or run git write commands.

### Explicit Immutable Checkout & Frozen Digests (Verify First!)
- `CHECKOUT_ROOT`: `<CHECKOUT_ROOT>` (isolated worktree created before `init`)
- `CYCLE_ID`: `gen-<N>-<VERSION>`
- `ROUND`: `1`
- `BASE_SHA` (40-hex): `<BASE_SHA>`
- `DESIGN_PATH`: `<CHECKOUT_ROOT>\docs\flywheel\cycles\gen-<N>-<VERSION>\01-design-neon.md`
- `DESIGN_SHA256`: `<DESIGN_SHA256>`
- `RUBRIC_PATH`: `<CHECKOUT_ROOT>\.agents\skills\aether-flywheel\references\rubric.md`
- `STATE_PATH`: `<CHECKOUT_ROOT>\docs\flywheel\STATE.json`

### Pre-Check (Mandatory)
Confirm `<CHECKOUT_ROOT>` is accessible, `git -C <CHECKOUT_ROOT> rev-parse HEAD` resolves `<BASE_SHA>` (or descendant), and `Get-FileHash <DESIGN_PATH> -Algorithm SHA256` matches `<DESIGN_SHA256>`.
If ANY precheck fails, emit `"verdict": "REJECT"` immediately with a Blocker citing the failed precheck (`record-review` accepts auditable precheck `REJECT` and escalates the cycle to `escalated-to-user`).

### Adversarial Design Audit
Read `01-design-neon.md` and EVERY source file it cites. Challenge:
1. **Anti-Hack & Legality**: Is this general-purpose, with an airtight legality proof (64-bit wraparound, IEEE-754 NaN, aliasing, unwind/RAII)?
2. **Soundness & Bootstrap**: Could this break Stage-0->1->2==3 fixed point, introduce leaks, or worsen `static mut` sprawl?
3. **Falsifiability**: Specify at least **2 concrete mandatory `adversarial_tests`** and **1 independent `holdout_workloads` name** Neon MUST execute and match verbatim in `evidence/verification-input.json`.

### Required Output
Provide concise Markdown analysis followed by **EXACTLY ONE** fenced `json` block (NO duplicate keys) matching `docs/flywheel/cycles/_TEMPLATE/gate-a-review.example.json`:
- `verdict` MUST be `"APPROVE"`, `"REVISE"`, or `"REJECT"`.
- Echo verified `checkout_root`, `base_sha`, `design_sha256`, `cycle_id`, `round`, `reviewer_provider: "codex"`, `reviewer_model: "gpt-6.3-astra"`, `reasoning_effort: "xhigh"`.
- Every finding MUST have a unique stable ID (`GA-R1-B1`, `GA-R1-M1`, ...), `severity`, `summary`, `location`, `status: "OPEN"`.
- Arrays `blockers`, `majors`, `minors`, `suggestions`, `prior_finding_closures`, `adversarial_tests`, `holdout_workloads` MUST all be present.
```

---

## 2. Gate A Re-Review (`round > 1`, Fresh `delegate_task`)

Always spawn a **new** `delegate_task` with:
- Same `CHECKOUT_ROOT`, frozen `BASE_SHA`, `ROUND: <K>`, and **new** `DESIGN_SHA256`;
- Path to ALL prior Gate A reviews `reviews/gate-a-round-1..K-1.json`, explicit diff of `01-design-neon.md`, and Neon's closure notes/objections;
- Instruction to populate `prior_finding_closures` for **EVERY** inherited open Blocker/Major ID (`CLOSED` | `REMAINS_OPEN` | `OBJECTED`) with a **mandatory non-empty `evidence`** explanation:
  ```json
  "prior_finding_closures": [
    {
      "id": "GA-R1-B1",
      "decision": "CLOSED",
      "evidence": "01-design-neon.md:42-57 adds 64-bit wraparound proof"
    }
  ]
  ```
  (`APPROVE` is rejected if ANY inherited finding is `REMAINS_OPEN` or `OBJECTED`, and `OBJECTED` escalates to User.)

---

## 3. Gate B — Astra Adversarial Code, Soundness & Claim Review (`delegate_task`)

```json
{
  "role": "review",
  "mode": "async",
  "isolation": "shared",
  "title": "Astra Gate B Review (R<ROUND>) — Gen-<N> (<VERSION>)",
  "target": {
    "providerInstanceId": "codex",
    "model": "gpt-6.3-astra",
    "options": { "reasoningEffort": "xhigh" }
  },
  "task": "<Gate B body below>"
}
```

### Gate B Task Body (Round 1)
```markdown
You are **Astra**, the independent adversarial reviewer and release gatekeeper for Aether.
Do NOT modify repository files or run git write commands. You MAY run read-only inspection commands or compile isolated probes into `%TEMP%` outside `<CHECKOUT_ROOT>`.

### Explicit Immutable Checkout & Frozen Digests (Verify First!)
- `CHECKOUT_ROOT`: `<CHECKOUT_ROOT>` (Branch: `flywheel/gen-<N>-<VERSION>`)
- `CYCLE_ID`: `gen-<N>-<VERSION>`
- `ROUND`: `1`
- `BASE_SHA` (40-hex): `<BASE_SHA>`
- `CANDIDATE_SHA` (40-hex clean HEAD): `<CANDIDATE_SHA>`
- `DESIGN_SHA256`: `<DESIGN_SHA256>`
- `GATE_A_ROUND`: `<LATEST_GATE_A_ROUND>` (`GATE_A_RECORD_SHA256`: `<GATE_A_RECORD_SHA256>`)
- `EVIDENCE_PATH`: `<CHECKOUT_ROOT>\docs\flywheel\cycles\gen-<N>-<VERSION>\evidence\evidence-pack.json`
- `EVIDENCE_SHA256`: `<EVIDENCE_SHA256>`
- `PATCH_PATH`: `<CHECKOUT_ROOT>\docs\flywheel\cycles\gen-<N>-<VERSION>\evidence\candidate.patch`
- `STAGE3_SHA256`: `<STAGE3_SHA256>`
- `IMPL_REPORT`: `<CHECKOUT_ROOT>\docs\flywheel\cycles\gen-<N>-<VERSION>\03-impl-report-neon.md`
- `RUBRIC_PATH`: `<CHECKOUT_ROOT>\.agents\skills\aether-flywheel\references\rubric.md`

### Pre-Check (Mandatory)
Verify `<CHECKOUT_ROOT>` is accessible, `git -C <CHECKOUT_ROOT> rev-parse HEAD == <CANDIDATE_SHA>`, working tree outside cycle metadata is clean, and SHA-256 of `01-design-neon.md`, `reviews/gate-a-round-<GATE_A_ROUND>.json`, and `evidence/evidence-pack.json` match above.
If ANY precheck fails, emit `"verdict": "REJECT"` immediately (`record-review` accepts auditable precheck `REJECT` and locks the cycle to `escalated-to-user`).

### Adversarial Code, Soundness & Claim Audit
1. Inspect the ACTUAL diff (`evidence/candidate.patch` and `git -C <CHECKOUT_ROOT> diff <BASE_SHA>..<CANDIDATE_SHA>`), NOT just Neon's report.
2. Verify EVERY Gate A adversarial test, holdout workload, perturbation check, optimization-disabled differential check, and all 3 leak tracks genuinely executed and passed on `<CANDIDATE_SHA>`.
3. Actively try to break Neon's implementation: hunt for disguised kernel hacks, soundness/aliasing/NaN/overflow bugs, ABI/stack alignment issues, weakened assertions, or overclaimed docs/benchmarks.
4. Score all **6 canonical Peak-Aether axes (0–10)** per `rubric.md`.

### Required Output
Provide concise Markdown analysis followed by **EXACTLY ONE** fenced `json` block (NO duplicate keys) matching `docs/flywheel/cycles/_TEMPLATE/gate-b-review.example.json`:
- `verdict` MUST be `"APPROVE"`, `"CHANGES_REQUESTED"`, or `"REJECT"`.
- `reasoning_effort` MUST be `"xhigh"`.
- Set `promotion_cleared: true` ONLY if `verdict == "APPROVE"`, `0` open blockers, `0` open majors, `0` unresolved inherited findings, `legality_verified == true`, and `holdouts_verified == true`.
- Echo all verified SHAs/digests and populate all 6 numeric `scorecard` keys.
```

---

## 4. Gate B Re-Review (`round > 1`, Fresh `delegate_task`)

Always spawn a **new** `delegate_task` carrying:
- Same `CHECKOUT_ROOT`, updated `ROUND: <K>`, `CANDIDATE_SHA: <NEW_SHA>`, `EVIDENCE_SHA256`, `STAGE3_SHA256`, and current `GATE_A_ROUND`;
- Paths to ALL prior Gate B reviews `reviews/gate-b-round-1..K-1.json` and `PREV_CANDIDATE_SHA`;
- Instruction to inspect **BOTH**:
  1. Incremental diff: `git -C <CHECKOUT_ROOT> diff <PREV_CANDIDATE_SHA>..<NEW_CANDIDATE_SHA>`
  2. Cumulative diff: `git -C <CHECKOUT_ROOT> diff <BASE_SHA>..<NEW_CANDIDATE_SHA>`
- Instruction to populate `prior_finding_closures` for **EVERY** inherited open Blocker/Major ID using exact `{ "id": "GB-R1-B1", "decision": "CLOSED" | "REMAINS_OPEN" | "OBJECTED", "evidence": "<mandatory concrete file:line / test evidence>" }` entries, verify no regressions on a strictly new `CANDIDATE_SHA != PREV_CANDIDATE_SHA`, update the 6-axis scorecard, and emit the single fenced `json` block.

---

## 5. Optional Neon Isolated Implementation Worker (`delegate_task`)

If delegating Phase 3 to a Neon worker, ALWAYS point it at the **already-initialized** `CHECKOUT_ROOT` worktree (never create a second mismatched checkout that breaks immutable `checkout_root` binding). Target: `providerInstanceId: "antigravity"`, `model: "gemini-4-neon"`, `options: { "thought_level": "xhigh" }`, `role: "implementation"`.
