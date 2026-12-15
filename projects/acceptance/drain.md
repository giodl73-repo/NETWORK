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

## Live replay on the current host

At NETWORK `fb23ecb0649e6dbc0dac31d7bb1db58dbc48b1f1`, Chromium at 390 CSS pixels replayed the deployed
workbench in a same-origin test frame. An injected WASM download failure
reported an engine error and disabled export. Keyboard Retry restored the
ready signal and the downloadable comparison. The browser rejected invalid graph JSON and restored the exact 3,738-byte synthetic report. The native survey command rejected a missing path with exit 2 and reproduced its original output after correction.

The release staging command reconstructs provenance commit `741813198af7695771bb6b855bc89d8c1f2ea90b`
from the current project tree `a1d0c9340d9734aaeb76197fc9c22a0ce625e776`.
