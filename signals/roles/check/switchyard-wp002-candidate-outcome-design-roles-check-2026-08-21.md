---
skill: roles-check
topic: switchyard-wp002-candidate-outcome-design
date: 2026-08-21
roles_used: 8
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# SWITCHYARD WP-002 Candidate Outcome Design Roles Check

## Artifact Identification and Role Selection

Artifact: `docs/vtrace/DESIGN.md`; type: detailed analytical design alignment.
Domain signals: candidate checking, result precedence, exact arithmetic,
conflict evidence, replay identity, limits/cancellation, domain authority,
custody, and WP sequencing. All eight installed roles were selected.

## Review

### Scheduling Researcher

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | The checker described pass/reject behavior but did not map rejection to the settled primary class. | P2 | Candidate Checker | Fixed with exact feasible-versus-candidate-violation mapping. |
| 2 | A violation set could still imply model infeasibility or no repair. | P3 | Checker / Qualification | Fixed by explicit unavailability of those stronger WP-002 outcomes. |
| 3 | Empty/nonempty violation sets need deterministic non-compensating semantics. | P3 | Checker | Fixed after complete qualification with stable sorted evidence. |

### Rail Capacity Planner

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | A rejected path candidate needed exact basis/checker/constraint inventory bonds for revision. | P2 | Checker / Identity | Fixed in candidate result and replay identity requirements. |
| 2 | Equal-tick diagnostic ordering must not become train priority. | P3 | Checker ordering | Preserved: releases-before-acquisitions and diagnostic-only tie order remain. |
| 3 | Job-shop neutrality evidence must not be pulled into WP-002 prematurely. | P3 | Implementation sequence | Fixed: job-shop remains WP-003 after core L2. |

### Aviation Slot Coordinator

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Candidate violation could be interpreted as capacity infeasibility or coordinator denial. | P2 | Checker / Authority | Fixed as candidate-local analytical truth with model/authority claims unavailable. |
| 2 | Stable diagnostics must not encode movement priority. | P3 | Checker ordering | Preserved as reproducibility only. |
| 3 | No airport policy or solver selection belongs in this design amendment. | P3 | Scope / sequence | Preserved; mappings and capability bakeoff remain later. |

### Disruption Operations Lead

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Invalid, stale, internal-failure, incomplete, feasible, and candidate-violation precedence was unspecified. | P2 | Outcome mapping | Fixed with an ordered non-compensating mapping pipeline. |
| 2 | Cancellation after partial evidence could incorrectly emit candidate violation. | P3 | Fault/limits | Fixed: only complete qualification reaches the candidate-truth fork. |
| 3 | Candidate violation must not imply repairability or no repair. | P3 | Checker / sequence | Fixed; repair remains later and separate. |

### Safety and Authority Guardian

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Checker-established violation could mask an internal defect or imply unsafe/unlawful operation. | P2 | Outcome mapping / Authority | Fixed through failure precedence and unchanged analytical-only scope. |
| 2 | A checker pass still cannot establish source/domain/safety completeness. | P3 | Qualification / Authority | Preserved in mandatory non-claims. |
| 3 | External decisions cannot mutate candidate results. | P3 | Identity / Authority | Preserved as new provenance only. |

### Rust Systems Engineer

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Result precedence and arithmetic-failure origin needed explicit exhaustive mapping before enum/code work. | P2 | Outcome / Fault design | Fixed with ordered states and input-versus-derived overflow treatment. |
| 2 | Result identity omitted outcome, candidate, checker, checked inventory, and limits. | P3 | Reproducibility | Fixed in the identity bond contract. |
| 3 | The implementation sequence mixed WP-002 checker work with WP-003 harness/job-shop work. | P3 | Implementation sequence | Fixed to match Work Package dependencies. |

### Scope Keeper

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Design alignment could be mistaken for WP-002 code authorization. | P2 | Status / Gate | Fixed: existing WP-001 truth is acknowledged and WP-002 remains unimplemented/gated. |
| 2 | Model infeasibility qualification could leak into the candidate checker. | P3 | Checker / Deferred DDES-004 | Fixed as explicitly unavailable and later-owned. |
| 3 | No generator, harness, adapter, or new crate belongs in this slice. | P3 | Implementation sequence | Fixed and assigned to later packages. |

### Source Custody Auditor

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Result/violation identity needed assumptions, limits, qualification, and custody-safe failure linkage. | P2 | Checker / Fault / Custody | Fixed in result bonds and diagnostics posture. |
| 2 | Partial or withheld evidence cannot overwrite a stronger/other primary class. | P3 | Outcome mapping / Custody | Fixed by complete-qualification precedence and monotone evidence. |
| 3 | Oracle and checker fixtures remain synthetic and separately implemented. | P3 | Sequence / Verification | Preserved as a later core-L2 gate with no source acquisition. |

## Synthesis

Roles reviewed: 8

P1 blockers: 0 | P2 issues: 8 | P3 notes: 16

Verdict: APPROVED-WITH-CONDITIONS

Top finding: the checker needs a deterministic precedence pipeline so a partial
violation fact cannot mask invalidity, staleness, cancellation, or an internal
defect and cannot become model infeasibility.

Cross-role consensus: only complete qualification may choose between feasible
candidate and candidate violation; every other class and stronger claim remains
separate, basis-bonded, custody-safe, and non-authoritative.

## Amendments Applied

1. Added the non-compensating outcome mapping and explicit WP-002 unavailable
   outcomes.
2. Strengthened candidate/result/replay bonds, qualification scope, and fault/
   arithmetic-origin mapping.
3. Corrected implementation sequencing so WP-002 checker/oracle work stops
   before WP-003 job-shop/harness and all later capabilities.

All P2 findings are fixed. P3 findings are fixed or assigned to Code Rigor,
Work Packages, Verification, Validation, Trace, and WP-002 entry/L2. Fixed
point: `pass_with_risk` for Design alignment only. Work Packages remains
unopened.
