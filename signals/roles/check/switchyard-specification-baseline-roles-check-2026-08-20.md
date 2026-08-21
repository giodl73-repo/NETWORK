---
skill: roles-check
topic: switchyard-specification-baseline
date: 2026-08-20
roles_used: 8
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# SWITCHYARD Specification Baseline Role Check

## Artifact Identification

- Artifact: `docs/vtrace/SPECIFICATION_BASELINE.md`
- Type: mixed current/target product specification baseline
- Domain signals: scheduling, rail capacity, airport slots, disruption repair,
  authority, deterministic systems, scope control, and source custody
- Depth: standard

## Role Selection

All eight installed roles apply because the baseline controls product semantics,
future contract families, explicit unknowns, and the boundary between intent and
implementation.

| Role | Selection reason |
|---|---|
| Scheduling Researcher | Reviews feasibility, explanation, repair, and claim strength. |
| Rail Capacity Planner | Reviews rail-path continuity and allocation boundaries. |
| Aviation Slot Coordinator | Reviews request/candidate/allocation semantics and policy ownership. |
| Disruption Operations Lead | Reviews repair baseline, bounds, and staleness. |
| Safety and Authority Guardian | Reviews prohibited operational claims and handoffs. |
| Rust Systems Engineer | Reviews greenfield truth and deferred implementation constraints. |
| Scope Keeper | Reviews current/target/unknown classification and stage discipline. |
| Source Custody Auditor | Reviews provenance and restricted-output acceptance behavior. |

## Findings

### Scheduling Researcher

| # | Finding | Severity | Section | Recommendation | Disposition |
|---:|---|---|---|---|---|
| 1 | Target wording could turn incomplete search into a proof of infeasibility. | P2 | Outcome Semantics | Specify exact proof posture and distinct limit/failure classes. | fixed in SPEC-006 and SPEC-007 |
| 2 | Conflict output could imply a minimal explanation without evidence. | P3 | Explanations | Qualify established versus heuristic evidence and prohibit implied minimality. | fixed in SPEC-009 |
| 3 | Candidate comparison could imply global optimality. | P3 | Repair | Gate optimality language on later completed-search evidence. | fixed in SPEC-012 |

### Rail Capacity Planner

| # | Finding | Severity | Section | Recommendation | Disposition |
|---:|---|---|---|---|---|
| 4 | A generic target contract could erase ordered end-to-end train-path continuity. | P2 | Domain Boundary | Control identity/order preservation and a distinct rail target specification. | fixed in SPEC-004 and SPEC-016 |
| 5 | Headway, connection, possession, recurrence, and time semantics could become core policy. | P3 | Rail Specification | Preserve adapter declarations and defer exact mapping to GAUGE Interfaces evidence. | fixed in SPEC-015, SPEC-016, and SPEC-UNK-005 |
| 6 | A feasible rail candidate could be presented as a granted path. | P3 | Authority | Preserve analytical labeling in the adapter contract family. | fixed in SPEC-016 and SPEC-018 |

### Aviation Slot Coordinator

| # | Finding | Severity | Section | Recommendation | Disposition |
|---:|---|---|---|---|---|
| 7 | Request, analytical candidate, and allocated slot need separate controlled meanings. | P2 | Aviation Specification | Make the distinction part of the target contract and authority handoff. | fixed in SPEC-017 and CONTRACT-005 |
| 8 | Declared capacity could lose its exact revision basis. | P3 | Evaluation Basis | Include capacity in the mandatory applicable revision bond. | fixed in SPEC-001 |
| 9 | Standards and priority policy could be inferred from a generic contract. | P3 | Unknowns | Defer exact TARMAC mapping and keep policy consumer-owned. | fixed in SPEC-015 and SPEC-UNK-006 |

### Disruption Operations Lead

| # | Finding | Severity | Section | Recommendation | Disposition |
|---:|---|---|---|---|---|
| 10 | Repair behavior is underspecified without commitment classes and explicit change bounds. | P2 | Repair | Control baseline, commitment, bound, and undeclared-relaxation behavior. | fixed in SPEC-010 |
| 11 | A result may appear current after any bonded revision changes. | P3 | Evaluation Basis | Require per-revision freshness invalidation. | fixed in SPEC-005 and SPEC-NF-001 |
| 12 | No admissible repair must remain a controlled null result. | P3 | Repair | Specify the null class and prohibit fabricated candidates. | fixed in SPEC-012 |

