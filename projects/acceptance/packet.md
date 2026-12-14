# PACKET membership and acceptance

Open the [shared launcher](https://giodl73-repo.github.io/NETWORK/?portfolio=network&project=PACKET)
or the [standalone workbench](https://giodl73-repo.github.io/NETWORK/workbenches/packet/).
The [project README](../packet/README.md) defines the scope of the corpus
inspector and its provisional model outputs.

| Check | Fixture and observed outcome |
|---|---|
| Startup | The default synthetic corpus returns provisional signals and a downloadable report. The launcher reports readiness after that report is rendered. |
| Engine recovery | Force a WASM startup error. The launcher reports failure, the derived report is unavailable, and keyboard retry restores the inspection. |
| Input recovery | Enter malformed corpus JSON. The previous export is invalidated and inspection yields a current diagnostic. Restore the example and inspect again to recover the original report bytes. |

The [embedded test](../packet/tests/browser/launcher-readiness.spec.js)
covers these behaviors. The [published provenance](https://giodl73-repo.github.io/NETWORK/workbenches/packet/provenance.json)
identifies the staged source. The Pages build checks that native and browser
inspections agree and verifies the portable source artifacts.
