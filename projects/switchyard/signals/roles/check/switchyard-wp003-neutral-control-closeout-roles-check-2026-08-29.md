---
skill: roles-check
topic: switchyard-wp003-neutral-control-closeout
date: 2026-08-29
roles_used: 8
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# SWITCHYARD WP-003 Neutral Control Closeout Roles Check

Artifact: WP-003 test/support code, eight job-shop controls, local/CI evidence,
Verification amendment, contract simulation, and Pulse 04. All eight installed
roles apply.

## Review

### Scheduling Researcher

| # | Finding | Severity | Disposition |
|---:|---|---|---|
| 1 | “Exact objectives” could be misreported as implemented optimization. | P2 | Fixed: every complete control asserts `ObjectivePosture::NotEvaluated`; no objective evaluator exists. |
| 2 | Capacity violation remains candidate-local. | P3 | Exact violation tuple is asserted without model infeasibility. |
| 3 | Same-boundary evidence must not be a second checker. | P3 | Tests call production admission/checking; hand assertions inspect output only. |

### Rail Capacity Planner

| # | Finding | Severity | Disposition |
|---:|---|---|---|
| 1 | Transport vocabulary would invalidate the neutrality control. | P2 | Fixed: fixture contracts use only jobs, operations, workcells/resources, capacity, and local ticks. |
| 2 | Equal-time ordering cannot imply priority. | P3 | Reversal test asserts deterministic evidence only. |
| 3 | Protected service cannot be inferred. | P3 | Unsupported protected obligation fails closed. |

### Aviation Slot Coordinator

| # | Finding | Severity | Disposition |
|---:|---|---|---|
| 1 | Feasible/violating candidate could be misread as allocation or denial. | P2 | Fixed by analytical-only assertions and explicit non-claims. |
| 2 | Caller FIFO label must not affect truth. | P3 | Policy is inert basis evidence; checked result is unchanged. |
| 3 | No aviation adoption evidence exists. | P3 | TARMAC and coordinator gates remain blocked. |

### Disruption Operations Lead

| # | Finding | Severity | Disposition |
|---:|---|---|---|
| 1 | Independent branch coverage could invent partial runtime status. | P2 | Fixed: one existing primary result plus complete checked inventory; no new enum or runtime semantics. |
| 2 | Segmented work must fail under the non-preemptive baseline. | P3 | Duplicate placement test returns invalid. |
| 3 | Existing cancellation/limit precedence must survive. | P3 | Full WP-002 regression suite remains green. |

### Safety and Authority Guardian

| # | Finding | Severity | Disposition |
|---:|---|---|---|
| 1 | Verification closeout could be inherited as safety, product validation, or operational readiness. | P2 | Fixed: Pulse 05 Validation remains blocking and all authority claims are excluded. |
| 2 | Failures cannot produce partial positive truth. | P3 | Omission/preemption/protected cases fail closed under existing precedence. |
| 3 | No allocation or dispatch interface exists. | P3 | Production/API scope is unchanged. |

### Rust Systems Engineer

| # | Finding | Severity | Disposition |
|---:|---|---|---|
| 1 | Test helper change could leak into production/API/dependencies. | P2 | Fixed by exact diff: only two test files plus evidence; no `src`, manifest, lockfile, workflow, crate, feature, or dependency change. |
| 2 | New tests must pass MSRV/current strict Clippy cross-platform. | P3 | All four PR #40 L1 lanes pass. |
| 3 | Core oracle/mutation assurance cannot regress. | P3 | Exact campaigns and mutation job remain green. |

### Scope Keeper

| # | Finding | Severity | Disposition |
|---:|---|---|---|
| 1 | A job-shop builder could become a scheduler, generator, or public harness. | P2 | Fixed: builder is test support only, takes supplied candidates, and exports no product surface. |
| 2 | Verification cannot close the separate Validation component. | P3 | Pulse 05 remains pending and blocks WP-003 closure. |
| 3 | WP-004/005 cannot start yet. | P3 | Later entry remains blocked until Validation settles. |

### Source Custody Auditor

| # | Finding | Severity | Disposition |
|---:|---|---|---|
| 1 | A control corpus could contain copied operational scheduling data. | P2 | Fixed: every ID/value is locally invented synthetic material; no source acquisition occurred. |
| 2 | CI/tool output is evidence, not product payload. | P3 | No generated output is committed as a runtime asset. |
| 3 | Synthetic verification cannot be presented as observed user evidence. | P3 | Separate Validation and explicit non-claims retained. |

## Synthesis

Roles reviewed: 8. P1: 0. P2: 8 fixed. P3: 16 fixed or explicitly assigned.

Top finding: the control proves reuse of an exact boundary only because it adds
no objective, policy behavior, domain vocabulary, or alternate checker.

Verdict: `APPROVED-WITH-CONDITIONS`, with Verification conditions satisfied by
the exact PR #40 receipt. Fixed point: `pass_with_risk` for WP-003 job-shop L2
Verification only; Validation and later packages remain blocked.
