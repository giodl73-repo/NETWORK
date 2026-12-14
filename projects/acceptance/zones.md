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
