# Implementation Plan

## Scope

Repo: PYLON

Implementation baseline: the accepted left-side VTRACE artifacts. PYLON is
greenfield; this plan sequences the first buildable slices bottom-up so each work
package compiles, tests, and is reviewable on its own. Every work package is sized
<<<<<<< HEAD
to be run end-to-end by an implementing agent (implementation automation) in one sitting.
=======
to be run end-to-end by an implementing agent (CRAFT) in one sitting.
>>>>>>> origin/preserve/windows-reinstall-20260814

## Baseline Inputs

| Artifact | Status | Notes |
|---|---|---|
| `MISSION.md` | accepted | NEED-001..007 |
| `CONOPS.md` | accepted | OPS-001..006 |
| `REQUIREMENTS.md` | accepted | REQ-001..015 |
| `SPECIFICATION_BASELINE.md` | accepted | DIM-01..13, SPEC-001..012, T1–T4 |
| `ARCHITECTURE.md` | accepted | PKG-001..006, downward deps |
| `INTERFACES.md` | accepted | IF-001..006 |
| `CODE_RIGOR.md` | accepted | CR-001..008 |
| `TRACE.md` | accepted | REQ→SPEC trace |
| `VERIFICATION.md` | accepted | VER matrix |
| `REVIEW.md` | accepted | pass_with_risk |
| `VALIDATION.md` | deferred | scenario validation after first corpus |

## Implementation Strategy

Build the pipeline primitive-first. The transmission graph kernel (`pylon-network`)
has no internal dependencies and carries the load-bearing invariants (identity,
N-1), so it ships first with a Cargo workspace. Each subsequent crate depends only
on already-built crates, so the workspace always compiles and `cargo test` always
runs green. The CLI is last and only orchestrates.

## Sequencing

| Order | Product Capability | Surfaces To Edit | Work Package | Why This Order |
|---:|---|---|---|---|
| 1 | Transmission graph kernel: identity, incident capacity, N-1 headroom, topology | `Cargo.toml`, `crates/pylon-network/` | WP-001 | Primitive; no deps; carries invariants. |
| 2 | Corpus + source registry + schema + evidence labels | `crates/pylon-corpus/`, `corpus/SCHEMA.md`, `data/sources.md` | WP-002 | Depends on kernel types; feeds all scoring. |
| 3 | Dimension scoring (DIM-01..13) + rubric version record | `crates/pylon-score/` | WP-003 | Depends on corpus; needed before tier/gap. |
| 4 | Tier classification (T1–T4) + SLA conformance (DIM-13) + tier-SLA gap | `crates/pylon-tier/` | WP-004 | Depends on score + kernel. |
| 5 | Gap analysis (empty regions, null result) | `crates/pylon-gap/` | WP-005 | Depends on score + tier. |
| 6 | `pylon` CLI orchestration + reproducible artifacts | `crates/pylon-cli/` | WP-006 | Orchestrates all layers; last. |

## Source-To-Work-Package Mapping

| Source IDs | Work Package | Disposition |
|---|---|---|
| REQ-004 / REQ-005 / REQ-007 / SPEC-001 / SPEC-005 / IF-005 / PKG-001 / CR-* | WP-001 | implement |
| REQ-001 / REQ-002 / REQ-003 / REQ-005 / SPEC-002 / SPEC-003 / SPEC-009 / IF-001 / IF-002 / PKG-002 | WP-002 | implement |
| REQ-006 / SPEC-004 / IF-003 / PKG-003 | WP-003 | implement |
| REQ-014 / REQ-015 / SPEC-011 / SPEC-012 / DIM-13 / IF-004 / PKG-004 | WP-004 | implement |
| REQ-008 / SPEC-006 / PKG-005 | WP-005 | implement |
| REQ-001 / IF-006 / PKG-006 | WP-006 | implement |
| REQ-009 / REQ-010 / REQ-011 | — | already_satisfied (docs/`.roles` process; exercised per corpus claim) |
| REQ-012 / REQ-013 | — | already_satisfied (VTRACE/wave discipline) |

## Boundary-To-Work-Package Mapping

| Boundary IDs | Work Package | Allowed Touches | Integration Needed |
|---|---|---|---|
| PKG-001 / IF-005 | WP-001 | `crates/pylon-network/**`, workspace `Cargo.toml` | no |
| PKG-002 / IF-001 / IF-002 | WP-002 | `crates/pylon-corpus/**`, `corpus/`, `data/` | yes (kernel types) |
| PKG-003 / IF-003 | WP-003 | `crates/pylon-score/**` | yes (corpus) |
| PKG-004 / IF-004 | WP-004 | `crates/pylon-tier/**` | yes (score, kernel) |
| PKG-005 | WP-005 | `crates/pylon-gap/**` | yes (score, tier) |
| PKG-006 / IF-006 | WP-006 | `crates/pylon-cli/**` | yes (all) |

