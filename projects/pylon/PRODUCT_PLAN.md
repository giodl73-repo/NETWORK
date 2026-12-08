# PYLON Product Plan

## Thesis

Score transmission networks, identify measurable reliability and transfer gaps,
and design Grid 2.0 interventions only where evidence supports them.

## Implemented product shape

- Six native product crates plus the pylon-web Rust/WASM adapter for network, corpus, score, tier, gap, and CLI.
- DIM-01..13 evidence-labelled scoring.
- Tier-SLA shortfall and explicit null-result artifacts.
- Deterministic tests and machine-readable CLI output.

## Historical source intake

WP-008 inspects the August 2014 BPA PDCI proposal with preserved original PDF,
page locators and retrieval/byte custody. Historical proposed MW arithmetic stays
separate from the synthetic sandbox and from current operation or completion.
This does not complete the first scored/public grid finding or PYL-PF-05.

## Next public work

1. Select a bounded source-backed transmission corpus.
2. Publish reproducible capability, congestion, resilience, and queue inputs.
3. Run sensitivity analysis across operating and planning horizons.
4. Review the first gap-targeted intervention through the full panel.

## Non-goals

No power-flow/stability model of record, interconnection application,
procurement, vendor specification, or uncited build recommendation.

## Validation

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked
cargo run -p pylon-cli -- --help
```
