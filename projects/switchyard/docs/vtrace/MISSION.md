# Mission

## Scope

Repo: SWITCHYARD

VTRACE adoption scope: establish and amend the greenfield mission baseline
before architecture, interfaces, design, code rigor, solver selection, package
creation, or implementation. The 2026-08-20 service-success amendment adds
evidence-backed product intent before CONOPS and Requirements are amended in
their own later pulses. SWITCHYARD is currently governance-only; every
capability below is intent, not implemented behavior.

## Mission Need

| ID | Need | Success signal | Status |
|---|---|---|---|
| NEED-001 | Represent requested work as paths through capacity-limited resources over explicit time windows. | Independent rail, aviation, and job-shop scenarios can express their requests without embedding one domain's policy in the neutral model. | accepted |
| NEED-002 | Determine feasibility and expose the constraints and resource/time conflicts responsible for an infeasible plan. | A reviewer can distinguish a feasible result, an infeasible result, an input/model failure, and an incomplete search without reading solver internals. | accepted |
| NEED-003 | Produce bounded repair alternatives after a request or capacity change while preserving declared hard constraints. | Each alternative identifies its exact input revision, changed commitments, relaxed preferences, objective tradeoffs, and the authority handoff required before use. | accepted |
| NEED-004 | Keep hard constraints, policy priorities, optimization objectives, and approval authority separate and inspectable. | Domain adapters can express their rules without hidden objective weights becoming policy or approval. | accepted |
| NEED-005 | Make inputs, assumptions, configuration, outcomes, and repair comparisons deterministically replayable. | A maintainer can rerun a versioned scenario and distinguish identical, changed, and non-reproducible outcomes. | accepted |
| NEED-006 | Treat null, infeasible, dominated, and no-safe-repair outcomes as valid results. | The system never fabricates a schedule or improvement merely to return a positive answer. | accepted |
| NEED-007 | Prove a genuinely shared boundary through independent GAUGE rail and TARMAC aviation adoption paths. | Both consumers validate their semantics through owned adapters; otherwise the shared repo is reconsidered. | accepted |
| NEED-008 | Preserve source, standards, fixture, and generated-artifact provenance without redistributing material beyond its rights posture. | Every nontrivial scenario input can identify its source or synthetic status and applicable custody rule. | accepted |
| NEED-009 | Evaluate service across operator-declared temporal profiles, including applicable peak, midday, evening, overnight, weekday, weekend, seasonal, or exceptional periods. | A reviewer can compare the same service policy across declared profiles without a peak-period objective silently standing in for all periods. | accepted |
| NEED-010 | Preserve operator-declared end-to-end accessibility outcomes, including applicable purposes, destinations, populations, access/egress conditions, waits, transfers, and reliability. | A high-throughput candidate cannot appear equivalent to one that provides materially better declared access without the difference being visible. | accepted |
| NEED-011 | Compare operator-permitted network forms and service patterns without selecting a universal topology. | Direct, hub-and-spoke, pulsed/timed-hub, grid, trunk-feeder, point-to-point, and flexible-feeder candidates retain their transfer and connection consequences when applicable. | accepted |
| NEED-012 | Evaluate nominal service together with declared degradation and recovery posture. | Candidate comparisons expose robustness, protected slack or alternatives, degradation, and recovery tradeoffs under named disruptions. | accepted |
| NEED-013 | Keep ridership/productivity, coverage, equity, accessibility, network contribution, cost, and protected service obligations as separately inspectable operator-owned value dimensions when applicable. | A low-volume route or request is not silently removed solely because its coverage, connection, equity, or obligation value was absent from one scalar score. | accepted |

## Users

