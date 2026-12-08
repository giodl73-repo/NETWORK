# Design

## Scope and Status

Repo: SWITCHYARD

Design status: accepted target design. WP-001 exact admission is implemented at
L1; the WP-002 checker/result design remains unimplemented.

This artifact selects the neutral scheduling semantics, invariants, checking
pipeline, comparison and repair posture, and capability-evaluation plan that
future Rust code must implement. It does not select a solver product,
dependency, Rust edition, MSRV, crate graph, public API, serialization, CLI,
deployment, performance threshold, or standards version. Those remain governed
by Code Rigor and the pre-code proof plan.

Design evidence includes the settled Specification, Architecture, Interfaces,
and the nineteen-source scheduling algorithm/proof literature review at
`signals/discover/literature/scheduling-algorithm-and-proof-strategy-literature-2026-08-21.md`.

## Design Thesis

SWITCHYARD owns a small exact neutral model and a deterministic candidate
checker. Candidate generators are replaceable and earn adoption by capability,
evidence strength, and workload results. No backend vocabulary, heuristic score,
timeout, or lack of candidate becomes product truth without the engine-owned
checker and outcome mapper.

The first implementation value is therefore not “the optimizer.” It is the
ability to admit one exact scheduling question, check a concrete candidate,
report violated neutral constraints, preserve revision/custody/authority
semantics, and replay the result.

## Design Decisions

| ID | Decision | Rationale and consequence |
|---|---|---|
| DES-001 | Use scenario-local integer ticks for hard-feasibility time. | Exact ordering and arithmetic avoid floating tolerance in feasibility; adapters retain civil-time transformation receipts. |
| DES-002 | Model occupied intervals as half-open `[start, end)`. | Adjacent use at the same tick is non-overlapping; required separation/headway is always an explicit constraint. |
| DES-003 | Expand recurrence and calendar rules into a finite, bonded evaluation horizon before neutral admission. | The engine evaluates exact occurrences and exceptions, while calendar/civil-time policy remains adapter-owned. |
| DES-004 | Use exact scaled integers for hard-capacity quantities and hard thresholds. | Units and scale are declared and checked at admission; floating or approximate analytics cannot silently become hard constraints. |
| DES-005 | Keep a closed first-baseline neutral constraint vocabulary with explicit unsupported status. | Prevents backends and adapters from inventing semantics; extension requires interface change control. |
| DES-006 | Make the deterministic candidate checker independent of candidate generation. | Every complete supplied candidate can be classified as satisfying or violating the exact hard basis under one engine-owned posture regardless of backend; neither result establishes model infeasibility. |
| DES-007 | Treat infeasibility, bounded-null, minimality, bounds, and optimality as claim-specific evidence. | If required evidence cannot be checked, the stronger claim is unavailable rather than inferred from search. |
| DES-008 | Compare objectives as typed vectors under consumer-declared lexicographic, threshold/epsilon, Pareto, or explicitly normalized within-tier weighting posture. | No universal weighted score or hidden tie-break decides service policy. |
| DES-009 | Implement repair as immutable baseline-relative neighborhood exploration with complete commitment lineage. | Bounded changes remain reviewable; the baseline is never mutated and every candidate is rechecked. |
| DES-010 | Evaluate profiles separately before any aggregate. | Peak, midday, evening, overnight, weekend, seasonal, and exceptional outcomes cannot hide one another. |
| DES-011 | Evaluate resilience as paired nominal/disrupted bases plus declared measures and repair bounds. | Nominal utilization, reserve, degradation, recovery, and acceptance remain distinct. |
| DES-012 | Use stable total ordering only for reproducibility and presentation unless a consumer declares it as policy. | Deterministic output cannot become an undocumented preference. |
| DES-013 | Select no solver product before a workload- and evidence-based capability bakeoff. | CP/SAT-style, MILP/network, hybrid/decomposition, and neighborhood capabilities remain candidates, not commitments. |
| DES-014 | Keep artifacts immutable; controlled normalization, migration, derivation, and projection create new bonded artifacts. | Replay and custody can distinguish original, normalized, migrated, and redacted evidence. |
| DES-015 | Fail closed on arithmetic overflow, unresolved references, custody denial, contract mismatch, and unsupported required semantics. | Partial interpretation never becomes a schedule conclusion. |

