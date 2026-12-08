# Pulse 05: TRACE

## Goal

Author `docs/vtrace/TRACE.md` and drive it to a `.roles` review fixed point. One
VTRACE deliverable only.

## Changes

- Add `docs/vtrace/TRACE.md`: requirement trace for `REQ-001..015` linking
  need/constraint/scenario → spec → planned design/work-package → planned
  verification → validation → evidence; cross-stage coverage; unknowns/deferrals
  trace; an explicit "Honest Gaps" section recording greenfield gaps (no `WP-*`
  or `EVID-*` yet) as deferred rather than faked.

## Role review (against real role files)

| Role | Disposition | Note |
|---|---|---|
| Scope Keeper / Citation Auditor / Numeracy Checker | pass | Links only; no quantities/arithmetic. |
| Requirements-traceability lens | pass | Every REQ maps to a need/scenario and spec; gaps labelled. |
| Reliability Engineer / Grid Planner | pass | N-1 basis and tier-SLA gating traced; NEED-007 → REQ-014/015 → SPEC-011/012. |

Fixed point: no change required; the matrix's job is exposing greenfield gaps,
recorded as `deferred`/`planned`. No unresolved critical/major finding.

## Validation

- `proof check .`
- `git diff --check`

## Status

Settled. Output SHA: pending commit. Next stage: VERIFICATION (`pulse-06`).
