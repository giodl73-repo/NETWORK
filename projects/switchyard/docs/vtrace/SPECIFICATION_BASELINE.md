# Specification Baseline

## Scope

Repo: SWITCHYARD

Baseline type: mixed observed-current and accepted-target

Baseline date: 2026-08-21

This baseline controls what exists now, what behavior is accepted as a target,
and what remains unknown. It does not select architecture, interfaces, schemas,
algorithms, solvers, packages, persistence, time or numeric representation,
performance thresholds, or implementation language details.

## Baseline Truth

| Classification | Controlled statement |
|---|---|
| current | The repository contains the private `switchyard-core` Rust library implementing WP-001 exact structural admission at L1 plus its VTRACE governance and retained synthetic evidence. |
| current | There is no candidate checker, feasibility result, solver, generator, adapter, public compatibility promise, package release, benchmark result, adopter evidence, operational integration, or authority claim. |
| target | The accepted requirements define intended behavior that later architecture, interfaces, design, implementation, verification, and validation must satisfy. |
| deprecated | No implemented behavior or public contract exists to deprecate. |
| unknown | Representation, algorithm, package, compatibility, performance, and adopter-mapping decisions listed below remain unresolved and must not be inferred. |

## Specification Sources

| Source | Evidence | Classification | Notes |
|---|---|---|---|
| `README.md` and `PRODUCT_PLAN.md` | WP-001 status, product boundary, adopter sequence, and non-goals. | current and target | Product summary; WP-002 remains target behavior. |
| `docs/vtrace/MISSION.md` | `NEED-001` through `NEED-008`, `CON-001` through `CON-010`, and first validation scenarios. | accepted target | Mission fixed point. |
| `docs/vtrace/CONOPS.md` | `CO-SCN-001` through `CO-SCN-006`, outcome taxonomy, revisioned inputs, and authority handoffs. | accepted target | CONOPS fixed point. |
| `docs/vtrace/REQUIREMENTS.md` | `REQ-001` through `REQ-043` with parent, priority, owner, and verification method. | accepted target | Amended Requirements fixed point and primary parent for `SPEC-*`. |
| `signals/discover/literature/service-success-and-network-form-literature-2026-08-20.md` | Twenty-source review of temporal accessibility, network form, first/last mile, resilience, and route-value objectives. | current evidence | Identifies an upstream requirement gap; does not select operator policy or architecture. |
| Repo tree inspection | One dependency-free private Rust package with exact admission modules; no checker/result/oracle module. | current | Objective boundary check repeated at this pulse. |
| Tests and fixtures | Fourteen WP-001 synthetic integration tests; no WP-002 candidate-truth corpus. | current and current absence | Admission evidence cannot be promoted to feasibility evidence. |
| CLI, API, schema, config, file, or event behavior | None. | current absence | Concrete interfaces remain unknown. |
| Released package or downstream product use | None. | current absence | GAUGE and TARMAC are intended adopters, not adoption evidence. |

## Controlled Specification Items

### Evaluation Basis and Input Semantics

| Spec ID | Parent REQ IDs | Type | Classification | Specification Statement | Verification Method | Validation Method | Owner | Risk | Status |
|---|---|---|---|---|---|---|---|---|---|
| SPEC-001 | REQ-001, REQ-016 | product | target | One evaluation basis consists of the applicable request, resource/capacity, rule, objective, service-profile, accessibility, network-policy, service-value, resilience, disruption, evaluation-configuration, and provenance revision identities plus explicit non-applicability declarations; every result retains the complete applicable bond. | Contract inspection and missing-revision fixtures. | Replay, service-profile, and disruption scenarios. | SWITCHYARD | high | accepted target |
| SPEC-002 | REQ-002 | software behavior | target | Input acceptance completes before feasibility evaluation. A missing, contradictory, unsupported, or internally inconsistent required element produces `invalid input/model` and no feasibility conclusion. | Negative fixtures with evaluation-entry observation. | Negative-outcome scenario. | SWITCHYARD | high | accepted target |
| SPEC-003 | REQ-003 | product | target | Hard constraints, soft preferences, objectives, permitted relaxations, and uncertainty remain separately identifiable from input through result; no category changes implicitly. | Semantic contract inspection and paired fixtures. | Rail, aviation, disruption, and job-shop scenarios. | SWITCHYARD | high | accepted target |
| SPEC-004 | REQ-004 | interface behavior | target | Consumer-provided identities and ordered request/path relationships survive evaluation and result handoff without neutral-core interpretation of domain policy. | Round-trip identity and ordering fixtures. | GAUGE, TARMAC, and job-shop demonstrations. | SWITCHYARD | high | accepted target |
| SPEC-005 | REQ-005, REQ-017 | software behavior | target | A baseline-dependent comparison or repair begins only after exact baseline-bond matching. Any relevant mismatch yields stale or invalid-comparison status and no current candidate. | Per-revision mutation tests. | Disruption and replay scenarios. | SWITCHYARD | high | accepted target |