## Neutral Semantic Model

These are logical records. Code Rigor and implementation planning will decide
Rust types and physical package boundaries.

### Identity and revision

Every entity has an opaque consumer or engine identity, declaring namespace/
owner, immutable revision, artifact kind, and complete parent bonds. Identity
comparison uses the full declaring scope, never display text. Content-derived
bonds may be used later, but the digest algorithm and encoding remain Code
Rigor decisions.

### Time domain

One accepted scenario uses one neutral time domain:

- an adapter-declared source domain and transformation receipt;
- a scenario-local origin;
- one exact tick scale sufficient for all accepted hard constraints;
- a finite inclusive lower and exclusive upper horizon bound; and
- an exception/ambiguity record for every civil-time or calendar transformation.

Neutral time values are integer tick offsets from the local origin. Durations
used for occupied operations are positive; zero-duration markers are allowed
only when declared as non-occupying events. Addition, subtraction, comparison,
and scaling must be checked for representability. Input conversion overflow or
inexact hard-bound conversion is invalid input; internal arithmetic overflow is
an internal failure.

First-baseline operations are non-preemptive. A consumer may represent a
preemptible activity only as explicitly ordered, separately identified segments
with declared split semantics and a loss receipt. The neutral engine neither
chooses split points nor infers that an operation may be interrupted.

Intervals are half-open. Two occupancies ending and starting at the same tick do
not overlap. Headway, setup, clearance, turnaround, transfer, or separation time
is represented by an explicit lower/upper temporal relation or resource rule;
it is never inferred from interval convention.

Recurrence is not evaluated symbolically in the first baseline. The adapter
expands occurrences and exceptions for the finite horizon, retains occurrence-
to-pattern lineage, and supplies a loss/coverage receipt. An incomplete or
ambiguous expansion is invalid for a question that requires it.

### Exact quantities and measured values

Hard resource usage, capacity, lags, thresholds, and change bounds use integers
under a declared unit and scale. Values with different unit/scale identities are
not comparable until a checked adapter-owned conversion creates a new value and
receipt.

Hard capacities and demands are nonnegative. Signed lags and tick offsets are
allowed. Every intermediate sum, difference, product used for scaling, and
event-sweep accumulation is checked before use; no wrap, saturation, floating
fallback, or tolerance repair is permitted.

Service, accessibility, cost, reliability, and resilience measurements carry
value posture, unit/interpretation, direction of preference, method, precision/
uncertainty, owner, and revision. Supplied or approximate measurements may be
compared as declared analytics but cannot enter hard-feasibility arithmetic
unless converted to an exact accepted integer constraint with explicit owner.

### Core entities

| Entity | Required neutral meaning | Forbidden inference |
|---|---|---|
| Request | One requested job/path/service identity with admissible alternatives and commitment posture. | Priority, approval, demand, or public-service value. |
| Operation | One schedulable occurrence with duration, temporal bounds, precedence/path position, and resource requirements. | Train movement, flight, crew duty, or manufacturing semantics. |
| Alternative | One consumer-declared selectable operation/resource/path arrangement within an eligibility group. | Default topology or preference among alternatives. |
| Resource | One capacity-bearing identity with declared dimensions and availability/capacity profiles. | Infrastructure ownership, safety, or allocation authority. |
| Requirement | Resource demand over an operation or declared subinterval, including alternative resource eligibility. | Automatic reassignment permission. |
| Constraint | One typed hard/protected/soft/objective/relaxation/uncertainty declaration over referenced entities. | Category conversion or domain policy. |
| Commitment | A baseline-relative item classified fixed, reopenable within bounds, outside scope, changed, removed permissibly, or newly proposed. | Operational acceptance. |
| Candidate | Complete selected alternatives, schedule values, assignments, lineage, and claims sufficient for independent checking. | Preference, optimality, safety, publication, or allocation. |

