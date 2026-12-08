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
| 06d | Major scheduling systems survey | complete | Eight commercial systems plus authority, standards, simulation, inertia, history, and 18 cross-system findings produced eight Architecture entry conditions. |
| 07 | Architecture | settled | All 31 target specs are allocated across neutral, adapter, capability, evidence, custody, harness, and authority boundaries; eight-role fixed point reached. |
| 07a | Interfaces | settled | Twelve semantic surfaces cover all 31 target specs with loss-detecting adapters, qualified evidence, custody, compatibility, and an eight-role fixed point. |
| 07b | Scheduling-method literature | complete | Nineteen primary papers support exact checking, capability portfolios, local repair, explicit multiobjective comparison, and workload-specific evidence. |
| 08 | Design | settled | Exact neutral scheduling semantics, independent candidate checking, bounded repair, comparison, and capability bakeoff reached an eight-role fixed point. |
| 08a | Code Rigor | settled | Selected Rust 2024/MSRV 1.85.0, exact checked arithmetic, deterministic/error/resource/dependency rules, one initial library package, L0/L1/L2 gates, and an evidence-triggered RLINE extraction path without opening implementation. |
| 09 | Pre-code proof plan | complete / Review passed | Implementation Plan, Source Plan, Work Packages, Verification, Validation, Trace, and final Review are settled. WP-001 entry only is authorized; every later package and product claim remains blocked. |
| 09e | Scheduling principles and pitfalls | settled | Nine evidence families produced 18 principles, 28 named pitfalls, structural countermeasures, a proof-backed closure lifecycle, and an eight-role fixed point. Work Packages remains next. |
| 09f | Work Packages | settled | WP-001..011 now have bounded entries/exits, levels, evidence, doctrine mapping, consumer gates, and queue/fairness fixture disposition with 0 open P1/P2; implementation remains blocked. |
| 09g | Verification | settled | VER-001..017 cover all requirements, Code Rigor, packages, adopters, and doctrine; the bounded independent oracle and future L0/L1/L2 evidence contract reached 0 open P1/P2. |
| 09h | Validation | settled | Twelve actor/adopter scenarios and twelve hard rules cover Mission/CONOPS, service profiles, resilience, negative outcomes, custody, and authority with 0 open P1/P2; product evidence remains blocked. |
| 09i | Trace | settled | Forty-three requirement rows and complete technical, package, proof, acceptance, deferral, doctrine, and reverse-orphan coverage reached 0 open P1/P2; greenfield evidence remains blocked. |
| 09j | Final pre-code Review | settled | Eight-role review reached 0 open P1/P2 and `pass_with_risk` for WP-001 Exact Foundation entry only; no code or product evidence was created. |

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
| SPECIFICATION_BASELINE | `docs/vtrace/SPECIFICATION_BASELINE.md` | superseded by amendment | `ac5ca6172a0ae7683af4422c0bf54978e8a3be2a` | `bc36857` via PR #3 | earlier review covered the original scope | Original review: 0 P1, 8 P2 fixed, 16 P3 resolved/deferred. Research later exposed `GAP-SVC-001` through `GAP-SVC-005`. | `blocked` at evidence gate | Completed by the traced amendment sequence below. |
| MISSION_AMENDMENT | `docs/vtrace/MISSION.md` | settled and merged | `bc36857` | `be2ca00` via PR #4 | all eight SWITCHYARD roles | Standard-depth review: 0 P1, 8 P2 fixed in artifact, 16 P3 resolved or assigned to named later stages. | `pass_with_risk` for amended Mission only | CONOPS amendment completed separately. |
| CONOPS_AMENDMENT | `docs/vtrace/CONOPS.md` | settled and merged | `be2ca00` | `8d21c99` via PR #5 | all eight SWITCHYARD roles | Standard-depth review: 0 P1, 8 P2 fixed in artifact, 16 P3 resolved or assigned to named later stages. | `pass_with_risk` for amended CONOPS only | Requirements amendment completed separately. |
| REQUIREMENTS_AMENDMENT | `docs/vtrace/REQUIREMENTS.md` | settled and merged | `8d21c99` | `52e83a4` via PR #6 | all eight SWITCHYARD roles | Standard-depth review: 0 P1, 8 P2 fixed in artifact, 16 P3 resolved or assigned to named later stages. | `pass_with_risk` for amended Requirements only | Specification amendment completed separately. |
| SPECIFICATION_AMENDMENT | `docs/vtrace/SPECIFICATION_BASELINE.md` | settled and merged | `52e83a4` | `ac66791` via PR #7 | all eight SWITCHYARD roles | Standard-depth review: 0 P1, 8 P2 fixed in artifact, 16 P3 resolved or assigned to named later stages; five gaps closed. | `pass_with_risk` for amended Specification Baseline only | Architecture is next but remains unopened. |
| SYSTEM_LANDSCAPE | `signals/discover/competitors/major-scheduling-systems-competitors-2026-08-21.md` | complete | `4cef424` | PR #9; exact merge SHA in child Git history | discover-competitors standard depth | Status quo plus eight commercial systems, six context families, 18 findings, table stakes, risk analysis, and three amendments. | `PROCEED` to Architecture with eight entry conditions | Architecture remains unopened. |
| ARCHITECTURE | `docs/vtrace/ARCHITECTURE.md` | settled | `4558bf1` | `43df81c` via PR #11 | all eight SWITCHYARD roles | Standard-depth review: 0 P1, 8 P2 fixed in artifact, 16 P3 resolved or assigned to named later stages. | `pass_with_risk` for Architecture only | Interfaces remains unopened. |
| INTERFACES | `docs/vtrace/INTERFACES.md` | settled | `19ea3e2` | `3ed8f19` via PR #12 | all eight SWITCHYARD roles | Standard-depth review: 0 P1, 8 P2 fixed in artifact, 16 P3 resolved or assigned to named later stages. | `pass_with_risk` for Interfaces only | Design remains unopened. |
| SCHEDULING_METHOD_LITERATURE | `signals/discover/literature/scheduling-algorithm-and-proof-strategy-literature-2026-08-21.md` | complete | `445197c` | `bf7e0b3` via PR #13 | discover-literature standard depth | Nineteen sources across all four tiers; five claims strongly supported; one high-risk universal-hybrid claim scoped. | `PROCEED` to evidence-gated Design | Design completed in the same pulse; no solver selected. |
| DESIGN | `docs/vtrace/DESIGN.md` | settled | `445197c` | `bf7e0b3` via PR #13 | all eight SWITCHYARD roles | Standard-depth review: 0 P1, 8 P2 fixed in artifact, 16 P3 resolved or assigned to named later stages. | `pass_with_risk` for Design only | Code Rigor remains unopened. |
| CODE_RIGOR | `docs/vtrace/CODE_RIGOR.md` | settled | `b76ca8a` | current Code Rigor PR; exact merge SHA in child history | all eight SWITCHYARD roles | Standard-depth review: 0 P1, 8 P2 fixed in artifact, 16 P3 resolved or assigned to named pre-code/adopter work packages. R-series audit recommends pattern reuse now and evidence-gated RLINE extraction later. | `pass_with_risk` for Code Rigor only | Pre-code proof plan is next and remains unopened. |
| IMPLEMENTATION_PLAN | `docs/vtrace/IMPLEMENTATION_PLAN.md` | settled after deep amendment | `89863e5` | current amendment PR; exact merge SHA in child history | all eight SWITCHYARD roles, deep depth | Prior 22 P2/18 P3 resolved. Revalidation: 0 P1, 0 P2, 40 controlled P3 obligations with named destinations. | `approved_with_conditions` for sequence only; implementation remains deferred | Source Plan is next; Work Packages remains unopened. |
| SOURCE_PLAN | `docs/vtrace/SOURCE_PLAN.md` | settled | `7f70fc4` | current Source Plan PR; exact merge SHA in child history | all eight SWITCHYARD roles | Standard-depth review: 0 P1, 8 P2 fixed, 16 P3 fixed or assigned. First slice admits only invented synthetic or explicitly redistributable public payload; other classes are metadata-only sentinels. | `pass_with_risk` for source planning only | Work Packages is next and remains unopened. |
| SCHEDULING_DOCTRINE | `signals/discover/synthesize/scheduling-principles-and-pitfalls-synthesize-2026-08-21.md` | settled | `d3742e2` | current doctrine PR; exact merge SHA in child history | all eight SWITCHYARD roles | Standard-depth review: 0 P1, 8 P2 fixed, 16 P3 fixed or assigned. CRAFTWORKS contributes orchestration controls, while transport semantics remain SWITCHYARD/GAUGE/TARMAC-owned. | `PROCEED` at 92% confidence | Work Packages must map applicable SP/PIT IDs to proof destinations. |
| WORK_PACKAGES | `docs/vtrace/WORK_PACKAGES.md` | settled | `c66571a` | current Work Packages PR; exact merge SHA in child history | all eight SWITCHYARD roles | Standard-depth review: 0 P1, 8 P2 fixed, 16 P3 fixed or assigned. All 11 packages remain blocked; SP/PIT and queue-gap evidence have named destinations. | `pass_with_risk` for package planning only | Verification is next; implementation remains blocked. |
| VERIFICATION | `docs/vtrace/VERIFICATION.md` | settled | `0a15c55` | current Verification PR; exact merge SHA in child history | all eight SWITCHYARD roles | Standard-depth review: 0 P1, 8 P2 fixed, 16 P3 fixed or assigned. All 43 requirements and 14 Code Rigor constraints have methods; implementation evidence remains planned/blocked. | `pass_with_risk` for verification planning only | Validation is next; implementation remains blocked. |
| VALIDATION | `docs/vtrace/VALIDATION.md` | settled | `d73d6cb` | current Validation PR; exact merge SHA in child history | all eight SWITCHYARD roles | Standard-depth review: 0 P1, 8 P2 fixed, 16 P3 fixed or assigned. All Mission needs/constraints and CONOPS actors/scenarios have acceptance destinations; no product validation is preclaimed. | `pass_with_risk` for validation planning only | Trace is next; implementation remains blocked. |
| TRACE | `docs/vtrace/TRACE.md` | settled | `c4f07ec` | current Trace PR; exact merge SHA in child history | all eight SWITCHYARD roles | Standard-depth review: 0 P1, 8 P2 fixed, 16 P3 fixed or assigned. All controlled ID families have forward/reverse destinations; ARCH-011..014 downstream omission is closed. | `pass_with_risk` for trace planning only | Final Review is next; implementation remains blocked. |
| REVIEW | `docs/vtrace/REVIEW.md` | settled | `f427a03` | current Review PR; exact merge SHA in child history | all eight SWITCHYARD roles | Standard-depth review: 0 P1, 8 P2 fixed, 16 P3 fixed or assigned. Fail-closed pre-manifest entry, exact scope, evidence, claims, and stop rules are fixed. | `pass_with_risk` for WP-001 entry only | WP-001 may begin separately after merge; WP-002+ remain blocked. |
