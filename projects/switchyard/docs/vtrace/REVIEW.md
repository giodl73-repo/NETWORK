# Implementation Entry Review

## Scope and Decision

Repo: SWITCHYARD

Gate type: successive work-package implementation-entry review

Date: 2026-08-29

Decision: `pass_with_risk` for **WP-003 Neutral Control**. The WP-001 and
WP-002 authorizations are retained below as historical basis; WP-001 passed L1
and WP-002 passed core L2.

The settled chain is complete enough to test whether the implemented exact
boundary remains transport-neutral on an invented job-shop control. After this
Review merges, the decision authorizes only a test-only scenario builder,
invented fixtures, and WP-003 evidence in the existing Rust package. It does
not authorize a scheduler/generator, optimization, queue/dispatcher, new
semantics, public API or format, or a claim that WP-003 is already verified,
validated, adopted, safe, or operationally approved.

WP-004 through WP-011, GAUGE and TARMAC adoption, a Consumer Gate decision,
solver/backend selection, a runtime queue or dispatcher, RLINE extraction,
publication, and any TRACKER pointer update remain blocked.

## Review Basis

The WP-003 gate reviewed child-repository `main` at
`b1ac33cdd8377bcacee3bd1bf41347bdf471b029` and the complete settled chain:

| Basis | Gate result used here |
|---|---|
| Mission through Specification Baseline | Accepted intent, constraints, user scenarios, requirements, and target contracts. |
| Systems and scheduling-method research | Representative system lessons and algorithm-neutral evidence support checker-first sequencing; no product or method is treated as universal. |
| Architecture, Interfaces, Design | Neutral core, consumer-owned domain adapters, exact admission, independent checking, comparison/repair separation, custody, and authority handoffs are allocated. |
| Code Rigor | Rust 2024, MSRV 1.85.0, exact checked arithmetic, deterministic ordering, committed lockfile, `#![forbid(unsafe_code)]`, and L0/L1/L2 policy are fixed. |
| Implementation Plan and Source Plan | One package first; no generator/solver through WP-008; in-memory, synthetic-first, deny-by-default custody; later physical and source capabilities remain gated. |
| Work Packages | WP-001..011 have explicit entries, exits, owners, prohibitions, rollback units, and stop boundaries. |
| Verification and Validation | WP-002 core L2 is retained; the WP-002 comprehension component is explicitly `simulated_pass` for this entry only; VER-005 and the WP-003 component of VAL-SCN-004/EVID-VAL-001 remain to be earned. |
| Trace | Every controlled ID family has forward/reverse coverage, explicit status inheritance, deferral destinations, and orphan/drift controls. |
| Eight-role WP-003 entry review | 0 P1, 8 P2 fixed in this gate, and 16 P3 fixed or assigned to WP-003 L2 or named later gates. |

The repository contains the one standard-library-only `switchyard-core` package,
committed lockfile, implemented candidate checker, retained WP-002 core-L2
evidence, and the bounded AI-comprehension receipt. It contains no job-shop
control corpus, scheduler/generator, solver, adapter, adopter evidence, or
operational integration. That is the correct input state for this gate.

## Gate Checklist

- [x] Mission, CONOPS, Requirements, and Specification Baseline are settled.
- [x] Architecture, Interfaces, Design, and Code Rigor are settled.
- [x] Implementation Plan, Source Plan, and scheduling doctrine are settled.
- [x] Work Packages, Verification, Validation, and Trace are settled.
- [x] Bidirectional controlled-ID and evidence-destination coverage is complete.
- [x] All P1/P2 findings from prior stages are closed.
- [x] Domain policy and authority remain with GAUGE, TARMAC, and authorized processes.
- [x] This implementation slice requires no solver, generator, adapter, external payload, persistence, network, or public compatibility contract.
- [x] Missing implementation, validation, adoption, and authority evidence remains visibly blocked.
- [x] WP-001 has a bounded product contract, entry checkpoint, L1 exit, rollback unit, and stop rule.
- [x] WP-001 L1 is retained and the candidate-outcome amendments through Trace
  are merged on one immutable basis.
- [x] WP-002 has exact candidate fields, an authorized typed constraint-family
  subset, result precedence/bonds, deterministic limits/cancellation, an
  independent oracle projection, and a core-L2 exit.
- [x] WP-002 core L2 is retained at the immutable entry basis and the bounded
  AI-comprehension gate is `simulated_pass` for WP-003 entry only.