### First-baseline hard-constraint vocabulary

| Constraint family | Neutral semantics | Checker obligation |
|---|---|---|
| Domain/range | Value or selection lies in an exact admitted finite domain. | Check membership and representability. |
| Selection | Exactly, at-most, or at-least a declared count of alternatives is selected. | Count only declared eligible members. |
| Precedence/path order | Successor start/end differs from predecessor start/end by declared minimum/maximum lag. | Check every ordered edge and preserve repeated nodes/operations. |
| Time window | Start, end, or event lies within declared half-open/closed bounds as specified by the neutral relation. | Check exact integer bounds. |
| Exclusive resource | At most one declared occupancy uses the resource at a tick, subject to explicit separation relations. | Sweep all half-open intervals with deterministic equal-tick event order. |
| Cumulative resource | Sum of active exact demands does not exceed the declared exact capacity profile. | Sweep every capacity/demand boundary and report contributors. |
| Window quota | Count or exact quantity across a declared interval/window does not exceed or fall below a declared bound. | Evaluate each explicitly supplied window and contributors. |
| Coupled choice | Declared selections/assignments occur together or exclude one another. | Check the declared relation without domain interpretation. |
| Guarded constraint | Another admitted constraint is active exactly under a declared selection/assignment condition. | Evaluate the guard first and then the unchanged underlying constraint; never infer a guard. |
| Protected connection/obligation | A declared temporal/resource/value threshold is hard or protected under the accepted category. | Check hard posture; preserve protected posture and any permitted relaxation separately. |

The vocabulary represents resource/time logic, not rail or aviation standards.
An adapter that cannot express a required rule without semantic loss returns
unsupported rather than embedding an opaque backend-only constraint. Adding a
new family is an Interfaces and change-control event.

Transition eligibility, direction/class-specific separation, alternative-route
headway, and similar consumer rules use explicit guarded neutral constraints
over declared selections. There is no opaque “custom constraint” escape hatch:
if the rule cannot be expressed and checked with the accepted vocabulary, it is
unsupported.

Each window quota declares whether an operation contributes by a named event
(such as start or end), any interval overlap, full containment, or an exact
consumer-supplied quantity. Window boundary semantics and repeated/overlapping
windows are explicit; the engine never guesses whether a movement or occupancy
counts.

## Admission and Normalization Design

Admission proceeds in stable diagnostic order:

1. contract compatibility and artifact-kind validation;
2. purpose, audience, provenance, and authorization validation;
3. identity uniqueness, reference resolution, owner, and revision-bond checks;
4. structural-limit and finite-horizon checks;
5. time-domain, unit/scale, recurrence-expansion, and mapping-receipt checks;
6. applicability and constraint-category completeness;
7. operation/resource/alternative and baseline-lineage consistency;
8. requested-operation conditional completeness; and
9. capability-requirement derivation without selecting a backend.

Normalization may sort by stable semantic keys, resolve explicit references,
and convert values only through admitted receipts. It never rounds hard values,
fills a missing calendar/capacity, chooses an alternative, changes a category,
or drops an unsupported constraint.

A malformed declaration is invalid input. A well-formed collection of hard
constraints for which no assignment exists is a valid model whose infeasibility
must be established through evaluation evidence. Admission does not convert
logical contradiction among otherwise valid constraints into a syntax error
merely because a simple contradiction is detectable.

## Deterministic Candidate Checker

The checker consumes one accepted basis and one complete candidate. It performs:

1. basis, identity, revision, and qualification-request checks;
2. candidate completeness and exact-value representability checks;
3. alternative and assignment eligibility checks;
4. operation duration, time-window, precedence, and ordered-path checks;
5. exclusive, cumulative, window-quota, and coupled-resource checks;
6. hard and protected-obligation category checks;
7. repair commitment and change-bound checks when applicable;
8. profile and nominal/disrupted linkage checks when applicable; and
9. deterministic construction of a qualification record and conflict items.

