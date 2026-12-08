# Interfaces

## Scope and Status

Repo: SWITCHYARD

Interface status: accepted target semantic contracts. WP-001 exact admission is
implemented at L1; no WP-002 checker/result interface implementation exists.

This artifact defines the information obligations, cardinality, state
distinctions, compatibility rules, and failure behavior at SWITCHYARD's
analytical boundaries. It does not select Rust types, function signatures,
serialization, files, commands, protocols, standards versions, time or numeric
representations, algorithms, solvers, storage, or deployment.

The contracts below are concrete enough to constrain Design and later code but
remain encoding-neutral. A future Rust API, CLI/scenario format, or adapter
mapping must implement the same semantics rather than become a competing source
of truth.

## Interface Principles

1. **Exact basis before evaluation.** Every accepted operation binds all
   applicable revisions, contract revisions, configuration, purpose, audience,
   and custody posture before a backend is invoked.
2. **One primary outcome.** Product outcomes are exhaustive and exclusive;
   backend statuses and subordinate detail cannot replace them.
3. **No missing-as-zero.** Missing, unavailable, unevaluated, withheld, zero,
   satisfied, and non-applicable are distinct wherever they can alter a claim.
4. **References, not domain inference.** Consumer identifiers, order,
   multiplicity, coupling, and ownership cross the neutral boundary without
   acquiring rail, aviation, or other policy meaning.
5. **Claims require qualified evidence.** Candidate presence, conflict hints,
   search exhaustion, proof, preference, resilience, and approval remain
   separate.
6. **Loss is data.** Adapter omission, aggregation, approximation, unsupported
   concepts, and rendering changes are explicit records, never silent defaults.
7. **Custody is end to end.** Authorization and disclosure posture constrain
   admission, backend views, diagnostics, derivations, and output projection.
8. **Authority remains external.** No request or result contract performs or
   implies allocation, dispatch, publication, safety certification, compliance,
   or operational actuation.

## Interface Inventory

| ID | Semantic surface | Owner | Consumer | Parent contracts | Status |
|---|---|---|---|---|---|
| IF-001 | Scenario submission | Consumer adapter with SWITCHYARD admission rules | Scenario admission | CONTRACT-001, CONTRACT-005, CONTRACT-007 through CONTRACT-009 | accepted target |
| IF-002 | Admission decision and accepted basis | SWITCHYARD | Orchestrator, adapter, analyst | CONTRACT-001, CONTRACT-006, CONTRACT-009 | accepted target |
| IF-003 | Evaluation-capability negotiation and exchange | SWITCHYARD | Evaluation backend and evidence qualifier | CONTRACT-001 through CONTRACT-004 | accepted target |
| IF-004 | Evidence-qualification record | SWITCHYARD | Orchestrator and evidence builder | CONTRACT-002 through CONTRACT-004 | accepted target |
| IF-005 | Analytical result envelope | SWITCHYARD | Consumer adapter, harness, analyst | CONTRACT-001 through CONTRACT-009 | accepted target |
| IF-006 | Conflict and explanation evidence | SWITCHYARD | Result envelope and consumer renderer | CONTRACT-002, CONTRACT-006 | accepted target |
| IF-007 | Candidate, comparison, and bounded-repair set | SWITCHYARD | Result envelope and authorized reviewer | CONTRACT-003, CONTRACT-007, CONTRACT-008 | accepted target |
| IF-008 | Replay and basis-comparison record | SWITCHYARD | Analyst, reviewer, harness | CONTRACT-004 | accepted target |
| IF-009 | Profile, accessibility, network-form, service-value, and resilience evidence | Consumer adapter and SWITCHYARD | Comparison/result surfaces | CONTRACT-007 through CONTRACT-009 | accepted target |
| IF-010 | Custody authorization and output projection | Source custodian with SWITCHYARD enforcement | Admission, backend port, output consumer | CONTRACT-006, CONTRACT-009 | accepted target |
| IF-011 | Adapter mapping manifest and round-trip receipt | Consumer adapter | Admission and authorized reviewer | CONTRACT-005 through CONTRACT-009 | accepted target |
| IF-012 | Scenario-harness invocation and evidence record | SWITCHYARD | Maintainers and later verification/validation | CONTRACT-001 through CONTRACT-009 | accepted target |

