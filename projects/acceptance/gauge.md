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
