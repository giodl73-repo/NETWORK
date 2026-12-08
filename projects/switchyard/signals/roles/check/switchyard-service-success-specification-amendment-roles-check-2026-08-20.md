---
skill: roles-check
topic: switchyard-service-success-specification-amendment
date: 2026-08-20
roles_used: 8
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# SWITCHYARD Service-success Specification Amendment Roles Check

## Artifact and Roles

Artifact: `docs/vtrace/SPECIFICATION_BASELINE.md`; type: mixed current/target
semantic specification amendment. All eight installed roles were selected.

## Review

### Scheduling Researcher

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Missing, zero, unavailable, unevaluated, and non-applicable require distinct controlled states. | P2 | SPEC-021 | Enumerate states and prohibit implicit conversion. |
| 2 | Value dimensions and obligations need stable category semantics. | P3 | SPEC-026 | Preserve categories end to end. |
| 3 | Service-success labels need exact scoped evidence. | P3 | SPEC-027 | Add claim-removal and scope fixtures. |

### Rail Capacity Planner

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Hub/direct/feeder comparison can erase end-to-end transfers and connections. | P2 | SPEC-025 | Make omission invalid or incomplete, never favorable. |
| 2 | Every time profile needs attributable outcomes before aggregation. | P3 | SPEC-022 | Preserve per-profile status. |
| 3 | Concrete topology vocabulary remains an adapter/interface decision. | P3 | Unknowns | Defer encoding without choosing a default. |

### Aviation Slot Coordinator

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Service dimensions and topology cannot become universal aviation behavior. | P2 | SPEC-021/024 | Bind applicability and eligibility to a consumer owner. |
| 2 | Policy weights cannot become coordination authority. | P3 | SPEC-030 | Preserve external owner identity. |
| 3 | Existing request/candidate/allocation distinction must survive richer handoffs. | P3 | SPEC-018 | Include service posture without upgrading authority. |

### Disruption Operations Lead

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Resilience is uninterpretable without a complete nominal/disruption basis. | P2 | SPEC-028 | Reject missing or mismatched basis elements. |
| 2 | Recovery reserves must remain visible. | P3 | SPEC-029 | Preserve reserve identity separately from nominal efficiency. |
| 3 | Nominal and disrupted service sacrifices need linkage. | P3 | SPEC-029 | Report degradation, recovery, and tradeoffs separately. |

### Safety and Authority Guardian

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Feasible, successful, resilient, or obligation-satisfying claims could imply acceptance. | P2 | SPEC-027/030 | Require scoped evidence and consumer authority. |
| 2 | Handoffs must preserve richer service posture without upgrading the result. | P3 | SPEC-018 | Extend the handoff contract. |
| 3 | Resilience is not safety certification. | P3 | NF constraints | Add explicit claim integrity. |

### Rust Systems Engineer

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | New specs could imply concrete calendars, formulas, graphs, vectors, or solver behavior. | P2 | Unknowns | Control semantics while deferring representation and algorithms. |
| 2 | Applicability state compatibility needs its own contract family. | P3 | Contracts | Add compatibility and change triggers. |
| 3 | Performance remains ungrounded for expanded scenarios. | P3 | NF constraints | Retain explicit performance unknown. |

### Scope Keeper

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Accessibility and flexible service could expand into forecasting, navigation, or universal policy. | P2 | Product boundary | State no invented forecasts and no default topology or values. |
| 2 | Current versus target behavior must remain explicit. | P3 | Baseline Truth | Retain governance-only absence. |
| 3 | Gap closure must not imply implementation readiness. | P3 | Gate | Limit decision to Architecture entry. |

### Source Custody Auditor

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Sensitive inputs and derived accessibility results need authorization, lineage, and redaction semantics. | P2 | SPEC-031 | Add a dedicated custody spec and contract. |
| 2 | Synthetic data must remain distinguishable from observed service evidence. | P3 | SPEC-031 | Include synthetic-label fixtures. |
| 3 | Exact disclosure mechanics remain consumer-context dependent. | P3 | Unknowns | Defer enforcement mechanics to Interfaces/Design/Source Plan. |

## Synthesis

Roles reviewed: 8

P1 blockers: 0 | P2 issues: 8 | P3 notes: 16

Verdict: APPROVED-WITH-CONDITIONS

Top finding: applicability states and service-success evidence must remain
semantically distinct across every contract and handoff.

Cross-role consensus: close the behavioral gaps while deferring policy values,
topology selection, measures, representations, algorithms, and authority.

## Amendments

1. Added `SPEC-021` through `SPEC-025` and `CONTRACT-007` for applicability,
   profiles, accessibility, topology eligibility, and connection consequences.
2. Added `SPEC-026` through `SPEC-030` and `CONTRACT-008` for service value,
   claim integrity, resilience basis/results, reserves, and policy ownership.
3. Added `SPEC-031`, `CONTRACT-009`, new nonfunctional constraints, controlled
   unknowns, complete requirement coverage, and future evidence classes.

All P2 findings are fixed; P3 notes are resolved or assigned to named later
stages. Fixed point: `pass_with_risk` for amended Specification Baseline only.
