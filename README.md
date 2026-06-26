# PYLON

**Grid 2.0** — a data-driven research and design project for upgrading the US
electric transmission grid.

PYLON applies the ROUTE/TIGRIS architectural bet to the power grid: score enough
of the existing transmission network on enough dimensions and the design space
tells you its own structure. The gaps — congested interfaces, missing interties,
low-redundancy load pockets, renewable interconnection bottlenecks, and
resilience-fragile corridors — are *found* in the scored corpus, not invented
from first principles. A transmission upgrade designed into a real, scored gap is
better evidence than one argued from conviction.

> PYLON is a research, analysis, and conceptual-design project. It is **not** an
> engineering study, a procurement plan, an interconnection application, or an
> advocacy brief, and it claims no utility, ISO/RTO, FERC, or NERC endorsement.

## The testable hypothesis

There is a set of ≤20 transmission corridors or interties that, if built or
upgraded to Grid 2.0 standards (high-capacity HVDC/HVAC interties, renewable
collector backbones, N-1/N-2 hardening, interregional transfer capability), would
produce disproportionate gains in reliability, renewable deliverability, and
congestion relief — and many align with interconnection-queue and planning-study
candidates that have stalled. **A rigorous null result is as valid as a positive
one.** If the corpus shows the grid is already near-optimal for a region, that is
the finding.

## Pipeline

```
CORPUS (score existing transmission) → RUBRIC CALIBRATES → GAP MAP
  → CONCEPT → SCORE → PARLIAMENT → DESIGN → HANDOFF
```

## Status

Greenfield. Currently establishing the planning baseline via the **VTRACE**
process (NASA-inspired V-model). See `docs/vtrace/` for the mission baseline and
`context/waves/` for execution history. No implementation code exists yet — the
implementation is the next dogfood build, governed by the VTRACE work packages.

## Key documents

- `PRODUCT_PLAN.md` — thesis, scope, waves, non-goals.
- `CLAUDE.md` — house rules and the analysis pipeline.
- `docs/vtrace/MISSION.md` — the leftmost VTRACE artifact (mission baseline).
- `.roles/ROLE.md` — the parliament and editorial review panel.
