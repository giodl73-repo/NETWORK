# Requirements

## Scope

Repo: SWITCHYARD

Baseline: target product requirements derived from the amended Mission and
CONOPS. WP-001 now implements exact structural admission at L1. This WP-002
entry amendment reopens only the outcome requirements needed to distinguish a
concrete candidate that violates constraints from an established claim that the
model itself is infeasible. It does not authorize candidate-checker code,
schemas, APIs, algorithms, solvers, persistence, new crates, performance claims,
or operational integrations.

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
| REQ-001 | SWITCHYARD shall evaluate only a scenario bundle that identifies exact request, resource/capacity, rule, objective, service-profile, accessibility, network-policy, service-value, resilience, disruption, evaluation-configuration, and provenance revisions applicable to that evaluation. | NEED-001, NEED-005, CON-010, CON-011; Common Workflow | Establishes one reviewable evaluation basis while allowing explicitly non-applicable service dimensions. | must | SWITCHYARD | Automated fixture inspection rejects any bundle missing a required applicable revision identity and accepts an explicit non-applicability declaration. | accepted target |
| REQ-002 | SWITCHYARD shall validate an input bundle before feasibility evaluation and shall return `invalid input/model` when required references are missing, contradictory, unsupported, or internally inconsistent. | NEED-002; CO-SCN-005 | Prevents malformed input from becoming a scheduling conclusion. | must | SWITCHYARD | Negative fixtures exercise missing, contradictory, unsupported, and inconsistent inputs and assert that evaluation does not begin. | accepted target |
| REQ-003 | SWITCHYARD shall preserve distinct declarations for hard constraints, soft preferences, optimization objectives, allowed relaxations, and uncertainty supplied at the neutral boundary. | NEED-004, CON-003; OQ-004 | Prevents policy and feasibility from being hidden in one score. | must | SWITCHYARD | Contract inspection plus fixtures with identical constraints and differing objectives demonstrate distinct recorded posture. | accepted target |
| REQ-004 | SWITCHYARD shall preserve consumer-provided identifiers and ordering needed to relate requests, path steps, resources, rules, and results without interpreting domain policy. | NEED-001, NEED-007; CO-SCN-001, CO-SCN-002 | Keeps explanations traceable while policy stays adapter-owned. | must | SWITCHYARD | Rail, aviation, and job-shop adapter fixtures round-trip identifiers and ordered path relationships through result inspection. | accepted target |
| REQ-005 | SWITCHYARD shall reject a comparison or repair request whose named baseline cannot be matched to the exact accepted baseline revisions. | NEED-003, CON-010; CO-SCN-003, CO-SCN-006 | Prevents comparison against a stale or ambiguous plan. | must | SWITCHYARD | Mutation fixtures alter each bonded revision independently and assert `stale result` or invalid comparison before repair evaluation. | accepted target |

### Outcomes and Explanations