### Safety and Authority Guardian

| # | Finding | Severity | Section | Recommendation | Disposition |
|---:|---|---|---|---|---|
| 13 | “Public contract” could imply a deployed operational service or approval surface. | P2 | Contract Families | State that no current public contract exists and control target semantics only. | fixed |
| 14 | Domain rendering could upgrade an analytical candidate. | P3 | Authority Handoff | Preserve outcome, bonds, assumptions, provenance, and disclaimer. | fixed in SPEC-018 |
| 15 | Product capability inspection must forbid operational control and certification. | P3 | Authority Isolation | Make absence of those capabilities an acceptance constraint. | fixed in SPEC-018 and SPEC-NF-004 |

### Rust Systems Engineer

| # | Finding | Severity | Section | Recommendation | Disposition |
|---:|---|---|---|---|---|
| 16 | A greenfield specification could invent packages or implementation behavior. | P2 | Baseline Truth / Allocation | Record objective absence and leave all allocation unknown. | fixed |
| 17 | Reproducibility must be controlled without inventing bit-identity or ordering rules. | P3 | Nonfunctional Constraints | Require detectable divergence and defer the exact posture. | fixed in SPEC-014 and SPEC-NF-003 |
| 18 | Time, numeric, solver, Rust, dependency, and performance details need named owners and stages. | P3 | Unknowns | Record explicit deferrals that block implementation assumptions. | fixed in SPEC-UNK-002 through SPEC-UNK-004, SPEC-UNK-008, and SPEC-UNK-010 |

### Scope Keeper

| # | Finding | Severity | Section | Recommendation | Disposition |
|---:|---|---|---|---|---|
| 19 | Current and target behavior could blur into a false implementation claim. | P2 | Baseline Truth | Put current absence, target semantics, and unknowns in separate controlled classes. | fixed |
| 20 | Contract families could prematurely select CLI, API, schema, or file surfaces. | P3 | Contract Families | Control semantic compatibility only and leave concrete surfaces unknown. | fixed |
| 21 | Verification planning could be misreported as present evidence. | P3 | Future Evidence | Label all methods planned and evidence absent. | fixed |

### Source Custody Auditor

| # | Finding | Severity | Section | Recommendation | Disposition |
|---:|---|---|---|---|---|
| 22 | Custody requirements need acceptance behavior, not just metadata aspiration. | P2 | Custody | Specify applicable metadata completeness and restricted-output behavior. | fixed in SPEC-019 and SPEC-020 |
| 23 | Synthetic fixtures could appear as observed operator evidence. | P3 | Custody | Preserve synthetic labeling through inventories and reports. | fixed in SPEC-019 |
| 24 | Diagnostic authorization remains unknown and could leak source payload. | P3 | Unknowns | Block restricted fixtures until Interfaces/Design resolves authorization and redaction. | fixed in SPEC-UNK-007 |

## Synthesis

Roles reviewed: 8

P1 blockers: 0 | P2 issues: 8 | P3 notes: 16

Verdict: APPROVED-WITH-CONDITIONS

Top finding: a greenfield target specification is trustworthy only when it
cannot be mistaken for observed or implemented behavior.

Cross-role consensus: scheduling, domain, safety, systems, and scope roles all
require claim strength and authority meaning to survive future interface and
adapter choices.

All eight P2 findings were amended in
`docs/vtrace/SPECIFICATION_BASELINE.md`. No P1 or P2 item remains open.
Conditions are the named Architecture, Interfaces, Design, Code Rigor, evidence,
and adopter-validation destinations for P3 detail.

## Amendments

1. Separated objective current absence, accepted target behavior, and explicit
   unknowns so the baseline cannot fabricate implementation maturity.
2. Added controlled semantic contract families, compatibility rules, and
   change triggers without selecting a concrete product interface.
3. Added high-risk acceptance constraints for claim integrity, revision bonds,
   authority isolation, reproducibility visibility, and source custody.
