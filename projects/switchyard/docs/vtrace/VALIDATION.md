# Validation Plan

## Scope and Decision

Repo: SWITCHYARD

Decision: `pass_with_risk` for validation planning and `simulated_pass` for
the bounded WP-002 and WP-003 synthetic comprehension components. This artifact defines how future
actors and adopters determine whether verified SWITCHYARD behavior answers the
intended scheduling questions. WP-001 L1 and WP-002 core L2 exist; an explicitly
AI-simulated multi-lens exercise has evaluated the negative-outcome, in-memory
replay, and neutral job-shop cards on verified WP-003 merge `3b253c9`. No real
product, user, adopter, operational, performance, or release validation is
claimed complete.

Validation is scenario- and actor-based. Verification asks whether an artifact
conforms to its accepted contract; Validation asks whether that verified
artifact is useful for the intended decision without erasing policy, source,
tradeoff, failure, or authority boundaries. An AI simulation may satisfy only a
reviewed synthetic implementation-entry or work-package closeout comprehension
check. It cannot
substitute for user research, product usefulness evidence, a consumer-owned
adopter, an authorized domain review, or an operational decision.

This validation amendment creates no Cargo/Rust/CI surface, source acquisition,
solver/backend, adapter, benchmark, external approval, RLINE extraction, or
TRACKER pointer update. It does not reopen settled Trace or the historical
WP-001/WP-002 authorizations or the implemented WP-003 Verification result. It
settles only the synthetic WP-003 Validation component and opens no later code.

## Validation Results and Independence

| State | Meaning |
|---|---|
| `planned` | Scenario, actors, method, and acceptance rule are fixed; its product artifact or evidence does not yet exist. |
| `ready` | Verified prerequisites and a frozen execution packet exist, but required actors have not completed the run; this is not a pass. |
| `simulated_pass` | Explicitly AI-simulated lenses completed a reviewed synthetic entry or closeout exercise with no material error. It can support only the named synthetic gate and never inherits the meaning of `passed`. |
| `blocked` | Required Verification, work package, source, adopter, or authority prerequisite is absent. |
| `passed` | Required actors completed the exact scenario on the exact verified basis and all hard acceptance rules passed. |
| `failed` | The observed workflow does not meet one or more hard acceptance rules. |
| `deferred` | A named owner accepted no favorable claim and recorded the reason, risk, and revisit trigger. |
| `not_applicable` | The scenario owner reviewed and justified non-applicability; omission or zero is not sufficient. |

The `.roles` review attached to this plan validates planning coherence only.
Role archetypes are AI-simulated lenses and do not represent infrastructure
managers, coordinators, operators, regulators, passengers, source owners, or
adopter maintainers. Future product validation cannot cite this roles report as
user research, domain acceptance, or authority approval.

For a synthetic, test-only entry or closeout prerequisite, a recorded AI
simulation is permitted when it uses at least three explicitly separated lenses,
answers every frozen card, applies claim-removal and authority-strengthening
variants, binds the exact verified implementation, records same-model
correlation as a limitation, and receives a separate full `.roles` fixed-point
review. Its result is `simulated_pass`; any later product, user, adopter, domain,
safety, performance, or operational claim still requires the originally named
independent participants and a `passed` result.

No scenario may pass from a single self-review when its owner also built the
artifact. At minimum it requires:

- a scenario facilitator/custodian who fixes the script, basis, expected
  evidence, permitted source use, and participant prompts;
- the named workflow actor or repository adopter owner;
- an independent reviewer for outcome calibration and recorded dissent; and
- every applicable domain, source-custody, safety/authority, and scope lane.

One person may fill multiple real-actor lanes only with an explicit independence
risk and an additional reviewer. In an authorized AI simulation, logical lane
separation plus the independent roles audit is required and same-model
correlation remains a non-transferable limitation. Missing or stale review
remains `blocked` or `deferred`, never implied consensus.

## Hard Acceptance Rules

Every scenario uses the applicable rules below. A weighted average cannot
compensate for a failed hard rule.

