# Implementation Plan

## Scope and Decision

Repo: SWITCHYARD

Implementation baseline: settled left-side VTRACE artifacts through Code Rigor.

Decision: `deferred` pending `SOURCE_PLAN.md`, `WORK_PACKAGES.md`,
`VERIFICATION.md`, `VALIDATION.md`, `TRACE.md`, and final `REVIEW.md`. This plan
selects a build sequence; it does not authorize Cargo, Rust, a solver, a public
contract, or cross-repo work.

## Baseline Inputs

| Artifact | Status | Notes |
|---|---|---|
| `MISSION.md` | settled | Product-neutral feasibility, explanation, repair, replay, service-success, and authority boundary. |
| `CONOPS.md` | settled | Rail, aviation, disruption, negative-result, replay, profile, and network-form workflows. |
| `REQUIREMENTS.md` | settled | REQ-001 through REQ-043. |
| `SPECIFICATION_BASELINE.md` | settled | SPEC-001 through SPEC-031 and contract families. |
| `ARCHITECTURE.md` | settled | Neutral core, adapters, capabilities, evidence, custody, harness, and authority responsibilities. |
| `INTERFACES.md` | settled | IF-001 through IF-012 semantic boundaries. |
| `DESIGN.md` | settled | Exact model, independent checker, explicit comparison, bounded repair, and capability bakeoff. |
| `CODE_RIGOR.md` | settled | Rust 2024/MSRV 1.85.0, exact arithmetic, one first package, and L0/L1/L2 policy. |
| `SOURCE_PLAN.md` | pending | Must resolve authorization principals, credentials, source/fixture custody, derivation, aggregation, encryption, storage, retention, redaction, and disclosure mechanics. |
| `WORK_PACKAGES.md` | pending | Must turn the sequence below into independently closable contracts. |
| `VERIFICATION.md` | pending | Must define executable requirement/spec/design/code checks. |
| `VALIDATION.md` | pending | Must define user/domain scenarios and acceptance roles. |
| `TRACE.md` | pending | Must prove complete source-to-test-to-evidence coverage. |
| `REVIEW.md` | pending | Owns the final pre-code authorization decision. |

## Implementation Thesis

Build trustworthy checking before search. The first coherent Rust capability
admits one exact finite scheduling basis and checks a caller-supplied complete
candidate deterministically. It can therefore prove useful correctness behavior
without choosing a solver. Qualification and replay follow the checker; explicit
comparison and bounded baseline-relative repair follow only after their evidence
contracts work. Domain adapters prove neutrality before a generator is selected.

The implementation begins as one library package with focused modules, retained
fixtures, and no network/filesystem behavior. `switchyard-core` is a provisional
working identity only; the first Work Package must confirm the Cargo/package
name and collision/release posture before creating a manifest. Logical seams do
not become crates, plugins, services, or public schemas until a later package
demonstrates separate ownership and compatibility needs.

## Pre-code Capability Decision

The pre-code proof chain compares the four capability families and records this
bounded decision: **WP-001 through WP-008 select no candidate generator, solver
product, solver SDK, or backend dependency.** Callers supply concrete candidates
to the checker/comparison/repair surfaces. This satisfies the pre-code solver
boundary without claiming that a family has won empirical performance.

A later executable bakeoff may authorize a generator only after the neutral
checker and two real adopters exist. That empirical bakeoff is a new gate, not a
retroactive condition on the solver-free first slice.

## Sequencing

