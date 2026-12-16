# SWITCHYARD membership and acceptance

This host-owned record points to the [project entry point](../switchyard/README.md).
The project panel owns its verification and readiness decisions.

| Requirement | Fixture and steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Run the retained synthetic workcell control in `wp003_neutral_control`. | The checker identifies candidate-local saturation with exact evidence. | Three simultaneous units exceeded a limit of two over the half-open interval [10, 20). The objective was unevaluated and the result remained analytical. |
| One failure and recovery | Compare the omitted-operation case in `wp003_neutral_control` with the valid supplied candidate in `wp002_candidate_truth`. | The omitted operation is invalid and the valid candidate is fully qualified. | The omission returned `InvalidInputOrModel` and `Unqualified` with no constraint violations. The complete valid candidate passed. |

Tested revision: NETWORK `e0e6248cd4bf46ba3427c5d404fb68ebc0052d0a`.
Reviewer and review date: Automated native fixture replay, December 16, 2026 UTC.
Decision and open evidence: From `projects/switchyard`, `cargo +1.85.0 test --locked --all-targets --all-features` passed 52 tests. The same suite passed on 1.95.0. On 1.85.0, `cargo +1.85.0 test --release --locked --all-features --test oracle_domain --test wp002_campaigns -- --ignored` passed the 462,484-case oracle campaign and both 100,000-case campaigns. The fixtures establish candidate-check behavior under the documented controls.
