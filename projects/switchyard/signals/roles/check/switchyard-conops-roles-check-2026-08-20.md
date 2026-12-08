---
skill: roles-check
topic: switchyard-conops
date: 2026-08-20
roles_used: 8
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# SWITCHYARD CONOPS Role Check

## Artifact Identification

- Artifact: `docs/vtrace/CONOPS.md`
- Type: concept of operations / adoption analysis
- Domain signals: scheduling, rail capacity, airport slots, disruption repair,
  authority, deterministic systems, scope control, and source custody
- Depth: standard

## Role Selection

All eight installed roles are relevant because CONOPS establishes the first
cross-domain workflows and handoffs:

| Role | Selection reason |
|---|---|
| Scheduling Researcher | Reviews feasibility, objective, repair, and outcome distinctions. |
| Rail Capacity Planner | Reviews the GAUGE rail workflow and allocation boundary. |
| Aviation Slot Coordinator | Reviews the TARMAC capacity workflow and coordinator boundary. |
| Disruption Operations Lead | Reviews baseline commitments, repair bounds, and staleness. |
| Safety and Authority Guardian | Reviews analytical versus operational handoffs. |
| Rust Systems Engineer | Reviews target determinism and failure posture without premature design. |
| Scope Keeper | Prevents CONOPS from selecting interfaces, algorithms, or adjacent products. |
| Source Custody Auditor | Reviews provenance and rights handling for inputs and fixtures. |

## Findings

### Scheduling Researcher

| # | Finding | Severity | Section | Recommendation | Disposition |
|---:|---|---|---|---|---|
| 1 | Failed or bounded search could be mistaken for established infeasibility. | P2 | Outcome Taxonomy | Define invalid, infeasible, incomplete, and internal-failure states separately. | fixed |
| 2 | Feasibility candidates could hide objective or relaxation posture. | P3 | Conceptual Inputs | Carry objective posture, hard constraints, and explicit relaxations into every result. | fixed |
| 3 | A null repair result must remain valid rather than forcing a candidate. | P3 | `CO-SCN-003` | Add a no-admissible-repair outcome and explicit escalation path. | fixed |

### Rail Capacity Planner

| # | Finding | Severity | Section | Recommendation | Disposition |
|---:|---|---|---|---|---|
| 4 | A generic resource sequence may erase end-to-end train-path continuity and authority. | P2 | `CO-SCN-001` | Preserve path continuity and hand allocation to the authorized rail process. | fixed |
| 5 | Protected connections and possessions could be silently relaxed. | P3 | `CO-SCN-001` | Keep them visible in normal and degraded paths and defer exact contract explicitly. | fixed; contract deferred to `OQ-002` |
| 6 | Civil-time and recurrence meaning could leak into the neutral core. | P3 | Actors / Open Questions | State GAUGE ownership and assign cases to Requirements and adopter validation. | fixed |

### Aviation Slot Coordinator

| # | Finding | Severity | Section | Recommendation | Disposition |
|---:|---|---|---|---|---|
| 7 | A movement request or analytical candidate could be mislabeled as an allocated airport slot. | P2 | `CO-SCN-002` | Distinguish request, candidate, and coordinator allocation in outputs and handoff. | fixed |
| 8 | Declared capacity must be tied to a specific source revision. | P3 | Conceptual Inputs | Bond capacity revision and provenance to every outcome. | fixed |
| 9 | Historic rights, new-entry, fairness, and message policy could become hidden objective weights. | P3 | `CO-SCN-002` | Keep policy adapter-owned and name Requirements/Interfaces destinations. | fixed |

### Disruption Operations Lead

| # | Finding | Severity | Section | Recommendation | Disposition |
|---:|---|---|---|---|---|
| 10 | Repair comparison lacks meaning without a named baseline and commitment posture. | P2 | `CO-SCN-003` | Require exact baseline plus fixed, reopenable, and out-of-scope commitments. | fixed |
| 11 | Any changed request, capacity, policy, or configuration can stale a candidate. | P3 | Conceptual Inputs | Require exact revision bonds and reevaluation before use. | fixed |
| 12 | Cancellation could appear cost-free or automatically authorized. | P3 | `CO-SCN-003` | Expose it as a bounded tradeoff and retain operator authorization. | fixed |

