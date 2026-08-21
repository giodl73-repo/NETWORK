---
skill: roles-check
topic: switchyard-design
date: 2026-08-21
roles_used: 8
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# SWITCHYARD Design Roles Check

## Artifact and Roles

Artifact: `docs/vtrace/DESIGN.md`; type: target detailed design.

All eight installed roles were selected because the artifact chooses neutral
time/resource semantics, checking, capability evaluation, explanation, repair,
service comparison, custody, and implementation invariants.

## Review

### Scheduling Researcher

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Alternative selections need conditional constraints, and preemption posture was unspecified. | P2 | Neutral Model | Add guarded constraints and a non-preemptive first baseline with explicit segmented input only. |
| 2 | Candidate generation must remain distinct from candidate, infeasibility, and optimality proof. | P3 | Checker / Qualification | Retain claim-specific evidence and unavailable stronger claims. |
| 3 | No capability family has evidence to become the universal default. | P3 | Bakeoff | Compare families on shared accepted bases before selection. |

### Rail Capacity Planner

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Direction-, class-, route-, and selection-specific headways or transitions cannot be represented safely as unconditional lags. | P2 | Constraint Vocabulary | Use explicit guarded temporal/resource constraints and transition eligibility. |
| 2 | Half-open occupancy must not erase clearance or headway. | P3 | Time Domain | Keep every separation explicit and checked. |
| 3 | Recurrence expansion needs occurrence-to-pattern lineage and exception coverage. | P3 | Time Domain / Admission | Preserve finite expansion receipts and reject ambiguity. |

### Aviation Slot Coordinator

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Window quotas do not say whether a movement counts by start, end, overlap, containment, or quantity. | P2 | Constraint Vocabulary | Require an explicit contribution and window-boundary rule. |
| 2 | Capacity remains a declared input, not something inferred from historic allocation. | P3 | Neutral Entities / Adapters | Keep owner, revision, dimension, and profile bonds. |
| 3 | Checked movement candidates remain distinct from coordinator allocations. | P3 | Authority Design | Repeat analytical-only scope in qualification and handoff. |

### Disruption Operations Lead

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Exhausting an LNS iterator is not proof that no repair exists within the declared bounds. | P2 | Bounded Repair | Require checkable exhaustive-neighborhood coverage for `no admissible repair`. |
| 2 | Baseline commitments need complete unchanged/changed/removed/new lineage. | P3 | Repair | Retain immutable baseline-relative vectors. |
| 3 | Repair distance cannot collapse cancellations and protected-obligation changes into shift magnitude. | P3 | Repair / Comparison | Preserve a typed vector unless consumer comparison is declared. |

### Safety and Authority Guardian

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | A checker pass could be read as checking source correctness, full domain rules, or safety. | P2 | Candidate Checker | Repeat the exact declared-model scope and explicit non-claims in every qualification. |
| 2 | Resilience is not safety or operational acceptance. | P3 | Resilience / Authority | Keep paired analytical evidence and external decision boundaries. |
| 3 | No surface may actuate or approve a schedule. | P3 | Authority | Retain advisory handoff only. |

### Rust Systems Engineer

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Integer input alone is insufficient unless every conversion and accumulation is checked for overflow. | P2 | Exact Quantities / Checker | Require checked sums, differences, products, scaling, and sweep accumulation. |
| 2 | Equal-tick event order must be deterministic and semantically correct for half-open intervals. | P3 | Candidate Checker | Apply releases before acquisitions and use stable diagnostic order. |
| 3 | Widths, collections, concurrency, error types, and dependency policy belong in Code Rigor. | P3 | Deferrals | Keep the logical invariants without premature Rust layout. |

### Scope Keeper

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | A generic custom-constraint escape hatch would move domain semantics and uncheckable backend logic into the core. | P2 | Constraint Vocabulary | Close the vocabulary and return unsupported for uncheckable rules. |
| 2 | The first slice should check supplied candidates before adding optimization. | P3 | First Slice | Retain the solver-free job-shop checker milestone. |
| 3 | Capability hypotheses are not solver or performance commitments. | P3 | Bakeoff | Keep evidence gates and no selected product. |

### Source Custody Auditor

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | “Most restrictive” assumes custody policies form a total order, which may be false across owners and purposes. | P2 | Custody Design | Use an explicit revisioned combination decision and deny conflicts/incomparability. |
| 2 | Derived conflicts and candidate changes can leak restricted source structure. | P3 | Custody Design | Preserve lineage and inference-aware audience projection. |
| 3 | Literature and synthetic fixtures must not become observed operational claims. | P3 | Evidence / Harness | Preserve source class and claim scope. |

## Synthesis

Roles reviewed: 8

P1 blockers: 0 | P2 issues: 8 | P3 notes: 16

Verdict: APPROVED-WITH-CONDITIONS

Top finding: alternative scheduling choices require explicit guarded constraints;
otherwise adapters or backends would hide conditional headway, transition, or
resource semantics.

Cross-role consensus: exact checking and evidence scope should be stronger than
candidate generation, while domain policy, authority, and physical Rust/solver
choices remain outside this design decision.

## Amendments

1. Added guarded constraints, non-preemptive first-baseline semantics, explicit
   quota contribution rules, and no opaque custom-constraint escape hatch.
2. Strengthened checked arithmetic, model-scope qualification, and proof-grade
   completion requirements for infeasibility and no-repair outcomes.
3. Replaced assumed custody ordering with explicit policy-combination decisions
   that deny conflicting or incomparable rules.

All P2 findings are fixed. P3 notes are resolved in Design or assigned to Code
Rigor, Source Plan, capability bakeoff, adopter validation, or proof planning.
Fixed point: `pass_with_risk` for Design only. Code Rigor remains unopened.
