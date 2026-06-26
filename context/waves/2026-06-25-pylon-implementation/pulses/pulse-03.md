# Pulse 03: WP-003 `pylon-score` dimension scoring

Status: pending (blocked by WP-002). Executes WP-003.

## Scope

Score DIM-01..13 on a 0–10 scale with a versioned rubric record. Values are
provisional and labelled — no calibration yet.

## Planned changes

- `crates/pylon-score/src/lib.rs`: `Dimension` enum DIM-01..13, `Score(f64)`
  bounded to `[0,10]`, `Rubric { version, weights }`, scoring trait over a
  `CorpusEntry`.
- Default rubric v0 (`rubric.toml` or in-code) with recorded rationale (IF-003).

## Parent IDs

REQ-006 · SPEC-004 · IF-003 · PKG-003 · CR-004.

## Exit criteria

- `cargo test -p pylon-score` green; score-bounds invariant tested (CR-004);
  rubric version present.

## Validation

```powershell
cargo test -p pylon-score
```

## VTRACE closeout (on completion)

VER-006 → passed; TRACE REQ-006 → implemented; WP-003 → done; unblock WP-004.

## Status

Pending.