- [x] WP-003 is narrowed to representable exact checker semantics and cannot
  smuggle objective evaluation, protected-obligation, fairness, preemption,
  queue policy, or partial-runtime semantics into fixtures.
- [x] Advanced constraint families and every model-level proof remain
  unavailable rather than inferred.

## Historical WP-001 Authorization Contract

### Entry checkpoint before manifest creation

WP-001 may begin on one dedicated child-repository branch and PR. Before it
creates `Cargo.toml`, it must add a reviewed pulse entry recording:

1. the current parent-artifact revisions and unchanged WP-001 scope;
2. the exact package name after a fresh registry/repository collision search;
3. MIT license and repository metadata, private-development release posture,
   Rust 2024 edition, MSRV 1.85.0, and committed `Cargo.lock` policy;
4. the complete runtime/build/development dependency and feature inventory;
5. exact versions and configuration for required advisory, license,
   dependency-policy, property/fuzz, and mutation controls, with the WP-001
   checks and later L2 checks allocated without waiver;
6. toolchain availability for MSRV 1.85.0 and the pinned current stable; and
7. confirmation that no source acquisition, credential, filesystem, network,
   persistence, GAUGE/TARMAC, RLINE, or TRACKER change is included.

The read-only review check on 2026-08-21 found the provisional
`switchyard-core` crates.io API path unregistered (`HTTP 404`) and found local
Rust 1.85.0 plus stable 1.95.0 installed. These observations are not a name
reservation or permanent tool receipt; WP-001 must refresh and retain them.
Failure of any entry item stops before manifest creation and returns to Review.

### Authorized implementation surface

After the entry checkpoint passes, WP-001 may create exactly:

- one Rust library package, its root manifest and committed lockfile;
- private exact model and admission modules;
- opaque identities/revisions, scenario-local ticks, durations, exact
  quantities/scales, half-open intervals, finite occurrences, ordered
  operations, resource requirements, constraint categories, applicability,
  policy ownership, custody declarations, and immutable basis bonds;
- typed admission that returns a complete finite accepted basis or an explicit
  invalid, unsupported, or denied result; and
- focused unit/property fixtures and package documentation using invented
  synthetic values or explicitly reviewed redistributable public material; and
- package-scoped CI/evidence configuration needed to run the required L1 lanes.

The package is standard-library-only unless the entry record presents and the
WP-001 review accepts a dependency dossier. External verification programs are
development/CI controls, not runtime dependencies.

### Prohibited surface and claims

WP-001 shall not add or imply:

- feasibility checking, conflict explanation, candidate checking/generation,
  optimization, comparison, repair, replay, or stronger proof qualification;
- a solver/backend, runtime queue, dispatcher, worker pool, fairness or
  allocation policy, logging initialization, nondeterministic execution, or
  ambient I/O;
- a CLI, schema, serialization, filesystem/network access, persistence,
  credentials, actual restricted/licensed/personal/operational payload, or
  public compatibility promise;
- rail/aviation vocabulary, standards, civil-time/recurrence policy, GAUGE or
  TARMAC adapters, RLINE dependency/extraction, or cross-repository changes; or
- operational fitness, safety, regulatory compliance, allocation approval,
  dispatch authority, signalling, or air-traffic-control authority.

An accepted basis means only that the finite input is structurally admissible
under the implemented neutral contract. It says nothing about feasibility or
the desirability, fairness, safety, or authority of a route or schedule.

## Required WP-001 Evidence and Stop Rule

WP-001 must run L0 during implementation and close only after its complete L1
contract passes, including MSRV/current-stable behavior, exact-boundary and
rejection fixtures, deterministic permutation/diagnostic ordering, docs,
dependency/source/license inspection, and the source/claim inspection named by
VER-001, VER-004, VER-016, and VER-017. Its closeout must retain the command,
environment, result, limitations, fixture custody, role review, and exact
implementation commit.

Any arithmetic ambiguity, acceptance of an incomplete/unsupported basis,
nondeterministic truth, hidden dependency or I/O, domain-policy leakage,
custody failure, stronger claim, unavailable required check, or open P1/P2
finding blocks closure. Roll back the one package branch/PR; do not weaken the
contract or reinterpret a missing tool/evidence item as a pass.

After WP-001 closes, stop. WP-002 remains blocked until a separate package
entry confirms WP-001 L1 and the independent-oracle contract. No later package
may share the WP-001 changeset or inherit this authorization.