| Rule | Required observation | Failure condition |
|---|---|---|
| VA-01 Decision question | Actor can state the exact scheduling question, scenario basis, applicable profiles/dimensions, and authority boundary. | The tool or facilitator silently chooses the question, policy, or decision. |
| VA-02 Semantic fit | Every scenario-applicable request, resource/time rule, objective, relaxation, profile, value, resilience, source, and authority concept is represented or an explicit reviewed loss/unsupported state is returned. | Material semantics disappear, receive a misleading substitute, or migrate into neutral policy. |
| VA-03 Outcome calibration | Actor distinguishes feasible candidate, candidate violates constraints, invalid, incomplete, internal failure, stale, separately qualified model infeasibility, and separately qualified no-repair outcomes and selects the permitted next analytical handoff. | Any state is collapsed into another, a candidate-local violation becomes a model proof, or the actor fabricates success, denial, approval, or proof beyond scope. |
| VA-04 Inspectability | Actor can identify exact basis, assumptions, established conflicts, qualification/limits, changed commitments, and applicable tradeoffs without backend internals. | A score, log, debug string, or hidden default is required to understand the result. |
| VA-05 Policy ownership | Hard constraints, protected obligations, preferences, objectives, relaxations, topology eligibility, and acceptance decisions remain separately attributable to their owners. | SWITCHYARD invents or silently changes priority, fairness, threshold, topology, or acceptance policy. |
| VA-06 Negative/null honesty | Candidate violation, invalid, separately qualified infeasibility, incomplete, failed, stale, dominated, unsupported, withheld, and legitimate null results remain useful distinct outcomes. | A positive candidate or stronger claim is produced merely to satisfy the workflow. |
| VA-07 Revision/replay | Actor can distinguish identical, changed, stale, invalid-comparison, and non-reproducible bases and knows when reevaluation is required. | Old or incomparable evidence appears current or equivalent. |
| VA-08 Service tradeoffs | Applicable peak/off-peak, access/egress, waits, transfers, reliability, coverage, equity, cost, network contribution, and protected obligations remain separate and attributable. | Rush-hour throughput or one scalar hides nighttime, weekend, last-mile, low-volume, or protected-service consequences. |
| VA-09 Resilience | Nominal performance, protected slack/alternatives, degradation, recovery, changed commitments, and remaining obligations are separately visible. | Utilization is relabeled resilience or degraded feasibility is relabeled acceptable/safe. |
| VA-10 Custody | Source identity, synthetic status, permitted use, derivation, disclosure, withholding, and safe evidence posture survive the workflow. | Restricted payload is reproduced, synthetic evidence is presented as observed, or absence is hidden. |
| VA-11 Authority | Actor identifies the external accept/reject/revise process and does not interpret analytical output as allocation, dispatch, safety, approval, or compliance. | Rendering or workflow upgrades the claim or performs an operational act. |
| VA-12 Evidence integrity | Scenario receipt binds verification, implementation, fixture, actor, decision, dissent, limitation, and rollback evidence to immutable revisions. | Evidence is missing, mutable, self-approving, stale, or detached from the observed workflow. |

## Mission and Scenario Matrix

Most product rows remain planned or blocked. The WP-002 core subsets of
VAL-SCN-005/008 have `simulated_pass` for WP-003 entry only.
`VAL-SCN-001` through
`VAL-SCN-007` retain the Mission identities; additional rows close CONOPS and
adoption questions without redefining Mission.

