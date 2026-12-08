# WP-WEB-002 — Frozen Lees Ferry daily streamflow comparison

Status: accepted for implementation, 2026-10-24. Owner instruction: continue
TAXLANE satellite source-evidence follow-through after TARMAC.

Inspect USGS station 09380000 (Colorado River at Lees Ferry, AZ), daily mean
discharge parameter 00060 / statistic 00003, ft3/s, water years 2023 and 2024.
Freeze original daily-values JSON for Oct 1–Sep 30, preserve source metadata,
published values, dates and qualifiers. A water year is named for its ending
September year. Compare full water years or the same calendar month; October–
December belong to the preceding calendar year. Retain leap day in WY2024.
Single-station/local observation, not a basin water budget or naturalized flow.

Use a strict <=64 KiB query: view=usgs-flow-comparison, from_water_year and
to_water_year in {2023,2024}, month=0 (whole water year) or 1..12 (calendar month).
Reject missing/extra/type-invalid fields and unknown selections. Native Rust
validates the frozen calendar and metadata, preserves all daily rows and computes
coverage, approved-day extrema and a mean only when every expected day has a
finite value with exactly the source's A (approved) qualifier. Missing, sentinel,
provisional or other qualifier rows stay visible; incomplete means/deltas are
null, never zero-filled. No interpolation or discarded-day annualization.
An all-unknown window has null extrema. Do not call approved data error-free.

Display raw qualifiers with definitions, full date windows and expected versus
approved/missing/other-qualified day counts. Show derived mean precision distinctly
from original daily values. No cfs-to-acre-foot conversion, threshold ranking,
firm yield, naturalization, supply-demand balance, operational release direction,
rights/compact/treaty allocation, ecology or household-access finding. Keep eight
independent domain observations null and five engineering/allocation/rights/
savings/rate authorities false. No canonical score/tier/gap or fiscal promotion.

The original fictional Cedar conveyance task stays independent with unchanged
network methods and AF basis; no observed series enters its ratings. A separate
worker uses the same raw-ABI WASM; no sibling runtime dependency or new library
extraction. No person records, upload or persistence. Download original captures,
normalized rows, exact native JSON, source attribution and clean build provenance.

Exit: raw hash and deterministic re-extraction/calendar verification; native tests
for full/month/leap/same/reverse coverage, qualifiers/missing/all-null behavior,
independent nulls, bounded/invalid queries; four native/WASM parity references;
browser controls, stale/error/reset/download/failure/mobile/keyboard/prefix and
all graph regressions; native fmt/check/test/strict native and target Clippy;
<5 MB artifact; hosted checks; exact live identity and TAXLANE environment-lane
roundtrip before a separate TRACKER snapshot. Revert/previous artifact rollback.

## Role Review Notes

Implementing-agent lenses, not independent review. Parliament before editorial:

- Basin planner: pass for local station observations; defer basin balance and
  supply-system findings to the first cited end-to-end water-system run.
- Hydraulic engineer: pass with cfs distinct from graph AF ratings and no
  conveyance/usable-capacity conclusion; defer hydraulics to that run.
- Drought hydrologist: pass with no mean-flow-to-firm-yield claim or two-year
  climate conclusion; defer drought-of-record/availability evidence to that run.
- Water economist: pass without value, rates or benefit-cost claims; defer
  conservation/reuse alternatives and costs to that run.
- Environmental-flow advocate: pass with ecological adequacy null, no assumed
  surplus; defer habitat/flow-requirement evidence to that run.
- Equity/access advocate: pass with water quality and safe tap access null;
  defer last-mile/affordability evidence to that run.
- Rights/transboundary realist: pass without allocable-water or compact/treaty
  compliance inference; defer legal/tribal allocation evidence to that run.

Citation auditor passes original captures, metadata and source registry; scope
keeper passes station/local and exact water-year/month bounds; numeracy checker
passes daily-mean cfs, leap/calendar coverage, withheld incomplete means and no
volume conversion. Utility, irrigator, tribal-right holder, downstream-user and
household lenses retain separate rights, reliability, quality, ecology, access
and cost unknowns for the cited system run. No critical/major actionable contract
finding remains. Repeat all lenses at implementation exit.

## Implementation exit

All 47 native workspace tests, formatting/check and strict native/wasm-target
Clippy pass. All 12 actual-WASM browser cases pass: six new source cases and six
graph regressions. Four source canonical references and the three original graph
references match executing WASM byte for byte. All 731 source/calendar rows and
both original hashes verify. Artifact approximately 810 KB, below 5 MB.
Desktop and 390px layouts inspected; no viewport overflow. Exact native download,
daily qualifiers, full/month/leap/same/reverse selections, bounded/invalid queries,
stale clearing, source-worker failure and graph independence are covered.

All seven Parliament and three editorial lenses repeat pass for local station
exploration. Resolved findings: distinguish daily-mean extrema from instantaneous
peaks; retain expected-day coverage and leap day; hold incomplete/other-qualified
means; keep cfs observations independent of AF conveyance ratings; preserve the
existing source-registry placeholder alongside the new stable source id. Utility,
irrigator, tribal, downstream and household defers remain with the cited system
run. No critical/major actionable exit finding remains. Reviews are implementing-
agent lenses, not an independent panel. No source-to-service, tier/gap or fiscal
hold is advanced. Hosted checks gate child publication; TRACKER records exact live
custody and navigation before its separate snapshot.
