# ZONES membership and acceptance

Open the [shared launcher](https://giodl73-repo.github.io/NETWORK/?portfolio=network&project=ZONES)
or the [standalone workbench](https://giodl73-repo.github.io/NETWORK/workbenches/zones/).
The [project README](../zones/README.md) describes the synthetic task and
its source boundaries.

| Check | Fixture and observed outcome |
|---|---|
| Baseline startup | The default four-unit comparison reports connected zones and 6.62 minutes of weighted mean clock error. The launcher reports ready once the comparison is downloadable. |
| Reassignment | Put West B in Zone B and East B in Zone A. The comparison reports disconnected zones and a moved population of 150 in the synthetic fixture. |
| Failure and recovery | Force a WASM startup failure. The launcher reports the error and the export is disabled. Keyboard retry restores the comparison. Reset reproduces the original JSON bytes after reassignment. |

The [embedded test](../zones/tests/browser/launcher-readiness.spec.js)
reproduces the startup and recovery path. The
[published provenance](https://giodl73-repo.github.io/NETWORK/workbenches/zones/provenance.json)
identifies the staged source. The readiness signal covers the synthetic
comparison. The county evidence viewer has independent checks.

## Live acceptance replay

| Requirement | Fixture and steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Change unit 1 to zone 1 and unit 3 to zone 0. | The changed assignment exposes a disconnected zone. | The verdict was Disconnected zones and the report recorded 150 moved population. |
| One failure and recovery | Reset the assignment. | The original connected assignment returns. | The initial report bytes and displayed error of 6.62 were restored. |

Tested revision: NETWORK `e0e6248cd4bf46ba3427c5d404fb68ebc0052d0a`, identified by the [runtime receipt](https://giodl73-repo.github.io/NETWORK/workbenches/zones-runtime.json).
Reviewer and review date: Automated Playwright Chromium replay, December 16, 2026 UTC.
Decision and open evidence: The public fixture passed at 390 × 844 and 1280 × 900 CSS pixels. Forcing a WASM startup failure through the launcher disabled export. Keyboard retry restored the exact standalone download. The public entry page and WASM matched the receipt. Reproduce with TRACKER's `scripts/check-workbench-ux.cjs`. This replay covers the documented fixture. The project panel owns model validation and downstream use.
