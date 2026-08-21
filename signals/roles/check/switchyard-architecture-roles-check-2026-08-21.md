---
skill: roles-check
topic: switchyard-architecture
date: 2026-08-21
roles_used: 8
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# SWITCHYARD Architecture Roles Check

## Artifact and Roles

Artifact: `docs/vtrace/ARCHITECTURE.md`; type: target logical architecture.

All eight installed roles were selected because the artifact allocates neutral
scheduling semantics, rail and aviation adapter boundaries, disruption repair,
authority, Rust implementation constraints, scope, and source custody.

## Review

### Scheduling Researcher

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Solver isolation alone still lets backend self-labels become public truth. | P2 | Solver Isolation | Add an engine-owned evidence qualifier before outcome mapping. |
| 2 | Candidate discovery, proof completeness, and objective optimality require separate claim posture. | P3 | Evaluation Flow | State operation-completion rules and prohibit claim strengthening. |
| 3 | Algorithms for proof, explanation, repair, and comparison remain legitimately unknown. | P3 | Controlled Deferrals | Keep methods in Design while preserving distinct responsibilities. |

### Rail Capacity Planner

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | A generic round trip could flatten path order, multiplicity, connections, resource coupling, or calendar meaning. | P2 | Standards and Round Trips | Require explicit semantic-loss posture for each structural property. |
| 2 | Strategic, timetable, dated, and disruption branches must not overwrite one another. | P3 | Horizon Map | Retain immutable bases and external promotion authority. |
| 3 | Visualization evidence must preserve paths and conflicts without implying a granted train path. | P3 | Visualization Evidence | Keep stable identities/order and analytical labeling. |

### Aviation Slot Coordinator

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Capacity declarations, allocation policy, demand/value inputs, and authority can be conflated when supplied by one suite. | P2 | Adapter Round Trips | Preserve separate source and owner posture; invent none from history. |
| 2 | Request, analytical candidate, and coordinator allocation must remain distinct through rendering. | P3 | Context and Handoffs | Preserve outcome and authority labels in the return loss check. |
| 3 | Exact standards messages and seasons remain adopter/interface decisions. | P3 | Controlled Deferrals | Defer versions and mappings to Interfaces with TARMAC evidence. |

### Disruption Operations Lead

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | The draft did not explicitly prevent an incomplete repair search from becoming `no admissible repair`. | P2 | Failure Containment | Add operation-completion rules for candidates, null repair, and limits. |
| 2 | Fixed/reopenable commitments and nominal/disrupted bonds require immutable branches. | P3 | Responsibility and Horizon Maps | Keep repair and profile/resilience coordination distinct. |
| 3 | Resource budgets and cancellation must be part of each evaluation basis. | P3 | Capability Negotiation | Require revisioned limits while deferring mechanics. |

### Safety and Authority Guardian

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | A later recorded operational decision could appear to retroactively upgrade the analytical result. | P2 | Horizon Transitions | Treat it as external provenance that cannot mutate outcome truth. |
| 2 | Evidence projection must be monotone in claim strength. | P3 | Evidence Classes | Permit preservation or weakening, never strengthening. |
| 3 | Embedding must not imply actuation, availability, safety, or compliance responsibility. | P3 | Physical Packaging | Define embeddable narrowly and retain no-actuation architecture. |

### Rust Systems Engineer

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Backend faults, malformed evidence, and cancellation need an engine-owned containment boundary. | P2 | Evaluation Flow | Quarantine evidence, bound invocations, and map failures centrally. |
| 2 | Time, memory, work, candidate, and output limits need explicit later contracts. | P3 | Capability Negotiation | Allocate the posture now and defer concrete units and mechanisms. |
| 3 | Crates, processes, concurrency, unsafe, and dependencies are still premature. | P3 | Physical Packaging | Preserve one product boundary while deferring physical decomposition. |

### Scope Keeper

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | “Embeddable” could be read as approval for a daemon, cloud service, or operational integration. | P2 | Physical Packaging | Define it as a later controlled analytical call boundary only. |
| 2 | Incumbent workflow, collaboration, forecasting, and UI remain outside the engine. | P3 | Context and Rejected Alternatives | Keep suites complementary and visualization consumer-owned. |
| 3 | The scenario harness must not become a privileged second product contract. | P3 | Responsibility Map | Require it to consume the same analytical boundary. |

### Source Custody Auditor

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Passing a whole accepted bundle to a backend could violate least disclosure even when output projection is safe. | P2 | Custody Boundary | Send only the minimum authorized capability view and stop if it is insufficient. |
| 2 | Raw backend logs may contain restricted source material. | P3 | Custody Boundary | Treat logs as restricted intermediates routed through projection. |
| 3 | Declared, simulated, derived, observed, and operational evidence require distinct provenance. | P3 | Evidence Classes | Preserve class and lineage without causal or factual upgrade. |

## Synthesis

Roles reviewed: 8

P1 blockers: 0 | P2 issues: 8 | P3 notes: 16

Verdict: APPROVED-WITH-CONDITIONS

Top finding: a replaceable backend is not safely isolated until its returns are
checked, qualified, and centrally mapped to product outcomes.

Cross-role consensus: preserve immutable bases, structural fidelity, evidence
strength, custody, and authority across adapters and backends while deferring
all concrete representations and implementation machinery.

## Amendments

1. Added `ARCH-013`, the evidence qualifier, checked outcome mapping, and
   operation-completion rules so backend, limit, candidate, proof, and repair
   states cannot strengthen one another.
2. Expanded adapter loss detection and horizon transitions to preserve coupled
   structures, distinct owners, and external decision provenance across rail,
   aviation, profiles, and disruption branches.
3. Added revisioned resource/cancellation posture, minimum-authorized backend
   views, restricted diagnostic handling, and a narrow meaning of embeddable.

All P2 findings are fixed. P3 notes are resolved in the architecture or assigned
to Interfaces, Design, Code Rigor, Source Plan, or proof planning. Fixed point:
`pass_with_risk` for Architecture only. Interfaces remains unopened.
