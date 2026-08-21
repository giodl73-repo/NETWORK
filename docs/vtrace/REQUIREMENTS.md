# Requirements

## Scope

Repo: SWITCHYARD

Baseline: target product requirements derived from the settled Mission and
CONOPS. The repository remains governance-only, so every accepted requirement
below is unimplemented target behavior. This stage does not select schemas,
APIs, algorithms, solvers, persistence, crates, numeric or time representation,
performance limits, or operational integrations.

## Requirement Language

- `must` means required for the first accepted product baseline.
- `should` means required unless a later controlled artifact records a reasoned
  deferral before implementation planning.
- A verification method names the future evidence class and scenario; it is not
  evidence that implementation exists today.
- Consumer adapters may supply domain semantics, but SWITCHYARD owns and must
  verify the neutral boundary behavior stated here.

## Requirement Table

### Scenario Acceptance and Semantic Separation

| ID | Requirement | Parent Need / Scenario | Rationale | Priority | Owner | Verification Method | Status |
|---|---|---|---|---|---|---|---|
| REQ-001 | SWITCHYARD shall evaluate only a scenario bundle that identifies exact request, resource/capacity, rule, objective, disruption, evaluation-configuration, and provenance revisions applicable to that evaluation. | NEED-001, NEED-005, CON-010; Common Workflow | Establishes one reviewable evaluation basis. | must | SWITCHYARD | Automated fixture inspection rejects any bundle missing a required applicable revision identity. | accepted target |
| REQ-002 | SWITCHYARD shall validate an input bundle before feasibility evaluation and shall return `invalid input/model` when required references are missing, contradictory, unsupported, or internally inconsistent. | NEED-002; CO-SCN-005 | Prevents malformed input from becoming a scheduling conclusion. | must | SWITCHYARD | Negative fixtures exercise missing, contradictory, unsupported, and inconsistent inputs and assert that evaluation does not begin. | accepted target |
| REQ-003 | SWITCHYARD shall preserve distinct declarations for hard constraints, soft preferences, optimization objectives, allowed relaxations, and uncertainty supplied at the neutral boundary. | NEED-004, CON-003; OQ-004 | Prevents policy and feasibility from being hidden in one score. | must | SWITCHYARD | Contract inspection plus fixtures with identical constraints and differing objectives demonstrate distinct recorded posture. | accepted target |
| REQ-004 | SWITCHYARD shall preserve consumer-provided identifiers and ordering needed to relate requests, path steps, resources, rules, and results without interpreting domain policy. | NEED-001, NEED-007; CO-SCN-001, CO-SCN-002 | Keeps explanations traceable while policy stays adapter-owned. | must | SWITCHYARD | Rail, aviation, and job-shop adapter fixtures round-trip identifiers and ordered path relationships through result inspection. | accepted target |
| REQ-005 | SWITCHYARD shall reject a comparison or repair request whose named baseline cannot be matched to the exact accepted baseline revisions. | NEED-003, CON-010; CO-SCN-003, CO-SCN-006 | Prevents comparison against a stale or ambiguous plan. | must | SWITCHYARD | Mutation fixtures alter each bonded revision independently and assert `stale result` or invalid comparison before repair evaluation. | accepted target |

### Outcomes and Explanations

| ID | Requirement | Parent Need / Scenario | Rationale | Priority | Owner | Verification Method | Status |
|---|---|---|---|---|---|---|---|
| REQ-006 | Every completed evaluation shall expose exactly one primary outcome class from `feasible candidate`, `infeasible`, `invalid input/model`, `incomplete evaluation`, `internal failure`, `no admissible repair`, or `stale result`, with any subordinate detail unable to change that class implicitly. | NEED-002, NEED-006, CON-004; Outcome Taxonomy | Makes negative and degraded states unambiguous. | must | SWITCHYARD | Exhaustive outcome fixture suite and result-contract inspection establish one-and-only-one primary class. | accepted target |
| REQ-007 | SWITCHYARD shall report `infeasible` only when infeasibility has been established for the exact accepted bundle and declared model scope; reaching an evaluation limit or encountering an internal failure shall not produce `infeasible`. | NEED-002, CON-004; CO-SCN-005, OQ-006 | Avoids false proof from failed search. | must | SWITCHYARD | Controlled infeasible, limit-exhausted, and fault-injected fixtures assert distinct outcomes and absence of a candidate. | accepted target |
| REQ-008 | A feasible result shall be labeled as an analytical candidate and shall identify its revision basis, assumptions, evaluation posture, and objective posture. | NEED-002, NEED-004; Authority Handoffs | Feasibility alone does not establish approval or optimality. | must | SWITCHYARD | Result-contract test and authority-role inspection verify required labels and fields for every feasible fixture. | accepted target |
| REQ-009 | An infeasible result shall identify the participating requests, resources, time regions, and declared constraints to the extent established by the evaluation, and shall distinguish established conflict evidence from heuristic explanation. | NEED-002; CO-SCN-001, CO-SCN-002, CO-SCN-005 | Gives analysts inspectable conflict evidence without overclaiming minimality. | must | SWITCHYARD | Known-conflict fixtures assert traceable references; inspection confirms evidence-strength labeling. | accepted target |
| REQ-010 | An invalid, incomplete, failed, stale, or no-repair result shall preserve diagnostics sufficient to choose the corresponding correction, reevaluation, escalation, or defect-reporting handoff without fabricating a feasible candidate. | NEED-002, NEED-006; CO-SCN-005 | Negative results are valid product outcomes. | must | SWITCHYARD | Negative-path fixtures verify diagnostic class, permitted handoff, and absence of fabricated candidates. | accepted target |