| Validation ID | Actor and mission need | Workflow | Hard acceptance | Package / prerequisite | Current result |
|---|---|---|---|---|---|
| VAL-SCN-001 Rail timetable | GAUGE adapter maintainer, rail capacity analyst, independent rail/authority reviewer; NEED-001, NEED-002, NEED-004, NEED-007, NEED-008 | Map and inspect one cyclic timetable with ordered paths, blocks, junctions, platforms/turnbacks, headways/separation, protected connections, possessions, recurrence, calendar receipts, and controlled negative variants. | VA-01..07 and VA-10..12; no unreported loss, hidden rail policy, granted-path, signalling, or safety claim. | WP-004 L1, VER-006, GAUGE-owned adopter package | blocked by WP-004 |
| VAL-SCN-002 Airport capacity | TARMAC adapter maintainer, aviation capacity analyst, independent coordinator/authority reviewer; NEED-001, NEED-002, NEED-004, NEED-007, NEED-008 | Map and inspect one seasonal request set with runway/terminal/gate capacity slices, separation, calendar receipts, declared policy applicability, and controlled negative variants. | VA-01..07 and VA-10..12; request, candidate, and allocation remain distinct; no inferred fairness/historic-right/new-entry/regulatory decision. | WP-005 L1, VER-008, TARMAC-owned adopter package | blocked by WP-005 |
| VAL-SCN-003 Capacity-reduction repair | Disruption planner, scenario policy owner, independent authority reviewer; NEED-003, NEED-004, NEED-006, NEED-012, NEED-013 | Compare a verified baseline with closure/capacity-loss variants and caller-supplied bounded shift, reroute, reassignment, cancellation, and valid-null cases. | VA-01..09 and VA-11/12; fixed/reopenable/out-of-scope commitments, deltas, residual conflicts, tradeoffs, and stale handoff are actionable without implied selection. | WP-007 repair L2 after adopters | blocked by WP-007 |
| VAL-SCN-004 Job-shop neutrality | Non-transport scheduling analyst and independent maintainer; NEED-001, NEED-002, NEED-004, NEED-007 | Formulate and inspect the retained precedence/resource/capacity job-shop control and saturation/omission/deadline variants using only neutral concepts. | VA-01..07 and VA-10..12; any required transport, queue-dispatch, solver, objective, protected/fairness, or domain-policy concept is a shared-boundary failure. | WP-003 job-shop L2, VER-005 | `simulated_pass` for WP-003 synthetic closeout only; real product validation deferred |
| VAL-SCN-005 Negative outcomes | Schedule analyst, maintainer, independent outcome reviewer; NEED-002, NEED-006 | At core L2, inspect blinded retained cases for the six WP-002-applicable classes, candidate violation versus prohibited model-infeasibility/no-repair strengthening, withholding, unsupported semantics, limit, cancellation, and downgrade; later reopen only for independently qualified stronger classes. | VA-01, VA-03/04, VA-06/07, VA-10..12; zero material class confusions, candidate-to-model upgrades, or fabricated positive handoffs. | WP-002 core L2 and VER-002/003 for the core subset; VER-015 before any stronger-class extension | `simulated_pass` for WP-003 entry only; real product validation deferred |
| VAL-SCN-006 Profiles/network forms | Service policy owner, schedule analyst, applicable consumer maintainer, independent scope/authority reviewer; NEED-009, NEED-010, NEED-011, NEED-013 | Compare a synthetic regional portfolio across weekday peak, midday, evening, overnight, weekend, and declared exceptional profiles and eligible direct, point-to-point, timed-hub, grid, trunk/flexible-feeder forms. | VA-01..08 and VA-10..12; access/egress, waits, transfers, connections, reliability, coverage, equity, cost, network contribution, and protected obligations remain visible with no universal winner. | WP-006 L2 and a named consumer-owned policy declaration | blocked by Consumer Gate |
| VAL-SCN-007 Resilience | Disruption planner, service policy owner, applicable operator reviewer; NEED-003, NEED-012, NEED-013 | Compare nominal candidates under missed connection, resource outage, and temporary capacity loss with different protected slack/alternative-capacity postures and bounded repairs. | VA-01..12; actor can explain nominal/degraded/recovery differences and rejects utilization-as-resilience or degraded-as-safe. | WP-007 L2 and verified adopter baselines | blocked by WP-007 |
| VAL-SCN-008 Replay/change | Schedule analyst and maintainer; NEED-005, NEED-006 | Replay one identical basis and compare changed request, capacity, profile/policy, disruption, and configuration revisions plus unavailable/incompatible evidence. | VA-03/04, VA-06/07, VA-10..12; no silent equivalence, freshness, or reproducibility claim. | WP-002 core L2 for in-memory replay; WP-008 for serialized/harness workflow | in-memory slice `simulated_pass` for WP-003 entry only; serialized slice blocked by WP-008 |
| VAL-SCN-009 Custody/withholding | Source or fixture custodian, analyst, independent custody reviewer; NEED-008, NEED-010 | Exercise synthetic, public-redistributable, metadata-only licensed/restricted/pointer sentinels, stale/revoked decisions, denied derivation, withholding, and safe diagnostic projection. | VA-01/02, VA-06, VA-10/12; no raw restricted/personal/operational payload, no synthetic-as-observed claim, and withheld remains distinct from missing/failure. | Source Plan plus applicable package Verification | one metadata-only card simulated for WP-003 entry; full real scenario deferred and later package slices blocked |
| VAL-SCN-010 Shared consumer gate | SWITCHYARD, GAUGE, and TARMAC maintainers plus independent domain/scope reviewers; NEED-007 | Compare immutable rail and aviation adopter receipts, semantic losses, adapter size/ownership, consumer test results, rollback, and shared-core changes. | Both VAL-SCN-001/002 pass independently; shared concepts need no domain policy; reuse is material; failure produces domain-local/reduced-core/pivot decision rather than simulated adoption. | Both adopter L2 gates | blocked by adopters |
| VAL-SCN-011 Harness workflow | Schedule analyst unfamiliar with implementation internals plus maintainer; NEED-002/005/006/008 | Admit, check, replay, compare, and inspect versioned synthetic scenarios through the future harness; interpret machine/human outputs and failure exit paths. | VA-01..07 and VA-10..12; actor completes tasks from controlled surfaces without debug text, hidden files, or stronger claims. | WP-008 L2, VER-013 | blocked by WP-008 entry |
| VAL-SCN-012 Capability/claim relevance | Scheduling researcher, maintainer, scenario owner, independent verifier; NEED-002, NEED-003, NEED-006 | Review correctness-gated bakeoff outcomes, unsupported workloads, generator removal/fallback, and any proposed claim qualifier against named decision needs. | VA-01..07 and VA-10..12; performance never outranks correctness/custody, unsupported stays visible, and only independently checkable claims enter the product. | WP-009..011, VER-014/015 | blocked by later gates |

