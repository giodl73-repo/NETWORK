---
skill: roles-check
topic: switchyard-validation
date: 2026-08-21
roles_used: 8
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# SWITCHYARD Validation Roles Check

## Artifact

Artifact: `docs/vtrace/VALIDATION.md`

Type: pre-code validation plan.

Depth: standard. All eight roles apply because Validation governs actor
interpretation, neutral/domain fit, repair and service tradeoffs, adopter
acceptance, source/research custody, future implementation evidence, and
authority handoffs.

## Scheduling Researcher

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Supplied repair candidates could be used to claim that automatic generation is useful, complete, or available. | P2 | Repair-validation split | Fixed: WP-007 validates supplied repair semantics only; generation and availability wait for WP-009/010 and VAL-SCN-012. |
| 2 | An aggregate satisfaction or quality score could compensate for hidden feasibility/policy failure. | P3 | Hard Acceptance Rules | Fixed: every applicable VA rule is hard and no weighted average can override failure. |
| 3 | Null, dominated, incomplete, or infeasible outcomes could look like validation failure merely because no positive schedule exists. | P3 | VA-06 / scenarios | Fixed: truthful negative/null outcomes can satisfy the workflow; fabricated positivity fails. |

## Rail Capacity Planner

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | A synthetic SWITCHYARD canary or simulated role review could be mistaken for GAUGE rail adoption. | P2 | VAL-SCN-001 / external adoption | Fixed: immutable GAUGE-owned adapter, fixture, actor, domain/authority, loss, and rollback evidence are required. |
| 2 | Recurrence, calendar, possessions, headways, and protected connections need end-to-end review rather than isolated field presence. | P3 | GAUGE rail lane | Assigned to cyclic workflow, negative/stale variants, rendering, and transformation receipts. |
| 3 | Shared-core retention could pressure rail policy into neutral types. | P3 | Consumer Gate | Fixed with explicit reduce/domain-local/pivot/reject decisions and no default to retain. |

## Aviation Slot Coordinator

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | The plan's archetype review cannot stand in for TARMAC adoption or coordinator acceptance. | P2 | Independence / VAL-SCN-002 | Fixed: TARMAC-owned implementation and an independent domain/authority lane are future prerequisites. |
| 2 | Historic-right, new-entry, fairness, priority, and regulatory correctness must stay consumer-owned. | P3 | TARMAC lane | Fixed: explicit supported declarations are preserved, unsupported semantics reject visibly, and no neutral answer is scored. |
| 3 | Movement request, candidate, denial, and allocation labels can be strengthened during rendering. | P3 | VAL-SCN-002 | Fixed with adversarial interpretation and claim-removal/strengthening acceptance. |

## Disruption Operations Lead

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | “Material confusion” needed a hard definition for stale, repair, and authority errors. | P2 | Actor Task Record | Fixed with explicit material-error classes; facilitator correction cannot turn them into a pass. |
| 2 | Empty supplied repair input must not validate `no admissible repair`. | P3 | Repair-validation split | Fixed: incomplete/unevaluated remains distinct until independent neighborhood completion is qualified. |
| 3 | High nominal utilization could hide lost recovery options. | P3 | VAL-SCN-007 / VA-09 | Fixed through separate slack/alternative, degradation, recovery, residual-conflict, and obligation observations. |

## Safety and Authority Guardian

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Role simulation, scenario completion, or adopter L2 could be read as operational approval or safety evidence. | P2 | Scope / independence | Fixed: each evidence class is bounded; operational validation requires a new gate and authority remains external provenance. |
| 2 | Actors must identify the next authorized process, not merely notice a disclaimer. | P3 | VA-11 / Handoff task | Fixed with observable next-handoff decisions and material-error treatment. |
| 3 | Negative or degraded feasibility can be misread as safe denial/acceptance. | P3 | VA-03/06/09 | Fixed through blinded outcome calibration and explicit prohibited inferences. |

## Rust Systems Engineer

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Actor observations could be detached from the exact verified implementation, fixture, and environment. | P2 | Protocol / evidence ledger | Fixed: immutable product/adopter/fixture/Verification revisions and environment are required in every receipt. |
| 2 | Harness validation could succeed only because actors inspect debug text or hidden files. | P3 | VAL-SCN-011 | Fixed: controlled user-facing surfaces and machine/human failure paths must suffice. |
| 3 | Performance relevance cannot be inferred before a correctness/custody-gated workload corpus exists. | P3 | Deferred Validation | Assigned to WP-009 and decision-specific validation; no threshold or solver is selected. |

## Scope Keeper

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | A detailed scenario plan could imply current user research or product validation. | P2 | Scope / result states | Fixed: every product row is planned/blocked; only planning coherence is reviewed now. |
| 2 | Saturation scenarios could expand into runtime queue/fairness validation. | P3 | Queue-policy boundary | Fixed: those capabilities require a new named consumer contract and VTRACE path. |
| 3 | A synthetic passenger portfolio could be generalized into universal service policy. | P3 | Service-success / deferrals | Fixed: policy is consumer-owned and claims remain scoped to the exercise absent a named adopter. |

## Source Custody Auditor

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Participant identity, recordings, or comments could create unapproved research data. | P2 | Source Custody and Research Evidence | Fixed: no recruitment/recording is authorized; purpose, consent/authorization, disclosure, and retention must precede attributable collection. |
| 2 | Leakage cases could use real secrets or restricted payloads. | P3 | Custody evidence | Fixed: only unmistakably synthetic non-secret sentinels/canaries are admitted. |
| 3 | Consumer-owned rail/aviation sources could migrate into shared validation artifacts. | P3 | External adoption | Fixed: consumers retain fixtures; SWITCHYARD holds minimized canaries and safe immutable receipts only. |

## Synthesis

Roles reviewed: 8

P1 blockers: 0 | P2 issues: 8 | P3 notes: 16

Verdict: APPROVED-WITH-CONDITIONS

Top finding: planning review, synthetic exercises, technical verification,
consumer adoption, and operational authority must remain distinct evidence
classes with no inheritance of stronger claims.

Cross-role consensus: validation must preserve truthful negative outcomes,
consumer/domain ownership, immutable verified bases, participant/source custody,
and explicit pivot decisions instead of rewarding positive schedules or shared
infrastructure by default.

## Amendments Applied

1. Added hard actor-observation rules, material-error definitions, independent
   lanes, immutable evidence bonds, and no compensating aggregate score.
2. Split supplied repair validation from generation, synthetic canaries from
   adopter acceptance, and adopter evidence from operational authority.
3. Added consumer-gate pivot choices, semantic replacement/deletion evidence,
   source/research custody, queue/service-policy boundaries, and falsifiers.

All P2 findings are fixed. P3 findings are fixed or assigned to an exact work
package, adopter, Source Plan, or new operational gate. Validation reaches fixed
point with all product evidence still planned or blocked.
