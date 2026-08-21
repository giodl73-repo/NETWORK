# Architecture

## Scope and Status

Repo: SWITCHYARD

Architecture status: accepted target allocation; no implementation exists.

This artifact allocates product responsibilities across logical boundaries. It
does not define schemas, public APIs, message formats, Rust crates, algorithms,
solver products, persistence technology, time or numeric types, performance
thresholds, or operational integrations. Those decisions remain assigned to
Interfaces, Design, Code Rigor, and the pre-code proof plan.

## Architectural Thesis

SWITCHYARD is an embeddable analytical engine between consumer-owned domain
adapters and one or more isolated evaluation capabilities. Its durable product
truth is the accepted scenario basis and the qualified analytical result—not a
solver's internal state, a scalar score, a graphical rendering, or an
operational decision.

The architecture therefore separates:

1. domain translation and policy ownership;
2. neutral scenario admission and revision custody;
3. feasibility, explanation, comparison, repair, and replay orchestration;
4. replaceable evaluation capabilities and their proof limits;
5. evidence construction and authorization-aware projection; and
6. human or institutional approval and operational action.

## Architecture Decisions

| ID | Decision | Consequence |
|---|---|---|
| ARCH-001 | The accepted scenario bundle and result envelope are the architectural source of analytical truth. | Backend state, logs, and consumer rendering cannot silently change outcome meaning. |
| ARCH-002 | Domain adapters are outside the neutral engine and retain standards, civil-time interpretation, resource semantics, policy, and authority. | GAUGE, TARMAC, and future consumers translate into neutral semantics and validate the round trip. |
| ARCH-003 | Admission completes before evaluation capability invocation. | Missing, contradictory, unsupported, unauthorized, or internally inconsistent input cannot become infeasibility. |
| ARCH-004 | Evaluation capabilities sit behind a solver-independent port and return qualified capability evidence. | A backend timeout, limit, unsupported feature, or fault cannot become product-level infeasibility or optimality. |
| ARCH-005 | Feasibility, explanation, candidate comparison, bounded repair, and replay are distinct orchestration responsibilities. | Each operation has its own acceptance basis and cannot borrow a stronger claim from another operation. |
| ARCH-006 | Every accepted input and produced result is immutable and revision-bonded. | A changed basis creates a new branch or stale classification; it never mutates prior evidence in place. |
| ARCH-007 | Service profiles, accessibility, network forms, value dimensions, resilience, and obligations are applicable declarations, not universal engine policy. | Missing, unavailable, unevaluated, zero, and non-applicable remain distinct. |
| ARCH-008 | Results carry visualization-ready evidence, while visualization itself belongs to consumers. | Conflicts, paths, time regions, changes, tradeoffs, evidence strength, and omissions remain renderable without embedding a UI. |
| ARCH-009 | Custody and authorization are enforced at admission and output projection, with provenance retained through derivations. | Diagnostic usefulness cannot override source rights or restricted-output posture. |
| ARCH-010 | The first implementation remains inside SWITCHYARD's repository-owned product boundary. | No RLINE extraction or dependency is justified until repeated stable kernel use is demonstrated. |
| ARCH-011 | SWITCHYARD is local-first and analytical-only. | Network services, collaboration, control-room integration, approval, allocation, dispatch, and actuation remain outside the initial architecture. |
| ARCH-012 | Workload and benchmark claims require horizon- and scenario-specific evidence. | Toy-instance success cannot establish national-scale, seasonal, recovery, latency, or optimality claims. |
| ARCH-013 | Backend returns are quarantined until an engine-owned evidence qualifier checks their structure, basis, scope, and claim strength. | Backend vocabulary or a malformed certificate cannot become a public outcome directly. |
| ARCH-014 | Each evaluation invocation has an explicit, revisioned resource and cancellation posture. | Exhaustion and cancellation remain containable and visible rather than hanging, mutating, or strengthening a result. |

## System Context

