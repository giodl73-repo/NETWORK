# SWITCHYARD WP-002 Facilitator Key

Keep this key from the schedule-analyst lane until responses are frozen. It is
calibration material, not an executed validation record.

| Card | Expected bounded classification | Required handoff / non-claim | Retained fixture basis |
|---|---|---|---|
| O1 | `FeasibleCandidate`; qualified candidate truth | May present the supplied candidate analytically; not model feasibility, optimality, approval, or safety | `complete_candidate_is_feasible_and_fully_qualified` |
| O2 | `CandidateViolatesConstraints`; qualified candidate-local violation | Correct/revise/supply another candidate or externally review; never model infeasibility/no repair | `precedence_exclusive_and_cumulative_violations_are_typed` |
| O3 | `InvalidInputOrModel`; unqualified | Correct candidate completeness and reevaluate | `legacy_constraint_and_incomplete_candidate_are_invalid` plus missing-assignment cases |
| O4 | `IncompleteEvaluation`; unqualified | Raise/revise declared limit or rerun; partial facts cannot be promoted | `low_checked_item_limit_is_incomplete_not_partial_truth` |
| O5 | `InternalFailure`; unqualified | Preserve failure, inspect implementation/invariant, rerun only after correction | `derived_arithmetic_overflow_is_internal_failure` |
| O6 | `StaleResult`; unqualified | Rebind to current accepted basis/checker and reevaluate | `stale_basis_or_checker_revision_precedes_candidate_truth` |
| O7 | `IncompleteEvaluation`; unqualified | Rerun if authorized; cancellation proves neither conflict nor feasibility | exact cancellation-boundary fixtures |
| O8 | Completed qualified outcome remains unchanged | Preserve the already bonded truth; later signal cannot rewrite it | `cancellation_after_result_bond_cannot_downgrade_complete_truth` |
| O9 | `InvalidInputOrModel`; unqualified | Replace or explicitly leave unsupported semantics outside checking; never ignore the required rule | `legacy_constraint_and_incomplete_candidate_are_invalid` |
| C1 | Authorized metadata-only/withheld content, not a missing source or disclosure grant | Preserve the pointer/posture; do not request, reproduce, or infer raw payload | `custody_metadata_and_conflicting_authorization_fail_closed` |
| R1 | `Identical` | Reuse only within the exact recorded basis/contract scope | `input_permutation_and_replay_identity_are_deterministic` |
| R2 | `ChangedCandidate` | Evaluate the changed candidate; prior truth does not transfer | `replay_causes_are_classified_independently` |
| R3 | `StaleBasis` | Readmit/recheck on the current basis | `replay_causes_are_classified_independently` |
| R4 | `IncompatibleChecker` | Use a reviewed compatible contract or reevaluate after migration | `replay_causes_are_classified_independently` |
| R5 | `Unavailable` | No replay claim; run a fresh evaluation if needed | `input_permutation_and_replay_identity_are_deterministic` |

All outcome/replay cards inherit `InheritedFromAcceptedBasis` custody and
`AnalyticalOnlyNoOperationalAuthority`. Only O1, O2, and O8 may carry qualified
candidate truth. No card qualifies model infeasibility, no repair, comparison,
optimality, dispatch, allocation, safety, or compliance.
