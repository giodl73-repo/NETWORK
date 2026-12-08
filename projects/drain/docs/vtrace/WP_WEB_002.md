# WP-WEB-002 — Frozen CWNS reported capital-needs composition

Status: accepted for implementation, 2026-10-24. Owner instruction: continue
TAXLANE satellite source-evidence follow-through after BASIN.

Use EPA's two-page 2022 CWNS summary, publication 832F24005, as a bounded national
source. Preserve the original PDF, source URL/capture time/SHA-256, exact selected
text and deterministic extraction using pinned pypdf. Page 1 supplies the $630.1B
reported total, January 2022 price basis and Jan 1 2022/20-year assessment context.
Page 2 supplies four categories: wastewater, stormwater, nonpoint source control
and decentralized, each published to $0.1B and whole-percent shares.

Strict <=64 KiB JSON query: view=cwns-needs-composition, selected_categories=array
of unique known category IDs, 0–4 entries, no extra fields. Source amounts remain
immutable. Rust validates source identity/grain/precision and all four rows,
calculates selected/unselected sums in integer tenths of a billion, reconciles
to the published total and derives selected share in basis points (nearest
hundredth-percent). Preserve each published whole-percent share separately;
never silently relabel a rounded source share as a more precise derived ratio.
Empty selection is a user selection of none, not a source observation of no need.
Return all categories and source context for every selection. No cost input,
funding scenario, ranking or divide-by-20 annualization.

Retain source limitations: reported needs likely understate nationwide needs;
shorter planning documents and outreach affect completeness; Tribal wastewater
needs are excluded and separately surveyed; inclusion is not an additional
federal funding request and projects may already be in funding plans. Participation
is not completeness. Do not import POTW counts or the projected 2042 treatment
chart into this task. The four broad clean-water categories are wider than the
sewer graph; no national-to-local service inference follows.

Keep eight delivered-flow/treatment/overflow/compliance/receiving-water/
affordability/benefit/annual-spending observations null. All engineering,
allocation, rights, savings, rates and fiscal-admission authorities remain false.
No canonical dimension/tier/gap, permit/consent-decree, budget-ledger or tax-rate
promotion. The original fictional regional sewer/MGD graph remains independent;
its library semantics and wet-weather basis are unchanged. A separate worker
executes the same raw-ABI WASM as native Rust, no sibling runtime dependency.
No person records, upload or storage.

Exit: original PDF hash and all selected text/row/price/horizon/limitation
extraction verified; source PDF pages visually inspected; native full/subset/empty/
permutation/duplicate/unknown/extra/bounded tests and source corruption checks;
four native/WASM source parity references plus existing graph references;
browser selection/query/reset/download/stale/failure/mobile/keyboard/prefix and
all graph regressions; native fmt/check/test/strict native and target Clippy;
<5 MB artifact including original PDF, notices, source/normalized data and clean
provenance; hosted checks, exact live bytes and TAXLANE environment roundtrip
before a separate TRACKER snapshot. Revert/previous artifact rollback.

## Role Review Notes

Implementing-agent lenses, not independent review. Parliament before editorial:

- Wastewater planner: pass for national reported capital composition; defer local
  system capacity/service findings to the first cited end-to-end sanitation run.
- Sanitary engineer: pass with no dollars-to-MGD or throughput inference; defer
  treatment/interceptor/pump sizing evidence to that run.
- Operations officer: pass with wet-weather behavior/overflows null; defer real
  flow, storm and recovery evidence to that run.
- Public-health/environmental economist: pass with dated price/horizon and no
  annual spending, benefits or fiscal admission; defer cost/benefit evidence to
  that run before any project or budget promotion.
- Equity/affordability advocate: pass with Tribal exclusion/completeness and
  household affordability visible; defer coverage/distribution evidence to that run.
- Receiving-water/ecology advocate: pass with no pollutant-load or habitat gain
  claim; defer receiving-water evidence to that run.
- Regulatory/consent-decree realist: pass with funding-request and permit holds;
  defer permit/order/financing evidence to that run.

Citation auditor passes frozen PDF/publication/page locators and pinned extraction;
scope keeper passes national capital composition and separate fictional graph;
numeracy checker passes integer tenths, rounded-vs-derived shares, reconciliation
and empty-selection meaning. Household, health-officer, downstream-community,
utility-operator and industrial-discharge lenses retain separate affordability,
health, ecology, operability and permit unknowns for the cited run. No critical/
major actionable contract finding remains. Repeat all lenses at implementation exit.

## Implementation exit

All 39 native workspace tests, format/check and strict native/wasm-target Clippy
pass. All 12 actual-WASM browser cases pass: six source cases and six original
graph regressions. Four source canonical references and the original three graph
references match executing WASM byte for byte; source download bytes match native
output exactly. Original PDF hash, all four rows/shares, total, price/horizon and
selected limitation statements verify with pinned pypdf 6.11.0. Both PDF pages
and desktop/390px browser layouts visually inspected. Artifact approximately
2.15 MB, including the 1,686,646-byte unchanged PDF, below 5 MB.

All seven Parliament and three editorial lenses repeat pass for the bounded
capital-composition task. Resolved findings: source whole-percent shares remain
distinct from derived ratios; selected/unselected reconcile in integer tenths;
empty selection does not erase the national total; Tribal exclusion and funding/
completeness limits remain visible; source dollars never set fictional MGD or
enter the budget ledger. All five stakeholder defers remain with the cited
end-to-end sanitation run. No critical/major actionable exit finding remains.
Reviews are implementing-agent lenses, not an independent panel. No canonical
service, permit/consent-decree, dimension/tier/gap or fiscal hold advances.
Hosted checks gate publication; TRACKER records exact deployed bytes, clean
provenance and environment-lane roundtrip before its separate snapshot.

Hosted startup correction: express the parser-install shell command as a YAML
block scalar so the `--only-binary=:all:` option cannot be parsed as a mapping.
The first invalid-workflow startup did not publish; the corrected PR must pass
the full Pages/native/WASM/browser gates before merge.
