# TURF membership and acceptance

Open the [shared launcher](https://giodl73-repo.github.io/NETWORK/?portfolio=network&project=TURF)
or the [standalone market workbench](https://giodl73-repo.github.io/NETWORK/workbenches/turf/market/).
The [TURF landing page](https://giodl73-repo.github.io/NETWORK/workbenches/turf/)
continues to link to the market workbench. The [project README](../turf/README.md)
and [build instructions](../turf/browser/market/BUILD.md) define the source
and software release scope.

| Check | Fixture and observable result |
|---|---|
| Embedded startup | The launcher opens the market workbench and runs the authored synthetic CSVs. Readiness follows the downloadable report. The first demand row resolves to synthetic store `a`. |
| Recovery | Force a WASM startup failure and restart by keyboard. The launcher reports failure followed by readiness once the first report is available. |
| Input rejection and restore | Remove the stores CSV and calculate. The stale result is discarded. The current diagnostic remains downloadable and the native packet export is disabled. Reload the example and calculate to recover the original report bytes. |

The [embedded test](../turf/browser/market/tests/launcher-readiness.spec.js)
covers this workflow. The [published provenance](https://giodl73-repo.github.io/NETWORK/workbenches/turf/market/provenance.json)
records the staged commit and links to the owning NETWORK revision. The
public software archive remains subject to the existing scope manifest.

## Live acceptance replay

| Requirement | Fixture and steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Load the authored three-file market fixture and calculate by keyboard. | The first demand row resolves to the expected sample store. | The first catchment was assigned to synthetic store `a`. |
| One failure and recovery | Clear the stores CSV and calculate, then reload the example and calculate again. | Invalid input exposes a rejection report and disables the packet export. | The downloadable rejection recorded `ok: false`. Reloading the fixture restored the baseline report bytes. |

Tested revision: NETWORK `e0e6248cd4bf46ba3427c5d404fb68ebc0052d0a`, identified by the [runtime receipt](https://giodl73-repo.github.io/NETWORK/workbenches/turf-runtime.json).
Reviewer and review date: Automated Playwright Chromium replay, December 16, 2026 UTC.
Decision and open evidence: The public fixture passed at 390 × 844 and 1280 × 900 CSS pixels. Forcing a WASM startup failure through the launcher disabled export. Keyboard retry restored the exact standalone download. The public entry page and WASM matched the receipt. Reproduce with TRACKER's `scripts/check-workbench-ux.cjs`. This replay covers the documented fixture. The project panel owns model validation and downstream use.
