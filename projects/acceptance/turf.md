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