The checker evaluates constraints in a stable order by constraint-family rank,
declaring namespace, identity, revision, and original consumer order where that
order is semantically relevant. At equal ticks in a half-open interval sweep,
releases are applied before acquisitions; simultaneous acquisitions are ordered
only for deterministic diagnostics, not priority.

After structural, freshness, representability, limit, and internal-integrity
checks pass, the checker either establishes that the concrete candidate
satisfies the exact accepted hard basis (`feasible candidate`) or returns one or
more established violations (`candidate violates constraints`). Both outcomes
bond the exact candidate, accepted basis, checker revision, checked constraint
inventory, assumptions, limits, and qualification. The checker does not prove
that another candidate exists, that a rejected candidate is repairable, that
the model is infeasible, or that an accepted candidate is preferred, robust,
safe, or optimal.

Outcome mapping is deterministic and non-compensating:

1. rejected admission or malformed/incomplete candidate yields `invalid
   input/model` and no candidate-truth conclusion;
2. a mismatched required basis/revision yields `stale result`;
3. an internal invariant, derived-arithmetic, or checker-contract failure yields
   `internal failure`;
4. a limit or acknowledged cancellation before complete qualification yields
   `incomplete evaluation`;
5. only after complete qualification, an empty violation set yields `feasible
   candidate`; otherwise the sorted nonempty set yields `candidate violates
   constraints`.

No lower-priority candidate fact overwrites an earlier invalid, stale, failure,
or incomplete state. Model `infeasible` and `no admissible repair` are
unavailable in WP-002 because their separate completion/qualifier evidence is
outside this checker.

Every qualification record repeats the declared-model scope: which admitted
constraints were checked, which applicable dimensions were not part of hard
feasibility, and that source correctness, domain-rule completeness, safety, and
authority were not checked.

## Candidate-generation Capability Bakeoff

The pre-code proof plan must compare capability families, not select from brand
familiarity:

| Capability family | Hypothesized strength | Known design risk | Required evidence |
|---|---|---|---|
| Constraint/SAT/lazy-clause scheduling | Temporal, precedence, alternative, disjunctive, and cumulative reasoning; conflict learning. | Backend-specific constraints or status may leak into product semantics. | Neutral feature coverage, checked candidates, negative/limit mapping, rail/job-shop workloads. |
| MILP/network/time-indexed capability | Allocation, network flow, global linear bounds, quota and multiobjective formulations. | Weak/large formulations, numeric tolerance, time discretization, and opaque big constants. | Exact mapping/rounding posture, certificate/checker coverage, airport/rail capacity workloads. |
| Hybrid/decomposition capability | Separates allocation from detailed scheduling and can combine complementary inference. | Problem-specific decomposition/cuts and more failure/custody seams. | Demonstrated advantage over simpler capabilities on the same accepted bases. |
| Baseline-local neighborhood capability | Fast bounded repair and preservation of most commitments. | Locality can miss globally better or any feasible repair; stochastic search affects replay. | Declared neighborhoods, deterministic/seed posture, rechecked candidates, disruption workloads. |

The bakeoff evaluates, in order:

1. semantic coverage without lossy hidden constraints;
2. candidate-check and claim-evidence coverage;
3. truthful invalid/incomplete/failure behavior;
4. reproducibility and custody posture;
5. representative workload quality, completeness, time, and resource evidence;
6. integration, licensing, maintenance, and portability risk; and
7. only then performance or solution-quality advantage.

No family is guaranteed to win all workloads. A later accepted configuration
may route different declared feature sets to different capabilities, but
routing must be deterministic, revisioned, explainable, and never retry under a
weaker semantic contract silently.

## Evidence Qualification and Infeasibility

Candidate feasibility is established only by the neutral checker. Additional
claims use claim-specific qualifier postures:

