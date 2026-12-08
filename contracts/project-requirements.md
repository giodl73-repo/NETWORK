# Common project requirements v1

These requirements apply to network models in NETWORK and fiscal studies in TAXLANE. Each workspace applies its own admission rules to the result.

| Requirement | Evidence expected |
| --- | --- |
| Ownership | Stable project ID, purpose, owning workspace and reviewer. Identify the boundary when two projects contribute to the same study. |
| Source custody | Original repository and pinned revision, input source and vintage, content hashes where bytes are available, attribution, and permitted access or reuse. |
| Scope | Geography, jurisdiction, time period and basis, unit, denominator or population, and relevant exclusions. |
| Claim type | Identify observations, assumptions, modeled results, and proposals. Document uncertainty and what would change the result. |
| Reproduction | A documented command or procedure, fixtures or retrieval instructions, expected output, and tolerances where applicable. Record failed checks as well as passing checks. |
| Publication | Record the scope of the exact deliverable. Preserve inherited licenses and access boundaries. Validate public links and public artifact content separately from private source custody. |
| Retirement | From a fresh checkout, reproduce the successor and verify required data, history, public entry points, and unresolved work. Record the archive decision and redirect. |

NETWORK's [scenario receipt](scenario-receipt.md) describes operational evidence. The [TAXLANE handoff](taxlane-handoff.md) establishes when that evidence is ready for fiscal review.

## Browser workbenches

Use the [shared launcher](https://giodl73-repo.github.io/NETWORK/) across NETWORK and TAXLANE. A project entry carries a stable ID, a clear project name, a standalone URL, and a source URL. Keep the browser engine and scenario schema project-owned.

Within each workbench, identify the baseline and candidate, label inputs with units, and show engine readiness before enabling scenario controls. Provide an explicit reset, a shareable scenario link, and a downloadable result where these are supported by the model. Keep the data assumptions, evidence limits, and runtime provenance accessible from the result.

Before moving a workbench to a new route, verify its WASM startup, scenario interaction, and existing share links against the original browser checks. Preserve separately controlled release artifacts and stable provenance links.
