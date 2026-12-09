# Work Packages

## Scope

Repo: PYLON. Six implementation work packages that build the pipeline bottom-up.
Each is sized for an implementing agent (implementation automation) to run end-to-end: pick the lowest
unblocked WP, satisfy entry criteria, implement only the named surfaces, run the
verification commands, meet exit criteria, record the pulse, commit.

Product boundary rule: VTRACE/work-package/proof/readiness/evidence concepts are
**not** product features. Do **not** add `work-package`, `prove`, `readiness`, or
`evidence` subcommands. The CLI's product surface is corpus/score/tier/gap only.

## Work Package Table

| ID | Objective | Parent IDs | Affected Surfaces | Entry Criteria | Exit Criteria | L0 / L1 / L2 | Status |
|---|---|---|---|---|---|---|---|
| WP-001 | Transmission graph kernel: identity, incident capacity, N-1 headroom, topology metrics | REQ-004/005/007, SPEC-001/005, IF-005, PKG-001, CR-001..008 | `Cargo.toml`, `crates/pylon-network/**` | Cargo available; greenfield workspace. | Meet the exit criteria listed under WP-001 below. | L0: `cargo test -p pylon-network` / L1: workspace fmt+clippy+test / L2: n/a | done |
| WP-002 | Corpus model + `corpus/SCHEMA.md` + `data/sources.md` + evidence labels + hold/reject | REQ-001/002/003/009, REQ-005 corpus gates, SPEC-002/003/009, IF-001/002, PKG-002 | `crates/pylon-corpus/**`, `corpus/SCHEMA.md`, `data/sources.md` | PKG-001 types available. | Meet the exit criteria listed under WP-002 below. | L0: `cargo test -p pylon-corpus` + `proof check .` / L1: workspace / L2: n/a | done |
| WP-003 | Dimension scoring DIM-01..13 (0–10) + rubric version record | REQ-006, SPEC-004, IF-003, PKG-003 | `crates/pylon-score/**` | PKG-001 and PKG-002 available. | Meet the exit criteria listed under WP-003 below. | L0: `cargo test -p pylon-score` / L1: workspace / L2: n/a | done |
| WP-004 | Tier T1–T4 classification + SLA conformance (DIM-13) + tier-SLA gap | REQ-014/015, SPEC-011/012, IF-004, PKG-004 | `crates/pylon-tier/**` | PKG-001 and PKG-003 available. | Meet the exit criteria listed under WP-004 below. | L0: `cargo test -p pylon-tier` / L1: workspace / L2: n/a | done |
| WP-005 | Gap analysis: empty-region finder + null result | REQ-008, SPEC-006, PKG-005 | `crates/pylon-gap/**` | PKG-003 and PKG-004 available. | Meet the exit criteria listed under WP-005 below. | L0: `cargo test -p pylon-gap` / L1: workspace / L2: n/a | done |
| WP-006 | `pylon` CLI: corpus/score/tier-sla/gap commands + reproducible artifacts | REQ-001, IF-006, PKG-006 | `crates/pylon-cli/**` | PKG-001 through PKG-005 available. | Meet the exit criteria listed under WP-006 below. | L0: `cargo run -p pylon-cli -- --help` / L1: workspace / L2: end-to-end demo | done |

## Work Package Details

### WP-001: Transmission graph kernel

Objective: a `pylon-network` crate that models the grid as an undirected,
capacity-weighted graph and exposes the load-bearing metrics.

Parent requirements: REQ-004, REQ-005, REQ-007.
Parent specs: SPEC-001 (identity), SPEC-005/SPEC-CB-01 (N-1).
Boundary/interface: PKG-001, IF-005. Code rigor: CR-001..008.

Product files to create:

- `Cargo.toml` (workspace, members include `crates/pylon-network`).
- `crates/pylon-network/Cargo.toml` (deps: `petgraph`, `serde`, `thiserror`).
- `crates/pylon-network/src/lib.rs` with:
  - `Bus { id, name, kv }`, `Line { id, capacity_mw }` (serde-derived).
  - `Grid` over `petgraph` undirected graph + `id -> NodeIndex` index.
  - `add_bus` (reject duplicate id), `add_line` (reject unknown bus / non-positive
    capacity), with a `GridError` enum (`thiserror`).
  - `bus_count`, `line_count`, `incident_capacity_mw(id)`,
    `n_minus_1_headroom_mw(id)` (= incident − largest incident line),
    `degree(id)` and a connectivity/path-diversity metric for DIM-08.

Entry criteria:

- [x] `cargo` toolchain available.
- [x] No existing `crates/` (greenfield at WP start).

Exit criteria:

- [x] Workspace compiles; `cargo test -p pylon-network` green.
- [x] Tests cover: build graph; incident capacity sums ratings; N-1 headroom
      removes the largest incident line; single-line bus → 0 headroom; duplicate
      bus and non-positive capacity rejected with typed errors (CR-003/CR-004).
- [x] No `unwrap`/`panic!` in lib paths except tests (CR-006); `clippy -D warnings`
      clean (CR-005).

Verification commands:

```powershell
cargo fmt --check
cargo clippy -p pylon-network -- -D warnings
cargo test -p pylon-network
```

Validation levels:

| Level | Required | Commands / Evidence |
|---|---|---|
| L0 | yes | `cargo test -p pylon-network` |
| L1 | yes | `cargo fmt --check`, `cargo clippy --workspace -- -D warnings`, `cargo test --workspace` |
| L2 | no | n/a (no pipeline yet) |

Boundary control:

| Boundary ID | Allowed Changes | Forbidden Changes | Integration |
|---|---|---|---|
| PKG-001 | `crates/pylon-network/**`, workspace `Cargo.toml` | scoring, tier, CLI, corpus logic | no |

Git execution: branch `wp-001-network`; one commit `PYLON: WP-001 graph kernel`;
push when L1 green; stop when exit criteria met (do not start WP-002).

VTRACE-only closeout: set EVID-004/005/007 to passed; mark TRACE rows REQ-004/005/007
`implemented`; record pulse.

Status: done.

### WP-002: Corpus model, schema, sources, labels

Objective: `pylon-corpus` crate + `corpus/SCHEMA.md` + `data/sources.md` that
represent one element as a labelled, sourced, tiered corpus entry, and hold/reject
unidentified or uncited rows.

Parent: REQ-001/002/003/005, SPEC-002/003/009, IF-001/002, PKG-002.

Product surfaces:

- `crates/pylon-corpus/src/lib.rs`: `EvidenceLabel` enum (implemented, heuristic,
  simulated, proxy, planned, held, source-needed, confidence-limited); `Quantity {
  value, unit, label, source_id }`; `CorpusEntry { id, type, termini, states, tier,
  sla, quantities, scores }`; load/validate from markdown+frontmatter; `validate()`
  returns held/rejected reasons (missing id, uncited quantity without label).
- `corpus/SCHEMA.md`: the frontmatter + dimension-block schema (IF-001).
- `data/sources.md`: the source registry format with one seed example (IF-002).

Exit criteria:

- [ ] `cargo test -p pylon-corpus` green; tests cover missing-id reject, uncited
      quantity held, label preservation (CR-007).
- [ ] `proof check .` clean on new docs.

Verification:

```powershell
cargo test -p pylon-corpus
proof check .
```

Boundary: PKG-002; may depend on PKG-001 types only. Git: branch `wp-002-corpus`.
Status: done.

### WP-003: Dimension scoring

Objective: `pylon-score` crate scoring DIM-01..13 on a 0–10 scale with a versioned
rubric record; values are provisional and labelled (no calibration yet).

Parent: REQ-006, SPEC-004, IF-003, PKG-003.

Product surfaces: `crates/pylon-score/src/lib.rs` (`Dimension` enum DIM-01..13,
`Score(f64)` bounded to `[0,10]`, `Rubric { version, weights }`, scoring trait over
a `CorpusEntry`); a `rubric.toml` or in-code default rubric v0 with recorded
rationale (IF-003).

Exit criteria: `cargo test -p pylon-score` green; score-bounds invariant tested
(CR-004); rubric version present. Boundary PKG-003 (depends on PKG-001/002). Git:
`wp-003-score`. Status: done.

### WP-004: Tier classification + SLA conformance

Objective: `pylon-tier` crate classifying each element into T1–T4, attaching the
tier SLA terms, computing DIM-13 conformance, and emitting tier-SLA gaps.

Parent: REQ-014/015, SPEC-011/012, DIM-13, IF-004, PKG-004.

Product surfaces: `crates/pylon-tier/src/lib.rs` (`Tier { T1..T4 }`, `Sla {
capacity_firmness, reliability, deliverability, restoration }` per tier,
`classify(entry) -> Tier`, `conformance(entry, grid) -> Dim13` naming the N-1 basis
(REQ-007), `tier_sla_gap(entry) -> Option<Gap>`); a `tiers.toml` SLA record (IF-004).

Exit criteria: `cargo test -p pylon-tier` green; tests cover classification, a
conforming element, and a shortfall producing a tier-SLA gap; SLA values labelled
provisional (CR-007). Boundary PKG-004 (depends on PKG-001/003). Git: `wp-004-tier`.
Status: done.

### WP-005: Gap analysis

Objective: `pylon-gap` crate that plots scored entries in dimension space, finds
empty/under-served regions, and records a near-optimal region as a labelled null
result (REQ-008).

Parent: REQ-008, SPEC-006, PKG-005.

Product surfaces: `crates/pylon-gap/src/lib.rs` (`GapRegion`, `find_gaps(corpus,
rubric) -> Vec<GapRegion>`, `null_result` path); integrates tier-SLA gaps from
PKG-004.

Exit criteria: `cargo test -p pylon-gap` green; tests cover one found gap and one
null-result case (no manufactured gap). Boundary PKG-005 (depends on PKG-003/004).
Git: `wp-005-gap`. Status: done.

### WP-006: CLI orchestration

Objective: `pylon` CLI exposing `corpus`, `score`, `tier-sla`, and `gap`
subcommands that drive the pipeline and emit reproducible artifacts with labels
preserved (REQ-001, IF-006).