| Order | Product capability | Expected product surface | Candidate work package | Entry dependency |
|---:|---|---|---|---|
| 1 | Exact identifiers, ticks, quantities, intervals, constraints, finite basis, and admission errors. | One provisional library package; private model/admission modules; unit/property fixtures. | WP-001 Exact Foundation | Final pre-code gate naming WP-001. |
| 2 | Deterministic independent checking, established violations, outcome mapping, qualification/non-claims, evidence bonds, replay, and bounded cancellation/resource behavior for one supplied complete candidate. | Checker/qualification/replay modules and exhaustive small fixtures. | WP-002 Candidate Truth | WP-001 L1. |
| 3 | Same-boundary synthetic job-shop scenario harness proving transport-neutral core behavior. | Test-only harness and synthetic fixtures; no public serialization/CLI. | WP-003 Neutral Control | WP-002 core L2. |
| 4a | Rail mapping contract canary. | SWITCHYARD-owned minimized synthetic contract fixtures and loss/custody receipt expectations. | WP-004 Rail Contract | WP-003 L2. |
| 4b | GAUGE-owned rail adoption and cyclic timetable proof. | GAUGE adapter and source fixtures in a GAUGE-owned plan/package; SWITCHYARD is referenced by released/committed contract identity only. | GAUGE adoption gate (external; not a SWITCHYARD WP) | WP-004 L1; separate GAUGE branch/PR and adopter L2. |
| 5a | Aviation mapping contract canary. | SWITCHYARD-owned minimized synthetic contract fixtures and loss/custody receipt expectations. | WP-005 Aviation Contract | WP-003 L2. |
| 5b | TARMAC-owned aviation adoption and seasonal declared-capacity proof. | TARMAC adapter and source fixtures in a TARMAC-owned plan/package; SWITCHYARD is referenced by released/committed contract identity only. | TARMAC adoption gate (external; not a SWITCHYARD WP) | WP-005 L1; separate TARMAC branch/PR and adopter L2. |
| Gate A | Two-adopter shared-infrastructure decision. | Review evidence referencing independent GAUGE and TARMAC adopter commits. | Consumer Gate | Both external adopter gates pass L2. Failure pauses shared-core expansion and triggers domain-local/pivot review. |
| 6 | Explicit lexicographic, epsilon, Pareto, and exact-normalized comparison of supplied candidates. | Comparison module; no generator and no universal weights. | WP-006 Candidate Comparison | Consumer Gate passes. |
| 7 | Immutable baseline-relative repair-difference checking for supplied candidates and external advisory handoff; no neighborhood generator. | Repair-difference/handoff modules and complete/incomplete/null fixtures. | WP-007 Repair Semantics | WP-006 L1; rail and aviation baselines proven. |
| 8 | Versioned experimental scenario document and CLI/harness over the same analytical boundary. | Separate harness/CLI package only if ownership is demonstrated; commands, exit codes, machine/human output, compatibility fixtures. | WP-008 Experiment Harness | WP-003 L2 and stable core contracts; Source Plan accepted. |
| 9 | Empirical capability-family bakeoff for CP/SAT, MILP/network, hybrid/decomposition, and neighborhood approaches. | Test-only or adapter-owned capability ports; frozen workload/custody manifests and measurements. | WP-009 Capability Bakeoff | Both external adopter gates pass L2; WP-006/007 as applicable; Verification/Validation accepted. |
| 10 | First candidate generator and backend isolation, only if selected by the empirical bakeoff. | Separate replaceable capability adapter; backend dossier; no public solver vocabulary. | WP-010 Generator | WP-009 reviewed decision; no default otherwise. |
| 11 | Claim-specific infeasibility, bound, optimality, completeness, or minimality qualifiers, only where checkable evidence exists. | Separate qualifier boundary and certificates/replay; unsupported claims remain unavailable. | WP-011 Claim Qualifiers | Relevant WP-009/010 evidence and independent checker design. |
| Portfolio candidate | Optional generic exact-kernel extraction and adopter migration. | Future TRACKER-owned portfolio wave; RLINE upstream release first, SWITCHYARD adoption/deletion second. | Not a SWITCHYARD work package | Two direct consumers prove the same generic trait, error semantics, and conformance corpus. |

## Source-to-Sequence Mapping

