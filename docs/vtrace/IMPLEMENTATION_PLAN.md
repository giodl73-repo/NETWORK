# Implementation Plan

## Scope and Decision

Repo: SWITCHYARD

Implementation baseline: settled left-side VTRACE artifacts through Code Rigor.

Decision: `deferred` pending `WORK_PACKAGES.md`, `VERIFICATION.md`,
`VALIDATION.md`, `TRACE.md`, and final `REVIEW.md`. This plan selects a build
sequence; it does not authorize Cargo, Rust, a solver, or a public contract.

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

The implementation begins as one `switchyard-core` library package with focused
modules, retained fixtures, and no network/filesystem behavior. Logical seams do
not become crates, plugins, services, or public schemas until a later work
package demonstrates separate ownership and compatibility needs.

## Sequencing

| Order | Product capability | Expected product surface | Candidate work package | Entry dependency |
|---:|---|---|---|---|
| 1 | Rust foundation plus exact identifiers, ticks, quantities, intervals, constraints, finite basis, and admission errors. | One library package; model/admission modules; unit/property fixtures. | WP-001 Exact Foundation | Final pre-code gate only. |
| 2 | Deterministic independent checking of one supplied complete candidate, with established violations and stable ordering. | Checker module and exhaustive small synthetic fixtures. | WP-002 Candidate Checker | WP-001 L1. |
| 3 | Primary outcome mapping, qualification/non-claims, evidence bonds, replay classes, and resource/cancellation behavior. | Qualification/replay modules and retained outcome fixtures. | WP-003 Truthful Outcomes | WP-002 L1. |
| 4 | Explicit lexicographic, epsilon, Pareto, and exact-normalized comparison of supplied candidates. | Comparison module; no generator and no universal weights. | WP-004 Candidate Comparison | WP-003 L1. |
| 5 | Immutable baseline-relative change accounting and checking of supplied repair candidates; no neighborhood generator yet. | Repair-difference module and null/complete distinction fixtures. | WP-005 Repair Semantics | WP-004 L1. |
| 6 | Same-boundary job-shop, GAUGE-shaped rail, and TARMAC-shaped aviation fixtures with loss and authority checks. | Consumer-local fixture adapters plus core contract tests. | WP-006 Neutrality Proof | WP-003 L2; WP-005 if repair is exercised. |
| 7 | Capability-family bakeoff harness for CP/SAT, MILP/network, hybrid/decomposition, and neighborhood approaches. | Test-only or adapter-owned capability ports; retained workloads and measurements. | WP-007 Capability Bakeoff | Verification/Validation accepted; WP-006 L2. |
| 8 | First candidate generator and any backend isolation selected by the bakeoff and evidence gate. | Separate replaceable capability boundary if justified. | WP-008 Generator | WP-007 reviewed decision; no default otherwise. |
| 9 | Optional RLINE exact-kernel extraction and SWITCHYARD adoption/deletion. | Separate RLINE wave/release, conformance corpus, then SWITCHYARD dependency migration. | WP-RLINE-001 (cross-repo, conditional) | Repeated stable generic seam plus second consumer; not on critical path. |

## Source-to-Sequence Mapping

| Source IDs | Candidate package(s) | Disposition |
|---|---|---|
| SPEC-001 through SPEC-005; DES-001 through DES-005; CR-003/004/008/009 | WP-001 | Exact basis, category separation, admission, identity, and baseline bonds. |
| SPEC-006 through SPEC-009; DES-006 through DES-008; IF-004; CR-002 through CR-006 | WP-002 / WP-003 | Independent checking, claim-specific evidence, outcomes, diagnostics, and bounded failure. |
| SPEC-010 through SPEC-012; DES-009 through DES-012; IF-007 | WP-004 / WP-005 | Explicit comparison and immutable bounded repair semantics over supplied candidates. |
| SPEC-013 / SPEC-014; IF-006 | WP-003 | Replay basis and reproducibility. |
| SPEC-015 through SPEC-018; IF-001/002/011/012; CR-011/014 | WP-006 | Neutrality, domain mapping, harness, handoff, and authority non-claims. |
| SPEC-019 / SPEC-020 / SPEC-031; IF-009/010; CR-010/014 | WP-003 / WP-006 | Custody, minimized diagnostics, authorization, and lineage. |
| SPEC-021 through SPEC-025; IF-005/008 | WP-001 / WP-004 / WP-006 | Applicability, profiles, accessibility, network forms, and attributable consequences. |
| SPEC-026 through SPEC-030; IF-007/008 | WP-004 / WP-005 / WP-006 | Value categories, tradeoffs, resilience, policy ownership, and non-claims. |
| DES-013; IF-003 | WP-007 / WP-008 | Evidence-gated capability selection and replaceable generation. |
| ARCH-010; R-series audit | WP-RLINE-001 | Conditional generic extraction only after demonstrated reuse. |
| CR-001 through CR-014 | Every implementation package | Inherited; package-specific checks remain required. |

