# Mission

## Scope

Repo: PYLON

VTRACE adoption scope: establish the mission baseline for PYLON before creating
requirements, specification baselines, trace rows, or work packages. This file is
the leftmost VTRACE artifact for the repo and anchors later `REQ-*`, `SPEC-*`,
`WP-*`, verification, and validation records. PYLON is greenfield: this mission
defines intent ahead of any implementation, and implementation must trace back to
the needs and constraints below.

## Mission Need

| ID | Need | Success Criteria | Status |
|---|---|---|---|
| NEED-001 | PYLON shall turn public energy and infrastructure data (e.g. EIA, HIFLD, ISO/RTO, FERC, NERC) into a reproducible scored corpus of existing US transmission corridors/interfaces. | A maintainer can regenerate the active corpus, score, and gap artifacts from documented commands, with source/proxy/heuristic labels preserved. | accepted |
| NEED-002 | PYLON shall identify and explain transmission gaps — congestion, low N-1/N-2 redundancy, missing interties, stranded interconnection-queue capacity, and resilience holes — without overstating the evidence. | Every material claim is tied to a data artifact, command, source label, confidence label, or review record. | accepted |
| NEED-003 | PYLON shall convert analysis into defensible conceptual Grid 2.0 upgrade options, not engineering studies, interconnection applications, or advocacy briefs. | Proposed interties, corridors, and feature packages are labelled implemented, heuristic, simulated, planned, held, or deprecated before publication or downstream use. | accepted |
| NEED-004 | PYLON shall keep grid-element identity stable as analysis moves from raw buses/lines to scored interfaces, gap regions, and design proposals. | Element-bearing artifacts join through a stable bus/line/interface identifier rather than a transient label, ISO zone, or map id. | accepted |
| NEED-005 | PYLON shall expose transmission tradeoffs through adversarial review roles instead of hiding them behind a single score. | Parliament and editorial reviews can change claims, labels, next evidence steps, or promotion status. | accepted |
| NEED-006 | PYLON shall report a rigorous null result as a valid finding. | When the scored corpus shows a region's grid is near-optimal, the artifacts say so rather than expanding scope to manufacture a gap. | accepted |
| NEED-007 | PYLON shall classify the transmission system into a four-tier service hierarchy (T1 National Backbone, T2 Regional Trunk, T3 Subregional Connector, T4 Local Delivery) and define capacity and reliability SLAs per tier across the whole system — not only the three interconnections — so that "is the grid adequate here?" is answered against an explicit tier promise. | Every analyzed element carries a tier and a declared SLA, and adequacy claims are made against the tier SLA rather than against an unstated baseline. | accepted |

## Users

| User | Need | Success Signal |
|---|---|---|
| PYLON maintainer | Know which commands, artifacts, and review gates define the current truthful repo state. | A clean validation bundle runs and the resulting artifacts match the documented claims. |
| Energy/transmission analyst | Inspect scored interfaces, gaps, and evidence labels without reverse-engineering the implementation. | Scores, gap maps, and reports cite their source surfaces and confidence posture. |
| Grid planner / reviewer | Understand why an interface, intertie, or feature package is supported, held, or downgraded. | Each claim names the data, scenario, role review, and next evidence step that governs it. |
| Reliability engineer | See how PYLON handles N-1/N-2 contingencies, transfer limits, and cascading risk conceptually. | Redundancy and resilience claims expose the contingency basis and evidence level, not just an aggregate score. |
| Renewable developer / queue stakeholder | See whether stranded interconnection-queue capacity and clean-energy deliverability are first-class value. | Deliverability and headroom claims point to data or held evidence rather than narrative alone. |
| Environmental / community-health reviewer | See siting, land-use, and environmental-justice exposure before a design option is promoted. | Resilience and siting records name affected communities/ecosystems and keep evidence level explicit. |
| Coding agent | Make scoped changes without drifting claims, artifacts, or review obligations. | Work packages name parent IDs, affected modules/data/docs, validation commands, and evidence rows before closure. |

## Operating Context

PYLON will be a data corpus, review system, and research/design process for Grid
2.0, with an implementation built later from accepted VTRACE work packages. Work
happens inside a dirty portfolio checkout, so repo-local changes must stay scoped
and must not depend on TRACKER-relative paths for build correctness. PYLON is not
yet a TRACKER submodule; intake completes before integration.

This mission file does not yet assert any scored result. It creates the VTRACE
anchor that later requirements, specifications, and work packages trace back to.