| Source IDs | Candidate package(s) | Disposition |
|---|---|---|
| NEED-001 through NEED-008; CO-SCN-001 through CO-SCN-006 | WP-001 through WP-008 plus external adopter gates | Core feasibility/truth/replay/custody, neutral job shop, real rail/aviation adoption, comparison/repair, and experiment-harness flows. |
| NEED-009 through NEED-013; CO-SCN-007; CO-SCN-008 | WP-004 through WP-008 plus external adopter gates | Profile, accessibility, network form, resilience, and separate consumer-owned value dimensions. |
| REQ-001 through REQ-005; REQ-016; REQ-017; REQ-020; REQ-023; REQ-026; REQ-028 through REQ-030; REQ-042 | WP-001 / WP-003 | Exact admitted basis, category/identity/freshness, neutral boundary, custody/applicability/profile declarations, and policy ownership. |
| REQ-006 through REQ-010; REQ-018; REQ-019; REQ-024; REQ-025; REQ-027; REQ-031; REQ-038; REQ-043 | WP-002 / WP-003 | Outcome truth, qualification, replay, handoff/non-authority, minimized custody, per-profile status, and claim integrity. |
| REQ-021; REQ-024 through REQ-028; REQ-030 through REQ-043 | WP-004 plus external GAUGE adoption gate | SWITCHYARD rail contract canary plus GAUGE-owned real adoption and applicable service, policy, authority, and custody proof. |
| REQ-022; REQ-024 through REQ-028; REQ-030 through REQ-043 | WP-005 plus external TARMAC adoption gate | SWITCHYARD aviation contract canary plus TARMAC-owned real adoption and applicable service, policy, authority, and custody proof. |
| REQ-011 through REQ-015; REQ-029 through REQ-043 | WP-006 / WP-007 | Explicit candidate comparison, immutable bounded repair, service/network/resilience tradeoffs, and external acceptance boundary. |
| REQ-001 through REQ-010; REQ-016 through REQ-020; REQ-023 through REQ-031; REQ-038; REQ-042; REQ-043 | WP-008 | Experimental scenario/CLI expression and rendering of already implemented semantics; it creates no new truth. |
| REQ-006 through REQ-010; REQ-014; REQ-015; REQ-019; REQ-024; REQ-025; REQ-027; REQ-038; REQ-043 | WP-009 through WP-011 | Capability behavior, checked candidate/proof claims, limits, nondeterminism, safe handoff, and custody. |
| SPEC-001 through SPEC-005; DES-001 through DES-005; CR-003/004/008/009 | WP-001 | Exact basis, category separation, admission, identity, and baseline bonds. |
| SPEC-006 through SPEC-009; SPEC-013; SPEC-014; DES-006 through DES-008; IF-004/005/006/008; CR-002 through CR-006; CR-010/013/014 | WP-002 | Independent checking, evidence, outcomes, replay, diagnostics, and bounded failure. |
| SPEC-015; SPEC-018 through SPEC-021; IF-001/002/010/012; CR-011/014 | WP-003 | Neutral control, harness, custody, handoff, and authority non-claims. |
| SPEC-016; SPEC-018 through SPEC-031; IF-009/010/011 | WP-004 plus external GAUGE adoption gate | Rail contract canary and GAUGE-owned applicable service/custody proof. |
| SPEC-017 through SPEC-031; IF-009/010/011 | WP-005 plus external TARMAC adoption gate | Aviation contract canary and TARMAC-owned applicable service/custody proof. |
| SPEC-010 through SPEC-012; SPEC-021 through SPEC-030; DES-009 through DES-012; IF-007/009 | WP-006 / WP-007 | Comparison and immutable bounded repair over supplied candidates. |
| IF-005/008/012; DDES-002; DIF-003 | WP-008 | Versioned scenario and experimental CLI/harness contract. |
| DES-013; IF-003 | WP-009 / WP-010 | Evidence-gated capability evaluation and replaceable generation. |
| DDES-004; IF-003/004/006 | WP-011 | Claim-specific proof/certificate and independent qualification. |
| ARCH-010; R-series audit | future TRACKER portfolio wave | Conditional generic extraction only after demonstrated direct reuse. |
| ARCH-001 through ARCH-009; ARCH-011 through ARCH-014 | WP-001 through WP-011 plus Source Plan and external adopter gates | Preserve neutral/adaptor/capability/evidence/custody/harness/authority, local-only, workload-claim, evidence-qualification, and resource/cancellation allocations while physical seams remain evidence-gated. |
| CR-001 through CR-014 | Every implementation package | Inherited; package-specific checks remain required. |

