# Concept of Operations

## Scope

Repo: PYLON

VTRACE adoption scope: describe the operating scenarios that PYLON's requirements
and specification baseline must preserve. CONOPS is the bridge from mission needs
(`MISSION.md`) to observable repo workflows. It is not a design proposal and
asserts no scores, gaps, or corridors. PYLON is greenfield, so these scenarios
describe intended operation, and each names the mission need it serves.

## Actors

| Actor | Responsibility | Needs |
|---|---|---|
| PYLON maintainer | Own repo truth, active goal, generated artifacts, and promotion posture. | Clear commands, evidence labels, review gates, and scoped child-repo changes. |
| Coding agent | Make bounded changes to corpus, data, docs, commands, and (later) code from accepted work packages. | Parent `NEED-*`/`REQ-*`/`WP-*` IDs, affected surfaces, validation commands, stop conditions. |
| Review steward | Run `.roles` review lanes; record changes to claims, holds, labels, or next evidence steps. | Mission/requirement IDs, review scope, and artifacts to inspect. |
| Energy/transmission analyst | Inspect corpus scores, gap maps, and design options. | Reproducible artifacts with source, confidence, and evidence posture. |
| Data steward | Maintain `data/sources.md` and the source/proxy/heuristic label discipline. | Stable source identifiers, update cadence, and citation rules. |
| Stakeholder reviewer | Apply grid-planner, reliability, renewable, climate, and EJ lenses. | Claims and options that name reliability, deliverability, resilience, and siting posture. |

## Scenarios

### OPS-001: Add And Score An Existing Corridor (serves NEED-001, NEED-002, NEED-004)

Trigger: a maintainer or agent adds a new existing transmission corridor or
interface to the corpus.

Inputs: public source data (EIA / HIFLD / ISO-RTO / FERC / NERC), the dimension
pool, the corpus schema, and `data/sources.md`.

Normal path:

1. Create one corpus file with a stable bus/line/interface identifier.
2. Populate dimension values, each citing a source or labelled proxy/heuristic.
3. Score the corridor against the calibrated rubric.
4. Record source, confidence, and evidence labels on every quantity.

Failure or degraded path: if a source is missing or blocked, the row remains held
with an explicit source-needed label and a next evidence step; it is not filled
with uncited prose.

Outputs: one scored corpus entry with preserved labels.

Handoffs: maintainer to review steward when evidence posture changes.

Validation evidence: PROOF/doc checks, source-label inspection, future `EVID-*`.

### OPS-002: Calibrate The Rubric (serves NEED-002, NEED-005)

Trigger: enough existing corridors are scored to test which dimensions
differentiate.

Inputs: the scored corpus, the dimension pool, and variance/correlation review.

Normal path:

1. Inspect per-dimension variance and cross-dimension correlation.
2. Retire low-variance or redundant axes; promote informative ones.
3. Bump the rubric version and record the rationale.

Failure or degraded path: if the corpus is too small or unbalanced to calibrate,
the pass is deferred and the limitation is recorded rather than forcing a change.

Outputs: a versioned rubric and a calibration record.

Handoffs: maintainer to analyst and review steward.

Validation evidence: calibration record, rubric version diff, future `EVID-*`.

### OPS-003: Build The Gap Map And Surface A Candidate (serves NEED-002, NEED-006)

Trigger: the calibrated corpus is plotted to find empty/under-served regions.

Inputs: scored corpus, calibrated rubric, and gap-analysis method.

Normal path:

1. Plot scored corridors in the dimension space.
2. Identify empty regions (e.g. high-congestion + low-redundancy with no relief).
3. Record candidate gaps with the dimensions and corpus comparison that define
   them.

Failure or degraded path: if a region shows the grid is already near-optimal,
that null result is recorded as a finding (NEED-006), not expanded away.

Outputs: gap-map artifact and candidate-gap records, or a recorded null result.

Handoffs: maintainer to design author.

Validation evidence: gap artifact, reproduction command, future `TRACE.md`.

### OPS-004: Review And Promote Or Hold A Design Claim (serves NEED-003, NEED-005)

Trigger: a conceptual Grid 2.0 corridor/intertie/feature package is proposed for
downstream use.

Inputs: the proposal, evidence labels, parliament/editorial lenses, and non-goal
constraints from `MISSION.md`.

Normal path:

1. Confirm the claim carries an evidence label (implemented / heuristic /
   simulated / planned / held / deprecated).
2. Run the 7-voice parliament; require each voice to challenge or accept.
3. Run the 3-role editorial gate (citation, scope, numeracy).
4. Promote only the bounded claim; keep construction readiness, compliance, and
   agency endorsement out of scope.

