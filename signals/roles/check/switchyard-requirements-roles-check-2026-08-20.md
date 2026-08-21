---
skill: roles-check
topic: switchyard-requirements
date: 2026-08-20
roles_used: 8
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# SWITCHYARD Requirements Role Check

## Artifact Identification

- Artifact: `docs/vtrace/REQUIREMENTS.md`
- Type: target product requirements baseline
- Domain signals: scheduling, rail capacity, airport slots, disruption repair,
  authority, deterministic systems, scope control, and source custody
- Depth: standard

## Role Selection

All eight installed roles apply because the requirements translate the shared
cross-domain operating concept into testable product obligations.

| Role | Selection reason |
|---|---|
| Scheduling Researcher | Tests feasibility, explanation, objective, and repair semantics. |
| Rail Capacity Planner | Tests the rail adopter contract and authority boundary. |
| Aviation Slot Coordinator | Tests capacity/request semantics and coordinator authority. |
| Disruption Operations Lead | Tests baseline, commitment, repair, and staleness obligations. |
| Safety and Authority Guardian | Tests analytical labeling and prohibited operational acts. |
| Rust Systems Engineer | Tests reproducibility and failure contracts without early design. |
| Scope Keeper | Tests stage discipline and product/process separation. |
| Source Custody Auditor | Tests provenance, fixture, and diagnostic custody. |

## Findings

### Scheduling Researcher

| # | Finding | Severity | Section | Recommendation | Disposition |
|---:|---|---|---|---|---|
| 1 | Infeasibility could still be inferred from a limit or solver failure. | P2 | Outcomes | Require exact-bundle proof posture and separate incomplete/internal outcomes. | fixed in REQ-006 and REQ-007 |
| 2 | Conflict explanation strength could be overstated as minimal proof. | P3 | Outcomes | Distinguish established conflict evidence from heuristic explanation. | fixed in REQ-009 |
| 3 | Candidate ranking could imply unsupported global optimality. | P3 | Repair | Require declared criteria and claim-strength qualification. | fixed in REQ-015 |

### Rail Capacity Planner

| # | Finding | Severity | Section | Recommendation | Disposition |
|---:|---|---|---|---|---|
| 4 | A rail requirement could reduce a train path to disconnected generic slots. | P2 | Domain Boundaries | Require ordered end-to-end continuity and visible adapter-declared constraints. | fixed in REQ-004 and REQ-021 |
| 5 | Possessions, recurrence, and civil time need ownership without premature encoding. | P3 | Domain Boundaries | Keep them adapter-declared and defer representation. | fixed in REQ-020, REQ-021, and DREQ-002/DREQ-005 |
| 6 | Feasible output could read as a granted train path. | P3 | Authority | Prohibit that label and require authorized rail handoff. | fixed in REQ-021 and REQ-025 |

### Aviation Slot Coordinator

| # | Finding | Severity | Section | Recommendation | Disposition |
|---:|---|---|---|---|---|
| 7 | Request, analytical candidate, and allocated slot need a testable distinction. | P2 | Domain Boundaries | Require distinct labels and coordinator-owned allocation. | fixed in REQ-022 and REQ-024 |
| 8 | Declared capacity could lose revision identity. | P3 | Inputs / Revisions | Bond capacity revision to every evaluation and result. | fixed in REQ-001 and REQ-016 |
| 9 | Fairness, historic rights, and new-entry policy could become core ranking behavior. | P3 | Semantic Separation | Prohibit universal policy encoding and defer message mappings. | fixed in REQ-003, REQ-020, and DREQ-005 |

### Disruption Operations Lead

| # | Finding | Severity | Section | Recommendation | Disposition |
|---:|---|---|---|---|---|
| 10 | Repair has no testable meaning without baseline commitment classes and bounds. | P2 | Repair | Require named baseline, commitment posture, and explicit permitted changes. | fixed in REQ-011 and REQ-012 |
| 11 | Candidate staleness must be triggered by every relevant revision class. | P3 | Revision | Require immutable bonds and mutation-based stale tests. | fixed in REQ-016 and REQ-017 |
| 12 | No admissible repair must remain a valid result. | P3 | Repair | Require explicit null outcome and prohibit fabricated candidates. | fixed in REQ-014 |