| Claim | Minimum accepted design evidence |
|---|---|
| concrete candidate feasible | Complete checker pass over exact accepted hard basis. |
| candidate violates constraints | Complete checker pass over one exact candidate with a nonempty deterministic set of established candidate-local violation items. |
| model infeasible | Backend evidence whose exact scope can be checked by an accepted independent or replayable qualifier; otherwise the claim is unavailable. |
| no admissible repair | Checked completion evidence for the exact neighborhood/bounds and zero checked candidates. |
| lower/upper objective bound | Checked bound/certificate under exact objective and basis. |
| global optimality | Checked feasible candidate plus checked matching global bound/completeness evidence. |
| minimal conflict/explanation | Established infeasible subset plus explicit minimality check; otherwise label heuristic/non-minimal. |

The product may return `incomplete evaluation` when no complete candidate or
separately qualified model conclusion exists. It may return `internal failure`
when checker, selected capability, derived arithmetic, or qualification behavior
contradicts its contract. It never labels candidate violation, search
exhaustion, timeout, numerical status, or an uncheckable solver assertion as
model infeasibility.

Conflict explanations use a neutral evidence graph linking evidence items to
requests/operations, resources, constraints, time regions, assumptions, and
source lineage. Human-oriented summaries are projections of that graph and
retain established versus heuristic labels. Explanation enumeration is bounded
and may be incomplete without weakening a separately established outcome.

## Multiobjective Comparison Design

Hard constraints are evaluated before objectives. Protected obligations remain
separate even when a consumer permits bounded relaxation. Every objective
dimension has owner, revision, unit/interpretation, direction, evidence posture,
and applicable profile/horizon.

The consumer selects one explicit comparison posture:

- **lexicographic tiers:** compare a higher tier completely before a lower tier;
- **threshold/epsilon:** optimize one dimension while treating declared bounds
  on others as constraints for that comparison;
- **Pareto:** expose nondominated candidates and incomparability without choosing
  one; or
- **within-tier weighted:** allowed only when the consumer supplies a revisioned
  normalization and weighting method that makes the operation meaningful.

Weights never convert hard constraints or protected obligations into ordinary
tradeoffs. Raw quantities with incompatible units are not weighted directly.
Missing, unavailable, unevaluated, or withheld evidence prevents the affected
comparison or yields explicit partial/incomparable posture; it never becomes
zero.

Stable presentation order follows candidate identity after all declared
comparisons and is labeled non-normative. The engine never names a globally
preferred candidate unless the consumer-declared posture and checked evidence
justify that exact statement.

## Bounded Repair Design

Repair creates a new disrupted basis bonded to one immutable accepted baseline.
The repair delta records changed input revisions, fixed/reopenable/out-of-scope
commitments, permitted shift/reroute/reassignment/cancellation/other change
classes, per-change bounds, and applicable objective/service/resilience posture.

The outer repair strategy is baseline-local neighborhood exploration:

1. derive a revisioned neighborhood plan from declared reopenable commitments
   and permitted change classes;
2. freeze all fixed and out-of-scope commitments;
3. release only the declared neighborhood;
4. invoke an accepted generation capability under exact limits;
5. independently check every candidate;
6. compute the complete baseline-relative lineage and typed distance vector;
7. retain nondominated or consumer-ordered candidates without hidden scalar
   fallback; and
8. expand or stop only according to the declared neighborhood plan.

Neighborhood order is deterministic under the accepted configuration, or its
seed/nondeterminism posture is recorded. Distance remains a vector—changed
commitments, shift, reroute, reassignment, cancellation, relaxed protected
obligations, service-value changes, and consumer measures—unless a consumer
declares a valid comparison method.

`No admissible repair` requires checked completion over every neighborhood and
bound declared in scope. Exhausting a heuristic/LNS neighborhood iterator is not
completion unless the generator provides checkable exhaustive-coverage evidence
for that exact finite neighborhood. Otherwise zero candidates yields
`incomplete evaluation`. Severe disruptions may require a new question with
wider bounds; SWITCHYARD does not widen them itself.

