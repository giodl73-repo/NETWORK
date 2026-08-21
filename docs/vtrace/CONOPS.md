# Concept of Operations

## Scope

Repo: SWITCHYARD

Stage scope: define how analysts, domain adapters, service policy owners, and
authorized reviewers use the planned system to examine schedule feasibility,
service-success tradeoffs, and bounded repairs. This is an operating concept
for target behavior, not a claim of implemented behavior. The 2026-08-20
amendment traces amended Mission intent before Requirements is amended in its
own pulse. Schemas, algorithms, solver choice, public interfaces, crate layout,
performance limits, and operational integrations remain unopened.

## Operating Boundary

SWITCHYARD is a local-first analytical component used before or beside an
authorized planning process. A consumer-owned adapter assembles a revisioned
scenario bundle. SWITCHYARD validates the neutral bundle, evaluates it under a
declared configuration, and returns an inspectable analytical result. The
consumer translates that result back into domain language. An authorized person
or institution alone may accept, reject, revise, allocate, dispatch, or publish
an operating plan.

The product does not reserve tickets, allocate regulated airport slots, grant
train paths, set infrastructure capacity, certify safety, control movements, or
predict demand, weather, travel time, or delivery certainty.

## Actors

| Actor | Responsibility | Needs from SWITCHYARD | Authority boundary |
|---|---|---|---|
| Schedule or capacity analyst | Assemble and compare proposed scenarios. | Explicit input acceptance, outcome status, conflicts, assumptions, service tradeoffs, and comparison basis. | May analyze; has no authority merely by using the system. |
| Service policy owner or network planner | Declare applicable time profiles, access purposes, eligible network forms, protected obligations, and comparison priorities. | Dimensions remain separate, revisioned, and visible in every applicable comparison. | Owns policy inputs only through the authorized consumer process; SWITCHYARD neither invents nor approves them. |
| Disruption planner | Describe a changed capacity or request state and compare bounded repairs. | Freshness bonds, preserved commitments, hard-constraint visibility, and tradeoffs. | Selects nothing operationally unless separately authorized. |
| GAUGE-owned rail adapter | Translate rail paths, resources, headways, connections, possessions, and time semantics. | A neutral representation that does not erase the end-to-end train path. | GAUGE and the applicable rail authority retain standards, policy, capacity, and allocation meaning. |
| TARMAC-owned aviation adapter | Translate movement requests, declared capacity, and airport-resource semantics. | A neutral representation that does not treat a request or candidate as an approved slot. | TARMAC and the applicable coordinator retain policy, priority, capacity, and allocation meaning. |
| Authorized operator, coordinator, or authority reviewer | Judge whether an analytical result may inform the domain process. | Clear candidate labeling, revision identity, degraded-status visibility, and handoff record. | Approval, rejection, publication, allocation, and operational action remain outside SWITCHYARD. |
| SWITCHYARD maintainer | Maintain deterministic, reviewable target behavior. | Stable conceptual states and explicit later-stage questions. | Cannot invent consumer policy or operational authority. |
| Source or fixture custodian | Control cited, licensed, restricted, and synthetic inputs. | Provenance and redistribution posture carried with scenario material. | Source rights and usage constraints remain controlling. |

## Conceptual Inputs

An evaluation begins from one immutable conceptual scenario bundle. Exact
schemas and encodings defer to Interfaces.

