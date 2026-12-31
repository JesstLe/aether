# Flywheel Gen-{{GEN}} ({{VERSION}}) — Design RFC (Neon)

- **Cycle**: `gen-{{GEN}}-{{VERSION}}`
- **Title**: {{TITLE}}
- **Author**: Neon (`antigravity` / `gemini-4-neon`, `thought_level: xhigh`)
- **Frozen Base SHA**: `{{BASE_SHA}}`
- **Checkout Root**: `{{CHECKOUT_ROOT}}`
- **Target Branch**: `flywheel/gen-{{GEN}}-{{VERSION}}`
- **Date**: {{DATE}}
- **Design Revision**: `1`

---

## 1. Problem Statement & Baseline Evidence

> Cite exact `file:line` references, measured baselines, backlog IDs (`docs/flywheel/BACKLOG.md`), and any prior Astra findings this cycle resolves.

- **Backlog / Prior Findings Addressed**:
- **Root Cause (`file:line`)**:
- **Measured Baseline**:

---

## 2. General Architectural Principle & Optimization Legality Argument

> Explicitly justify why this design is general-purpose and prove semantic legality for every transformation.

- **General Mechanism (Anti-Hack Justification)**:
- **Legality / Soundness Proof** (cover integer 64-bit wraparound, IEEE-754 `NaN`/`-0.0`, memory/container aliasing, exception/abort/RAII unwind paths, and side effects):
- **Legacy Hacks Retired (if any)**:

---

## 3. Concrete Design & Module Boundaries

### 3.1 Files & Ownership
| File | Action (`new` / `modify` / `delete`) | Responsibility |
|---|---|---|
| | | |

### 3.2 Data Structures, IR / Pass Contracts & Invariants
- 

### 3.3 Safety, Bootstrap & Global-State Budget
- **Soundness invariants**:
- **RAII / 0-leak invariants**:
- **3-stage bootstrap risk & mitigation**:
- **Global `static mut` budget** (net delta must be `<= 0` or explicitly justified):

---

## 4. Explicit Non-Goals & Unchanged Scope

- 

---

## 5. Falsifiable Verification Plan

### 5.1 Positive Functional & Regression Tests
- 

### 5.2 Negative / Adversarial Tests (Must Reject or Catch Bugs)
- 

### 5.3 Optimization-Disabled Differential Correctness & Perturbation Plan
- **Differential check** (optimized vs unoptimized / `--no-spec` / reference):
- **Semantics-preserving perturbations** (operand order, renamed vars, inserted neutral statements, varied constants/control flow):
- **Generalization & Dual-Track Benchmarks**: Micro + real-world `AetherScope` + Astra-selected holdout workloads.