## Profiles, Network Forms, and Resilience

### Profile evaluation

The engine derives one immutable child basis per applicable profile from the
common accepted basis and exact profile revision. It evaluates and reports each
child independently. A cross-profile result is a composition record over those
child results; it never overwrites them.

### Network-form alternatives

Direct, hub, grid, trunk-feeder, flexible-feeder, and other domain labels remain
adapter metadata. The neutral model sees explicit eligible alternatives,
ordered operations, connections, waits, resource requirements, and value
evidence. An alternative missing required end-to-end consequences is invalid or
incomparable, never favorable by omission.

### Resilience comparison

Resilience evaluation creates one disrupted child basis per nominal candidate
and named disruption. Candidate checking and repair run on that child basis.
The composition record retains nominal/disrupted outcomes, reserve/alternative
identities, degradation, recovery, changed commitments, conflicts, and service-
value vectors. Consumer-supplied measures are evaluated under their revisions;
the engine supplies no universal robustness formula.

## Reproducibility and Identity

- Accepted artifacts and results are immutable.
- Map/set iteration cannot define semantic or presentation order.
- Normalized entities and diagnostics use explicit stable ordering.
- Candidate generators declare deterministic, seeded, or permitted-divergent
  posture plus backend, worker, configuration, and limit revisions.
- The checker is deterministic for the same accepted basis, candidate, and
  checker revision.
- Result identity bonds semantic content, primary outcome, candidate when
  applicable, basis, checker/contract/method/configuration revisions, checked
  constraint inventory, limits, and permitted-nondeterminism posture; exact
  digest/encoding is deferred.
- Replay first classifies the basis, then reruns only when required artifacts and
  compatible capabilities exist.
- A semantically equal but byte-different future encoding may be comparable only
  through a checked migration/canonicalization receipt.

No current claim of bit-for-bit reproducibility, deterministic backend search,
or cross-platform identity is accepted before Code Rigor and implementation
evidence.

## Fault, Limit, and Cancellation Design

Admission rejects scenarios beyond declared structural limits. Every capability
invocation has time, memory, work, candidate-count, output-size, and cancellation
posture where applicable. Limits are part of the evaluation basis.

Cancellation is monotone: after acknowledged cancellation, new backend evidence
is not accepted into that invocation. Already received evidence may become a
result only if its arrival/order and independent qualification satisfy the
recorded posture. Partial evidence cannot support a completeness claim.

Expected bad input and unsupported semantics do not panic. Backend crash,
protocol contradiction, qualifier defect, derived arithmetic overflow, invariant
breach, or impossible internal state becomes `internal failure` with custody-
safe diagnostics. Input representability/range failures remain `invalid
input/model`; cancellation/limit before complete qualification remains
`incomplete evaluation`. None becomes candidate violation or model
infeasibility. Code Rigor controls concrete error, panic, unsafe, warning, and
resource-enforcement policy.

## Custody Design

The engine carries provenance/custody labels at entity and derived-artifact
granularity. Authorization decisions produce minimized views for admission,
capability invocation, intermediate retention, derivation, and audience
projection. A backend receives no unrestricted scenario object by default.

Every derived metric, conflict, candidate, aggregate, comparison, and diagnostic
retains lineage to its inputs. Applicable custody rules are combined by an
explicit revisioned authorization decision, not by assuming they form one total
“most restrictive” ordering. Conflict, incomparable rules, or absence of an
authorized combination denies derivation or disclosure until resolved by the
source-owning process.
Projection checks raw payload, small groups, linked identifiers, aggregates, and
combinations for inference risk. Redaction preserves withheld-state semantics.

The exact authorization/principal system, encryption, storage, retention, and
redaction implementation remain Source Plan and Code Rigor work. Restricted
fixtures are not admitted until those controls and leakage tests exist.

## Authority and Safety Design

