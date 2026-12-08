# WP-WEB-001 — Local synthetic conveyance-rating workbench

Status: implemented; local exit verified, 2026-10-23. Owner objective:
deliver all sixteen TAXLANE satellites, including software publication.

## Reader task and exact boundary

Edit a small fictional local graph, select a node, and compare its incident
conveyance rating and rating remaining after loss of its largest incident link.
Use existing `basin-network` degree, incident-capacity and redundant-capacity
functions unchanged. Show every node/link and both baseline/current metrics.
Link disablement or capacity changes are illustrative arithmetic scenarios,
not proposed infrastructure projects or operational outage recommendations.

The graph is undirected. Incident ratings are not delivered water, hydraulic
flow, a source-to-user bottleneck, source yield, demand satisfaction or potable
water assurance. All ratings use acre-feet over the same fictional one-year
firm-yield comparison window. Mixed or missing hydrologic bases fail closed.
Scale is local, jurisdiction fictional Cedar; no cross-scale inference.
Rights, ecological flows, affordability, quality, demand and real reliability
remain explicitly not assessed/null, never zero or satisfied.

Add `crates/basin-web` with a pure typed JSON adapter, native replay binary,
safe Rust-owned WASM buffer ABI, strict unknown-field rejection, 64 KiB input,
at most 16 nodes/32 links, short unique identifiers, finite positive bounded
ratings and valid references. Reuse the existing network library; no parallel
business implementation in JS. All edits remain synthetic, local-only, without
storage/upload or personal records. No allocation, rights, engineering, savings,
fiscal-admission or tax-rate authority.

## Implementation surface and exit

Cargo/toolchain/lock manifests, `crates/basin-web`, `fixtures/browser-*.json`,
`web`, `tools/build-pages.py`, locked browser tests/packages, Pages CI, README,
this contract and local wave receipt. Native and executing-WASM canonical byte
parity for reset/changed/outage examples; existing workspace checks/tests/clippy;
browser edits, graph/table/metrics, independent not-assessed constraints,
invalid/oversized/mixed-basis inputs, reset/download, worker loading/failure,
keyboard/mobile and project-prefix artifacts. Artifact below 5 MB includes WASM,
fixtures, source links, license and exact-commit provenance. PR checks precede
default-branch-only deploy; verify exact live artifact and TAXLANE navigation.

## Role Review Notes

Implementing-agent role-lens review, not independent panel or endorsement.
All seven Parliament voices applied before the three editorial voices:

- Basin planner: pass for declared local graph arithmetic; no basin balance claim.
- Hydraulic engineer: pass with explicit undirected rating/flow distinction.
- Drought hydrologist: pass with one declared firm basis and mixed-basis rejection.
- Water economist: pass without benefit/cost or conservation ranking; defer real
  economics to the first cited end-to-end run in PRODUCT_PLAN.
- Environmental-flow advocate: pass with ecological flows not assessed/null;
  defer ecological sufficiency to that cited run.
- Equity/access advocate: pass with household access/affordability not assessed;
  defer distribution to that cited run.
- Water-rights realist: pass with fictional jurisdiction, no entitlement/transfer
  assumption; defer rights evidence to that cited run.
- Citation auditor: pass with synthetic evidence and fixture/build custody.
- Scope keeper: pass for local, simulated graph task, no promoted design or SLA.
- Numeracy checker: pass with common AF/window units, finite bounds and native
  parity; no sum across unlike bases.

Municipal, irrigator, tribal-rights, downstream and household stakeholder lenses
retain their separate unknowns; none is inferred from rating arithmetic. Their
real-world outcomes defer to the first cited end-to-end run. No critical/major
actionable finding remains in this contract. Repeat this review at implementation
exit; preserve dissent and new findings. This package advances no source-backed
hydrology/rights/project promotion. Rollback: revert browser feature and restore
previous Pages artifact. Child commit/push precedes TRACKER pointer update.

## Implementation exit

All 41 native workspace tests, format and strict workspace Clippy pass. Five
actual-WASM Chromium cases pass, including byte parity with native replay for
reset, outage and changed ratings; link controls and node selection; graph and
metric rendering; null rights and closed authority in downloads; invalid,
missing, mixed-basis and oversized input; stale-result clearing/reset; worker
loading/failure; keyboard, 390px viewport and project-prefix artifacts.
Desktop/mobile screenshots inspected. Artifact is approximately 379 KB,
including full dependency license notices, below the 5 MB budget.

Implementation review repeats all seven Parliament and three editorial lenses:
pass for the declared synthetic local arithmetic. Resolved findings: use only
native adjacent-rating functions (no unproven path-diversity claim); preserve
one firm-yield window; keep missing physical, rights, ecology and distribution
evidence explicitly null; compare the same selected node when present in reset,
otherwise show the reset observation as unavailable. Stakeholder defers above
remain with the first cited end-to-end run. No critical/major actionable finding
remains; no independent panel or real-world validation is claimed. Hosted checks
repeat native and WASM Clippy plus browser verification before publication;
TRACKER records final live artifact and navigation evidence separately.
