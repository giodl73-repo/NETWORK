# Work Packages

## Scope and Decision

Repo: SWITCHYARD

Decision: `pass_with_risk` for work-package planning only. This artifact turns
the accepted Implementation Plan into independently closable contracts. It does
not authorize Cargo, Rust, schemas, a CLI, a solver/backend, source acquisition,
GAUGE/TARMAC changes, RLINE extraction, operational use, or a TRACKER pointer
update.

WP-001 is `implemented / L1 passed` under the final `REVIEW.md` no-solver
decision. Its pre-manifest checkpoint and exact structural-admission exit have
passed. All later packages remain `blocked` and require their own entry
evidence; listing them here is not authorization.

VTRACE, work-package, readiness, proof, role, and evidence-ledger concepts are
process controls. They shall not become SWITCHYARD scheduling types, commands,
or user-facing result vocabulary.

## Package Execution Contract

Every work package follows the same execution rules:

1. confirm every parent artifact/ID and entry bond is current;
2. create one package branch and PR in the owning repository;
3. change only the named product, test, evidence, and closeout surfaces;
4. keep hard feasibility, generation, comparison, repair, qualification,
   domain policy, custody, and authority boundaries separate;
5. apply every `ARCH-001` through `ARCH-014` and `CR-001` through `CR-014`
   control that is relevant to the changed surface, with no silent exception;
6. use only Source Plan-authorized material and record fixture custody;
7. run the declared L0, L1, and required L2 checks;
8. close only after Verification, Validation, Trace, Evidence, review lanes,
   user-facing documentation, and the wave pulse point to retained results;
9. commit and push the child repo before any separately authorized TRACKER
   pointer update; and
10. stop after closure—do not start the next package in the same changeset.

A package cannot close as “implemented” because code exists or tests pass.
Missing evidence, open P1/P2 findings, dirty/out-of-scope changes, unavailable
required commands, custody gaps, claim strengthening, or stale parent bonds
keep it open.

## Dependency Graph

```text
final pre-code Review
        |
      WP-001 Exact Foundation
        |
      WP-002 Candidate Truth (core L2)
        |
      WP-003 Neutral Control (L2)
       /   \
 WP-004     WP-005                 WP-008 Experiment Harness
 Rail       Aviation               (separate entry after stable core)
 Canary     Canary
   |          |
 GAUGE      TARMAC
 adopter    adopter
 L2         L2
    \        /
     Consumer Gate
          |
        WP-006 Candidate Comparison
          |
        WP-007 Repair Semantics
          |
        WP-009 Capability Bakeoff
          |
        WP-010 Conditional Generator
          |
        WP-011 Claim Qualifiers
```

WP-004 and WP-005 may proceed independently after WP-003. Their external
adopter gates are not SWITCHYARD work packages. WP-008 may proceed after its
own stable-contract and Source Plan entry review; it does not bypass the
Consumer Gate for comparison, repair, bakeoff, or generation.

## Work Package Table