| User | Need | Success signal |
|---|---|---|
| Schedule or capacity analyst | Test a proposed plan and understand why it is feasible or infeasible. | The result exposes binding conflicts, assumptions, and objective posture rather than only a score. |
| Disruption planner | Compare bounded recovery choices after capacity or requests change. | Alternatives show changed commitments and tradeoffs and remain subject to operator approval. |
| GAUGE rail adapter maintainer | Express train-path, timetable, infrastructure, and connection semantics without losing rail ownership. | Rail rules remain in GAUGE-owned adapter artifacts and validation scenarios. |
| TARMAC aviation adapter maintainer | Express declared-capacity and airport-slot semantics without losing aviation ownership. | Aviation rules remain in TARMAC-owned adapter artifacts and validation scenarios. |
| Operator, coordinator, or authority reviewer | Know what SWITCHYARD did, did not prove, and requires human authorization. | Outputs clearly separate analytical candidates from approved operating decisions. |
| Service policy owner or network planner | Configure time profiles, access purposes, topology choices, protected obligations, and comparison priorities. | Candidate differences remain visible without SWITCHYARD turning supplied priorities into universal policy. |
| SWITCHYARD maintainer | Evolve a deterministic Rust system without coupling it to one solver or consumer. | Interfaces, invariants, dependencies, and validation commands are controlled before implementation. |
| Future contributor or coding agent | Resume work without inventing policy, evidence, or readiness. | The active VTRACE stage, open risks, and allowed changes are explicit. |

## Operating Context

SWITCHYARD is intended as local-first shared infrastructure used before or beside
human planning and approval workflows. A consumer provides versioned resources,
requests, time semantics, constraints, objectives, and disruptions through an
owned adapter. SWITCHYARD evaluates the neutral problem, returns inspectable
status and candidate artifacts, and hands every operational or policy decision
back to the authorized domain process.

The first proof compares cyclic rail planning with seasonal airport-capacity
planning and uses a small job-shop scenario as a cross-domain control. The
shared boundary survives only if the two transport adapters remain independent
and the neutral core does not absorb their standards or policy.

Service-success behavior is scenario-applicable rather than universally
passenger-specific. A consumer declares which time profiles, access outcomes,
service patterns, transfers, resilience measures, and value dimensions apply.
SWITCHYARD preserves and compares those declarations; the consumer or authorized
operator owns their meaning, weights, thresholds, protected obligations, and
decision authority.

## Constraints

| ID | Constraint | Rationale | Status |
|---|---|---|---|
| CON-001 | SWITCHYARD outputs are analytical candidates, not operational allocations, dispatch instructions, safety proof, regulatory compliance, or approval. | Preserves human and institutional authority. | accepted |
| CON-002 | Consumer adapters own domain standards, capacity declarations, policy priorities, civil-time interpretation, and authority semantics. | Prevents a generic engine from silently governing rail or aviation. | accepted |
| CON-003 | Hard constraints, soft preferences, objectives, relaxations, and uncertainty must remain distinguishable. | Prevents hidden policy and misleading optimality claims. | accepted |
| CON-004 | Status must distinguish feasible, infeasible, invalid input/model, incomplete search, and internal failure. | Prevents absence of a solution from being misreported as proof of infeasibility. | accepted |
| CON-005 | Repeated runs over the same accepted inputs and configuration must have a defined reproducibility posture. | Supports audit, regression testing, and trustworthy comparison. | accepted |
| CON-006 | Build correctness must not depend on TRACKER-relative paths. | Preserves child-repo independence and Cargo dependency policy. | accepted |
| CON-007 | RLINE adoption and solver dependencies remain unselected until architecture/design evidence identifies a stable need. | Avoids speculative shared APIs and premature solver lock-in. | accepted |
| CON-008 | No Rust code or Cargo package may begin before the VTRACE pre-code gate records `pass` or bounded `pass_with_risk`. | Makes pre-code planning enforceable. | accepted |
| CON-009 | Source and fixture use must record citation, license, synthetic status, and redistribution posture as applicable. | Preserves source custody. | accepted |
| CON-010 | Every result and repair candidate must bind to the exact request, resource/capacity, policy/configuration, and disruption revisions evaluated; any relevant change requires reevaluation. | Prevents a stale analytical candidate from being mistaken for a current plan. | accepted |
| CON-011 | Applicable time profiles and cross-profile comparison bases must remain explicit, configurable, and revision-bonded. | Prevents peak assumptions or stale service calendars from governing nighttime, weekend, seasonal, or exceptional service silently. | accepted |
| CON-012 | Access, transfer, reliability, resilience, coverage, equity, cost, network-value, and protected-obligation declarations must remain distinguishable from one another and from hard feasibility. | Prevents a convenient scalar objective from hiding policy sacrifice or changing an obligation into a preference. | accepted |
| CON-013 | Consumer adapters and authorized operators own service-purpose definitions, populations, thresholds, weights, obligations, topology eligibility, and acceptance decisions. | Preserves local policy, domain meaning, and institutional authority. | accepted |
| CON-014 | SWITCHYARD must not encode direct, hub, grid, trunk-feeder, point-to-point, or flexible service as the universally preferred network form. | Network form is context-dependent and creates different access, transfer, cost, and resilience consequences. | accepted |
| CON-015 | Nominal utilization or throughput must not be represented as resilience; declared degradation and recovery comparisons must expose the capacity or alternatives reserved for recovery. | Prevents an efficient-looking plan from concealing fragility. | accepted |
| CON-016 | Sensitive population, origin/destination, activity, and accessibility inputs must retain provenance, permitted-use, and disclosure posture through analysis and diagnostics. | Service-success analysis can introduce privacy, licensing, and redistribution risks beyond infrastructure fixtures. | accepted |