### Outcome and Explanation Semantics

| Spec ID | Parent REQ IDs | Type | Classification | Specification Statement | Verification Method | Validation Method | Owner | Risk | Status |
|---|---|---|---|---|---|---|---|---|---|
| SPEC-006 | REQ-006 | product | target | Each evaluation result exposes exactly one primary class: `feasible candidate`, `candidate violates constraints`, `infeasible`, `invalid input/model`, `incomplete evaluation`, `internal failure`, `no admissible repair`, or `stale result`. Subordinate detail cannot silently replace, merge, or strengthen the primary class. | Exhaustive outcome enumeration, one-of contract tests, and compatibility inspection. | Negative-outcome and repair scenarios. | SWITCHYARD | high | accepted target |
| SPEC-007 | REQ-007 | software behavior | target | `candidate violates constraints` means one complete supplied candidate has checker-established violations under its exact accepted basis. `infeasible` means separately qualified infeasibility for the exact accepted basis and declared model scope. Candidate rejection, limit/cancellation, search behavior, and internal failure map only to their distinct classes and cannot establish model infeasibility. | Paired candidate-violation/model-infeasibility, limit, cancellation, and fault fixtures with claim-scope inspection. | Negative-outcome scenario and analyst review. | SWITCHYARD | high | accepted target |
| SPEC-008 | REQ-008, REQ-010 | product | target | Every result carries its revision basis, assumptions, evaluation posture, objective posture where applicable, and handoff-safe diagnostics. A feasible result is explicitly an analytical candidate. A candidate-violation result identifies the rejected candidate and permits revision/correction handoff without presenting it as feasible; every negative class carries no fabricated feasible candidate or model-infeasibility proof. | Result-contract, candidate-bond, and class-specific handoff tests across every primary class. | Analyst and safety/authority review. | SWITCHYARD | high | accepted target |
| SPEC-009 | REQ-009 | product | target | Candidate-violation and model-infeasibility explanations reference only the requests, resources, time regions, and declared constraints actually implicated by their respective established evidence, identify exact claim scope, and distinguish established evidence from heuristic explanation. Participation implies neither model infeasibility, causality, blame, nor minimality without separate proof. | Candidate-local and model-scope known-conflict fixtures, evidence substitution/removal, and label inspection. | Rail, aviation, and negative-outcome scenarios. | SWITCHYARD | high | accepted target |

### Repair and Candidate Comparison

| Spec ID | Parent REQ IDs | Type | Classification | Specification Statement | Verification Method | Validation Method | Owner | Risk | Status |
|---|---|---|---|---|---|---|---|---|---|
| SPEC-010 | REQ-011, REQ-012 | product | target | A repair request names one accepted baseline, classifies every baseline commitment as fixed, reopenable within declared bounds, or outside scope, and enumerates permitted change classes. Undeclared relaxation and implicit hard-constraint relaxation are inadmissible. | Completeness inspection and undeclared-relaxation fixtures. | Disruption planner review. | SWITCHYARD | high | accepted target |
| SPEC-011 | REQ-013 | product | target | Each repair candidate records its baseline-relative changed commitments, applied relaxations, remaining conflicts, objective tradeoffs, comparison basis, and complete revision bonds. | Golden semantic comparison fixtures. | Capacity-reduction repair scenario. | SWITCHYARD | high | accepted target |
| SPEC-012 | REQ-014, REQ-015 | product | target | Zero established candidates within declared bounds produces `no admissible repair`. Multiple candidates expose their declared comparison criteria; global-optimality language is permitted only when later evaluation evidence justifies that exact claim. | Null-repair and complete/incomplete candidate-set fixtures. | Disruption planner and scheduling review. | SWITCHYARD | high | accepted target |

### Replay and Reproducibility

| Spec ID | Parent REQ IDs | Type | Classification | Specification Statement | Verification Method | Validation Method | Owner | Risk | Status |
|---|---|---|---|---|---|---|---|---|---|
| SPEC-013 | REQ-018 | product | target | Replay and comparison expose one basis class: identical-basis, changed-basis, invalid comparison, or non-reproducible, together with the revision change set or failure basis. | Four-class replay fixture suite. | Replay and comparison scenario. | SWITCHYARD | high | accepted target |
| SPEC-014 | REQ-019 | software behavior | target | Identical accepted inputs and evaluation configuration follow a documented reproducibility posture. Any allowed divergence is detectable in result identity or diagnostics and cannot masquerade as identical output. | Repeated-run tests under the later Design posture. | Maintainer replay review. | SWITCHYARD | high | accepted target |

### Domain, Authority, and Custody Boundaries