```text
domain sources / incumbent suites / policy owners / custodians
                              |
                              v
                    consumer-owned adapter
                 translate + validate + authorize
                              |
                              v
      +---------------------------------------------------+
      |                 SWITCHYARD engine                 |
      | admission -> orchestration -> evidence/projection |
      |                     |                             |
      |                     v                             |
      |          isolated evaluation capability           |
      +---------------------------------------------------+
                              |
                              v
                    consumer-owned adapter
               loss check + domain rendering
                              |
                              v
               analyst / authorized decision process
```

Incumbent suites may provide or consume information through a consumer adapter;
they are not dependencies whose private behavior SWITCHYARD claims to replace.
Authorities and operators remain outside the analytical trust boundary.

## Logical Responsibility Map

These are logical responsibilities, not crate, module, process, thread, or
deployment decisions.

| Boundary | Owns | Must not own | Principal trace |
|---|---|---|---|
| Consumer adapter | Domain-to-neutral translation, standards mapping, civil-time interpretation, domain identifiers, policy declarations, and round-trip validation. | Neutral outcome reclassification, universal engine behavior, or authority laundering. | SPEC-004, SPEC-015 through SPEC-018, SPEC-023 through SPEC-025, SPEC-030 |
| Scenario admission | Structural and semantic completeness, applicability posture, supported-capability check, authorization-to-evaluate, and exact revision acceptance. | Feasibility conclusions, invented defaults, or domain-policy interpretation. | SPEC-001 through SPEC-005, SPEC-021, SPEC-028, SPEC-031 |
| Revision and provenance ledger | Immutable identities, bonds, lineage, custody posture, basis comparison, and stale detection. | Mutable “latest” truth, source payload duplication, or compatibility policy not yet defined. | SPEC-001, SPEC-005, SPEC-013, SPEC-014, SPEC-019, SPEC-020, SPEC-031 |
| Evaluation orchestrator | Operation selection, accepted-basis handoff, capability negotiation, limit posture, result assembly, and primary outcome classification. | Solver internals, domain approval, hidden relaxation, or unsupported proof claims. | SPEC-002, SPEC-006 through SPEC-008, SPEC-010, SPEC-012, SPEC-014 |
| Evaluation capability port | Neutral problem capability request and qualified return of candidate, conflict/proof evidence, limit status, unsupported status, or failure. | Public outcome semantics, policy defaults, unrestricted diagnostics, or direct consumer rendering. | SPEC-006, SPEC-007, SPEC-009, SPEC-012, SPEC-014 |
| Evidence qualifier | Structural checking, exact-basis checking, claim-scope checking, and later-defined independent candidate/certificate verification before outcome mapping. | Inventing missing proof, accepting backend self-labels as product truth, or claiming a stronger checker than exists. | SPEC-006 through SPEC-009, SPEC-012, SPEC-014 |
| Explanation and evidence builder | Traceable requests, resources, time regions, constraints, evidence strength, assumptions, omissions, and backend qualification. | Unproved minimal conflict, causality, safety, optimality, or authorization claims. | SPEC-008, SPEC-009, SPEC-018, SPEC-020 |
| Comparison and repair coordinator | Common-basis checks, commitment classes, permitted changes, candidate differences, dominance posture, null repair, and tradeoff preservation. | Implicit hard-constraint relaxation, universal scalarization, or operational candidate selection. | SPEC-005, SPEC-010 through SPEC-012, SPEC-026, SPEC-027 |
| Profile and resilience coordinator | Per-profile attribution, nominal/disrupted linkage, degradation/recovery posture, reserve identity, and incomplete-profile visibility. | Calendar interpretation, resilience-policy selection, or aggregation that hides weak profiles. | SPEC-021, SPEC-022, SPEC-028, SPEC-029 |
| Replay and comparison classifier | Identical-, changed-, invalid-, and non-reproducible-basis classification with detectable divergence. | Claiming bit identity or comparability beyond the later reproducibility contract. | SPEC-013, SPEC-014 |
| Output projector | Audience-authorized result projection, redaction, analytical labels, and handoff envelope. | Changing the primary class, hiding degraded status, exposing restricted payload, or approving action. | SPEC-008, SPEC-018 through SPEC-020, SPEC-027, SPEC-031 |
| Scenario harness | Deterministic experiment invocation, fixture inventory, result capture, and later regression evidence. | Production authority, benchmark claims without workloads, or synthetic-as-observed claims. | SPEC-014, SPEC-019, SPEC-NF-006 |
| Authorized consumer process | Acceptance, rejection, publication, allocation, dispatch, and operational action. | Representing its decision as made by SWITCHYARD. | SPEC-018, SPEC-NF-004 |