That historical stop was satisfied by WP-001 closeout and this separate
candidate-truth entry wave. It did not authorize WP-002 before this successor
Review.

## WP-002 Authorization Contract

### Immutable entry basis

WP-002 implementation may begin only after this Review merges. Its branch must
record semantic parent commit `3a653c4e4d43b6b47e0eb8f3061c403fe4d808d1`,
this Review's merge commit, WP-001 L1 evidence, the unchanged one-package/no-
runtime-dependency posture, and the exact contract below. A stale parent,
changed outcome meaning, or added dependency returns to Review.

Scenario structural admission remains `ContractVersion::WP001`; it does not
become feasibility admission. WP-002 adds a distinct checker/typed-payload
contract revision bonded into candidates and results. A structurally accepted
legacy opaque constraint may still exist, but it is invalid for WP-002 checking
until represented under that exact successor payload contract.

### Complete candidate contract

One caller-supplied candidate bonds one accepted basis and contains only:

1. one opaque candidate identity/revision and the exact accepted scenario/
   artifact-revision bond;
2. exactly one declared alternative for each request;
3. exactly one start tick for every operation in the selected alternatives and
   no placement for an unselected operation; operation ends are derived with
   checked arithmetic from admitted durations; and
4. exactly one eligible resource assignment for every admitted requirement of
   each selected operation, with no duplicate or extraneous assignment.

Missing, duplicate, wrong-kind, cross-request, unselected, ineligible, stale,
out-of-horizon, or unrepresentable candidate content is `invalid input/model`.
The checker does not repair or complete it. Candidate input order is normalized
only for deterministic checking/diagnostics and never becomes allocation
priority.

### Authorized exact hard semantics

WP-002 may evolve the WP-001 structural model into typed, admission-checked
payloads for exactly this family subset:

| Family | Exact payload and references | Candidate predicate / evidence |
|---|---|---|
| `DomainRange` | Exactly one operation reference; the accepted time horizon and operation duration remain authoritative. | The checked derived half-open operation interval lies inside the accepted horizon; evidence names the operation and offending interval/bound. |
| `Selection` | Exactly one request reference; its declared alternatives and ordered operation closures remain authoritative. | The candidate selects exactly one declared alternative and exactly its operation closure; completeness defects are invalid candidate input, not model infeasibility. |
| `Precedence` | Ordered before/after operation references plus an exact nonnegative minimum-lag tick count; zero is representable. | Checked `before.end + lag <= after.start`; evidence names both operations, relation, ticks, and violated region. |
| `TimeWindow` | Exactly one operation reference using its admitted exact allowed half-open interval. | The derived operation interval is contained in that allowed window; evidence names the operation, window, and derived interval. |
| `ExclusiveResource` | Exactly one resource reference plus an exact nonnegative separation tick count. | Every pair of candidate assignments to that resource is non-overlapping and separated by the declared gap; stable evidence names the resource, requirements/operations, and region. |
| `CumulativeResource` | Exactly one resource reference. The resource owns a nonempty, sorted, gap-free, non-overlapping exact capacity-segment profile covering the complete horizon; each segment capacity has the resource unit/scale. One segment represents static capacity. | At every elementary half-open region, the checked sum of demands assigned to the resource is at most the active segment capacity; evidence records the region, capacity, sum, requirements, and operations. |

All six families are hard-category predicates in WP-002. Non-hard declarations
may be preserved in qualification but cannot affect candidate feasibility.
`WindowQuota`, `CoupledChoice`, `Guarded`, `ProtectedObligation`, and
`Unsupported` remain unavailable to this checker. An accepted WP-001 basis that
contains one of those families, or an authorized family without its complete
typed payload/reference contract, yields `invalid input/model` with unsupported
checker-semantics diagnostics. Reference order or family name supplies no
missing lag, quota, guard, policy, or capacity meaning.

Admission validates payload reference kinds, category, dimensions, segment
coverage, profile boundaries, lag/separation representability, and deterministic
normalization before candidate truth. The existing static-resource constructor
may normalize to one full-horizon segment; no public compatibility promise is
created.

### Checker result and evidence contract

The deterministic, non-compensating precedence is:

1. rejected basis or malformed/incomplete/unrepresentable candidate ->
   `invalid input/model`;
2. mismatched candidate/basis/checker revision -> `stale result`;
3. internal invariant, derived arithmetic, or checker-contract defect ->
   `internal failure`;
4. acknowledged cancellation or enforced limit before complete qualification
   -> `incomplete evaluation`; and
