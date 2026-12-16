# SLATE membership and acceptance

Open the [shared launcher](https://giodl73-repo.github.io/NETWORK/?portfolio=network&project=SLATE)
or the [standalone workbench](https://giodl73-repo.github.io/NETWORK/workbenches/slate/).
The [project README](../slate/README.md) describes the NCES query and the synthetic handoff graph.

| Check | Fixture and observed outcome |
|---|---|
| Native source replay | From `projects/slate`, run `cargo run --locked -p slate-web --bin slate-browser -- fixtures/nces-query-us.json`. The command returned exit 0 and scoped the US total to the 50 states and DC. |
| Native failure and recovery | The command returned exit 2 with a missing fixture and exit 0 after restoring the documented path. |
| Mobile startup and primary task | The embedded Cedar comparison signals readiness when the export is available. The handoff-loss fixture disconnects the destination and leaves staffed instruction unassessed. |
| Mobile recovery | A failed WebAssembly fetch reaches the launcher. Keyboard retry restores the comparison. Invalid input disables the stale export, and reset restores the original JSON bytes. |

Run `cargo test --locked --workspace --all-targets`, `python tools/build-pages.py`,
`npm ci`, `npx playwright install chromium`, and `npm test` to reproduce.
The [embedded test](../slate/tests/browser/launcher-readiness.spec.js) exercises
the graph readiness signal. The [published provenance](https://giodl73-repo.github.io/NETWORK/workbenches/slate/provenance.json)
records the staged revision. Automated and AI-assisted review on 2026-12-14
used the published WASM with the candidate launcher and client. The NCES
query has independent source custody and native-to-WASM parity tests.

## Live acceptance replay

| Requirement | Fixture and steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Compare the included Cedar school-service handoff scenario. | Current and baseline match on the synthetic fixture. | The downloaded comparison identified a synthetic fixture and its two results matched. |
| One failure and recovery | Submit an empty comparison object, then reset. | The workbench rejects the invalid comparison and clears stale results. | It hid the results and disabled download. Reset restored the baseline bytes. |

Tested revision: NETWORK `e0e6248cd4bf46ba3427c5d404fb68ebc0052d0a`, identified by the [runtime receipt](https://giodl73-repo.github.io/NETWORK/workbenches/slate-runtime.json).
Reviewer and review date: Automated Playwright Chromium replay, December 16, 2026 UTC.
Decision and open evidence: The public fixture passed at 390 × 844 and 1280 × 900 CSS pixels. Forcing a WASM startup failure through the launcher disabled export. Keyboard retry restored the exact standalone download. The public entry page and WASM matched the receipt. Reproduce with TRACKER's `scripts/check-workbench-ux.cjs`. This replay covers the documented fixture. The project panel owns model validation and downstream use.