No accepted source is declared satisfied by process documentation alone. The
future `TRACE.md` must map every REQ/SPEC/IF/DES/CR item to exact verification,
validation, and evidence rows before implementation authorization.

WP-007 may reject or qualify supplied repair candidates. An empty supplied set
maps to `incomplete evaluation` or an explicitly unevaluated repair set, never a
repair conclusion. It cannot emit `no admissible repair` unless separately checked
completion evidence covers the exact declared neighborhood and bounds. That
claim normally remains unavailable until WP-011 accepts such evidence. Likewise,
no package selects, accepts, publishes, grants, or dispatches a candidate;
human/consumer authority remains outside the engine. An external accept/reject/
revise decision is a new provenance artifact, never a mutation or strengthening
of the analytical result. Immediately before handoff, the engine must confirm
the baseline bond is current or return `stale result` with no current handoff.

## Boundary and Integration Rules

| Boundary | First owner | Allowed integration | Forbidden coupling |
|---|---|---|---|
| Exact model/admission/checker | SWITCHYARD core | Pure in-memory calls and caller-supplied values. | Civil-time databases, domain policy, backend-native model, I/O, or authority decisions. |
| Qualification/evidence/replay | SWITCHYARD core | Immutable basis/result references and structured minimized diagnostics. | Relabeling backend status, unrestricted payloads, mutable evidence, or display text as contract. |
| Comparison/repair | SWITCHYARD core | Explicit consumer-declared posture and immutable baseline differences. | Hidden scalar weights, hard relaxation, baseline mutation, or automatic acceptance. |
| GAUGE mapping | GAUGE-owned adapter | Ordered path/resource/headway/connection/possession/recurrence/time translation, cyclic scenario, loss receipt, and round-trip fixtures. | Rail standards/policy in core or analytical candidate rendered as a granted train path. |
| TARMAC mapping | TARMAC-owned adapter | Seasonal horizon/calendar receipt, movement/capacity-slice/separation translation, request/candidate/allocation distinction, policy applicability, loss receipt, and round-trip fixtures. | Aviation fairness/historic-right/new-entry/regulatory policy in core or analytical candidate rendered as an allocated slot. |
| Candidate generation | Replaceable capability adapter | Minimized neutral view in; candidates/evidence/limits out; all candidates rechecked. | Solver types/status as public truth or fallback retry that changes semantics silently. |
| Generic extraction candidate | TRACKER plans; RLINE implements after proof | Released generic exact kernel plus synthetic-first conformance corpus; SWITCHYARD migrates only afterward. | Child-owned cross-repo wave, TRACKER-relative build, product vocabulary, speculative API, or product-to-product dependency. |

## Branch, Commit, and Cross-Repo Control

- Use one branch and PR per settled work package; do not mix VTRACE-only closeout
  with unrelated product changes.
- Keep the repository compiling and L0-clean after every implementation commit.
  Push only after L1; merge/adoption requires the package's declared L2 evidence.
- Every work package has exactly one owning repository. Adoption uses separate
  GAUGE/TARMAC and SWITCHYARD packages/branches/PRs with immutable commit and
  mapping-receipt references. TRACKER must authorize and plan any future RLINE
  extraction as a portfolio wave. In that wave, implement/release upstream
  first, migrate the adopter second, and update TRACKER pointers only after
  child histories are pushed and reproducible.
- Revert at the work-package boundary. Stored evidence is never silently
  rewritten; compatibility or replay changes create a new revision.
- Changes to numeric posture, outcome meaning, authority labels, checker
  independence, package boundary, MSRV, unsafe policy, or dependency direction
  reopen the owning design/rigor review before implementation continues.

## Product / Process / Evidence Split