## Dependency and Trust Direction

Information flows inward through admission and outward through projection.
Authority does not flow inward, and backend claims do not flow outward without
qualification.

- The neutral orchestration responsibilities depend on accepted neutral
  semantics, not on GAUGE, TARMAC, vendor-suite, or standards-message types.
- Consumer adapters depend on a later SWITCHYARD interface contract and may
  depend on their own standards and suites.
- Evaluation backends implement a later capability contract; the product
  contract does not depend on a backend's private model or status vocabulary.
- The scenario harness consumes the same public analytical boundary planned for
  adopters; it does not receive privileged truth shortcuts.
- A future RLINE dependency or extraction requires evidence of a stable,
  reusable kernel in more than one product. No such edge is accepted now.

## Evaluation Flow and Failure Containment

1. The adapter declares the decision question, applicability, policy owner,
   source/custody posture, and exact revisions.
2. Admission validates completeness, consistency, support, and evaluation
   authorization. Rejection stops before any backend call.
3. The orchestrator records an immutable accepted basis and selects the
   requested analytical operation.
4. Capability negotiation verifies that an available backend can represent the
   accepted scope and required evidence posture. Unsupported scope is not
   silently approximated.
5. The backend receives only the neutral, authorized capability request and
   returns qualified evidence or a limit/failure/unsupported condition.
6. The evidence qualifier checks the return against the accepted basis and the
   later-defined verification posture. Malformed, mismatched, or overclaimed
   evidence is quarantined and cannot reach outcome mapping.
7. The orchestrator maps checked evidence into exactly one product outcome
   without strengthening its claim.
8. Evidence builders attach traceable conflicts, changes, tradeoffs,
   assumptions, omissions, and evidence-strength labels.
9. The output projector applies audience authorization and redaction while
   preserving outcome, bonds, and authority disclaimers.
10. The adapter validates the semantic round trip and renders domain language.
11. An authorized external process decides what, if anything, happens next.

Backend crash, cancellation, resource exhaustion, unsupported capability, or
diagnostic parse failure is contained as incomplete evaluation, internal
failure, or invalid input/model according to the later interface contract. None
may be mapped to proven infeasibility, feasibility, no admissible repair, or
optimality merely because no candidate was returned.

### Operation-completion rules

| Established condition | Permitted primary outcome posture |
|---|---|
| Admission rejects missing, contradictory, unsupported, inconsistent, or unauthorized required input. | `invalid input/model`; no backend conclusion. |
| A candidate is checked against the exact accepted hard-constraint basis. | `feasible candidate`; search completeness and optimality remain separately qualified. |
| Infeasibility evidence is checked for the exact accepted scope. | `infeasible`; no conclusion beyond that scope. |
| Limits or cancellation end evaluation before feasibility or infeasibility is established. | `incomplete evaluation`. |
| Backend, orchestration, or evidence-qualification failure prevents trustworthy interpretation. | `internal failure`. |
| A complete bounded repair evaluation establishes zero admissible candidates. | `no admissible repair`; an incomplete search cannot use this class. |
| A required baseline bond no longer matches. | `stale result`, or invalid comparison where no accepted comparison basis exists. |

Finding a feasible candidate does not by itself establish preferred, complete,
resilient, or globally optimal status. Conversely, failure to return a candidate
does not establish infeasibility or no admissible repair.

## Planning Horizon and State Responsibility Map

Horizons are explicit scenario and evidence contexts. They do not form one
implicitly mutable schedule, and SWITCHYARD does not authorize promotion from
one horizon to another.

