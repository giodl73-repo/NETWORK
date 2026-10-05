# Verification Plan

## Scope

Repo: PYLON

VTRACE adoption scope: define verification methods and command levels for PYLON's
requirements. PYLON is greenfield, so implementation-dependent checks are
`pending` (no code/corpus to run yet). Process-level requirements that already
have evidence (VTRACE discipline, child-repo scoping, the review panel) are
verified now. A method being named here does not mean it has run — `EVID-*`
records only actual results.

## Verification Matrix

| Req ID | Method | Command / Inspection | Expected Evidence | Result | Evidence Pointer |
|---|---|---|---|---|---|
| REQ-001 | inspection / demonstration | `cargo test -p pylon-corpus`; `cargo run -p pylon-cli -- corpus --input corpus/seed.md`; inspect `CorpusEntry::from_markdown` | markdown/frontmatter load path preserves labels through CLI artifact | passed | EVID-001 |
| REQ-002 | inspection / review | `cargo test -p pylon-corpus`; label-preservation test | material quantities preserve evidence labels | passed | EVID-002 |
| REQ-003 | citation audit | inspect `data/sources.md` registry + corpus validation rule | source registry format exists; uncited/unlabelled quantities hold | passed | EVID-003 |
| REQ-004 | schema check / inspection | inspect `pylon-network` typed bus/line ids | stable bus/line ids are required and duplicate ids reject | passed | EVID-004 |
| REQ-005 | gate / data inspection | `cargo test -p pylon-corpus`; inspect graph identity gates and corpus hold/reject tests | unidentified graph endpoints reject; missing ids reject; uncited/unlabelled quantities hold | passed | EVID-005 |
| REQ-006 | calibration record | `cargo test -p pylon-score`; inspect default v0 rubric | rubric version is present; provisional no-calibration rationale recorded | passed | EVID-006 |
| REQ-007 | analysis / inspection | `cargo test -p pylon-network` N-1 headroom + topology tests | N-1 headroom subtracts largest incident line; SPOF topology signal tested | passed | EVID-007 |
| REQ-008 | gap inspection / review | `cargo test -p pylon-gap`; inspect null-result path | null result recorded without manufacturing a gap | passed | EVID-008 |
| REQ-009 | review inspection | confirm parliament + editorial gate ran on a promoted claim | review records exist with dispositions | pass_with_risk | EVID-009 (panel exists, not yet exercised on a corpus claim) |
| REQ-010 | role review | confirm reliability/deliverability/benefit-cost/resilience/EJ lenses represented | stakeholder lenses present in `.roles/` and applied | pass_with_risk | EVID-010 (`.roles/` panel built) |
| REQ-011 | editorial review | inspect public claims for scope boundary | outputs framed as research/tooling/conceptual design | pass_with_risk | EVID-011 (`README`/`PRODUCT_PLAN`/`MISSION` non-goals) |
| REQ-012 | git inspection | `git status --short`; confirm no TRACKER pointer touched | PYLON changes stay in the child repo | passed | EVID-012 |
| REQ-013 | wave ledger / review | inspect wave ledger + pulses for one-at-a-time discipline | each VTRACE stage settled to a fixed point in sequence | passed | EVID-013 |
| REQ-014 | schema check / inspection | `cargo test -p pylon-tier`; inspect `default_sla` and `tiers.toml` | every element classified T1–T4 with declared provisional SLA | passed | EVID-014 |
| REQ-015 | gate / gap inspection | `cargo test -p pylon-tier`; DIM-13 conformance and gap tests | tier-SLA shortfalls report a gap before adequacy is claimed | passed | EVID-015 |
| REQ-DOC-001 | doc QA | `proof check .` | markdown QA clean across repo docs | blocked_local | EVID-DOC-001 (`proof.exe` unavailable locally at close) |

## Commands

```powershell
# Doc QA
proof check .  # blocked locally at close: binary unavailable
git diff --check

# Implementation levels
cargo fmt --check
cargo clippy --workspace -- -D warnings
cargo test --workspace
# seed corpus artifact regeneration via pylon corpus/score/tier-sla/gap
```

## Validation Levels

| Level | Purpose | Commands / Evidence | Result |
|---|---|---|---|
| L0 | Fast doc/sanity for the active VTRACE stage. | `proof check .`, `git diff --check` | partial (`git diff --check` passed; `proof.exe` unavailable locally) |
| L1 | Full repo confidence before push. | L0 + `cargo fmt --check`, `cargo clippy --workspace -- -D warnings`, `cargo test --workspace` | partial (WP-001/WP-002/WP-003/WP-004/WP-005/WP-006 Rust gates pass; local `proof.exe` unavailable) |
| L2 | Readiness proof before a public claim. | seed corpus CLI artifact regeneration + role review + first public run review boundary | pass_with_risk (`PYL-PF-05` keeps first promoted claim blocked until claim-specific role dispositions are recorded) |