| Package | Planned product behavior | Implementation area | VTRACE-only closeout |
|---|---|---|---|
| WP-001 | Accept or structurally reject an exact neutral scheduling basis. | Exact model and admission. | Status, trace, review, and evidence ledger rows. |
| WP-002 | Check a concrete candidate and return truthful qualified outcomes/replay. | Checker, qualification, limits, replay, minimized diagnostics. | Fixture inventory and coverage records. |
| WP-003 | Prove neutral core behavior on a synthetic job shop. | Test-only same-boundary harness. | Neutrality decision and evidence pointers. |
| WP-004 | Define the neutral rail mapping canary without owning rail policy. | SWITCHYARD synthetic contract fixtures and receipt expectations only. | Rail-role contract review; external GAUGE adopter gate remains separate. |
| WP-005 | Define the neutral aviation mapping canary without owning aviation policy. | SWITCHYARD synthetic contract fixtures and receipt expectations only. | Aviation-role contract review; external TARMAC adopter gate remains separate. |
| WP-006 | Compare supplied candidates under explicit posture. | Exact comparison operations. | Method review and coverage records. |
| WP-007 | Describe/check bounded changes and external advisory handoff. | Repair difference, qualification, stale recheck. | Disruption/authority review records. |
| WP-008 | Run versioned experiments through the same boundary. | Scenario document and optional CLI/harness package. | Compatibility, command, and rendering review. |
| WP-009/010 | Evaluate and conditionally generate candidates. | Capability harness/adapters. | Bakeoff decision and backend dossier. |
| WP-011 | Qualify stronger claim classes when independently checkable. | Proof/certificate qualifier. | Claim-specific verification evidence. |

VTRACE stages, work packages, readiness, roles, and evidence-ledger mechanics are
not SWITCHYARD product commands or scheduling schema vocabulary.

## Verification and Validation Planning Constraints

The pending proof artifacts must define:

1. L0/L1/L2 commands from Code Rigor, including MSRV/current-stable and
   Windows/Linux lanes;
2. an independent simple oracle and exhaustive small-instance corpus for the
   checker, not code shared with the implementation under test; Verification
   owns it and must fix its bounded domains, coverage argument, maximum size,
   mutation policy, and separately reviewed algorithm;
3. retained positive, negative, overflow, permutation, stale, cancellation,
   claim-removal, restricted-data, and authority-label fixtures;
4. job-shop neutrality before separate GAUGE and TARMAC packages; the GAUGE
   proof includes a consumer-owned cyclic timetable with ordered paths, blocks,
   junctions, platforms, headways, connections, possessions, recurrence and
   calendar receipts; the TARMAC proof includes a consumer-owned seasonal plan,
   capacity slices, separation, calendar receipts, request/candidate/allocation
   labels, and explicit fairness/historic-right/new-entry/regulatory-policy
   applicability without moving that policy into SWITCHYARD;
5. peak, midday, evening, overnight, weekday/weekend, hub/direct/feeder,
   accessibility, last-mile, service-value, and resilience scenarios without
   declaring universal policy;
6. workload-balanced capability measurements with a frozen corpus manifest,
   source/license/redistribution and inclusion/exclusion posture, strata,
   configuration, limits,
   hardware/toolchain, seeds/divergence, correctness, evidence strength, and
   unsupported-feature results; and
7. stop rules: a failed neutrality proof, incomplete checker oracle, open P1/P2,
   or missing custody/authority evidence blocks the affected package; failure of
   either real adopter triggers a Consumer Gate pause/pivot decision before
   comparison, repair, generator, or shared-core expansion.

The oracle must be independently implemented from the production checker and
compare semantic results, not reuse production evaluation functions. If written
in Rust, it remains a deliberately simple test-only enumerator with a separately
reviewed algorithm; a second language is optional, not presumed independent.

Every capability-bearing package repeats invalid/timeout/exhaustion/cancellation
tests at boundaries immediately before and after candidate qualification. The
external GAUGE and TARMAC adopter gates additionally attempt to remove or
strengthen analytical, safety, approval, allocation, and dispatch labels through
domain rendering and must fail closed. Consumer-owned source fixtures remain in the consumer repository;
SWITCHYARD retains only minimized synthetic/contract fixtures plus immutable
pointers and loss/custody receipts.

WP-009 and WP-010 require a backend dossier covering license and transitive
source, MSRV/platform support, unsafe/FFI/process/network/filesystem behavior,
telemetry, diagnostic retention, nondeterminism, limits/cancellation, evidence
strength, maintenance owner, and removal/rollback. WP-011 keeps every stronger
claim unavailable unless its exact independent check passes.

## First-slice Runtime Dispositions