## Branch / Change Control

Branch strategy: one branch per work package (e.g. `wp-001-network`), or sequential
commits on a feature branch. Change-control trigger: any edit to an `IF-*` contract
or a `DIM-*`/tier definition requires updating the owning VTRACE doc in the same
change. Rollback: revert the work-package commit; crates are independent.

## Commit / Push Policy

Commit scope: one work package per commit (or a tight series within it). Push
condition: L1 green (`cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`,
`proof check .` when `proof.exe` is available, or explicit blocked-local disclosure). Merge/readiness: WP exit criteria met and pulse recorded.

## Wave / Pulse Policy

Active wave: a new `context/waves/<date>-pylon-implementation/` wave (created when
WP-001 starts). Pulse mapping rule: one pulse per work package. Pulse close
condition: WP exit criteria + verification commands pass + ledger updated.

## Integration Strategy

The CLI (WP-006) wires the crates into a reproducible pipeline. Until then each
crate is exercised by its own tests. No external services are required for WP-001;
data acquisition (FLETCH) is introduced only when the corpus is populated, after
WP-002 establishes the schema.

## Product / Process / Verification Split

| Work Package | Product Capability | Implementation Area | Verification Command | VTRACE-Only Closeout |
|---|---|---|---|---|
| WP-001 | Graph kernel + N-1 | `crates/pylon-network` | `cargo test -p pylon-network` | evidence/trace/review/status rows |
| WP-002 | Corpus + sources + schema | `crates/pylon-corpus`, `corpus/`, `data/` | `cargo test -p pylon-corpus`, `proof check .` | evidence/trace rows |
| WP-003 | Dimension scoring | `crates/pylon-score` | `cargo test -p pylon-score` | evidence/trace rows |
| WP-004 | Tier + SLA conformance | `crates/pylon-tier` | `cargo test -p pylon-tier` | evidence/trace rows |
| WP-005 | Gap analysis | `crates/pylon-gap` | `cargo test -p pylon-gap` | evidence/trace rows |
| WP-006 | CLI orchestration | `crates/pylon-cli` | `cargo run -p pylon-cli -- --help`, seed corpus artifact commands, `cargo test` | evidence/trace rows |

Boundary rule: VTRACE/work-package/proof/readiness concepts are **not** product
features. PYLON exposes no `work-package`, `prove`, or `evidence` subcommand; the
CLI's product surface is corpus/score/tier/gap analysis only.

## Verification Strategy

```powershell
cargo fmt --check
cargo clippy --workspace -- -D warnings
cargo test --workspace
<<<<<<< HEAD
proof check .
=======
C:/src/target/debug/proof check .
>>>>>>> origin/preserve/windows-reinstall-20260814
git diff --check
```

## Validation Levels

| Level | Scope | Required Commands / Evidence | Required Before |
|---|---|---|---|
| L0 | Fast local sanity | `cargo test -p <crate>`; `proof check .` when available | commit |
| L1 | Full repo confidence | `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --workspace`, plus proof rerun or blocked-local disclosure | push |
| L2 | Pipeline readiness | `pylon` end-to-end run on a seed corpus + role review | first public claim |

## Risks

| Risk ID | Risk | Mitigation | Owner |
|---|---|---|---|
| RISK-001 | Scope creep inside a work package. | Each WP has fixed exit criteria + boundary control. | PYLON maintainer |
| RISK-002 | Premature scoring before calibration. | WP-003 ships provisional scores, labelled; calibration is a later wave. | PYLON maintainer |
| RISK-003 | Data acquisition complexity bleeds into WP-002. | WP-002 ships schema + fixtures only; real acquisition (FLETCH) deferred. | data steward |

## Role Review Notes

| Role Lens | Plan Impact | Disposition |
|---|---|---|
| Systems engineering | Bottom-up sequence keeps the workspace always-green; each WP self-contained. | pass |
| Scope Keeper | Product/process split explicit; no VTRACE concept leaks into the CLI. | pass |
| V&V lens | Every WP names verification commands and L0/L1/L2. | pass |
| Software-assurance lens | Each WP inherits CR-001..008 as exit criteria. | pass |

## Implementation Readiness Decision

Decision: pass

Rationale: requirements, specs, architecture, interfaces, and code rigor are
accepted; the sequence is buildable primitive-first with concrete per-WP
verification. WP-001 may start. Validation depth (`VALIDATION.md`) is deferred
until a seed corpus exists.