## Common Contract Envelope

Every versioned artifact crossing an interface carries these semantic elements.
Exact names and encodings defer to Design.

| Element | Cardinality | Meaning and invariant |
|---|---:|---|
| Contract family and revision | exactly one each | Identifies the semantic contract used; compatibility is declared, not inferred. |
| Artifact identity and revision | exactly one each | Immutable identity for this artifact and this revision; revisions never overwrite prior content. |
| Artifact kind | exactly one | Distinguishes scenario, admission, capability exchange, result, evidence, candidate set, replay, custody, mapping, or harness record. |
| Created-by posture | exactly one | Identifies the producing component or consumer owner without implying authority. |
| Creation context | exactly one | Records later-defined tool/configuration identity and creation time basis without choosing their representation here. |
| Parent or basis bonds | zero or more, conditionally complete | Names every artifact/revision on which the artifact depends; omission of an applicable bond is invalid. |
| Purpose and audience | exactly one declared scope each | Bounds authorized evaluation and disclosure; absence is not “unrestricted.” |
| Provenance/custody references | one or more where applicable | Links source, rights, permitted-use, derivation, and disclosure posture without copying restricted payload. |
| Assumptions and omissions | zero or more, explicitly complete for declared scope | Records assumptions, unsupported semantics, unavailable evidence, and withheld fields. |
| Declared structural limits | exactly one applicable posture | Bounds accepted counts, nesting, reference expansion, and artifact/output size under the evaluation configuration; exceeding admission limits is invalid rather than partially ignored. |

Identifiers are opaque within the neutral engine. An identifier has a declaring
namespace/owner and revision scope; visual similarity never establishes
identity. References must resolve within the accepted bundle or to an explicitly
permitted external pointer. Duplicate identity, dangling reference, ambiguous
owner, or contradictory revision is invalid input.

Ordered relationships retain consumer order and multiplicity. Implementations
may not replace an ordered path, precedence chain, repeated resource use, or
connection sequence with an unordered set. Exact ordering representation is a
Design decision.

Time-bearing content retains source time-domain, calendar, civil-time, timezone,
recurrence, ambiguity, exception, and transformation-owner references as
applicable. Comparisons require one declared common time basis or an explicit
adapter transformation receipt; an ambiguous, lossy, or unowned transformation
cannot be normalized silently. Exact time representation remains Design work.

## Shared State Vocabularies

These are semantic states, not programming-language enums.

### Applicability and value posture

| State | Meaning |
|---|---|
| applicable with value | The dimension applies and carries supplied or qualified-derived content. |
| applicable unavailable | The dimension applies but a value cannot be supplied under the declared basis. |
| applicable unevaluated | The dimension applies but the operation did not evaluate it. |
| applicable withheld | The dimension applies and content exists, but disclosure is not authorized for this audience. |
| explicitly non-applicable | The declaring consumer owner states that the dimension does not apply to this question. |

Numeric zero and a satisfied threshold are values, not applicability states.
Missing applicable posture is invalid; no interface may infer non-applicability.

### Constraint and decision posture

Hard constraint, protected obligation, soft preference, optimization objective,
permitted relaxation, unavailable evidence, and uncertainty remain distinct.
A record may relate them but cannot silently change category. Consumer-owned
priority, dominance, threshold, or weighting declarations always retain their
owner and revision.

### Evidence strength

| Strength | Interface meaning |
|---|---|
| declared premise | Supplied input, not independently established by SWITCHYARD. |
| checked candidate | Candidate checked against the exact declared hard-constraint basis under the recorded checker posture, with satisfaction or established candidate-local violations recorded without a model-infeasibility implication. |
| established scoped result | Feasibility, infeasibility, bounded-null, bound, or other claim established only for the named scope. |
| heuristic explanation | Useful attribution not established as proof or minimal cause. |
| simulation output | Output of a named model/configuration, not observation. |
| observed evidence | Rights-cleared external observation, not a SWITCHYARD decision or causal claim. |
| external decision | Linked authorized action outside SWITCHYARD, unable to alter prior analytical truth. |

Projection may preserve or weaken evidence strength but cannot strengthen it.

## IF-001: Scenario Submission

