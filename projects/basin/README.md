# BASIN

Source access: this repository is private; GitHub source/archive/research links
require authorized access. The [public WASM demo](https://giodl73-repo.github.io/BASIN/)
and its site-local downloads need no account. Owner, portable subset and review
triggers: [access record](context/waves/2026-10-29-private-source-access/README.md).

**Water 2.0 — multi-scale water supply and conveyance analysis.**

**Water adequacy is not reservoir volume. It is a promise from source to user.**

BASIN scores water-system elements across supply, demand, storage, conveyance,
drought resilience, reuse, leakage, and access. It keeps scale, jurisdiction,
rights, hydrologic basis, and demand basis attached to every conclusion.

**Series:** [Applied Systems](https://github.com/giodl73-repo/giodl73-repo/blob/main/series/applied-systems.md)

## Infrastructure 2.0 family

BASIN is one domain implementation of a shared evidence-first method:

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

> BASIN is a research and conceptual-design project. It is not an engineering
> study, hydraulic model of record, water-rights determination, environmental
> review, or advocacy brief, and it claims no agency, basin-authority, tribal,
> or international-body endorsement.

## Use BASIN

[Compare frozen Lees Ferry streamflow](https://giodl73-repo.github.io/BASIN/#usgs-source):
select matching months or full water years 2023/2024 from USGS daily mean discharge
at station 09380000. Inspect coverage, approved daily means/extrema and all original
qualifiers. Missing or other-qualified days withhold complete-period means; leap
day remains. Observed cfs is not allocable supply, firm yield or conveyance AF.
The source task is independent of the fictional graph below. [Source registry](data/sources.md)
and [WP-WEB-002](docs/vtrace/WP_WEB_002.md) retain scope and custody.
Verify: `python tools/usgs_source.py`. Native source replay:
`cargo run -p basin-web --bin basin-browser -- fixtures/usgs-query-annual.json`.

[Open the synthetic conveyance workbench](https://giodl73-repo.github.io/BASIN/):
select a fictional local node, change a link rating or disable a link, and compare
incident ratings with the rating remaining after its largest incident loss.
The same Rust network library runs locally as WebAssembly in a worker. These
undirected graph ratings do not establish hydraulic flow, water availability,
rights, water quality or safe access; unassessed constraints remain null.
Nothing is uploaded or stored. Download the graph results, fixtures and WASM.

Build: `python tools/build-pages.py` with Rust 1.95.0 and the WASM target.
Verify: `cargo test --locked --workspace --all-targets`, strict workspace Clippy,
`npm ci`, `npx playwright install chromium`, and `npm test`. Native browser replay:
`cargo run -p basin-web --bin basin-browser -- fixtures/browser-reset.json`.
Scope and role review: [WP-WEB-001](docs/vtrace/WP_WEB_001.md).

BASIN's public demo is available as a reference model for water-system evidence
discipline. To scope the first public run or contribute source surfaces, start
with [`docs/adoption/README.md`](docs/adoption/README.md).

### Reuse boundary

BASIN is intentionally a domain-specific reference implementation, not a
shared portfolio library. Infrastructure 2.0 repositories share an
evidence-first method and crate topology, but BASIN's hydrology, rights,
demand, and conveyance types belong here. Reuse the method by comparison, not
through cross-repository crate dependencies. Extract a shared contract only
when a named downstream adopter needs the same stable type or schema in at
least two domains.

## Why this matters

A system can have water on paper and still fail during drought, peak demand,
conveyance loss, contamination, or rights conflict. BASIN turns those failure
modes into explicit dimensions and service tiers before a project is proposed.

The transferable principle is: **capacity claims are meaningless without their
time horizon, demand basis, conveyance path, and rights context.**

## What is implemented

| Crate | Responsibility |
|---|---|
| `basin-network` | Water sources, storage, conveyance, demand, and scale contracts. |
| `basin-corpus` | Evidence-labelled water corpus parsing and validation. |
| `basin-score` | DIM-01..13 score artifacts. |
| `basin-tier` | Tier-SLA classification and shortfall reporting. |
| `basin-gap` | Scale-filtered gap analysis and null-result reporting. |
| `basin-cli` | CLI front door for corpus, score, tier-SLA, and gap commands. |

## Evidence status

The implementation baseline is complete and fixture-backed. The next public
milestone is the first cited end-to-end water-system analysis with reproducible
source manifests.

## Next public run

The first public BASIN finding should be deliberately narrow: one basin,
utility service area, conveyance path, drought scenario, reuse question, or
access gap with reproducible source manifests.

| Need | Example Source Surface |
|---|---|
| Supply and demand basis | agency water plans, hydrologic records, demand forecasts. |
| Storage and conveyance | reservoir, canal, pipe, pump, loss, and outage records. |
| Drought or contamination exposure | drought plans, water-quality notices, emergency declarations. |
| Rights and jurisdiction | public water-rights records, compacts, agency boundaries. |

The first run should prove the evidence workflow and gap classification. It
should not claim hydraulic model-of-record status, rights determination,
engineering readiness, environmental clearance, project selection, or agency,
basin-authority, tribal, or international-body endorsement.

## Quick start

```powershell
cargo run -p basin-cli -- --help
cargo run -p basin-cli -- gap --help
cargo test --workspace
```

## Method

```text
CORPUS -> SCORE -> TIER-SLA -> GAP -> CONCEPT -> REVIEW -> DESIGN
```

Every element carries a scale and basin or jurisdiction. Supply-reliability
claims retain their hydrologic and demand basis.

## Documentation

- [`PRODUCT_PLAN.md`](PRODUCT_PLAN.md) — scope, product shape, and next work.
- [`docs/adoption/`](docs/adoption) — first public run scoping and source contribution path.
- [`docs/vtrace/`](docs/vtrace) — VTRACE requirements, architecture, trace, and verification.
- [`context/waves/`](context/waves) — repo-local execution history.
- [`.roles/ROLE.md`](.roles/ROLE.md) — adversarial review panel.

## License

MIT. See [`LICENSE`](LICENSE).
