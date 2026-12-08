---
skill: roles-check
topic: switchyard-trace
date: 2026-08-21
roles_used: 8
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# SWITCHYARD Trace Roles Check

## Artifact

Artifact: `docs/vtrace/TRACE.md` plus the narrow trace-gap corrections in
`IMPLEMENTATION_PLAN.md` and `WORK_PACKAGES.md`.

Type: pre-code bidirectional trace matrix.

Depth: standard. All eight roles apply because trace controls the chain from
intent through scheduling/domain/custody/authority contracts, package ownership,
proof, actor acceptance, and future evidence status.

## Scheduling Researcher

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Requirement rows could collapse feasibility, explanation, comparison, repair, capability, and claim qualification into one downstream status. | P2 | Technical bundles / forward trace | Fixed: TA-01..10 and package-specific VER/VAL/evidence destinations preserve distinct responsibilities and blocked states. |
| 2 | REQ-014 could inherit a no-repair claim from supplied repair checking. | P3 | REQ-014 / reverse trace | Fixed: WP-007 remains supplied-repair semantics; WP-011/VER-015 independently qualifies stronger completion. |
| 3 | Saturation/deadline doctrine could trace into an unowned runtime queue claim. | P3 | Doctrine trace | Fixed: PIT-15..20 remain explicit semantics or deferred, with no runtime dispatcher/fairness claim. |

## Rail Capacity Planner

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | SWITCHYARD WP-004 evidence could be read as satisfying rail adoption. | P2 | REQ-021 / reverse trace | Fixed: canary L1 and independent GAUGE adopter L2/VAL-SCN-001 have separate owners and evidence. |
| 2 | Rail standards, civil-time, recurrence, and mapping decisions need an explicit unresolved owner. | P3 | Controlled unknowns | Fixed: SPEC-UNK-005/DARCH-002/DIF-008/DDES-005 terminate at GAUGE and Source Plan, not the neutral core. |
| 3 | A shared-core pass could silently absorb rail policy. | P3 | Consumer Gate | Fixed: VAL-SCN-010 retains reduce/domain-local/pivot/reject outcomes and no default retain. |

## Aviation Slot Coordinator

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | SWITCHYARD WP-005 evidence could be read as satisfying aviation adoption or allocation acceptance. | P2 | REQ-022 / reverse trace | Fixed: canary L1, TARMAC adopter L2, VAL-SCN-002, and external authority provenance remain distinct. |
| 2 | Standards, seasonal/civil-time mapping, and capacity policy must terminate in TARMAC ownership. | P3 | Controlled unknowns | Fixed through SPEC-UNK-006/DARCH-002/DIF-008/DDES-005 destinations. |
| 3 | Fairness, historic-right, new-entry, or regulatory policy could enter through service rows. | P3 | TA-05/07/08 | Fixed: consumer policy ownership and contrasting adopter Validation remain required. |

## Disruption Operations Lead

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Repair evidence could lose the immutable baseline, stale handoff, or operator acceptance lane while still appearing covered. | P2 | REQ-005/011..017 / WP-007 | Fixed: forward/reverse rows bind TA-03/04, VER-012, VAL-SCN-003/007/008, and external acceptance evidence. |
| 2 | Empty supplied candidates must remain distinct from proven no repair. | P3 | WP-007/WP-011 | Fixed with separate evidence/qualifier chains. |
| 3 | Resilience rows must preserve reserve, degradation, recovery, and remaining obligations. | P3 | REQ-039..041 | Fixed through TA-08, VER-011/012, and VAL-SCN-007. |

## Safety and Authority Guardian

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Status could incorrectly inherit from accepted requirement to verified, validated, adopted, or authorized. | P2 | Trace semantics / status transitions | Fixed: every inheritance shortcut is prohibited and product rows remain `accepted_target / evidence_blocked`. |
| 2 | Canary, synthetic, or role evidence could be promoted into operational acceptance. | P3 | Evidence rules | Fixed with distinct canary/adopter/actor/authority transitions. |
| 3 | REQ-025 must apply to every future surface, including harness and backend packages. | P3 | REQ-025 | Fixed: every package/adopter gate traces to analytical-only proof and applicable Validation. |

## Rust Systems Engineer

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | ARCH-011..014 were settled but omitted from prior downstream orphan/allocation wording. | P2 | TA-10 / amended parent plans | Fixed: applicable ARCH-001..014 now bind every package; Implementation Plan and Work Packages orphan coverage were corrected. |
| 2 | Range shorthand could hide missing controlled IDs. | P3 | Mechanical closure | Fixed with expanded mechanical coverage across every defined ID family and exact 43 requirement rows. |
| 3 | Physical APIs/tools remain unresolved even though semantic trace is complete. | P3 | Controlled deferrals | Correctly gated at WP-001/WP-008/WP-009..011 rather than treated as implemented. |

## Scope Keeper

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | A complete-looking matrix could be mistaken for authorization of all eleven packages. | P2 | Scope / status | Fixed: Trace opens Review only; every product/evidence row remains blocked and final Review can authorize WP-001 only. |
| 2 | RLINE extraction could inherit architecture/package acceptance. | P3 | Reverse trace | Fixed: future TRACKER wave, two consumers, release/equivalence/deletion/rollback remain required. |
| 3 | Queue, service policy, schema, CLI, and solver deferrals could look like gaps to fill opportunistically. | P3 | Controlled unknowns | Fixed with named gates and explicit prohibitions. |

## Source Custody Auditor

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Planned EVID IDs could be mistaken for retained product or adopter receipts. | P2 | Evidence rules | Fixed: planned destinations are explicitly non-evidence; only two planning receipts pass now. |
| 2 | Restricted-data mechanics could be inferred from accepted custody semantics. | P3 | SPEC-UNK-007/016 / DIF-007 | Fixed: first slice prohibits restricted payload/storage/network and requires Source Plan reopening. |
| 3 | Consumer source artifacts could move into SWITCHYARD through trace links. | P3 | Rail/aviation rows | Fixed: immutable safe pointers/receipts only; fixtures remain consumer-owned. |

## Synthesis

Roles reviewed: 8

P1 blockers: 0 | P2 issues: 8 | P3 notes: 16

Verdict: APPROVED-WITH-CONDITIONS

Top finding: trace completeness must not cause status or authority inheritance;
every downstream claim needs its own immutable implementation, proof, actor,
custody, and review evidence.

Cross-role consensus: expose greenfield gaps honestly, preserve domain and
source ownership, keep claim classes separate, and make missing parent or
downstream bonds blocking rather than implicit permission.

## Amendments Applied

1. Added exact requirement forward rows, downstream reverse rows, technical
   bundles, nonfunctional/doctrine coverage, and status-transition controls.
2. Closed the ARCH-011..014 downstream omission in Trace, Implementation Plan,
   and Work Packages without expanding product scope.
3. Added explicit controlled-unknown/deferral destinations, planned-versus-real
   evidence rules, drift handling, and mechanical orphan checks.

All P2 findings are fixed. P3 findings are fixed or assigned to exact package,
adopter, Source Plan, Validation, final Review, or TRACKER wave gates. Trace
reaches fixed point with implementation still blocked.