| Spec ID | Parent REQ IDs | Type | Classification | Specification Statement | Verification Method | Validation Method | Owner | Risk | Status |
|---|---|---|---|---|---|---|---|---|---|
| SPEC-015 | REQ-020, REQ-023 | product boundary | target | The neutral behavior contains no universal rail or aviation policy. The synthetic job-shop control uses only neutral concepts; requiring transport-specific semantics records a shared-boundary failure. | Boundary inspection and contrasting-domain fixtures. | GAUGE, TARMAC, and job-shop demonstrations. | SWITCHYARD | high | accepted target |
| SPEC-016 | REQ-021 | interface behavior | target | The rail boundary preserves an ordered end-to-end path and GAUGE-declared resource, headway, connection, possession, recurrence, and time constraints while labeling every output as analytical rather than a granted train path. | GAUGE round-trip and constraint-visibility fixtures. | Rail capacity and authority review. | SWITCHYARD | high | accepted target |
| SPEC-017 | REQ-022 | interface behavior | target | The aviation boundary preserves movement requests and TARMAC-declared capacity and separation constraints while keeping request, analytical candidate, and coordinator allocation semantically distinct. | TARMAC round-trip and label fixtures. | Aviation coordinator and authority review. | SWITCHYARD | high | accepted target |
| SPEC-018 | REQ-024, REQ-025 | product boundary | target | A consumer handoff preserves primary outcome, revision bonds, assumptions, applicability declarations, applicable service-value and resilience posture, provenance posture, and analytical-authority disclaimer. SWITCHYARD exposes no capability that approves allocation, dispatches, signals, controls air traffic, actuates operations, certifies safety, or decides regulatory compliance. | Handoff round-trip tests and capability-surface inspection. | Safety and authority scenario review. | SWITCHYARD | high | accepted target |
| SPEC-019 | REQ-026, REQ-028 | data custody | target | Every nontrivial input and fixture records its applicable synthetic, licensed, public, restricted, or pointer-only posture plus source pointer, citation, license, and redistribution metadata; synthetic material remains labeled in inventories and reports. | Custody completeness fixtures and inventory inspection. | Source-custodian review across validation scenarios. | SWITCHYARD | high | accepted target |
| SPEC-020 | REQ-027 | data custody | target | Results and diagnostics retain source linkage but do not reproduce restricted or sensitive source payload into an output lacking authorization for that material. | Restricted-source output fixtures and leakage inspection. | Source-custodian and operator-context review. | SWITCHYARD | high | accepted target |

### Service Profiles, Accessibility, and Network Form

| Spec ID | Parent REQ IDs | Type | Classification | Specification Statement | Verification Method | Validation Method | Owner | Risk | Status |
|---|---|---|---|---|---|---|---|---|---|
| SPEC-021 | REQ-029 | product | target | Each service-success dimension has exactly one applicability posture for an evaluation: applicable with a bonded revision, or explicitly non-applicable with its declaring owner. Missing applicable, numeric zero, satisfied, unavailable, and non-applicable are distinct states. | Applicability-state enumeration and omission/zero mutation fixtures. | Cross-domain neutrality and service-portfolio scenarios. | SWITCHYARD | high | accepted target |
| SPEC-022 | REQ-030, REQ-031 | product | target | Each applicable temporal profile retains immutable identity, covered-period meaning, and comparison role. Cross-profile results preserve one separately attributable outcome and service-value posture per profile, including explicit incomplete or unevaluated status, before any aggregate rendering. | Profile identity, calendar-boundary mutation, and per-profile result fixtures. | Peak/midday/evening/overnight/weekend portfolio review. | SWITCHYARD | high | accepted target |
| SPEC-023 | REQ-032, REQ-033 | interface behavior | target | Applicable accessibility declarations preserve consumer identities for purposes, destinations, populations, access/egress, waits, transfers, connections, reliability, measures, and thresholds. Results identify exact scope and revision and classify each component as supplied, derived under a later-controlled method, unavailable, or unevaluated; SWITCHYARD does not invent forecast input. | Round-trip, missing-component, derivation-label, and scope mutation fixtures. | End-to-end access and first/last-mile scenario review. | SWITCHYARD with consumer adapter | high | accepted target |
| SPEC-024 | REQ-034 | product boundary | target | Network-form eligibility is a bonded consumer policy declaration. Evaluation admits only declared eligible forms and contains no undocumented preference for direct, point-to-point, hub-and-spoke, pulsed/timed-hub, grid, trunk-feeder, or flexible-feeder behavior. | Eligibility mutation and prohibited-default fixtures. | Contrasting operator-policy and neutrality-control demonstrations. | SWITCHYARD | high | accepted target |
| SPEC-025 | REQ-035 | interface behavior | target | Each applicable network-form candidate retains the declared end-to-end path and attributable access/egress, wait, transfer, connection-protection, and reliability consequences needed for comparison; omission produces invalid or incomplete comparison rather than a favorable default. | Direct/hub/feeder round-trip and omitted-consequence fixtures. | Timed-hub, direct, and flexible-feeder comparison review. | SWITCHYARD with consumer adapter | high | accepted target |

### Service Value, Resilience, and Policy