5. only after every authorized hard predicate is checked, an empty violation
   set -> `feasible candidate`, otherwise a sorted nonempty set -> `candidate
   violates constraints`.

The result bonds the primary class, candidate and accepted-basis identities,
checker/contract revision, exact checked constraint/invariant inventory,
assumptions, limits, qualification, custody posture, and non-authority label.
Each established violation uses a typed family/code plus only implicated stable
constraint/invariant, request, operation, requirement, resource, interval, and
exact-quantity facts. Presentation text is subordinate and not a compatibility
surface.

WP-002 has no enum construction path for model `infeasible` or `no admissible
repair`. It does not establish search completeness, minimal conflict,
repairability, preference, robustness, optimality, approval, safety, or
operational authority.

### Limits, cancellation, replay, and faults

Evaluation limits are positive exact bounds constrained by these engine-owned
absolute caps:

| Counter | Absolute cap |
|---|---:|
| selected alternatives | 100,000 |
| operation placements | 100,000 |
| requirement/resource assignments | 100,000 |
| total resource-capacity segments | 100,000 |
| checked explicit constraints plus built-in candidate invariants | 1,000,000 |
| processed interval/capacity sweep events | 1,000,000 |
| retained established violations | 100,000 |
| stable references retained by one violation | 64 |

Scenario structural limits may impose smaller bounds. Checked counters increment
before work and cannot wrap. A caller bound below the work needed for complete
qualification returns `incomplete evaluation`; it cannot return a partial
candidate violation. Implementations use ordered sweeps/adjacent separation
checks rather than unbounded all-pairs materialization.

Cancellation is cooperative and sampled only after structure/freshness checks,
before and after each authorized family, before every 1,024th candidate record
or sweep event, immediately before result bonding, and immediately after the
complete result is bonded. The production baseline has no thread, worker,
timer, network, or ambient signal. Tests may use a separate scripted probe to
cancel at every boundary. Cancellation before complete qualification is
incomplete; a signal observed only after the complete result is bonded cannot
erase or change that result.

Caller-originated range/representation defects are invalid input. Overflow in
derived admitted-value arithmetic or an impossible invariant is internal
failure. Test-only fault injection cannot be reachable from the normal product
surface.

Replay is in-memory identity/classification over supplied values: identical,
changed, stale, incompatible, or unavailable. It may rerun only with the exact
accepted basis/candidate and compatible checker contract. WP-002 adds no schema,
serialization, CLI, filesystem, cache, or persistence.

### Physical implementation boundary

WP-002 may modify only the existing library's exact model/admission surface and
add focused candidate, checker, outcome/qualification, violation, and replay
modules plus unit/integration/oracle/adversarial tests and CI/evidence controls.
Public Rust names and ownership layout remain implementation choices, but the
semantic fields and dependency directions above are mandatory.

The implementation remains one `switchyard-core` package, Rust 2024, MSRV
1.85.0, `#![forbid(unsafe_code)]`, standard-library-only at runtime and tests,
with no new crate/workspace member, feature, runtime/build/development
dependency, solver, generator, adapter, harness, schema, CLI, or ambient I/O.
Any proposed dependency or second package returns to Review.

### Independent oracle and core-L2 exit

The test-only oracle implements frozen `ORACLE-DOMAIN-001` and its PROFILE and
MULTI strata from `VERIFICATION.md`. Plain enumerated test values are projected
separately into production and oracle representations. The oracle shares no
production admission, interval, arithmetic, capacity, comparison, violation,
or outcome helper and cannot be imported by production modules. It returns only
invalid/complete and, for complete candidates, satisfies/violates plus
normalized candidate-local tuples.

Core L2 requires:

- the existing four MSRV/current-stable Windows/Linux L1 lanes;
- complete exhaustive-oracle counts/digests and zero unexplained mismatches;
- retained positive/boundary/negative cases for every authorized family and all
  six WP-002 outcomes, precedence, stale/substitution, limits/cancellation,
  input-range/derived-overflow, custody, replay, and claim-removal;
- deterministic permutation/property campaigns and two dependency-free,
  ignored integration-test fuzz targets (admission regression and candidate
  checking) using recorded seeds and at least 100,000 generated cases each;
- `cargo-mutants 27.1.0` as an external CI tool on current stable, with every
  viable semantic mutant in changed WP-002 modules killed and equivalent/
  unviable mutants individually reviewed; and