### Safety and Authority Guardian

| # | Finding | Severity | Section | Recommendation | Disposition |
|---:|---|---|---|---|---|
| 13 | Feasible status could imply allocation, safety, compliance, or operational authority. | P2 | Authority | Require analytical labeling and explicitly prohibit operational acts. | fixed in REQ-008 and REQ-025 |
| 14 | Adapter rendering could strip degraded status or disclaimers. | P3 | Handoff | Preserve outcome, bonds, assumptions, provenance, and authority posture. | fixed in REQ-024 |
| 15 | Internal failure must not leak a partial candidate into handoff. | P3 | Outcomes | Require one primary failure class and no fabricated candidate. | fixed in REQ-006 and REQ-010 |

### Rust Systems Engineer

| # | Finding | Severity | Section | Recommendation | Disposition |
|---:|---|---|---|---|---|
| 16 | Replay needs testable classifications without promising bit-identical execution prematurely. | P2 | Replay | Require comparison classes and a documented later reproducibility posture. | fixed in REQ-018 and REQ-019 |
| 17 | Immutable identity is required, but hashing and serialization are design choices. | P3 | Revision | Require the property and defer the representation. | fixed in REQ-016 and DREQ-001 |
| 18 | Rust, solver, time, numeric, and resource details are premature. | P3 | Controlled Deferrals | Assign each to a named later stage. | fixed in DREQ-002 through DREQ-006 |

### Scope Keeper

| # | Finding | Severity | Section | Recommendation | Disposition |
|---:|---|---|---|---|---|
| 19 | Verification mechanics could accidentally become customer-facing product behavior. | P2 | Requirement Language | State that evidence classes are future proof methods, not product commands. | fixed |
| 20 | Requirements could select schemas, APIs, solvers, crates, or integrations. | P3 | Scope / Deferrals | Explicitly keep those decisions unopened. | fixed |
| 21 | Shared-boundary acceptance could turn the job-shop control into another product domain. | P3 | Domain Boundaries | Require it only as a neutrality acceptance check. | fixed in REQ-023 |

### Source Custody Auditor

| # | Finding | Severity | Section | Recommendation | Disposition |
|---:|---|---|---|---|---|
| 22 | Provenance intent is not testable unless applicable custody fields are required. | P2 | Provenance | Require posture, pointer, citation, license, and redistribution metadata as applicable. | fixed in REQ-026 |
| 23 | Diagnostics may reproduce restricted or sensitive source payload. | P3 | Information Handling | Require retained linkage with authorized-output filtering. | fixed in REQ-027 |
| 24 | Synthetic fixtures may be misrepresented as operational evidence. | P3 | Provenance | Require explicit synthetic labeling in inventories and reports. | fixed in REQ-028 |

## Synthesis

Roles reviewed: 8

P1 blockers: 0 | P2 issues: 8 | P3 notes: 16

Verdict: APPROVED-WITH-CONDITIONS

Top finding: SWITCHYARD must define negative outcomes and authority boundaries
as testable product behavior, not merely explanatory prose.

Cross-role consensus: scheduling, domain, disruption, safety, and systems roles
all require exact revision identity to remain attached to every conclusion.

All eight P2 findings were amended in `docs/vtrace/REQUIREMENTS.md`. No P1 or
P2 item remains open. Conditions are the named Specification, Architecture,
Interfaces, Design, Code Rigor, and adopter-validation destinations for P3
detail.

## Amendments

1. Strengthened outcome requirements to distinguish established infeasibility,
   incomplete evaluation, internal failure, invalid input, stale results, and
   valid null repair outcomes.
2. Added testable revision, baseline, commitment, repair-bound, and replay
   obligations so comparisons cannot outlive or obscure their basis.
3. Added domain, authority, provenance, and information-handling requirements
   while deferring representation and implementation choices explicitly.