| ID | Requirement | Parent Need / Scenario | Rationale | Priority | Owner | Verification Method | Status |
|---|---|---|---|---|---|---|---|
| REQ-006 | Every completed evaluation shall expose exactly one primary outcome class from `feasible candidate`, `candidate violates constraints`, `infeasible`, `invalid input/model`, `incomplete evaluation`, `internal failure`, `no admissible repair`, or `stale result`, with any subordinate detail unable to change that class implicitly. | NEED-002, NEED-006, CON-004; Outcome Taxonomy | Makes candidate rejection, model infeasibility, and degraded states unambiguous. | must | SWITCHYARD | Exhaustive outcome fixture suite and result-contract inspection establish one-and-only-one primary class, including distinct candidate-violation and model-infeasibility cases. | accepted target |
| REQ-007 | SWITCHYARD shall report `candidate violates constraints` when a complete caller-supplied candidate has one or more checker-established violations. It shall report `infeasible` only when infeasibility has been established for the exact accepted bundle and declared model scope; candidate rejection, reaching an evaluation limit, or encountering an internal failure shall not produce `infeasible`. | NEED-002, CON-004; CO-SCN-005, OQ-006 | Prevents rejection of one concrete candidate or failed search from becoming a false model-level proof. | must | SWITCHYARD | Controlled feasible-candidate, candidate-violation, model-infeasible, limit-exhausted, and fault-injected fixtures assert distinct outcomes, scopes, and candidate posture. | accepted target |
| REQ-008 | A feasible result shall be labeled as an analytical candidate and shall identify its revision basis, assumptions, evaluation posture, and objective posture. | NEED-002, NEED-004; Authority Handoffs | Feasibility alone does not establish approval or optimality. | must | SWITCHYARD | Result-contract test and authority-role inspection verify required labels and fields for every feasible fixture. | accepted target |
| REQ-009 | A `candidate violates constraints` or `infeasible` result shall identify the participating requests, resources, time regions, and declared constraints only to the extent established by its evidence and shall distinguish established conflict evidence from heuristic explanation. | NEED-002; CO-SCN-001, CO-SCN-002, CO-SCN-005 | Gives analysts inspectable conflict evidence without promoting candidate-local violations into model-level infeasibility or overclaiming minimality. | must | SWITCHYARD | Candidate-violation and qualified model-infeasibility fixtures assert traceable references, exact scope, and evidence-strength labels. | accepted target |
| REQ-010 | A candidate-violation, invalid, incomplete, failed, stale, or no-repair result shall preserve diagnostics sufficient to choose the corresponding candidate revision, input correction, reevaluation, escalation, or defect-reporting handoff without fabricating a feasible candidate or model-infeasibility proof. | NEED-002, NEED-006; CO-SCN-005 | Negative results are valid product outcomes with different corrective paths. | must | SWITCHYARD | Negative-path fixtures verify diagnostic class, exact claim scope, permitted handoff, and absence of fabricated candidates or strengthened infeasibility. | accepted target |

### Repair and Comparison

| ID | Requirement | Parent Need / Scenario | Rationale | Priority | Owner | Verification Method | Status |
|---|---|---|---|---|---|---|---|
| REQ-011 | A repair evaluation shall name the accepted baseline and classify each baseline commitment as fixed, reopenable within declared bounds, or outside the repair scope. | NEED-003, CON-010; CO-SCN-003 | Makes the meaning of “repair” explicit. | must | SWITCHYARD | Repair fixture inspection verifies complete commitment classification before candidate generation. | accepted target |
| REQ-012 | A repair evaluation shall apply only the explicitly declared shift, reroute, reassignment, cancellation, capacity-change, or other relaxation bounds and shall never relax a hard constraint implicitly. | NEED-003, NEED-004; CO-SCN-003 | Prevents an attractive but inadmissible answer. | must | SWITCHYARD | Boundary fixtures attempt each undeclared relaxation and assert rejection or absence from candidates. | accepted target |
| REQ-013 | Every repair candidate shall identify changed commitments, applied relaxations, remaining conflicts, objective tradeoffs, exact revision bonds, and the baseline-relative comparison basis. | NEED-003, NEED-005; CO-SCN-003, CO-SCN-006 | Makes repair alternatives reviewable and comparable. | must | SWITCHYARD | Golden semantic fixture inspection compares candidate change sets and bonds against the declared baseline. | accepted target |
| REQ-014 | SWITCHYARD shall represent zero admissible repair candidates as `no admissible repair` when that conclusion is established within the declared bounds, rather than returning an inadmissible or dominated candidate solely to provide a positive answer. | NEED-006; CO-SCN-003 | Preserves honest null outcomes. | must | SWITCHYARD | No-repair fixtures assert the outcome and absence of fabricated candidates. | accepted target |
| REQ-015 | When multiple candidates are returned, SWITCHYARD shall expose the declared comparison criteria and shall not label one candidate globally optimal unless the later-selected evaluation method and completed search justify that exact claim. | NEED-004, NEED-006; CO-SCN-003 | Prevents objective posture from becoming unsupported optimality. | must | SWITCHYARD | Candidate-set inspection verifies criteria and claim-strength labels under complete and incomplete evaluation fixtures. | accepted target |

### Service Profiles and Accessibility

