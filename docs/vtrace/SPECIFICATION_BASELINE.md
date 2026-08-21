# Specification Baseline

## Scope

Repo: SWITCHYARD

Baseline type: mixed observed-current and accepted-target

Baseline date: 2026-08-20

This baseline controls what exists now, what behavior is accepted as a target,
and what remains unknown. It does not select architecture, interfaces, schemas,
algorithms, solvers, packages, persistence, time or numeric representation,
performance thresholds, or implementation language details.

## Baseline Truth

| Classification | Controlled statement |
|---|---|
| current | The repository contains governance, product intent, Mission, CONOPS, Requirements, role definitions, and review evidence only. |
| current | There is no Cargo manifest, source tree, executable, library, solver, public product interface, package release, benchmark result, operational integration, or implemented product behavior. |
| target | The accepted requirements define intended behavior that later architecture, interfaces, design, implementation, verification, and validation must satisfy. |
| deprecated | No implemented behavior or public contract exists to deprecate. |
| unknown | Representation, algorithm, package, compatibility, performance, and adopter-mapping decisions listed below remain unresolved and must not be inferred. |

## Specification Sources

| Source | Evidence | Classification | Notes |
|---|---|---|---|
| `README.md` and `PRODUCT_PLAN.md` | Governance-only status, product boundary, adopter sequence, and non-goals. | current and target | Product summary; not an implementation claim. |
| `docs/vtrace/MISSION.md` | `NEED-001` through `NEED-008`, `CON-001` through `CON-010`, and first validation scenarios. | accepted target | Mission fixed point. |
| `docs/vtrace/CONOPS.md` | `CO-SCN-001` through `CO-SCN-006`, outcome taxonomy, revisioned inputs, and authority handoffs. | accepted target | CONOPS fixed point. |
| `docs/vtrace/REQUIREMENTS.md` | `REQ-001` through `REQ-028` with parent, priority, owner, and verification method. | accepted target | Requirements fixed point and primary parent for `SPEC-*`. |
| `signals/discover/literature/service-success-and-network-form-literature-2026-08-20.md` | Twenty-source review of temporal accessibility, network form, first/last mile, resilience, and route-value objectives. | current evidence | Identifies an upstream requirement gap; does not select operator policy or architecture. |
| Repo tree inspection | No `Cargo.toml`, `src/`, or Rust source. | current | Objective absence check; repeated at this pulse. |
| Tests and fixtures | None. | current absence | Future evidence only; no behavior can be inferred. |
| CLI, API, schema, config, file, or event behavior | None. | current absence | Concrete interfaces remain unknown. |
| Released package or downstream product use | None. | current absence | GAUGE and TARMAC are intended adopters, not adoption evidence. |

## Controlled Specification Items

### Evaluation Basis and Input Semantics

| Spec ID | Parent REQ IDs | Type | Classification | Specification Statement | Verification Method | Validation Method | Owner | Risk | Status |
|---|---|---|---|---|---|---|---|---|---|
| SPEC-001 | REQ-001, REQ-016 | product | target | One evaluation basis consists of the applicable request, resource/capacity, rule, objective, disruption, evaluation-configuration, and provenance revision identities; every result retains the complete applicable bond. | Contract inspection and missing-revision fixtures. | Replay and disruption scenarios. | SWITCHYARD | high | accepted target |
| SPEC-002 | REQ-002 | software behavior | target | Input acceptance completes before feasibility evaluation. A missing, contradictory, unsupported, or internally inconsistent required element produces `invalid input/model` and no feasibility conclusion. | Negative fixtures with evaluation-entry observation. | Negative-outcome scenario. | SWITCHYARD | high | accepted target |
| SPEC-003 | REQ-003 | product | target | Hard constraints, soft preferences, objectives, permitted relaxations, and uncertainty remain separately identifiable from input through result; no category changes implicitly. | Semantic contract inspection and paired fixtures. | Rail, aviation, disruption, and job-shop scenarios. | SWITCHYARD | high | accepted target |
| SPEC-004 | REQ-004 | interface behavior | target | Consumer-provided identities and ordered request/path relationships survive evaluation and result handoff without neutral-core interpretation of domain policy. | Round-trip identity and ordering fixtures. | GAUGE, TARMAC, and job-shop demonstrations. | SWITCHYARD | high | accepted target |
| SPEC-005 | REQ-005, REQ-017 | software behavior | target | A baseline-dependent comparison or repair begins only after exact baseline-bond matching. Any relevant mismatch yields stale or invalid-comparison status and no current candidate. | Per-revision mutation tests. | Disruption and replay scenarios. | SWITCHYARD | high | accepted target |

