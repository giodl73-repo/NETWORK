# BASIN membership and acceptance

[BASIN's project README](../basin/README.md) records its source and model scope.
Use the [shared launcher](https://giodl73-repo.github.io/NETWORK/?portfolio=network&project=BASIN)
or the [standalone workbench](https://giodl73-repo.github.io/NETWORK/workbenches/basin/).
The project panel owns its verification and readiness decisions.

| Requirement | Fixture and steps | Observed outcome |
|---|---|---|
| Observed source replay | From `projects/basin`, run `cargo run --locked -p basin-web --bin basin-browser -- fixtures/usgs-query-annual.json`. | Exit 0. The Lees Ferry fixture returned 365 and 366 approved daily values for water years 2023 and 2024. |
| CLI recovery | Run the same command with `fixtures/missing-query.json`, then restore the annual fixture path. | Exit 2 with a missing-file diagnostic, then exit 0. |
| Workbench startup and primary task | Open BASIN from NETWORK at 390 CSS pixels. Run the Cedar reset comparison and the backup-link loss scenario. | The ready message followed an exportable graph comparison. The remaining rating fell from 300 to 0 acre-feet in the fictional graph. |
| Workbench failure and recovery | Force an engine download failure and retry by keyboard. Submit invalid graph JSON and reset. | The launcher reported the startup failure. Retry produced the baseline, invalid input hid the stale result and disabled download, and reset reproduced the original JSON byte for byte. |

Reproduce the Rust checks with `cargo test --locked --workspace --all-targets`
and the local browser build with `python tools/build-pages.py`, `npm ci`,
`npx playwright install chromium`, and `npm test`. The
[embedded test](../basin/tests/browser/launcher-readiness.spec.js) covers
the readiness protocol. The
[published build record](https://giodl73-repo.github.io/NETWORK/workbenches/basin/provenance.json)
identifies the staged source revision for the live workbench.

Reviewer and review date. Automated checks and AI-assisted portfolio
review, 2026-12-14. Candidate launcher validation used the published BASIN
WASM with the proposed launcher and graph client files. The readiness
message covers the Cedar graph. The frozen USGS query has its own
independent native and browser parity checks.

## Live acceptance replay

| Requirement | Fixture and steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Compare the included water-supply scenario. | Current and baseline match on the synthetic fixture. | The downloaded comparison identified a synthetic fixture and its two results matched. |
| One failure and recovery | Submit an empty comparison object, then reset. | Reject the invalid comparison and clear stale results. | The workbench hid the results, disabled download, and restored the baseline bytes on reset. |

Tested revision: NETWORK `e0e6248cd4bf46ba3427c5d404fb68ebc0052d0a`, identified by the [runtime receipt](https://giodl73-repo.github.io/NETWORK/workbenches/basin-runtime.json).
Reviewer and review date: Automated Playwright Chromium replay, December 16, 2026 UTC.
Decision and open evidence: The public fixture passed at 390 × 844 and 1280 × 900 CSS pixels. Forcing a WASM startup failure through the launcher disabled export. Keyboard retry restored the exact standalone download. The public entry page and WASM matched the receipt. Reproduce with TRACKER's `scripts/check-workbench-ux.cjs`. This replay covers the documented fixture. The project panel owns model validation and downstream use.
