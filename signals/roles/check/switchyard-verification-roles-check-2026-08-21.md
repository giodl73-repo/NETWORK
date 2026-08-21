---
skill: roles-check
topic: switchyard-verification
date: 2026-08-21
roles_used: 8
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# SWITCHYARD Verification Roles Check

## Artifact

Artifact: `docs/vtrace/VERIFICATION.md`

Type: pre-code verification plan.

Depth: standard. All eight roles apply because Verification fixes exact checker
evidence, domain adopter gates, disruption failures, future Rust/CI lanes,
source-custody adversarial tests, and claim/authority boundaries.

## Scheduling Researcher

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Differential agreement on one supplied candidate could be overstated as search completeness, infeasibility proof, or no-repair proof. | P2 | Independent Checker Oracle | Fixed: the oracle checks supplied-candidate semantics only and explicitly cannot prove absence of candidates or repairs. |
| 2 | A constant-capacity/single-resource exhaustive domain would miss important neutral checker interactions. | P3 | Frozen exhaustive domain | Fixed with separately counted exhaustive capacity-profile and multi-resource strata. |
| 3 | Diagnostic ordering could become an accidental allocation priority. | P3 | Matrix / fixture families | Fixed: permutation verifies deterministic presentation only; no FIFO, fairness, deadline, or winner claim is permitted. |

## Rail Capacity Planner

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | SWITCHYARD's minimized rail canary could be mistaken for GAUGE adoption or a granted train path. | P2 | VER-006/007 | Fixed: canary L1 and GAUGE-owned adopter L2 have distinct evidence, commits, role review, and non-claim tests. |
| 2 | Recurrence/civil-time transformation must remain visible without entering neutral hard checking. | P3 | External Adopter Verification | Assigned to GAUGE-owned transformation receipts and loss/round-trip tests. |
| 3 | Protected connections and possessions must survive rendering and stale mutation. | P3 | VF-009 / adopter gate | Assigned to rail contract/adopter negative, stale, and claim-removal evidence. |

## Aviation Slot Coordinator

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | A feasible aviation candidate could be rendered as a coordinator allocation. | P2 | VER-008/009 | Fixed with separate request/candidate/allocation labels, removal/strengthening mutations, and TARMAC-owned adopter L2. |
| 2 | Historic rights, fairness, new-entry, and regulatory policy cannot become expected neutral answers. | P3 | External Adopter Verification | Fixed: contrasting fixtures preserve supported declarations or reject them; consumer policy owns correctness. |
| 3 | Seasonal capacity requires finite calendar and transformation bases. | P3 | VER-009 | Assigned to immutable TARMAC receipts, stale tests, and domain review. |

## Disruption Operations Lead

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | An empty supplied repair set could pass as `no admissible repair`. | P2 | VER-012 / stop rules | Fixed: it remains incomplete/unevaluated unless a later independent qualifier proves exact neighborhood completion. |
| 2 | Cancellation must be tested on both sides of candidate qualification. | P3 | VF-007 / CR-013 | Fixed with immediate before/after injection and explicit incomplete-search posture. |
| 3 | A repair can go stale between evaluation and human handoff. | P3 | VF-012 | Fixed with an immediate pre-handoff basis check and stale-handoff fixture. |

## Safety and Authority Guardian

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Passing L2 could be read as operational safety, approval, allocation, or dispatch authority. | P2 | Scope / adopter verification | Fixed: levels support only named analytical contracts; external authority decisions remain separate provenance. |
| 2 | Renderers can silently remove or strengthen non-authority labels. | P3 | VF-009 / CR-014 | Fixed with round-trip and mutation tests that fail closed. |
| 3 | Negative outcomes must remain visible through every handoff. | P3 | VER-002/006..009/013 | Fixed with primary-class preservation and no fabricated candidate on negative paths. |

## Rust Systems Engineer

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Future commands needed exact locked/all-target/all-feature, MSRV/stable, Windows/Linux, docs/package, and clean-scope expectations without pretending code exists. | P2 | Validation Commands and Lanes | Fixed with explicit future L0/L1/L2 commands, four CI lanes, receipt versions, and planned/blocked status. |
| 2 | Oracle code could share production helpers and produce false independence. | P3 | Oracle independence | Fixed with separate plain representation, one-way projections, no production imports/helpers, and two-role algorithm review. |
| 3 | Advisory/license/fuzz/mutation tools cannot be silently chosen before package identity and configuration exist. | P3 | Future L2 / gaps | Assigned to WP-001 entry review; unavailability blocks evidence rather than creating a pass. |

## Scope Keeper

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | A detailed command/matrix plan could be mistaken for implementation authorization or current test success. | P2 | Scope / result rules | Fixed: implementation rows are planned/blocked, current commands are separated, and passing opens Validation only. |
| 2 | Queue-oriented failure fixtures could expand SWITCHYARD into workflow orchestration. | P3 | Matrix / capability evidence | Fixed: no runtime dispatcher, queue selection, retry execution, or starvation-prevention claim exists in WP-001..008. |
| 3 | Later harness, capability, and qualifier checks could bypass their work-package gates. | P3 | Matrix / evidence ledger | Fixed with package-specific blocked states and non-inheritance of earlier L2. |

## Source Custody Auditor

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Leakage tests could introduce real secrets or restricted payloads into committed evidence. | P2 | VF-008 | Fixed: only unmistakably synthetic non-secret sentinels/canary strings are admitted; real material triggers incident posture. |
| 2 | Fuzz failures and backend diagnostics can become an unreviewed persistence path. | P3 | Fixture rules / capability evidence | Fixed with authorized minimization, quarantine, safe withheld receipts, and Source Plan reopening. |
| 3 | Consumer-owned rail/aviation source fixtures must not migrate into SWITCHYARD. | P3 | External Adopter Verification | Fixed with immutable pointers and minimized contract receipts only. |

## Synthesis

Roles reviewed: 8

P1 blockers: 0 | P2 issues: 8 | P3 notes: 16

Verdict: APPROVED-WITH-CONDITIONS

Top finding: the independent oracle and verification levels must prove only the
exact named analytical contracts, never search completeness, adoption,
operational authority, or implementation readiness.

Cross-role consensus: separate current planning evidence from future executable
evidence, preserve negative/custody/authority states through every projection,
and make oracle/adopter independence structural rather than rhetorical.

## Amendments Applied

1. Bounded the independent oracle, added exhaustive profile/multi-resource
   strata, and prohibited search/no-repair inference.
2. Separated current documentation checks, future Rust lanes, SWITCHYARD
   canaries, external adopter L2, and package-specific evidence gates.
3. Added synthetic-only leakage tests, rendering claim mutations, repair/cancel
   boundary checks, retained receipts, and hard stop rules.

All P2 findings are fixed. P3 findings are fixed or assigned to an exact future
package, adopter, or Source Plan reopening gate. Verification reaches fixed
point with implementation still blocked.