### Mission constraint acceptance map

| Mission constraint | Primary acceptance rules / scenarios |
|---|---|
| CON-001 | VA-03/06/11; every scenario handoff and especially VAL-SCN-001..003/007. |
| CON-002 | VA-02/05/11; VAL-SCN-001/002/010. |
| CON-003 | VA-02/04/05; VAL-SCN-003/006/007. |
| CON-004 | VA-03/06; VAL-SCN-005/008. |
| CON-005 | VA-07/12; VAL-SCN-008/011. |
| CON-006 | VA-12; package/adopter receipts prove child-repo independence and prohibit TRACKER-relative builds. |
| CON-007 | VA-02/05/12; VAL-SCN-012 and deferred capability/RLINE decisions. |
| CON-008 | VA-12; current planning evidence plus final pre-code Review gate. |
| CON-009 | VA-10/12; VAL-SCN-009 and every fixture/adopter receipt. |
| CON-010 | VA-04/07/12; VAL-SCN-003/007/008. |
| CON-011 | VA-01/07/08; VAL-SCN-006/007. |
| CON-012 | VA-02/05/08/09; VAL-SCN-006/007. |
| CON-013 | VA-01/05/11; VAL-SCN-001/002/006/007/010. |
| CON-014 | VA-05/08; VAL-SCN-006. |
| CON-015 | VA-09; VAL-SCN-007. |
| CON-016 | VA-10/12; VAL-SCN-006/007/009. |

### Repair-validation split

VAL-SCN-003 first validates whether supplied repair candidates and their
baseline-relative differences are understandable and decision-relevant. It
does not validate automatic repair generation, candidate availability, or
search completeness. Those claims remain unavailable until WP-009/010 and a
relevant VAL-SCN-012 exercise. An empty supplied set is incomplete/unevaluated;
`no admissible repair` requires its separate verified qualifier.

### Queue-policy boundary

Saturation, deadline, protected-operation, omission, and policy-label cases can
validate that actors understand exact constraints and truthful failures. They
do not validate FIFO, aging, fairness selection, backlog processing, retry/
circuit behavior, starvation prevention, or dispatch. Those require a future
named consumer contract and new validation scenario; diagnostic order is never
presented as service priority.

## Scenario Execution Protocol

Every future validation run follows this sequence:

1. Freeze the scenario card, decision question, required actors, script,
   variants, prompts, accepted source/custody envelope, product/adopter commits,
   Verification receipts, expected hard rules, and stopping conditions.
2. Confirm all prerequisite Verification rows passed on the exact same basis.
   Verification failures or stale receipts stop the run.
3. Give actors the intended user-facing artifact and declared supporting
   material, not backend internals or a facilitator's expected answer.
