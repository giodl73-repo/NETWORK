# Pulse 02: CONOPS

## Goal

Author `docs/vtrace/CONOPS.md` and drive it to a `.roles` review fixed point.
One VTRACE deliverable only.

## Changes

- Add `docs/vtrace/CONOPS.md`: 6 actors, 5 operating scenarios
  (`OPS-001..OPS-005`), operational assumptions, role review notes, open
  questions. Each scenario names the parent `NEED-*` it serves.

## Role review (simulated panel)

| Role | Disposition | Note |
|---|---|---|
| Scope Keeper | pass | Workflows only; no corridor/gap/design prescribed. |
| Citation Auditor | pass | No quantitative claims. |
| Numeracy Checker | pass | No arithmetic/units. |
| Grid Planner / Reliability Engineer | pass | Contingency + reliability evidence required before promotion. |
| Renewable Developer | pass | Queue deliverability stays inspectable. |
| Climate / EJ | pass | Resilience + siting kept in scope. |
| Data steward | finding → resolved | Added Data steward actor + source-needed hold path (OPS-001). |

Fixed point: 1 minor finding raised and applied; no unresolved critical/major
finding. Deferred: dimension pool (REQUIREMENTS/SPEC), data sources/cadence
(VERIFICATION), contingency basis (SPEC).

## Validation

- `git diff --check`
- `proof check .`

## Status

Settled. Output SHA: pending commit. Next stage: REQUIREMENTS (`pulse-03`).