| ID | Objective | Parent IDs | Affected surfaces | Entry Criteria | Exit Criteria | L0 / L1 / L2 | Status |
|---|---|---|---|---|---|---|---|
| WP-001 | Admit an exact finite neutral scheduling basis or reject it structurally. | REQ-001..005, 016, 017, 020, 023, 026, 028..030, 042; SPEC-001..005; DES-001..005, 014, 015; CR-* | First single library package, private exact model/admission modules, unit/property fixtures. | Final Review authorizes WP-001; package/name/dependency/tool posture passes before manifest creation. | Exact types/admission L1; no adoption or feasibility claim. | L0 and L1 per shared validation levels; L1 exit; L2 outside this package exit. | implemented / L1 passed |
| WP-002 | Check one caller-supplied complete candidate and emit truthful qualified outcomes, conflicts, evidence bonds, limits, and replay. | REQ-006..010, 016..019, 024, 025, 027, 031, 038, 043; SPEC-006..009, 013, 014; DES-006, 007, 012, 014, 015; IF-004..006, 008; CR-* | Existing single library package: exact checkable constraint/candidate payloads plus checker, outcome, qualification, diagnostic, and replay modules; independent oracle and negative fixtures. | WP-001 L1; settled candidate-outcome contracts; accepted Verification oracle; reviewed family/payload, package/API, limit/cancellation, and core-L2 entry plan. | Core L2 including exhaustive oracle comparison and every WP-002-applicable result class; model infeasibility and no-repair remain unavailable. | L0 and L1 per shared validation levels; Core L2 exit. | implemented / core L2 passed; EVID-VER-002 |
| WP-003 | Prove the same boundary is transport-neutral with a synthetic job-shop control and saturation/failure scenarios. | REQ-001..010, 016..020, 023, 026..031, 038, 042, 043; SPEC-015, 018..021; IF-001, 002, 010, 012; CR-*; SP/PIT doctrine | Test-only scenario builder and invented synthetic fixtures; no public format/CLI or runtime scheduler. | WP-002 core L2. | Job-shop L2 and neutrality decision; no scheduling-policy or generator claim. | L0 and L1 per shared validation levels; L2 exit. | blocked by WP-002 |
| WP-004 | Fix the neutral rail mapping canary and receipt expectations without owning rail semantics. | REQ-021, 024..028, 030..043; SPEC-016, 018..031; IF-009..011; CR-* | SWITCHYARD-owned minimized synthetic canary, semantic mapping/loss/custody expectations. | WP-003 L2; rail role and Source Plan check. | Canary L1; external GAUGE adopter L2 remains open. | L0 and L1 per shared validation levels; L1 canary exit; external L2 separate. | blocked by WP-003 |
| WP-005 | Fix the neutral aviation mapping canary and receipt expectations without owning aviation semantics. | REQ-022, 024..028, 030..043; SPEC-017..031; IF-009..011; CR-* | SWITCHYARD-owned minimized synthetic canary, semantic mapping/loss/custody expectations. | WP-003 L2; aviation role and Source Plan check. | Canary L1; external TARMAC adopter L2 remains open. | L0 and L1 per shared validation levels; L1 canary exit; external L2 separate. | blocked by WP-003 |
| WP-006 | Compare caller-supplied feasible candidates using explicit exact postures without hidden scalarization. | REQ-011..015, 029..043; SPEC-010..012, 021..030; DES-008, 010..012; IF-007, 009; CR-* | Comparison module and retained posture/tradeoff fixtures. | Both external adopter L2 gates and Consumer Gate pass. | Comparison L2; no generator, preference, or optimality claim. | L0 and L1 per shared validation levels; L2 exit. | blocked by Consumer Gate |
| WP-007 | Check immutable baseline-relative repair differences and prepare a non-authoritative handoff. | REQ-011..015, 016, 017, 024, 025, 029..043; SPEC-010..012, 021..030; DES-007, 009..012; IF-007, 009; CR-* | Repair-difference, bound/lineage, stale-recheck, and handoff modules; supplied candidates only. | WP-006 L1 plus current rail and aviation baselines. | Repair L2; no neighborhood generation or unjustified no-repair claim. | L0 and L1 per shared validation levels; L2 exit. | blocked by WP-006 |
| WP-008 | Run versioned experiments through the same analytical boundary. | REQ-001..010, 016..020, 023..031, 038, 042, 043; IF-005, 008, 012; DDES-002; DIF-003; CR-* | Versioned document contract and optional separate CLI/harness only after entry decision. | WP-003 L2, stable core contracts, accepted Source Plan, separate ownership decision. | Compatibility/command/rendering L2; creates no new analytical truth. | L0 and L1 per shared validation levels; L2 exit. | blocked by WP-003 and entry review |
| WP-009 | Compare capability families on a frozen correctness-gated workload corpus. | REQ-006..010, 014, 015, 019, 024, 025, 027, 038, 043; DES-013; IF-003; CR-* | Experimental capability ports, workload/custody manifest, measurements, dossiers. | Consumer Gate, relevant WP-006/007, accepted Verification/Validation, Source Plan reopening as needed. | Reviewed bakeoff decision; no backend selected by default. | L0 and L1 per shared validation levels; L2 evidence as applicable to the reviewed bakeoff scope. | blocked by later gate |
| WP-010 | Add one replaceable candidate generator only if WP-009 selects it. | DES-013; IF-003; applicable REQ/SPEC/CR rows from WP-009 decision | Separate capability adapter, backend dossier, removal/rollback path. | Explicit WP-009 selection and new authorization. | Generator L2; every candidate rechecked; backend vocabulary remains private. | L0 and L1 per shared validation levels; L2 exit. | blocked by WP-009 decision |
| WP-011 | Qualify stronger claim classes only where independently checkable evidence exists. | REQ-006..010, 014, 015, 019, 024, 025, 038; DDES-004; IF-003, 004, 006; CR-* | Claim-specific qualifier/certificate and independent verification fixtures. | Relevant WP-009/010 evidence and accepted claim-specific checker design. | Per-claim L2; unsupported claims remain unavailable. | L0 and L1 per shared validation levels; Per-claim L2 exit. | blocked by claim gate |