| Spec ID | Parent REQ IDs | Type | Classification | Specification Statement | Verification Method | Validation Method | Owner | Risk | Status |
|---|---|---|---|---|---|---|---|---|---|
| SPEC-026 | REQ-036 | product | target | Applicable ridership/productivity, coverage, equity, accessibility, network contribution, cost, and protected-obligation dimensions remain separately identified. Hard, protected, soft, objective, relaxed, unavailable, and unevaluated postures cannot change category implicitly. | Category permutation and implicit-conversion fixtures. | Service policy owner review. | SWITCHYARD | high | accepted target |
| SPEC-027 | REQ-037, REQ-038 | product | target | A candidate comparison exposes declared criteria, priority or dominance posture, per-dimension tradeoffs, unevaluated evidence, and applied relaxations. Feasibility does not confer successful, preferred, accessible, equitable, resilient, or obligation-satisfying status; each such label requires exact scoped evidence, and no universal route-value score is implied. | Claim-removal, dominance, missing-evidence, and scalarization fixtures. | Route-retention and multiobjective portfolio review. | SWITCHYARD | high | accepted target |
| SPEC-028 | REQ-039 | product | target | A resilience basis is accepted only when it bonds one nominal basis, disruption revision, comparison horizon, declared degradation and recovery measures, protected slack or alternatives, commitments, obligations, and repair bounds. Missing or mismatched elements stop the resilience comparison before interpretation. | Per-element omission and revision-mutation fixtures. | Missed-connection, outage, and capacity-loss scenarios. | SWITCHYARD | high | accepted target |
| SPEC-029 | REQ-040, REQ-041 | product | target | A resilience result links nominal and disrupted outcomes and separately reports degradation, recovery posture, changed commitments, conflicts, service-value tradeoffs, and declared reserved capacity, slack, or alternatives. Recovery reserves remain identifiable and cannot be rendered only as nominal inefficiency; nominal utilization is not resilience. | Nominal/disrupted linkage and paired-reserve fixtures. | Disruption planner and operator review. | SWITCHYARD | high | accepted target |
| SPEC-030 | REQ-042 | product boundary | target | Service purposes, populations, thresholds, weights, protected obligations, topology eligibility, and acceptance decisions retain consumer owner identity and contain no universal neutral-core value or approval policy. | Contrasting-consumer fixtures and policy-default inspection. | GAUGE, TARMAC, job-shop, and service-planner boundary review. | SWITCHYARD | high | accepted target |
| SPEC-031 | REQ-043 | data custody | target | Applicable population, activity, origin/destination, accessibility, and operator-policy material retains provenance, permitted-use, authorization, derivation, and disclosure posture. Results preserve linkage while unauthorized outputs omit restricted payload and do not imply observed evidence from synthetic inputs. | Authorization, derivation-lineage, redaction, and synthetic-label fixtures. | Source-custodian and consumer-context review. | SWITCHYARD | high | accepted target |

## Closed Service-success Gaps

| Gap ID | Amended parent coverage | Controlled specification | Closure status |
|---|---|---|---|
| GAP-SVC-001 | NEED-009; CON-011; CO-SCN-007; REQ-029 through REQ-031 | SPEC-001, SPEC-021, SPEC-022 | closed at target semantic baseline; exact calendar representation deferred |
| GAP-SVC-002 | NEED-010; CON-012, CON-013, CON-016; CO-SCN-007; REQ-032, REQ-033 | SPEC-023, SPEC-031 | closed at target semantic baseline; exact measures and authorization deferred |
| GAP-SVC-003 | NEED-011; CON-014; CO-SCN-007; REQ-034, REQ-035 | SPEC-024, SPEC-025 | closed at target semantic baseline; no universal topology selected |
| GAP-SVC-004 | NEED-012; CON-015; CO-SCN-008; REQ-039 through REQ-041 | SPEC-028, SPEC-029 | closed at target semantic baseline; exact resilience measures deferred |
| GAP-SVC-005 | NEED-013; CON-012, CON-013; CO-SCN-007, CO-SCN-008; REQ-036 through REQ-038, REQ-042 | SPEC-026, SPEC-027, SPEC-030 | closed at target semantic baseline; values and policy remain consumer-owned |

## Target Contract Families

No current public product contract exists. These families control semantics for
later Interfaces work; their concrete surfaces and encodings remain unknown.

