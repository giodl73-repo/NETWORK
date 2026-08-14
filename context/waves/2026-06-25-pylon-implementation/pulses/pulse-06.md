# Pulse 06: WP-006 `pylon-cli` orchestration

Status: complete. Executes WP-006.

## Scope

`pylon` CLI exposing `corpus`, `score`, `tier-sla`, and `gap` subcommands that
drive the pipeline and emit reproducible artifacts with labels preserved.

## Planned changes

- `crates/pylon-cli/src/main.rs`: clap subcommands; reads corpus, runs
  score/tier/gap, writes artifacts; `--help` documents the product surface.
- No VTRACE subcommands (`work-package`/`prove`/`evidence`) — product/process
  split per IMPLEMENTATION_PLAN.

## Parent IDs

REQ-001 · IF-006 · PKG-006 · CR-003/006/008.

## Exit criteria

- `cargo run -p pylon-cli -- --help` lists product subcommands.
- End-to-end run on a seed corpus regenerates artifacts deterministically
  (CR-008); `cargo test --workspace` green.

## Validation

```powershell
cargo run -p pylon-cli -- --help
cargo test --workspace
<<<<<<< HEAD
proof check .
=======
C:/src/target/debug/proof check .
>>>>>>> origin/preserve/windows-reinstall-20260814
```

## VTRACE closeout (on completion)

VER-001 → passed; TRACE REQ-001 → implemented; WP-006 → done; pipeline
end-to-end. L2 readiness review on the seed corpus.

## Status

<<<<<<< HEAD
Complete -- pylon CLI product subcommands corpus/score/tier-sla/gap, deterministic artifact writing, and seed-corpus end-to-end path implemented through implementation automation external-draft changeset apply.
=======
Complete -- pylon CLI product subcommands corpus/score/tier-sla/gap, deterministic artifact writing, and seed-corpus end-to-end path implemented through Craft external-draft changeset apply.
>>>>>>> origin/preserve/windows-reinstall-20260814
