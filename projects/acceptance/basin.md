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
