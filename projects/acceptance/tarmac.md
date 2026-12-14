# TARMAC membership and acceptance

Use the [shared launcher](https://giodl73-repo.github.io/NETWORK/?portfolio=network&project=TARMAC)
or the [standalone workbench](https://giodl73-repo.github.io/NETWORK/workbenches/tarmac/).
The [project README](../tarmac/README.md) describes the two analysis tasks.

| Requirement | Fixture and steps | Observed outcome |
|---|---|---|
| Observed source replay | From `projects/tarmac`, run `cargo run --locked -p tarmac-web --bin tarmac-browser -- fixtures/bts-query-recent.json`. | Exit 0. The frozen 2024 and 2026 BTS rows contain 4,714,957 and 4,728,732 flight operations respectively. |
| CLI failure and recovery | Run the command with `fixtures/missing-query.json`, then restore the documented fixture path. | Exit 2 with a missing-file diagnostic, then exit 0. |
| Workbench startup and primary task | Open TARMAC in the launcher at 390 CSS pixels. Run the Cedar reset comparison and community-route loss. | Readiness follows the downloadable comparison. The fixture loses the graph path to the hub. Flight schedules remain unassessed. |
| Workbench failure and recovery | Force a WebAssembly request failure, retry by keyboard, submit invalid graph JSON, and reset. | The launcher reports the startup failure. Retry restores the baseline. Invalid input clears the stale export, and reset reproduces the original JSON bytes. |

Run `cargo test --locked --workspace --all-targets` for the native suite.
Build and verify the browser release with `python tools/build-pages.py`,
`npm ci`, `npx playwright install chromium`, and `npm test`.
The [embedded test](../tarmac/tests/browser/launcher-readiness.spec.js)
covers the readiness signal. The
[published provenance](https://giodl73-repo.github.io/NETWORK/workbenches/tarmac/provenance.json)
identifies the staged source revision.

Automated and AI-assisted review on 2026-12-14 used the published WASM with
the candidate launcher and graph client before release. The readiness signal
covers the synthetic route graph. The separate BTS comparison has its own
source custody and native to WASM parity checks.