| Input group | Conceptual contents | Owner |
|---|---|---|
| Request revision | Requested paths or jobs, admissible time windows, precedence, and request identity. | Consumer adapter |
| Resource/capacity revision | Resources, availability, capacity profiles, closures, and declared limitations. | Consumer adapter or authorized capacity source |
| Rule revision | Hard constraints, separations, connections, and explicitly labeled soft preferences. | Consumer adapter |
| Objective revision | Declared comparison criteria and priority order without hidden policy. | Consumer adapter; later Requirements/Design control semantics |
| Service-profile revision | Applicable peak, midday, evening, overnight, weekday, weekend, seasonal, and exceptional periods plus cross-profile comparison basis. | Service policy owner and consumer adapter |
| Accessibility revision | Applicable purposes, destinations, populations, access/egress conditions, waits, transfers, reliability posture, and declared measures or thresholds. | Service policy owner and consumer adapter |
| Network-policy revision | Eligible direct, point-to-point, hub-and-spoke, pulsed/timed-hub, grid, trunk-feeder, or flexible-feeder forms and applicable connection semantics. | Service policy owner and consumer adapter |
| Service-value revision | Separately declared ridership/productivity, coverage, equity, access, network contribution, cost, and protected-obligation dimensions, priorities, and comparison rules. | Service policy owner and authorized consumer process |
| Resilience revision | Named disruptions, nominal reference, protected slack or alternatives, degradation measures, recovery measures, and comparison horizon. | Disruption planner, service policy owner, and consumer adapter |
| Disruption revision | Changed request, resource, capacity, or operating assumption relative to a named baseline. | Disruption planner and consumer adapter |
| Evaluation configuration | Search limits, determinism posture, and implementation configuration once defined. | SWITCHYARD |
| Provenance envelope | Source pointer or synthetic marker, citation, rights posture, and permitted handling. | Source or fixture custodian |

Every result binds to the exact revisions above. A relevant change makes the
result stale and requires reevaluation; it must not be silently compared with a
result from a different basis.

## Outcome Taxonomy

The workflow never compresses all negative results into “no schedule.” Target
requirements will make these concepts testable.

| Outcome | Meaning | Permitted handoff |
|---|---|---|
| `feasible candidate` | The evaluated bundle satisfies its declared hard constraints under the recorded evaluation posture; feasibility alone does not establish service success, preference, resilience, or approval. | Candidate may be compared and reviewed; no allocation, policy, safety, or quality claim follows without its separately declared evidence. |
| `infeasible` | Infeasibility was established for the exact bundle and declared model scope. | Conflicts and assumptions return to the analyst for revision or rejection. |
| `invalid input/model` | The bundle is incomplete, contradictory, unsupported, or fails validation. | Correct the adapter input; do not interpret as infeasibility. |
| `incomplete evaluation` | Search or resource limits ended without establishing feasibility or infeasibility. | Review limits or method; do not claim infeasibility. |
| `internal failure` | SWITCHYARD could not complete a trustworthy evaluation. | Preserve diagnostics and stop; no candidate is handed off. |
| `no admissible repair` | No repair within the declared bounds was established while preserving hard constraints. | Escalate or revise bounds through the authorized process; never fabricate an improvement. |
| `stale result` | One or more bonded input or configuration revisions no longer match the current scenario. | Reevaluate before comparison, review, or use. |

## Common Workflow

1. The analyst chooses a named baseline and intended decision question.
2. The service policy owner declares which time profiles, access outcomes,
   network forms, service-value dimensions, obligations, and resilience posture
   apply; non-applicable dimensions are explicit rather than silently zeroed.
3. A consumer-owned adapter assembles the revisioned scenario and provenance
   envelope without converting policy into undocumented weights.
4. SWITCHYARD validates the neutral bundle. Rejected input stops before
   feasibility interpretation.
5. SWITCHYARD evaluates the accepted bundle and records its outcome posture,
   revision bonds, assumptions, configuration identity, and diagnostics.
6. The adapter renders neutral conflicts, candidates, and applicable service
   tradeoffs in consumer-owned domain language while preserving neutral evidence.
7. An analyst compares only results with an explicit common basis or an explicit
   statement of changed revisions; feasibility and every declared service-value
   dimension remain distinguishable.
8. An authorized reviewer accepts, rejects, or requests revision outside
   SWITCHYARD. No product output performs operational action.

## Scenarios

### CO-SCN-001: Cyclic Rail Timetable Feasibility

**Actor:** Rail capacity analyst using a GAUGE-owned adapter.

**Trigger:** A recurring service plan or revised train-path request must be
checked against a declared infrastructure and timetable baseline.

**Inputs:** End-to-end train-path requests; blocks, junctions, platforms, and
turnbacks; resource availability; headway and separation rules; protected
connections; possessions; civil-time interpretation; objective posture; exact
revisions and provenance.