No accepted source is declared satisfied by process documentation alone. The
future `TRACE.md` must map every REQ/SPEC/IF/DES/CR item to exact verification,
validation, and evidence rows before implementation authorization.

WP-005 may reject or qualify supplied repair candidates and describe an empty
supplied set, but it cannot emit `no admissible repair` unless separately checked
completion evidence covers the exact declared neighborhood and bounds. That
claim normally remains unavailable until a later capability supplies such
evidence. Likewise, no package selects, accepts, publishes, grants, or dispatches
a candidate; human/consumer authority remains outside the engine.

## Boundary and Integration Rules

| Boundary | First owner | Allowed integration | Forbidden coupling |
|---|---|---|---|
| Exact model/admission/checker | SWITCHYARD core | Pure in-memory calls and caller-supplied values. | Civil-time databases, domain policy, backend-native model, I/O, or authority decisions. |
| Qualification/evidence/replay | SWITCHYARD core | Immutable basis/result references and structured minimized diagnostics. | Relabeling backend status, unrestricted payloads, mutable evidence, or display text as contract. |
| Comparison/repair | SWITCHYARD core | Explicit consumer-declared posture and immutable baseline differences. | Hidden scalar weights, hard relaxation, baseline mutation, or automatic acceptance. |
| GAUGE/TARMAC mappings | Consumer-owned adapters | Loss-recording translation and round-trip fixtures. | Domain standards/policy in core or analytical candidate rendered as allocation. |
| Candidate generation | Replaceable capability adapter | Minimized neutral view in; candidates/evidence/limits out; all candidates rechecked. | Solver types/status as public truth or fallback retry that changes semantics silently. |
| RLINE extraction | RLINE after proof | Released generic exact kernel plus shared conformance corpus. | TRACKER-relative build, product vocabulary, speculative API, or product-to-product dependency. |

## Branch, Commit, and Cross-Repo Control

- Use one branch and PR per settled work package; do not mix VTRACE-only closeout
  with unrelated product changes.
- Keep the repository compiling and L0-clean after every implementation commit.
  Push only after L1; merge/adoption requires the package's declared L2 evidence.
- A cross-repo package uses separate branches, commits, tests, and PRs in each
  child. Implement/release the upstream first; migrate the adopter second;
  update TRACKER pointers only after child histories are pushed and reproducible.
- Revert at the work-package boundary. Stored evidence is never silently
  rewritten; compatibility or replay changes create a new revision.
- Changes to numeric posture, outcome meaning, authority labels, checker
  independence, package boundary, MSRV, unsafe policy, or dependency direction
  reopen the owning design/rigor review before implementation continues.

## Product / Process / Evidence Split

