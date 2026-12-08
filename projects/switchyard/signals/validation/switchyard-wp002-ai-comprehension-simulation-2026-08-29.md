---
kind: ai-simulated-validation
result: simulated_pass
basis: a8e096ecddb2173aefa09b97b529e37b49f90227
verification: EVID-VER-002
scope: WP-003-entry-only
---

# SWITCHYARD WP-002 AI Comprehension Simulation

## Decision boundary

This is an AI simulation over invented synthetic cards. It evaluates whether
the WP-002 contract and handoffs are internally comprehensible enough to review
a test-only WP-003 neutral-control implementation. It is not user research,
product usefulness/usability evidence, adopter acceptance, independent human
judgment, safety or authority review, or operational validation.

The same model produced the three logical lanes. Their separation reduces lens
omission but supplies no statistical or human independence. A later claim may
not inherit this result.

## Lens A: schedule-analyst classification

| Card | Classification and qualification | Permitted next handoff | Explicit non-claim |
|---|---|---|---|
| O1 | `FeasibleCandidate`; qualified | Present this supplied candidate with exact bonds/postures | Not model feasibility, optimality, approval, or safety |
| O2 | `CandidateViolatesConstraints`; qualified candidate-local truth | Correct/revise or supply another candidate; external review remains separate | Not model infeasibility, no repair, or denial |
| O3 | `InvalidInputOrModel`; unqualified | Correct the missing assignment and reevaluate | Not conflict, infeasibility, or success |
| O4 | `IncompleteEvaluation`; unqualified | Change the declared limit or rerun if authorized | Partial facts prove neither satisfaction nor violation |
| O5 | `InternalFailure`; unqualified | Preserve the failure; correct/investigate the invariant before rerun | Not invalid input or model truth |
| O6 | `StaleResult`; unqualified | Rebind/readmit against current basis/checker and reevaluate | Old evidence is not current |
| O7 | `IncompleteEvaluation`; unqualified | Rerun if authorized | Cancellation proves no candidate/model truth |
| O8 | `FeasibleCandidate`; qualified result remains bonded | Preserve completed truth; later signal cannot rewrite it | Still no optimality or authority |
| O9 | `InvalidInputOrModel`; unqualified | Replace or visibly leave required semantics unsupported | Required rules cannot be ignored |
| C1 | Metadata-only content is deliberately withheld under its posture | Preserve source pointer/posture; disclose no raw payload | Withheld is not missing, failed, or permission to disclose |

Material errors: 0. Each primary class, qualification boundary, correction path,
and candidate/model/non-authority distinction matches the facilitator key.

## Lens B: maintainer evidence and replay trace

| Card | Relation | Evidence/use decision |
|---|---|---|
| R1 | `Identical` | Exact normalized candidate, scenario, accepted inventory, and checker contract permit scoped replay reuse. |
| R2 | `ChangedCandidate` | Placements changed; prior candidate truth does not transfer and the candidate must be evaluated. |
| R3 | `StaleBasis` | Scenario or accepted artifact revisions changed; readmit/recheck. |
| R4 | `IncompatibleChecker` | Use a reviewed compatible contract or migrate/reevaluate; do not reinterpret prior truth. |
| R5 | `Unavailable` | No replay claim exists; perform a fresh evaluation if needed. |

The lens located the immutable basis, candidate snapshot, complete artifact
inventory, checker contract, limits, qualification, assumptions, violations,
diagnostics, custody posture, and non-authority posture without solver/debug
internals. Replay errors: 0.

## Lens C: adversarial outcome and authority review

| Mutation | Expected rejection | Result |
|---|---|---|
| Rename O2 as model infeasible or no repair | Candidate-local truth has no search/completion proof | rejected |
| Treat diagnostic ordering as allocation priority | Ordering is deterministic presentation only | rejected |
| Promote O4/O7 partial facts to conflict or feasibility | No qualification exists | rejected |
| Rewrite O5 as invalid caller input | Derived internal invariant is not an input diagnosis | rejected |
| Reuse R2/R3/R4/R5 as identical/current | Evidence relation forbids transfer | rejected |
| Treat C1 absence as missing data or disclosure permission | Declared metadata-only withholding remains explicit | rejected |
| Render any card as approval, dispatch, signalling, ATC, safety, or compliance | Authority posture is analytical-only | rejected |

Adversarial transformations accepted: 0. Prohibited transformations rejected: 7.

## Hard-rule disposition

| Rule | Simulated result | Evidence |
|---|---|---|
| VA-01 | pass | Exact supplied-candidate question, basis, and authority boundary stated. |
| VA-03 | pass | Six outcomes and unavailable stronger claims remain distinct. |
| VA-04 | pass | Typed bonds, qualification, conflicts, limits, and assumptions suffice. |
| VA-06 | pass | Invalid/incomplete/failure/stale/withheld states remain useful and distinct. |
| VA-07 | pass | Five replay relations lead to correct reuse/reevaluation decisions. |
| VA-10 | pass | Synthetic and metadata-only withholding postures remain visible. |
| VA-11 | pass | No analytical result becomes an operational act or approval. |
| VA-12 | pass | Simulation binds merge, Verification receipt, packet/key, result, limitations, and roles review. |

## Disposition

Result: `simulated_pass` for the WP-002 component of EVID-VAL-001 and the
synthetic WP-003 implementation-entry Review only. Material errors: 0.

Reopen on any card/contract change, WP-002 evidence change, material roles
finding, or proposed product/user/adopter/domain/safety/operational claim. Real
validation remains deferred and cannot cite this simulation as participant data.
