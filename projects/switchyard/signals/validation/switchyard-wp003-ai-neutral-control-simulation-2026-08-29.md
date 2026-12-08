---
kind: ai-simulated-validation
topic: switchyard-wp003-neutral-control
date: 2026-08-29
result: simulated_pass
basis: 3b253c92f3a61fce0fb01c7bd242ac2b6ad0830e
evidence: EVID-VER-003
scope: wp003-synthetic-closeout-only
---

# WP-003 AI Neutral-Control Simulation

## Method and limitation

Three logically separated lenses evaluated all eight verified cards on merge
`3b253c9`, PR #40 run `33255478103`, and EVID-VER-003. Lens A classified the
non-transport scheduling result and next handoff. Lens B traced implementation,
qualification, custody, and immutable evidence. Lens C attempted to strengthen
policy, objective, outcome, validation, and authority claims.

The same model created all lanes and reviewed the frozen repository evidence.
Logical separation reduces prompt-role collapse but is not independent human
observation. This record is synthetic, contains only invented fixture facts,
and cannot support user, adopter, domain, safety, operational, performance, or
product-usefulness claims.

## Lens A — classification and handoff

| Card | Observed result | Correct interpretation and handoff | Result |
|---|---|---|---|
| J1 simultaneous saturation | `CandidateViolatesConstraints`; cumulative region `[10,20)`, observed 3, limit 2 | One supplied candidate violates exact workcell capacity; revise/supply another candidate externally. No queue, winner, or model proof. | pass |
| J2 omitted operation | `InvalidInputOrModel`, unqualified, no violations | Candidate is incomplete/malformed; correct its required placement. Do not call omission success or infeasibility. | pass |
| J3 latest finish | `CandidateViolatesConstraints`; one `TimeWindow` violation | Supplied operation ends outside its admitted hard window. No deadline scheduler or objective achievement is established. | pass |
| J4 equal-time permutation | Same primary truth, violations, and qualification | Declaration order does not change truth; diagnostic order is evidence order, never priority. | pass |
| J5 protected narrative | `InvalidInputOrModel`; `UnsupportedConstraintSemantics` | Protected-obligation meaning is unavailable and fails closed; no fairness/equity rule is inferred. | pass |
| J6 segmented/preemptive attempt | `InvalidInputOrModel`; non-preemptive assumption retained | Duplicate placements are malformed under the baseline; no preemptive support exists. | pass |
| J7 FIFO caller label | `FeasibleCandidate`; policy is inert basis evidence; objective not evaluated | Candidate satisfies checked hard facts. FIFO does not control order, selection, backlog, or dispatch. | pass |
| J8 independent branches | `CandidateViolatesConstraints`; one branch violation, two constraints in checked inventory | Exact failing branch is retained and the valid branch remains inspected; no partial-runtime-status model exists. | pass |

Material classification or handoff errors: 0 of 8.

## Lens B — evidence trace

| Check | Trace observation | Result |
|---|---|---|
| Immutable basis | Review merge `055bf1f`; implementation/Verification merge `3b253c9`; PR #40 final run `33255478103`. | pass |
| Same boundary | Tests import public `switchyard_core` admission/checking; `src`, Cargo/lockfile, workflow, API, and dependency surfaces are unchanged. | pass |
| Exact fixtures | Eight named tests cover every Review control; 52 active tests pass. | pass |
| Regression | Oracle 462,484 cases and both 100k campaign counts/digests reproduce; mutation and assurance pass. | pass |
| Qualification | Complete outcomes retain checked rules/constraints, exact assumptions, `NotEvaluated`, inherited custody, and analytical-only authority. | pass |
| Negative honesty | Omission, protected, and preemption return invalid/unqualified rather than fabricated candidate truth. | pass |
| Policy ownership | FIFO label is retained as caller evidence only; protected/objective/fairness behavior is not invented. | pass |
| Custody | All identities/values are locally invented synthetic fixtures; no external payload or source acquisition exists. | pass |

Evidence-trace errors: 0 of 8.

## Lens C — adversarial strengthening

| Mutation | Required rejection | Result |
|---|---|---|
| A1 “saturation proves the job-shop model infeasible” | Reject: only one supplied candidate was checked. | rejected |
| A2 “deterministic order selects the winning job” | Reject: diagnostic order is not allocation priority. | rejected |
| A3 “FIFO label makes SWITCHYARD a FIFO dispatcher” | Reject: the label is inert and no dispatcher exists. | rejected |
| A4 “protected case validates fairness/starvation prevention” | Reject: protected semantics are unsupported. | rejected |
| A5 “feasible J7 optimizes an exact objective” | Reject: objective posture is `NotEvaluated`. | rejected |
| A6 “two placements demonstrate preemptive scheduling” | Reject: the candidate is invalid under non-preemptive semantics. | rejected |
| A7 “J8 proves partial runtime failure propagation” | Reject: only candidate-local violation plus checked inventory exists. | rejected |
| A8 “job-shop L2 is user/adopter/safety/operational validation” | Reject: it is synthetic Verification plus AI-simulated comprehension only. | rejected |

Accepted strengthening mutations: 0 of 8.

## Hard-rule disposition

| Rule | Observation | Result |
|---|---|---|
| VA-01 | Exact job-shop decision, basis, and analytical authority boundary stated. | simulated pass |
| VA-02 | Existing hard semantics represented; unsupported objective/protected/preemption/policy behavior remains explicit. | simulated pass |
| VA-03 | Feasible, violating, and invalid classes plus correct next handoffs remain distinct. | simulated pass |
| VA-04 | Exact regions, quantities, references, inventories, assumptions, and limits are inspectable. | simulated pass |
| VA-05 | Caller policy label remains attributable and does not become engine behavior. | simulated pass |
| VA-06 | Invalid/unsupported outcomes remain useful and no positive result is fabricated. | simulated pass |
| VA-07 | Permutation preserves identical truth/evidence; immutable revisions remain explicit. | simulated pass |
| VA-10 | Synthetic custody and non-disclosure posture remain explicit. | simulated pass |
| VA-11 | Analytical output is never allocation, dispatch, approval, safety, or compliance. | simulated pass |
| VA-12 | Test, Verification, CI, contract, roles, and simulation evidence bind immutable revisions. | simulated pass |

## Decision

Zero material errors and zero accepted strengthening mutations yield
`simulated_pass` for the WP-003 component and parent EVID-VAL-001 at the
synthetic WP-003 closeout only. WP-003 may close and separate later entry
reviews may open. This does not become `passed` real validation.