### Outcome and Explanation Semantics

| Spec ID | Parent REQ IDs | Type | Classification | Specification Statement | Verification Method | Validation Method | Owner | Risk | Status |
|---|---|---|---|---|---|---|---|---|---|
| SPEC-006 | REQ-006 | product | target | Each evaluation result exposes exactly one primary class: `feasible candidate`, `infeasible`, `invalid input/model`, `incomplete evaluation`, `internal failure`, `no admissible repair`, or `stale result`. Subordinate detail cannot silently replace the primary class. | Exhaustive outcome enumeration and one-of contract tests. | Negative-outcome and repair scenarios. | SWITCHYARD | high | accepted target |
| SPEC-007 | REQ-007 | software behavior | target | `infeasible` means established infeasibility for the exact accepted basis and declared model scope. Limit exhaustion and internal failure map only to their distinct primary classes. | Controlled infeasible, limited, and fault-injected fixtures. | Negative-outcome scenario and analyst review. | SWITCHYARD | high | accepted target |
| SPEC-008 | REQ-008, REQ-010 | product | target | Every result carries its revision basis, assumptions, evaluation posture, objective posture where applicable, and handoff-safe diagnostics. A feasible result is explicitly an analytical candidate; every non-feasible class carries no fabricated feasible candidate. | Result-contract tests across every primary class. | Analyst and safety/authority review. | SWITCHYARD | high | accepted target |
| SPEC-009 | REQ-009 | product | target | Infeasible-result explanation references the requests, resources, time regions, and declared constraints actually implicated by available evidence and labels whether each explanation is established evidence or heuristic. No minimality claim is implied without later proof. | Known-conflict fixture comparison and label inspection. | Rail, aviation, and negative-outcome scenarios. | SWITCHYARD | high | accepted target |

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
| SPEC-018 | REQ-024, REQ-025 | product boundary | target | A consumer handoff preserves primary outcome, revision bonds, assumptions, provenance posture, and analytical-authority disclaimer. SWITCHYARD exposes no capability that approves allocation, dispatches, signals, controls air traffic, actuates operations, certifies safety, or decides regulatory compliance. | Handoff round-trip tests and capability-surface inspection. | Safety and authority scenario review. | SWITCHYARD | high | accepted target |
| SPEC-019 | REQ-026, REQ-028 | data custody | target | Every nontrivial input and fixture records its applicable synthetic, licensed, public, restricted, or pointer-only posture plus source pointer, citation, license, and redistribution metadata; synthetic material remains labeled in inventories and reports. | Custody completeness fixtures and inventory inspection. | Source-custodian review across validation scenarios. | SWITCHYARD | high | accepted target |
| SPEC-020 | REQ-027 | data custody | target | Results and diagnostics retain source linkage but do not reproduce restricted or sensitive source payload into an output lacking authorization for that material. | Restricted-source output fixtures and leakage inspection. | Source-custodian and operator-context review. | SWITCHYARD | high | accepted target |

## Upstream Service-success Gap

The accepted requirements allow objectives and policy to be supplied, but they
do not require the following concepts to remain explicit. The cited literature
review found strong, qualified support for all five. Adding orphan `SPEC-*` items
would break traceability, so these are blockers for a Requirements amendment,
not implied target behavior.