The design checks only the declared analytical model. A checked candidate means
that its supplied assignments satisfy the accepted neutral hard constraints;
it does not establish that source data is correct, domain rules are complete,
operations are safe, capacity is authoritative, or an allocation is approved.

The planned surface exposes no accept, publish, allocate, dispatch, signal,
control, certify, or compliance command. Advisory handoffs link to an external
authorized process. An external decision is a new provenance artifact and
cannot mutate or upgrade the analytical result.

## Bounded Implementation Sequence Implied by Design

WP-001 has implemented immutable identity/admission and exact time/quantity
validation. Subject to a separate WP-002 entry gate, the next coherent Rust
slice is:

1. complete checkable payloads for the authorized hard-constraint families;
2. deterministic checking of one supplied concrete candidate;
3. exhaustive product outcome and evidence-strength records needed for that
   slice;
4. exact candidate/basis/checker/result/violation bonds and replay
   classification; and
5. the independent bounded oracle and retained core-L2 fixtures.

This slice does not include a candidate generator or scenario harness. The
synthetic job-shop neutrality control belongs to WP-003 after WP-002 core L2.
The capability bakeoff, rail/aviation adapters, model-infeasibility proof,
optimization, repair, service comparison, and resilience follow only when their
prerequisite evidence gates pass.

## Rejected Alternatives

| Alternative | Reason rejected |
|---|---|
| Floating-point hard-feasibility time or capacity | Tolerance could alter feasibility and replay silently. |
| Civil-time logic in the neutral engine | Calendar, timezone, and exception policy belongs to adapters and varies by domain. |
| Symbolic unbounded recurrence in the first slice | Complicates correctness and hides horizon/calendar completeness. |
| Backend-specific constraints in accepted scenarios | Prevents independent checking and makes unsupported semantics invisible. |
| One solver product or family selected before workloads | Literature and systems evidence show complementary strengths and workload sensitivity. |
| Backend candidate accepted without neutral checking | Couples feasibility truth to backend bugs, tolerances, or semantic loss. |
| Empty candidate set interpreted as infeasible/no repair | Search incompleteness is not proof. |
| One weighted objective across all service dimensions | Hides units, obligations, policy, missing evidence, and incomparability. |
| Repair by mutating the current plan | Destroys baseline lineage, replay, and authority review. |
| Aggregate-only profile or resilience result | Can hide night/weekend weakness, degradation, or lost reserves. |
| Automatic operational handoff | Crosses the accepted authority and safety boundary. |

## Design-to-interface Coverage

| Interface | Primary design allocation |
|---|---|
| IF-001 | Neutral model, exact time/quantity, applicability, admission, and repair basis. |
| IF-002 | Stable admission pipeline and invalid-versus-infeasible distinction. |
| IF-003 | Capability bakeoff, deterministic routing posture, limits, cancellation, minimized views. |
| IF-004 | Independent checker and claim-specific qualification. |
| IF-005 | Outcome mapper, completeness posture, reproducibility, authority handoff. |
| IF-006 | Checker violations and neutral evidence graph. |
| IF-007 | Typed comparison vector, immutable baseline-local repair, candidate lineage. |
| IF-008 | Immutable bonds, stable identity, basis classification, controlled migration. |
| IF-009 | Per-profile child bases, explicit alternatives/values, paired resilience. |
| IF-010 | Label propagation, least disclosure, derivation and projection checks. |
| IF-011 | Finite calendar expansion, exact conversion receipts, unsupported semantics. |
| IF-012 | Same-boundary harness and first synthetic job-shop checker slice. |

## Controlled Deferrals