## Shared Validation Levels

The pending `VERIFICATION.md` owns exact check IDs and may add commands; it may
not weaken these minimum meanings.

| Level | Minimum package evidence |
|---|---|
| L0 | `cargo fmt --check`; `cargo check --locked --all-targets --all-features`; `cargo clippy --locked --all-targets --all-features -- -D warnings`; focused positive/negative tests; `git diff --check`. |
| L1 | L0 plus `cargo test --locked --all-targets --all-features`; doctests; retained fixture replay; permutation/replay checks; MSRV 1.85.0 lane; dependency/source/license inspection. |
| L2 | Required L1 on current stable and MSRV across Windows/Linux, plus applicable property, fuzz, differential-oracle, mutation, substitution, stale, overflow, limit, cancellation, custody, claim-removal, packaging, and adopter/consumer evidence. |

The first package that creates Cargo files must commit `Cargo.lock`, set Rust
2024/MSRV 1.85.0, use `#![forbid(unsafe_code)]`, and confirm the package name,
registry collision posture, license metadata, repository metadata, dependency
inventory, and release intent before manifest creation. `switchyard-core`
remains provisional until that check. The first slice stays one library
package; a workspace or second package needs the later package's explicit entry
decision.

## WP-001 — Exact Foundation

### Product contract

Represent opaque identities and revisions, scenario-local ticks, durations,
exact quantities/scales, half-open intervals, finite occurrences, ordered
operations, resource requirements, constraint categories, applicability,
policy ownership, custody declarations, and immutable basis bonds. Admission
either yields a complete finite accepted basis or a typed invalid/unsupported/
denied result. It never yields feasibility.

### Allowed and forbidden scope

- Allowed after authorization: root manifest/lockfile, one library source tree,
  focused tests, and package documentation.
- Forbidden: generator, search, comparison, repair, CLI, serialization,
  filesystem/network, civil-time expansion, domain vocabulary, solver/backend,
  logging initialization, public compatibility promise, or RLINE dependency.

### Exit evidence

- exact arithmetic and `TryFrom` boundary tests, including overflow/underflow;
- half-open touching/overlap/separation fixtures;
- duplicate/missing identity, cycle/order, horizon, unit/scale, applicability,
  stale/conflicting revision, custody, and unsupported-semantics rejection;
- input permutation produces the same accepted basis and diagnostic order; and
- source inspection confirms one package, no unsafe, no ambient I/O, no domain
  policy, and no feasibility result.

Doctrine: SP-02..05, SP-11, SP-12, SP-15; PIT-02, 04, 05, 09..14, 21, 22,
27. L2: not required; later WP-002 core L2 exercises the accepted types.

## WP-002 — Candidate Truth

### Product contract

Accept one complete caller-supplied candidate for one accepted basis; check all
applicable authorized hard constraints using exact arithmetic; return exactly
one primary outcome; order established violations deterministically;
distinguish established conflict from heuristic explanation; retain exact
candidate, accepted-basis, checked-inventory, checker/contract revision,
custody, limit, assumption, qualification, non-authority, and replay bonds.

The candidate-truth fork occurs only after structural completeness, freshness,
representability, limits, cancellation, and internal integrity are settled. An
empty established-violation set returns `feasible candidate`; a nonempty set
returns `candidate violates constraints`. Earlier invalid, stale, internal-
failure, or incomplete states cannot be overwritten by a partial candidate
fact.