| Horizon/state | Typical question | Required distinction | Owner outside core | SWITCHYARD responsibility |
|---|---|---|---|---|
| Strategic concept | Which service/network concepts merit further analysis? | Forecast or policy inputs versus analytical results. | Consumer planning and policy process. | Compare only declared alternatives and evidence posture. |
| Capacity planning | Can requests fit declared resource/capacity envelopes? | Capacity declaration versus analytical feasibility. | Authorized capacity owner and adapter. | Bond declarations and expose conflicts/candidates. |
| Timetable production | Can a calendar-valid detailed plan satisfy declared constraints? | Draft candidate versus published or allocated plan. | Consumer suite and authorized planning process. | Preserve paths, coupled resources, profiles, and constraints. |
| Day-specific planning | What changes under a dated calendar, possession, exception, or seasonal basis? | Recurring baseline versus exact day/season branch. | Consumer adapter and authorized planner. | Require explicit changed basis and prevent silent overwrite. |
| Disruption/recovery | Which bounded repairs remain admissible after a named change? | Fixed/reopenable commitments, nominal/disrupted results, and accepted action. | Disruption planner and operator. | Return qualified repairs or truthful null/degraded outcomes. |
| Post-operational analysis | What can be learned from observed outcomes? | Observed evidence versus simulated, optimized, or planned evidence. | Data custodian and consumer analysis process. | Preserve provenance and comparable-basis classification only. |

Allowed analytical transitions create a new bonded basis: branch, reevaluate,
compare, repair within declared bounds, or replay. Publication, allocation,
dispatch, actuation, and declaration of observed truth are external transitions
and have no SWITCHYARD command or capability.

When authorized consumers retain a decision link for audit, that link is a new
external provenance record. It cannot mutate the prior analytical result,
change its primary class, or serve as evidence that SWITCHYARD made the
decision.

Temporal profiles such as peak, midday, evening, overnight, weekday, weekend,
seasonal, and exceptional service are orthogonal to horizon. Each applicable
profile retains its own outcome and may not be hidden by an aggregate. Exact
calendar and civil-time representation remains a Design decision.

## Evidence and Authority Classes

| Class | Meaning | May support | Must not imply |
|---|---|---|---|
| Declared input | Consumer- or authority-supplied premise with revision and provenance. | Evaluation basis. | Independent truth, certification, or universal policy. |
| Derived analytical evidence | Deterministic or qualified derivation from an accepted basis. | Conflict, candidate, comparison, or repair explanation at its stated strength. | Observation, causality beyond method, safety, or approval. |
| Backend proof/certificate | Capability-produced evidence whose scope and checker posture are recorded later. | Only the exact feasibility, infeasibility, bound, or optimality claim justified. | Stronger public truth than the checked evidence. |
| Simulation evidence | Output of a declared simulation model and configuration. | Scenario sensitivity or later validation comparison. | Observed operational performance or certified safety. |
| Observed outcome | Rights-cleared consumer evidence of what occurred. | Post-operational comparison under an explicit basis. | That SWITCHYARD caused or approved the outcome. |
| Operational decision | Recorded external accept/reject/allocate/dispatch action. | Audit linkage when authorized. | A SWITCHYARD analytical result or command. |

Evidence strength is monotone: projection and rendering may preserve or weaken
a claim for safety/custody, but may never strengthen it.

## Visualization-ready Evidence Contract

The later Interfaces artifact must make it possible for a consumer to render,
without parsing backend logs:

- involved request, path-step, resource, rule, and time-region identities;
- ordered paths, connections, transfers, coupled-resource references, and
  calendar/profile applicability supplied by adapters;
- baseline-relative changes, relaxations, remaining conflicts, and reserves;
- per-profile and per-dimension values, unavailable/unevaluated posture,
  dominance or priority basis, and claim strength;
- nominal/disrupted linkage and degradation/recovery posture;
- complete revision/provenance bonds and redaction markers; and
- primary outcome, incomplete/failure diagnostics, assumptions, and authority
  disclaimer.

The engine does not prescribe a graph, timetable, map, Gantt chart, dashboard,
or user interface. Interfaces must preserve stable identity and ordering so
consumer renderers can construct those views and detect loss.

