# TERRAIN membership and acceptance

This host-owned record points to the [project entry point](../terrain/README.md).
The project panel owns its verification and readiness decisions.

| Requirement | Fixture and steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | From `projects/terrain`, run `cargo run --locked -p terrain-cli -- sample-audit`. | The CLI audits the bundled sample and reports both territories. | Exit 0, status pass. North and south each contained three sites with demand 31.0. |
| One failure and recovery | Run `cargo run --locked -p terrain-cli -- unsupported-command`, then rerun `sample-audit`. | The bad command is rejected and the intended audit succeeds after correction. | Exit 2 with an unknown-command diagnostic, then exit 0 with the audit above. |
| Workbench startup and primary task | Open TERRAIN in the shared launcher, then open the standalone URL at 390 CSS pixels. Increase the territory count by keyboard. | The launcher reports engine readiness. The planner shows four result rows and exports a GeoJSON FeatureCollection. | Passed the public Playwright run. |
| Workbench failure and recovery | Replace the CSV with invalid text, submit by keyboard, then restore the original CSV and submit again. | Keep the invalid draft visible, disable export during the failed state, and recover the same four-territory output after correction. | Passed. The recovered GeoJSON matched the pre-failure download byte for byte. |

Tested revision: NETWORK `0b3a700cfc289337c9edcc649e7862bc47cc3231`.
The deployed [build manifest](https://giodl73-repo.github.io/NETWORK/workbenches/terrain/BUILD-MANIFEST.json)
reports tree `fa8b9519bc4ec90d8c149051f853349aae34be7b`, which matches the
TERRAIN tree at that NETWORK revision.

Environment and tool versions: Rust 1.98.0 for local CLI validation. The
deployed manifest lists Rust 1.95.0 and wasm-bindgen 0.2.127. Chromium through
Playwright 1.63.0 at 390 by 844 CSS pixels for the live checks. Reproduce from
TRACKER with `node scripts/check-workbench-ux.cjs <path-to-playwright>`.

Reviewer and review date: Automated portfolio check, 2026-12-13.

Decision and open evidence: CLI audit and public browser fixture passed.
`cargo fmt --check`, `cargo test --locked --workspace` (46 tests), and parsing
the `sample-svg` output also passed. This pulse leaves share-link and
deployment-build validation to the existing release gate.