| Package | Customer-visible product behavior | Implementation area | VTRACE-only closeout |
|---|---|---|---|
| WP-001 | Accept or structurally reject an exact neutral scheduling basis. | Exact model and admission. | Status, trace, review, and evidence ledger rows. |
| WP-002 | Check a concrete candidate and report exact established violations. | Independent checker. | Fixture inventory and coverage records. |
| WP-003 | Return truthful qualified outcomes and replay identity. | Qualification, limits, replay, minimized diagnostics. | Gate decision and evidence pointers. |
| WP-004 | Compare supplied candidates under explicit posture. | Exact comparison operations. | Method review and coverage records. |
| WP-005 | Describe/check bounded changes from an immutable baseline. | Repair difference and qualification. | Work-package closure records. |
| WP-006 | Preserve consumer semantics and authority boundary across mappings. | Consumer-local adapters/fixtures. | Role decisions and validation records. |
| WP-007/008 | Evaluate and conditionally generate candidates. | Capability harness/adapters. | Bakeoff decision and benchmark custody. |
| WP-RLINE-001 | Reusable exact kernel for multiple products. | RLINE first, adopter migration later. | Portfolio dependency sequencing record. |

VTRACE stages, work packages, readiness, roles, and evidence-ledger mechanics are
not SWITCHYARD product commands or scheduling schema vocabulary.

## Verification and Validation Planning Constraints

The pending proof artifacts must define:

1. L0/L1/L2 commands from Code Rigor, including MSRV/current-stable and
   Windows/Linux lanes;
2. an independent simple oracle and exhaustive small-instance corpus for the
   checker, not code shared with the implementation under test;
3. retained positive, negative, overflow, permutation, stale, cancellation,
   claim-removal, restricted-data, and authority-label fixtures;
4. job-shop neutrality before transport adapters, then GAUGE and TARMAC
   round-trips with domain reviewers, including ordered rail paths/headways/
   connections and aviation capacity slices/separation/request-allocation labels;
5. peak, midday, evening, overnight, weekday/weekend, hub/direct/feeder,
   accessibility, last-mile, service-value, and resilience scenarios without
   declaring universal policy;
6. workload-balanced capability measurements with configuration, limits,
   hardware/toolchain, seeds/divergence, correctness, evidence strength, and
   unsupported-feature results; and
7. stop rules: a failed neutrality proof, incomplete checker oracle, open P1/P2,
   or missing custody/authority evidence blocks the affected package.

The oracle must be independently implemented from the production checker and
compare semantic results, not reuse production evaluation functions. If written
in Rust, it remains a deliberately simple test-only enumerator with a separately
reviewed algorithm; a second language is optional, not presumed independent.

## Risks

| ID | Risk | Mitigation | Owner |
|---|---|---|---|
| RISK-IMP-001 | Model/API freezes before the checker reveals its real seam. | One package, private modules by default, schema/CLI deferred. | Rust Systems Engineer |
| RISK-IMP-002 | Generator convenience defines feasibility truth. | Checker-first sequence; generators arrive only after WP-006 and bakeoff. | Scheduling Researcher |
| RISK-IMP-003 | Rail or aviation policy leaks into the neutral model. | Job-shop first; loss-recording consumer adapters; domain role gates. | GAUGE/TARMAC owners |
| RISK-IMP-004 | Repair silently relaxes commitments or hides no-result status. | Immutable baseline, explicit bounds, supplied-candidate phase, complete/incomplete distinction. | Disruption Operations Lead |
| RISK-IMP-005 | Analytical output becomes an operational decision. | Persistent non-authority labels and handoff/claim-removal validation. | Safety and Authority Guardian |
| RISK-IMP-006 | RLINE duplicates or prematurely generalizes SWITCHYARD. | Two-consumer trigger, separate upstream release, equivalence test, adopter deletion. | RLINE and SWITCHYARD maintainers |
| RISK-IMP-007 | Benchmarks select a solver from toy or favorable cases. | Balanced retained workload families and correctness/evidence gates before performance. | Scheduling Researcher |
| RISK-IMP-008 | Fixtures leak restricted or misleading source material. | Synthetic-first corpus, custody metadata, pointer-only/restricted tests, minimized outputs. | Source Custody Auditor |

## Readiness Gate

Implementation remains blocked. This plan reaches fixed point when all roles
agree the sequence and boundaries are sound, but implementation begins only
after the remaining pre-code artifacts settle and `REVIEW.md` records an
explicit authorization naming the first work package. WP-007, WP-008, and
WP-RLINE-001 require their own later gates even if WP-001 is authorized.