### Repair and Comparison

| ID | Requirement | Parent Need / Scenario | Rationale | Priority | Owner | Verification Method | Status |
|---|---|---|---|---|---|---|---|
| REQ-011 | A repair evaluation shall name the accepted baseline and classify each baseline commitment as fixed, reopenable within declared bounds, or outside the repair scope. | NEED-003, CON-010; CO-SCN-003 | Makes the meaning of “repair” explicit. | must | SWITCHYARD | Repair fixture inspection verifies complete commitment classification before candidate generation. | accepted target |
| REQ-012 | A repair evaluation shall apply only the explicitly declared shift, reroute, reassignment, cancellation, capacity-change, or other relaxation bounds and shall never relax a hard constraint implicitly. | NEED-003, NEED-004; CO-SCN-003 | Prevents an attractive but inadmissible answer. | must | SWITCHYARD | Boundary fixtures attempt each undeclared relaxation and assert rejection or absence from candidates. | accepted target |
| REQ-013 | Every repair candidate shall identify changed commitments, applied relaxations, remaining conflicts, objective tradeoffs, exact revision bonds, and the baseline-relative comparison basis. | NEED-003, NEED-005; CO-SCN-003, CO-SCN-006 | Makes repair alternatives reviewable and comparable. | must | SWITCHYARD | Golden semantic fixture inspection compares candidate change sets and bonds against the declared baseline. | accepted target |
| REQ-014 | SWITCHYARD shall represent zero admissible repair candidates as `no admissible repair` when that conclusion is established within the declared bounds, rather than returning an inadmissible or dominated candidate solely to provide a positive answer. | NEED-006; CO-SCN-003 | Preserves honest null outcomes. | must | SWITCHYARD | No-repair fixtures assert the outcome and absence of fabricated candidates. | accepted target |
| REQ-015 | When multiple candidates are returned, SWITCHYARD shall expose the declared comparison criteria and shall not label one candidate globally optimal unless the later-selected evaluation method and completed search justify that exact claim. | NEED-004, NEED-006; CO-SCN-003 | Prevents objective posture from becoming unsupported optimality. | must | SWITCHYARD | Candidate-set inspection verifies criteria and claim-strength labels under complete and incomplete evaluation fixtures. | accepted target |

### Revision, Replay, and Reproducibility

| ID | Requirement | Parent Need / Scenario | Rationale | Priority | Owner | Verification Method | Status |
|---|---|---|---|---|---|---|---|
| REQ-016 | Every result and repair candidate shall carry immutable identities for all applicable input and evaluation-configuration revisions. | NEED-003, NEED-005, CON-010; CO-SCN-006 | Enables freshness checks and replay. | must | SWITCHYARD | Result-contract tests assert complete immutable bonds across positive and negative outcomes. | accepted target |
| REQ-017 | Any relevant revision change shall cause prior results to be classified as stale for the changed scenario until reevaluation completes. | NEED-003, CON-010; CO-SCN-003, CO-SCN-006 | Prevents old analysis from appearing current. | must | SWITCHYARD | Property-style mutation tests change each revision class and assert stale classification. | accepted target |
| REQ-018 | SWITCHYARD shall classify a replay or comparison as identical-basis, changed-basis, invalid comparison, or non-reproducible and shall expose the basis for that classification. | NEED-005; CO-SCN-006 | Makes replay evidence interpretable. | must | SWITCHYARD | Replay fixtures cover all four classes and inspect the reported basis. | accepted target |
| REQ-019 | Repeated evaluation of an identical accepted bundle and configuration shall follow a documented reproducibility posture and shall make any permitted nondeterminism detectable in the result identity or diagnostics. | NEED-005, CON-005; CO-SCN-006 | Supports regression and audit without prematurely promising bit identity. | must | SWITCHYARD | Repeated-run verification under the later Design posture detects identical or explicitly permitted divergent behavior. | accepted target |

### Domain and Authority Boundaries

