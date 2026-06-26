# Requirements

## Scope

Repo: PYLON

VTRACE adoption scope: derive initial repo-level requirements from
`docs/vtrace/MISSION.md` and `docs/vtrace/CONOPS.md`. These requirements describe
what PYLON must satisfy as analysis and implementation proceed; they do not by
themselves authorize implementation work — that comes from accepted work
packages. Requirements stay at contract level and assert no scores or designs.

## Requirement Table

| ID | Requirement | Parent Need / Constraint / Scenario | Rationale | Priority | Owner | Verification Method | Status |
|---|---|---|---|---|---|---|---|
| REQ-001 | PYLON shall maintain a documented regeneration path for the active corpus, score, and gap artifacts from public source data. | NEED-001 / CON-003 / OPS-001 | Reproducibility is the minimum condition for trusting generated claims. | must | PYLON maintainer | inspection / command review | accepted |
| REQ-002 | PYLON shall label every material quantity with an evidence posture (implemented, heuristic, simulated, planned, held, source-needed, or confidence-limited). | NEED-002 / NEED-003 / CON-001 / CON-004 / OPS-001 / OPS-004 | Evidence labels prevent proxy or planned work from reading as proof. | must | PYLON maintainer | artifact inspection / review | accepted |
| REQ-003 | PYLON shall cite a declared source in `data/sources.md` for every quantity in a corpus entry, or mark it as a labelled proxy/heuristic. | NEED-001 / CON-003 / CON-004 / OPS-001 | Uncited numbers cannot be audited or regenerated. | must | data steward | citation audit / inspection | accepted |
| REQ-004 | PYLON shall identify each grid element by a stable bus/line/interface identifier, not by a transient label, ISO zone, voltage class, or map id. | NEED-004 / CON-002 / OPS-001 | Stable physical identity is required before scores, gaps, and proposals can be compared. | must | PYLON maintainer | schema check / inspection | accepted |
| REQ-005 | PYLON shall hold or reject any corpus or gap artifact that lacks a stable element identifier or a declared source label. | NEED-004 / CON-002 / CON-004 / OPS-001 | Mutable labels and uncited rows cannot safely join across analysis stages. | must | PYLON maintainer | gate / data inspection | accepted |
| REQ-006 | PYLON shall calibrate its scoring rubric from observed corpus variance and correlation, and record the rubric version and rationale for each change. | NEED-002 / NEED-005 / OPS-002 | Calibration must be evidence-driven and auditable, not asserted. | must | PYLON maintainer | calibration record / version diff | accepted |
| REQ-007 | PYLON shall ground redundancy and resilience claims in an explicit contingency basis (at minimum N-1) and name the basis on the claim. | NEED-002 / CON-001 / OPS-003 | Redundancy is meaningless without a stated contingency basis. | must | reliability reviewer | inspection / review | accepted |
| REQ-008 | PYLON shall record a near-optimal region as a valid null result rather than expanding scope to manufacture a gap. | NEED-006 / CON-001 / OPS-003 | Silent scope expansion to rescue a hypothesis is forbidden. | must | PYLON maintainer | gap-artifact inspection / review | accepted |
| REQ-009 | PYLON shall route every promotable corridor, intertie, or feature-package claim through the 7-voice parliament and the 3-role editorial gate before downstream use. | NEED-005 / CON-001 / OPS-004 | PYLON's review system is part of the evidence model, not decoration. | must | review steward | review inspection | accepted |
| REQ-010 | PYLON shall represent reliability, renewable deliverability, economic benefit-cost, climate resilience, and environmental-justice siting in reviews or claim labels before a design option is promoted. | NEED-003 / NEED-005 / OPS-004 | These stakeholder lenses must remain first-class, per the mission users. | should | review steward | role review / inspection | accepted |
| REQ-011 | PYLON shall keep its outputs framed as research, tooling, review, and conceptual design — not construction readiness, power-flow/stability validity of record, NERC/statutory compliance, or agency endorsement. | NEED-003 / CON-006 / OPS-004 | Scope control protects PYLON from overclaiming public authority. | must | PYLON maintainer | editorial review | accepted |
| REQ-012 | PYLON shall keep implementation and VTRACE changes scoped to the PYLON child repo until an intentional TRACKER submodule pointer update is requested after intake. | CON-005 / OPS-005 | TRACKER is the snapshot repo; PYLON owns implementation history. | must | PYLON / portfolio maintainer | git status / submodule diff | accepted |
| REQ-013 | PYLON shall advance VTRACE deliverables one at a time to a `.roles` review fixed point, recording dispositions and deferrals. | NEED-005 / OPS-005 | The one-at-a-time discipline keeps each artifact reviewable and traceable. | must | PYLON maintainer | wave ledger / review notes | accepted |
| REQ-014 | PYLON shall classify every analyzed element into exactly one tier (T1 National Backbone, T2 Regional Trunk, T3 Subregional Connector, T4 Local Delivery) and attach the tier's declared SLA (capacity firmness, contingency basis, deliverability, restoration). | NEED-007 / CON-002 / OPS-006 | A tiered SLA system requires every element to carry a tier and a promise it is judged against. | must | PYLON maintainer | schema check / inspection | accepted |
| REQ-015 | PYLON shall assess each element against its tier SLA and report any tier-SLA shortfall as a gap before a region is described as adequate. | NEED-007 / NEED-002 / NEED-006 / OPS-003 / OPS-006 | Adequacy must be measured against an explicit tier promise, not an unstated baseline; SLA gaps are first-class findings. | must | PYLON maintainer | gate / gap-artifact inspection | accepted |

