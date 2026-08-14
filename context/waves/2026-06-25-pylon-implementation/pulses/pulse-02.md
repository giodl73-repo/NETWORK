# Pulse 02: WP-002 `pylon-corpus` model, schema, sources, labels

Status: complete. Executes WP-002.

## Scope

Represent one transmission element as a labelled, sourced, tiered corpus entry,
and hold/reject unidentified or uncited rows.

## Planned changes

- `crates/pylon-corpus/src/lib.rs`: `EvidenceLabel` enum (implemented, heuristic,
  simulated, proxy, planned, held, source-needed, confidence-limited);
  `Quantity { value, unit, label, source_id }`; `CorpusEntry { id, type, termini,
  states, tier, sla, quantities, scores }`; markdown+frontmatter load/validate;
  `validate()` returning held/rejected reasons.
- `corpus/SCHEMA.md`: frontmatter + dimension-block schema (IF-001).
- `data/sources.md`: source registry format + one seed entry (IF-002).

## Parent IDs

REQ-001/002/003/005 · SPEC-002/003/009 · IF-001/002 · PKG-002 · CR-003/004/007.

## Exit criteria

- `cargo test -p pylon-corpus` green; tests cover missing-id reject, uncited
  quantity held, label preservation (CR-007).
- `proof check .` clean on new docs.

## Validation

```powershell
cargo test -p pylon-corpus
<<<<<<< HEAD
proof check .
=======
C:/src/target/debug/proof check .
>>>>>>> origin/preserve/windows-reinstall-20260814
```

## VTRACE closeout (on completion)

VER-001/002/003 → passed; TRACE REQ-001/002/003/005 → implemented; WP-002 → done;
unblock WP-003.

## Status

<<<<<<< HEAD
Complete — pylon-corpus model, schema, source registry, and validation gates implemented through implementation automation changeset apply.
=======
Complete — pylon-corpus model, schema, source registry, and validation gates implemented through Craft changeset apply.
>>>>>>> origin/preserve/windows-reinstall-20260814