| ID | Requirement | Parent Need / Scenario | Rationale | Priority | Owner | Verification Method | Status |
|---|---|---|---|---|---|---|---|
| REQ-029 | Each scenario shall declare which temporal profiles and service-success dimensions are applicable, and an applicable missing dimension shall not be interpreted as zero, satisfied, or irrelevant. | NEED-009, NEED-013, CON-011, CON-012; Common Workflow | Makes customization explicit without forcing passenger-specific concepts into every domain. | must | SWITCHYARD | Applicability fixtures omit, zero, and explicitly exclude each dimension and assert distinct acceptance or rejection behavior. | accepted target |
| REQ-030 | Each applicable service profile shall have an immutable revision identity and shall declare its covered period and comparison role, including applicable peak, midday, evening, overnight, weekday, weekend, seasonal, or exceptional service. | NEED-009, CON-011; CO-SCN-007, OQ-009 | Prevents peak assumptions or stale calendars from governing other periods silently. | must | SWITCHYARD | Profile fixtures mutate period coverage and identity and assert stale classification and visible comparison-basis change. | accepted target |
| REQ-031 | A cross-profile evaluation shall return a separately attributable outcome and declared service-value posture for every applicable profile and shall expose any profile that was not evaluated completely. | NEED-009, NEED-006; CO-SCN-005, CO-SCN-007 | Prevents an aggregate result from hiding a weak night or weekend outcome. | must | SWITCHYARD | Multi-profile fixtures include one infeasible, incomplete, and successful hard-feasibility case and inspect per-profile attribution without fabricated aggregation. | accepted target |
| REQ-032 | The neutral boundary shall preserve applicable operator-declared service purposes, destinations, populations, access/egress conditions, waits, transfers, connection posture, reliability posture, and declared accessibility measures or thresholds without inventing missing demand or access data. | NEED-010, CON-012, CON-013; CO-SCN-007, OQ-010 | Keeps end-to-end usefulness visible while forecasting remains outside SWITCHYARD. | must | SWITCHYARD | Round-trip fixtures mutate each declared accessibility component and assert preserved identity, attribution, and no generated substitute input. | accepted target |
| REQ-033 | A result comparing accessibility shall identify the exact accessibility revision, applicable population and purpose scope, assumptions, unevaluated components, and whether each reported value is supplied, derived under a later-controlled method, or unavailable. | NEED-010, NEED-005, CON-016; CO-SCN-007 | Prevents a partial or inferred access measure from reading as complete observed evidence. | must | SWITCHYARD | Accessibility-result inspection covers supplied, derived, unavailable, and restricted components with exact source and revision linkage. | accepted target |

### Network Form and Service Value

| ID | Requirement | Parent Need / Scenario | Rationale | Priority | Owner | Verification Method | Status |
|---|---|---|---|---|---|---|---|
| REQ-034 | A comparison shall evaluate only consumer-declared eligible network forms and shall not prefer direct, point-to-point, hub-and-spoke, pulsed/timed-hub, grid, trunk-feeder, or flexible-feeder behavior by an undocumented default. | NEED-011, CON-013, CON-014; CO-SCN-007, OQ-011 | Keeps topology selection contextual and operator-owned. | must | SWITCHYARD | Paired fixtures change only eligible-form declarations and assert that no excluded or default topology appears. | accepted target |
| REQ-035 | For each applicable candidate, SWITCHYARD shall preserve the declared end-to-end path, waits, transfers, connection protection, access/egress conditions, and reliability consequences needed to compare its network form. | NEED-010, NEED-011, CON-012; CO-SCN-001, CO-SCN-007 | Prevents a hub or feeder alternative from appearing attractive by erasing passenger or job handoffs. | must | SWITCHYARD | Direct, timed-hub, trunk-feeder, and flexible-feeder fixtures round-trip declared connection consequences and detect any omitted component. | accepted target |
| REQ-036 | SWITCHYARD shall preserve separately declared ridership/productivity, coverage, equity, accessibility, network contribution, cost, and protected-obligation dimensions and shall keep each hard or protected obligation distinguishable from preferences and optimization objectives. | NEED-013, NEED-004, CON-012; CO-SCN-007, OQ-013 | Prevents a scalar score from silently sacrificing coverage or obligations. | must | SWITCHYARD | Semantic contract fixtures swap hard, protected, soft, and objective classifications and assert no implicit category conversion. | accepted target |
| REQ-037 | Every multi-candidate service comparison shall expose the declared criteria, priority or dominance posture, per-dimension tradeoffs, unevaluated dimensions, and any applied relaxation without claiming a universal route-value score. | NEED-013, CON-012, CON-013; CO-SCN-007 | Makes the reason a high-ridership or low-ridership candidate differs reviewable. | must | SWITCHYARD | Golden comparison fixtures inspect per-dimension changes, dominance claims, missing evidence, and relaxation labels. | accepted target |
| REQ-038 | A feasible candidate shall not be labeled successful, preferred, accessible, equitable, resilient, or obligation-satisfying unless the exact declared evidence for that separate claim is present and its scope is identified. | NEED-002, NEED-010 through NEED-013, CON-001, CON-012; Outcome Taxonomy, CO-SCN-007, CO-SCN-008 | Prevents hard feasibility or throughput from masquerading as service quality or authority. | must | SWITCHYARD | Claim-integrity fixtures remove each evidence class from a feasible result and assert absence or qualification of the corresponding label. | accepted target |

