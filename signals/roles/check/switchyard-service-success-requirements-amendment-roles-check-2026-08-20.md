---
skill: roles-check
topic: switchyard-service-success-requirements-amendment
date: 2026-08-20
roles_used: 8
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# SWITCHYARD Service-success Requirements Amendment Roles Check

## Artifact and Roles

Artifact: `docs/vtrace/REQUIREMENTS.md`; type: target product-requirements
amendment. All eight installed roles were selected for scheduling, domain,
disruption, authority, implementation-boundary, scope, and custody review.

## Review

### Scheduling Researcher

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | A missing applicable dimension could be treated as zero and improve a candidate artificially. | P2 | Service Profiles | Require explicit applicability and distinguish missing, zero, and non-applicable. |
| 2 | Protected obligations must not become soft preferences through weighting. | P3 | Service Value | Preserve category and expose relaxations. |
| 3 | Feasibility must not imply success or dominance. | P3 | Outcomes | Require claim-specific evidence and scope. |

### Rail Capacity Planner

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Hub and feeder candidates can erase transfers, waits, or protected connections. | P2 | Network Form | Require end-to-end preservation for every applicable candidate. |
| 2 | Night/weekend profile identity and calendar scope must stale correctly. | P3 | Service Profiles | Revision-bond profile coverage and comparison role. |
| 3 | Exact topology vocabulary needs GAUGE validation. | P3 | Deferrals | Defer representation while preserving required semantics. |

### Aviation Slot Coordinator

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Passenger-service requirements could become mandatory aviation or coordination policy. | P2 | Applicability | Make dimensions explicitly applicable and consumer-owned. |
| 2 | No topology default may override airport network or slot-policy context. | P3 | Network Form | Prohibit undocumented preferred forms. |
| 3 | Feasible candidates remain distinct from allocations. | P3 | Handoffs | Preserve existing aviation and authority requirements. |

### Disruption Operations Lead

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Resilience without a nominal bond, disruption, horizon, and recovery measure is not reproducible. | P2 | Resilience | Require a complete resilience basis. |
| 2 | Reserved slack must remain visible instead of counting only as inefficiency. | P3 | Resilience | Add an attributable reserve requirement. |
| 3 | Recovery outputs must show remaining service sacrifices. | P3 | Resilience | Link nominal/disrupted outcomes and service-value changes. |

### Safety and Authority Guardian

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Feasible, accessible, equitable, resilient, or successful labels can imply approval. | P2 | Claim Integrity | Require exact scoped evidence and retain authority disclaimer. |
| 2 | Protected obligations may reflect external law or policy. | P3 | Policy Authority | Preserve consumer ownership and no compliance decision. |
| 3 | A degraded candidate cannot be represented as safe. | P3 | Resilience | Keep safety outside every result claim. |

### Rust Systems Engineer

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Testability could accidentally freeze calendar, graph, objective, or solver design. | P2 | Requirements | Specify semantic behavior and defer representation. |
| 2 | Multi-profile ordering and measures need later numeric invariants. | P3 | Deferrals | Add explicit Design and Code Rigor destinations. |
| 3 | Larger evaluations require truthful incomplete status. | P3 | Existing Outcomes | Retain REQ-006/007 and avoid performance claims. |

### Scope Keeper

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Accessibility could introduce forecasting, navigation, or universal service-policy behavior. | P2 | Accessibility | Preserve supplied inputs and consumer ownership only. |
| 2 | Flexible feeder is an eligible alternative, not an automatic feature choice. | P3 | Network Form | Prohibit topology defaults. |
| 3 | Requirements must remain product behavior, not VTRACE mechanics. | P3 | Language | Retain target status and future evidence framing. |

### Source Custody Auditor

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Population, activity, OD, accessibility, and policy data require authorization-aware outputs. | P2 | Information Handling | Extend provenance, use, authorization, disclosure, and redaction obligations. |
| 2 | Derived accessibility measures need source and method linkage. | P3 | Accessibility | Distinguish supplied, derived, unavailable, and restricted values. |
| 3 | Synthetic portfolio data must never be represented as observed. | P3 | Fixtures | Extend synthetic labeling to service-success data. |

## Synthesis

Roles reviewed: 8

P1 blockers: 0 | P2 issues: 8 | P3 notes: 16

Verdict: APPROVED-WITH-CONDITIONS

Top finding: missing, zero, and non-applicable service dimensions must remain
distinct or optimization results can be structurally misleading.

Cross-role consensus: all service-success claims require explicit scope,
revision bonds, consumer ownership, and claim-specific evidence.

## Amendments

1. Added `REQ-029` through `REQ-033` for applicability, temporal profiles, and
   end-to-end accessibility.
2. Added `REQ-034` through `REQ-038` for topology, transfers, separate value
   dimensions, tradeoffs, and claim integrity.
3. Added `REQ-039` through `REQ-043` for resilience basis/results/reserves,
   policy authority, and sensitive-data custody, plus six controlled deferrals.

All P2 findings are fixed; P3 notes are resolved or assigned to named later
stages. Fixed point: `pass_with_risk` for amended Requirements only.