| Contract ID | Spec IDs | Target semantic surface | Compatibility rule | Change-control trigger | Planned verification |
|---|---|---|---|---|---|
| CONTRACT-001 | SPEC-001 through SPEC-005 | Scenario acceptance and evaluation-basis contract. | Existing accepted revision categories and semantic separations may not be removed or reinterpreted without parent requirement change. | Change to required revision, semantic category, identity/order preservation, or stale-baseline behavior. | Contract fixtures and mutation tests. |
| CONTRACT-002 | SPEC-006 through SPEC-009 | Outcome and explanation contract. | Candidate violation, model infeasibility, and every degraded/failure class remain exhaustive, exclusive, and scope-stable; additions require parent requirement change plus compatibility/exhaustiveness analysis. | Added, removed, merged, strengthened, or redefined outcome, claim-scope, handoff, or evidence-strength class. | Exhaustive outcome, candidate/model scope, handoff, and known-conflict fixtures. |
| CONTRACT-003 | SPEC-010 through SPEC-012 | Repair and comparison contract. | Baseline, commitment, bound, change, and objective meanings cannot loosen implicitly. | Change to repair scope, relaxation, candidate, null, or optimality semantics. | Repair boundary and candidate-set fixtures. |
| CONTRACT-004 | SPEC-013, SPEC-014 | Replay and reproducibility contract. | Basis classification and detectable-divergence guarantees remain interpretable across compatible versions. | Change to revision identity, comparison class, or reproducibility posture. | Repeated-run and comparison fixtures. |
| CONTRACT-005 | SPEC-015 through SPEC-018 | Domain-adapter and authority-handoff contract. | Domain policy remains consumer-owned and analytical status cannot be upgraded during rendering. | Change to neutral/domain ownership, handoff content, or prohibited capability boundary. | Cross-domain demonstrations and capability inspection. |
| CONTRACT-006 | SPEC-019, SPEC-020 | Provenance and information-handling contract. | Custody posture and source linkage cannot be weakened across compatible versions. | Change to custody class, required metadata, diagnostic exposure, or redistribution behavior. | Custody and restricted-output fixtures. |
| CONTRACT-007 | SPEC-021 through SPEC-025 | Applicability, temporal-profile, accessibility, and network-form comparison contract. | Missing, zero, unavailable, unevaluated, and non-applicable meanings remain distinct; topology and access consequences cannot disappear across compatible versions. | Change to applicability, profile identity, access scope, topology eligibility, or transfer/connection semantics. | Applicability, profile, round-trip, and omitted-consequence fixtures. |
| CONTRACT-008 | SPEC-026 through SPEC-030 | Service-value, claim-integrity, resilience, and policy-ownership contract. | Dimension categories, claim evidence, nominal/disrupted linkage, reserve identity, and consumer policy ownership cannot loosen implicitly. | Change to value category, success claim, resilience basis/result, reserve posture, or policy owner. | Category, claim-removal, resilience-linkage, reserve, and contrasting-policy fixtures. |
| CONTRACT-009 | SPEC-031 | Sensitive service-success custody contract. | Authorization, derivation, disclosure, redaction, and synthetic-evidence posture cannot be weakened. | Change to sensitive input class, authorization, derived lineage, diagnostic disclosure, or synthetic labeling. | Authorization, lineage, redaction, and synthetic-label fixtures. |

## Package and Language Allocation

| Spec IDs | Current allocation | Target responsibility | Forbidden responsibility | Status |
|---|---|---|---|---|
| SPEC-001 through SPEC-005 | private `switchyard-core` exact foundation for the WP-001 structural subset | Preserve the accepted Architecture/Interfaces/Design allocation while retaining admission-only evidence limits. | WP-001 cannot claim candidate truth, feasibility, solver behavior, adoption, or full SPEC completion. | partial implementation at WP-001 L1; target contract remains broader |
| SPEC-006 through SPEC-031 | no current implementation | Follow the accepted Architecture/Interfaces/Design allocation only after each package entry gate. | No solver, dependency, persistence layer, adapter, or RLINE extraction is implied by this amendment. | accepted target / blocked by owning package |

Rust 2024, MSRV 1.85.0, the one-package foundation, exact numeric/time posture,
unsafe prohibition, and validation profiles are now controlled by settled Code
Rigor and WP-001 evidence. This amendment selects no additional package,
dependency, feature, type, algorithm, or solver.

## Nonfunctional Acceptance Constraints