### Resilience and Service-policy Authority

| ID | Requirement | Parent Need / Scenario | Rationale | Priority | Owner | Verification Method | Status |
|---|---|---|---|---|---|---|---|
| REQ-039 | A resilience comparison shall identify the exact nominal basis, disruption revision, comparison horizon, declared degradation and recovery measures, protected slack or alternatives, commitments, obligations, and permitted repair bounds. | NEED-012, CON-010, CON-015; CO-SCN-008, OQ-012 | Makes the resilience question reproducible and bounded. | must | SWITCHYARD | Completeness fixtures independently remove or mutate each resilience-basis element and assert rejection, staleness, or changed basis. | accepted target |
| REQ-040 | Every resilience result shall link nominal and disrupted outcomes and separately expose degradation, recovery posture, changed commitments, remaining conflicts, and applicable service-value tradeoffs. | NEED-012, NEED-013, CON-015; CO-SCN-008 | Prevents nominal performance from hiding who or what loses service during recovery. | must | SWITCHYARD | Missed-connection, outage, and capacity-loss fixtures inspect nominal/disrupted linkage and separate recovery fields. | accepted target |
| REQ-041 | Reserved capacity, protected slack, or alternative resources declared for recovery shall remain identifiable and shall not be represented only as unused nominal capacity or inefficiency. | NEED-012, CON-015; CO-SCN-008 | Preserves the option value that makes recovery possible. | must | SWITCHYARD | Paired candidates with identical nominal feasibility and different declared recovery reserves retain distinct, attributable posture. | accepted target |
| REQ-042 | SWITCHYARD shall preserve consumer ownership of service purposes, populations, thresholds, weights, protected obligations, topology eligibility, and acceptance decisions and shall encode none of them as universal neutral-core policy. | NEED-011, NEED-013, CON-013, CON-014; CO-SCN-007, Authority Handoffs | Keeps customization legitimate without making the engine a policy authority. | must | SWITCHYARD | Contrasting consumer fixtures and capability inspection detect any universal default or policy decision in the neutral behavior. | accepted target |
| REQ-043 | Population, activity, origin/destination, accessibility, and operator-policy inputs and diagnostics shall carry applicable provenance, permitted-use, authorization, and disclosure posture, and unauthorized outputs shall not reproduce their restricted payload. | NEED-008, NEED-010, CON-016; CO-SCN-007, OQ-014 | Extends custody protection to service-success data. | must | SWITCHYARD | Restricted and synthetic accessibility fixtures verify complete custody metadata, authorized derivation linkage, and output redaction. | accepted target |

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
| REQ-024 | Every output intended for a consumer handoff shall preserve its analytical outcome class, revision bonds, assumptions, applicability declarations, service-value and resilience posture when applicable, provenance posture, and authority disclaimer through domain rendering. | NEED-004, NEED-009 through NEED-013; Authority Handoffs | Prevents an adapter from upgrading or hiding the engine’s claim or service tradeoffs. | must | SWITCHYARD | Adapter round-trip contract tests and safety/authority review compare neutral and rendered handoff artifacts. | accepted target |
| REQ-025 | SWITCHYARD shall perform no allocation approval, dispatch, signalling, air-traffic control, operational actuation, safety certification, or regulatory-compliance decision. | CON-001; Operating Boundary | Keeps the product analytical. | must | SWITCHYARD | Interface and capability inspection confirms absence; authority-role scenario review rejects any contrary surface. | accepted target |

