# NETWORK acceptance record

## Promise and scope

NETWORK maintains the public project index and shared browser launcher. A reader
can choose a named project, reach its published workbench where available, and
reproduce a result using the project's documented fixture. Project teams own
their inputs, provenance, and release evidence. The host check exercises TERRAIN
as its representative runtime and uses the [project catalog](projects/catalog.json)
to establish membership.

## Verification

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
| --- | --- | --- | --- |
| One useful task | Open TERRAIN from the [public launcher](https://giodl73-repo.github.io/NETWORK/). Use the bundled territory fixture and increase the territory count by keyboard. | Launcher reports readiness, the planner displays four territories, and the current GeoJSON can be downloaded. | Passed in mobile Chromium. The export was a GeoJSON FeatureCollection. See [TERRAIN acceptance](projects/acceptance/terrain.md). |
| One failure and recovery | Submit malformed CSV in TERRAIN, then restore the original fixture and submit again. | The invalid draft remains visible, the export is unavailable until correction, and the recovered export matches the original. | Passed. Both valid downloads were byte-identical. See [TERRAIN acceptance](projects/acceptance/terrain.md). |
| Launcher catalog parity | Run the repository's Node catalog checker with `node tools/check-launcher-catalog.mjs`. | The launcher catalog agrees with each host catalog. | Exit 0. The launcher matched all eleven project host catalogs. |

Tested revision: NETWORK `37a56203128fe763409ca4b84adec07cc1702d69`. The TERRAIN tree at this revision matches the deployed source tree recorded in the project acceptance.

Environment and tool versions: Playwright 1.63.0 with Chromium at 390 by 844 CSS pixels for the published workflow. The catalog validation uses Node.js.

Reviewer and review date: Automated portfolio verification, 2026-12-13.

Decision and open evidence: The shared catalog and TERRAIN journey passed. TERRAIN is the only registered launcher readiness producer. See the [integration contract](PROJECT_INTEGRATION.md) for workbench qualification.