Purpose: submit one immutable, domain-neutral decision question for admission.

Required semantic contents:

- exactly one requested operation: feasibility evaluation, bounded repair,
  candidate comparison, replay/basis comparison, cross-profile comparison, or
  nominal/disrupted resilience comparison;
- exactly one declared question, purpose, intended audience, and consumer owner;
- request, resource/capacity, rule, objective, disruption, evaluation-
  configuration, and provenance revision posture;
- applicability posture for service profiles, accessibility, network policy,
  service value, and resilience, each with a bonded revision when applicable or
  an explicit non-applicability declaration and owner;
- consumer identities plus ordered paths/operations, resource references,
  time relationships, precedence, coupling, and multiplicity required by the
  question;
- separate hard, protected, soft, objective, relaxation, and uncertainty
  declarations; and
- an IF-011 ingress mapping manifest and IF-010 authorization posture.

Conditional requirements:

- repair names exactly one accepted baseline and classifies every baseline
  commitment as fixed, reopenable within declared bounds, or outside scope;
- comparison identifies a common basis or exact changed-basis declaration;
- replay identifies the prior result and all revisions/configuration needed to
  assess reproduction;
- resilience names one nominal basis, one disruption revision, horizon,
  degradation/recovery measures, reserves/alternatives, obligations, and repair
  bounds; and
- cross-profile comparison identifies every applicable profile and forbids
  aggregate-only submission.

Errors: missing or duplicate required identity, unresolved reference,
incomplete applicability, unowned policy, contradictory category, mismatched
baseline, question-changing adapter loss, or insufficient authorization causes
IF-002 rejection before capability negotiation.

## IF-002: Admission Decision and Accepted Basis

Purpose: make pre-evaluation acceptance observable and immutable.

The interface returns exactly one of:

- **accepted basis:** one new immutable basis identity, complete revision bonds,
  accepted operation, normalized semantic inventory, declared assumptions,
  mapping-loss posture, authorization decision, and capability requirements; or
- **rejected basis:** `invalid input/model`, no accepted basis identity, no
  capability invocation, and one or more safe diagnostics tied to supplied
  identities where authorized.

Admission never returns feasible, infeasible, incomplete, no-repair, preferred,
or successful. Correction of rejected input creates a new scenario revision and
admission attempt rather than mutating the rejection.

An accepted basis records only semantic normalization authorized by the later
Design contract. It cannot invent a calendar, capacity, path, policy, objective,
relaxation, value, or domain default.

## IF-003: Evaluation-capability Negotiation and Exchange

Purpose: isolate replaceable evaluation machinery from product truth.

Before invocation, a backend declares a revisioned capability description:

- supported neutral feature combinations and explicit unsupported combinations;
- operation capabilities for candidate search, feasibility/infeasibility
  evidence, conflict evidence, bounded repair, comparison, and proof posture;
- reproducibility/nondeterminism posture and backend/configuration identity;
- supported resource/cancellation limits and diagnostic sensitivity; and
- evidence/certificate form understood by a named IF-004 qualifier posture.

The invocation carries one accepted basis reference, the minimum authorized
view required by that capability, exact limits as applicable for time, memory,
work, candidate count, and output size, plus cancellation and qualification
requirements.

The backend response has exactly one capability status:

- evidence returned;
- unsupported accepted scope;
- limit reached;
- cancelled; or
- backend failure.

These are internal capability statuses, not public product outcomes. Every
response binds backend/configuration, accepted basis, invocation, limit, and
diagnostic-custody revisions. A backend may not return directly to a consumer,
declare public infeasibility or optimality, relax undeclared constraints, or
invent missing policy.

If no declared capability supports the scenario, rejection occurs before
invocation as unsupported `invalid input/model`. If a backend was selected from
an advertised compatible capability posture and then returns unsupported for
that same basis, the contradiction is `internal failure`. Negotiation never
silently drops a feature, weakens required evidence, or retries under a less
capable contract without a new recorded invocation decision.

## IF-004: Evidence-qualification Record

Purpose: prevent backend assertions from becoming product truth unchecked.

For each returned claim, candidate, conflict, certificate, bound, or diagnostic
set, qualification records:

- exact accepted basis, backend response, qualifier, checker/configuration, and
  method revisions;
