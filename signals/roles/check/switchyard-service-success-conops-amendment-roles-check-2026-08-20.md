---
skill: roles-check
topic: switchyard-service-success-conops-amendment
date: 2026-08-20
roles_used: 8
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# SWITCHYARD Service-success CONOPS Amendment Roles Check

## Artifact Identification and Role Selection

Artifact: `docs/vtrace/CONOPS.md`; type: operating-concept amendment. Domain
signals include multiobjective scheduling, passenger-service planning, rail,
aviation, disruption recovery, authority, sensitive accessibility data, and
future implementation boundaries. All eight installed roles were selected.

## Review

### Scheduling Researcher

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Feasible could be mistaken for preferred or successful service. | P2 | Outcome Taxonomy | State that feasibility establishes no service-value conclusion. |
| 2 | Undocumented scalarization could erase coverage or obligations. | P3 | Common Workflow | Preserve each declared dimension through comparison. |
| 3 | Non-applicable dimensions must not appear as zero-valued evidence. | P3 | Conceptual Inputs | Require explicit applicability declarations. |

### Rail Capacity Planner

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Timed-hub comparisons can be wrong if connections and transfer burdens disappear. | P2 | CO-SCN-007 | Preserve end-to-end, connection, wait, and transfer consequences. |
| 2 | Peak, night, and weekend timetable bases require exact calendar semantics. | P3 | Open Questions | Route completeness and civil-time semantics to Requirements/Interfaces. |
| 3 | Topology eligibility and path authority remain GAUGE/operator policy. | P3 | Handoff | Prohibit default topology or allocation inference. |

### Aviation Slot Coordinator

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Passenger-service dimensions could become mandatory airport-slot behavior. | P2 | Conceptual Inputs | Make all new dimensions scenario-applicable and adapter-owned. |
| 2 | Seasonal/exceptional profiles are useful but do not encode coordination rules. | P3 | Service-profile revision | Keep profiles distinct from policy and allocation. |
| 3 | Candidate comparison cannot override historic-right, fairness, or coordinator policy. | P3 | Authority Handoff | Retain TARMAC and coordinator authority. |

### Disruption Operations Lead

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Nominal utilization can conceal missing slack and slow recovery. | P2 | CO-SCN-008 | Compare nominal, degradation, recovery, and reserved alternatives separately. |
| 2 | A changed service profile or protected obligation must stale a repair. | P3 | Conceptual Inputs | Revision-bond all applicable service-policy inputs. |
| 3 | No admissible recovery must remain a valid result. | P3 | Failure path | Preserve existing negative outcome taxonomy. |

### Safety and Authority Guardian

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | “Successful” and “resilient” can imply operational acceptability. | P2 | New scenarios | Require explicit analytical labeling and authorized handoff. |
| 2 | Degraded feasibility is not safety evidence. | P3 | CO-SCN-008 | State this in the failure/degraded path. |
| 3 | Protected obligations may be legal or policy duties outside SWITCHYARD. | P3 | Actor boundary | Keep their definition and acceptance consumer-owned. |

### Rust Systems Engineer

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Input groups could be mistaken for settled schemas or types. | P2 | Conceptual Inputs | Label them conceptual and defer encodings. |
| 2 | Cross-profile and multiobjective ordering need later numeric invariants. | P3 | Open Questions | Route representation and ordering to Design/Code Rigor. |
| 3 | Scenario breadth creates performance risk without evidence. | P3 | Outcome Taxonomy | Preserve incomplete evaluation and avoid thresholds. |

### Scope Keeper

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Accessibility workflows could become forecasting or trip planning. | P2 | Operating Boundary | Treat profiles as inputs and retain explicit product non-goals. |
| 2 | The neutral core must not become a public-transit policy engine. | P3 | CO-SCN-007 | Assign meanings, weights, obligations, and acceptance to consumers. |
| 3 | New workflows must remain applicable to only declared scenarios. | P3 | Assumptions | Require explicit applicability rather than universal fields. |

### Source Custody Auditor

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Population, activity, and OD diagnostics can disclose sensitive data. | P2 | Conceptual Inputs | Preserve provenance and route authorization/redaction to Requirements and Interfaces. |
| 2 | Synthetic service fixtures need explicit custody posture. | P3 | Validation evidence | Carry existing provenance requirements into both new scenarios. |
| 3 | Operator policy inputs may be commercially restricted. | P3 | Authority Handoffs | Preserve pointer-first handling and permitted-use posture. |

## Synthesis

Roles reviewed: 8

P1 blockers: 0 | P2 issues: 8 | P3 notes: 16

Verdict: APPROVED-WITH-CONDITIONS

Top finding: a feasible candidate must not be represented as successful,
preferred, resilient, safe, or authorized without separately declared evidence
and an external decision.

Cross-role consensus: applicability, policy ownership, transfer consequences,
revision bonds, resilience measures, and sensitive-data posture must survive the
workflow without selecting architecture.

## Amendments

1. Added five explicit conceptual revision groups and revised the common
   workflow and outcome meaning to preserve applicability and separate evidence.
2. Added `CO-SCN-007` and `CO-SCN-008` with normal, degraded, output, custody,
   and authority-handoff behavior.
3. Added `OQ-009` through `OQ-014` so calendar, access, topology, resilience,
   route-value, and redaction details have named later destinations.

All eight P2 findings are fixed. Sixteen P3 notes are resolved or assigned to a
named later stage. Fixed point: `pass_with_risk` for amended CONOPS only.