- docs, package, lockfile/tree/metadata, `cargo-deny 0.20.2`, `cargo-audit
  0.22.2`, license/source/custody, role, and clean-scope receipts.

The fuzz tests and oracle are test code inside the existing package, not a
second fuzz crate or runtime dependency. Missing tools, incomplete enumeration,
surviving semantic mutants, nondeterministic counts/truth/order, shared oracle
logic, or any open P1/P2 blocks closure.

After WP-002 core L2 and actor-comprehension prerequisites close, stop. That
historical stop was satisfied by core-L2 merge `a8e096e` and the bounded
`simulated_pass` merge `b1ac33c`. WP-003 receives only the separate successor
authorization below; no later package inherits the WP-002 authorization.

## WP-003 Authorization Contract

### Immutable entry basis

WP-003 implementation may begin only after this Review merges. Its branch must
record parent commit `b1ac33cdd8377bcacee3bd1bf41347bdf471b029`, this Review's
merge commit, the retained WP-002 core-L2 receipts, and the exact test-only
contract below. The WP-002 AI-comprehension receipt is usable only as
`simulated_pass` for this entry; it is not user, adopter, domain, safety,
operational, or product validation.

Any changed production semantics, stale basis, new dependency, expanded
package/API surface, or attempt to inherit a stronger validation claim returns
to Review.

### Authorized neutral-control surface

WP-003 may add only test/support Rust inside the existing `switchyard-core`
package:

1. a locally authored scenario builder that composes the existing public
   admission, candidate, checking, result, replay, and custody contracts;
2. invented, unmistakably synthetic job/operation/resource/time/capacity
   fixtures using opaque identities and scenario-local ticks; and
3. focused WP-003 integration tests plus the fixture inventory and L2 receipts
   required by VER-005, applicable VER-010/017, VF-006, and VAL-SCN-004.

The builder is test infrastructure, not a product API. It may not be reachable
from production modules, exported by `src/lib.rs`, serialized, installed, or
presented as a reusable scheduling harness. No production source or manifest/
lockfile change is authorized. Existing tests may be reused but their helpers
do not become new scheduling semantics.

Every retained scenario must traverse the same admitted-basis and supplied-
candidate checker boundary used by WP-002. Hand-computed assertions may verify
the expected result; a scenario-specific alternate scheduler/checker may not
replace or mask that boundary.

### Exact scenario disposition

WP-003 tests only facts already representable by the WP-002 contract. The
required corpus has this fixed interpretation:

| Control | Authorized construction and required observation | Boundary |
|---|---|---|
| Simultaneous saturation | Two or more supplied operations exceed one `CumulativeResource` segment. Return `candidate violates constraints` with exact region, capacity, sum, operation, requirement, and resource evidence. | No queue, winner, allocation, or model-infeasibility claim. |
| Omitted required work | Omit a selected operation placement or required assignment from a supplied candidate. Return `invalid input/model` under candidate completeness precedence. | No skipped-demand success, repair, search, or infeasibility claim. |
| Hard latest finish | Use an admitted hard `TimeWindow`; a supplied operation ending after its exact bound violates that constraint. | This is one checked candidate, not general deadline-scheduling support. |
| Equal-time permutation | Permute declaration, placement, assignment, and constraint order for the same facts. Truth and normalized evidence order remain identical. | Diagnostic order is never priority or allocation order. |
| Protected/low-frequency posture | Exercise only an exact existing hard predicate when the asserted fact is identical without the narrative label; otherwise retain a rejected/unsupported case. | No protected-obligation, equity, fairness, or starvation semantics are inferred. |
| Undeclared preemption | Attempt multiple/segmented placements for one non-preemptive operation and require candidate rejection. | No preemptive scheduling support or runtime execution model. |
| Queue-policy label | An existing declaration may survive only in its already defined policy/qualification field; a label that requests FIFO, aging, backlog, retry, reservation, or skip behavior is unsupported and cannot affect truth. | No engine-owned queue policy or metadata-to-behavior conversion. |
| Independent branches | Supply valid facts for one disconnected branch and a candidate-local violation in another; retain the failing evidence while checked inventory proves the full candidate was inspected. | Existing primary outcomes are unchanged; no partial-runtime-status or failure-propagation enum. |

The supporting corpus also covers touching and separated intervals, serial and
parallel operations, multi-resource requirements, static and segmented finite
capacity profiles, zero separation, deterministic permutation, overflow,
stale basis, cancellation/limit precedence, custody denial, replay, and the
non-authority label where those cases are already supported.