- claimed scope and evidence strength requested versus established;
- structural, reference, basis, authorization, and claim-scope checks;
- accepted, rejected, or not-checkable disposition with safe reasons; and
- any weaker claim that is independently justified without reusing rejected
  evidence improperly.

Candidate feasibility or `candidate violates constraints` requires checking the
one complete supplied candidate against the exact hard-constraint basis. That
qualification establishes only candidate-local satisfaction or violations.
Infeasibility, no-admissible-repair, bound, minimal-conflict, or global-
optimality language requires separate later-defined evidence specific to that
stronger claim.
Not-checkable or malformed evidence cannot be treated as absence of a schedule;
it contributes to `internal failure` or `incomplete evaluation` under the
documented mapping posture.

The method of independent checking remains Design work. This interface requires
the record even when the accepted posture is explicitly “no independent checker
available,” in which case stronger claims are unavailable.

## IF-005: Analytical Result Envelope

Purpose: carry one truthful, reviewable product result.

Every result contains:

- exactly one primary outcome: `feasible candidate`, `candidate violates
  constraints`, `infeasible`, `invalid input/model`, `incomplete evaluation`,
  `internal failure`, `no admissible repair`, or `stale result`;
- result identity/revision, operation, accepted or rejected basis, all applicable
  bonds, contract revisions, assumptions, configuration, limits, and backend/
  qualifier posture where invoked;
- objective/search completeness posture distinct from the primary outcome;
- references to applicable candidates, conflicts, profile/value/resilience
  evidence, replay classification, diagnostics, omissions, and withheld markers;
- provenance, derivation, authorization, and output-projection posture; and
- an analytical-only authority disclaimer and permitted next-handoff class.

Permitted next-handoff classes are advisory routing only: review, revise the
supplied candidate, correct input, revise the declared question or bounds,
reevaluate, compare, escalate to the authorized process, or report a defect.
They are not executable accept, allocate, publish, dispatch, signal, control,
certify, or compliance commands.

Conditional content rules:

| Primary outcome | Required content | Prohibited implication |
|---|---|---|
| feasible candidate | At least one IF-004 checked candidate and exact feasibility scope. | Preferred, complete search, optimal, resilient, safe, approved, or allocated without separate evidence. |
| candidate violates constraints | One complete rejected-candidate identity/revision, exact basis/checker bonds, and one or more checker-established violation items. | Model infeasibility, no other candidate, no repair, denial, causality, blame, minimality, unsafe, unlawful, unapproved, or operationally unusable. |
| infeasible | Qualified scoped infeasibility evidence and no candidate. | Search failure, universal impossibility, denial, or minimal conflict unless separately proved. |
| invalid input/model | Admission rejection diagnostics and no accepted evaluation conclusion. | Infeasibility or backend judgment. |
| incomplete evaluation | Limit/cancellation posture and no established feasible or infeasible conclusion. | Infeasibility, no repair, or backend fault disguised as a result. |
| internal failure | Failure location/class and safe diagnostic handoff. | Any analytical conclusion. |
| no admissible repair | Qualified completion for the exact repair bounds and zero admissible candidates. | Impossibility outside those bounds or authorization to relax them. |
| stale result | Exact mismatched bonds and required reevaluation posture. | Current comparison or operational use. |

Subordinate details cannot change the primary class. Redaction may withhold
payload but must preserve outcome, candidate-versus-model claim scope, evidence
class, withheld posture, and enough safe basis information to avoid a misleading
interpretation.

## IF-006: Conflict and Explanation Evidence

Purpose: make negative and constrained outcomes inspectable and renderable.

Each evidence item contains one identity/revision, exact result and basis bonds,
candidate-local or model-level claim scope, evidence strength, implicated
request/path-step/operation, resource, rule, and time-region references as
established, plus assumptions and custody posture.
Ordered and repeated references remain ordered and repeated.

An item distinguishes:

- established conflict evidence from heuristic attribution;
- one conflict from a collection or claimed minimal conflict set;
- original hard/protected posture from any separately permitted relaxation;
- source-supplied fact from derived evidence; and
- disclosed content from authorization-withheld detail.

Absence of a detailed explanation does not weaken or strengthen the primary
outcome. Minimality, causality, safety impact, or policy fault is never inferred
from participation alone.