## Non-Goals

- reservations, ticketing, booking, pricing, or revenue management;
- live signalling, dispatch, air-traffic control, or automatic operational action;
- demand, weather, travel-time, or infrastructure-capacity forecasting;
- selecting universal minimum service, coverage, equity, accessibility,
  resilience, or route-retention policy for an operator or public authority;
- treating one time profile, topology, ridership measure, utilization measure,
  or scalar objective as a universal definition of successful service;
- turn-by-turn routing, map navigation, or replacement of ROUTE;
- generic workflow, project, calendar, or AI-agent orchestration;
- encoding IATA, RailNetEurope, national, local, operator, or commercial policy
  as universal core behavior;
- promising global optimality, real-time performance, safety, fairness, or
  delivery-time certainty before evidence supports the scoped claim.

## First Validation Scenarios

| ID | Scenario | Mission question |
|---|---|---|
| VAL-SCN-001 | Cyclic rail timetable over blocks, junctions, platforms, turnbacks, separation, and protected connections. | Can a GAUGE-owned adapter express rail constraints and inspect conflicts without granting SWITCHYARD allocation authority? |
| VAL-SCN-002 | Seasonal airport movement requests evaluated against declared runway, terminal, and gate capacity. | Can a TARMAC-owned adapter keep slot policy and coordinator authority outside the neutral core? |
| VAL-SCN-003 | Temporary capacity reduction with bounded shift, reroute, reassignment, or cancellation alternatives. | Can SWITCHYARD preserve hard constraints, expose changed commitments, and return authority to an operator? |
| VAL-SCN-004 | Small job-shop problem with precedence and exclusive resources. | Does the neutral model work without transport vocabulary or policy? |
| VAL-SCN-005 | Invalid, contradictory, and deliberately infeasible inputs. | Does status distinguish model/input failure, infeasibility, and incomplete search? |
| VAL-SCN-006 | Synthetic regional passenger-service portfolio comparing direct, point-to-point, timed-hub, trunk-feeder, and flexible-feeder alternatives across weekday peak, midday, evening, overnight, and weekend profiles. | Can SWITCHYARD preserve declared access purposes, waits, transfers, first/last-mile conditions, coverage obligations, and policy ownership while showing topology tradeoffs? |
| VAL-SCN-007 | The same portfolio under a missed connection, resource outage, and temporary capacity loss, with candidates that reserve different amounts of slack or alternative capacity. | Can nominal performance and recovery posture be compared without treating utilization as resilience or granting operational authority? |

## Success Criteria

