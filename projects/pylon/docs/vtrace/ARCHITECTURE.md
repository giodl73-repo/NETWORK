# Architecture

## Scope

Repo: PYLON

Architecture type: target (greenfield). This describes the intended system shape
that satisfies `REQUIREMENTS.md` and `SPECIFICATION_BASELINE.md`. No components
are built yet; boundaries and dependency direction are decided here so work
packages can be allocated cleanly.

## Architecture Summary

PYLON is a layered pipeline: public energy/infrastructure data becomes a typed,
labelled corpus; the corpus becomes a transmission graph; the graph and corpus
feed dimension scoring; scores feed tier classification and SLA-conformance;
tier/score outputs feed gap analysis and conceptual design; everything passes the
`.roles` review gate before promotion. The grid graph kernel is the primitive
every other layer depends on, mirroring ROUTE's network-first shape. Layers
depend strictly downward — no cycles — so each can be built and verified in
isolation.

## Components

| Component | Boundary ID | Responsibility | Requirement IDs | Interfaces | Evidence |
|---|---|---|---|---|---|
| `pylon-network` (grid kernel) | PKG-001 | Typed graph (Bus/Line/interface), stable identity, topology metrics (DIM-08), N-1 redundancy (DIM-02). | REQ-004, REQ-005, REQ-007 | IF-005 (lib API) | future VER-004/005/007 |
| `pylon-corpus` (corpus + data) | PKG-002 | Corpus file IO + schema, `data/sources.md` registry, evidence labels. | REQ-001, REQ-002, REQ-003 | IF-001, IF-002 | future VER-001/002/003 |
| `pylon-score` (scoring) | PKG-003 | Dimension pool DIM-01..13, 0–10 scoring, rubric calibration + versioning. | REQ-006 | IF-003 | future VER-006 |
| `pylon-tier` (tier/SLA) | PKG-004 | Tier classification T1–T4, SLA terms, DIM-13 conformance, tier-SLA gaps. | REQ-014, REQ-015 | IF-004 | future VER-014/015 |
| `pylon-gap` (gap analysis) | PKG-005 | Plot dimension space, find empty regions, record null results. | REQ-008 | (internal) | future VER-008 |
| `pylon-cli` (orchestration) | PKG-006 | Commands that drive the pipeline and emit artifacts. | REQ-001 (regen path) | IF-006 (CLI) | future VER-001 |
| review layer (`.roles/`) | — (docs, not a crate) | Parliament + editorial gate, scope boundary. | REQ-009, REQ-010, REQ-011 | review records | EVID-009/010/011 |

## Package / Language Boundaries

Detailed inventory belongs in `PACKAGE_BOUNDARIES.md` (deferred). Summary:

| Boundary ID | Crate / Module | Language | Responsibility | Allowed Dependencies |
|---|---|---|---|---|
| PKG-001 | `pylon-network` | Rust | Graph primitive + metrics | (none internal) |
| PKG-002 | `pylon-corpus` | Rust | Corpus IO, labels, sources | PKG-001 (types) |
| PKG-003 | `pylon-score` | Rust | Dimension scoring | PKG-001, PKG-002 |
| PKG-004 | `pylon-tier` | Rust | Tier + SLA conformance | PKG-001, PKG-003 |
| PKG-005 | `pylon-gap` | Rust | Gap/null analysis | PKG-003, PKG-004 |
| PKG-006 | `pylon-cli` | Rust | Orchestration | PKG-001..005 |

Dependency direction is strictly downward (CLI → gap → tier → score → corpus →
network). The review layer is docs/process, not a build dependency.

## Data Flow

```text
public sources (EIA / HIFLD / ISO-RTO / FERC / NERC)
  -> [FLETCH fetch + cache]            (planned external acquisition)
  -> pylon-corpus  (typed, labelled corpus entries; data/sources.md)
  -> pylon-network (transmission graph; identity, topology, N-1)
  -> pylon-score   (DIM-01..13 scores, calibrated rubric)
  -> pylon-tier    (T1-T4 classification, SLA conformance / DIM-13)
  -> pylon-gap     (gap map, empty regions, null results)
  -> design proposals  (conceptual Grid 2.0 upgrades)
  -> .roles review     (parliament + editorial gate)
  -> reports / artifacts
```

## Dependencies

| Dependency | Purpose | Boundary / Risk | Verification |
|---|---|---|---|
| `petgraph` | Graph data structure + algorithms in PKG-001. | Well-scoped; low risk. | future cargo test |
| `serde` / `csv` | Corpus + data IO in PKG-002. | Low risk. | future cargo test |
| `clap` | CLI in PKG-006. | Low risk. | future cargo test |
| FLETCH (portfolio) | Source-byte/paged data acquisition + cache manifests. | Planned; not yet wired. Avoid TRACKER-relative paths (CON). | intake + future gate |
| PROOF (portfolio) | Markdown QA for docs/artifacts. | Tool/CLI relationship, not runtime. | `proof check .` (active) |
| METIS-CORE / RLINE (portfolio) | Optional graph partitioning / shared kernels for gap analysis. | Deferred until gap wave. | deferred |

## Failure Modes

| Failure Mode | Impact | Mitigation | Evidence |
|---|---|---|---|
| Missing/blocked source for a corpus quantity. | Incomplete score. | Hold row with `source-needed` label (REQ-005); never fabricate. | future VER-005 |
| Element lacks stable identity. | Unsafe joins across layers. | Reject/hold at PKG-002 schema gate (SPEC-001). | future VER-004 |
| Rubric not yet calibrated. | Scores provisional. | Label provisional; calibrate from corpus (REQ-006). | future VER-006 |
| Graph disconnected at a bus. | N-1 headroom undefined. | Report as a reliability finding, not a crash (DIM-02/05). | future VER-007 |
| Tier assigned on assumption. | False SLA conformance. | Hold element if tier inputs missing (OPS-006). | future VER-014 |

## Open Risks

- External data openness (SPEC-UNK-001/002) may force proxy-heavy early corpus.
- FLETCH integration is planned, not proven; until then acquisition is manual.
- Partitioning needs (METIS-CORE) are unproven until the gap wave.

## Role Review Notes

| Role Lens | Architecture Impact | Disposition |
|---|---|---|
| Systems engineering / Scope Keeper | Layered, downward-only dependencies; review layer correctly modeled as docs, not a crate. | pass |
| Transmission Engineer | N-1 and topology live in the graph primitive; disconnected-bus failure mode handled as a finding. | pass |
| Optimization / network lens | Initial draft let `pylon-corpus` depend on `pylon-score`, risking a cycle; resolved by making score depend on corpus (one-way). | resolved |
| Citation Auditor / Numeracy Checker | No quantities or arithmetic asserted. | pass |

Fixed-point note: one actionable finding (potential dependency cycle) was raised
and applied by fixing the dependency direction. No unresolved critical/major
finding. Detailed package boundaries deferred to `PACKAGE_BOUNDARIES.md`.

## PKG-007: Portable browser adapter (WP-007)

Accepted extension: pylon-web depends only on pylon-network and serialization/WASM bindings. Browser worker owns initialization and runs; JavaScript owns controls and rendering, never graph arithmetic. No product dependency for other repos. Role fixed point: Transmission/Reliability resolve arithmetic-only versus physical-flow claims; Scope Keeper passes separate adapter boundary; Citation Auditor passes separate reference fixture.