The checker neither generates nor improves a candidate. Cancellation,
exhaustion, internal fault, missing evidence, or unsupported semantics cannot
become infeasibility, completeness, optimality, or no repair.

### Entry contract

The separate WP-002 authorization may pass only when all of these are reviewed
at one immutable parent revision:

1. WP-001 L1 evidence and the settled Requirements, Specification, Interfaces,
   and Design candidate-outcome contracts remain current;
2. a family-by-family inventory fixes the exact typed payload, reference kinds,
   applicability, qualification, violation evidence, and deterministic order
   for every constraint family admitted into WP-002;
3. every operation placement, selected alternative/resource, completeness
   rule, and candidate identity/revision field needed by those families has one
   exact representable contract;
4. the frozen independent-oracle domain and both production/oracle projection
   contracts can express the same authorized semantic facts without sharing
   evaluation code;
5. the existing single-library package surface, private API/error changes,
   exact limits/cancellation checkpoints, and rollback unit are fixed with no
   new crate, dependency, serialization, CLI, solver, or ambient I/O; and
6. the core-L2 command/fixture/mutation/custody evidence plan and required role
   lanes have no open P1/P2 finding.

The current WP-001 family/category/reference record is structural admission
truth, not by itself a checkable WP-002 predicate. A family whose full semantics
cannot be represented by the authorized typed payload is rejected or remains
unsupported; the checker cannot infer missing lag, separation, quota, guard,
capacity, selection, or policy meaning from reference order or family name.

### Exit evidence

- every WP-002-applicable primary outcome and downgrade has a retained fixture;
- complete feasible-candidate, candidate-violation, invalid, incomplete, stale,
  internal-failure, input-range, derived-overflow, cancellation-before/after-
  qualification, and resource-limit cases pass with the settled precedence;
- attempts to emit model `infeasible` or `no admissible repair` from WP-002 are
  absent by construction and fail claim-removal/strengthening inspection;
- every authorized constraint payload has positive, boundary, negative,
  malformed/reference-kind, applicability, and deterministic-evidence cases;
- conflicts name only established participating identities/time regions;
- a separately reviewed simple oracle exhaustively agrees over its bounded
  small-instance domain on candidate validity, satisfaction/violation truth,
  and normalized violation tuples without calling production evaluation
  functions;
- candidate/input/constraint permutations preserve truth and total ordering;
- mutation/substitution/claim-removal tests cannot detach or strengthen result;
  and
- MSRV/current-stable Windows/Linux, docs, package, dependency, license, and
  advisory gates satisfy core L2.

Doctrine: SP-02..05, SP-11, SP-12, SP-14, SP-15, SP-17; PIT-02, 05, 09..14,
20, 24, 25, 27. L2: required (`core L2`).

## WP-003 — Neutral Control

### Product contract

Build a test-only, locally authored synthetic job-shop scenario through the
same admission/checking boundary. It uses only jobs, ordered operations,
resource/time/capacity requirements, finite profiles, exact objectives, and
supplied candidates. Requiring train, airport, passenger, worker, workflow,
queue-service, or solver-specific concepts fails neutrality.

### Saturation and queue-policy disposition

The portfolio audit found no mature reusable queue/fairness kernel. WP-003 does
not fill that gap with a runtime dispatcher: WP-001 through WP-008 accept
supplied candidates and execute the checker single-threadedly.

The retained job-shop corpus must still prove:

| Scenario | Required result | Prohibited claim |
|---|---|---|
| Two operations exceed one resource's simultaneous capacity. | `Candidate violates constraints` with exact overlap/capacity evidence. | A queue was formed or a winner selected. |
| A required operation/request is omitted. | Invalid or incomplete candidate according to the accepted completeness contract. | Skipped demand is success or infeasibility. |
| An operation finishes beyond a declared hard latest-finish/deadline bound. | `Candidate violates constraints` on that exact constraint. | General deadline scheduling support. |
| Equal-time conflicts arrive in permuted input order. | Same truth and deterministic diagnostic order. | Diagnostic order is allocation priority. |
| A low-frequency/protected operation is delayed or omitted. | Exact protected/hard violation when declared; otherwise no invented fairness rule. | Starvation prevention or fairness selection. |
| A candidate contains undeclared segmentation/preemption. | Reject under the non-preemptive first baseline. | Preemptive scheduling support. |
| Caller labels FIFO, aging, reservation, backlog, retry, or skip posture. | Preserve it only as declared supported policy/metadata or reject as unsupported; never infer it. | Engine-owned queue policy. |
| One independent branch fails while another is valid. | Directional conflict/partial-status evidence without losing inspected branches. | Runtime task failure propagation. |