## IF-007: Candidate, Comparison, and Bounded-repair Set

Purpose: expose feasible alternatives and tradeoffs without choosing for the
operator.

Each candidate carries an identity/revision, exact basis and qualification
records, ordered path/operation and resource-time assignments sufficient for
checking, changed commitments, applied declared relaxations, remaining
conflicts, assumptions, and applicable IF-009 evidence.

Commitment lineage accounts for every baseline commitment as unchanged,
changed within declared bounds, removed through an allowed change class, or
outside scope, and identifies every newly proposed commitment. A candidate
never mutates the baseline record or omits a baseline commitment merely because
it is absent from the candidate rendering.

A repair set additionally carries:

- exactly one accepted baseline;
- complete fixed/reopenable/out-of-scope commitment classification;
- declared change classes and bounds;
- zero or more uniquely identified candidates; and
- search-completeness and comparison posture.

A comparison records common and changed bonds, declared criteria, category,
priority/dominance posture, per-dimension differences, unavailable/unevaluated/
withheld evidence, and whether any ordering is partial, tied, incomparable, or
consumer-declared. No candidate is globally preferred by an undocumented
fallback. A stable presentation order, if needed, is explicitly non-normative
unless the consumer supplied a decision rule.

Zero returned candidates produces `no admissible repair` only with qualified
completion over the exact bounds. A nonempty candidate set may establish
feasibility without establishing complete search or optimality.

## IF-008: Replay and Basis-comparison Record

Purpose: make reproduction and cross-revision comparison interpretable.

The record binds prior and current artifact/result revisions and has exactly one
basis class:

- identical basis;
- changed basis with an explicit change set;
- invalid comparison with the incompatibility basis; or
- non-reproducible with the missing or divergent evidence basis.

It also records exact contract, configuration, backend/qualifier, limit, and
permitted-nondeterminism posture. An exact contract revision mismatch is not
silently migrated; any controlled migration creates a new artifact plus a
migration/compatibility receipt while retaining the originals.

Basis classification is subordinate to the IF-005 primary result. A stale
required bond yields `stale result`; a malformed comparison yields `invalid
input/model`; execution limits or faults keep their distinct primary outcomes.

## IF-009: Service and Resilience Evidence

Purpose: preserve customizable service-success semantics across profiles,
network forms, values, and disruptions without universal policy.

Each subsection applies only when IF-001 declares it applicable. A job-shop or
other consumer may explicitly declare passenger-service, accessibility,
network-form, or resilience dimensions non-applicable; their vocabulary is not
required merely to use the neutral feasibility boundary.

### Temporal profile record

Each applicable profile has one consumer identity/revision, covered-period and
comparison-role declarations, calendar/time-basis owner, one separately
attributable hard-feasibility outcome, applicable value posture, and explicit
incomplete/unevaluated/withheld states. Peak, midday, evening, overnight,
weekday, weekend, seasonal, and exceptional labels are consumer meanings, not a
fixed neutral taxonomy.

Any aggregate is a separate derived record with method/owner/revision and links
to every included and excluded profile. It cannot replace per-profile results
or hide a weak, incomplete, or withheld profile.

### Accessibility and network-form record

The record preserves consumer-owned purpose, destination, population,
access/egress, wait, transfer, connection, protection, reliability, measure,
threshold, eligible-form, and end-to-end path references. Each value is labeled
supplied, qualified-derived, unavailable, unevaluated, or withheld with exact
scope and custody. SWITCHYARD supplies no forecast, default topology, generalized
time, minimum service, or transfer penalty.

### Service-value record

Ridership/productivity, coverage, equity, accessibility, network contribution,
cost, and protected-obligation dimensions retain separate identities,
categories, owners, revisions, units/interpretation references, and value
posture. Consumer-declared dominance, priority, weighting, or thresholds are
data with provenance, never neutral-core policy.

### Resilience record

The record links one exact nominal basis/result to one disruption revision and
comparison horizon. It preserves declared degradation/recovery measures,
commitments, protected obligations, permitted repair bounds, reserve/slack/
alternative identities, changed commitments, remaining conflicts, and
service-value tradeoffs. Nominal utilization cannot substitute for resilience,
and resilience cannot substitute for safety or operational acceptance.

