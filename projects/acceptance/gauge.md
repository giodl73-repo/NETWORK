# GAUGE membership and acceptance

Open the [shared launcher](https://giodl73-repo.github.io/NETWORK/?portfolio=network&project=GAUGE)
or the [standalone workbench](https://giodl73-repo.github.io/NETWORK/workbenches/gauge/).
The [GAUGE README](../gauge/README.md) describes the frequency scenario and
the separately verified historical timetable.

| Check | Fixture and expected outcome |
|---|---|
| Frequency start | The first downloadable scenario signals readiness. With the default fixture, eight of twelve modeled corridors are below the bar. |
| Mobile keyboard scenario | Set the frequency slider to its maximum with End. Seven modeled corridors fall below the bar, and the export records 32 hypothetical round trips per day. |
| Failure and recovery | Force a WASM fetch failure and retry by keyboard. The launcher reports failure, exports stay disabled until the comparison is ready, and reset reproduces the original bytes. |

The [embedded test](../gauge/tests/browser/launcher-readiness.spec.js)
covers the readiness messages and frequency result. The
[published provenance](https://giodl73-repo.github.io/NETWORK/workbenches/gauge/provenance.json)
records the staged source. The Pages workbench build verifies timetable
custody and runs the existing parity, source, and frequency suites.
The frequency scenario remains hypothetical and uses the retained
source-needed model inputs.

## Live acceptance replay

| Requirement | Fixture and steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Move the round-trip slider to its maximum by keyboard. | The result and export reflect the selected frequency. | The slider moved from 1 to 32 trips and the below-threshold count changed from 8 to 7. |
| One failure and recovery | Reset the frequency scenario. | The original scenario and export return. | The count returned to 8 and the report bytes matched the baseline. |

Tested revision: NETWORK `e0e6248cd4bf46ba3427c5d404fb68ebc0052d0a`, identified by the [runtime receipt](https://giodl73-repo.github.io/NETWORK/workbenches/gauge-runtime.json).
Reviewer and review date: Automated Playwright Chromium replay, December 16, 2026 UTC.
Decision and open evidence: The public fixture passed at 390 × 844 and 1280 × 900 CSS pixels. Forcing a WASM startup failure through the launcher disabled export. Keyboard retry restored the exact standalone download. The public entry page and WASM matched the receipt. Reproduce with TRACKER's `scripts/check-workbench-ux.cjs`. This replay covers the documented fixture. The project panel owns model validation and downstream use.