| Constraint ID | Parent Spec IDs | Constraint | Threshold or rule | Verification Method | Status |
|---|---|---|---|---|---|
| SPEC-NF-001 | SPEC-001, SPEC-005, SPEC-011, SPEC-013 | Revision integrity | No result may omit an applicable revision bond or compare an unmatched baseline as current. | Completeness and per-revision mutation tests. | accepted target |
| SPEC-NF-002 | SPEC-006 through SPEC-009, SPEC-012 | Claim integrity | No candidate-violation, incomplete, invalid, failed, stale, or null outcome may be represented as feasible or model-infeasible contrary to its exact primary class and evidence scope. | Exhaustive outcome, claim-removal, and negative-path tests. | accepted target |
| SPEC-NF-003 | SPEC-014 | Reproducibility visibility | Identical-basis reruns follow the later documented posture; permitted divergence is always detectable. | Repeated-run analysis. | accepted target; exact posture unknown |
| SPEC-NF-004 | SPEC-015 through SPEC-018 | Authority isolation | No product surface may claim or perform operational approval, allocation, control, safety certification, or compliance decision. | Capability inspection and role review. | accepted target |
| SPEC-NF-005 | SPEC-019, SPEC-020 | Custody preservation | Applicable provenance is complete and restricted payload is absent from unauthorized outputs. | Custody completeness and leakage tests. | accepted target |
| SPEC-NF-006 | all | Performance | No throughput, latency, scale, memory, optimality-gap, or real-time threshold is accepted without workload and benchmark evidence. | Specification inspection; later benchmark study. | explicit unknown |
| SPEC-NF-007 | SPEC-021 through SPEC-025 | Applicability and comparison integrity | No missing applicable dimension or omitted connection consequence may be rendered as zero, satisfied, non-applicable, or favorable. | State-enumeration, omission, and mutation fixtures. | accepted target |
| SPEC-NF-008 | SPEC-026, SPEC-027 | Service-claim integrity | Feasibility or throughput alone may not confer successful, preferred, accessible, equitable, resilient, or obligation-satisfying status. | Claim-removal and evidence-scope fixtures. | accepted target |
| SPEC-NF-009 | SPEC-028, SPEC-029 | Resilience integrity | Every resilience result preserves exact nominal/disrupted linkage, declared measures, and reserve posture; utilization alone is not resilience. | Linkage, basis mutation, and paired-reserve fixtures. | accepted target |
| SPEC-NF-010 | SPEC-030 | Policy isolation | No neutral behavior supplies universal service values, topology preferences, protected obligations, or acceptance decisions. | Contrasting-consumer and capability inspection. | accepted target |
| SPEC-NF-011 | SPEC-031 | Sensitive service-data custody | No unauthorized output reproduces restricted service-success payload or presents synthetic material as observed. | Authorization, redaction, and synthetic-label fixtures. | accepted target |

## Assumptions and Controlled Unknowns

| ID | Item | Impact | Disposition | Owner |
|---|---|---|---|---|
| SPEC-UNK-001 | Concrete scenario, result, conflict, repair, provenance, and handoff encodings. | Blocks public interfaces and compatibility mechanics. | Defer to Interfaces after Architecture; CONTRACT-001 through CONTRACT-006 preserve semantics. | SWITCHYARD |
| SPEC-UNK-002 | Time scale, time zone, recurrence, numeric range, tolerance, and deterministic ordering. | Correctness and replay risk. | Resolve in Design and Code Rigor before implementation. | SWITCHYARD |
| SPEC-UNK-003 | Solver family, feasibility proof posture, conflict explanation method, repair search, and optimality evidence. | Correctness, claim strength, and performance risk. | Resolve in Architecture and Design; no solver implied here. | SWITCHYARD |
| SPEC-UNK-004 | Evaluation limits and performance thresholds. | Determines incomplete status, capacity, and usability claims. | Gather workload/benchmark evidence before Design and Validation planning. | SWITCHYARD |
| SPEC-UNK-005 | Rail standards versions, messages, and exact GAUGE mapping. | Adopter compatibility and source-custody risk. | Resolve in Interfaces with GAUGE-owned evidence. | SWITCHYARD with GAUGE adopter review |
| SPEC-UNK-006 | Aviation standards versions, messages, and exact TARMAC mapping. | Adopter compatibility, policy, and source-custody risk. | Resolve in Interfaces with TARMAC-owned evidence. | SWITCHYARD with TARMAC adopter review |
| SPEC-UNK-007 | Diagnostic redaction and authorization model for restricted or sensitive material. | Information leakage risk. | Resolve in Interfaces and Design before restricted fixtures are admitted. | SWITCHYARD |
| SPEC-UNK-008 | Package/crate/module allocation and RLINE dependency or extraction. | Dependency direction and maintenance risk. | Resolve in Architecture from demonstrated responsibilities only. | SWITCHYARD |
| SPEC-UNK-009 | Compatibility versioning and migration policy. | Consumer upgrade and replay risk. | Resolve in Interfaces before any public surface is accepted. | SWITCHYARD |
| SPEC-UNK-010 | Rust edition, MSRV, unsafe policy, dependency policy, and L0/L1/L2 commands. | Build, portability, and reviewability risk. | Resolve in Code Rigor before implementation planning. | SWITCHYARD |
| SPEC-UNK-011 | Concrete service-profile taxonomy, calendar boundaries, civil-time recurrence, and aggregate comparison posture. | Incorrect profile boundaries could misclassify night, weekend, seasonal, or exceptional service. | Allocate responsibility in Architecture; resolve contract shape in Interfaces and exact representation in Design. | SWITCHYARD with operator/adopter review |
| SPEC-UNK-012 | Concrete accessibility, generalized-time, population, destination, access/egress, wait, transfer, reliability, measure, and threshold semantics. | Throughput could be mistaken for useful end-to-end service. | Allocate neutral versus adapter responsibility in Architecture; resolve measures with adopter evidence in Interfaces/Design/Validation. | SWITCHYARD with consumer adapters |
| SPEC-UNK-013 | Concrete neutral network-form vocabulary and transfer/connection encoding. | Hub, feeder, grid, and direct candidates could be compared on an incomplete basis. | Allocate adapter/core responsibility in Architecture and resolve interfaces without choosing a default topology. | SWITCHYARD with rail/transit adopters |
| SPEC-UNK-014 | Concrete robustness, degradation, recovery, protected-slack, alternative-capacity, and comparison-horizon measures. | High nominal utilization could erase recovery options. | Allocate responsibility in Architecture; select measures and methods in Design/Validation. | SWITCHYARD with disruption operations review |
| SPEC-UNK-015 | Concrete route-value dimensions, dominance/weight representation, protected-obligation encoding, and policy owner mechanics. | Low-ridership but necessary coverage could be silently optimized away. | Allocate policy boundary in Architecture; resolve interfaces/design while keeping values operator-owned. | SWITCHYARD with operator/adopter review |
| SPEC-UNK-016 | Authorization, aggregation, derivation-lineage, redaction, and disclosure mechanics for sensitive service-success data. | Accessibility analysis could expose restricted population, activity, OD, or policy material. | Allocate custody boundary in Architecture and resolve enforcement in Interfaces/Design/Source Plan. | SWITCHYARD with source custodian and consumer review |

