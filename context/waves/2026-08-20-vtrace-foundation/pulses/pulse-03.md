# Pulse 03: Requirements

## Goal

Settle `docs/vtrace/REQUIREMENTS.md` through the full SWITCHYARD role panel
without starting Specification Baseline, architecture, interfaces, design,
solver selection, or code.

## Inputs

- settled `docs/vtrace/MISSION.md`;
- settled `docs/vtrace/CONOPS.md`;
- all eight repo-local `.roles` lenses;
- VTRACE Requirements stage contract.

## Allowed changes

- `docs/vtrace/REQUIREMENTS.md`;
- the Requirements role-check signal;
- this pulse, wave ledger, and repository stage summary.

## Validation

- `git diff --check`
- `rg -n "T[B]D|T[O]DO"`
- confirm `docs/vtrace/` contains settled Mission, CONOPS, and Requirements only
- confirm 28 unique `REQ-*` rows and parent coverage for all eight `NEED-*` and
  six `CO-SCN-*` parents
- confirm every requirement has priority, owner, verification method, and
  accepted-target status
- confirm the roles-check artifact records all eight roles and 24 findings
- confirm no unresolved P1/P2 review finding remains
- confirm no `Cargo.toml`, `src/`, or Rust source exists

## Status

Settled with `pass_with_risk` for Requirements scope. The standard-depth review
found zero P1, eight P2, and sixteen P3 items. All P2 findings were amended in
the Requirements artifact; no P1 or P2 remains open. P3 detail is either
resolved or assigned to a named later VTRACE stage. Specification Baseline
remains unopened.
