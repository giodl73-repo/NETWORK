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

### Workbench acceptance

Apply [CHARTER's workbench contract](https://github.com/giodl73-repo/CHARTER/blob/main/contracts/workbenches.md)
to each browser release. In the project's acceptance record, name the public
entry points, maintained fixture, expected domain result, tested source tree,
release provenance, commands, observed results, and unresolved checks.

- At mobile width, use the launcher and standalone route. Use the keyboard to
  run the task and inspect the result.
- Exercise the published engine and verify its output. If the launcher entry
  enables `engineStatus`, verify that the first usable result triggers the
  `portfolio.workbench.status.v1` readiness message. Keep inputs and results
  inside the workbench.
- Exercise a recoverable failure and confirm that stale results cannot be
  downloaded. Restore valid input and verify the current artifact against
  the expected fixture output.

Use [TERRAIN's acceptance record](../projects/acceptance/terrain.md) as the
NETWORK example. For a project without a browser release, record the same
task and recovery evidence through the public CLI, API, or documented
artifact inspection.

NETWORK's Pages build publishes a host receipt at
`workbenches/<project>-runtime.json` for each hosted workbench. It names the
NETWORK revision, project tree, entry URL, and SHA-256 hashes of the staged
public files. Project-specific source and build evidence remains in each
workbench's existing release records.
