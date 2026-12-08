---
skill: roles-check
topic: switchyard-implementation-plan-deep-validation
date: 2026-08-21
roles_used: 8
p1_count: 0
verdict: NEEDS-WORK
---

# SWITCHYARD Implementation Plan Deep Validation

## Artifact Identification

Primary artifact: `docs/vtrace/IMPLEMENTATION_PLAN.md`

Consistency basis: `PRODUCT_PLAN.md`, all settled VTRACE artifacts through
`CODE_RIGOR.md`, the R-series reuse audit, the active wave, and the prior
standard-depth Implementation Plan review.

Artifact type: pre-code implementation sequence and cross-repo adoption plan.

Domain signals: scheduling/optimization, exact arithmetic, Rust packaging,
rail/aviation adapters, disruption repair, authority, source custody,
capability benchmarking, and portfolio dependency ownership.

Depth: deep. Missing allocation or an unresolved cross-artifact contradiction is
treated as failure rather than an implicit later deferral.

## Role Selection

All eight installed roles are required. Each material risk in the plan crosses
at least two lenses: computational truth and Rust boundaries; domain semantics
and authority; repair and human acceptance; or fixtures and source custody.

## Scheduling Researcher

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Design assigns the winning solver/dependency decision to a pre-code capability bakeoff, but the plan places the executable bakeoff at WP-007 after six implementation packages. | P2 | Sequencing / DDES-003 | Split the concept: complete a pre-code paper/fixture protocol decision that explicitly selects **no generator for WP-001..006**, then retain WP-007 as the later empirical bakeoff that can authorize WP-008. |
| 2 | The source-to-sequence table contains no REQ IDs even though the VTRACE template requires every accepted requirement to map to a package or explicit disposition. | P2 | Source-to-Sequence Mapping | Add REQ-001..043 ranges to candidate packages now; let TRACE later bind them to exact tests/evidence. |
| 3 | Model infeasibility, bound, optimality, and explanation-minimality qualification have no distinct planned capability/package; WP-008 says only “generator.” | P2 | WP-003 / WP-008 | Add a conditional qualifier/proof package or explicitly defer each claim class as unavailable until a named package is reviewed. |
| 4 | Repair checking precedes domain neutrality/adoption despite the Product Plan placing disruption repair after rail and aviation adoption. | P3 | WP-005 / Product Plan | Reconcile the two baselines: either move repair semantics after split adopter proofs or amend Product Plan to distinguish passive repair-record checking from repair generation. |
| 5 | Workload balance is stated but no required family/stratum or anti-cherry-picking selection rule is allocated. | P3 | Verification and Validation Constraints | Require the future Validation plan to name strata, inclusion/exclusion rules, frozen corpus revision, and null/unsupported reporting. |

## Rail Capacity Planner

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | WP-006 combines job-shop, GAUGE, and TARMAC work, which cannot be one independently closable branch/PR across three ownership boundaries. | P2 | Sequencing / Branch Control | Split neutral job-shop, GAUGE rail, and TARMAC aviation adoption into separate packages and gates. |
| 2 | WP-005 repair precedes the rail adoption gate, contrary to Product Plan sequencing and before real path/headway semantics prove the repair model. | P2 | WP-005 / WP-006 | Put rail/aviation baseline adoption before domain repair, or restrict the earlier package to neutral immutable diff primitives with no domain repair claim. |
| 3 | The planned rail validation names paths, headways, and connections but omits possessions, recurrence/calendar receipts, platform/junction resources, and the cyclic timetable promised by the first scenario. | P2 | Verification and Validation Constraints | Restore the full REQ-021/README rail minimum in the GAUGE package. |
| 4 | “GAUGE-shaped” can mean a synthetic imitation rather than a GAUGE-owned adapter and accepted scenario. | P3 | WP-006 | Require GAUGE-owned revision, adapter, fixture custody, review, and child commit as exit evidence. |
| 5 | A failed rail adoption merely blocks “the affected package”; it does not trigger the Product Plan consumer-gate decision about whether SWITCHYARD remains shared infrastructure. | P3 | Stop Rules | Add an explicit pause/pivot review when either real adopter path fails. |

