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

## Live acceptance replay

| Requirement | Fixture and steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Decrease capacity by keyboard on the fixed corridor. | The report reflects the selected capacity. | The report identified `route-fixed-corridor-v1` and changed capacity from 100 to 95 percent. |
| One failure and recovery | Set the travel target to zero, then reset. | The target error disables the previous report. | The workbench displayed the valid target range. Reset restored the initial report bytes. |

Tested revision: NETWORK `e0e6248cd4bf46ba3427c5d404fb68ebc0052d0a`, identified by the [runtime receipt](https://giodl73-repo.github.io/NETWORK/workbenches/route-runtime.json).
Reviewer and review date: Automated Playwright Chromium replay, December 16, 2026 UTC.
Decision and open evidence: The public fixture passed at 390 × 844 and 1280 × 900 CSS pixels. Forcing a WASM startup failure through the launcher disabled export. Keyboard retry restored the exact standalone download. The public entry page and WASM matched the receipt. Reproduce with TRACKER's `scripts/check-workbench-ux.cjs`. This replay covers the documented fixture. The project panel owns model validation and downstream use.
