---
skill: simulate-contract
topic: switchyard-wp003-neutral-control
date: 2026-08-29
gate_result: PASS
---

# SWITCHYARD WP-003 Contract Simulation

## Inputs

Contract: `docs/vtrace/REVIEW.md` WP-003 Authorization Contract and
`docs/vtrace/WORK_PACKAGES.md` WP-003, traced through VER-004/005/010/016/017.
Actual: implementation commit `3fa786e686f7aafb3c5b0a9d194d211fe5c5ae7e`,
`tests/support/mod.rs`, `tests/wp003_neutral_control.rs`, local L2 receipts, and
PR #40. Type: component; depth: standard.

## Gate-token schema sweep

| Field | Value | Schema result |
|---|---|---|
| census-distribution | 16 elements across boundary, fixtures, outcomes, evidence, and exclusions | present / distribution matched |
| gate-provenance | WP-003-PULSE-04 | present / required identifier |
| gate-status | PASS | all shared elements pass |
| attestation-by | Rust Systems Engineer | present |
| attestation-result | Invented job-shop controls traverse unchanged production admission/checking | present |
| verification-by | Scope Keeper | present |
| verification-result | Test/support-only diff; no product or policy expansion | present |

Schema result: `SCHEMA-DIFF-COMPLETE`.

## Element diff

| # | Expected | Actual / evidence | Severity if absent | Result |
|---:|---|---|---|---|
| 1 | Immutable reviewed entry basis. | Parent Review merge `055bf1f`; implementation commit `3fa786e`. | P1 | pass |
| 2 | Existing one-package production boundary. | Fixtures call exported `admit` and `check_candidate`; no production file changed. | P1 | pass |
| 3 | Test-only builder and invented custody. | Only `tests/support/mod.rs` gains one policy option; all IDs/values are synthetic. | P1 | pass |
| 4 | Simultaneous saturation. | Exact `[10,20)` region, observed 3, limit 2, and participating references pass. | P1 | pass |
| 5 | Omission precedence. | Missing required placement returns invalid/unqualified with no violation truth. | P1 | pass |
| 6 | Hard latest finish. | Existing hard `TimeWindow` returns candidate-local violation and no objective result. | P1 | pass |
| 7 | Equal-time determinism. | Reversed placements/assignments preserve primary truth, violations, and qualification order. | P1 | pass |
| 8 | Unsupported protected posture. | Protected-obligation narrative reaches admitted structural basis but checker fails closed as unsupported semantics. | P1 | pass |
| 9 | Non-preemptive baseline. | Duplicate segmented placement returns invalid and retains the non-preemptive assumption. | P1 | pass |
| 10 | Caller policy remains inert. | Declared policy is basis evidence only; feasible truth and checked rules are unchanged. | P1 | pass |
| 11 | Independent branches remain inspected. | One branch violates its exact deadline while qualification retains both checked constraints. | P1 | pass |
| 12 | Objectives remain absent. | Every complete result reports `ObjectivePosture::NotEvaluated`; no score or evaluator exists. | P1 | pass |
| 13 | Regression evidence. | 52 active tests, 462,484 oracle cases, and two 100k campaigns reproduce exact counts/digests. | P1 | pass |
| 14 | Full assurance remains intact. | Strict fmt/check/Clippy/docs plus all seven PR #40 CI gates pass. | P1 | pass |
| 15 | No product/physical expansion. | No `src`, manifest, lockfile, workflow, crate, feature, dependency, serialization, CLI, or I/O diff. | P1 | pass |
| 16 | Prohibited claims remain absent. | No model infeasibility, optimization, repair, allocation, dispatch, fairness, safety, or operational claim. | P1 | pass |

## Mismatch and limitation register

| ID | Severity | Observation | Disposition |
|---|---|---|---|
| CM-001 | P2 | Applicability is immutable after fixture construction; late policy/protected insertion initially failed. | Fixed by declaring the inert policy in test support before basis construction; protected semantics remain explicitly unsupported. |
| CM-002 | P3 | The control does not evaluate a scheduling objective. | Required `NotEvaluated` posture; positive objectives need a future VTRACE amendment. |
| CM-003 | P3 | Protected posture reduces only to existing hard facts or unsupported semantics. | Correct for WP-003; no fairness/equity meaning is inferred. |
| CM-004 | P3 | This is synthetic verification, not observed use. | Separate WP-003 Validation component remains open. |

## Gate result

Element mismatches: 0 P1, 0 open P2, 4 controlled limitations. `PASS` for
WP-003 neutral job-shop control at Verification L2 only.