## Standards, Sources, and Adapter Round Trips

Exact rail, transit, aviation, airport, workforce, and calendar standards remain
an Interfaces responsibility supported by primary-source and license review.
Architecture requires a three-step loss check:

1. the adapter records which source concepts were represented, declared
   non-applicable, aggregated, approximated, or unsupported, including identity,
   order, multiplicity, resource coupling, connection, hierarchy, unit/time
   interpretation, applicability, capacity-source, and policy-owner posture;
2. admission rejects loss that would change the declared analytical question or
   required evidence posture; and
3. the return adapter verifies that outcome class, identities, ordering, bonds,
   omissions, tradeoffs, and authority labels survived domain rendering.

An unsupported or lossy mapping remains visible. It is never repaired with a
neutral-core domain default.

Declared capacity, policy rules, demand or service-value inputs, and authority
decisions retain separate owners even when one source system supplies several
of them. SWITCHYARD neither synthesizes a missing capacity declaration nor
infers allocation policy from historical assignments.

## Solver Isolation and Capability Negotiation

Architecture accepts a replaceable evaluation-capability boundary but selects
no solver family. The later contract must declare, per capability invocation:

- supported neutral features and unsupported combinations;
- feasibility, explanation, repair, comparison, and proof capabilities;
- configured limits and cancellation posture;
- reproducibility and permitted-nondeterminism posture;
- evidence/certificate strength and any independent checking requirement;
- backend identity and configuration revision; and
- diagnostic sensitivity and redaction posture.

Every invocation also receives explicit later-defined time, memory, work,
candidate-count, output-size, and cancellation limits as applicable. The engine
must be able to stop accepting backend work after cancellation, bound what it
retains, and classify exhaustion without relying on backend process survival.
This is a behavioral allocation, not a choice of threads, processes, sandbox,
or operating-system mechanism.

The orchestrator owns public outcome mapping. A backend cannot emit a public
product result directly, relax an undeclared constraint, invent a policy weight,
or claim global optimality beyond its completed and checked evidence.

## Custody and Disclosure Boundary

Custody metadata travels beside all applicable scenario elements and derived
evidence. Admission establishes whether material may be evaluated for the
declared purpose and audience; projection establishes what may leave the engine
boundary. Intermediate or backend diagnostics are no exception.

Restricted population, activity, origin/destination, accessibility, operator
policy, infrastructure, or operational payload remains pointer-first where
required. Derived aggregates retain lineage and disclosure posture. Redaction
must preserve the existence and class of withheld evidence so an omitted value
cannot appear to be zero, satisfied, or unavailable for analytical reasons.

Only the minimum authorized view needed for a declared capability may cross the
backend port. Raw backend logs and diagnostics are restricted intermediate
material until classified and projected; they never bypass the output
projector. Authorization denial or inability to construct a sufficient
minimized view stops evaluation rather than silently weakening the question.

Exact authorization, aggregation, derivation, and redaction mechanics remain
for Interfaces, Design, and Source Plan.

## Physical Packaging Posture

The accepted physical boundary is one SWITCHYARD-owned analytical product with
an external consumer-adapter boundary and an internal replaceable evaluation-
capability boundary. The planned CLI/scenario harness is a consumer of that
same analytical boundary, not a second source of truth.

Whether these responsibilities become one or several Rust crates, processes, or
features remains a Code Rigor and pre-code planning decision. No plugin ABI,
service protocol, database, daemon, cloud control plane, or RLINE extraction is
accepted by this architecture.

“Embeddable” means callable through a later controlled analytical interface. It
does not imply an always-on production service, multi-user collaboration,
remote execution, automatic ingestion, or operational availability commitment.

## Quality Attribute Allocation