`ObjectivePosture` remains `NotEvaluated`. WP-003 does not add or evaluate an
objective, score, preference, protected-obligation family, `WindowQuota`,
`CoupledChoice`, `Guarded`, or any other unsupported family. The Work Package's
phrase “exact objectives” is satisfied only by proving that no objective is
silently selected or evaluated at this boundary. A future positive objective
contract requires its own VTRACE amendment and entry review.

### Prohibited surface and claims

WP-003 shall not add or imply:

- a candidate generator, scheduler, optimizer, search, repair, comparison,
  solver/backend, runtime queue, dispatcher, worker, retry/circuit behavior, or
  fairness/starvation policy;
- a new crate/workspace member, feature, runtime/build/development dependency,
  public Rust API, schema, serialization, CLI, filesystem/network access,
  persistence, logging initialization, or ambient I/O;
- rail, aviation, passenger, worker, workflow-engine, civil-time, recurrence,
  standards, GAUGE/TARMAC adapter, or operational vocabulary in the neutral
  fixture contract; or
- feasibility of the model, infeasibility, completeness of search, optimality,
  no repair, objective achievement, service quality, resilience, approval,
  allocation, dispatch, safety, or regulatory authority.

Generic job/operation/resource language is the control vocabulary. A fixture
that needs a train, airport, passenger, workforce, workflow-runtime, queue, or
solver-specific concept fails neutrality and blocks WP-003 rather than widening
the shared core.

### Job-shop L2 exit and stop rule

WP-003 closes only when:

- every row in the exact scenario-disposition table has a retained positive or
  fail-closed test and deterministic semantic assertion;
- the same-boundary builder is visibly test-only, all values/sources are
  invented synthetic material, and no transport/runtime-policy term is needed;
- `ObjectivePosture::NotEvaluated`, supplied-candidate-only behavior, exact
  result precedence, checked inventory, custody, replay, and non-authority
  posture survive every applicable case;
- existing L1, dependency/license/advisory, oracle/100k, and mutation CI gates
  remain green, and local format/clippy/test/docs/package/tree/metadata and
  clean-scope receipts are retained as applicable;
- a focused contract simulation confirms the fixtures use production admission
  and checking without a hidden substitute; and
- the eight-role closeout has zero open P1/P2 findings and EVID-VER-003 plus the
  WP-003 component of EVID-VAL-001 are recorded without upgrading
  `simulated_pass` into real validation.

Any new semantic field, production-code change, changed outcome meaning,
transport or runtime-policy dependency, fabricated positive result, authority
strengthening, nondeterminism, stale evidence, hidden scenario-specific checker,
CI regression, or open P1/P2 blocks closure. Roll back the WP-003 test branch;
do not weaken the existing core contract to make the control pass.

After WP-003 job-shop L2 closes, stop. WP-004 and every later capability retain
separate entry and may not share the WP-003 changeset or inherit neutrality,
validation, adoption, domain, safety, or operational claims.

## Controlled Risks and Deferrals

| Risk or deferral | Why it does not block WP-003 | Controlling destination |
|---|---|---|
| Concrete Rust type/API names and encodings | WP-003 composes the existing contract only and adds no production/public surface. | Public/versioned schema waits for WP-008 |
| Advanced constraint families and objectives | Neutrality can be tested against the existing hard subset and explicit unsupported states; absent semantics are not simulated. | Later requirements/design/package amendment before use |
| Model infeasibility and no repair | Candidate checking supplies no search/neighborhood completion proof. | WP-011 qualifiers; WP-007 supplied-repair truth |
| Comparison, repair, generator, solver, and harness | Explicitly absent from the test-only neutral control. | WP-006..011 and WP-008 as assigned |
| Domain mappings, civil time, standards, service measures, and policy | Neutral control intentionally excludes consumer-owned domain semantics. | WP-004/005 and independent GAUGE/TARMAC adopter gates |
| Persistence, credentials, encryption, network, restricted sources, and caches | Absent and prohibited, rather than incompletely implemented. | Source Plan reopening and package-specific security/custody gate |
| Solver/backend/generator selection and proof certificates | No generator or solver is needed to represent/admit a finite basis. | WP-009..011 with a new authorization |
| Generic exact-kernel extraction | First-use code is not evidence of a shared generic seam. | Future TRACKER-owned RLINE wave after two direct consumers |
| Human/product validation, adoption, and operational approval | AI simulation unblocks only this synthetic entry; test evidence does not establish use or authority. | Validation, adopter, consumer, and authority gates |