## Aviation Slot Coordinator

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | The combined WP-006 prevents independent aviation acceptance and rollback and blurs TARMAC ownership. | P2 | Sequencing / Cross-Repo Control | Create a separate TARMAC-owned adoption package after the neutral job-shop package. |
| 2 | The plan requires capacity slices and separation but omits seasonal horizon/calendar transformation receipts and explicit request/candidate/coordinator-allocation round trips as package exit criteria. | P2 | Verification and Validation Constraints | Carry the complete SPEC-017/IF-011 semantics into the aviation package. |
| 3 | Fairness, historic-right, new-entry, and regulatory-policy preservation are not named in the deep validation constraints. | P3 | Domain Boundary | Add contrasting TARMAC fixtures proving those declarations remain adapter-owned or explicitly non-applicable. |
| 4 | No aviation-specific stop condition prevents an analytically feasible candidate from proceeding when allocation-policy evidence is missing. | P3 | Stop Rules | Make missing policy/authority mapping a hard adapter-package failure with no allocation rendering. |
| 5 | “Second consumer” in the RLINE trigger is ambiguous and could count TARMAC/GAUGE adapters that never consume the proposed exact kernel directly. | P3 | WP-RLINE-001 | Require two direct kernel consumers with the same generic trait/error/conformance semantics. |

## Disruption Operations Lead

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Product Plan places disruption repair after both adopter paths; the Implementation Plan puts repair before either, with no explicit rationale for the baseline change. | P2 | Sequencing | Reconcile or formally amend the parent plan before Work Packages settles. |
| 2 | WP-005 covers supplied candidates but has no explicit external-decision handoff artifact tying accept/reject/revise action to a new provenance record. | P2 | Product / Process / Evidence Split | Assign the advisory handoff contract and its non-mutation test to WP-003 or the later adopter package. |
| 3 | The empty supplied-set language remains easy to confuse with the primary `no admissible repair` outcome even though the caveat is correct. | P3 | Source Mapping note | Require a distinct incomplete/unevaluated representation and prohibit rendering an empty supplied set as a repair result. |
| 4 | Cancellation and exhaustion are tested in WP-003 before repair/bakeoff capabilities exist, but the plan does not require those tests to repeat for every later capability. | P3 | WP-003 / WP-007 / WP-008 | Inherit limit/cancellation fault matrices in every capability-bearing package. |
| 5 | No package owns stale-baseline behavior during a disruption that changes after candidate checking but before external handoff. | P3 | WP-003 / WP-005 | Add a handoff-time rebond/recheck fixture or explicit stale refusal contract. |

## Safety and Authority Guardian

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Design and Interfaces defer authorization, principals, redaction, and retention mechanics to a Source Plan, but Source Plan is absent from the pre-code artifact list. | P2 | Baseline Inputs / Readiness Gate | Add `SOURCE_PLAN.md` (or explicitly named equivalent) as a required pre-code artifact; implementation cannot open custody-sensitive surfaces without it. |
| 2 | Product Plan requires a CLI/scenario harness, yet no planned package owns its commands, exits, machine output, or non-authority rendering. | P2 | Sequencing / DDES-002 / DIF-003 | Add a later explicit harness/CLI package, gated after stable core contracts and before any user-facing release. |
| 3 | WP-008 can introduce a backend adapter without a named pre-exposure capability-surface inspection for actuation, network, filesystem, and unrestricted diagnostics. | P3 | WP-008 | Make safety/custody capability inspection an entry and exit criterion. |
| 4 | “Customer-visible product behavior” appears before adopter validation and could be read as release readiness. | P3 | Product / Process / Evidence Split | Rename to “planned product behavior” until Validation and final Review pass. |
| 5 | The plan prohibits engine acceptance but does not allocate tests for downstream renderers attempting to strengthen “candidate” into “safe,” “approved,” or “allocated.” | P3 | WP-006 | Add strengthening/removal mutations to each adopter round trip, not only generic claim-removal fixtures. |

## Rust Systems Engineer

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | WP-006 requires WP-003 L2, while Code Rigor defines L2 partly through integration/adoption evidence that WP-006 is meant to create, producing a potentially circular gate. | P2 | Sequencing / Validation Ladder | Define package-specific L2: WP-003 can close with exhaustive/oracle/release evidence; adopter integration becomes WP-006 L2. |
| 2 | DDES-009 requires persistence, cache, concurrency, process isolation, deployment, and remote-execution dispositions in the pre-code plan; only “no network/filesystem” is addressed. | P2 | Implementation Thesis / Source Mapping | Add an explicit first-slice disposition for every DDES-009 item and reopening triggers for later changes. |
| 3 | DDES-002 and DIF-003 assign public API, serialization, CLI, and error decisions to Code Rigor/pre-code planning, but the sequence allocates only errors and defers the rest without a named package. | P2 | Risks / Sequencing | Name contract-format and harness/CLI packages or explicit trigger-based deferrals before the final gate. |
| 4 | One branch/PR per work package conflicts with a combined cross-repo WP-006 and a child-owned WP-RLINE-001. | P2 | Branch Control | Split packages by repository owner and move portfolio orchestration to TRACKER. |
| 5 | The independent checker oracle has no owner, maximum exhaustive domain, or criterion for declaring the corpus sufficient. | P3 | Verification Constraints | Assign owner and require the Verification plan to specify bounded domains, coverage argument, and oracle-change review. |