## IF-010: Custody Authorization and Output Projection

Purpose: enforce permitted use and least disclosure at every boundary.

Custody posture identifies source class—synthetic, licensed, public,
restricted, or pointer-only—as applicable, plus source pointer, citation,
license/rights, permitted purpose, permitted audience, derivation, aggregation,
retention, and disclosure posture. Absence of a required permission is denial,
not unrestricted use.

An authorization decision is separately revisioned for:

- admitting the scenario for its declared purpose;
- constructing the minimum backend view;
- retaining intermediate evidence and diagnostics;
- deriving or aggregating results; and
- projecting each audience-specific output.

A projected artifact records included elements, redacted/withheld markers,
lineage, decision revision, audience, and content-bond posture. Withheld markers
reveal no restricted payload but distinguish custody withholding from missing,
zero, non-applicable, unavailable, or unevaluated analytical states.

Disclosure review covers derived values, aggregates, small groups, linked
identifiers, and combinations that could reveal restricted source content by
inference. An aggregate is not automatically safe because it omits raw rows;
its authorization and derivation posture are checked independently.

Raw backend logs, panics/fault material, and diagnostics are restricted
intermediates until classified. Projection failure stops disclosure and cannot
change the underlying result. Exact authorization and redaction mechanics defer
to Design and Source Plan.

## IF-011: Adapter Mapping Manifest and Round-trip Receipt

Purpose: make standards/source translation loss detectable without embedding
domain standards in SWITCHYARD.

The ingress manifest identifies the adapter and configuration revision, source
system/standard and version references where applicable, source rights posture,
domain concept identity, neutral target concept, owner, and one mapping status:

- represented with declared semantic preservation;
- explicitly non-applicable;
- aggregated with declared constituents and consequence;
- approximated with method, bound/limitation, and consequence; or
- unsupported with consequence.

For identity, order, multiplicity, hierarchy, resource coupling, connections,
unit/time interpretation, applicability, capacity source, policy owner,
authority label, and custody posture, the manifest states whether the mapping
preserves the decision question. A claim of preservation names future adapter
tests or evidence; it is not accepted merely because fields were populated.

Capacity declarations retain resource dimension, interval/profile basis,
declaring owner, revision, and any aggregation or approximation consequence.
Aviation mappings carry distinct semantic kinds for movement request,
analytical candidate, and coordinator allocation; rail mappings likewise keep
requested path, analytical candidate, and granted/published path distinct.

Admission rejects any unsupported, approximate, aggregate, or omitted mapping
that changes a required hard constraint, protected obligation, decision scope,
claim strength, custody rule, or authority distinction. Loss irrelevant to the
declared question may be accepted only with an explicit assumption and owner.

The egress receipt compares the neutral result with domain rendering and records
whether primary outcome, identities/order, bonds, omissions, conflicts,
candidate changes, tradeoffs, evidence strength, custody markers, and authority
labels survived. Rendering that upgrades, drops, or conflates them fails the
handoff; it never modifies the neutral result.

No rail, transit, aviation, airport, workforce, or calendar standard/version is
selected here. GAUGE and TARMAC must provide their own primary-source mapping
evidence before adopter acceptance.

## IF-012: Scenario-harness Invocation and Evidence Record

Purpose: let experiments and later regression evidence use the same analytical
boundary as consumers.

An invocation records scenario and expected-claim revisions, fixture custody
and synthetic/observed posture, workload/horizon/profile classification,
contract revisions, configuration, backend/qualifier posture, limits, and
requested audience projection. Expected evidence may name an outcome class or
invariant but may not embed a fabricated schedule solely to force success.

The harness retains IF-002 through IF-011 artifacts needed for replay, the
observed execution/result identity, comparison with the expected posture, and
environment/tool revisions later required by Code Rigor. A fixture expectation
does not upgrade implementation evidence, validation evidence, or operational
truth.

CLI commands, file layout, fixture serialization, golden-data policy, and Rust
harness API remain Design, Code Rigor, and proof-plan decisions.

## Error and Outcome Mapping