Additional fixtures cover touching intervals, serial/parallel operations,
multi-resource operations, setup/separation, zero reserve versus protected
slack, peak/off-peak profiles, permutation, overflow, stale basis, custody
denial, and non-authority labels. All entities and values are invented and
unmistakably synthetic.

Doctrine: all SP-01..18 are inspected; PIT-01..28 are either exercised,
rejected as outside the checker, or assigned to a named later package. L2:
required for job-shop neutrality; it is not an adopter L2.

## WP-004 — Rail Contract Canary

### Product contract

Define minimized synthetic mapping/loss/custody receipt expectations proving
that an ordered rail path can express adapter-declared blocks, junctions,
platforms, headways/separation, protected connections, possessions, recurrence
expansion, calendar/time receipts, profiles, reserves, and authority labels
through the neutral boundary.

SWITCHYARD does not implement a GAUGE adapter or copy rail standards/source
fixtures. The canary cannot close the external adoption gate and cannot render
a candidate as a granted train path.

Exit: round-trip/loss/claim-removal/custody tests, rail-role review, immutable
contract identity, and rollback path pass L1. Doctrine: SP-03..12, SP-17, SP-18;
PIT-03..12, 21, 22, 27, 28.

## WP-005 — Aviation Contract Canary

### Product contract

Define minimized synthetic mapping/loss/custody receipt expectations proving
that a seasonal movement request can express adapter-declared capacity slices,
separation, finite calendars/curfews, profiles, resources, and explicit policy
applicability through the neutral boundary while request, analytical candidate,
and coordinator allocation remain distinct.

SWITCHYARD does not encode historic-right, new-entry, fairness, regulatory, or
coordination policy; implement a TARMAC adapter; or copy airline/airport data.

Exit: round-trip/loss/claim-removal/custody tests, aviation-role review,
immutable contract identity, and rollback path pass L1. Doctrine: SP-03..12,
SP-17, SP-18; PIT-03..12, 21, 22, 27, 28.

## External Adopter and Consumer Gates

GAUGE and TARMAC each own a separate plan, branch, implementation package,
source fixtures, domain review, and adopter L2. Each gate must record:

- an immutable SWITCHYARD contract/commit identity and consumer commit;
- consumer-owned source/custody and synthetic canary records;
- complete mapping, loss, civil/calendar transformation, applicability, and
  authority receipts;
- round-trip, negative, stale, claim-removal/strengthening, and rollback tests;
- both SWITCHYARD and consumer validation results on Windows/Linux where
  supported; and
- an independent domain/authority decision that analytical results were not
  upgraded into allocation, dispatch, safety, or compliance claims.

Only both passing adopter L2 gates open the Consumer Gate. Failure of either
pauses WP-006/007/009/010/011 and triggers a shared-core/domain-local/pivot
review. TRACKER coordinates any cross-repo sequence and pointer snapshot; this
artifact authorizes neither.

## WP-006 — Candidate Comparison

Compare only caller-supplied candidates that carry compatible checked bases and
qualification. Implement explicit lexicographic, epsilon/threshold, Pareto, and
exact-normalized-within-tier postures; retain dimension identity, unit, scale,
direction, owner, applicability, missing state, protected/hard classification,
and deterministic presentation tie order. No default weights or topology exist.

Exit L2 covers dominance boundaries, incomparable candidates, exact ratio
comparison, missing/unevaluated dimensions, profile separation, hard/protected
category swaps, policy revision, hub/direct/feeder eligibility, permutation,
and claim strengthening. No candidate is “best” or “optimal” beyond the exact
declared posture/evidence. Doctrine: SP-01, 02, 05..09, 11, 12, 15..18;
PIT-01..04, 06..08, 10..14, 25..28.

## WP-007 — Repair Semantics

