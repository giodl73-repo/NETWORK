# Pulse 01: WP-001 `pylon-network` graph kernel

Status: complete. Executes WP-001 (see `docs/vtrace/WORK_PACKAGES.md`).

## Scope

The transmission graph kernel — the pipeline primitive every other crate depends
on. Implements the load-bearing identity and N-1 invariants.

## Planned changes

- `Cargo.toml` workspace (member `crates/pylon-network`).
- `crates/pylon-network/Cargo.toml` (deps: `petgraph`, `serde`, `thiserror`).
- `crates/pylon-network/src/lib.rs`: `Bus`, `Line`, `Grid`, `GridError`;
  `add_bus`/`add_line` (identity + validation); `bus_count`, `line_count`,
  `degree`, `incident_capacity_mw`, `n_minus_1_headroom_mw`,
  `is_single_point_of_failure` (DIM-08 topology signal).

## Parent IDs

REQ-004/005/007 · SPEC-001/005 · IF-005 · PKG-001 · CR-001..008.

## Exit criteria

- Workspace compiles; `cargo test -p pylon-network` green.
- Tests cover: build graph; incident capacity sums ratings; N-1 headroom removes
  largest incident line (single-line bus → 0); degree; SPOF on an articulation
  bus; no-SPOF on a meshed triangle; duplicate/bad-capacity/unknown-bus typed
  errors.
- No `unwrap`/`panic!` in lib paths except tests; `clippy -D warnings` clean.

## Validation

```powershell
cargo fmt --check
cargo clippy --workspace -- -D warnings
cargo test -p pylon-network
```

## VTRACE closeout (on completion)

VER-004/005/007 + EVID-CR-001..003 passed; TRACE REQ-004/005/007 implemented;
WORK_PACKAGES WP-001 done; WP-002 unblocked.

## Status

Complete — WP-001 graph kernel implemented and validated.
