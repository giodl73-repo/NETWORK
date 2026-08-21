# Pulse 01: Mission Baseline

## Goal

Settle `docs/vtrace/MISSION.md` through the SWITCHYARD role panel without
starting CONOPS, requirements, design, or code.

## Allowed changes

- repository governance scaffold;
- `.roles/` panel definitions;
- `docs/vtrace/MISSION.md`;
- this pulse and wave status.

## Validation

- `git diff --check`
- `rg -n "T[B]D|T[O]DO"`
- confirm `docs/vtrace/` contains only `MISSION.md`
- confirm no `Cargo.toml`, `src/`, or Rust source exists

## Status

Settled with `pass_with_risk` for Mission scope. The Disruption Operations Lead
raised one major actionable finding: a repair could be mistaken as current
after the request or capacity state changed. `CON-010` now binds every repair
to exact input and configuration revisions and requires reevaluation after a
change. No unresolved critical or major Mission finding remains.

Deferred to named stages:

- rail possessions, connection semantics, and civil time: CONOPS/Requirements;
- aviation coordination messages and capacity schema: CONOPS/Interfaces;
- algorithm, solver, optimality, and search limits: Design;
- Rust edition, MSRV, dependencies, invariants, property/fuzz tests, and static
  analysis: Code Rigor;
- source registry and fixture rights records: Requirements/Interfaces.