| ID | Decision not made here | Required destination |
|---|---|---|
| DDES-001 | Integer widths, identifier/digest representation, collection types, ownership/lifetimes, Rust edition, and MSRV. | Code Rigor |
| DDES-002 | Crate/module graph, public API, serialization, CLI, error types, dependency and feature policy. | Code Rigor and pre-code proof plan |
| DDES-003 | Solver product/dependency and winning capability configuration. | Pre-code capability bakeoff and review gate |
| DDES-004 | Concrete backend protocol, proof/certificate formats, infeasibility checker, and optimality checker. | Capability bakeoff and proof plan |
| DDES-005 | Concrete scale/unit registry and adopter-specific time/calendar transformations. | Code Rigor plus GAUGE/TARMAC mapping evidence |
| DDES-006 | Consumer objective measures, normalization, weights, thresholds, accessibility methods, and robustness measures. | Adopter validation and Source Plan |
| DDES-007 | Authorization principals, credentials, storage, encryption, retention, aggregation, and redaction mechanics. | Source Plan and Code Rigor |
| DDES-008 | Concrete resource budgets, workload thresholds, benchmark corpora, and performance acceptance. | Verification/Validation planning after evidence collection |
| DDES-009 | Persistence, cache, concurrency, process isolation, deployment, and remote execution. | Pre-code proof plan; remote execution remains outside first slice |
| DDES-010 | Golden fixture format, property/fuzz strategy, environment capture, and cross-platform replay posture. | Code Rigor and Verification planning |

## Design Gate

Decision: `pass_with_risk` for the target Design.

- [x] All twelve target interfaces have a design allocation.
- [x] Time, interval, quantity, recurrence, identity, and ordering invariants are
  explicit without selecting Rust representations.
- [x] Candidate checking is independent from candidate generation.
- [x] Candidate violation is deterministic, candidate-local, and cannot mask
  invalid, stale, incomplete, or internal-failure states or imply model
  infeasibility.
- [x] Infeasibility, explanation, repair completion, bounds, and optimality have
  distinct evidence postures.
- [x] Multiobjective, profile, network-form, and resilience behavior preserves
  consumer policy and missing/incomparable states.
- [x] Capability families have an evidence-first bakeoff rather than a selected
  solver.
- [x] Custody and authority boundaries survive the detailed design.
- [x] Existing WP-001 Cargo/source truth is acknowledged; no WP-002 code, solver
  product, new crate, API/schema, standards version, or performance claim is
  opened.

## Role Review Notes

The original standard-depth review is recorded in
`signals/roles/check/switchyard-design-roles-check-2026-08-21.md`.
The WP-002 outcome alignment review is recorded separately in
`signals/roles/check/switchyard-wp002-candidate-outcome-design-roles-check-2026-08-21.md`.

| Role | Highest finding | Disposition |
|---|---|---|
| Scheduling Researcher | Alternative selections and preemption lacked exact semantics. | Resolved with guarded constraints and an explicitly non-preemptive first baseline. |
| Rail Capacity Planner | Conditional route/direction/class headways could not be represented safely. | Resolved with guarded neutral temporal/resource constraints. |
| Aviation Slot Coordinator | Window quotas lacked a contribution and boundary rule. | Resolved with explicit event/overlap/containment/quantity posture. |
| Disruption Operations Lead | Exhausted heuristic neighborhoods could falsely imply no repair. | Resolved by requiring checkable exhaustive coverage for bounded-null claims. |
| Safety and Authority Guardian | A checker pass could imply source, domain-rule, or safety completeness. | Resolved by mandatory declared-model scope and non-claims in qualifications. |
| Rust Systems Engineer | Intermediate integer arithmetic could overflow despite integer inputs. | Resolved by checked conversion, arithmetic, scaling, and accumulation invariants. |
| Scope Keeper | An opaque custom constraint could absorb domain/backend semantics. | Resolved by a closed vocabulary and explicit unsupported posture. |
| Source Custody Auditor | “Most restrictive” assumed incompatible policies were totally ordered. | Resolved by revisioned policy combination and deny-on-conflict/incomparability. |

WP-002 amendment fixed-point result: 0 P1, 8 P2 fixed in this artifact, and 16
P3 fixed or assigned to Code Rigor, Work Packages, Verification, Validation,
Trace, and the WP-002 entry/L2 gates. No critical or major actionable finding
remains. Work Packages alignment is next and remains unopened by this decision.
