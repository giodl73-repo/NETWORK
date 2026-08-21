---
skill: roles-check
topic: switchyard-implementation-plan-deep-revalidation
date: 2026-08-21
roles_used: 8
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# SWITCHYARD Implementation Plan Deep Revalidation

## Artifact Identification

Primary artifact: amended `docs/vtrace/IMPLEMENTATION_PLAN.md`.

Consistency basis: Product Plan, all settled VTRACE artifacts through Code
Rigor, TRACKER ownership rules, the R-series audit, and the prior deep review's
40 findings.

Depth: deep. All eight installed roles reviewed five concerns each. The notes
below are non-blocking carry-forward obligations for the named later artifact or
gate; no P1 or P2 finding remains in the Implementation Plan.

## Scheduling Researcher

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Pre-code and empirical bakeoffs are now distinct. | P3 | Pre-code Capability Decision | Confirmed: WP-001..008 select no generator/solver; WP-009 is a separately gated empirical bakeoff. |
| 2 | Stronger proof claims are separately allocated. | P3 | WP-011 | Confirmed: infeasibility, bound, optimality, completeness, and minimality remain unavailable without an accepted independent check. |
| 3 | All 43 requirements and all 31 specifications map to the sequence. | P3 | Source-to-Sequence Mapping | TRACE must later bind every mapped item to exact tests and evidence; it no longer repairs a planning orphan. |
| 4 | Repair now follows both real adopter gates. | P3 | Sequencing | Confirmed aligned with Product Plan; WP-007 checks supplied candidates only. |
| 5 | Benchmark anti-cherry-picking controls are allocated. | P3 | Verification/Validation Constraints | Validation must instantiate frozen strata, inclusion/exclusion, unsupported/null, and custody records. |

## Rail Capacity Planner

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | SWITCHYARD rail canary and GAUGE adoption are separately owned. | P3 | WP-004 / external gate | Confirmed: no cross-repo work package; GAUGE owns its plan, fixtures, branch, and PR. |
| 2 | Rail proof contains the full accepted minimum. | P3 | Validation Constraints | Confirmed: cyclic path, blocks, junctions, platforms, headways, connections, possessions, recurrence, and calendar receipts. |
| 3 | Rail repair cannot precede a proven rail baseline. | P3 | Consumer Gate / WP-007 | Confirmed: both adopter gates precede comparison and repair. |
| 4 | Rail authority-label strengthening is adversarially tested. | P3 | Adopter L2 | GAUGE gate must fail attempts to turn a candidate into a granted/safe/approved path. |
| 5 | Failed rail adoption has a product-level consequence. | P3 | Stop Rules | Confirmed: Consumer Gate pauses/pivots shared-core expansion rather than merely skipping a fixture. |

## Aviation Slot Coordinator

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | SWITCHYARD aviation canary and TARMAC adoption are separately owned. | P3 | WP-005 / external gate | Confirmed: no combined child package; TARMAC owns its plan, fixtures, branch, and PR. |
| 2 | Seasonal time/capacity semantics are visible. | P3 | Validation Constraints | Confirmed: seasonal horizon, calendar receipts, capacity slices, separation, and request/candidate/allocation labels. |
| 3 | Aviation policy remains adapter-owned. | P3 | TARMAC gate | Fairness, historic rights, new entry, and regulatory applicability require contrasting TARMAC evidence. |
| 4 | Missing allocation-policy evidence fails closed. | P3 | Stop Rules / authority tests | Confirmed: no allocation rendering and no shared-core expansion on a failed adopter gate. |
| 5 | RLINE extraction requires direct consumers. | P3 | Portfolio candidate | Confirmed: adapter status alone cannot satisfy the two-consumer trigger. |

## Disruption Operations Lead

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Repair sequencing matches the controlling Product Plan. | P3 | WP-007 | Confirmed: neutral truth and both adopters precede comparison/repair. |
| 2 | Empty supplied repairs cannot become `no admissible repair`. | P3 | Claim note | Confirmed: empty means incomplete/unevaluated unless exact completion is independently checked. |
| 3 | Human acceptance is a new provenance event. | P3 | Claim note / WP-007 | Confirmed: accept/reject/revise never mutates or strengthens engine evidence. |
| 4 | Handoff freshness is explicit. | P3 | WP-007 | Baseline rebond/recheck immediately precedes handoff; mismatch returns stale with no current handoff. |
| 5 | Later capabilities inherit limit/cancellation faults. | P3 | Verification Constraints | Confirmed: every capability-bearing package repeats before/after-qualification boundary tests. |