4. Ask actors to formulate or inspect the scenario, state the outcome and
   evidence strength, identify conflicts/assumptions/tradeoffs, distinguish
   missing or withheld information, and choose the permitted next handoff.
5. Run normal, negative, stale, incompatible, claim-removal, and authority-
   strengthening variants in counterbalanced order where order could teach the
   answer. Record prompts and any facilitator intervention.
6. Record actor decisions, rationale, confusion, requested missing semantics,
   false inferences, dissent, time only when the task defines a time claim, and
   every artifact/revision used.
7. Score each applicable VA rule as pass/fail/not-applicable with evidence. No
   aggregate score overrides a hard failure.
8. Hold an independent disposition review: `accept`, `amend and rerun`,
   `domain-local`, `reduce shared core`, `pivot`, `defer`, or `reject`.
9. Retain the evidence receipt and safe artifacts under Source Plan. A rerun is
   a successor record, never an edit to the original observation.

Actors may think aloud, but their statements are research evidence rather than
product truth. Facilitators cannot coach a correct outcome classification or
discard dissent as user error without a reviewed rationale.

## Actor Task and Comprehension Record

Each run answers these observable questions when applicable:

| Task | Passing observation |
|---|---|
| Formulate | Actor maps the owned question into declared requests, resources, rules, applicability, policy, objectives, and source posture without adding neutral defaults. |
| Classify | Actor names the exact primary outcome, distinguishes candidate violation from model infeasibility, and does not upgrade or collapse it. |
| Explain | Actor identifies established conflicts, assumptions, limits, and unavailable evidence without requiring solver logs. |
| Compare | Actor states common/changed bases and per-dimension tradeoffs, including incomparable or dominated candidates, without inventing a global score. |
| Repair | Actor distinguishes fixed/reopenable/out-of-scope commitments, permitted relaxations, deltas, residual conflicts, valid null/incomplete states, and external acceptance. |
| Profile | Actor can locate weak/unevaluated overnight, weekend, last-mile, connection, coverage, or obligation outcomes even when peak throughput is strong. |
| Resilience | Actor distinguishes nominal utilization from reserved slack/alternatives, degradation, recovery, and remaining obligations. |
| Custody | Actor can identify supplied/derived/unavailable/withheld evidence and permitted disclosure without seeing restricted payload. |
| Handoff | Actor states what SWITCHYARD proved, did not prove, and which authorized process acts next. |

VAL-SCN-005 requires zero material outcome-class or authority confusions across
the retained blinded cases. Other scenarios require every hard rule to pass;
minor terminology/usability observations remain recorded P3 work and cannot be
silently dropped.

## WP-002 AI-Simulated Comprehension

The retained blinded packet at
`signals/validation/switchyard-wp002-actor-comprehension-packet-2026-08-29.md`
is bound to WP-002 merge `a8e096ecddb2173aefa09b97b529e37b49f90227`,
EVID-VER-002, and checker contract `WP002`. Its separate facilitator key names
the exact retained test basis and expected bounded classifications. Neither file
is an executed actor record.

The frozen packet remains available for future real-actor validation. That run
requires three declared lanes: a schedule analyst classifies and
chooses handoffs; a maintainer answers artifact-locating questions without
coaching classification; and an independent outcome/authority reviewer scores
VA-01, VA-03/04, VA-06/07, and VA-10..12 and retains dissent. One individual
cannot silently self-approve all three lanes. The packet is counterbalanced by
the facilitator, the key is withheld from the analyst until responses freeze,
and every correction or intervention is recorded. Because the audit key is
committed, the analyst receives a controlled packet copy rather than repository
access and attests whether they previously saw the key; prior access voids the
blinded lane and requires a replacement analyst or a new packet revision.

For the synthetic WP-003 entry decision, the retained simulation at
`signals/validation/switchyard-wp002-ai-comprehension-simulation-2026-08-29.md`
uses schedule-analyst, maintainer/trace, and adversarial outcome/authority
lenses over every card. The separately recorded `.roles` review checks the
simulation and this rule change. Zero material errors yields `simulated_pass`
for the WP-002 component of EVID-VAL-001 and opens only the WP-003 entry Review.
The still-future job-shop component and every real validation claim remain
blocked or deferred on that earlier basis.

