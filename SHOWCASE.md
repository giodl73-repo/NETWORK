# PYLON Showcase — Grid 2.0

**Who this is for:** someone you would hand the repo to for 15–30 minutes —
an **infrastructure planner / researcher** asking where the grid fails a
measured promise, or a **CLI implementer** wiring corpus → score → tier → gap.

**Posture:** evidence-gated transmission-network analysis and conceptual design.
**Not** a power-flow model of record, stability study, interconnection
application, procurement plan, or utility / ISO-RTO / FERC / NERC / state
endorsement. Fixture-backed baseline is implemented; first cited end-to-end
public finding is the next milestone.

| Audience | Open this first | Time |
|---|---|---|
| Planner / researcher | [Adoption / first public run](docs/adoption/README.md) | 15–25 min |
| CLI implementer | README crate table + `pylon-cli --help` | 10–20 min |
| Either | This file → worksheet | 15–30 min |

## One-minute pitch

**A transmission line is valuable only when it improves a measured grid promise.**

Queue size, renewable potential, and a line on a map do not prove deliverability.
PYLON scores corridors and interfaces across transfer capability, congestion,
redundancy, interconnection headroom, resilience, access, and cost — then keeps
null results when the evidence does not support an intervention.

```text
CORPUS -> SCORE -> TIER-SLA -> GAP -> CONCEPT -> REVIEW -> DESIGN
```

## Two doors

### A. Planner / researcher path

**Question PYLON answers well:** *Where do transfer, congestion, redundancy,
resilience, or interconnection headroom fail a named service promise?*

| Step | What to look at | Why |
|---|---|---|
| 1 | README “Why this matters” + boundary callout | Claim fence first |
| 2 | [Adoption guide](docs/adoption/README.md) | Safe public-use path |
| 3 | [First public run worksheet](docs/adoption/first-public-run-worksheet.md) | Narrow one interface/question |
| 4 | Family method in README | Shared Infra 2.0 spine |

**Do not say:** reliability compliance, interconnection approval, project
selection, or model-of-record power flow.

### B. CLI implementer path

**Question PYLON answers well:** *Which crates own network, corpus, score, tier,
gap, and the CLI front door?*

| Crate | Responsibility |
|---|---|
| `pylon-network` | Transmission elements and graph contracts |
| `pylon-corpus` | Evidence-labelled corridor corpus validation |
| `pylon-score` | DIM-01..13 score artifacts |
| `pylon-tier` | Tier-SLA classification and shortfalls |
| `pylon-gap` | Gap analysis and explicit nulls |
| `pylon-cli` | Corpus, score, tier-SLA, gap commands |

```powershell
cargo run -p pylon-cli -- --help
cargo test --workspace
```

## Claim packet (this showcase)

| Field | Value |
|---|---|
| Claim text | PYLON can be shown as Grid 2.0 evidence discipline with a fixture-backed pipeline and a narrow first-run path. |
| Audience | Grid/infrastructure researchers; CLI implementers. |
| Evidence | README crates + method; adoption docs; workspace tests. |
| Validation | Fixture-backed implementation baseline; not a cited public finding yet. |
| Limitations | First cited end-to-end transmission analysis still the next public milestone. |
| Non-claims | Power-flow model of record, NERC/FERC compliance, procurement, endorsement. |

## Where not to start

| Avoid… | Why |
|---|---|
| Full interconnection queue boil-the-ocean | Hides the method under data logistics |
| Treating DIM scores as dispatch instructions | Wrong product layer |

## Related

- Family hub: [`../README.md`](../README.md)
- Product plan: [`PRODUCT_PLAN.md`](PRODUCT_PLAN.md)
- VTRACE docs: [`docs/vtrace/`](docs/vtrace)
