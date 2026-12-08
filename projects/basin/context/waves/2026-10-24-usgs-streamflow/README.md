# Frozen Lees Ferry daily streamflow

WP-WEB-002 accepted before implementation. Two original USGS daily-values JSON
captures retain station 09380000, parameter 00060/statistic 00003, ft3/s,
source metadata, notes, published values, approval qualifiers and exact hashes.
Python standard-library derivation verifies 731 complete calendar rows for water
years 2023/2024; Rust validates metadata/calendar and computes coverage, approved
daily extrema and complete-period means. Other-qualified/missing days withhold
means; no interpolation, discarded-day annualization or volume conversion.

The source task supports water-year/month selection, February coverage preset,
closed bounded query editing, reset, exact native JSON download and original/
normalized source routes. A separate worker executes the same WASM as native Rust.
The fictional Cedar conveyance task remains independent. Eight availability,
rights, quality, ecology, access and causality observations remain null; all five
authority flags remain false. No tier/gap, rights or fiscal promotion.

47 native tests, fmt/check/strict native and wasm-target Clippy; six source and
six graph browser cases; four source and three graph parity references; raw hash
and complete-calendar verification. Approximately 810 KB artifact. Desktop/mobile
layouts inspected. WP-WEB-002 records implementing-agent Parliament/editorial
reviews and stakeholder defers. Hosted CI precedes publication; TRACKER records
exact deployed custody, navigation and clean public-default gitlinks separately.
