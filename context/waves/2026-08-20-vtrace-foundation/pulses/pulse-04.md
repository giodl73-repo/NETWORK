# Pulse 04: Specification Baseline

## Goal

Settle `docs/vtrace/SPECIFICATION_BASELINE.md` through the full SWITCHYARD role
panel without starting Architecture, Interfaces, Design, solver selection,
package allocation, or code.

## Inputs

- settled `docs/vtrace/MISSION.md`;
- settled `docs/vtrace/CONOPS.md`;
- settled `docs/vtrace/REQUIREMENTS.md`;
- all eight repo-local `.roles` lenses;
- VTRACE Specification Baseline stage contract.

## Allowed changes

- `docs/vtrace/SPECIFICATION_BASELINE.md`;
- the Specification Baseline role-check signal;
- this pulse, wave ledger, and repository stage summary.

## Validation

- `git diff --check`
- `rg -n "T[B]D|T[O]DO"`
- confirm `docs/vtrace/` contains Mission, CONOPS, Requirements, and
  Specification Baseline only
- confirm 20 unique accepted target `SPEC-*` rows
- confirm all 28 accepted `REQ-*` rows have covered mappings
- confirm every specification has classification, verification, validation,
  owner, risk, and target status
- confirm current absence, target behavior, and unknowns remain distinct
- confirm the roles-check artifact records all eight roles and 24 findings
- confirm no unresolved P1/P2 review finding remains
- confirm no `Cargo.toml`, `src/`, or Rust source exists

## Status

Settled with `pass_with_risk` for Specification Baseline scope. The
standard-depth review found zero P1, eight P2, and sixteen P3 items. All P2
findings were amended in the baseline; no P1 or P2 remains open. P3 detail is
resolved or assigned to named later stages. Architecture remains unopened.