| ID | Requirement | Parent Need / Scenario | Rationale | Priority | Owner | Verification Method | Status |
|---|---|---|---|---|---|---|---|
| REQ-020 | SWITCHYARD shall not encode rail or aviation standards, capacity declarations, priority policy, fairness policy, civil-time interpretation, or approval authority as universal neutral-core behavior. | NEED-004, NEED-007, CON-002; CO-SCN-001, CO-SCN-002 | Preserves consumer ownership and cross-domain validity. | must | SWITCHYARD | Architecture/interface inspection plus contrasting GAUGE, TARMAC, and job-shop fixtures detect domain policy in the neutral boundary. | accepted target |
| REQ-021 | The neutral boundary shall preserve an ordered end-to-end rail path and adapter-declared resource, headway, connection, possession, recurrence, and time constraints without labeling the analytical result as a granted train path. | NEED-001, NEED-007; CO-SCN-001, OQ-002 | Establishes the minimum rail adopter behavior without owning rail policy. | must | SWITCHYARD | GAUGE-owned scenario demonstration and rail-role review inspect continuity, visible constraints, and authority labeling. | accepted target |
| REQ-022 | The neutral boundary shall preserve aviation movement requests and adapter-declared capacity and separation constraints while distinguishing every request and analytical candidate from a coordinator-allocated airport slot. | NEED-001, NEED-007; CO-SCN-002, OQ-003 | Establishes the minimum aviation adopter behavior without owning coordination policy. | must | SWITCHYARD | TARMAC-owned scenario demonstration and coordinator-role review inspect capacity bonds and request/candidate/allocation labels. | accepted target |
| REQ-023 | The job-shop control scenario shall be expressible using only neutral requests, ordered operations, resources, time constraints, and objective posture; requiring transport-specific concepts shall fail the shared-boundary acceptance check. | NEED-001, NEED-007; CO-SCN-004 | Tests that shared infrastructure is genuinely neutral. | must | SWITCHYARD | Synthetic job-shop demonstration plus boundary inspection records pass or shared-boundary failure. | accepted target |
| REQ-024 | Every output intended for a consumer handoff shall preserve its analytical outcome class, revision bonds, assumptions, provenance posture, and authority disclaimer through domain rendering. | NEED-004; Authority Handoffs | Prevents an adapter from upgrading or hiding the engine’s claim. | must | SWITCHYARD | Adapter round-trip contract tests and safety/authority review compare neutral and rendered handoff artifacts. | accepted target |
| REQ-025 | SWITCHYARD shall perform no allocation approval, dispatch, signalling, air-traffic control, operational actuation, safety certification, or regulatory-compliance decision. | CON-001; Operating Boundary | Keeps the product analytical. | must | SWITCHYARD | Interface and capability inspection confirms absence; authority-role scenario review rejects any contrary surface. | accepted target |

### Provenance and Information Handling

| ID | Requirement | Parent Need / Scenario | Rationale | Priority | Owner | Verification Method | Status |
|---|---|---|---|---|---|---|---|
| REQ-026 | Each nontrivial scenario input and validation fixture shall identify whether it is synthetic, licensed, public, restricted, or pointer-only and shall carry its source pointer, citation, license, and redistribution posture as applicable. | NEED-008, CON-009; Provenance Envelope | Preserves source custody and reproducibility. | must | SWITCHYARD | Custody-schema inspection and fixtures for each posture reject incomplete applicable metadata. | accepted target |
| REQ-027 | Generated results and diagnostics shall retain source linkage while preventing restricted or sensitive source payload from being copied into an output not authorized for that material. | NEED-008, CON-009; OQ-007 | Explanations must not break custody boundaries. | must | SWITCHYARD | Restricted-source fixtures and output inspection verify pointer-first handling and no unauthorized payload reproduction. | accepted target |
| REQ-028 | Synthetic fixtures shall be labeled synthetic and shall not be presented as observed operator, airport, airline, infrastructure-manager, or standards-body data. | NEED-008; CO-SCN-001 through CO-SCN-005 | Prevents simulated evidence from becoming a factual claim. | must | SWITCHYARD | Fixture inventory inspection and generated-report review verify synthetic labeling. | accepted target |

## Acceptance Coverage

