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

## Live acceptance replay

| Requirement | Fixture and steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Open the sample corpus and download the working report. | The report describes provisional signals. | The downloadable report identified the `provisional-signals` outcome. |
| One failure and recovery | Run malformed corpus JSON and then reload and run the example. | The malformed input yields a rejection report, and the example restores the original. | The workbench hid the previous results, exported a report with `ok: false`, and restored the baseline bytes on rerun. |

Tested revision: NETWORK `e0e6248cd4bf46ba3427c5d404fb68ebc0052d0a`, identified by the [runtime receipt](https://giodl73-repo.github.io/NETWORK/workbenches/packet-runtime.json).
Reviewer and review date: Automated Playwright Chromium replay, December 16, 2026 UTC.
Decision and open evidence: The public fixture passed at 390 × 844 and 1280 × 900 CSS pixels. Forcing a WASM startup failure through the launcher disabled export. Keyboard retry restored the exact standalone download. The public entry page and WASM matched the receipt. Reproduce with TRACKER's `scripts/check-workbench-ux.cjs`. This replay covers the documented fixture. The project panel owns model validation and downstream use.