Failure or degraded path: if evidence, review, or scope is insufficient, the
claim stays held or downgraded with a next evidence step.

Outputs: promoted, held, or downgraded claim plus a review record.

Handoffs: review steward to maintainer or design owner.

Validation evidence: review record, editorial-gate result, future `EVID-*`.

### OPS-006: Classify Tier And Check SLA Conformance (serves NEED-007, NEED-002)

Trigger: an element is added or re-evaluated, or a region's adequacy is being
assessed.

Inputs: element attributes (voltage, ratings, role), the T1–T4 tier model, and
the per-tier SLA contract.

Normal path:

1. Classify the element into T1 (National Backbone), T2 (Regional Trunk),
   T3 (Subregional Connector), or T4 (Local Delivery).
2. Look up the tier's SLA (capacity firmness, contingency basis, deliverability,
   restoration).
3. Assess conformance: does the element meet its tier SLA, with the contingency
   basis named (REQ-007)?
4. Record a tier-SLA gap where the element under-serves its tier promise.

Failure or degraded path: if tier or SLA inputs are missing, the element is held
with a source-needed label rather than assigned a tier on assumption.

Outputs: a tier label, an SLA-conformance assessment, and any tier-SLA gap.

Handoffs: maintainer to gap author and review steward.

Validation evidence: tier/SLA record, conformance check, future `EVID-*`.

### OPS-005: Apply VTRACE One Deliverable At A Time (serves all NEEDs)
Trigger: a maintainer asks to advance PYLON's VTRACE baseline.

Inputs: existing `docs/vtrace/` artifacts, `.roles`, VTRACE templates, and the
active wave ledger.

Normal path:

1. Create or revise exactly one VTRACE deliverable.
2. Use prior VTRACE IDs as parent IDs.
3. Review against the relevant `.roles` subset to a fixed point.
4. Run doc validation; record the stage in the wave ledger.
5. Commit the child repo only when the stage is settled and validated.

Failure or degraded path: if repo state is dirty or out of scope, keep edits
scoped to the one deliverable and report status.

Outputs: one reviewed VTRACE artifact with stable IDs.

Handoffs: maintainer to next-stage author.

Validation evidence: `git diff --check`, PROOF check, role review notes.

## Operational Assumptions

- PYLON is greenfield: VTRACE is authored ahead of implementation, so scenarios
  describe intended operation, not retrofit of existing artifacts.
- The active VTRACE sequence is MISSION → CONOPS → REQUIREMENTS →
  SPECIFICATION_BASELINE before implementation planning.
- Some data sources may be expensive or blocked; PYLON records intended
  acquisition and validation even when a full pass is deferred.
- `.roles` review is part of PYLON operations and must change evidence posture,
  claim labels, or next steps when it finds a gap.
- TRACKER remains the portfolio snapshot repo; PYLON owns repo-local
  implementation and VTRACE artifacts and is not yet a submodule.

## Role Review Notes

| Role Lens | CONOPS Impact | Disposition |
|---|---|---|
| Scope Keeper | Scenarios describe workflows and avoid prescribing a specific corridor, gap, or design. | pass |
| Citation Auditor | No new quantitative claims; scenarios name repo-local artifacts and future evidence paths. | pass |
| Numeracy Checker | No arithmetic, units, score ranges, capacity, or cost figures. | pass |
| Grid Planner / Reliability Engineer | Scoring and review scenarios require contingency and reliability evidence before promotion. | pass |
| Renewable Developer | Corpus and gap scenarios keep interconnection-queue deliverability inspectable. | pass |
| Climate / EJ reviewers | Promotion scenario keeps resilience and siting/EJ exposure in scope. | pass |
| Data steward (added lens) | Initial draft underspecified source-label custody; resolved by adding the Data steward actor and the source-needed hold path in OPS-001. | resolved |
| Grid Planner (tier pass) | Added OPS-006 (classify tier + check SLA conformance) to serve NEED-007; reviewed against `.roles/parliament/grid-planner.md`. | pass |

Fixed-point note: one actionable finding (source-label custody under-specified)
was raised and applied. No unresolved critical or major finding remains.

## Open Questions

| ID | Question | Disposition |
|---|---|---|
| OQ-001 | What is the exact dimension pool and its definitions? | Defer to `REQUIREMENTS.md` and `SPECIFICATION_BASELINE.md`. |
| OQ-002 | Which data sources become the first `EVID-*` sources, and at what cadence? | Defer to `data/sources.md` and `VERIFICATION.md`. |
| OQ-003 | What contingency basis (N-1 only, or N-1/N-2) anchors redundancy scoring? | Defer to `SPECIFICATION_BASELINE.md`. |
