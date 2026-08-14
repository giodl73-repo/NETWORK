# PYLON

<<<<<<< HEAD
**Grid 2.0 — evidence-gated transmission-network analysis and conceptual design.**

**A transmission line is valuable only when it improves a measured grid promise.**

PYLON scores corridors and interfaces across transfer capability, congestion,
redundancy, interconnection headroom, resilience, access, and cost. It turns
grid-upgrade arguments into inspectable corpus, tier, and gap artifacts.

**Series:** [Applied Systems](https://github.com/giodl73-repo/giodl73-repo/blob/main/series/applied-systems.md)

## Infrastructure 2.0 family

PYLON is one domain implementation of a shared evidence-first method:

```text
PUBLIC SOURCES → CORPUS → SCORE → SERVICE PROMISE → GAP MAP
                                                     ↓
                                      CONCEPT → REVIEW → DESIGN
```

| Lane | Repositories |
|------|--------------|
| Movement | [ROUTE](https://github.com/giodl73-repo/ROUTE), [GAUGE](https://github.com/giodl73-repo/GAUGE), [TARMAC](https://github.com/giodl73-repo/TARMAC), [HARBOR](https://github.com/giodl73-repo/HARBOR) |
| Lifelines | [PYLON](https://github.com/giodl73-repo/PYLON), [PACKET](https://github.com/giodl73-repo/PACKET), [BASIN](https://github.com/giodl73-repo/BASIN), [DRAIN](https://github.com/giodl73-repo/DRAIN) |
| Public access | [SHIELD](https://github.com/giodl73-repo/SHIELD), [SLATE](https://github.com/giodl73-repo/SLATE) |
| Civic boundaries | [ZONES](https://github.com/giodl73-repo/ZONES) |

The family shares evidence labels, explicit scale and demand bases, T1–T4
service promises where meaningful, adversarial review, and acceptance of a
rigorous null result. Each repository owns its domain semantics and safety
boundary.

> PYLON is not a power-flow model of record, stability study, interconnection
> application, procurement plan, or advocacy brief, and it claims no utility,
> ISO/RTO, FERC, NERC, or state endorsement.

## Use PYLON

PYLON is public and open to use as a reference model for transmission-network
evidence discipline. To scope the first public run or contribute source
surfaces, start with [`docs/adoption/README.md`](docs/adoption/README.md).

## Why this matters

Queue size, renewable potential, and a line on a map do not prove deliverability
or reliability. PYLON requires each proposed intervention to name the scored
gap, evidence basis, operating horizon, and service tier it improves.

## What is implemented

| Crate | Responsibility |
|---|---|
| `pylon-network` | Transmission elements and graph contracts. |
| `pylon-corpus` | Evidence-labelled corridor corpus validation. |
| `pylon-score` | DIM-01..13 score artifacts. |
| `pylon-tier` | Tier-SLA classification and shortfalls. |
| `pylon-gap` | Gap analysis and explicit null results. |
| `pylon-cli` | Corpus, score, tier-SLA, and gap commands. |

The implementation baseline is complete and fixture-backed. The first cited
end-to-end transmission analysis is the next public milestone.

## Next public run

The first public PYLON finding should be deliberately narrow: one source-backed
transmission interface, congestion pattern, resilience exposure, or
interconnection-headroom question with reproducible source manifests.

| Need | Example Source Surface |
|---|---|
| Transfer or congestion evidence | ISO/RTO reports, interface limits, congestion data, planning cases. |
| Interconnection headroom | Queue records, deliverability screens, upgrade studies. |
| Resilience or redundancy | outage reports, contingency studies, weather or fire exposure, restoration notes. |
| Cost and project posture | public planning portfolios, transmission plans, cost allocation records. |

The first run should prove the evidence workflow and gap classification. It
should not claim power-flow model-of-record status, reliability compliance,
interconnection approval, procurement readiness, project selection, or utility,
ISO/RTO, FERC, NERC, or state endorsement.

## Quick start

```powershell
cargo run -p pylon-cli -- --help
cargo test --workspace
```

## Method

```text
CORPUS -> SCORE -> TIER-SLA -> GAP -> CONCEPT -> REVIEW -> DESIGN
```

## Documentation

- [`PRODUCT_PLAN.md`](PRODUCT_PLAN.md)
- [`docs/adoption/`](docs/adoption)
- [`docs/vtrace/`](docs/vtrace)
- [`context/waves/`](context/waves)
- [`.roles/ROLE.md`](.roles/ROLE.md)

## License

MIT. See [`LICENSE`](LICENSE).

## Show someone

Hand a planner or implementer the dual-audience path without a maintainer tour:

- [SHOWCASE.md](SHOWCASE.md) — short Grid 2.0 path (research lab framing only)
=======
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
>>>>>>> origin/preserve/windows-reinstall-20260814
