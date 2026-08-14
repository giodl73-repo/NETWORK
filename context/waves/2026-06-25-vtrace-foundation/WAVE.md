# Wave: VTRACE Foundation

## Goal

Establish PYLON's VTRACE planning baseline before any implementation. Author the
minimum-slice VTRACE deliverables one at a time, each driven to a `.roles` review
fixed point, so later corpus, gap, and design work — and the implementation
itself — trace back to an explicit mission, requirements, and specification
baseline.

## Thesis

<<<<<<< HEAD
PYLON is the Grid 2.0 implementation build. Doing the V-model left side first means the
=======
PYLON is the Grid 2.0 dogfood build. Doing the V-model left side first means the
>>>>>>> origin/preserve/windows-reinstall-20260814
implementation is governed by accepted work packages, not invented mid-build.
The invariant this wave establishes: every downstream PYLON claim can name a
parent `NEED-*` / `REQ-*` / `SPEC-*` ID.

## Stage ledger

| Stage | File | Status | Roles | Findings | Decision | Next |
|---|---|---|---|---|---|---|
| MISSION | `docs/vtrace/MISSION.md` | settled | full panel (simulated) | 1 minor (economic framing) — applied | fixed point reached | CONOPS |
| CONOPS | `docs/vtrace/CONOPS.md` | settled | full panel (simulated) | 1 minor (source-label custody) — applied | fixed point reached | REQUIREMENTS |
| REQUIREMENTS | `docs/vtrace/REQUIREMENTS.md` | settled | full panel (simulated) | 1 minor (contingency basis) — applied as REQ-007 | fixed point reached | SPECIFICATION_BASELINE |
| SPECIFICATION_BASELINE | `docs/vtrace/SPECIFICATION_BASELINE.md` | settled | full panel (real `.roles`) | 2 minor (DIM-10, DIM-13 labels) — applied | pass_with_risk; fixed point | TRACE |
| TRACE | `docs/vtrace/TRACE.md` | settled | full panel (real `.roles`) | none (gaps exposed as deferred) | fixed point reached | VERIFICATION |
| VERIFICATION | `docs/vtrace/VERIFICATION.md` | settled | full panel (real `.roles`) | none | fixed point reached | REVIEW |
| REVIEW | `docs/vtrace/REVIEW.md` | settled | 8-lane gate | FIND-001/002 closed; FIND-003 accepted | pass_with_risk | minimum slice complete |
| ARCHITECTURE | `docs/vtrace/ARCHITECTURE.md` | settled | full panel (real `.roles`) | 1 minor (dep cycle) — applied | fixed point reached | INTERFACES |
| INTERFACES | `docs/vtrace/INTERFACES.md` | settled | full panel (real `.roles`) | none | fixed point reached | IMPLEMENTATION_PLAN |
| CODE_RIGOR | `docs/vtrace/CODE_RIGOR.md` | settled | full panel (real `.roles`) | none | fixed point reached | IMPLEMENTATION_PLAN |
| IMPLEMENTATION_PLAN | `docs/vtrace/IMPLEMENTATION_PLAN.md` | settled | full panel (real `.roles`) | none | pass | WORK_PACKAGES |
| WORK_PACKAGES | `docs/vtrace/WORK_PACKAGES.md` | settled | full panel (real `.roles`) | none | WP-001 ready | implementation wave |

## Pulse table

| Pulse | Title | Status | Outcome |
|------:|-------|--------|---------|
| 01 | MISSION baseline | settled | `docs/vtrace/MISSION.md` authored and driven to a role-review fixed point. |
| 02 | CONOPS | settled | Actors, 5 operating scenarios (`OPS-001..005`), assumptions, open questions; role-review fixed point. |
| 03 | REQUIREMENTS | settled | 13 requirements (`REQ-001..013`) traced to needs/CONOPS; role-review fixed point. |
| 04 | SPEC + roles + tiers | settled | Real `.roles` panel built; T1–T4 SLA tier model added (NEED-007, OPS-006, REQ-014/015); `SPECIFICATION_BASELINE.md` settled with DIM-01..13, tier specs, role-review fixed point. |
| 05 | TRACE | settled | Requirement trace `REQ-001..015` with honest greenfield gaps; role-review fixed point. |
| 06 | VERIFICATION | settled | VER matrix for `REQ-001..015`; process checks pass, implementation checks pending. |
| 07 | REVIEW | settled | 8-lane readiness gate; **pass_with_risk**; minimum VTRACE slice complete. |
| 08 | ARCHITECTURE | settled | 7 components (PKG-001..006 + review layer), downward-only deps; role-review fixed point. |
| 09 | INTERFACES | settled | IF-001..006 inventory with compatibility/change-control rules; role-review fixed point. |
| 10 | CODE_RIGOR | settled | CR-001..008 pre-code constraints (Rust); role-review fixed point. |
| 11 | IMPLEMENTATION_PLAN | settled | Bottom-up sequence WP-001..006; readiness decision `pass`. |
<<<<<<< HEAD
| 12 | WORK_PACKAGES | settled | Six runnable work packages for implementation automation; WP-001 `ready`; left side of the V complete. |
=======
| 12 | WORK_PACKAGES | settled | Six runnable work packages for CRAFT; WP-001 `ready`; left side of the V complete. |
>>>>>>> origin/preserve/windows-reinstall-20260814

## Success criteria

- MISSION names users, operating context, constraints, non-goals, and success
  criteria explicitly.
- Each VTRACE stage reaches a `.roles` fixed point before the next begins.
- Deferred items name a later stage or work package.
- `docs/vtrace/` minimum slice (MISSION, REQUIREMENTS, SPECIFICATION_BASELINE,
  TRACE, VERIFICATION, REVIEW) exists before implementation work packages start.