| Gap ID | Missing required concept | Why REQ-003 is insufficient | Required upstream disposition |
|---|---|---|---|
| GAP-SVC-001 | Configurable service profiles across peak, midday, evening, overnight, weekday, and weekend periods. | REQ-003 separates supplied objectives but does not require temporal profiles or comparisons between them. | Add parent need, operating scenario, and verifiable requirement. |
| GAP-SVC-002 | Accessibility outcomes for operator-declared purposes, destinations, populations, and first/last-mile conditions. | A generic objective can optimize vehicle movement while omitting end-to-end usefulness. | Add explicit accessibility semantics while keeping policy and population definitions adapter-owned. |
| GAP-SVC-003 | Explicit network-form alternatives and transfer costs: direct, hub-and-spoke, pulsed/timed hub, grid, trunk-feeder, and flexible feeder. | Identity and ordering preservation do not require topology or passenger transfer burden to survive comparison. | Add comparison behavior without selecting a universal topology. |
| GAP-SVC-004 | Resilience posture covering robustness, protected slack or alternatives, degradation, and recovery. | Disruption repair exists, but nominal candidates need not expose how utilization choices affect recovery capability. | Add resilience objectives/constraints and nominal-versus-disrupted comparison. |
| GAP-SVC-005 | Multiobjective route value including ridership/productivity, coverage, equity, access, network contribution, cost, and protected obligations. | Merely keeping objectives distinct does not require the policy tradeoff or prevent boardings-only route elimination. | Add operator-owned value dimensions and tradeoff reporting; prohibit a hidden universal score. |

## Target Contract Families

No current public product contract exists. These families control semantics for
later Interfaces work; their concrete surfaces and encodings remain unknown.

| Contract ID | Spec IDs | Target semantic surface | Compatibility rule | Change-control trigger | Planned verification |
|---|---|---|---|---|---|
| CONTRACT-001 | SPEC-001 through SPEC-005 | Scenario acceptance and evaluation-basis contract. | Existing accepted revision categories and semantic separations may not be removed or reinterpreted without parent requirement change. | Change to required revision, semantic category, identity/order preservation, or stale-baseline behavior. | Contract fixtures and mutation tests. |
| CONTRACT-002 | SPEC-006 through SPEC-009 | Outcome and explanation contract. | Primary outcome meanings and analytical labeling remain stable; additions require compatibility and exhaustiveness analysis. | Added, removed, merged, or redefined outcome or evidence-strength class. | Exhaustive outcome and known-conflict fixtures. |
| CONTRACT-003 | SPEC-010 through SPEC-012 | Repair and comparison contract. | Baseline, commitment, bound, change, and objective meanings cannot loosen implicitly. | Change to repair scope, relaxation, candidate, null, or optimality semantics. | Repair boundary and candidate-set fixtures. |
| CONTRACT-004 | SPEC-013, SPEC-014 | Replay and reproducibility contract. | Basis classification and detectable-divergence guarantees remain interpretable across compatible versions. | Change to revision identity, comparison class, or reproducibility posture. | Repeated-run and comparison fixtures. |
| CONTRACT-005 | SPEC-015 through SPEC-018 | Domain-adapter and authority-handoff contract. | Domain policy remains consumer-owned and analytical status cannot be upgraded during rendering. | Change to neutral/domain ownership, handoff content, or prohibited capability boundary. | Cross-domain demonstrations and capability inspection. |
| CONTRACT-006 | SPEC-019, SPEC-020 | Provenance and information-handling contract. | Custody posture and source linkage cannot be weakened across compatible versions. | Change to custody class, required metadata, diagnostic exposure, or redistribution behavior. | Custody and restricted-output fixtures. |

## Package and Language Allocation