Check caller-supplied repair candidates against an immutable accepted baseline.
Every commitment is fixed, reopenable within exact declared bounds, or outside
scope; every shift/reroute/reassignment/cancellation/capacity change is an
explicit delta with lineage. Recheck the complete affected closure and confirm
the baseline bond immediately before advisory handoff.

An empty supplied candidate set is incomplete/unevaluated, not `no admissible
repair`. That stronger outcome needs independently checked neighborhood
completion and normally remains unavailable until WP-011. No repair generator,
automatic acceptance, or operational actuation is added.

Exit L2 covers each allowed/forbidden relaxation boundary, baseline mutation,
stale handoff, protected slack, missed connections, outage/capacity loss,
residual conflicts, zero-candidate completeness distinction, cancellation,
claim removal, and external accept/reject/revise provenance. Doctrine: SP-06,
09..12, 14, 15, 17, 18; PIT-06, 08..12, 18..21, 24, 27, 28.

## WP-008 — Experiment Harness

Select and implement a versioned scenario document only after schema,
canonicalization, compatibility, hash/content-bond, custody, and migration
decisions receive entry review. Add a separate CLI/harness package only if the
entry evidence proves independent ownership; otherwise keep a test harness over
the library. The core remains I/O-free.

Commands and machine/human renderings may admit, check, replay, compare, or
inspect only already implemented semantics. Exit codes and outputs preserve all
negative classes, withheld state, revision bonds, limits, and non-authority
labels. Debug formatting is not a format.

Exit L2 covers canonical/unknown-version round trips, corrupt/oversized input,
atomic output posture, path safety, compatibility, deterministic rendering,
machine/human parity, exit codes, claim removal, restricted canaries, and
package/release inspection. It adds no generator or networking. Doctrine:
SP-11, 12, 15, 17, 18; PIT-11..14, 21..24, 27, 28.

## WP-009 — Capability Bakeoff

Create frozen, rights-reviewed workload strata only after both adopters and the
relevant comparison/repair contracts exist. Evaluate CP/SAT-style,
MILP/network, hybrid/decomposition, and neighborhood capabilities through the
same minimized interface. Correctness and evidence qualification gate every
measurement; unsupported workloads remain visible.

The manifest records source/custody, inclusion/exclusion, size/structure,
configuration, seed/divergence, toolchain/hardware, warmup/measured runs,
limits/cancellation, diagnostic projection, license/transitives, and removal.
Instrument model/decomposition size so solver substitution cannot hide the
bottleneck. Performance on favorable or toy cases cannot select a backend.

Exit is a reviewed `select`, `select conditionally`, `continue experiment`, or
`select none` decision. A backend dossier and Source Plan reopening are
mandatory for actual licensed/restricted, persistent, networked, process, FFI,
or diagnostic-bearing use. Doctrine: SP-12, 15, 16, 18; PIT-15..20, 24..26, 28.

## WP-010 — Conditional Generator

This package does not exist unless WP-009 and a new review select one exact
capability. It lives behind a replaceable adapter, receives only an authorized
minimized view, returns candidates/evidence/limits, and cannot modify checker
truth. Every candidate is independently admitted and checked.

The package declares bounded work/memory/time/output, cancellation, seeds and
divergence, process/FFI/network/filesystem/telemetry behavior, diagnostic
custody, license/transitives, MSRV/platform support, maintenance owner,
fallback semantics, and complete removal/rollback. Retries never alter the
question silently. Queue, fairness, aging, deadline, or preemption policy is
accepted only as explicit consumer-owned input supported by the neutral
contract; no universal policy is invented.

Exit L2 requires backend-fault, timeout, exhaustion, cancellation at every
boundary, nondeterminism, malformed/duplicate candidate, unavailable feature,
checker disagreement, restricted diagnostic, removal, and clean no-backend
fallback fixtures. Doctrine: SP-13..18; PIT-15..20, 24..28.

## WP-011 — Claim Qualifiers

Add one qualifier at a time for infeasibility, bound, optimality, completeness,
minimality, or no-admissible-repair only when an independent verifier can check
the exact claim over the exact basis and declared scope. A certificate is
evidence submitted to the qualifier, not truth by type or backend provenance.

