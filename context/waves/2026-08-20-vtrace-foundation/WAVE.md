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
| 04 | Specification baseline | reopened | The original twenty target specs remain valid in scope, but service-success research exposed a material upstream gap. |
| 05 | Service-success research gate | complete | Twenty sources support configurable temporal profiles, accessibility, network-form comparison, resilience, and explicit route-value tradeoffs; Architecture is blocked. |
| 06 | Service-success Mission amendment | settled | Added five needs, six constraints, two validation scenarios, and an eight-role fixed point without selecting policy or architecture. |
| 06a | Service-success CONOPS amendment | settled | Added revisioned service-policy inputs, two workflows, six open questions, and an eight-role fixed point. |
| 06b | Service-success Requirements amendment | settled | Added 15 testable requirements, six controlled deferrals, coverage, and an eight-role fixed point. |
| 06c | Service-success Specification amendment | settled | Added 11 target specs, three contract families, complete coverage, and an eight-role fixed point; all five gaps closed. |
| 07 | Architecture and interfaces | pending | Allocate consumer, policy, custody, and solver boundaries one artifact at a time. |
| 08 | Design and code rigor | pending | Set algorithms, invariants, Rust constraints, and rejected alternatives. |
| 09 | Pre-code proof plan | pending | Define implementation planning, work packages, verification, validation, trace, and review one artifact at a time. |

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
| REQUIREMENTS | `docs/vtrace/REQUIREMENTS.md` | settled | `4c10a925f0bf8b6d8c37d4a14943ea03f4a81a5c` | `cae87ebf7462935a041732dc2f0175db1e5d9692`; merged to `main` by `ac5ca6172a0ae7683af4422c0bf54978e8a3be2a` | all eight SWITCHYARD roles | Standard-depth review: 0 P1, 8 P2 fixed in artifact, 16 P3 resolved or assigned to named later stages. | `pass_with_risk` for Requirements only | Specification Baseline settled separately; Architecture remains unopened. |
| SPECIFICATION_BASELINE | `docs/vtrace/SPECIFICATION_BASELINE.md` | reopened and blocked | `ac5ca6172a0ae7683af4422c0bf54978e8a3be2a` | draft PR branch; exact SHA after amendment | earlier review covered the original scope; repeat after upstream amendment | Original review: 0 P1, 8 P2 fixed, 16 P3 resolved/deferred. Research later exposed `GAP-SVC-001` through `GAP-SVC-005`. | `blocked` pending upstream service-success amendment | Reopen Mission/CONOPS/Requirements one artifact at a time; Architecture remains unopened. |
| MISSION_AMENDMENT | `docs/vtrace/MISSION.md` | settled on amendment branch | `bc36857` | pending child commit and PR | all eight SWITCHYARD roles | Standard-depth review: 0 P1, 8 P2 fixed in artifact, 16 P3 resolved or assigned to named later stages. | `pass_with_risk` for amended Mission only | Amend CONOPS separately; Architecture remains blocked. |
| CONOPS_AMENDMENT | `docs/vtrace/CONOPS.md` | settled on amendment branch | `be2ca00` | pending child commit and PR | all eight SWITCHYARD roles | Standard-depth review: 0 P1, 8 P2 fixed in artifact, 16 P3 resolved or assigned to named later stages. | `pass_with_risk` for amended CONOPS only | Amend Requirements separately; Architecture remains blocked. |
| REQUIREMENTS_AMENDMENT | `docs/vtrace/REQUIREMENTS.md` | settled on amendment branch | `8d21c99` | pending child commit and PR | all eight SWITCHYARD roles | Standard-depth review: 0 P1, 8 P2 fixed in artifact, 16 P3 resolved or assigned to named later stages. | `pass_with_risk` for amended Requirements only | Amend Specification Baseline separately; Architecture remains blocked. |
| SPECIFICATION_AMENDMENT | `docs/vtrace/SPECIFICATION_BASELINE.md` | settled on amendment branch | `52e83a4` | pending child commit and PR | all eight SWITCHYARD roles | Standard-depth review: 0 P1, 8 P2 fixed in artifact, 16 P3 resolved or assigned to named later stages; five gaps closed. | `pass_with_risk` for amended Specification Baseline only | Architecture is next but remains unopened. |
