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

## Live replay on the current host

At NETWORK `fb23ecb0649e6dbc0dac31d7bb1db58dbc48b1f1`, Chromium at 390 CSS pixels replayed the deployed
workbench in a same-origin test frame. An injected WASM download failure
reported an engine error and disabled export. Keyboard Retry restored the
ready signal and the downloadable comparison. The reinforcement preset produced the expected synthetic result. After Reset completed, the download matched all 1,426 baseline bytes. All 37 locked native workspace tests passed.

The release staging command reconstructs provenance commit `71fa9669f439823c76ed06d4541db1b5353c9067`
from the current project tree `313e808a267ce0d674d32ba283738d2dbf5aa819`.
