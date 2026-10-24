# WP-WEB-001 — Synthetic wet-weather sewer graph task

Status: implemented; local exit verified, 2026-10-23. Owner objective:
deliver all sixteen TAXLANE satellites, including bounded software publication.
The implementing coding agent executes this accepted package and its build/test
workflow under the implementing-agent model in WORK_PACKAGES.md. The completed
six-crate implementation baseline is not being reopened as a foundation stage.

## Task and boundaries

Edit a fictional local Cedar sewer graph, select a plant, change or disable a
sewer rating, and compare incident MGD, degree and graph connectivity to a named
outfall. Call existing drain-network functions unchanged. The graph is undirected;
connectivity is not hydraulic flow direction, actual treatment, overflow control,
effluent compliance or safe sanitation. All links use one explicit WetWeather
demand basis. Mixed/missing basis fails closed. No dry/wet aggregation.

Actual collection coverage, hydraulic flow, treatment/effluent performance,
overflow events, receiving-water impact, permits and affordability remain
not-assessed/null. No engineering, operating outage, discharge-permit, consent-
decree, rate-case, public-health, project-promotion or fiscal-admission claim.
Changing a synthetic rating is an arithmetic scenario, not an infrastructure
proposal. Local-only inputs, no storage/upload, person records or sensitive data.

Add a standalone drain-web crate with native JSON replay and worker-owned WASM
buffer adapter. Strict unknown-field rejection, <=64 KiB, 1–16 nodes, <=32 links,
unique short safe identifiers, finite positive bounded MGD, valid plant references
and an explicitly typed Outfall target. Check selected-node existence before
calling the native method that otherwise returns zero for unknown identifiers.
No duplicate business arithmetic in JavaScript or cross-repo runtime dependency.

Paths: Cargo/toolchain/lock manifests, crates/drain-web, synthetic fixtures,
web, build tooling, browser tests/locked packages, Pages workflow, README,
this contract and the local wave. Exit: native workspace tests/format/check/clippy;
executing-WASM/native canonical parity for reset/outage/changed examples; browser
controls, topology, independent nulls, validation, stale-result clearing, reset,
download, worker failure/loading, keyboard/mobile/prefix; <5 MB artifact with
source, fixtures, WASM, licenses and commit provenance. PR checks precede
master-only deploy. Verify exact live artifact and TAXLANE route before snapshot.

## Role Review Notes

Implementing-agent role lenses; no independent endorsement. All seven Parliament
voices applied before editorial review:

- Wastewater planner: pass for local graph connectivity only, no system adequacy.
- Sanitary/civil engineer: pass with undirected-rating/flow distinction.
- Operations officer: pass with one WetWeather basis; no surge/overflow prediction.
- Public-health economist: pass without health-value or benefit-cost claims;
  defer these to PRODUCT_PLAN's first cited end-to-end wastewater run.
- Equity/affordability advocate: pass with access/bills explicitly unassessed;
  defer real distribution to that cited run.
- Receiving-water/ecology advocate: pass with loads and overflow effects null;
  defer downstream impact to that cited run.
- Regulatory/consent-decree realist: pass with permits/compliance explicitly
  unassessed and no rate/consent-decree authority; defer to that cited run.
- Citation auditor: pass with simulated fixture labels and artifact custody.
- Scope keeper: pass for local synthetic graph, no proposed project or tier SLA.
- Numeracy checker: pass for same-basis MGD ratings, finite bounds and native parity.

Ratepayer, public-health, downstream, utility-operator and industrial-discharger
lenses preserve their distinct unknown outcomes; defer actual service/permit/
affordability conclusions to the cited run. No critical/major actionable finding
remains in this contract. Repeat role review at implementation exit. Rollback:
revert browser package and restore previous Pages artifact. Commit/push child
before scoped TRACKER pointer update; no canonical research hold is advanced.

## Implementation exit

Implementation automation executed this accepted package. All 33 workspace
tests, format and strict native Clippy pass. Five full actual-WASM browser cases
plus the added-node regression pass: native canonical parity for reset/outage/
changed examples, link ratings, plant selection, outfall disconnection, graph
rendering, null permit/physical constraints and closed authority in downloads,
unknown selected plant/outfall, missing/mixed/oversized input, stale-result
clearing/reset, worker loading/failure, keyboard/mobile/prefix, and explicit
null reset observations for a newly added plant. Desktop/mobile screenshots
inspected; diagram labels retain a readable background over diagonal links.
The artifact is approximately 382 KB including full upstream license notices.

All seven Parliament and three editorial lenses repeat pass for this synthetic
local task. Resolved findings: reject unknown selected plants before native
zero fallback; compare a matching plant/outfall pair; keep missing reset data
explicitly null; distinguish undirected connectivity from flow/compliance;
enforce one WetWeather basis and preserve seven independently null constraints.
Stakeholder defers remain with PRODUCT_PLAN's first cited end-to-end run. No
critical/major actionable finding remains; no independent panel is claimed.
Hosted native/WASM checks gate publication. TRACKER records final live artifact
identity and TAXLANE navigation separately before the pointer snapshot.
