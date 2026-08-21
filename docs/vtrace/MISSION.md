# Mission

## Scope

Repo: SWITCHYARD

VTRACE adoption scope: establish the greenfield mission baseline before CONOPS,
requirements, specifications, architecture, interfaces, design, code rigor,
solver selection, package creation, or implementation. SWITCHYARD is currently
governance-only; every capability below is intent, not implemented behavior.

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

## Users

| User | Need | Success signal |
|---|---|---|
| Schedule or capacity analyst | Test a proposed plan and understand why it is feasible or infeasible. | The result exposes binding conflicts, assumptions, and objective posture rather than only a score. |
| Disruption planner | Compare bounded recovery choices after capacity or requests change. | Alternatives show changed commitments and tradeoffs and remain subject to operator approval. |
| GAUGE rail adapter maintainer | Express train-path, timetable, infrastructure, and connection semantics without losing rail ownership. | Rail rules remain in GAUGE-owned adapter artifacts and validation scenarios. |
| TARMAC aviation adapter maintainer | Express declared-capacity and airport-slot semantics without losing aviation ownership. | Aviation rules remain in TARMAC-owned adapter artifacts and validation scenarios. |
| Operator, coordinator, or authority reviewer | Know what SWITCHYARD did, did not prove, and requires human authorization. | Outputs clearly separate analytical candidates from approved operating decisions. |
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

## Non-Goals

- reservations, ticketing, booking, pricing, or revenue management;
- live signalling, dispatch, air-traffic control, or automatic operational action;
- demand, weather, travel-time, or infrastructure-capacity forecasting;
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
| Scheduling Researcher | Feasibility must not be conflated with optimization success, and a failed or incomplete search must not prove infeasibility. | pass; `NEED-002`, `CON-003`, and `CON-004` distinguish status and objective posture. Exact search limits defer to Design. |
| Rail Capacity Planner | A train path is an end-to-end resource/time sequence, not a single generic slot; infrastructure-manager authority and rail policy must remain outside the core. | pass; `NEED-001`, `CON-001`, `CON-002`, and `VAL-SCN-001` preserve the boundary. Possessions, connections, and civil time defer to CONOPS/Requirements. |
| Aviation Slot Coordinator | Declared capacity, coordination policy, and coordinator authority must not become generic objective weights. | pass; `NEED-004`, `CON-001` through `CON-003`, and `VAL-SCN-002` preserve adapter ownership. Messages and capacity schema defer to CONOPS/Interfaces. |
| Disruption Operations Lead | **Major:** a repair candidate could become stale after request, capacity, policy, configuration, or disruption state changes. | resolved; `NEED-003` now exposes input revision and new `CON-010` requires exact revision bonds and reevaluation. |
| Safety and Authority Guardian | Analytical candidates must never read as signalling, ATC, dispatch, safety proof, compliance, or allocation approval. | pass; `CON-001`, Operating Context, and Non-Goals make the human/institutional handoff explicit. |
| Rust Systems Engineer | Mission should require reproducibility and explicit status without prematurely selecting solver, crates, dependencies, numeric representation, or concurrency. | pass; `NEED-005`, `CON-004` through `CON-008` set intent and defer implementation constraints to Design/Code Rigor. |
| Scope Keeper | Mission must not absorb booking, forecasting, route navigation, workflow orchestration, domain policy, or VTRACE mechanics as product features. | pass; Product boundary and Non-Goals remain explicit. |
| Source Custody Auditor | Standards and historical claims require primary citations, and fixture provenance/rights must be controlled before benchmark use. | pass_with_risk; `NEED-008` and `CON-009` establish custody intent. Source registry and fixture records defer to Requirements/Interfaces. |

Fixed-point decision: `pass_with_risk` for Mission scope. One major actionable
finding was resolved in this file. No unresolved critical or major Mission
finding remains. Evidence for algorithms, standards mappings, fixtures,
performance, and adopter validation is intentionally deferred to later named
stages and must not be inferred from this decision.

## Source Links

- IATA, [Worldwide Airport Slot Guidelines](https://www.iata.org/en/programs/ops-infra/slots/slot-guidelines/)
- IATA, [PLAN Standards](https://www.iata.org/en/about/corporate-structure/passenger-standards-conference/plan/)
- RailNetEurope, [Network Statement Common Structure and Implementation Guide](https://rne.eu/wp-content/uploads/2024-05-16_NS_CS_TT_2026.pdf)
- Google OR-Tools, [The Job Shop Problem](https://developers.google.com/optimization/scheduling/job_shop)
- `README.md`
- `PRODUCT_PLAN.md`
- `.roles/ROLE.md`