| Spec IDs | Current allocation | Target responsibility | Forbidden responsibility | Status |
|---|---|---|---|---|
| SPEC-001 through SPEC-020 | none | Architecture shall allocate product responsibilities before Interfaces or implementation planning. | No crate, module, solver, dependency, persistence layer, or RLINE extraction is implied by this baseline. | unknown; deferred to Architecture |

Rust remains the intended implementation language from the product plan, but
edition, MSRV, crate graph, dependencies, unsafe policy, numeric/time types, and
validation profiles remain Code Rigor and Design decisions. There is no current
Rust package.

## Nonfunctional Acceptance Constraints

| Constraint ID | Parent Spec IDs | Constraint | Threshold or rule | Verification Method | Status |
|---|---|---|---|---|---|
| SPEC-NF-001 | SPEC-001, SPEC-005, SPEC-011, SPEC-013 | Revision integrity | No result may omit an applicable revision bond or compare an unmatched baseline as current. | Completeness and per-revision mutation tests. | accepted target |
| SPEC-NF-002 | SPEC-006 through SPEC-009, SPEC-012 | Claim integrity | No incomplete, invalid, failed, stale, or null outcome may be represented as feasible or proven infeasible contrary to its primary class. | Exhaustive outcome and negative-path tests. | accepted target |
| SPEC-NF-003 | SPEC-014 | Reproducibility visibility | Identical-basis reruns follow the later documented posture; permitted divergence is always detectable. | Repeated-run analysis. | accepted target; exact posture unknown |
| SPEC-NF-004 | SPEC-015 through SPEC-018 | Authority isolation | No product surface may claim or perform operational approval, allocation, control, safety certification, or compliance decision. | Capability inspection and role review. | accepted target |
| SPEC-NF-005 | SPEC-019, SPEC-020 | Custody preservation | Applicable provenance is complete and restricted payload is absent from unauthorized outputs. | Custody completeness and leakage tests. | accepted target |
| SPEC-NF-006 | all | Performance | No throughput, latency, scale, memory, optimality-gap, or real-time threshold is accepted without workload and benchmark evidence. | Specification inspection; later benchmark study. | explicit unknown |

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
| SPEC-UNK-011 | Service time-profile taxonomy and cross-profile comparison posture. | Peak-only modeling could strand evening, overnight, or weekend demand. | Resolve through upstream VTRACE amendment before Architecture. | SWITCHYARD with operator/adopter review |
| SPEC-UNK-012 | Accessibility purpose, population, destination, access/egress, and threshold semantics. | Throughput could be mistaken for useful end-to-end service. | Resolve ownership and required neutral preservation through upstream VTRACE amendment. | SWITCHYARD with consumer adapters |
| SPEC-UNK-013 | Network-form vocabulary and transfer/generalized-cost semantics. | Hub, feeder, grid, and direct candidates could be compared on an incomplete basis. | Resolve through upstream VTRACE amendment; do not choose a default topology. | SWITCHYARD with rail/transit adopters |
| SPEC-UNK-014 | Resilience capability and protected-slack semantics. | High nominal utilization could erase recovery options. | Resolve through upstream VTRACE amendment and later disruption fixtures. | SWITCHYARD with disruption operations review |
| SPEC-UNK-015 | Route-value dimensions, protected obligations, and policy ownership. | Low-ridership but necessary coverage could be silently optimized away. | Resolve through upstream VTRACE amendment; keep weights and obligations operator-owned. | SWITCHYARD with operator/adopter review |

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

## Spec-to-Future-Evidence Coverage

No verification evidence exists because implementation and Verification remain
unopened. The table records planned evidence classes only.

