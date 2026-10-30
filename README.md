# PYLON

Source access: this repository is private; GitHub source/archive/research links
require authorized access. The [public WASM demo](https://giodl73-repo.github.io/PYLON/)
and its site-local downloads need no account. Owner, portable subset and review
triggers: [access record](context/waves/2026-10-29-private-source-access/README.md).

**Grid 2.0 — evidence-gated transmission-network analysis and conceptual design.**

**A transmission line is valuable only when it improves a measured grid promise.**

PYLON scores corridors and interfaces across transfer capability, congestion,
redundancy, interconnection headroom, resilience, access, and cost. It turns
grid-upgrade arguments into inspectable corpus, tier, and gap artifacts.

**Series:** [Applied Systems](https://github.com/giodl73-repo/giodl73-repo/blob/main/series/applied-systems.md)

## Explore in your browser

[Open the Rust-powered capacity sandbox](https://giodl73-repo.github.io/PYLON/).
Adjust synthetic branch ratings, demand and a uniform multiplier; compare summed ratings and the arithmetic remaining after largest-branch loss. Share a scenario or export JSON with the dated source reference. This does not solve electrical flows or establish reliability, deliverability or NERC compliance. The first promoted transmission finding remains held.
Build and scope: [browser explorer](docs/browser-explorer.md).

## Inspect the historical source

[Compare the BPA historical figures](https://giodl73-repo.github.io/PYLON/#historical-source)
from the preserved August 2014 DOE/EA-1937 FONSI: 3100 MW described pre-project,
3220 MW proposed, north to south. Rust derives a 120 MW proposed increment,
approximately 3.87% of the 3100 MW starting figure. One proposal is not a measured
time series, current rating or completed gain. Original PDF, retrieval record,
typed transcription and unchanged older sandbox reference have SHA-256 custody.
[Source scope](docs/historical-source-note.md) · [Accepted WP-008](docs/vtrace/WP-008.md).
The source view is independent of the synthetic grid; the first public run remains held.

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

PYLON's public demo is available as a reference model for transmission-network
evidence discipline. To scope the first public run or contribute source
surfaces, start with [`docs/adoption/README.md`](docs/adoption/README.md).

The [first public run review boundary](docs/adoption/first-public-run-review-boundary.md)
keeps `PYL-PF-05` visible: no promoted corpus, gap, corridor, design, tier/SLA,
reliability, compliance, procurement, regulatory, advocacy, or build claim can
leave scoping until the seven-voice parliament, three editorial roles, source
labels, held claims, regeneration command, and downstream owner acceptance are
recorded.

### Reuse boundary

PYLON is currently a specialist transmission-analysis product, not a supported
cross-repository library. Its evidence taxonomy, DIM-01..13 scoring, service
tiers, gap policy, and CLI remain product-local. The `pylon-network` crate is
also pre-release: no portfolio repository declares a PYLON dependency or owns
compatibility tests for its graph types.

The Infrastructure 2.0 family shares an evidence-first method, not a supported
PYLON dependency. GAUGE and BASIN adapted early scoring implementation, but
neither pins a PYLON crate or owns compatibility proof; copied source is not a
stable provider contract. Family roadmaps, copied fixtures, and the draft
first-public-run intake are likewise not adoption records. A direct reuse
posture requires a named downstream consumer, a bounded versioned contract, and
consumer-owned compatibility proof. Until then, each domain owns its semantics
and any adapted implementation.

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
- [`.pitfall/PITFALL.md`](.pitfall/PITFALL.md)

## License

PYLON uses separate licenses for software and content. Source code,
executable scripts, tests, configuration, and ordinary software
documentation are MIT-licensed (copyright Gio Della-Libera). Original
non-software content is licensed CC BY-NC 4.0 (copyright Gio Della-Libera);
commercial use of that content requires separate written permission.
Third-party material remains under its own terms.
See [LICENSE](./LICENSE) for the complete notice.

## Show someone

Hand a planner or implementer the dual-audience path without a maintainer tour:

- [SHOWCASE.md](SHOWCASE.md) — short Grid 2.0 path (research lab framing only)
