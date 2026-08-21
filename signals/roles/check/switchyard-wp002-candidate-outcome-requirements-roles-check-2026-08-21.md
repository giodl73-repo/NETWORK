---
skill: roles-check
topic: switchyard-wp002-candidate-outcome-requirements
date: 2026-08-21
roles_used: 8
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# SWITCHYARD WP-002 Candidate Outcome Requirements Roles Check

## Artifact Identification and Role Selection

Artifact: `docs/vtrace/REQUIREMENTS.md`; type: controlled product-requirements
amendment. Domain signals: scheduling truth, negative outcomes, evidence scope,
replay, domain adapters, source custody, safety/authority, and future Rust
exhaustiveness.

All eight installed roles were selected. Scheduling Researcher checks claim
logic; Rail Capacity Planner and Aviation Slot Coordinator check domain-neutral
candidate meaning; Disruption Operations Lead checks correction and stale/null
handoffs; Safety and Authority Guardian checks analytical limits; Rust Systems
Engineer checks future exhaustive/deterministic implementation; Scope Keeper
checks amendment boundaries; Source Custody Auditor checks conflict evidence.

## Review

### Scheduling Researcher

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | The prior exhaustive taxonomy had no truthful result for one complete candidate that violates constraints. | P2 | REQ-006/007 | Fixed: add `candidate violates constraints` and define its candidate-local proof scope. |
| 2 | Candidate rejection could still be read as proof that the accepted model has no solution. | P3 | REQ-007 | Fixed: model `infeasible` requires separate exact-basis/model-scope evidence; candidate rejection is expressly insufficient. |
| 3 | The amendment could accidentally imply search, improvement, or repair behavior. | P3 | Scope / Forward Trace | Fixed: no checker code is yet authorized and generation/comparison/repair remain outside the amendment. |

### Rail Capacity Planner

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | A rejected analytical train-path candidate must not become a statement that no valid train path exists. | P2 | REQ-007/009 | Fixed: candidate-local violation and model infeasibility have separate primary classes and scopes. |
| 2 | Conflict evidence must retain ordered operation/resource/time/rule identities without asserting rail causality. | P3 | REQ-009 | Fixed at requirement level; exact ordered evidence shape remains Interfaces/Design work. |
| 3 | A candidate result must remain distinct from a granted or published train path. | P3 | REQ-008/024/025 unchanged | Preserved; GAUGE and authorized rail processes retain policy and authority. |

### Aviation Slot Coordinator

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Rejecting one movement candidate must not imply airport-capacity infeasibility or coordinator denial. | P2 | REQ-007 | Fixed: candidate violation is analytical and candidate-local; model and coordinator claims require other evidence/authority. |
| 2 | Capacity and separation participation must remain adapter-declared rather than universal airport policy. | P3 | REQ-009 / REQ-020/022 unchanged | Preserved; later Interfaces and implementation may reference only admitted neutral declarations. |
| 3 | Correction and escalation language could be mistaken for allocation action. | P3 | REQ-010 | Fixed: handoffs are candidate revision, correction, reevaluation, escalation, or defect reporting only. |

### Disruption Operations Lead

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Candidate violation could be collapsed into `no admissible repair`, even though no repair neighborhood was searched. | P2 | REQ-006/007 | Fixed: candidate violation and no-repair remain exhaustive, mutually exclusive classes. |
| 2 | Stale basis, incomplete evaluation, and internal failure need different next actions. | P3 | REQ-010 | Preserved as distinct classes with class-specific handoff diagnostics. |
| 3 | Candidate revision must not mutate the prior result or accepted basis. | P3 | REQ-010 / REQ-016/017 unchanged | Preserved; later result/replay interfaces must retain immutable bonds. |

### Safety and Authority Guardian

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | `candidate violates constraints` could be misread as unsafe, unlawful, denied, or operationally unusable. | P2 | REQ-007/009 | Fixed at product scope: it states only checker-established violations of the admitted analytical basis. |
| 2 | A feasible candidate still must not imply safe, approved, allocated, or compliant. | P3 | REQ-008 / REQ-025/038 unchanged | Preserved without weakening the existing authority boundary. |
| 3 | Conflict participation must not imply blame, causality, or minimality. | P3 | REQ-009 | Fixed: evidence is limited to established scope and remains distinct from heuristic explanation. |

### Rust Systems Engineer

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Adding a primary class requires future exhaustive enum/match, compatibility, and fixture updates rather than a string diagnostic. | P2 | REQ-006 | Fixed as a controlled exhaustive-class change; Specification and Interfaces must settle before implementation. |
| 2 | Candidate truth and violation ordering need exact deterministic evidence. | P3 | REQ-007/009 | Assigned to Interfaces, Design, Code Rigor, VER-002, and VER-003 without selecting code here. |
| 3 | Production and oracle evaluators must not share the same logic. | P3 | Forward Trace | Preserved as a blocking WP-002 entry/L2 condition in Verification. |

### Scope Keeper

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | A WP-002 entry fix could bypass the required downstream VTRACE change-control chain. | P2 | Scope / Forward Trace | Fixed: only Requirements is open; Specification is next, while Interfaces, code, and later stages remain unopened. |
| 2 | Reopening four rows could silently rewrite unrelated service, repair, or adopter requirements. | P3 | Change set | Fixed: only REQ-006/007/009/010 and truthful stage notes change. |
| 3 | The amendment could be presented as implemented checker behavior. | P3 | Scope / checklist | Fixed: all new behavior remains accepted target and WP-001 evidence is expressly limited to admission. |

### Source Custody Auditor

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Conflict details could reproduce restricted source payload while trying to explain a violation. | P2 | REQ-009/010 | Fixed by retaining “only to the extent established” plus unchanged REQ-027/043 authorization limits; projection details remain later work. |
| 2 | Candidate-violation fixtures could be mistaken for observed operator evidence. | P3 | Verification method / REQ-028 unchanged | Synthetic labeling and custody inventory remain mandatory. |
| 3 | Withheld evidence must not silently strengthen or weaken the primary class. | P3 | REQ-006/009 | Assigned to Specification, Interfaces, Source Plan, and VER-002 claim-removal fixtures. |

## Synthesis

Roles reviewed: 8

P1 blockers: 0 | P2 issues: 8 | P3 notes: 16

Verdict: APPROVED-WITH-CONDITIONS

Top finding: the product needs an explicit candidate-local violation outcome so
checking one bad candidate cannot become a false proof that the model has no
solution.

Cross-role consensus: candidate truth, model truth, domain authority, conflict
scope, and correction handoff must remain distinct across every later contract
and implementation boundary.

## Amendments Applied

1. Added `candidate violates constraints` to REQ-006 as an exhaustive primary
   class and required a distinct candidate-local fixture.
2. Strengthened REQ-007 and REQ-009 so candidate rejection cannot imply
   model-level infeasibility, repair exhaustion, authority denial, causality, or
   minimality.
3. Strengthened REQ-010 and the stage boundary so negative outcomes retain
   class-specific corrective handoffs, custody, and no implementation authority.

All P2 findings are fixed. P3 findings are fixed or assigned to the named
Specification, Interfaces, Design, Code Rigor, Source Plan, Verification, and
WP-002 entry/L2 gates. Fixed point: `pass_with_risk` for the candidate-outcome
Requirements amendment only. The Specification amendment remains unopened.
