---
skill: roles-check
topic: switchyard-wp002-candidate-outcome-specification
date: 2026-08-21
roles_used: 8
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# SWITCHYARD WP-002 Candidate Outcome Specification Roles Check

## Artifact Identification and Role Selection

Artifact: `docs/vtrace/SPECIFICATION_BASELINE.md`; type: controlled target
specification amendment. Domain signals include scheduling claim scope,
candidate/result identity, explanations, compatibility, authority, custody,
future Rust exhaustiveness, and negative handoffs.

All eight installed roles were selected because the outcome contract crosses
neutral scheduling truth, both intended domain boundaries, disruption behavior,
safety/authority, implementation rigor, scope, and evidence custody.

## Review

### Scheduling Researcher

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Candidate-local violation and model infeasibility need separate acceptance semantics, not merely different explanatory text. | P2 | SPEC-006/007 | Fixed as exhaustive, mutually exclusive primary classes with different evidence scope. |
| 2 | A rejected candidate must not imply search completion, no repair, or model infeasibility. | P3 | SPEC-007 | Fixed by explicit prohibited derivations and paired-scope fixtures. |
| 3 | Explanation participation must not imply minimality or causality. | P3 | SPEC-009 | Fixed; those claims require separate proof. |

### Rail Capacity Planner

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | The rejected train-path candidate identity and exact basis must survive correction without becoming a “no path exists” conclusion. | P2 | SPEC-007/008 | Fixed with candidate bond, candidate-local scope, and revision/correction handoff. |
| 2 | Established conflict items need ordered request/resource/time/rule attribution. | P3 | SPEC-009 | Controlled semantically; exact interface representation remains the next deliverable. |
| 3 | Analytical results must remain distinct from granted/published train paths. | P3 | SPEC-008/018 | Preserved by unchanged authority contract and explicit analytical wording. |

### Aviation Slot Coordinator

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Movement-candidate rejection must not become airport-capacity infeasibility or coordinator refusal. | P2 | SPEC-007 | Fixed through candidate/model/authority scope separation. |
| 2 | Capacity/separation attribution must remain tied to admitted adapter declarations. | P3 | SPEC-009 / SPEC-017 | Preserved; no universal aviation semantics are selected. |
| 3 | A correction handoff must not be an allocation command. | P3 | SPEC-008/018 | Fixed as advisory revision/correction only; operational verbs remain prohibited. |

### Disruption Operations Lead

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Candidate violation, incomplete evaluation, stale result, and no repair require non-interchangeable corrective paths. | P2 | SPEC-006/008 | Fixed with exhaustive classes and class-specific handoff tests. |
| 2 | Cancellation before qualification must not become candidate violation. | P3 | SPEC-007 | Fixed; cancellation retains its distinct incomplete posture. |
| 3 | Correction must create a new candidate/result bond rather than mutate retained evidence. | P3 | SPEC-008 / SPEC-NF-001 | Preserved; exact mechanics remain Interfaces/Design work. |

### Safety and Authority Guardian

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | “Violates constraints” may be misread as unsafe, prohibited, or unauthorized beyond the admitted analytical scope. | P2 | SPEC-007/009 | Fixed by exact-basis/checker scope and unchanged non-authority contract. |
| 2 | Feasible still cannot mean safe, approved, or operationally usable. | P3 | SPEC-008/018 | Preserved with analytical-candidate and authority-disclaimer requirements. |
| 3 | Conflict evidence cannot attribute blame or compliance fault. | P3 | SPEC-009 | Fixed by participation-only semantics and separate-evidence requirement. |

### Rust Systems Engineer

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | The added exhaustive class requires compatibility and exhaustiveness control before enum/API work. | P2 | CONTRACT-002 | Fixed with parent-change, compatibility, one-of, and fixture triggers. |
| 2 | Candidate/result/basis bonds and deterministic evidence order need explicit tests. | P3 | SPEC-008/009 | Fixed at target semantics; exact representation awaits Interfaces/Design. |
| 3 | Current WP-001 package truth was stale in the baseline. | P3 | Baseline Truth / Allocation | Fixed without promoting WP-001 admission to WP-002 evidence. |

### Scope Keeper

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Specification could select checker types or algorithms before Interfaces and Design alignment. | P2 | Scope / Gate | Fixed: no type, module, algorithm, dependency, or solver is selected. |
| 2 | Current-state corrections could be mistaken for full specification implementation. | P3 | Baseline Truth / Allocation | Fixed: WP-001 is partial admission evidence; SPEC-006..031 remain blocked targets. |
| 3 | Unrelated service/repair/adopter specs could drift during the amendment. | P3 | Change set | Fixed: controlled behavior changes are limited to SPEC-006..009 and direct contract/evidence truth. |

### Source Custody Auditor

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Candidate/conflict evidence could disclose restricted inputs while satisfying explanation completeness. | P2 | SPEC-009 / SPEC-020 | Fixed by evidence-scope limits and unchanged authorization-aware custody contract. |
| 2 | Withheld/substituted evidence must not change the primary class silently. | P3 | SPEC-006/009 / SPEC-NF-002 | Fixed with substitution/removal fixtures and scope-stable compatibility. |
| 3 | Future conflict fixtures must remain visibly synthetic. | P3 | Evidence coverage / SPEC-019 | Preserved; no observed source material is introduced. |

## Synthesis

Roles reviewed: 8

P1 blockers: 0 | P2 issues: 8 | P3 notes: 16

Verdict: APPROVED-WITH-CONDITIONS

Top finding: candidate violation must be a first-class, basis-bonded result with
weaker scope than model infeasibility—not a diagnostic alias or inference.

Cross-role consensus: candidate identity, exact basis, evidence scope,
correction handoff, custody, and non-authority posture must survive the next
interface and implementation boundaries without claim strengthening.

## Amendments Applied

1. Amended SPEC-006/007 and CONTRACT-002 to make candidate violation and model
   infeasibility exhaustive, exclusive, compatible, and differently qualified.
2. Amended SPEC-008/009 to require candidate bonds, class-specific handoffs,
   scoped conflict evidence, and explicit non-implications.
3. Corrected baseline/package/evidence truth and strengthened SPEC-NF-002
   without selecting a WP-002 code surface.

All P2 findings are fixed. P3 findings are fixed or assigned to Interfaces,
Design, Code Rigor, Source Plan, Verification, Validation, and WP-002 entry/L2.
Fixed point: `pass_with_risk` for the candidate-outcome Specification amendment
only. The Interfaces amendment remains unopened.