## Evidence Ledger

| Evidence ID | Type | Path / Command | Covers | Result |
|---|---|---|---|---|
| EVID-DOC-001 | report | `proof check .` | REQ-DOC-001 | blocked_local (`proof` unavailable at close) |
| EVID-012 | command | `git status --short` (standalone child repo) | REQ-012 | passed |
| EVID-013 | review | `context/waves/2026-06-25-vtrace-foundation/` ledger + pulses | REQ-013 | passed |
| EVID-009..011 | review | `.roles/` panel present and applied in stage reviews | REQ-009/010/011 | pass_with_risk |
| EVID-004 | command + inspection | `cargo test -p pylon-network`; `Grid::add_bus` / `Grid::add_line` duplicate and unknown-id tests | REQ-004 | passed |
| EVID-005 | command + inspection | `cargo test -p pylon-network`; graph endpoint rejection tests | REQ-005 graph identity gate | partial (WP-002 owns corpus source-label gates) |
| EVID-007 | command + inspection | `cargo test -p pylon-network`; N-1 headroom and SPOF tests | REQ-007 | passed |
| EVID-001 | command + inspection | `cargo test -p pylon-corpus`; `CorpusEntry::from_markdown` label-preservation test | REQ-001 | passed |
| EVID-002 | command + inspection | `cargo test -p pylon-corpus`; `EvidenceLabel` and quantity tests | REQ-002 | passed |
| EVID-003 | command + inspection | `data/sources.md`; uncited/unlabelled quantity hold test | REQ-003 | passed |
| EVID-006 | command + inspection | `cargo test -p pylon-score`; score-bounds and default rubric tests | REQ-006 | passed |
| EVID-014 | command + inspection | `cargo test -p pylon-tier`; tier classification and provisional SLA tests | REQ-014 | passed |
| EVID-015 | command + inspection | `cargo test -p pylon-tier`; DIM-13 conformance and tier-SLA gap tests | REQ-015 | passed |
| EVID-008 | command + inspection | `cargo test -p pylon-gap`; found-gap and null-result tests | REQ-008 | passed |
| EVID-PF-05 | policy check | `pwsh -NoProfile -File tests\check-first-public-run-boundary.ps1` plus `docs/adoption/first-public-run-review-boundary.md` | REQ-009/010/011 / `PYL-PF-05` | passed |

## Gaps

| Gap | Impact | Disposition |
|---|---|---|
| CLI implementation exists for product subcommands. | Process review gates remain risk-accepted until first promoted corpus claim. | closed by WP-006 |
| Review gate not yet exercised on a real corpus claim. | REQ-009/010/011 are process-verified, not outcome-verified. | mitigated by first public run review boundary; carry actual exercise to first corpus-population/calibration wave |
| No public-claim review exercise yet. | End-to-end CLI command execution exists; claim promotion remains unexercised. | `REQ-009..011 remain` pass-with-risk until first corpus claim records role dispositions |

## Role Review Notes

| Role Lens | Verification Impact | Disposition |
|---|---|---|
| V&V lens | Methods are credible and mapped 1:1 to requirements; unrun checks are `pending`, not faked. | pass |
| Citation Auditor | Evidence pointers are real (commands run) or explicitly future. | pass |
| Numeracy Checker | The one quantity (33 files, 0 errors) is a real command result. | pass |
| Scope Keeper | Verification stays at method/result level; no corridor scored. | pass |

Fixed-point note: no actionable finding required a change. The plan honestly
separates verified-now (process/doc) from pending (implementation). No
unresolved critical/major finding.

## VER-016: Browser adapter (SPEC-016, IF-007, PKG-007, WP-007)

Native tests verify largest-loss arithmetic, reinforcement, zero/derating and invalid inputs; workspace fmt/clippy/tests and CLI help preserve the native product. Real-WASM browser tests verify values, query/share/provenance export/reset/keyboard/mobile and load failure. Build rejects5MB artifacts. Exact master Pages deployment plus live interaction is required before publication marked verified. First-public-run review boundary policy test remains separate. Role fixed point: V&V accepts actual WASM evidence; Citation Auditor keeps engineering promotion held. Results pending closeout.