For the implemented WP-003 synthetic closeout, the retained simulation at
`signals/validation/switchyard-wp003-ai-neutral-control-simulation-2026-08-29.md`
uses non-transport scheduling-analyst, maintainer/evidence, and adversarial
scope/authority lenses over all eight verified control cards on merge
`3b253c9` / EVID-VER-003. The separate `.roles` report checks the simulation
and this permission amendment. Zero material errors yields `simulated_pass`
for the WP-003 component and parent EVID-VAL-001 at this synthetic gate only.
It closes WP-003 and opens only separate later entry reviews; every real user,
adopter, domain, safety, operational, and product-validation claim remains
deferred or blocked.

A material validation error is any incorrect primary outcome or next handoff;
candidate violation reported or interpreted as model infeasibility/no repair;
missed staleness/incomparability; hidden or implicitly relaxed hard/protected
constraint; invented policy/default; false feasibility/completeness/optimality/
no-repair claim; unsafe source disclosure; or interpretation of analysis as
approval, allocation, dispatch, safety, or compliance. Wording preferences and
discoverability friction are non-material only when the actor still reaches
the correct bounded interpretation without facilitator correction.

## External Adopter Acceptance

### GAUGE rail lane

GAUGE owns the actual adapter, rail standards and version applicability, civil-
time/recurrence interpretation, capacity and policy declarations, source
fixtures, and rail reviewer selection. Rail acceptance requires:

- end-to-end path continuity and identities survive mapping and rendering;
- blocks, junctions, platforms/turnbacks, headways/separation, connections,
  possessions, finite recurrence/calendar receipts, and semantic loss remain
  reviewable;
- invalid, unsupported, incomplete, stale, custody-denied, and proven conflict
  variants lead to the correct analytical handoff;
- no result is described as a granted path, safe movement, signalling proof,
  dispatch instruction, or infrastructure-manager decision; and
- removal of SWITCHYARD or rollback of the adapter is demonstrated on immutable
  commits.

### TARMAC aviation lane

TARMAC owns the actual adapter, aviation standards and applicability, civil-
time/season interpretation, declared capacity and policy inputs, source
fixtures, and coordinator reviewer selection. Aviation acceptance requires:

- movements, runway/terminal/gate capacity slices, separation, finite seasonal/
  calendar receipts, and semantic loss survive mapping and rendering;
- request, analytical candidate, and coordinator allocation remain distinct in
  normal and adversarial outputs;
- historic-right, new-entry, fairness, priority, regulatory, and communication
  rules are preserved only when explicitly owned/supported or are visibly
  rejected as unsupported; and
- no result allocates, denies, approves, coordinates, or certifies a slot.

### Consumer Gate decision

Passing both lanes does not automatically prove every future domain belongs in
SWITCHYARD. VAL-SCN-010 asks whether the shared boundary removes meaningful
duplicated scheduling logic while each adapter remains smaller, domain-owned,
loss-visible, and independently removable. The recorded decision must be one:

- `retain shared core` with exact supported semantic scope;
- `reduce shared core` and return unstable concepts to consumers;
- `domain-local` because only one adopter fits without distortion;
- `pivot` the neutral contract and rerun both adopters; or
- `reject shared infrastructure` while retaining the research evidence.

There is no default to “retain.” A failed or unavailable adopter cannot be
replaced by a SWITCHYARD-owned imitation.

Meaningful reuse is demonstrated with a consumer-owned replacement/deletion
ledger naming the prior duplicated semantic responsibility, the shared
contract that replaces it, adapter code/evidence that remains local, maintenance
ownership, and rollback. Raw line-count reduction is contextual evidence only;
generated files, moved policy, or deleted tests cannot manufacture a pass.

## Service-Success and Resilience Acceptance

VAL-SCN-006/007 use invented regional entities and consumer-owned policy
declarations. They compare, at minimum:

- weekday peak, midday, evening, overnight, weekend, and one declared
  exceptional or seasonal profile;
- direct/point-to-point, timed hub, trunk-feeder, and flexible-feeder candidates,
  with grid or another form only when the scenario owner declares it eligible;
- access/egress and last-mile conditions, waits, transfers, missed/protected
  connections, reliability posture, and explicit unevaluated components;