### Provenance and Information Handling

| ID | Requirement | Parent Need / Scenario | Rationale | Priority | Owner | Verification Method | Status |
|---|---|---|---|---|---|---|---|
| REQ-026 | Each nontrivial scenario input and validation fixture shall identify whether it is synthetic, licensed, public, restricted, or pointer-only and shall carry its source pointer, citation, license, and redistribution posture as applicable. | NEED-008, CON-009; Provenance Envelope | Preserves source custody and reproducibility. | must | SWITCHYARD | Custody-schema inspection and fixtures for each posture reject incomplete applicable metadata. | accepted target |
| REQ-027 | Generated results and diagnostics shall retain source linkage while preventing restricted or sensitive source payload, including population, activity, origin/destination, accessibility, and operator-policy material, from being copied into an output not authorized for that material. | NEED-008, CON-009, CON-016; OQ-007, OQ-014 | Explanations must not break custody boundaries. | must | SWITCHYARD | Restricted-source fixtures and output inspection verify pointer-first handling and no unauthorized payload reproduction. | accepted target |
| REQ-028 | Synthetic fixtures shall be labeled synthetic and shall not be presented as observed operator, airport, airline, infrastructure-manager, population, travel, service-policy, or standards-body data. | NEED-008; CO-SCN-001 through CO-SCN-008 | Prevents simulated evidence from becoming a factual claim. | must | SWITCHYARD | Fixture inventory inspection and generated-report review verify synthetic labeling. | accepted target |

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
| NEED-009 | REQ-001, REQ-024, REQ-029 through REQ-031 |
| NEED-010 | REQ-024, REQ-032, REQ-033, REQ-035, REQ-038, REQ-043 |
| NEED-011 | REQ-034, REQ-035, REQ-038, REQ-042 |
| NEED-012 | REQ-024, REQ-038 through REQ-041 |
| NEED-013 | REQ-024, REQ-029, REQ-036 through REQ-038, REQ-040, REQ-042 |
| CO-SCN-001 | REQ-004, REQ-009, REQ-020, REQ-021, REQ-024 through REQ-028 |
| CO-SCN-002 | REQ-004, REQ-009, REQ-020, REQ-022, REQ-024 through REQ-028 |
| CO-SCN-003 | REQ-005, REQ-011 through REQ-017, REQ-024 through REQ-028 |
| CO-SCN-004 | REQ-003, REQ-004, REQ-020, REQ-023, REQ-026, REQ-028 |
| CO-SCN-005 | REQ-002, REQ-006, REQ-007, REQ-010, REQ-026 through REQ-028 |
| CO-SCN-006 | REQ-005, REQ-013, REQ-016 through REQ-019, REQ-024, REQ-027 |
| CO-SCN-007 | REQ-024, REQ-026 through REQ-038, REQ-042, REQ-043 |
| CO-SCN-008 | REQ-005, REQ-011 through REQ-017, REQ-024, REQ-026 through REQ-028, REQ-038 through REQ-043 |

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
- [x] Current status is not overstated: WP-001 evidence remains limited to exact
  structural admission; this amendment records target WP-002 behavior only.

## Controlled Deferrals

