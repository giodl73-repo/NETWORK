# Implementation Entry Review

## Scope and Decision

Repo: SWITCHYARD

Gate type: successive work-package implementation-entry review

Date: 2026-08-21

Decision: `pass_with_risk` for **WP-002 Candidate Truth**. The earlier WP-001
authorization is retained below as historical basis; WP-001 is implemented and
passed L1.

The amended principles-first VTRACE chain is complete enough to add one bounded
candidate checker to the existing Rust library. After this Review merges, the
decision authorizes only the WP-002 implementation surface and required tests/
evidence defined below. It does not claim WP-002 is implemented, verified,
validated, adopted, safe for operations, or approved by any allocation or
transport authority.

WP-003 through WP-011, GAUGE and TARMAC adoption, a Consumer Gate decision,
solver/backend selection, a runtime queue or dispatcher, RLINE extraction,
publication, and any TRACKER pointer update remain blocked.

## Review Basis

The WP-002 gate reviewed child-repository `main` at
`3a653c4e4d43b6b47e0eb8f3061c403fe4d808d1` and the complete settled chain:

| Basis | Gate result used here |
|---|---|
| Mission through Specification Baseline | Accepted intent, constraints, user scenarios, requirements, and target contracts. |
| Systems and scheduling-method research | Representative system lessons and algorithm-neutral evidence support checker-first sequencing; no product or method is treated as universal. |
| Architecture, Interfaces, Design | Neutral core, consumer-owned domain adapters, exact admission, independent checking, comparison/repair separation, custody, and authority handoffs are allocated. |
| Code Rigor | Rust 2024, MSRV 1.85.0, exact checked arithmetic, deterministic ordering, committed lockfile, `#![forbid(unsafe_code)]`, and L0/L1/L2 policy are fixed. |
| Implementation Plan and Source Plan | One package first; no generator/solver through WP-008; in-memory, synthetic-first, deny-by-default custody; later physical and source capabilities remain gated. |
| Work Packages | WP-001..011 have explicit entries, exits, owners, prohibitions, rollback units, and stop boundaries. |
| Verification and Validation | WP-001 VER-001/004/016/017 L1 evidence is retained; later VER and all VAL rows have planned owners/evidence destinations and are not preclaimed. |
| Trace | Every controlled ID family has forward/reverse coverage, explicit status inheritance, deferral destinations, and orphan/drift controls. |
| Eight-role WP-002 entry review | 0 P1, 8 P2 fixed in this gate, and 16 P3 fixed or assigned to WP-002 core L2 or named later gates. |

The repository contains the one standard-library-only `switchyard-core` package,
committed lockfile, WP-001 source/tests, and retained L1 receipts. It contains no
candidate checker/oracle corpus, solver, adapter, adopter evidence, or
operational integration. That is the correct input state for this gate.

## Gate Checklist

- [x] Mission, CONOPS, Requirements, and Specification Baseline are settled.
- [x] Architecture, Interfaces, Design, and Code Rigor are settled.
- [x] Implementation Plan, Source Plan, and scheduling doctrine are settled.
- [x] Work Packages, Verification, Validation, and Trace are settled.
- [x] Bidirectional controlled-ID and evidence-destination coverage is complete.
- [x] All P1/P2 findings from prior stages are closed.
- [x] Domain policy and authority remain with GAUGE, TARMAC, and authorized processes.
- [x] The first implementation slice requires no solver, generator, adapter, external payload, persistence, network, or public compatibility contract.
- [x] Missing implementation, validation, adoption, and authority evidence remains visibly blocked.
- [x] WP-001 has a bounded product contract, entry checkpoint, L1 exit, rollback unit, and stop rule.
- [x] WP-001 L1 is retained and the candidate-outcome amendments through Trace
  are merged on one immutable basis.
- [x] WP-002 has exact candidate fields, an authorized typed constraint-family
  subset, result precedence/bonds, deterministic limits/cancellation, an
  independent oracle projection, and a core-L2 exit.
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

After WP-002 core L2 and actor-comprehension prerequisites close, stop. WP-003
and every later capability retain separate entry; no later package may share the
WP-002 changeset or inherit this authorization.

## Controlled Risks and Deferrals

| Risk or deferral | Why it does not block WP-001 | Controlling destination |
|---|---|---|
| Provisional package identity and exact verification tools | Authorized only as a pre-manifest entry investigation; failure stops WP-001. | WP-001 entry record and review |
| Concrete Rust type/API names and encodings | May remain private while implementing the already fixed exact semantics. | WP-001; public/versioned schema waits for WP-008 |
| Advanced constraint families | Full quota, coupled, guarded, and protected-obligation semantics are not needed for the frozen core oracle and cannot be inferred safely. | Later requirements/design/package amendment before use; unsupported in WP-002 |
| Model infeasibility and no repair | Candidate checking supplies no search/neighborhood completion proof. | WP-011 qualifiers; WP-007 supplied-repair truth |
| Comparison, repair, generator, solver, and harness | Explicitly absent from candidate-truth WP-002. | WP-006..011 and WP-008 as assigned |
| Domain mappings, civil time, standards, service measures, and policy | No adapter or domain vocabulary is admitted in WP-001. | WP-004/005 and independent GAUGE/TARMAC adopter gates |
| Persistence, credentials, encryption, network, restricted sources, and caches | Absent and prohibited, rather than incompletely implemented. | Source Plan reopening and package-specific security/custody gate |
| Solver/backend/generator selection and proof certificates | No generator or solver is needed to represent/admit a finite basis. | WP-009..011 with a new authorization |
| Generic exact-kernel extraction | First-use code is not evidence of a shared generic seam. | Future TRACKER-owned RLINE wave after two direct consumers |
| Product verification, actor validation, adoption, and operational approval | Still planned/blocked; this review authorizes work, not outcomes. | Package evidence, Validation, adopter, consumer, and authority gates |

## Role Disposition

The historical WP-001 report is retained at
`signals/roles/check/switchyard-final-review-roles-check-2026-08-21.md`. The
WP-002 entry report is retained at
`signals/roles/check/switchyard-wp002-candidate-truth-entry-roles-check-2026-08-21.md`.
All eight WP-002 P2 findings are fixed by the typed family/candidate contract,
outcome precedence, independent oracle, bounded physical surface, and core-L2
stop rule. All P3 findings are fixed or assigned to WP-002 implementation/core
L2, a named later package, an adopter/authority gate, or Source Plan reopening.

## Final Result

`pass_with_risk`: the successor entry gate is settled and WP-002 Candidate
Truth is authorized for implementation after this Review merges. The
authorization is limited to the exact contract above and does not preclaim its
core-L2 exit. No later package, other repository, stronger product claim, or
operational action is authorized.