| Parent | Covered requirements |
|---|---|
| NEED-001 | REQ-001, REQ-004, REQ-021, REQ-022, REQ-023 |
| NEED-002 | REQ-002, REQ-006 through REQ-010 |
| NEED-003 | REQ-005, REQ-011 through REQ-014, REQ-016, REQ-017 |
| NEED-004 | REQ-003, REQ-008, REQ-012, REQ-015, REQ-020, REQ-024 |
| NEED-005 | REQ-001, REQ-013, REQ-016 through REQ-019 |
| NEED-006 | REQ-006, REQ-010, REQ-014, REQ-015 |
| NEED-007 | REQ-004, REQ-020 through REQ-023 |
| NEED-008 | REQ-026 through REQ-028 |
| CO-SCN-001 | REQ-004, REQ-009, REQ-020, REQ-021, REQ-024 through REQ-028 |
| CO-SCN-002 | REQ-004, REQ-009, REQ-020, REQ-022, REQ-024 through REQ-028 |
| CO-SCN-003 | REQ-005, REQ-011 through REQ-017, REQ-024 through REQ-028 |
| CO-SCN-004 | REQ-003, REQ-004, REQ-020, REQ-023, REQ-026, REQ-028 |
| CO-SCN-005 | REQ-002, REQ-006, REQ-007, REQ-010, REQ-026 through REQ-028 |
| CO-SCN-006 | REQ-005, REQ-013, REQ-016 through REQ-019, REQ-024, REQ-027 |

## Requirement Quality Checklist

- [x] Each requirement uses a testable obligation rather than “support,”
  “handle,” or “robust.”
- [x] Each requirement has a Mission need, constraint, or CONOPS parent.
- [x] Each requirement has a priority and SWITCHYARD owner.
- [x] Each requirement names a future test, inspection, demonstration, or
  review method.
- [x] Product behavior is separate from VTRACE process and evidence records.
- [x] No requirement selects a schema, API, algorithm, solver, crate, or
  operational integration.
- [x] Current status is not overstated: all rows are accepted targets, not
  implemented capabilities.

## Controlled Deferrals

| ID | Deferred decision | Reason | Revisit stage |
|---|---|---|---|
| DREQ-001 | Exact input, result, conflict, repair, and provenance fields and encodings. | Requires a controlled target baseline before interface shape. | Specification Baseline, then Interfaces |
| DREQ-002 | Time scales, time zones, recurrence, numeric ranges, tolerances, and ordering invariants. | Correctness-sensitive representation choice. | Specification Baseline, Design, and Code Rigor |
| DREQ-003 | Solver family, infeasibility/explanation technique, repair-search technique, and optimality proof posture. | Algorithm choice follows the product contract. | Architecture and Design |
| DREQ-004 | Concrete evaluation limits and performance targets. | No benchmark corpus or workload evidence exists yet. | Specification Baseline, Design, and Validation planning |
| DREQ-005 | Rail and aviation message formats or standards-version mappings. | Consumer-owned adapter and source-custody decision. | Interfaces with GAUGE/TARMAC evidence |
| DREQ-006 | Rust edition, MSRV, crate graph, dependencies, unsafe policy, and validation commands. | Implementation remains unauthorized. | Architecture, Design, and Code Rigor |

## Role Review Notes

The standard-depth review is recorded in
`signals/roles/check/switchyard-requirements-roles-check-2026-08-20.md`.

| Role | Highest finding | Disposition |
|---|---|---|
| Scheduling Researcher | Infeasibility, incomplete search, and heuristic explanation require separate testable obligations. | resolved in REQ-006 through REQ-010 and REQ-015. |
| Rail Capacity Planner | The rail adopter requirement must preserve path continuity and visible rail constraints without granting a path. | resolved in REQ-004, REQ-020, and REQ-021. |
| Aviation Slot Coordinator | Requests and candidates must remain distinct from coordinator allocations and policy. | resolved in REQ-020, REQ-022, and REQ-024. |
| Disruption Operations Lead | Repair requirements need baseline commitments, bounds, null outcomes, and staleness. | resolved in REQ-005 and REQ-011 through REQ-017. |
| Safety and Authority Guardian | Every handoff must preserve analytical status and prohibit operational acts. | resolved in REQ-008, REQ-024, and REQ-025. |
| Rust Systems Engineer | Requirements need reproducibility and failure contracts without premature implementation choices. | resolved in REQ-006, REQ-016 through REQ-019, and controlled deferrals. |
| Scope Keeper | Verification language could turn VTRACE mechanics or a chosen solution into product requirements. | resolved through Requirement Language, target status, and controlled deferrals. |
| Source Custody Auditor | Inputs, fixtures, and diagnostics need testable custody obligations. | resolved in REQ-026 through REQ-028. |

Fixed-point decision: `pass_with_risk` for Requirements scope. The
standard-depth eight-role review raised no P1 blockers. Eight P2 findings were
amended in this artifact; none remains open. Sixteen P3 findings are resolved or
assigned to a named later stage. Specification Baseline remains unopened.

## Forward Trace

The next stage shall classify every accepted `REQ-*` as target behavior in
`SPECIFICATION_BASELINE.md`, define its controlled `SPEC-*` acceptance basis or
explicit disposition, and preserve the deferred decisions above. No
architecture, interface, design, implementation, verification, validation,
trace, or review artifact is opened by this Requirements decision.