| Boundary condition | Required product handling |
|---|---|
| Missing/contradictory/unsupported required input, unresolved identity, incompatible contract, question-changing adapter loss, or admission authorization denial | `invalid input/model`; no backend invocation. |
| Required baseline revision changed before or during a baseline-dependent operation | `stale result`; no current candidate handoff. |
| One complete supplied candidate passes structural/representability checks but has one or more checker-established hard-basis violations | `candidate violates constraints` with exact rejected-candidate and violation bonds; never model infeasibility. |
| Backend reports unsupported after it was selected from an advertised compatible capability posture | `internal failure`; never invalid input or infeasible. |
| Limit or cancellation before a checked candidate or separately qualified model conclusion | `incomplete evaluation`. |
| Malformed, mismatched, overclaimed, or not-checkable required backend evidence | `internal failure` or weaker separately justified outcome; never the rejected claim. |
| Qualified feasible candidate under incomplete optimization search | `feasible candidate` with incomplete search/optimality posture. |
| Qualified complete bounded repair search with zero candidates | `no admissible repair` for those exact bounds. |
| Output authorization or projection failure after a trustworthy result exists | Preserve the result internally; return a safe disclosure failure/handoff diagnostic without changing analytical truth. |
| Adapter rendering loses or upgrades required semantics | Handoff failure; neutral result remains unchanged and is not operationally usable through that rendering. |

Design must make ambiguous fault attribution conservative and testable. This
artifact does not choose exception types, exit codes, retry rules, or transport
status codes.

## Compatibility and Change Control

1. Each interface artifact declares one exact contract-family revision.
2. Producers and consumers declare supported revisions; one exact compatible
   revision is selected deterministically and recorded before content
   interpretation. No match is rejected before evaluation. Selection never
   silently downgrades required semantics, evidence, custody, or authority
   posture.
3. Compatibility is semantic and explicit. A newly optional field is not
   automatically nonbreaking when absence could mean zero, unavailable,
   withheld, unevaluated, or non-applicable.
4. Removing or reinterpreting an identity, revision bond, outcome, constraint
   category, applicability state, evidence strength, custody posture, authority
   label, or required loss check is breaking.
5. Adding an outcome/state/category to an exhaustive set requires explicit
   consumer compatibility and exhaustiveness review.
6. A controlled migration produces a new identity/revision plus a receipt that
   names source/target contracts, transformations, losses, and checker posture.
   It never mutates the source artifact.
7. Replay and comparison retain the exact original contract revisions even
   when a migrated view exists.
8. Deprecation requires a replacement or explicit unsupported posture,
   migration evidence, adopter notice, and change-control decision before a
   previously accepted semantic contract is removed.

This amendment adds `candidate violates constraints` under the accepted
CONTRACT-002 parent change. Any consumer that cannot exhaustively preserve that
class is incompatible with the successor result contract; it may not map the
class to `infeasible`, `invalid input/model`, or an unqualified diagnostic.

The concrete version notation and Rust/package release relationship remain Code
Rigor and implementation-planning decisions.

## Specification-to-interface Coverage

| Spec range | Primary interfaces | Coverage |
|---|---|---|
| SPEC-001 through SPEC-005 | IF-001, IF-002, IF-008, IF-011 | complete target semantics |
| SPEC-006 through SPEC-009 | IF-003 through IF-006 | complete target semantics |
| SPEC-010 through SPEC-012 | IF-001, IF-004, IF-005, IF-007 | complete target semantics |
| SPEC-013, SPEC-014 | IF-005, IF-008, IF-012 | complete target semantics |
| SPEC-015 through SPEC-018 | IF-001, IF-005, IF-011 | complete target semantics |
| SPEC-019, SPEC-020 | IF-005, IF-006, IF-010 through IF-012 | complete target semantics |
| SPEC-021 through SPEC-025 | IF-001, IF-005, IF-007, IF-009, IF-011 | complete target semantics |
| SPEC-026, SPEC-027 | IF-005, IF-007, IF-009 | complete target semantics |
| SPEC-028, SPEC-029 | IF-001, IF-005, IF-007, IF-009 | complete target semantics |
| SPEC-030 | IF-001, IF-007, IF-009, IF-011 | complete target semantics |
| SPEC-031 | IF-001, IF-005, IF-009 through IF-012 | complete target semantics |

## Controlled Deferrals

