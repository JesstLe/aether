# Aether Repository Agent Guidelines (`AGENTS.md`)

All agents (Neon, Astra, and any collaborating agent) working in `E:\bc` MUST follow this workflow and these engineering redlines.

## 1. Dual-Agent Flywheel Workflow (`Neon ↔ Astra`)

Aether evolves through closed-loop flywheel generations governed by **Neon** (Design + Implementation) and **Astra** (Adversarial Design & Code Review):

- **Canonical Spec & State Machine**: [docs/flywheel/WORKFLOW.md](docs/flywheel/WORKFLOW.md)
- **Workspace Skill**: [.agents/skills/aether-flywheel/SKILL.md](.agents/skills/aether-flywheel/SKILL.md)
- **State Ledger**: [docs/flywheel/STATE.json](docs/flywheel/STATE.json)
- **Verified Engineering Backlog**: [docs/flywheel/BACKLOG.md](docs/flywheel/BACKLOG.md)
- **CLI Enforcer**: `.agents/skills/aether-flywheel/scripts/flywheel_cycle.ps1`
- **Workflow Self-Test**: `.agents/skills/aether-flywheel/scripts/test_flywheel_workflow.ps1`

### Model & Role Binding (T3 Code Orchestration)
- **Neon (Architect & Implementer)**: `antigravity` / `gemini-4-neon` (`options: { "thought_level": "xhigh" }`)
- **Astra (Adversarial Reviewer & Gatekeeper)**: `codex` / `gpt-6.3-astra` (`options: { "reasoningEffort": "xhigh" }`)

## 2. Hard Engineering Redlines

1. **No Benchmark-Specific Hacks**: Never add pattern-matched AST/IR special cases tailored to known micro-benchmark shapes or predictable kernel structures. Every optimization must carry an explicit legality proof (overflow, NaN/IEEE-754, aliasing, side effects), pass optimization-disabled differential correctness checks, and hold up under Astra-selected holdout workloads and semantics-preserving perturbations.
2. **No Promotion Without Independently Bound Gate A + Gate B Approval**: Never overwrite `bin/aether.exe`, merge a flywheel branch into `main`, or tag a release unless `flywheel_cycle.ps1 promote` passes BOTH Gate A and Gate B schema-validated JSON records bound to the exact `cycle_id`, full 40-char `base_sha` & `candidate_sha`, `design_sha256`, `evidence_sha256`, `stage3_sha256`, and Astra's T3 task/thread/run provenance. Any commit drift invalidates approval.
3. **Honest Trust Boundary & Claims**: Local files in a shared workstation cannot cryptographically stop a privileged local process from editing them; therefore, NEVER treat unverified editable Markdown alone as Astra clearance — every promotion must preserve Astra's verbatim T3 response digest & thread link for human inspection, and `main` merge/push/release requires explicit User authorization. Never claim "beats Rust -O3" or "Rust-grade" generically; report losses, ISA parity, and limitations transparently.
4. **3-Stage Fixed Point + Zero Leaks + Rollback Safety**: Every promoted compiler binary must pass non-empty `Stage-2 == Stage-3` PE64 SHA-256 fixed point, full soundness & adversarial tests, 0 leaked allocations across JIT/PE64/`AetherScope`, and atomic backup-and-restore verification if post-promotion audit fails.
5. **Shared Workspace Hygiene**: Always check `flywheel_cycle.ps1 status` before touching `E:\bc`. Perform implementation work in an isolated Git worktree (`flywheel/gen-<N>-v<X.Y.Z>`) whenever `main` has concurrent activity.