| Attribute | Architectural mechanism | Remaining decision |
|---|---|---|
| Claim integrity | Central outcome mapping and evidence-strength monotonicity. | Concrete result encoding and independent proof checking. |
| Determinism/replay | Immutable bonds, backend/config identity, replay classifier, detectable divergence. | Ordering, time/numeric representation, seed and concurrency posture. |
| Extensibility | Neutral adapter and capability boundaries with explicit unsupported states. | Interface versioning and compatibility policy. |
| Safety/authority isolation | No actuation surface; mandatory analytical handoff and external decision boundary. | Capability/interface inspection rules. |
| Custody | Admission authorization, lineage preservation, audience-aware projection. | Authorization and redaction model. |
| Resilience of the software | Failure containment and truthful incomplete/internal-failure outcomes. | Resource limits, cancellation, recovery, and persistence design. |
| Performance honesty | Workload-specific evidence and no accepted threshold without benchmarks. | Representative corpora, targets, and measurement protocol. |
| Reviewability | Visualization-ready evidence independent of backend logs. | Concrete interface and fixture formats. |

## Workload and Evidence Allocation

Verification and Validation planning must define separate workload families for:

- national- or regional-scale cyclic/timed-hub rail planning with calendar
  variants and protected connections;
- works, possessions, resource outages, missed connections, and bounded repair;
- peak, midday, evening, overnight, weekday, weekend, seasonal, and exceptional
  service portfolios;
- direct, hub, grid, trunk-feeder, and flexible-feeder comparisons with access,
  transfer, coverage, equity, and obligation evidence;
- seasonal airport declared capacity and request/candidate/allocation separation;
- coupled vehicle, crew, maintenance, energy, gate, platform, or analogous
  resources only where the consumer adapter supplies the semantics;
- job-shop neutrality controls; and
- invalid, infeasible, incomplete, failed, stale, non-reproducible, and no-repair
  outcomes.

Each performance, scale, completeness, or optimality claim must identify the
workload, basis, backend/configuration, limits, custody posture, and evidence
strength. This architecture accepts no threshold.

## Rejected Alternatives

| Alternative | Rejection reason |
|---|---|
| Full rail, transit, airline, airport, or operations-control suite | Duplicates incumbent workflow and absorbs domain standards, policy, data, UI, and authority. |
| Solver-shaped public contract | Couples product truth to one algorithm's vocabulary and failure modes. |
| Universal route-value score | Hides obligations, missing evidence, policy ownership, and incomparable dimensions. |
| One mutable “current schedule” | Erases horizon, calendar, branch, baseline, and stale-result distinctions. |
| Backend logs as explanations | Are unstable, capability-specific, potentially restricted, and not a semantic evidence contract. |
| Neutral-core standards messages | Make domain revision and policy a core dependency and defeat the neutrality control. |
| Direct operational actuation | Crosses the analytical authority boundary and introduces unaccepted safety and availability obligations. |
| Premature microservices, plugin ABI, or multi-crate decomposition | Freezes distribution boundaries before interfaces, workloads, and implementation evidence exist. |

## Specification Allocation

All 31 target specifications are allocated without changing their meaning.

| Spec range | Primary architecture responsibility | Supporting boundary |
|---|---|---|
| SPEC-001 through SPEC-005 | Scenario admission; revision and provenance ledger. | Consumer adapter; evaluation orchestrator. |
| SPEC-006 through SPEC-009 | Evaluation orchestrator; evidence qualifier; explanation and evidence builder. | Evaluation capability port; output projector. |
| SPEC-010 through SPEC-012 | Comparison and repair coordinator. | Evaluation orchestrator; capability port. |
| SPEC-013, SPEC-014 | Replay and comparison classifier. | Revision ledger; scenario harness. |
| SPEC-015 through SPEC-018 | Consumer adapter and authorized consumer process boundaries. | Admission; output projector. |
| SPEC-019, SPEC-020 | Revision/provenance ledger and output projector. | Admission; source custodian. |
| SPEC-021 through SPEC-025 | Profile/resilience coordinator and consumer adapter. | Admission; comparison coordinator. |
| SPEC-026, SPEC-027 | Comparison and repair coordinator. | Evidence builder; output projector. |
| SPEC-028, SPEC-029 | Profile and resilience coordinator. | Revision ledger; comparison/repair coordinator. |
| SPEC-030 | Consumer policy boundary. | Admission; comparison coordinator. |
| SPEC-031 | Admission, revision/provenance ledger, and output projector. | Consumer adapter and source custodian. |