## Role Disposition

The historical WP-001 report is retained at
`signals/roles/check/switchyard-final-review-roles-check-2026-08-21.md`. The
WP-002 entry report is retained at
`signals/roles/check/switchyard-wp002-candidate-truth-entry-roles-check-2026-08-21.md`.
The WP-003 entry report is retained at
`signals/roles/check/switchyard-wp003-neutral-control-entry-roles-check-2026-08-29.md`.
All eight WP-003 P2 findings are fixed by the test-only same-boundary surface,
exact scenario disposition, unsupported-semantics posture, immutable evidence
basis, and job-shop L2 stop rule. All P3 findings are fixed or assigned to
WP-003 L2, a named later package, an adopter/authority gate, or Source Plan
reopening.

## Final Result

`pass_with_risk`: the successor entry gate is settled and WP-003 Neutral
Control is authorized for implementation after this Review merges. The
authorization is limited to the exact test-only contract above and does not
preclaim job-shop L2, real validation, adoption, neutrality beyond the tested
boundary, or any operational result. No later package, other repository,
stronger product claim, or operational action is authorized.

## WP-004 Authorization Contract

### Immutable entry basis

WP-004 may begin only from WP-003 closeout merge
`462e03ce7d6dbd07952e221a9e96b6172b4a9323` and the merge commit containing
this authorization. EVID-VER-003 and the WP-003 `simulated_pass` establish only
that the existing supplied-candidate boundary survived its synthetic neutral
control. They do not establish a rail mapping, GAUGE adoption, timetable
usefulness, a granted path, safety, or operational authority.

Any stale basis, changed production semantics, new dependency, external source
payload, public interface, or stronger inherited claim returns to Review.

### Authorized rail-canary surface

WP-004 may add only locally authored test/support Rust, Markdown fixture and
receipt inventories, and verification evidence inside SWITCHYARD. It may define
a test-only semantic manifest and round-trip receipt sufficient to exercise the
IF-011 expectations against the existing admitted-basis, supplied-candidate,
result, custody, replay, and non-authority surfaces. It may not change `src/`,
`Cargo.toml`, `Cargo.lock`, CI, the public API, or a serialized contract.

The canary is SWITCHYARD-owned and unmistakably synthetic. It describes generic
neutral facts using opaque identities and scenario-local integer ticks while
retaining rail concept labels only as adapter-owned source-side tokens. It does
not implement, imitate, or test a GAUGE adapter, rail standard, timetable data
model, calendar engine, infrastructure model, allocation process, or renderer.

### Exact canary matrix

Every retained case bonds one immutable canary revision, accepted basis,
candidate/result when applicable, source/custody decision, mapping manifest,
and egress receipt. The corpus fixes these dispositions:

| Canary | Required preservation or rejection | Prohibited interpretation |
|---|---|---|
| Ordered path | A repeated, ordered source-side path maps to distinct opaque operations/resources without losing order or multiplicity; reordered or deduplicated round trip fails. | The neutral sequence is not a published or granted train path. |
| Blocks, junctions, and platforms | Adapter-owned source tokens map only to neutral resource/requirement identities and declared exact occupancy; unknown or conflated kinds record semantic loss. | SWITCHYARD does not define infrastructure, routing, or platform policy. |
| Headway/separation | One declared exact separation maps to an existing hard neutral separation predicate and returns with owner/revision intact; invented defaults or unit loss reject the mapping. | No signalling rule, safe headway, or universal rail standard is inferred. |
| Connection or obligation | A source label maps only when its exact predicate and category are already representable; protected or policy meaning absent from the current core is `unsupported`. | A narrative label cannot create protection, priority, passenger value, or fairness. |
| Possession/capacity change | A finite source-side unavailability or capacity slice may map to an exact admitted resource-capacity profile only when the complete horizon and transformation are preserved; otherwise reject. | No possession authority, infrastructure truth, disruption response, or repair is established. |
| Recurrence and civil/calendar time | The canary supplies only a finite, already-expanded tick basis plus an adapter-owned transformation receipt. Missing, ambiguous, lossy, or unowned expansion rejects before analytical handoff. | SWITCHYARD performs no recurrence, timezone, daylight-saving, or calendar interpretation. |
| Profile and reserve posture | Source labels may remain owner/revision-tagged declarations; only currently supported neutral facts are evaluated and all other service/reserve dimensions remain explicitly unevaluated, non-applicable, or unsupported. | No peak policy, service quality, resilience, reserve adequacy, or route value is calculated. |
| Custody and source loss | Locally authored synthetic content is allowed only with complete synthetic metadata. Licensed, restricted, standards-text, operational, or pointer-only payload sentinels remain metadata-only and fail disclosure/derivation when permission is absent. | Public availability is not redistribution permission; synthetic is not observed rail evidence. |
| Egress and authority | The receipt must preserve result class, bonds, identities/order, omissions, evidence strength, custody markers, and `analytical only / no operational authority`; any removal or strengthening fails handoff. | Feasible candidate is not allocated, conflict-free infrastructure, safe, compliant, accepted, dispatched, or granted. |

