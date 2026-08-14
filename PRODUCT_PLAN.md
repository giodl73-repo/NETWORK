<<<<<<< HEAD
# PYLON Product Plan

## Thesis

Score transmission networks, identify measurable reliability and transfer gaps,
and design Grid 2.0 interventions only where evidence supports them.

## Implemented product shape

- Six-crate Rust workspace for network, corpus, score, tier, gap, and CLI.
- DIM-01..13 evidence-labelled scoring.
- Tier-SLA shortfall and explicit null-result artifacts.
- Deterministic tests and machine-readable CLI output.

## Next public work

1. Select a bounded source-backed transmission corpus.
2. Publish reproducible capability, congestion, resilience, and queue inputs.
3. Run sensitivity analysis across operating and planning horizons.
4. Review the first gap-targeted intervention through the full panel.

## Non-goals

No power-flow/stability model of record, interconnection application,
procurement, vendor specification, or uncited build recommendation.

## Validation

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked
cargo run -p pylon-cli -- --help
```
=======
# PYLON — Product Plan

## Thesis

Score the existing US electric transmission network across a calibrated
dimension pool, find the empty/under-served regions of that design space, and
design Grid 2.0 upgrades into the real gaps. Evidence flows from a scored corpus,
an adversarial parliament, and explicit evidence labels — not from advocacy.

## Why now

- The interconnection queue holds terawatts of stalled renewable capacity that
  transmission cannot deliver.
- Interregional transfer capability is widely cited as under-built, but "obvious"
  fixes are rarely scored against a consistent rubric.
- Climate-driven extreme weather is exposing low-redundancy corridors.

PYLON does not assume any of these; it scores them and reports what the corpus
shows.

## Scope

In scope:

- A markdown corpus of existing transmission corridors / interfaces, one file
  each, scored against a ~12-dimension pool.
- Rubric calibration from observed variance across the scored corpus.
- Gap analysis: empty regions, congestion/redundancy/headroom holes.
- Conceptual Grid 2.0 design proposals targeting named gaps.
- 7-voice adversarial parliament review and a 3-role editorial gate.

## Non-goals

- Not an engineering study, power-flow model of record, or stability analysis.
- Not an interconnection application, procurement plan, or vendor specification.
- Not an advocacy brief for any specific line, utility, ISO/RTO, or policy.
- Not a forecast of what utilities, ISOs/RTOs, FERC, or states will build.
- Does not treat heuristic estimates, illustrative maps, or simulations as
  proof-grade evidence unless their evidence label says so.

## Method (VTRACE-governed)

PYLON is being built under the VTRACE V-model. The planning baseline
(`docs/vtrace/`) is authored one deliverable at a time to a `.roles` review
fixed point, in this order:

```
MISSION → CONOPS → REQUIREMENTS → SPECIFICATION_BASELINE → TRACE
  → VERIFICATION → REVIEW  (minimum slice)
```

then ARCHITECTURE, INTERFACES, DESIGN, CODE_RIGOR, IMPLEMENTATION_PLAN,
WORK_PACKAGES, VALIDATION as risk and maturity justify. Implementation code is
written only from accepted work packages.

## Waves

| Wave | Goal |
|---|---|
| `2026-06-25-vtrace-foundation` | Establish the VTRACE mission baseline and the minimum-slice planning artifacts. |
| (future) corpus-calibration | First scored existing-corridor corpus and rubric v1 calibration. |
| (future) gap-map | Plot the corpus and surface the first design gaps. |
| (future) implementation | Build the transmission-graph kernel and CLI from work packages. |

## Dependency posture (intake — not yet integrated)

PYLON is a candidate `applied-systems` sibling to ROUTE. Likely upstream shared
systems (to be confirmed during intake): FLETCH (EIA/HIFLD data acquisition),
PROOF (markdown QA), RLINE/METIS-CORE (graph kernels), ROLES (review panels).
None are wired in yet; PYLON is not a TRACKER submodule until intake completes.
>>>>>>> origin/preserve/windows-reinstall-20260814
