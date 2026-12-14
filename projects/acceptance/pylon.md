# PYLON membership and acceptance

Open the [shared launcher](https://giodl73-repo.github.io/NETWORK/?portfolio=network&project=PYLON)
or the [standalone workbench](https://giodl73-repo.github.io/NETWORK/workbenches/pylon/).
The [project README](../pylon/README.md) gives the scope of the synthetic
capacity comparison and the separate source evidence.

| Check | Fixture and observed outcome |
|---|---|
| Startup | The first downloadable synthetic comparison triggers launcher readiness. The default illustration has a remaining rating of 2,000 MW. |
| Keyboard scenario | Activate the existing reinforcement preset. The synthetic remaining rating rises to 2,500 MW and the exported margin is zero. |
| Recovery | Force the WASM request to fail, then retry by keyboard. The launcher reports the failure and export is disabled. Reset restores the baseline JSON byte for byte after the scenario. |

The [embedded test](../pylon/tests/browser/launcher-readiness.spec.js)
covers readiness and recovery. The [published provenance](https://giodl73-repo.github.io/NETWORK/workbenches/pylon/provenance.json)
identifies the staged source. The readiness signal covers the synthetic
comparison. The source explorer has independent validation.