| Deferred mechanism | WP-001 through WP-003 disposition | Reopening trigger |
|---|---|---|
| Persistence | None; immutable values live only for the caller invocation. | Retained artifacts or restart/recovery requirement. |
| Cache | None. | Measured repeated-work need with identity/invalidation design. |
| Concurrency | Single-threaded observable semantics; no parallel checker work. | Workload evidence plus deterministic merge/cancellation proof. |
| Process isolation | Not applicable because no backend executes. | WP-009 capability experiment. |
| Deployment | Local embeddable library/test harness only; no service or daemon. | Independently reviewed consumer/deployment requirement. |
| Remote execution | Prohibited. | New Architecture, custody/security, and Code Rigor gate. |
| Network | No core or test-harness network behavior. | Source/backend package with Source Plan authorization. |
| Filesystem | Core has none; test fixtures use repository-declared paths only. | WP-008 versioned scenario/CLI package and Source Plan. |
| Public API/serialization | Private Rust modules and in-memory types; no compatibility promise. | WP-008 entry review after stable semantics. |

## Validation-Level Ownership

- WP-001 L1 covers exact types/admission; no adoption claim.
- WP-002 **core L2** means MSRV/current-stable and Windows/Linux gates,
  exhaustive independent-oracle comparison, property/fuzz/mutation/limit tests,
  docs/package inspection, and all result-class fixtures. It does not require an
  adopter and therefore does not create a circular WP-003/WP-004 gate.
- WP-003 L2 proves job-shop neutrality through the same analytical boundary.
- WP-004 and WP-005 close as SWITCHYARD contract-canary packages. The external
  GAUGE and TARMAC adoption gates each have independent **adopter L2** in the
  owning repository with consumer-owned fixtures, adopter and SWITCHYARD test
  suites, mapping/custody/loss receipts, domain and authority review, immutable
  child commit references, and rollback evidence.
- WP-006 onward define their own L2 in `WORK_PACKAGES.md`; no earlier L2 silently
  claims later capability coverage.

## Risks

| ID | Risk | Mitigation | Owner |
|---|---|---|---|
| RISK-IMP-001 | Model/API freezes before the checker reveals its real seam. | One package, private modules by default, schema/CLI deferred. | Rust Systems Engineer |
| RISK-IMP-002 | Generator convenience defines feasibility truth. | Checker-first sequence; generators arrive only after both adopter gates and the WP-009 bakeoff. | Scheduling Researcher |
| RISK-IMP-003 | Rail or aviation policy leaks into the neutral model. | Job-shop first; separate loss-recording adopter packages; domain role gates. | GAUGE/TARMAC owners |
| RISK-IMP-004 | Repair silently relaxes commitments or hides no-result status. | Immutable baseline, explicit bounds, supplied-candidate phase, complete/incomplete distinction. | Disruption Operations Lead |
| RISK-IMP-005 | Analytical output becomes an operational decision. | Persistent non-authority labels and handoff/claim-removal validation. | Safety and Authority Guardian |
| RISK-IMP-006 | RLINE duplicates or prematurely generalizes SWITCHYARD. | TRACKER-owned future wave, two direct-consumer trigger, separate upstream release, equivalence test, adopter deletion. | TRACKER, RLINE, and SWITCHYARD maintainers |
| RISK-IMP-007 | Benchmarks select a solver from toy or favorable cases. | Balanced retained workload families and correctness/evidence gates before performance. | Scheduling Researcher |
| RISK-IMP-008 | Fixtures leak restricted or misleading source material. | Synthetic-first corpus, custody metadata, pointer-only/restricted tests, minimized outputs. | Source Custody Auditor |

## Readiness Gate

Implementation remains blocked. This plan reaches fixed point when all roles
agree the sequence and boundaries are sound, but implementation begins only
after Source Plan, Work Packages, Verification, Validation, Trace, and final
Review settle and `REVIEW.md` explicitly authorizes WP-001 under the no-solver
decision. WP-008 through WP-011 require their own later gates. Generic RLINE
extraction is not a SWITCHYARD package and requires a future TRACKER portfolio
wave even if WP-001 is authorized.