## Safety and Authority Guardian

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Source Plan is now a blocking pre-code artifact. | P3 | Baseline Inputs / Readiness | Confirmed: principals, credentials, encryption, storage, retention, aggregation, redaction, and disclosure cannot be inferred later. |
| 2 | CLI/harness authority surfaces have a named package. | P3 | WP-008 | Commands, exits, machine/human output, compatibility, and non-claims require a new gate after stable contracts. |
| 3 | Domain renderers receive strengthening/removal attacks. | P3 | External adopter gates | Confirmed for analytical, safety, approval, allocation, and dispatch labels. |
| 4 | No package owns operational acceptance. | P3 | Boundary / handoff | Confirmed across core, adapters, CLI, generator, and qualifier packages. |
| 5 | Backend exposure receives an explicit dossier. | P3 | WP-009 / WP-010 | Safety/custody inspection covers unsafe, FFI, process, network, filesystem, telemetry, diagnostics, and rollback. |

## Rust Systems Engineer

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Core and adopter L2 gates are no longer circular. | P3 | Validation-Level Ownership | Confirmed: WP-002 core L2 is oracle/release evidence; external adopter L2 is later and independent. |
| 2 | Every DDES-009 mechanism has a first-slice disposition. | P3 | Runtime Dispositions | Persistence/cache absent, concurrency single-threaded, remote execution prohibited, and reopening triggers named. |
| 3 | Package identity remains provisional. | P3 | Implementation Thesis | First Work Package must confirm Cargo/package identity before manifest creation. |
| 4 | Public API, serialization, and CLI are explicitly deferred. | P3 | WP-008 / Runtime Dispositions | Private in-memory types carry no accidental compatibility promise before that entry review. |
| 5 | Oracle independence has an owner and sufficiency contract. | P3 | Verification Constraints | Verification owns bounded domains, maximum size, coverage argument, mutation policy, and separate algorithm review. |

## Scope Keeper

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | RLINE extraction is no longer a child work package. | P3 | Portfolio candidate | Confirmed: future TRACKER portfolio wave, upstream release, adopter migration, then pointer snapshot. |
| 2 | Each work package now has one repository owner. | P3 | Sequencing / Branch Control | SWITCHYARD canaries and external GAUGE/TARMAC adoption gates have independent decisions and commits. |
| 3 | Product Plan ordering is authoritative and matched. | P3 | Sequencing | Foundation/job shop → rail → aviation → Consumer Gate → comparison/repair. |
| 4 | First-slice solver posture is bounded and explicit. | P3 | Pre-code Capability Decision | “No solver” applies through WP-008 and does not prejudge WP-009. |
| 5 | Process vocabulary remains outside the product. | P3 | Product / Process Split | Work Packages, gates, roles, evidence, and readiness do not become scheduling commands/schema terms. |

## Source Custody Auditor

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | The missing custody artifact is now a blocker, not an implicit deferral. | P3 | Source Plan / Readiness | Source Plan is the next separately reviewed VTRACE deliverable. |
| 2 | Capability workload custody has a concrete manifest. | P3 | WP-009 | Frozen revision, source/license/redistribution, strata, selection, configuration, environment, and unsupported/null results are required. |
| 3 | Consumer fixtures remain with their custodians. | P3 | External adopter gates | SWITCHYARD retains minimized synthetic contract fixtures plus immutable pointers/receipts only. |
| 4 | Backend supply-chain and diagnostic custody are explicit. | P3 | Backend dossier | License/transitives, telemetry, retention, unsafe/I/O behavior, owner, and rollback are mandatory. |
| 5 | Future RLINE corpus custody is bounded. | P3 | Portfolio candidate | Two direct consumers and a synthetic-first, independently redistributable conformance corpus are required by the future TRACKER wave. |

## Synthesis

Roles reviewed: 8

P1 blockers: 0 | P2 issues: 0 | P3 notes: 40

Verdict: APPROVED-WITH-CONDITIONS

Top finding: the plan now separates SWITCHYARD-owned implementation, external
adopter proof, later capability selection, and portfolio extraction without
leaving an accepted requirement or authority boundary unallocated.

Cross-role consensus: the exact checker-first/no-solver opening is sound, and
the next risk-bearing work belongs in Source Plan—not in code or Work Packages.

## Amendments Confirmed

1. Sequencing and ownership now match Product Plan and TRACKER, with independent
   job-shop, SWITCHYARD canary, GAUGE, TARMAC, Consumer Gate, repair, bakeoff,
   generator, qualifier, and portfolio decisions.
2. Planning coverage now includes all NEED/CONOPS/REQ/SPEC/ARCH/IF/DES/CR inputs,
   Source Plan, CLI/public-contract work, stronger proof claims, and all first-
   slice runtime dispositions.
3. Custody, stop, oracle, L2, cancellation, stale-handoff, authority, backend,
   and direct-consumer RLINE controls are explicit and assigned.

## Fixed-Point Consequence

The previous 22 P2 and 18 P3 findings are resolved in the amended plan. The 40
P3 entries above are verified carry-forward obligations with named destinations,
not open plan defects. `IMPLEMENTATION_PLAN.md` returns to fixed point with
implementation still deferred. `SOURCE_PLAN.md` is next; Work Packages remains
unopened until Source Plan settles.
