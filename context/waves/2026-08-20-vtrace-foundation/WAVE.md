# Wave: VTRACE Foundation

## Goal

Define SWITCHYARD's product boundary and proof obligations before selecting an
algorithm, solver, schema, crate layout, or implementation package.

## Thesis

A shared scheduler is justified only if a neutral time/resource model survives
independent rail and aviation review without absorbing their policy or authority.

## Pulse table

| Pulse | Title | Status | Outcome |
|---:|---|---|---|
| 01 | Mission baseline | settled | Users, needs, constraints, non-goals, validation scenarios, and input-revision repair bond reached role-review fixed point. |
| 02 | CONOPS | settled | Rail, aviation, disruption, replay, neutrality-control, and negative-result workflows reached role-review fixed point. |
| 03 | Requirements | settled | Twenty-eight target requirements with parent links, owners, priorities, and verification methods reached role-review fixed point. |
| 04 | Specification baseline | pending | Control target behavior and explicit unknowns for the greenfield repo. |
| 05 | Architecture and interfaces | pending | Proceed one artifact per pulse; allocate consumer and solver boundaries. |
| 06 | Design and code rigor | pending | Set algorithms, invariants, Rust constraints, and rejected alternatives. |
| 07 | Pre-code proof plan | pending | Define implementation planning, work packages, verification, validation, trace, and review one artifact at a time. |

## Success criteria

- Every accepted need has a future verification and validation path.
- GAUGE and TARMAC retain their domain standards, policy, and authority.
- RLINE adoption is evidence-driven rather than speculative.
- Missing evidence remains visible.
- No code begins before a VTRACE pre-code gate decision.

## Non-goals

- Cargo or solver setup.
- GitHub repo or TRACKER submodule creation.
- CONOPS or requirements work during the Mission pulse.

## Identity decision

The owner selected SWITCHYARD as the final identity on 2026-08-20 before any
remote, submodule registration, package scaffold, or implementation. The settled
Mission semantics and its `pass_with_risk` fixed point are unchanged.

## Stage ledger

| Stage | File | Status | Input SHA | Output SHA | Roles | Findings | Decision | Next |
|---|---|---|---|---|---|---|---|---|
| MISSION | `docs/vtrace/MISSION.md` | settled | greenfield | current local `main` HEAD; exact SHA belongs in TRACKER | all eight SWITCHYARD roles | One major disruption-staleness finding resolved with `CON-010`; domain details deferred to named later stages. | `pass_with_risk` for Mission only | CONOPS settled separately; Requirements remains unopened. |
| CONOPS | `docs/vtrace/CONOPS.md` | settled | `b6b7333c631bd2448fb2b67df9650633b675b1bd` | `e9e33cdf86d284e526a4a1401f817d8e4793b045`; merged to `main` by `4c10a925f0bf8b6d8c37d4a14943ea03f4a81a5c` | all eight SWITCHYARD roles | Standard-depth review: 0 P1, 8 P2 fixed in artifact, 16 P3 resolved or assigned to named later stages. | `pass_with_risk` for CONOPS only | Requirements settled separately; Specification Baseline remains unopened. |
| REQUIREMENTS | `docs/vtrace/REQUIREMENTS.md` | settled | `4c10a925f0bf8b6d8c37d4a14943ea03f4a81a5c` | settled child commit; exact SHA belongs in TRACKER | all eight SWITCHYARD roles | Standard-depth review: 0 P1, 8 P2 fixed in artifact, 16 P3 resolved or assigned to named later stages. | `pass_with_risk` for Requirements only | Specification Baseline is next but remains unopened. |