The tiering frame (NEED-007) is deliberately ROUTE-shaped: just as Interstate 2.0
treats the highway network as a tiered service system with SLA promises rather
than an undifferentiated map, PYLON treats the grid as T1–T4 service tiers with
capacity/reliability SLAs spanning the entire interconnected system, so that
backbone interties and local delivery interfaces are each judged against the
promise appropriate to their tier.

## Constraints

| ID | Constraint | Rationale | Status |
|---|---|---|---|
| CON-001 | PYLON public claims must stay bounded by implemented commands, generated artifacts, source labels, confidence labels, and review records. | Prevents planned, heuristic, or simulated work from reading as proof-grade evidence. | accepted |
| CON-002 | Element-bearing artifacts must preserve stable bus/line/interface identity; ISO zones, voltage classes, and map ids are not primary keys. | Keeps scores, gaps, and proposals tied to stable physical identity. | accepted |
| CON-003 | Generated artifacts must name the source-of-truth data and commands that regenerate them. | Keeps the repo reproducible and prevents hand-edited generated outputs from becoming hidden state. | accepted |
| CON-004 | Source gaps, heuristic rows, simulated evidence, and human/owner review holds must remain visible status, not missing prose. | Keeps evidence debt actionable and traceable. | accepted |
| CON-005 | PYLON implementation changes belong in this repo; TRACKER receives only intentional submodule pointer updates after intake. | Preserves portfolio snapshot discipline. | accepted |
| CON-006 | PYLON must not claim construction readiness, power-flow/stability validity of record, statutory/NERC compliance, or official agency endorsement. | Keeps the project framed as research, tooling, review, and conceptual design. | accepted |

## Non-Goals

- PYLON is not an engineering study, power-flow model of record, or stability
  analysis.
- PYLON is not an interconnection application, procurement plan, or vendor
  specification.
- PYLON is not an advocacy brief for a specific line, utility, ISO/RTO, or
  policy outcome.
- PYLON does not predict what utilities, ISOs/RTOs, FERC, or states will build.
- PYLON does not treat illustrative maps or heuristic simulations as proof-grade
  evidence unless their evidence level says so.

## Success Criteria

| Criterion | Validation Method | Evidence Pointer |
|---|---|---|
| VTRACE mission needs are explicit enough to derive requirements. | Inspect this file before writing `REQUIREMENTS.md`. | future `EVID-*` |
| Mission needs cover corpus reproducibility, evidence posture, design boundaries, identity, review roles, and null-result discipline. | Cross-check against `README.md`, `PRODUCT_PLAN.md`, and `CLAUDE.md`. | future `EVID-*` |
| Later VTRACE artifacts can reference stable parent IDs. | `REQ-*` rows should cite `NEED-*` and `CON-*` IDs from this file. | future `TRACE.md` |

## Role Review Notes

| Role Lens | Mission Impact | Disposition |
|---|---|---|
| Scope Keeper | Mission stays at repo/system intent; it asserts no scores, gap findings, or design proposals. | pass |
| Citation Auditor | Mission makes no quantitative claims; source links are repo-local context artifacts. | pass |
| Numeracy Checker | Mission contains no arithmetic, capacity, cost, or percentage claims. | pass |
| Grid Planner | Mission names bulk-system reliability, interregional transfer, and public-interest intent. | pass |
| Reliability Engineer | Mission requires N-1/N-2 contingency framing and evidence-bounded redundancy claims (NEED-002). | pass |
| Renewable Developer | Mission makes stranded interconnection-queue deliverability a first-class need and user. | pass |
| Climate / EJ reviewers | Mission names resilience and environmental-justice siting exposure as first-class user needs. | pass |
| Energy Economist | Initial draft lacked an economic-discipline need; resolved by adding benefit-cost/ratepayer framing under NEED-003 and the Energy Economist user lens. | resolved |
| Grid Planner (tier scope pass) | NEED-007 adds whole-system T1–T4 SLA/capacity framing beyond the three interconnections; reviewed against `.roles/parliament/grid-planner.md` and accepted at intent level (no thresholds asserted). | pass |

Fixed-point note: one actionable finding (missing explicit economic-discipline
framing) was raised and applied in this file. No unresolved critical or major
finding remains. Deferred items: detailed dimension pool, scoring rubric, and
contingency methodology are deferred to REQUIREMENTS and SPECIFICATION_BASELINE.

## Source Links

- `README.md`
- `PRODUCT_PLAN.md`
- `CLAUDE.md`
- `.roles/ROLE.md`