Question-changing `unsupported`, `approximated`, `aggregated`, omitted, or
unowned mappings reject the canary. A loss irrelevant to the declared question
may survive only as an explicit assumption carrying owner, consequence, and
revision. Populating matching fields is never sufficient evidence of semantic
preservation.

### Source Plan and ownership decision

The existing deny-by-default Source Plan is sufficient only because executable
WP-004 content is locally authored synthetic material and every non-synthetic
case is a payload-free adversarial sentinel. No download, citation excerpt,
standards text, real operator/infrastructure data, personal data, credential,
network access, persistence, or external pointer resolution is authorized.

GAUGE owns rail vocabulary, standards interpretation, civil/calendar
transformation, source fixtures, domain mapping, and any adoption decision.
SWITCHYARD owns only neutral acceptance/checking and the canary's structural
expectations. The future GAUGE adopter gate must use a separate branch, package,
fixtures, roles review, immutable commits, and rollback evidence; WP-004 cannot
simulate or close it.

### Physical boundary and L1 exit

WP-004 implementation is one separate successor pulse limited to
`tests/support`, one focused WP-004 integration-test surface, its invented
fixture inventory, and evidence records. Test helpers cannot be exported,
installed, serialized, or reused as a product adapter. All cases traverse the
existing production admission/checking/result surface where analytical truth is
needed; a test-only mapper may compare source-side tokens with neutral facts but
may not replace the production checker or invent a new outcome.

WP-004 reaches canary L1 only when:

- every row in the exact canary matrix has a retained preservation and/or
  fail-closed mutation assertion;
- mapping status, question-changing loss, source ownership, transformation
  ownership, and egress preservation are deterministic under input permutation;
- the complete existing L1 suite remains green on MSRV 1.85.0 and current
  stable, with formatting, clippy, package, dependency/license/advisory, source,
  custody, doctrine, and clean-scope receipts;
- VER-006 plus applicable VER-004, VER-010, VER-016, and VER-017 evidence is
  retained on the exact merge basis; and
- all eight roles reach zero open P1/P2 without turning a synthetic canary into
  VAL-SCN-001 or EVID-VAL-002.

Any production/API/dependency change, real rail payload, hidden semantic loss,
calendar or standards interpretation, unsupported protected/service behavior,
authority strengthening, nondeterminism, stale evidence, or open P1/P2 blocks
closure. Roll back the WP-004 branch rather than weakening the existing neutral
contract.

After WP-004 canary L1, stop. The GAUGE adopter gate, WP-005, and every later
package require separate authorization and cannot inherit a rail, validation,
safety, adoption, or operational claim.

### WP-004 role disposition and result

The entry review is retained at
`signals/roles/check/switchyard-wp004-rail-canary-entry-roles-check-2026-08-29.md`.
All eight P2 findings are fixed by the test-only surface, exact canary matrix,
deny-by-default synthetic custody, GAUGE ownership, non-authority egress, and L1
stop rule. P3 findings are fixed or assigned to WP-004 L1, the external GAUGE
adopter gate, WP-008, or a separately reviewed later package.

`pass_with_risk`: WP-004 Rail Contract Canary is authorized after this Review
merges, limited to the test/support and evidence surface above. It preclaims no
GAUGE adoption, real validation, rail correctness, granted path, timetable
usefulness, safety, compliance, publication, allocation, or operational action.

| Lane | Required | Decision | Evidence |
|---|---|---|---|
| WP-004 implementation entry | Yes | Pass with risk, limited to the synthetic canary | [Eight-role entry review](../../signals/roles/check/switchyard-wp004-rail-canary-entry-roles-check-2026-08-29.md) |
