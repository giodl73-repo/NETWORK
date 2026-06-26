# Wave: PYLON Implementation

## Goal

Build the PYLON pipeline from the accepted work packages (WP-001..006), one work
package per pulse, each compiling and testing green before the next starts.

## Thesis

The left side of the V is settled (`docs/vtrace/`). This wave is the dogfood
build: turn accepted work packages into tested Rust crates, bottom-up, with every
pulse running the WP verification commands and recording evidence back into the
VTRACE trace.

## Pulse table

| Pulse | Work Package | Status | Outcome |
|------:|--------------|--------|---------|
| 01 | WP-001 `pylon-network` | pending | Graph kernel: identity, incident capacity, N-1 headroom, degree, SPOF topology. |
| 02 | WP-002 `pylon-corpus` | pending | Corpus model + schema + sources + evidence labels. |
| 03 | WP-003 `pylon-score` | pending | Dimension scoring DIM-01..13 + rubric record. |
| 04 | WP-004 `pylon-tier` | pending | Tier T1–T4 + SLA conformance + tier-SLA gap. |
| 05 | WP-005 `pylon-gap` | pending | Gap analysis + null result. |
| 06 | WP-006 `pylon-cli` | pending | CLI orchestration + reproducible artifacts. |

## Success criteria

- Each work package meets its exit criteria and verification commands.
- Workspace stays green (`cargo fmt --check`, `cargo clippy -D warnings`,
  `cargo test --workspace`) after every pulse.
- `proof check .` stays clean.
- VTRACE trace/verification rows updated as each WP closes.