| ID | Deferred decision | Reason | Revisit stage |
|---|---|---|---|
| DREQ-001 | Exact input, result, conflict, repair, and provenance fields and encodings. | Requires a controlled target baseline before interface shape. | Specification Baseline, then Interfaces |
| DREQ-002 | Time scales, time zones, recurrence, numeric ranges, tolerances, and ordering invariants. | Correctness-sensitive representation choice. | Specification Baseline, Design, and Code Rigor |
| DREQ-003 | Solver family, infeasibility/explanation technique, repair-search technique, and optimality proof posture. | Algorithm choice follows the product contract. | Architecture and Design |
| DREQ-004 | Concrete evaluation limits and performance targets. | No benchmark corpus or workload evidence exists yet. | Specification Baseline, Design, and Validation planning |
| DREQ-005 | Rail and aviation message formats or standards-version mappings. | Consumer-owned adapter and source-custody decision. | Interfaces with GAUGE/TARMAC evidence |
| DREQ-006 | Rust edition, MSRV, crate graph, dependencies, unsafe policy, and validation commands. | Implementation remains unauthorized. | Architecture, Design, and Code Rigor |
| DREQ-007 | Calendar model, profile completeness, civil-time boundaries, recurrence, and exceptional-period representation. | Correctness-sensitive representation and comparison choice. | Specification Baseline, Interfaces, and Design |
| DREQ-008 | Accessibility, generalized-time, wait, transfer, reliability, population, destination, and first/last-mile measures and thresholds. | Consumer policy and methodological choices require adopter evidence. | Specification Baseline, Interfaces, Design, and Validation |
| DREQ-009 | Neutral topology and connection vocabulary for direct, hub, grid, feeder, and flexible service. | Must survive rail, aviation, and job-shop neutrality checks before interface commitment. | Specification Baseline and Interfaces |
| DREQ-010 | Robustness, degradation, recovery, slack, alternative-capacity, and comparison-horizon measures. | Resilience semantics require scenario and operator evidence. | Specification Baseline, Design, and Validation |
| DREQ-011 | Route-value comparison, dominance, weighting, threshold, and protected-obligation representation. | Policy must remain consumer-owned and inspectable. | Specification Baseline, Interfaces, and Design |
| DREQ-012 | Authorization, aggregation, redaction, and disclosure rules for sensitive service-success inputs and diagnostics. | Depends on consumer context and data custody. | Interfaces and Source Plan |

## Role Review Notes

The original standard-depth review is recorded in
`signals/roles/check/switchyard-service-success-requirements-amendment-roles-check-2026-08-20.md`.
The WP-002 outcome amendment review is recorded separately in
`signals/roles/check/switchyard-wp002-candidate-outcome-requirements-roles-check-2026-08-21.md`.

| Role | Highest finding | Disposition |
|---|---|---|
| Scheduling Researcher | Applicable missing dimensions and hard obligations must not disappear into a scalar score. | resolved in REQ-029, REQ-036 through REQ-038. |
| Rail Capacity Planner | Topology comparison must preserve end-to-end connections, waits, transfers, reliability, and profile basis. | resolved in REQ-030 through REQ-035; exact representation defers to DREQ-007 through DREQ-009. |
| Aviation Slot Coordinator | New service dimensions must be optional by scenario and must not encode coordinator policy. | resolved in REQ-029, REQ-034, REQ-042, and unchanged aviation authority requirements. |
| Disruption Operations Lead | Resilience requires exact nominal/disruption bonds, visible reserves, degradation, and recovery. | resolved in REQ-039 through REQ-041 and existing repair requirements. |
| Safety and Authority Guardian | Feasible must not be labeled successful, resilient, safe, or acceptable without scoped evidence and handoff. | resolved in REQ-024, REQ-025, and REQ-038. |
| Rust Systems Engineer | Testable behavior must not select calendar, objective, graph, solver, or numeric representation. | resolved by semantic requirements and DREQ-007 through DREQ-011. |
| Scope Keeper | Accessibility and flexibility must not create forecasting, routing, or universal service policy. | resolved in REQ-032, REQ-034, REQ-042, and retained product boundary. |
| Source Custody Auditor | Sensitive population, OD, accessibility, and policy material needs authorization-aware handling. | resolved in REQ-027, REQ-033, REQ-043, and DREQ-012. |

WP-002 amendment fixed-point decision: `pass_with_risk` for the outcome
Requirements only. The standard-depth eight-role review raised no P1 blockers;
eight P2 findings are fixed in REQ-006, REQ-007, REQ-009, and REQ-010. Sixteen
P3 findings are fixed or assigned to the Specification, Interfaces, Design,
Verification, Source Plan, and WP-002 implementation gates. The Specification
Baseline outcome amendment is next and remains unopened in this pulse.

## Forward Trace

The next pulse shall amend only the affected outcome rows in
`SPECIFICATION_BASELINE.md`. Interfaces, Design, implementation, Verification,
Validation, Trace, and final WP-002 entry Review remain unopened by this
Requirements decision. No Rust change is authorized.