**Normal path:** GAUGE translates rail semantics into the neutral scenario while
retaining path continuity and rail identifiers. SWITCHYARD validates the bundle,
evaluates feasibility, and returns a candidate or inspectable conflict result.
GAUGE renders the result for rail review without changing its status or revision
bonds.

**Failure or degraded path:** Invalid infrastructure references, contradictory
time rules, unsupported adapter semantics, incomplete evaluation, or internal
failure remain distinct from proven infeasibility. Broken protected connections
and possession conflicts remain visible rather than being silently relaxed.

**Outputs:** Outcome status, exact revision basis, assumptions, resource/time
conflicts, candidate path timing when established, and objective posture.

**Handoff:** An infrastructure manager or other authorized rail process decides
whether to reject, revise, coordinate, or allocate. SWITCHYARD never grants a
train path or asserts signalling or safety validity.

**Future validation evidence:** `VAL-SCN-001`; GAUGE-owned synthetic or
rights-cleared fixture and authorized rail review.

### CO-SCN-002: Seasonal Airport Capacity Evaluation

**Actor:** Airport or airline capacity analyst using a TARMAC-owned adapter.

**Trigger:** Seasonal movement requests must be tested against a specific
declared-capacity revision before coordination decisions.

**Inputs:** Movement requests and time windows; runway, terminal, gate, or other
declared resource capacity; separation constraints supplied by the adapter;
coordination context; objective posture; exact revisions and provenance.

**Normal path:** TARMAC distinguishes requests, capacity declarations, policy,
and authority before producing the neutral bundle. SWITCHYARD evaluates the
declared constraints and returns analytical status, conflicts, or candidates.
TARMAC restores aviation terminology for coordinator review.

**Failure or degraded path:** Missing capacity declarations, incompatible time
semantics, contradictory requests, incomplete evaluation, and internal failure
are not reported as slot denial or infeasibility. Historic rights, new-entry,
fairness, regulatory priorities, and message rules are never inferred by the
neutral engine.

**Outputs:** Analytical outcome, revision bonds, declared-capacity conflicts,
candidate movement timing when established, assumptions, and objective posture.

**Handoff:** The authorized coordinator and applicable process make every slot
allocation, prioritization, communication, and approval decision. A movement
request or SWITCHYARD candidate is never labeled an allocated airport slot.

**Future validation evidence:** `VAL-SCN-002`; TARMAC-owned synthetic or
rights-cleared fixture and coordinator-role review.

### CO-SCN-003: Capacity-Reduction Repair

**Actor:** Disruption planner with the applicable consumer adapter.

**Trigger:** A closure, capacity reduction, request change, or invalidated
assumption makes a previously evaluated baseline unusable.

**Inputs:** Exact accepted baseline; changed disruption revision; currently
declared commitments; immutable hard constraints; allowed shift, reroute,
reassignment, or cancellation bounds; comparison objectives; provenance.

**Normal path:** The planner identifies what changed and which commitments are
declared fixed, reopenable, or outside scope. SWITCHYARD rejects a mismatched
baseline, reevaluates the changed bundle, and returns zero or more bounded repair
candidates. Each candidate shows changed commitments, relaxations, conflicts,
tradeoffs, and exact revision bonds.

**Failure or degraded path:** A stale baseline, invalid disruption, incomplete
evaluation, internal failure, or absence of an admissible repair is returned
explicitly. Hard constraints are never relaxed implicitly, and cancellation is
not treated as cost-free or automatically authorized.

**Outputs:** Outcome status; stale-basis diagnostics when applicable; bounded
candidate set or valid null result; change set relative to baseline; assumptions;
tradeoffs; and authority handoff.

**Handoff:** The authorized operator decides whether to accept, reject, revise,
or escalate. Any later input change invalidates the candidate until reevaluated.

**Future validation evidence:** `VAL-SCN-003`; synthetic capacity-loss fixture,
replay comparison, and operator-role review.

### CO-SCN-004: Job-Shop Neutrality Control

**Actor:** SWITCHYARD maintainer or validation analyst.

**Trigger:** The shared model must demonstrate that its concepts are not merely
rail or aviation vocabulary in disguise.

**Inputs:** Synthetic jobs, operations, precedence, exclusive resources, time
windows, and a declared objective posture.

