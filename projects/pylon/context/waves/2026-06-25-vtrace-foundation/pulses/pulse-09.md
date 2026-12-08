# Pulse 09: INTERFACES

## Goal

Author `docs/vtrace/INTERFACES.md` and drive it to a `.roles` review fixed point.
One VTRACE deliverable only.

## Changes

- Add `docs/vtrace/INTERFACES.md`: inventory IF-001..006 (corpus file, sources
  registry, rubric record, tier/SLA record, `pylon-network` API, `pylon` CLI),
  per-interface details, compatibility/change-control rules, and open questions.

## Role review (against real role files)

| Role | Disposition | Note |
|---|---|---|
| Scope Keeper | pass | Restates/extends controlled contracts; no scoring/design. |
| Configuration/change-control lens | pass | Every interface has a compatibility rule + change-control trigger. |
| Citation Auditor | pass | IF-002 hardens the citation boundary. |
| Transmission Engineer | pass | IF-005 exposes N-1/topology as typed queries, not panics. |

Fixed point: no change required. No unresolved critical/major finding. Schema and
output formats deferred to IFQ-001..003.

## Validation

- `proof check .`
- `git diff --check`

## Status

Settled. Output SHA: pending commit. Next stage: IMPLEMENTATION_PLAN / CODE_RIGOR.
