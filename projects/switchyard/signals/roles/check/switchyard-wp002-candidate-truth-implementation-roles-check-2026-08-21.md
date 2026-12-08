---
skill: roles-check
topic: switchyard-wp002-candidate-truth-implementation
date: 2026-08-21
roles_used: 8
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# SWITCHYARD WP-002 Candidate Truth Implementation Roles Check

## Artifact Identification and Role Selection

Artifact: WP-002 Rust/model/tests plus Pulse 06; type: code implementation.
Domain signals: exact scheduling predicates, finite capacity profiles, result
truth, replay, limits/cancellation, custody, and authority. All eight installed
roles were selected.

## Review

### Scheduling Researcher

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | A reference-only result could miss candidate content changed under the same identity. | P2 | Result/replay bond | Fixed with a normalized immutable candidate snapshot and content-aware replay. |
| 2 | Candidate violation must remain distinct from model infeasibility and no repair. | P3 | Outcome enum | Preserved by the closed six-class WP-002 enum. |
| 3 | Hard predicates and objectives must not be blended. | P3 | Typed admission | Exactly six hard families execute; no objective evaluator exists. |

### Rail Capacity Planner

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Adjacent-only resource comparison could omit a long activity conflicting with multiple later activities. | P2 | Exclusive resource | Fixed with a bounded release-before-acquire active-set sweep over every conflicting pair. |
| 2 | Precedence and separation arithmetic must remain exact and fail closed. | P3 | Admission/checker | Payload range is admitted; derived overflow returns internal failure. |
| 3 | Rail headway, path, connection, and allocation policy remain adapter-owned. | P3 | Scope | No rail vocabulary, standard, or authority surface was added. |

### Aviation Slot Coordinator

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Static capacity represented by an empty profile weakens the reviewed horizon-coverage invariant. | P2 | Resource normalization | Fixed by normalizing static capacity to one exact horizon segment. |
| 2 | Capacity transitions need exact half-open boundary behavior. | P3 | Cumulative sweep | Release-before-acquire sweep and a zero-capacity boundary fixture pass. |
| 3 | Fairness, historic rights, new entry, and slot allocation remain external. | P3 | Authority | Result posture is analytical-only; no coordinator decision exists. |

### Disruption Operations Lead

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Built-in candidate invariants were not charged to the checked-item limit. | P2 | Limits | Fixed by checked counting of supplied and required structure before family truth. |
| 2 | Cancellation sampling had to occur before each 1,024th record. | P3 | Cancellation | Fixed to one-based ordinals; family/result checkpoints remain deterministic. |
| 3 | A post-bond signal must not erase completed truth. | P3 | Result bond | Retained fixture proves the qualified result remains feasible. |

### Safety and Authority Guardian

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Feasible output lacked a typed non-authority field at the public result surface. | P2 | Result posture | Fixed with analytical-only/no-operational-authority posture on every result. |
| 2 | Incomplete/failure results must not claim complete evaluation. | P3 | Evaluation posture | Qualified and unqualified postures are distinct and tested. |
| 3 | No result may imply safety, approval, dispatch, signalling, or air-traffic control. | P3 | Surface inspection | No such enum, function, adapter, or claim exists. |

### Rust Systems Engineer

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Unchecked aggregate segment counts could theoretically wrap before limit comparison. | P2 | Admission/checker limits | Fixed with checked folds and fail-closed overflow handling. |
| 2 | Per-violation reference truncation could silently present incomplete evidence. | P3 | Violation retention | Overflow now downgrades the evaluation to incomplete before bonding truth. |
| 3 | Exact sweeps, deterministic collections, warnings, and package direction need verification. | P3 | Implementation | BTree collections, checked arithmetic, std-only graph, tests, and strict Clippy pass. |

### Scope Keeper

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | The implementation could drift into unsupported advanced families or stronger outcomes. | P2 | Public surface | Fixed/verified as six families and six outcomes only. |
| 2 | Repository/package descriptions must not keep claiming that no candidate checker exists. | P3 | README/manifest | Fixed to describe supplied-candidate checking while preserving every later boundary. |
| 3 | Pulse 06 must not claim core L2 completion. | P3 | Pulse receipt | Independent oracle, mutation/fuzz, platforms, and closeout remain Pulse 07. |

### Source Custody Auditor

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Results needed explicit custody posture and the complete accepted revision inventory. | P2 | Evidence bonds | Fixed with inherited-basis custody plus exact sorted artifact references. |
| 2 | Result assumptions must remain visible even when qualification is absent. | P3 | Result contract | Fixed with result-level typed assumptions for every outcome. |
| 3 | Fixtures must contain no operational or restricted source material. | P3 | Tests | All values and identities are invented and synthetic. |

## Synthesis

Roles reviewed: 8

P1 blockers: 0 | P2 issues: 8 | P3 notes: 16

Verdict: APPROVED-WITH-CONDITIONS

Top finding: exact candidate truth requires content-level candidate and
accepted-artifact bonds; matching only the scenario/candidate references is
not sufficient replay evidence.

Cross-role consensus: the code may proceed as a bounded, std-only analytical
candidate checker after the bond, sweep, counter, capacity-profile, posture,
and overflow fixes; core L2 and every stronger/domain claim remain open.

## Amendments Applied

1. Added complete candidate/basis/replay and assumption/custody/authority bonds.
2. Reworked exclusive/cumulative checking and static capacity into exact,
   bounded release-before-acquire sweeps with fail-closed evidence caps.
3. Charged structural invariants to limits, corrected cancellation ordinals,
   and retained all six primary-class downgrade fixtures.

All P2 findings are fixed. P3 findings are fixed or explicitly assigned to
Pulse 07 and later adopter/domain packages. Fixed point: `pass_with_risk` for
Pulse 06 implementation only.