All unknowns are explicit deferrals to named stages. None is evidence of
current behavior, and no implementation work package may assume its answer.

## Requirement-to-Spec Coverage

| Requirement ID | Spec IDs | Coverage status |
|---|---|---|
| REQ-001 | SPEC-001 | covered |
| REQ-002 | SPEC-002 | covered |
| REQ-003 | SPEC-003 | covered |
| REQ-004 | SPEC-004 | covered |
| REQ-005 | SPEC-005 | covered |
| REQ-006 | SPEC-006 | covered |
| REQ-007 | SPEC-007 | covered |
| REQ-008 | SPEC-008 | covered |
| REQ-009 | SPEC-009 | covered |
| REQ-010 | SPEC-008 | covered |
| REQ-011 | SPEC-010 | covered |
| REQ-012 | SPEC-010 | covered |
| REQ-013 | SPEC-011 | covered |
| REQ-014 | SPEC-012 | covered |
| REQ-015 | SPEC-012 | covered |
| REQ-016 | SPEC-001 | covered |
| REQ-017 | SPEC-005 | covered |
| REQ-018 | SPEC-013 | covered |
| REQ-019 | SPEC-014 | covered |
| REQ-020 | SPEC-015 | covered |
| REQ-021 | SPEC-016 | covered |
| REQ-022 | SPEC-017 | covered |
| REQ-023 | SPEC-015 | covered |
| REQ-024 | SPEC-018 | covered |
| REQ-025 | SPEC-018 | covered |
| REQ-026 | SPEC-019 | covered |
| REQ-027 | SPEC-020 | covered |
| REQ-028 | SPEC-019 | covered |
| REQ-029 | SPEC-021 | covered |
| REQ-030 | SPEC-022 | covered |
| REQ-031 | SPEC-022 | covered |
| REQ-032 | SPEC-023 | covered |
| REQ-033 | SPEC-023 | covered |
| REQ-034 | SPEC-024 | covered |
| REQ-035 | SPEC-025 | covered |
| REQ-036 | SPEC-026 | covered |
| REQ-037 | SPEC-027 | covered |
| REQ-038 | SPEC-027 | covered |
| REQ-039 | SPEC-028 | covered |
| REQ-040 | SPEC-029 | covered |
| REQ-041 | SPEC-029 | covered |
| REQ-042 | SPEC-030 | covered |
| REQ-043 | SPEC-031 | covered |

## Spec-to-Future-Evidence Coverage

WP-001 admission evidence exists at L1, but no candidate-truth, model-
infeasibility, result, or explanation evidence exists. The table records planned
evidence classes for all unimplemented specification surfaces.

