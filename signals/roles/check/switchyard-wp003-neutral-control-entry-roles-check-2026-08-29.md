---
skill: roles-check
topic: switchyard-wp003-neutral-control-entry
date: 2026-08-29
roles_used: 8
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# SWITCHYARD WP-003 Neutral Control Entry Roles Check

## Artifact Identification and Role Selection

Artifact: WP-003 implementation-entry Review and Pulse 03. Type: bounded
implementation authorization. Domain signals: scheduling neutrality, exact
candidate truth, unsupported policy/objective semantics, test architecture,
synthetic custody, validation inheritance, and operational authority. All eight
installed roles apply.

## Review

### Scheduling Researcher

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | The Work Package phrase “exact objectives” could invite an objective evaluator absent from the WP-002 contract. | P2 | Exact scenario disposition | Fixed: `ObjectivePosture::NotEvaluated` is mandatory; the control proves no silent objective and any positive objective waits for a VTRACE amendment. |
| 2 | Saturation of one supplied candidate cannot establish model infeasibility. | P3 | Simultaneous saturation | Candidate-local violation and prohibited stronger claims are explicit. |
| 3 | A hidden scenario-specific checker would make neutrality circular. | P3 | Authorized surface / L2 | Every fixture traverses production admission/checking; contract simulation checks for substitutes. |

### Rail Capacity Planner

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | A control using trains, paths, passengers, or rail policy would not prove a neutral shared boundary. | P2 | Neutral vocabulary | Fixed: only generic job/operation/resource/time/capacity terms are admitted; transport dependence blocks WP-003. |
| 2 | Equal-time diagnostic order must not become allocation priority. | P3 | Permutation control | Same truth/order is required and priority inference is prohibited. |
| 3 | Protected-service posture cannot be inferred from a narrative label. | P3 | Protected control | Only an identical existing hard predicate may be checked; otherwise the case is unsupported. |

### Aviation Slot Coordinator

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Candidate checking could be misread as allocation, coordination, or slot denial. | P2 | Prohibited claims | Fixed: the Review denies allocation/approval and keeps WP-004/005 plus adopter gates separate. |
| 2 | A caller policy label cannot create fairness or historic-right behavior. | P3 | Queue-policy control | Labels remain inert existing qualification or fail unsupported. |
| 3 | WP-003 supplies no evidence for TARMAC adoption. | P3 | Successor boundary | Explicit non-inheritance retained. |

### Disruption Operations Lead

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | “Independent branch failure” could invent a partial-runtime-status or task-failure propagation model. | P2 | Independent branches | Fixed: existing primary outcomes remain unchanged; checked inventory retains inspected branches and only candidate-local violations are reported. |
| 2 | Cancellation and limits must retain WP-002 precedence. | P3 | Supporting corpus | Existing boundaries are included without new runtime cancellation sources. |
| 3 | Preemption cannot be simulated through multiple placements. | P3 | Undeclared preemption | Segmented/duplicate placement is rejected under the non-preemptive baseline. |

### Safety and Authority Guardian

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | `simulated_pass` or job-shop L2 could be inherited as product, domain, safety, or operational validation. | P2 | Entry basis / L2 exit | Fixed with explicit entry-only use, separate WP-003 evidence component, and non-inheritance through every later gate. |
| 2 | Feasibility, optimality, approval, dispatch, and safety claims remain unavailable. | P3 | Prohibited claims | Enumerated as prohibited. |
| 3 | Later packages require separate entry. | P3 | Stop rule | WP-003 stops after job-shop L2. |

### Rust Systems Engineer

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | A “test-only builder” could leak into `src`, public API, a new crate, dependencies, or a harness. | P2 | Physical surface | Fixed: only test/support Rust and evidence are authorized; production, manifest, lockfile, exports, serialization, installation, and new package surfaces are prohibited. |
| 2 | Fixtures must compose the existing public boundary rather than duplicate production logic. | P3 | Same-boundary rule | Explicitly required and independently simulated at closeout. |
| 3 | Existing CI assurance must not be narrowed for a docs/test change. | P3 | L2 exit | All current L1, policy, oracle/100k, and mutation gates remain required. |

### Scope Keeper

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | WP-003 could become an accidental scheduler, queue product, comparison layer, or public harness. | P2 | Authorized/prohibited surface | Fixed by supplied-candidate-only tests, no production change, and explicit deferral to WP-006..011/WP-008. |
| 2 | The Review must authorize one deliverable only. | P3 | Wave | Pulse 03 is documentation/review only; Pulse 04 is separate implementation. |
| 3 | WP-004 and later work cannot share the WP-003 changeset. | P3 | Stop rule | Separate entry and changeset are mandatory. |

### Source Custody Auditor

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | A neutrality corpus could accidentally embed external, licensed, personal, or operational scheduling data. | P2 | Fixture custody | Fixed: every identity and value is invented, unmistakably synthetic, locally authored, and subject to custody/leakage checks. |
| 2 | Synthetic evidence cannot be presented as observed deployment evidence. | P3 | Evidence result | WP-003 L2 is a control result, not adopter/product validation. |
| 3 | No source acquisition is authorized. | P3 | Boundary | Source Plan reopening remains required for any external material. |

## Synthesis

Roles reviewed: 8

P1 blockers: 0 | P2 issues: 8 fixed | P3 notes: 16 fixed or assigned

Verdict: `APPROVED-WITH-CONDITIONS`

Top finding: WP-003 is valuable only as a falsifiable neutrality control over
the existing checker; adding missing objective, fairness, protected, queue, or
runtime semantics would invalidate the control rather than improve it.

Cross-role consensus: authorize invented test/support fixtures on the immutable
same boundary, retain exact unsupported states and non-authority labels, and
stop after job-shop L2.

## Amendments Applied

1. Narrowed “exact objectives” to mandatory `NotEvaluated` posture and a future
   amendment for any positive objective semantics.
2. Fixed the exact disposition of all eight saturation/policy controls without
   adding a queue, preemption, protected-obligation, or partial-status model.
3. Prohibited production/API/dependency changes and made same-boundary contract
   simulation plus existing full CI mandatory for closeout.

All P2 findings are fixed. P3 findings are fixed or assigned to WP-003 L2 and
named later gates. Fixed point: `pass_with_risk` for WP-003 test-only entry.