Exit L2 is separate for every claim class and includes valid, malformed,
substituted, stale, incomplete, overflow, cancellation, unsupported, and
claim-strengthening fixtures plus replay and independent verifier review. A
failed or unavailable qualifier downgrades the claim without mutating the
underlying candidate result. Doctrine: SP-02, 11, 12, 15..18; PIT-02, 10..14,
20, 24..28.

## Doctrine Coverage

| Doctrine range | Primary package destinations | Required disposition |
|---|---|---|
| SP-01..05 | WP-001..003, WP-006 | Promise, exact feasibility, resource-time/capacity/calendar semantics tested before preference. |
| SP-06..10 | WP-003..007 | Whole-network declarations, topology choices, plural tradeoffs, slack, and bounded repair remain explicit. |
| SP-11..15 | WP-001..003, WP-006..011 | Negative states, revision bonds, capacity/concurrency declarations, directional failures, and independent deterministic checks. |
| SP-16..18 | WP-002..011 | Capability bakeoff, non-authoritative explanation, and retained learning/evidence lifecycle. |
| PIT-01..14 | WP-001..008 | Proxy, hidden-rule, profile, topology, saturation, missing/stale, identity/unit, and determinism failures receive contract/fixture controls. |
| PIT-15..20 | WP-003, WP-007, WP-009/010 | Batch/cap/starvation/retry/circuit/failure-propagation are tested as explicit semantics or deferred; no first-slice runtime queue claim. |
| PIT-21..24 | Every package; especially WP-002/003/008 | Execution-time gates, mandatory steps, real deliverables, and complete partial-failure accounting. |
| PIT-25..28 | WP-002/003 and WP-006..011 | Model bottlenecks, anti-overfitting, authority, and persistent pitfall closure evidence. |

## Evidence and Closeout Record

Each implementation pulse must eventually record, using IDs assigned by the
pending proof artifacts:

| Field | Required content |
|---|---|
| Package/basis | WP ID, parent artifact revisions, source/custody decisions, implementation commit, toolchain/platform/configuration. |
| Scope | Changed paths, affected interfaces/modules, exclusions, dependency/feature changes, rollback unit. |
| Verification | L0/L1/L2 command, environment, exit/result, retained output pointer, and known limitation. |
| Validation | Applicable scenario, role/consumer, expected promise, observed outcome, negative/null behavior, and acceptance decision. |
| Doctrine | Applicable SP/PIT IDs, structural control, adversarial fixture, status, owner, and reopening trigger. |
| Claims | Exact supported claim, evidence strength, non-claims, authority/custody projection, and downgrade behavior. |
| Review | Required role lanes, findings/dispositions, open risks, compatibility/release decision, and closure signer. |

## Orphan and Scope Check

- [x] REQ-001 through REQ-043 are assigned through WP-001..011 and/or the
  external adopter gates as mapped in the Implementation Plan.
- [x] SPEC-001 through SPEC-031, IF-001 through IF-012, DES-001 through
  DES-015, DDES/DIF rows, ARCH-001 through ARCH-014, and CR-001 through CR-014
  have package or external-gate destinations.
- [x] SP-01 through SP-18 and PIT-01 through PIT-28 have proof/disposition
  destinations.
- [x] Every package names an owner, entry, affected surface, exit, level,
  rollback boundary, custody posture, and forbidden claim.
- [x] GAUGE/TARMAC adoption and RLINE extraction remain separate repository
  decisions; TRACKER-relative builds are forbidden.
- [x] WP-001 is closed at L1 and WP-002 at core L2; no solver/backend is
  selected and no runtime queue/fairness capability is claimed.
- [x] WP-002 candidate violation is candidate-local; model infeasibility and no
  repair remain later qualified claims, and structural family tags alone do not
  authorize checker semantics.

## Gate

This artifact reached fixed point when the `.roles` review had no open P1/P2
and all controlled deferrals named Verification, Validation, Trace, Review,
external adopter gates, or a later conditional package. WP-001 is closed at L1
and WP-002 at core L2. WP-003 through WP-011, cross-repo adopter work, and
generic RLINE extraction retain their own later gates.

The WP-002 entry and core-L2 reviews are retained in `signals/roles/check/`.
No later work package inherits that authorization.
