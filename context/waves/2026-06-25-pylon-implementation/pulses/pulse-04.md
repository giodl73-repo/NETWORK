# Pulse 04: WP-004 `pylon-tier` tier classification + SLA conformance

Status: complete. Executes WP-004.

## Scope

Classify each element into T1–T4, attach the tier SLA terms, compute DIM-13
conformance, and emit tier-SLA gaps.

## Planned changes

- `crates/pylon-tier/src/lib.rs`: `Tier { T1..T4 }`, `Sla { capacity_firmness,
  reliability, deliverability, restoration }` per tier, `classify(entry) -> Tier`,
  `conformance(entry, grid) -> Dim13` naming the N-1 basis (REQ-007),
  `tier_sla_gap(entry) -> Option<Gap>`.
- `tiers.toml` SLA record (IF-004), values labelled provisional.

## Parent IDs

REQ-014/015 · SPEC-011/012 · DIM-13 · IF-004 · PKG-004 · CR-004/007.

## Exit criteria

- `cargo test -p pylon-tier` green; tests cover classification, a conforming
  element, and a shortfall producing a tier-SLA gap; SLA values labelled
  provisional.

## Validation

```powershell
cargo test -p pylon-tier
```

## VTRACE closeout (on completion)

VER-014/015 → passed; TRACE REQ-014/015 → implemented; WP-004 → done; unblock
WP-005.

## Status

<<<<<<< HEAD
Complete -- pylon-tier classification, provisional SLA records, DIM-13 conformance, and tier-SLA gap detection implemented through implementation automation external-draft changeset apply.
=======
Complete -- pylon-tier classification, provisional SLA records, DIM-13 conformance, and tier-SLA gap detection implemented through Craft external-draft changeset apply.
>>>>>>> origin/preserve/windows-reinstall-20260814