**Normal path:** The analyst evaluates the synthetic problem using only neutral
concepts and inspects status, conflicts, and deterministic replay identity.

**Failure or degraded path:** A need for train, airport, allocation-policy, or
consumer-specific concepts is recorded as a shared-boundary failure rather than
patched into the core.

**Outputs:** Outcome status, neutral conflict/candidate representation, revision
bonds, and a boundary finding.

**Handoff:** Maintainers decide whether the shared abstraction survives; this
scenario authorizes no transport capability.

**Future validation evidence:** `VAL-SCN-004`; fully synthetic fixture with an
explicit permissive custody record.

### CO-SCN-005: Invalid, Infeasible, and Incomplete Outcomes

**Actor:** Analyst or maintainer evaluating negative paths.

**Trigger:** A scenario is malformed, contradictory, deliberately infeasible,
resource-bounded, or affected by an internal failure.

**Inputs:** Controlled negative fixtures, exact evaluation configuration, and
expected outcome class without an expected fabricated schedule.

**Normal path:** SWITCHYARD rejects invalid input before solving, establishes
infeasibility only when justified, records incomplete evaluation when limits
prevent a conclusion, and reports internal failure separately.

**Failure or degraded path:** Any conflation of these states, loss of diagnostic
provenance, or positive candidate returned merely to satisfy a caller is a
blocking product defect.

**Outputs:** One explicit outcome class, revision bonds, diagnostics safe for
the intended audience, and no misleading candidate.

**Handoff:** The analyst corrects input, revises the question, changes a later
approved evaluation limit, or reports a defect according to the outcome.

**Future validation evidence:** `VAL-SCN-005`; controlled fixtures for every
outcome class.

### CO-SCN-006: Replay and Comparison

**Actor:** Analyst, reviewer, or maintainer.

**Trigger:** A prior result must be reproduced or compared with a new request,
capacity, policy, disruption, or configuration revision.

**Inputs:** Prior result identity and provenance; all bonded revisions; current
scenario revisions; declared comparison question.

**Normal path:** Identical accepted inputs and configuration are replayed under
the later-defined reproducibility posture. Changed inputs are compared only
after the change set and comparison basis are made explicit.

**Failure or degraded path:** Missing provenance, unavailable configuration,
incompatible versions, or nondeterministic divergence produces a
non-reproducible or invalid comparison result rather than silent equivalence.

**Outputs:** Replay identity, identical/changed/non-reproducible classification,
change set, assumptions, and linked result identities.

**Handoff:** Reviewers decide whether evidence is comparable. No replay converts
an analytical candidate into an approved operating plan.

**Future validation evidence:** `NEED-005`; replay fixtures and later
Verification/Validation records.

### CO-SCN-007: Time-profile and Network-form Comparison

**Actor:** Service policy owner and schedule analyst using the applicable
consumer adapter.

**Trigger:** An operator needs to compare eligible service patterns across
different periods without treating rush-hour capacity as the all-day objective.

**Inputs:** Named service baseline; applicable weekday peak, midday, evening,
overnight, weekend, seasonal, or exceptional profiles; declared purposes,
destinations, populations, and access/egress conditions; waits, transfers,
connection and reliability posture; eligible direct, point-to-point, timed-hub,
grid, trunk-feeder, and flexible-feeder alternatives; separately declared
ridership/productivity, coverage, equity, access, network contribution, cost,
and protected obligations; exact revisions and provenance.

**Normal path:** The adapter declares applicability and policy ownership before
assembling comparable neutral bundles. SWITCHYARD evaluates hard feasibility
and retains each declared service dimension separately. Results show the common
basis, topology and timing changes, access and transfer consequences, protected
obligations, and tradeoffs. No topology or time profile is preferred by default.

**Failure or degraded path:** Missing profile coverage, incomparable access
definitions, unsupported topology semantics, hidden scalarization, erased
transfer cost, implicit obligation relaxation, incomplete evaluation, or stale
policy revisions prevent a trustworthy comparison and retain their truthful
status.

**Outputs:** Per-profile outcomes; exact common and changed revisions; feasible
candidate sets or valid negative outcomes; declared access, transfer,
reliability, coverage, equity, network, cost, and obligation posture; assumptions
and authority handoff.

