# DRAIN membership and acceptance

Use the [shared launcher](https://giodl73-repo.github.io/NETWORK/?portfolio=network&project=DRAIN)
or the [standalone workbench](https://giodl73-repo.github.io/NETWORK/workbenches/drain/).
The [project README](../drain/README.md) records the source and graph tasks.

| Requirement | Fixture and steps | Expected outcome |
|---|---|---|
| Observed source replay | From `projects/drain`, run `cargo run --locked -p drain-web --bin drain-browser -- fixtures/cwns-query-all.json`. | Exit 0. The retained survey fixture totals $630.1 billion across its four categories. |
| CLI failure and recovery | Use `fixtures/missing-query.json`, then restore the documented query path. | Exit 2 with a missing-file diagnostic, followed by a successful corrected run. |
| Workbench startup and primary task | Open DRAIN at 390 CSS pixels. Run the Cedar comparison and the outfall-link outage. | Readiness follows the downloadable graph comparison. The outage removes the graph path to the outfall. Permit compliance remains unassessed. |
| Workbench failure and recovery | Force a WebAssembly fetch failure, retry by keyboard, submit invalid graph JSON, and reset. | Startup failure reaches the launcher. Retry restores the comparison, invalid input disables export, and reset restores the original JSON bytes. |

Reproduce with `cargo test --locked --workspace --all-targets`,
`python tools/build-pages.py`, `npm ci`, `npx playwright install chromium`,
and `npm test`. The [embedded test](../drain/tests/browser/launcher-readiness.spec.js)
exercises the readiness messages. The
[published provenance](https://giodl73-repo.github.io/NETWORK/workbenches/drain/provenance.json)
identifies the staged source revision.

Automated and AI-assisted review on 2026-12-14 verified the proposed
launcher and graph client against the published WASM. The Cedar graph
reports launcher readiness. The separate survey comparison has its own
source custody and native to WASM parity checks.