| ID | Decision not made here | Required destination |
|---|---|---|
| DIF-001 | Rust types, traits, functions, ownership/lifetime choices, crate/API exposure, and error types. | Design and Code Rigor |
| DIF-002 | Scenario, result, evidence, mapping, receipt, fixture, and custody serialization or file layout. | Design |
| DIF-003 | CLI commands, arguments, exit codes, human output, and machine output. | Design and Code Rigor |
| DIF-004 | Time scale, timezone/civil-time handling, recurrence, interval boundaries, numeric ranges, units, tolerance, and ordering representation. | Design and Code Rigor |
| DIF-005 | Solver/backend protocol, algorithms, certificate formats, independent checkers, and proof posture. | Design |
| DIF-006 | Concrete objective, dominance, weighting, accessibility, topology, resilience, and aggregation representations/measures. | Design with adopter evidence |
| DIF-007 | Authorization engine, credential/principal model, encryption, retention, aggregation, redaction, and disclosure mechanics. | Design and Source Plan |
| DIF-008 | Rail/aviation/transit/airport standards and versions plus exact GAUGE/TARMAC mapping. | Adopter-owned mapping work and Source Plan |
| DIF-009 | Persistence, cache, concurrency, cancellation mechanism, resource budgets, and deployment. | Design after workload evidence |
| DIF-010 | Concrete contract version notation, release compatibility, migration tooling, and deprecation duration. | Code Rigor and implementation planning |
| DIF-011 | Benchmark corpora, performance thresholds, scale claims, and optimality/completeness targets. | Design and Validation planning after evidence collection |

## Interfaces Gate

Decision: `pass_with_risk` for the target semantic Interfaces.

- [x] All 31 specifications map to controlled semantic interfaces.
- [x] Every boundary has owner, consumer, required meaning, and failure posture.
- [x] Input, backend, qualification, product outcome, rendering, and authority
  states cannot silently substitute for one another.
- [x] Candidate-local violation and model-level infeasibility are exhaustive,
  separately qualified result classes with no implicit conversion.
- [x] Adapter loss and compatibility are explicit records.
- [x] Profiles, accessibility, network form, service value, and resilience remain
  configurable, attributable, and consumer-owned.
- [x] Custody covers input, backend view, intermediate, derivation, and output.
- [x] No standard version, schema, wire format, API, CLI, solver, crate, or code
  is selected.

## Role Review Notes

The original standard-depth review is recorded in
`signals/roles/check/switchyard-interfaces-roles-check-2026-08-21.md`.
The WP-002 outcome review is recorded separately in
`signals/roles/check/switchyard-wp002-candidate-outcome-interfaces-roles-check-2026-08-21.md`.

| Role | Highest finding | Disposition |
|---|---|---|
| Scheduling Researcher | Unsupported input and contradictory backend capability were ambiguously mapped. | Resolved by pre-invocation invalid versus post-selection internal-failure rules. |
| Rail Capacity Planner | Civil-time, recurrence, and exception semantics could be silently normalized. | Resolved by required time-basis and transformation receipts. |
| Aviation Slot Coordinator | Capacity identity alone could hide dimension, period, owner, or aggregation loss. | Resolved in IF-011 capacity and authority-kind requirements. |
| Disruption Operations Lead | Omitted commitments could masquerade as authorized repair removals. | Resolved by complete baseline/new commitment lineage. |
| Safety and Authority Guardian | A next-handoff field could become an actuation command. | Resolved by advisory-only routing and explicit prohibited actions. |
| Rust Systems Engineer | Contract negotiation could silently downgrade semantics. | Resolved by deterministic exact revision selection and no-downgrade rules. |
| Scope Keeper | IF-009 vocabulary could become mandatory outside passenger contexts. | Resolved by explicit applicability gating. |
| Source Custody Auditor | Aggregates and derived outputs could leak restricted inputs by inference. | Resolved by independent disclosure review for aggregate and linked outputs. |

WP-002 amendment fixed-point result: 0 P1, 8 P2 fixed in this artifact, and 16
P3 fixed or assigned to Design, Code Rigor, Source Plan, Verification,
Validation, and the WP-002 entry/L2 gates. No critical or major actionable
finding remains. Design alignment is next and remains unopened by this decision.