**Handoff:** The authorized operator or policy process decides which tradeoffs
are acceptable and whether to revise service goals or candidates. SWITCHYARD
does not set minimum service, equity policy, route retention, or topology.

**Future validation evidence:** `VAL-SCN-006`; synthetic regional portfolio,
consumer-owned policy declarations, custody review, and operator-role review.

### CO-SCN-008: Nominal and Disrupted Resilience Comparison

**Actor:** Disruption planner, service policy owner, and authorized operator.

**Trigger:** Feasible nominal candidates reserve different slack or alternatives,
or a missed connection, outage, or capacity reduction tests their degradation
and recovery posture.

**Inputs:** Exact nominal candidate basis; named disruption revision; commitments
and protected obligations; declared robustness, degradation, recovery, and
comparison-horizon measures; protected slack or alternative capacity; permitted
repair bounds; time-profile and service-value revisions; provenance.

**Normal path:** SWITCHYARD verifies the nominal bond, evaluates each candidate
under the named disruption, and returns separately labeled nominal performance,
degradation, recovery, changed commitments, and remaining service tradeoffs.
Reserved capacity or alternatives remain visible rather than being counted only
as nominal inefficiency.

**Failure or degraded path:** Stale nominal candidates, incomparable resilience
definitions, unsupported disruptions, exhausted evaluation, internal failure,
or no admissible repair remain distinct. Nominal utilization is never relabeled
as resilience, and degraded feasibility is never relabeled safe or acceptable.

**Outputs:** Nominal and disrupted outcome linkage; degradation and recovery
posture; utilized and reserved capacity declarations; changed commitments;
remaining access, coverage, obligation, and cost tradeoffs; exact revisions and
authority handoff.

**Handoff:** The authorized operator accepts, rejects, revises, or escalates the
service and recovery posture outside SWITCHYARD.

**Future validation evidence:** `VAL-SCN-007`; controlled missed-connection,
resource-outage, and capacity-loss variants with operator-role review.

## Authority Handoffs

| From | To | Required handoff content | Prohibited implication |
|---|---|---|---|
| Consumer adapter | SWITCHYARD | Accepted neutral bundle, exact revisions, provenance, applicability declarations, and declared policy/objective boundary. | Adapter validation proves operational correctness or supplied policy is universally appropriate. |
| SWITCHYARD | Consumer adapter | Outcome taxonomy, revision bonds, assumptions, diagnostics, conflicts or candidates, and evaluation posture. | Candidate equals allocation, approval, safety, or compliance. |
| Consumer adapter | Authorized reviewer | Domain rendering plus unchanged analytical status and provenance. | Rendering may upgrade analytical confidence or hide degraded status. |
| Authorized reviewer | Domain process | Separately recorded accept, reject, revise, or escalate decision. | SWITCHYARD made or executed the decision. |

## Operational Assumptions

- GAUGE and TARMAC own the first rail and aviation adapter semantics.
- Capacity, policy, safety rules, civil time, and authority are supplied and
  validated by the applicable consumer process; SWITCHYARD does not discover
  or certify them.
- Scenario material is synthetic, licensed, or pointer-referenced according to
  an explicit custody posture.
- The first product posture is local and analytical, not continuously connected
  to operational control systems.
- Evaluation limits and reproducibility semantics are important but remain
  design decisions; this CONOPS defines only the user-visible distinctions they
  must preserve.
- Demand, travel-time, and access profiles are versioned consumer inputs in this
  concept, not SWITCHYARD forecasts.
- Service-success dimensions apply only when declared by the consumer; their
  absence cannot be disguised as a zero value in a comparison that claims to
  cover them.

## Open Questions and Required Destination