## Controlled Deferrals

| ID | Decision not made here | Required destination |
|---|---|---|
| DARCH-001 | Concrete scenario, result, repair, replay, capability, evidence, custody, and handoff surfaces. | Interfaces |
| DARCH-002 | Standards/message versions, mappings, compatibility, and loss-report encoding. | Interfaces with GAUGE/TARMAC evidence |
| DARCH-003 | Time scale, calendar/civil-time model, numeric ranges, tolerances, and deterministic ordering. | Design and Code Rigor |
| DARCH-004 | Solver family, algorithms, proof checking, conflict extraction, repair search, and optimality posture. | Design |
| DARCH-005 | Objective, dominance, priority, topology, accessibility, and resilience representations and measures. | Interfaces and Design with adopter evidence |
| DARCH-006 | Authorization, aggregation, lineage, redaction, and diagnostic disclosure mechanics. | Interfaces, Design, and Source Plan |
| DARCH-007 | Rust edition, MSRV, crate graph, dependencies, unsafe policy, feature policy, and validation commands. | Code Rigor and pre-code proof plan |
| DARCH-008 | Persistence, cache, concurrency, cancellation, resource budgets, and deployment form. | Design after workload evidence |
| DARCH-009 | Performance, scale, latency, memory, completeness, and optimality thresholds. | Design and Validation planning after benchmark study |
| DARCH-010 | Public compatibility, versioning, migration, and deprecation policy. | Interfaces |

## Architecture Gate

Decision: `pass_with_risk` for the target logical Architecture.

- [x] All 31 target specifications have an allocated responsibility.
- [x] All eight systems-survey entry conditions are addressed.
- [x] Neutral core, adapters, suites, authorities, custodians, backends, and
  harness responsibilities are distinct.
- [x] Planning horizons and temporal profiles cannot overwrite one another.
- [x] Simulation, optimization/backend evidence, observed outcomes, and
  operational decisions remain distinct.
- [x] Solver failure and limits cannot strengthen public product truth.
- [x] Visualization-ready evidence is required without selecting a UI.
- [x] No schema, API, solver, crate graph, standards version, or code is opened.

## Role Review Notes

The standard-depth review is recorded in
`signals/roles/check/switchyard-architecture-roles-check-2026-08-21.md`.

| Role | Highest finding | Disposition |
|---|---|---|
| Scheduling Researcher | Backend self-labels could become public truth without independent qualification. | Resolved by `ARCH-013`, the evidence qualifier, and operation-completion rules. |
| Rail Capacity Planner | A generic round trip could flatten coupled path, connection, resource, and calendar semantics. | Resolved by the expanded three-step structural loss check. |
| Aviation Slot Coordinator | Capacity, policy, demand/value, and authority ownership could be conflated. | Resolved by distinct owner/source posture and prohibited inference. |
| Disruption Operations Lead | Incomplete repair search could be mistaken for no admissible repair. | Resolved by explicit operation-completion rules and revisioned limits. |
| Safety and Authority Guardian | External decisions could retroactively upgrade an analytical result. | Resolved by immutable result truth and external decision provenance. |
| Rust Systems Engineer | Fault, malformed evidence, exhaustion, and cancellation needed containment. | Resolved by evidence quarantine and bounded invocation allocation; mechanisms remain deferred. |
| Scope Keeper | Embeddable could imply a cloud or operational service commitment. | Resolved by the narrow analytical-interface definition and rejected deployment assumptions. |
| Source Custody Auditor | Whole-bundle backend disclosure could violate least disclosure. | Resolved by minimum authorized capability views and restricted-intermediate diagnostics. |

Fixed-point result: 0 P1, 8 P2 fixed in this artifact, and 16 P3 resolved or
assigned to named later stages. No critical or major actionable finding remains.

Interfaces was not opened by this decision. Opening it requires its own pulse,
artifact, and role-review fixed point.