| Spec IDs | Planned verification | Expected result | Evidence pointer | Status |
|---|---|---|---|---|
| SPEC-001 through SPEC-005 | Contract, mutation, invalid-input, identity, and ordering fixtures. | Exact basis accepted or rejected without stale ambiguity. | future `VERIFICATION.md` | planned |
| SPEC-006 through SPEC-009 | Exhaustive outcome, candidate/model-scope, fault, limit, cancellation, handoff, substitution, claim-removal, and known-conflict fixtures. | One truthful primary outcome with correctly scoped evidence and no candidate-to-model claim strengthening. | future `VERIFICATION.md` / VER-002 and VER-003 | planned / blocked by WP-002 entry |
| SPEC-010 through SPEC-012 | Repair-bound, null-repair, and candidate-comparison fixtures. | Only admissible, fully described candidates or valid null outcome. | future `VERIFICATION.md` | planned |
| SPEC-013, SPEC-014 | Replay-class and repeated-run fixtures. | Basis class and reproducibility posture remain visible. | future `VERIFICATION.md` | planned |
| SPEC-015 through SPEC-018 | Cross-domain, adapter round-trip, capability, and authority inspections. | Neutral boundary survives without operational authority. | future `VERIFICATION.md` and `VALIDATION.md` | planned |
| SPEC-019, SPEC-020 | Custody-completeness and restricted-output fixtures. | Provenance remains complete without unauthorized payload reproduction. | future `VERIFICATION.md` | planned |
| SPEC-021 through SPEC-025 | Applicability, temporal-profile, accessibility, topology-eligibility, and connection-consequence fixtures. | Profile and topology comparisons remain complete without missing-as-zero or erased-transfer behavior. | future `VERIFICATION.md` and `VALIDATION.md` | planned |
| SPEC-026, SPEC-027 | Category, scalarization, dominance, claim-removal, and evidence-scope fixtures. | Value dimensions and obligations remain separate and every service-success claim has exact evidence. | future `VERIFICATION.md` and `VALIDATION.md` | planned |
| SPEC-028, SPEC-029 | Resilience-basis, nominal/disrupted-linkage, and paired-reserve fixtures. | Degradation, recovery, and reserve posture remain visible without utilization-as-resilience claims. | future `VERIFICATION.md` and `VALIDATION.md` | planned |
| SPEC-030, SPEC-031 | Contrasting-policy, authorization, lineage, redaction, and synthetic-label fixtures. | Policy remains consumer-owned and sensitive material remains within its custody posture. | future `VERIFICATION.md` | planned |

## Role Review Notes

The original standard-depth review is recorded in
`signals/roles/check/switchyard-service-success-specification-amendment-roles-check-2026-08-20.md`.
The WP-002 outcome review is recorded separately in
`signals/roles/check/switchyard-wp002-candidate-outcome-specification-roles-check-2026-08-21.md`.

| Role | Highest finding | Disposition |
|---|---|---|
| Scheduling Researcher | Missing, zero, unavailable, and non-applicable states plus value categories and claims require stable semantics. | resolved in SPEC-021, SPEC-026, SPEC-027, and SPEC-NF-007/008. |
| Rail Capacity Planner | Network-form comparison must preserve profile basis, end-to-end paths, transfers, connections, and reliability. | resolved in SPEC-022, SPEC-024, SPEC-025, and CONTRACT-007. |
| Aviation Slot Coordinator | Service dimensions and topology policy must remain scenario-applicable and consumer-owned. | resolved in SPEC-021, SPEC-024, SPEC-030, and CONTRACT-008. |
| Disruption Operations Lead | Resilience needs a complete basis, nominal/disrupted linkage, visible reserves, and service tradeoffs. | resolved in SPEC-028, SPEC-029, SPEC-NF-009, and CONTRACT-008. |
| Safety and Authority Guardian | Feasible or resilient labels could imply operational quality, safety, or acceptance. | resolved in SPEC-018, SPEC-027, SPEC-030, and SPEC-NF-008/010. |
| Rust Systems Engineer | Semantic closure must not invent calendar types, formulas, topology encoding, objective representation, or algorithms. | resolved through controlled unknowns, contract families, and package non-allocation. |
| Scope Keeper | Specification could expand into forecasting, routing, universal transit policy, or fictional implementation. | resolved in SPEC-023, SPEC-024, SPEC-030, Baseline Truth, and product boundaries. |
| Source Custody Auditor | Sensitive service-success inputs and derived measures need authorization, lineage, redaction, and synthetic posture. | resolved in SPEC-031, SPEC-NF-011, CONTRACT-009, and SPEC-UNK-016. |

WP-002 amendment fixed-point decision: `pass_with_risk` for SPEC-006 through
SPEC-009 and directly affected baseline/contract/evidence truth only. The
standard-depth eight-role review raised no P1 blockers; eight P2 findings are
fixed and sixteen P3 findings are fixed or assigned to Interfaces, Design, Code
Rigor, Source Plan, Verification, Validation, and the WP-002 entry gate.

## Specification Gate

Decision: `pass_with_risk` for the amended target specification baseline.

- [x] All 43 accepted `REQ-*` rows map to one or more accepted `SPEC-*` items.
- [x] Current absence, accepted targets, and unknowns are visibly distinct.
- [x] Target contract families have an owner, compatibility rule, and
  change-control trigger without inventing a concrete interface.
- [x] WP-001's one-package Rust allocation is recorded without authorizing a
  WP-002 module/type/package/dependency decision.
- [x] Unknowns are assigned to Architecture, Interfaces, Design, Code Rigor,
  or evidence collection.
- [x] Every controlled specification names credible future verification and
  validation methods while claiming no current evidence.
- [x] Time-profile, accessibility, network-form, resilience, and multiobjective
  route-value behavior has accepted parent requirements and mapped specs.

Rationale: thirty-one target specs control the intended product. SPEC-006
through SPEC-009 now prevent a checked violation of one supplied candidate from
becoming a stronger claim that the accepted model is infeasible. The Interfaces
outcome amendment is next; Design alignment, WP-002 entry, implementation, and
right-side proof execution remain unopened.
