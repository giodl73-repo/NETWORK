# ROUTE membership and acceptance

Open the [shared launcher](https://giodl73-repo.github.io/NETWORK/?portfolio=network&project=ROUTE)
or the [standalone workbench](https://giodl73-repo.github.io/NETWORK/workbenches/route/).
See the [project README](../route/README.md) for scenario and source scope.

| Check | Fixture and observable result |
|---|---|
| Start | The synthetic freight comparison reports readiness once the first result is downloadable. |
| Keyboard scenario | Decrease capacity by one step. The export records 95 percent under `route-fixed-corridor-v1`. |
| Engine failure and retry | Force WASM startup failure. The launcher reports it, the export is disabled, and keyboard retry restores the comparison. |
| Input recovery | Set the travel target to zero. Validation rejects it and disables the stale download. Reset restores the original export byte for byte. |

The [embedded browser check](../route/tests/browser/launcher-readiness.spec.js)
reproduces the scenario. The [published provenance](https://giodl73-repo.github.io/NETWORK/workbenches/route/provenance.json)
identifies the staged source. The hosted build runs the original native,
browser, and source-checklist gates. The readiness signal covers the
synthetic freight comparison.