## Requirement Quality Checklist

- [x] Each requirement is clear.
- [x] Each requirement is feasible.
- [x] Each requirement is verifiable.
- [x] Each requirement has an owner.
- [x] Each requirement links to a mission need, constraint, or CONOPS scenario.
- [x] Each requirement avoids implementation detail unless the detail is itself required.

## Role Review Notes

| Role Lens | Requirement Impact | Disposition |
|---|---|---|
| Scope Keeper | Requirements stay at repo/system contract level; no corridor scored, gap proposed, or design specified. | pass |
| Citation Auditor | Requirements introduce no new numeric claims; REQ-003 hardens citation discipline. | pass |
| Numeracy Checker | No calculations, units, scores, or cost/volume claims. | pass |
| Grid Planner | Reliability and interregional intent preserved via REQ-007, REQ-010. | pass |
| Reliability Engineer | Initial draft left contingency basis implicit; resolved by adding REQ-007 (explicit N-1 minimum, named on the claim). | resolved |
| Renewable Developer | Deliverability kept first-class via REQ-010. | pass |
| Climate / EJ reviewers | Resilience and siting/EJ required before promotion (REQ-010). | pass |
| Energy Economist | Benefit-cost representation required before promotion (REQ-010). | pass |
| Grid Planner / Reliability Engineer (tier pass) | REQ-014/REQ-015 add tier classification and tier-SLA gap gating; reviewed against real `.roles` parliament files and accepted. | pass |

Fixed-point note: one actionable finding (contingency basis implicit) was raised
and applied as REQ-007. No unresolved critical or major finding remains.

## CONOPS Trace Review

| Scenario ID | Requirements Derived |
|---|---|
| OPS-001 | REQ-001, REQ-002, REQ-003, REQ-004, REQ-005 |
| OPS-002 | REQ-006 |
| OPS-003 | REQ-007, REQ-008 |
| OPS-004 | REQ-002, REQ-009, REQ-010, REQ-011 |
| OPS-005 | REQ-012, REQ-013 |
| OPS-006 | REQ-014, REQ-015 |

## Deferred Requirements

| ID | Reason Deferred | Revisit Trigger |
|---|---|---|
| DEF-001 | Exact dimension pool and per-dimension definitions. | `SPECIFICATION_BASELINE.md` and first corpus-calibration wave. |
| DEF-002 | Whether redundancy scoring extends to N-2 / multi-element contingencies. | `SPECIFICATION_BASELINE.md` once the contingency method is chosen. |
| DEF-003 | Specific data-source acquisition commands and refresh cadence. | `data/sources.md` and `VERIFICATION.md`. |
| DEF-004 | Implementation interfaces (CLI, schemas, crates). | `ARCHITECTURE.md` / `INTERFACES.md` after the minimum slice. |
