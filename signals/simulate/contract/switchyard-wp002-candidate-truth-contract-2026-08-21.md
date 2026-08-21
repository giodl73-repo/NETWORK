---
skill: simulate-contract
topic: switchyard-wp002-candidate-truth
date: 2026-08-21
gate_result: PASS
---

# SWITCHYARD WP-002 Contract Simulation

## Inputs

Contract: `docs/vtrace/REVIEW.md` WP-002 Authorization Contract and
`docs/vtrace/WORK_PACKAGES.md` WP-002, traced through VER-002..004/016/017.
Actual: the one-package Rust checker/result/replay surface, retained tests and
Pulse 06/07 evidence on the WP-002 branch. Type: component; depth: standard.

## Gate-token schema sweep

| Field | Value | Schema result |
|---|---|---|
| census-distribution | 20 elements across model, admission, checker, outcome, replay, bounds, evidence, and exclusions | present / distribution matched |
| gate-provenance | WP-002-PULSE-07 | present / required identifier |
| gate-status | PASS | all shared elements pass |
| attestation-by | Rust Systems Engineer | present |
| attestation-result | Exact supplied-candidate checking conforms at core L2 | present |
| verification-by | Scope Keeper | present |
| verification-result | No generator, model proof, repair, adapter, policy, I/O, or authority surface | present |

Schema result: `SCHEMA-DIFF-COMPLETE`.

## Element diff

| # | Expected | Actual / evidence | Severity if absent | Result |
|---:|---|---|---|---|
| 1 | Existing single std-only Rust package. | `switchyard-core`; no new package, feature, or dependency. | P1 | pass |
| 2 | Exactly six typed hard families. | Domain, selection, precedence, window, exclusive, cumulative; other categories/legacy payloads reject. | P1 | pass |
| 3 | Complete candidate selections, placements, assignments, and revision bonds. | Closed candidate records plus normalized immutable snapshot. | P1 | pass |
| 4 | Exact horizon-covering capacity profiles. | Admission validates contiguous half-open profiles; static capacity normalizes to one segment. | P1 | pass |
| 5 | Validity/freshness before candidate truth. | Invalid, stale, internal, and incomplete precedence is retained and tested. | P1 | pass |
| 6 | Exact arithmetic and half-open boundaries. | Checked operations and release-before-acquire sweeps pass touching/overflow fixtures. | P1 | pass |
| 7 | Every applicable hard rule checked. | Qualification retains normalized checked-rule and constraint inventories. | P1 | pass |
| 8 | Six outcomes only. | Feasible, violates, invalid, stale, incomplete, internal failure; no stronger enum state. | P1 | pass |
| 9 | Candidate-local violations. | Typed tuples bind family, constraint, references, region, observed, and limit. | P1 | pass |
| 10 | No model infeasibility/no-repair implication. | Structurally unavailable and explicitly inspected. | P1 | pass |
| 11 | Deterministic truth/evidence order. | BTree collections, normalization, repeated and permutation tests. | P1 | pass |
| 12 | Exact limits and atomic cancellation. | Static/vector/work/sweep/evidence caps and every checkpoint boundary pass. | P1 | pass |
| 13 | Derived faults fail closed. | Overflow returns internal failure; evidence overflow returns incomplete. | P1 | pass |
| 14 | Complete evidence/assumption/custody/non-authority bonds. | Mandatory result fields occur on every outcome. | P1 | pass |
| 15 | Replay distinguishes evidence relations. | Identical, changed, stale, incompatible, unavailable paths pass. | P1 | pass |
| 16 | Independent exhaustive oracle. | 462,484 semantic cases, separate plain evaluator/projections, zero mismatch. | P1 | pass |
| 17 | Order invariance without false exhaustive inflation. | 708-case canonical/reverse projection plus targeted permutations; reviewed P2 narrowing. | P2 | pass |
| 18 | Property/fuzz and mutation evidence. | Deterministic campaigns, two 100k targets, 218 mutants with zero viable survivors. | P1 | pass |
| 19 | Pinned platform and assurance lanes. | Rust 1.85/1.95 on Windows/Linux plus deny/audit/package checks in PR CI. | P1 | pass |
| 20 | Prohibited scope remains absent. | No generator/search/solver/comparison/repair/adapter/schema/CLI/I/O/domain policy/authority. | P1 | pass |

## Mismatch and limitation register

| ID | Severity | Observation | Disposition |
|---|---|---|---|
| CM-001 | P2 | Original oracle order row multiplied every semantic case by every declaration permutation, an infeasible factorial evidence claim unrelated to scheduling truth. | Fixed in Verification: exhaustive semantic cases use canonical order; declaration-order invariance is separately retained and must agree. No semantic case was removed. |
| CM-002 | P3 | DomainRange violation code is unreachable for admitted caller candidates because structural range failure is rejected earlier. | Retained as defense in depth; its `Ok(())` mutant is reviewed equivalent, not counted as killed. |
| CM-003 | P3 | Cumulative reference count is always odd (`1 + 2n`) while the cap is 64, making `>` versus `>=` equivalent. | Arithmetic invariant reviewed; exact mutant excluded. |
| CM-004 | P3 | 59 generated default-return mutants do not compile because evidence-bearing types deliberately have no `Default`. | Individually identified by cargo-mutants; compiler-unviable, not credited as caught. |
| CM-005 | P3 | Evidence is synthetic and bounded. | Correct for core L2; usefulness, adopter fit, scale, and operations remain later gates. |

## Gate result

Element mismatches: 0 P1, 0 open P2, 5 controlled limitations. `PASS` for
WP-002 supplied-candidate truth at core L2 only.