| ID | Question | Destination |
|---|---|---|
| OQ-001 | Which outcome fields and conflict explanations are mandatory and testable? | Requirements |
| OQ-002 | Which rail connection, possession, recurrence, and civil-time cases form the minimum adopter contract? | Requirements, then GAUGE validation |
| OQ-003 | Which aviation capacity, request, message, and coordination concepts cross the adapter boundary? | Requirements and Interfaces, then TARMAC validation |
| OQ-004 | How are hard constraints, preferences, lexicographic priorities, and bounded relaxations represented? | Requirements and Design |
| OQ-005 | What constitutes an immutable revision identity and a comparable replay? | Requirements, Interfaces, and Design |
| OQ-006 | Which search limits and statuses are solver-independent public behavior? | Requirements and Design |
| OQ-007 | What diagnostics may contain restricted source material or sensitive operational detail? | Requirements, Interfaces, and Source Plan |
| OQ-008 | What time, numeric, ordering, resource-use, and error invariants constrain Rust implementation? | Design and Code Rigor |
| OQ-009 | What makes temporal profiles complete, comparable, and stale, including calendar, civil-time, seasonal, and exceptional cases? | Requirements, Interfaces, and Design |
| OQ-010 | Which access, wait, transfer, reliability, first/last-mile, population, and destination semantics must the neutral boundary preserve? | Requirements and Interfaces, then consumer validation |
| OQ-011 | How are eligible topology families and connection consequences declared without embedding transit-only vocabulary in the neutral core? | Requirements and Interfaces, then GAUGE and neutrality-control validation |
| OQ-012 | Which resilience, degradation, protected-slack, alternative-capacity, recovery, and comparison-horizon concepts are mandatory? | Requirements and Design, then Validation |
| OQ-013 | How are route-value dimensions, protected obligations, dominance, and policy priorities compared without hidden scalarization? | Requirements and Design |
| OQ-014 | What authorization and redaction rules govern population, activity, origin/destination, and accessibility diagnostics? | Requirements, Interfaces, and Source Plan |

## Role Review Notes

The full standard-depth review is recorded in
`signals/roles/check/switchyard-service-success-conops-amendment-roles-check-2026-08-20.md`.

| Role | Highest finding | Disposition |
|---|---|---|
| Scheduling Researcher | Feasibility could be conflated with preferred or successful service through hidden scalarization. | resolved in Outcome Taxonomy, Common Workflow, and `CO-SCN-007`. |
| Rail Capacity Planner | Timed hubs and direct alternatives need explicit connections, transfers, end-to-end consequences, and profile applicability. | resolved at CONOPS level in conceptual inputs and `CO-SCN-007`; exact semantics defer to `OQ-009` through `OQ-011`. |
| Aviation Slot Coordinator | Passenger-service concepts could become mandatory aviation behavior or implied coordination policy. | resolved through explicit applicability and policy ownership; TARMAC remains authoritative. |
| Disruption Operations Lead | Nominal utilization could hide lost recovery capacity and changed service profiles could stale repairs. | resolved in resilience revisions and `CO-SCN-008`; exact measures defer to `OQ-012`. |
| Safety and Authority Guardian | “Successful” or “resilient” candidates could imply operational acceptability. | resolved in outcome and handoff language for both new scenarios. |
| Rust Systems Engineer | The workflows could imply schemas, graph types, algorithms, or objective representation. | resolved by conceptual-only inputs and `OQ-009` through `OQ-013` deferrals. |
| Scope Keeper | Time/access analysis could drift into forecasting, trip planning, or universal service policy. | resolved in Operating Boundary, assumptions, applicability, and scenario handoffs. |
| Source Custody Auditor | Accessibility and population diagnostics introduce sensitive-data exposure. | resolved conceptually in provenance inputs and `OQ-014`; exact controls defer to Requirements/Interfaces. |

Fixed-point decision: `pass_with_risk` for amended CONOPS scope. The
standard-depth eight-role review raised no P1 blockers. Eight P2 findings were
amended in this artifact; none remains open. Sixteen P3 findings are resolved
here or deferred to Requirements, Interfaces, Design, Source Plan, or
Validation. The Requirements amendment is next and remains unopened in this
pulse.

## Forward Trace

- Parent needs: `NEED-001` through `NEED-013`.
- Parent constraints: `CON-001` through `CON-016`.
- Scenario parents: `VAL-SCN-001` through `VAL-SCN-007`.
- Next stage: derive testable `REQ-*` statements from actors, conceptual
  inputs, outcome states, `CO-SCN-*` workflows, authority handoffs, and open
  questions without selecting a solver or implementation.