| Spec IDs | Planned verification | Expected result | Evidence pointer | Status |
|---|---|---|---|---|
| SPEC-001 through SPEC-005 | Contract, mutation, invalid-input, identity, and ordering fixtures. | Exact basis accepted or rejected without stale ambiguity. | future `VERIFICATION.md` | planned |
| SPEC-006 through SPEC-009 | Exhaustive outcome, fault, limit, and known-conflict fixtures. | One truthful primary outcome with correctly qualified explanation. | future `VERIFICATION.md` | planned |
| SPEC-010 through SPEC-012 | Repair-bound, null-repair, and candidate-comparison fixtures. | Only admissible, fully described candidates or valid null outcome. | future `VERIFICATION.md` | planned |
| SPEC-013, SPEC-014 | Replay-class and repeated-run fixtures. | Basis class and reproducibility posture remain visible. | future `VERIFICATION.md` | planned |
| SPEC-015 through SPEC-018 | Cross-domain, adapter round-trip, capability, and authority inspections. | Neutral boundary survives without operational authority. | future `VERIFICATION.md` and `VALIDATION.md` | planned |
| SPEC-019, SPEC-020 | Custody-completeness and restricted-output fixtures. | Provenance remains complete without unauthorized payload reproduction. | future `VERIFICATION.md` | planned |

## Role Review Notes

The standard-depth review is recorded in
`signals/roles/check/switchyard-specification-baseline-roles-check-2026-08-20.md`.

| Role | Highest finding | Disposition |
|---|---|---|
| Scheduling Researcher | A target spec could overstate proof, explanation minimality, or optimality. | resolved in SPEC-007, SPEC-009, SPEC-012, and SPEC-NF-002. |
| Rail Capacity Planner | Generic contracts could erase path continuity or turn analysis into path allocation. | resolved in SPEC-004, SPEC-015, SPEC-016, and CONTRACT-005. |
| Aviation Slot Coordinator | Request, candidate, and allocated-slot semantics require a stable target distinction. | resolved in SPEC-017, SPEC-018, and CONTRACT-005. |
| Disruption Operations Lead | Repair specification needs exact baseline, commitment, bound, and staleness behavior. | resolved in SPEC-005 and SPEC-010 through SPEC-012. |
| Safety and Authority Guardian | A “public contract” heading could imply an operational service or approved decision surface. | resolved by Target Contract Families, SPEC-018, and explicit current absence. |
| Rust Systems Engineer | Greenfield baseline must not invent packages, time types, algorithms, or deterministic thresholds. | resolved by package non-allocation, SPEC-NF-003/006, and controlled unknowns. |
| Scope Keeper | Current, target, and unknown behavior could blur into fictional implementation. | resolved in Baseline Truth, source classification, and status columns. |
| Source Custody Auditor | Provenance and restricted-output behavior need controlled acceptance rules. | resolved in SPEC-019, SPEC-020, SPEC-NF-005, and SPEC-UNK-007. |

Fixed-point decision: `blocked` for Specification Baseline scope after the
service-success literature review. The earlier standard-depth eight-role review
raised no P1 blockers within the then-declared scope, but `GAP-SVC-001` through
`GAP-SVC-005` now expose a material upstream product gap. Architecture remains
unopened pending amended VTRACE and a repeated fixed-point review.

## Specification Gate

Decision: `blocked` pending an upstream service-success amendment.

- [x] All 28 accepted `REQ-*` rows map to one or more accepted `SPEC-*` items.
- [x] Current absence, accepted targets, and unknowns are visibly distinct.
- [x] Target contract families have an owner, compatibility rule, and
  change-control trigger without inventing a concrete interface.
- [x] Package and language allocations remain unselected and cannot be assumed
  by future work.
- [x] Unknowns are assigned to Architecture, Interfaces, Design, Code Rigor,
  or evidence collection.
- [x] Every controlled specification names credible future verification and
  validation methods while claiming no current evidence.
- [ ] Time-profile, accessibility, network-form, resilience, and multiobjective
  route-value behavior has accepted parent requirements and mapped specs.

Rationale: the existing twenty specs remain valid within their scope, but the
scope is not sufficient to define service success. Architecture would otherwise
harden a peak/capacity-centric model before the operator can configure nighttime
and weekend service or compare hubs, transfers, direct routes, and flexible
first/last-mile alternatives. Reopen upstream VTRACE first.