### Safety and Authority Guardian

| # | Finding | Severity | Section | Recommendation | Disposition |
|---:|---|---|---|---|---|
| 13 | Feasible analytical status could imply safety, compliance, allocation, or dispatch approval. | P2 | Operating Boundary | State prohibited claims and define an explicit external authority handoff. | fixed |
| 14 | Domain rendering could hide degraded or stale status. | P3 | Authority Handoffs | Require status, provenance, and revision bonds to survive translation. | fixed |
| 15 | Internal failure must stop candidate handoff. | P3 | Outcome Taxonomy | Return a separate failure state with no candidate. | fixed |

### Rust Systems Engineer

| # | Finding | Severity | Section | Recommendation | Disposition |
|---:|---|---|---|---|---|
| 16 | Replay intent is underspecified without explicit identical, changed, and non-reproducible outcomes. | P2 | `CO-SCN-006` | Define conceptual comparison classifications while deferring representation. | fixed |
| 17 | Search limits and resource bounds affect status but belong after CONOPS. | P3 | Open Questions | Require visible incomplete status and defer limit mechanics to Requirements/Design. | fixed |
| 18 | Time, numeric, ordering, errors, and solver isolation must not be selected in this artifact. | P3 | Scope / `OQ-008` | Record them as Design and Code Rigor questions only. | fixed |

### Scope Keeper

| # | Finding | Severity | Section | Recommendation | Disposition |
|---:|---|---|---|---|---|
| 19 | Workflow detail could prematurely choose schemas, algorithms, solvers, APIs, or crates. | P2 | Scope | Mark all such decisions unopened and use conceptual inputs only. | fixed |
| 20 | Rail and aviation workflows could expand into booking, forecasting, routing, or operational control. | P3 | Operating Boundary | Repeat explicit adjacent-product and authority exclusions. | fixed |
| 21 | The job-shop fixture could become a third adopter instead of a neutrality control. | P3 | `CO-SCN-004` | Limit it to testing the abstraction boundary. | fixed |

### Source Custody Auditor

| # | Finding | Severity | Section | Recommendation | Disposition |
|---:|---|---|---|---|---|
| 22 | Scenario inputs and generated diagnostics may lose source and rights posture. | P2 | Conceptual Inputs | Carry a provenance envelope and control diagnostic exposure. | fixed conceptually; field rules defer to `OQ-007` |
| 23 | Validation fixtures need explicit synthetic, licensed, or pointer-only status. | P3 | Scenarios / Assumptions | State fixture custody posture in every future evidence path. | fixed |
| 24 | Domain workflow claims should not imply endorsement by cited standards bodies. | P3 | Scope / Handoffs | Keep workflows conceptual and consumer-owned; cite sources only for later exact claims. | fixed |

## Synthesis

Roles reviewed: 8

P1 blockers: 0 | P2 issues: 8 | P3 notes: 16

Verdict: APPROVED-WITH-CONDITIONS

Top finding: an analytical result is safe to review only when its exact input
and configuration revisions, outcome class, and external authority handoff stay
visible together.

Cross-role consensus: scheduling, rail, aviation, disruption, and safety roles
all require the engine to preserve distinctions that a convenient “schedule” or
“slot” label could erase.

All eight P2 findings were amended in `docs/vtrace/CONOPS.md`. No P1 or P2 item
remains open. Conditions are the explicitly named Requirements, Interfaces,
Design, Code Rigor, Source Plan, and adopter-validation destinations for P3
detail.

## Amendments

1. Added a complete outcome taxonomy and negative-path scenario so invalid,
   infeasible, incomplete, internal-failure, null-repair, and stale states cannot
   collapse into one answer.
2. Added exact revision bonds, named baselines, commitment posture, and replay
   comparison so repairs cannot silently outlive their inputs.
3. Added explicit domain and authority handoffs so rail paths, airport requests,
   analytical candidates, and approved operating decisions remain distinct.
