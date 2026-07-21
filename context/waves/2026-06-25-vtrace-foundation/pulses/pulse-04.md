# Pulse 04: SPECIFICATION_BASELINE + real `.roles` panel + T1–T4 tier scope pass

## Goal

Stand up the real review panel, fold the four-tier SLA/capacity model into the
left-side artifacts, and author `docs/vtrace/SPECIFICATION_BASELINE.md` to a
`.roles` review fixed point.

## Changes

### Real `.roles` panel (was a single roster file)

- `.roles/parliament/` — 7 voice files: grid-planner, transmission-engineer,
  reliability-engineer, energy-economist, climate-engineer, ej-advocate,
  renewable-developer.
- `.roles/editorial/` — citation-auditor, scope-keeper, numeracy-checker.
- `.roles/stakeholders/` — residential-ratepayer, rural-coop, large-load,
  grid-operator, frontline-community.
- `.roles/panel-reviewer/panel.md` — illustrative power-systems peer panel.
- `.roles/ROLE.md` — rewritten as a four-tier role index.

### T1–T4 SLA/capacity tier scope pass (ROUTE-shaped)

User-directed scope addition: tier the whole system (beyond the three
interconnections) with per-tier SLAs.

- `MISSION.md`: NEED-007 (four-tier service hierarchy + per-tier SLA).
- `CONOPS.md`: OPS-006 (classify tier + check SLA conformance).
- `REQUIREMENTS.md`: REQ-014 (tier classification + SLA), REQ-015 (tier-SLA gap
  gating before adequacy).
- `SPECIFICATION_BASELINE.md`: System Tier Model (T1–T4) + SLA contract terms,
  DIM-13 (Tier-SLA Conformance), SPEC-011/SPEC-012, IF-004, and coverage/gate
  updates.

## Role review (against real role files)

- Parliament + editorial applied to the spec baseline and the tiered artifacts.
- Findings raised and applied: (1) DIM-10 benefit-cost overclaimed basis →
  `heuristic` + SPEC-UNK-003; (2) DIM-13 tier-SLA conformance risked reading as
  measured → `heuristic`, SLA thresholds marked target/provisional.
- Fixed point reached; no unresolved critical/major finding. Deferred: dimension
  pool/weights, SLA thresholds, N-2 adoption → corpus calibration wave / SPEC.

## Validation

- `proof check .`
- `git diff --check`

## Status

Settled. Output SHA: pending commit. Next stage: TRACE (`pulse-05`).