## Scope Keeper

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | WP-RLINE-001 is a cross-repo package planned inside a child repo even though TRACKER owns cross-repo waves and dependency adoption. | P2 | Sequencing / Cross-Repo Control | Replace it with a conditional extraction candidate; require a later TRACKER portfolio wave before RLINE work starts. |
| 2 | The plan says all accepted sources will be traced later but omits REQ-001..043 from its own source-to-package map, contrary to the Implementation Plan contract. | P2 | Source-to-Sequence Mapping | Map requirements now; TRACE later deepens evidence linkage rather than repairing planning coverage. |
| 3 | Repair-before-adoption contradicts Product Plan without a change-control record, so two current planning baselines disagree. | P2 | Sequencing | Reconcile the sequence and record which artifact owns the authoritative order. |
| 4 | `switchyard-core` is treated as a selected package name although Code Rigor calls it provisional and no package-name/release collision check exists. | P3 | Implementation Thesis | Keep the physical “one library package” decision but mark the final Cargo/package identity as a Work Package entry decision. |
| 5 | The plan combines implementation sequencing, adoption orchestration, and portfolio extraction; this makes its readiness decision broader than SWITCHYARD alone. | P3 | Scope | Keep SWITCHYARD packages local and link outward to adopter/portfolio plans with independent decisions. |

## Source Custody Auditor

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | The required Source Plan is missing despite unresolved authorization, credential, storage, encryption, retention, aggregation, and redaction mechanics. | P2 | Baseline Inputs / DDES-007 | Add it to the blocking pre-code chain with ownership and role review. |
| 2 | WP-007 mentions benchmark custody but no package owns corpus admission, licensing, citation, frozen revisions, or redistribution manifests. | P2 | WP-007 / Verification Constraints | Add a benchmark-corpus manifest and custody gate before measurements count as selection evidence. |
| 3 | Cross-repo adapter fixtures have no declared canonical owner, pointer/update policy, or rule preventing copied restricted material from diverging. | P2 | WP-006 / Cross-Repo Control | Keep source fixtures consumer-owned; SWITCHYARD retains minimized synthetic/contract fixtures and immutable pointers/receipts. |
| 4 | Solver/backend license, transitive source, telemetry, and diagnostic-retention checks are inherited only generally from Code Rigor. | P3 | WP-007 / WP-008 | Make a backend-specific supply-chain/custody dossier an explicit exit artifact. |
| 5 | The future RLINE conformance corpus lacks an explicit license/provenance and generated-versus-copied fixture policy. | P3 | WP-RLINE-001 | Require synthetic-first, independently redistributable conformance fixtures in the future TRACKER/RLINE wave. |

## Synthesis

Roles reviewed: 8

P1 blockers: 0 | P2 issues: 22 | P3 notes: 18

Verdict: NEEDS-WORK

Top finding: the Implementation Plan cannot yet serve as the source for
`WORK_PACKAGES.md` because its ordering and ownership conflict with the Product
Plan, the Design's pre-code bakeoff language, and TRACKER's cross-repo authority.

Cross-role consensus: split owner boundaries, add the missing Source Plan and
CLI/harness/proof allocations, map every requirement, and distinguish the
pre-code no-solver decision from the later empirical generator bakeoff.

The strong core remains valid: exact admission, independent checking, truthful
qualification, explicit comparison, immutable baselines, consumer-owned policy,
and evidence-gated RLINE extraction all survive this review.

## Three Required Amendments

1. **Reconcile sequence and package ownership.** Split job-shop, GAUGE, and
   TARMAC packages; reconcile repair ordering with `PRODUCT_PLAN.md`; move RLINE
   orchestration to a conditional TRACKER portfolio wave; remove the WP-003/WP-006
   L2 circularity.
2. **Close planning coverage.** Map REQ-001..043; allocate infeasibility/bound/
   optimality qualifiers, CLI/scenario harness, serialization/public-contract
   decisions, and every DDES-009 runtime disposition; add the missing Source
   Plan to the blocking artifact chain.
3. **Separate two bakeoffs and strengthen custody.** Record a pre-code decision
   that WP-001..006 use no generator, retain WP-007 as the later empirical
   bakeoff for WP-008, and require frozen custody-complete workload/adopter/
   conformance manifests plus package-specific stop rules.

## Fixed-Point Consequence

No P1 issue invalidates the product thesis or exact checker-first architecture.
However, the 22 open P2 findings reopen `IMPLEMENTATION_PLAN.md` under the
repository fixed-point rule. Do not open `WORK_PACKAGES.md` until the three
amendment groups are applied and this deep review is rerun.
