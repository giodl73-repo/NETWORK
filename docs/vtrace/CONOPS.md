# Concept of Operations

## Scope

Repo: SWITCHYARD

Stage scope: define how analysts, domain adapters, and authorized reviewers use
the planned system to examine schedule feasibility and bounded repairs. This is
an operating concept for target behavior, not a claim of implemented behavior.
Requirements, schemas, algorithms, solver choice, public interfaces, crate
layout, performance limits, and operational integrations remain unopened.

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
| Schedule or capacity analyst | Assemble and compare proposed scenarios. | Explicit input acceptance, outcome status, conflicts, assumptions, and comparison basis. | May analyze; has no authority merely by using the system. |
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
| `feasible candidate` | The evaluated bundle satisfies its declared hard constraints under the recorded evaluation posture. | Candidate may be reviewed; no allocation or safety claim follows. |
| `infeasible` | Infeasibility was established for the exact bundle and declared model scope. | Conflicts and assumptions return to the analyst for revision or rejection. |
| `invalid input/model` | The bundle is incomplete, contradictory, unsupported, or fails validation. | Correct the adapter input; do not interpret as infeasibility. |
| `incomplete evaluation` | Search or resource limits ended without establishing feasibility or infeasibility. | Review limits or method; do not claim infeasibility. |
| `internal failure` | SWITCHYARD could not complete a trustworthy evaluation. | Preserve diagnostics and stop; no candidate is handed off. |
| `no admissible repair` | No repair within the declared bounds was established while preserving hard constraints. | Escalate or revise bounds through the authorized process; never fabricate an improvement. |
| `stale result` | One or more bonded input or configuration revisions no longer match the current scenario. | Reevaluate before comparison, review, or use. |

## Common Workflow

1. The analyst chooses a named baseline and intended decision question.
2. A consumer-owned adapter assembles the revisioned scenario and provenance
   envelope without converting policy into undocumented weights.
3. SWITCHYARD validates the neutral bundle. Rejected input stops before
   feasibility interpretation.
4. SWITCHYARD evaluates the accepted bundle and records its outcome posture,
   revision bonds, assumptions, configuration identity, and diagnostics.
5. The adapter renders neutral conflicts or candidates in consumer-owned domain
   language while preserving the neutral evidence.
6. An analyst compares only results with an explicit common basis or an explicit
   statement of changed revisions.
7. An authorized reviewer accepts, rejects, or requests revision outside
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

## Authority Handoffs

| From | To | Required handoff content | Prohibited implication |
|---|---|---|---|
| Consumer adapter | SWITCHYARD | Accepted neutral bundle, exact revisions, provenance, and declared policy/objective boundary. | Adapter validation proves operational correctness. |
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

## Role Review Notes

The full standard-depth review is recorded in
`signals/roles/check/switchyard-conops-roles-check-2026-08-20.md`.

| Role | Highest finding | Disposition |
|---|---|---|
| Scheduling Researcher | Outcome states could conflate failed search with infeasibility. | resolved in Outcome Taxonomy and `CO-SCN-005`. |
| Rail Capacity Planner | Rail workflow must preserve end-to-end paths, connections, possessions, civil time, and authority. | resolved in actor boundary and `CO-SCN-001`; exact contract defers to `OQ-002`. |
| Aviation Slot Coordinator | Requests and candidates could be mistaken for allocated slots. | resolved in `CO-SCN-002` and Authority Handoffs. |
| Disruption Operations Lead | Repairs need an explicit baseline, commitment posture, and staleness rule. | resolved in Conceptual Inputs and `CO-SCN-003`. |
| Safety and Authority Guardian | Analytical outputs need an unmistakable human/institutional handoff. | resolved in Operating Boundary and Authority Handoffs. |
| Rust Systems Engineer | CONOPS must demand replay and explicit failures without selecting implementation. | resolved in `CO-SCN-005`, `CO-SCN-006`, and `OQ-008`. |
| Scope Keeper | Workflow detail could drift into schemas, solvers, or operational integration. | resolved by stage scope, boundaries, and explicit deferrals. |
| Source Custody Auditor | Fixtures and diagnostics require provenance and rights posture. | resolved conceptually in inputs and assumptions; field-level rules defer to `OQ-007`. |

Fixed-point decision: `pass_with_risk` for CONOPS scope. The standard-depth
eight-role review raised no P1 blockers. Eight P2 findings were amended in this
artifact; none remains open. Sixteen P3 findings are either resolved here or
deferred to a named later VTRACE stage. Requirements remains unopened.

## Forward Trace

- Parent needs: `NEED-001` through `NEED-008`.
- Parent constraints: `CON-001` through `CON-010`.
- Scenario parents: `VAL-SCN-001` through `VAL-SCN-005`.
- Next stage: derive testable `REQ-*` statements from actors, conceptual
  inputs, outcome states, `CO-SCN-*` workflows, authority handoffs, and open
  questions without selecting a solver or implementation.
