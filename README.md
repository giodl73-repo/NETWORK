# PYLON

**Grid 2.0 — evidence-gated transmission-network analysis and conceptual design.**

**A transmission line is valuable only when it improves a measured grid promise.**

PYLON scores corridors and interfaces across transfer capability, congestion,
redundancy, interconnection headroom, resilience, access, and cost. It turns
grid-upgrade arguments into inspectable corpus, tier, and gap artifacts.

**Series:** [Applied Systems](https://github.com/giodl73-repo/giodl73-repo/blob/main/series/applied-systems.md)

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