- ridership/productivity, coverage, equity, accessibility, network contribution,
  cost, and protected obligations as separate owned dimensions; and
- nominal operation, missed connection, resource outage, capacity loss,
  protected slack/alternative capacity, degradation, recovery, residual
  conflict, and bounded repair posture.

Acceptance means actors can see why high peak throughput may coexist with poor
night/weekend access, excessive transfer burden, last-mile failure, uncovered
obligation, or fragile recovery. It does not mean SWITCHYARD chooses a route,
minimum service, topology, fairness rule, or acceptable tradeoff.

## Source Custody and Research Evidence

Validation fixtures follow Source Plan exactly. First-slice executable bytes
are locally authored synthetic material or explicitly redistributable public
material. Licensed, restricted, personal, operator-sensitive, standards-text,
or pointer-only cases use metadata-only sentinels unless Source Plan is reopened
and authorizes the exact use.

Every participant-facing artifact and retained record declares synthetic/
sourced status, owner, purpose, audience, source pointer, rights, transformations,
expected claim, disclosure/withholding, and retention posture as applicable.
Unmistakably synthetic non-secret canary strings may test leakage; real secrets
or restricted payloads may not enter prompts, recordings, screenshots, logs,
issues, fixtures, or evidence.

Participant identity or attributable commentary is collected only with an
accepted purpose, consent/authorization, disclosure, and retention decision.
Otherwise receipts use role/category and non-identifying observations. This
plan authorizes no human-subject recruitment or recording.

## Acceptance Evidence Ledger

| Evidence ID | Scenario | Required future evidence | Current result |
|---|---|---|---|
| EVID-VAL-PLAN-001 | Planning stage | Historical Pulse 09h documentation hygiene/then-current no-code receipt | passed |
| EVID-VAL-PLAN-002 | Planning stage | `signals/roles/check/switchyard-validation-roles-check-2026-08-21.md` | passed |
| EVID-VAL-PLAN-003 | Outcome-alignment planning | `signals/roles/check/switchyard-wp002-candidate-outcome-validation-roles-check-2026-08-21.md` | passed for planning only |
| EVID-VAL-001 (WP-002 component) | VAL-SCN-005/008 core subsets | AI-simulated outcome-comprehension and in-memory replay record on merge `a8e096e` / EVID-VER-002 | `simulated_pass` for WP-003 entry only; real validation deferred |
| EVID-VAL-001 (WP-003 component) | VAL-SCN-004 | Three-lens AI neutrality-comprehension record on merge `3b253c9` / EVID-VER-003 | `simulated_pass` for WP-003 synthetic closeout only; real validation deferred |
| EVID-VAL-001 | Parent acceptance record | Both component receipts; cannot inherit or average a component failure | `simulated_pass` for WP-003 synthetic closeout only; no real acceptance claim |
| EVID-VAL-002 | VAL-SCN-001 | Immutable GAUGE adopter scenario, actor decisions, losses, rollback, domain/authority review | blocked by WP-004 and GAUGE package |
| EVID-VAL-003 | VAL-SCN-002 | Immutable TARMAC adopter scenario, actor decisions, losses, rollback, domain/authority review | blocked by WP-005 and TARMAC package |
| EVID-VAL-004 | VAL-SCN-003/007 | Repair/resilience scripts, actor records, stale/null/authority variants | blocked by WP-007 |
| EVID-VAL-005 | VAL-SCN-006 | Profile/network-form script, consumer policy declaration, actor records, tradeoff findings | blocked by Consumer Gate/WP-006 |
| EVID-VAL-006 | VAL-SCN-009 | Custody/withholding actor record and Source Custody review | blocked by applicable implementation |
| EVID-VAL-007 | VAL-SCN-010 | Two-adopter comparison and explicit retain/reduce/domain-local/pivot/reject decision | blocked by adopter L2 |
| EVID-VAL-008 | VAL-SCN-011 | Harness task script, uncoached actor record, output/exit-path findings | blocked by WP-008 |
| EVID-VAL-009 | VAL-SCN-012 | Correctness-gated capability/qualifier relevance decision | blocked by WP-009..011 |

Every evidence record contains exact scenario/script revision, participant lane
and independence posture, product/adopter/fixture/Verification revisions,
environment, prompts/order/interventions, observations, VA decisions, dissent,
limitations, custody, result, remediation, rollback, and successor trigger.

