# SWITCHYARD membership and acceptance

This host-owned record points to the [project entry point](../switchyard/README.md).
The project panel owns its verification and readiness decisions.

| Requirement | Fixture and steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Run the retained synthetic workcell control in `wp003_neutral_control`. | The checker identifies candidate-local saturation with exact evidence. | Three simultaneous units exceeded a limit of two over the half-open interval [10, 20). The objective was unevaluated and the result remained analytical. |
| One failure and recovery | Compare the omitted-operation case in `wp003_neutral_control` with the valid supplied candidate in `wp002_candidate_truth`. | The omitted operation is invalid and the valid candidate is fully qualified. | The omission returned `InvalidInputOrModel` and `Unqualified` with no constraint violations. The complete valid candidate passed. |

Tested revision: NETWORK `e0e6248cd4bf46ba3427c5d404fb68ebc0052d0a`.
Reviewer and review date: Automated native fixture replay, December 16, 2026.
Decision and open evidence: From `projects/switchyard`, `cargo +1.95.0 test --locked --all-targets --all-features` passed 52 tests. The documented Rust 1.85.0 install failed during extraction, so this replay uses 1.95.0. The three ignored campaigns and a minimum-toolchain replay remain outside this result.