Parent: REQ-001, IF-006, PKG-006.

Product surfaces: `crates/pylon-cli/src/main.rs` (clap subcommands; reads corpus,
runs score/tier/gap, writes artifacts; `--help` documents the product surface; no
VTRACE subcommands).

Exit criteria: `cargo run -p pylon-cli -- --help` lists product subcommands;
end-to-end run on a seed corpus regenerates artifacts deterministically (CR-008);
`cargo test --workspace` green. Boundary PKG-006 (depends on all). Git:
`wp-006-cli`. Status: done.

## Orphan Check

- [x] Every accepted `REQ-*` is assigned to a work package or dispositioned
      (REQ-009..013 → already_satisfied process; REQ-001..008/014/015 → WP-001..006).
- [x] Every accepted `SPEC-*` is assigned to a work package or verification item.
- [x] Every interface-changing work package names `IF-*` IDs.
- [x] Every package/module-changing work package names `PKG-*` boundary IDs.
- [x] Every critical-code work package names `CR-*` IDs (WP-001 explicitly; all
      inherit CR-001..008 via CODE_RIGOR).
- [x] Every work package has exit criteria and verification commands.
- [x] Every work package lists L0/L1/L2 requirements.
- [x] No work package is only "cleanup" without parent IDs.

## Role Review Notes

| Role Lens | Work-Package Impact | Disposition |
|---|---|---|
| Systems engineering / V&V | Each WP is self-contained, ordered, with concrete verification commands and exit criteria. | pass |
| Scope Keeper | Product/process split enforced; no VTRACE concept becomes a CLI subcommand. | pass |
| Software-assurance lens | WPs inherit CR-001..008; WP-001 pins the N-1 invariant test. | pass |
| Reliability Engineer | WP-004 requires the contingency basis named on DIM-13 conformance (REQ-007). | pass |

Fixed-point note: no actionable finding required a change. Work packages are
runnable and orphan-free. WP-001 is `ready`; the rest unblock in sequence.

# WP-007: Browser capacity arithmetic sandbox

Status: accepted for implementation, 2026-10-05. Parent: REQ-001/003/007/010, IF-001 native network graph, PKG-001 network and PKG-007 adapter, IF-007 JSON, SPEC-016/VER-016; CR-001..008. This is a product adapter, not the first promoted public transmission finding.

Reader task: adjust three synthetic incident branch ratings (0–5000 MW each), hypothetical demand (0–10000 MW), and a uniform capacity multiplier (0–100%). Compare intact summed incident rating and rating remaining after removing the largest branch, using pylon-network::Grid. Zero ratings omit a branch. Output signed arithmetic margin versus demand. All topology, load and multiplier values are simulated; default ratings are 3100,1000,1000 MW and demand2500 MW. The 3100 scale is a separately cited historical BPA PDCI 2014 upgrade-project reference (planned3100→3220 MW), not the present rating or a representation of the PDCI network. Do not compute physical flows, voltages, power availability, delivered energy, operational reliability, NERC conformance, costs, climate effects, tier or DIM scores.

Interface: pylon-web optional WASM adapter, bounded JSON 4KB, finite inputs, worker/latest-request handling, query URLs, JSON export including provenance/held claims, source/WASM/license downloads. Inputs and artifacts self-contained; no TRACKER-relative build dependence. Native-only pylon-network stays independently usable.

## Role Review Notes (AI archetype lenses)

| Role | Disposition | Contract |
|---|---|---|
| Grid Planner | resolved | Synthetic teaching topology, no grid upgrade recommendation or network finding. |
| Transmission Engineer | resolved | Sum of ratings is arithmetic only, not a feasible transfer or power-flow solution. |
| Reliability Engineer | resolved | Removing largest branch is a proxy, never N-1 certification or load-service proof. |
| Energy Economist | defer | No costs, congestion savings or ratepayer benefits; later sourced research stage. |
| Climate Engineer | resolved | Multiplier is a hypothetical sensitivity, not a temperature/hazard model. |
| EJ Advocate | defer | No real siting, affected communities or equity assessment; later corpus/review stage. |
| Renewable Developer | resolved | No queue headroom or deliverability claim. |
| Citation Auditor | resolved | Dated BPA reference separate from simulated topology; source link exported. |
| Scope Keeper | resolved | Browser adapter acceptance does not promote corpus, tier/SLA, design or first-public-run claims. PYL-PF-05 remains held. |
| Numeracy Checker | resolved | MW is power capacity, not MWh; sum minus largest, finite bounds and signed margin. |

Fixed point: no unresolved critical/major actionable finding under this contract. Exit: native arithmetic/bounds/zero tests, format/strict workspace clippy/full tests/CLI help/PITFALL policy, real WASM query/share/export/failure/mobile browser tests, clean Codex review, working Pages workflow on master. Downstream engineering acceptance remains required for any promoted finding and is not claimed here.

## WP-008: Historical source intake

[Accepted source-only contract](WP-008.md), 2026-10-29; no first-public-run promotion.