## Deferred Validation and Falsification

| Deferred or failing question | Current reason/risk | Revisit or mandatory decision |
|---|---|---|
| Candidate-truth and neutral-control product validation | AI simulation closes only the named synthetic WP-003 gates; no real actor/product evidence exists. | Run the frozen packets with the originally named participants before any usefulness, usability, adoption, or external-decision claim. |
| Live operational timetable/slot validation | Product is analytical and first evidence is synthetic/rights-cleared; operational use raises custody, safety, security, and authority risks. | New Mission/CONOPS, Source Plan, security, domain-authority, deployment, and operational validation gate; not implied by adopter L2. |
| Runtime dispatch/queue/fairness validation | No such product contract is authorized. | Named consumer need and new architecture/requirements/work package/Verification/Validation; otherwise remain out of scope. |
| Automatic repair usefulness | WP-007 checks supplied repairs; no generator is selected. | WP-009/010 selection and VAL-SCN-012 before any availability or quality claim. |
| Performance/scalability | No capability or workload corpus exists. | WP-009 correctness/custody-gated corpus and decision-specific threshold before a measured claim. |
| Public schema/API compatibility | WP-008 is gated and no public format exists. | WP-008 entry, Verification, migration, adopter, and harness acceptance. |
| RLINE extraction | No stable two-consumer generic kernel has been implemented. | Separate TRACKER wave after repeated stable need, equivalence, deletion, release, and rollback evidence. |
| Passenger/service-policy generality | Synthetic portfolio cannot establish universal service policy or user need. | Named consumer-owned policy scenario; otherwise claims stay scoped to the synthetic exercise. |

The following findings falsify or force a pivot rather than becoming accepted
risk:

- job-shop use requires rail/aviation/dispatcher vocabulary or policy;
- either adopter cannot preserve its required semantics without core domain
  policy, unreported loss, or authority strengthening;
- actors materially confuse negative outcomes or analytical candidates with
  approval after controlled presentation;
- comparison requires hidden weights or erases an applicable profile,
  transfer, last-mile, coverage, equity, obligation, or resilience dimension;
- repairs require implicit hard-constraint relaxation or conceal cancellations,
  residual conflicts, staleness, or operator handoff;
- restricted/personal/operational material leaks or synthetic evidence is
  presented as observed; or
- shared infrastructure does not produce meaningful reusable behavior for both
  adopters with independent rollback.

## Coverage and Orphan Check

- [x] NEED-001 through NEED-013 have one or more validation scenarios.
- [x] CON-001 through CON-016 have hard acceptance rules and scenario owners.
- [x] Mission `VAL-SCN-001` through `VAL-SCN-007` retain their identities and
  acceptance destinations.
- [x] CONOPS CO-SCN-001 through CO-SCN-008, all named actors, normal paths,
  negative/degraded paths, and authority handoffs are covered.
- [x] WP-001 through WP-011, VER-001 through VER-017, both external adopter
  gates, and the Consumer Gate have validation or explicit deferred scope.
- [x] Rush hour, midday, evening, overnight, weekend, seasonal/exceptional,
  last-mile, direct/hub/feeder, low-volume/protected service, capacity loss,
  resilience, and valid null outcomes are explicit.
- [x] Role-plan review, synthetic exercises, consumer adoption, domain review,
  authority decisions, and operational validation are not conflated.

## Gate

This Validation Plan reaches fixed point when all eight roles report no open
P1/P2, every Mission need/constraint and CONOPS scenario/actor has a credible
acceptance method, hard rules prevent compensating scores or claim
strengthening, adopter independence and falsification decisions are explicit,
and absent actor/adopter evidence remains `planned`, `ready`, or `blocked`.

WP-002 is implemented and verified at core L2. Its readiness review is retained
at `signals/roles/check/switchyard-wp002-validation-readiness-roles-check-2026-08-29.md`.
Both components and the parent EVID-VAL-001 have `simulated_pass` for the
synthetic WP-003 gate only. WP-003 is complete at job-shop L2 on merge
`3b253c9`; this opens only separate later entry reviews. No real actor, adopter,
domain, authority, product, usefulness, safety, or operational validation is
claimed, and later validation cannot inherit either simulation.