| Criterion | Validation method | Evidence pointer |
|---|---|---|
| Mission provides stable parents for later requirements. | Requirements-stage inspection maps every accepted `REQ-*` to one or more `NEED-*` or `CON-*`. | future `TRACE.md` |
| Shared ownership boundary is explicit. | GAUGE, TARMAC, RLINE, safety/authority, and scope role review of this file. | Role Review Notes below |
| First validation scenarios cover intended use and negative paths. | Validation-stage inspection maps accepted requirements to `VAL-SCN-*` rows or explicit deferrals. | future `VALIDATION.md` |
| Mission makes no implementation claim. | Confirm no Cargo manifest, source tree, solver decision, benchmark, or implemented-status claim exists. | Pulse 01 validation record |

## Role Review Notes

| Role lens | Finding | Disposition |
|---|---|---|
| Scheduling Researcher | Service success could collapse into one weighted score and silently trade away obligations. | resolved; `NEED-013`, `CON-012`, and `CON-013` keep dimensions, hard feasibility, and policy ownership separate. |
| Rail Capacity Planner | Timed hubs are useful only if connection protection, transfer burden, end-to-end paths, and alternative network forms stay visible. | resolved at Mission intent by `NEED-010`, `NEED-011`, `CON-014`, and `VAL-SCN-006`; exact rail semantics defer to CONOPS/Requirements and GAUGE. |
| Aviation Slot Coordinator | Passenger-transit vocabulary must not become mandatory neutral behavior or airport allocation policy. | resolved; Operating Context makes service-success concepts scenario-applicable, while `CON-013` preserves coordinator and adapter ownership. |
| Disruption Operations Lead | High nominal utilization could be mislabeled resilient even when it removes recovery options. | resolved; `NEED-012`, `CON-015`, and `VAL-SCN-007` require distinct degradation and recovery posture. |
| Safety and Authority Guardian | Protected service or resilience language could imply legal compliance, safety, or authorization. | resolved; `CON-001`, `CON-013`, and the analytical handoff continue to reserve those decisions to authorized processes. |
| Rust Systems Engineer | Temporal profiles, accessibility, topology, and multiobjective comparisons could prematurely imply schemas, algorithms, numeric types, or solver features. | resolved at Mission scope; the amendment states intent only and retains `CON-007` and `CON-008`. Representation and algorithms remain later-stage decisions. |
| Scope Keeper | Accessibility could expand into forecasting, trip planning, or universal public-transport policy. | resolved; Non-Goals exclude forecasting, navigation, and universal service policy, while `CON-013` assigns definitions and thresholds to consumers. |
| Source Custody Auditor | Population and activity data add privacy and permitted-use risks beyond infrastructure sources. | resolved at Mission intent by `CON-016`; exact authorization, redaction, and fixture custody defer to Requirements and Interfaces. |

Fixed-point decision: `pass_with_risk` for the amended Mission scope. The
standard-depth eight-role review recorded no P1 blocker, eight P2 findings fixed
in this artifact, and sixteen P3 notes resolved or assigned to CONOPS,
Requirements, Interfaces, Design, or Validation. No unresolved critical or
major Mission finding remains. The amendment selects no topology, policy,
algorithm, schema, solver, performance threshold, or implementation behavior.

## Source Links

- IATA, [Worldwide Airport Slot Guidelines](https://www.iata.org/en/programs/ops-infra/slots/slot-guidelines/)
- IATA, [PLAN Standards](https://www.iata.org/en/about/corporate-structure/passenger-standards-conference/plan/)
- RailNetEurope, [Network Statement Common Structure and Implementation Guide](https://rne.eu/wp-content/uploads/2024-05-16_NS_CS_TT_2026.pdf)
- Google OR-Tools, [The Job Shop Problem](https://developers.google.com/optimization/scheduling/job_shop)
- `signals/discover/literature/service-success-and-network-form-literature-2026-08-20.md`
- `README.md`
- `PRODUCT_PLAN.md`
- `.roles/ROLE.md`
