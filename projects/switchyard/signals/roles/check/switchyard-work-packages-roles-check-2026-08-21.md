---
skill: roles-check
topic: switchyard-work-packages
date: 2026-08-21
roles_used: 8
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# SWITCHYARD Work Packages Roles Check

## Artifact

Artifact: `docs/vtrace/WORK_PACKAGES.md`

Type: pre-code implementation work-package contracts.

Depth: standard. All eight roles apply because the packages allocate exact
scheduling behavior, domain canaries, disruption repair, capability experiments,
source custody, future Rust, authority handoff, and process gates.

## Scheduling Researcher

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Queue/starvation fixtures could accidentally authorize a dispatcher or candidate generator in WP-003. | P2 | WP-003 | Fixed: the corpus checks supplied candidates only; queue policy is preserved/rejected, never executed or selected. |
| 2 | WP-006 comparison must consume checked compatible candidates. | P3 | WP-006 | Resolved with checked-basis/qualification entry and no universal winner/optimality. |
| 3 | WP-011 stronger claims require independent claim-specific verification. | P3 | WP-011 | Resolved with one-at-a-time qualifier L2 and unavailable/downgrade behavior. |

## Rail Capacity Planner

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | A SWITCHYARD rail canary could be mistaken for GAUGE adoption or a granted path. | P2 | WP-004 / gates | Fixed: canary L1 and external GAUGE adopter L2 are separate, with authority claim-removal evidence. |
| 2 | Cyclic paths require calendar/recurrence and ordered resource/connection receipts. | P3 | WP-004 | Resolved as required canary/adopter evidence rather than core rail policy. |
| 3 | Protected slack cannot be scored away before disruption evidence. | P3 | WP-004/006/007 | Resolved through separate reserve identity, protected categories, and repair bounds. |

## Aviation Slot Coordinator

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | A SWITCHYARD aviation canary could be mistaken for TARMAC adoption or an allocated slot. | P2 | WP-005 / gates | Fixed: canary L1 and external TARMAC adopter L2 are separate; request/candidate/allocation labels cannot strengthen. |
| 2 | Historic rights, new entry, fairness, curfew, and regulation remain adapter-owned. | P3 | WP-005 | Resolved through policy-applicability preservation and explicit core prohibition. |
| 3 | Seasonal capacity bases require exact finite calendar receipts. | P3 | WP-005 | Assigned to TARMAC adopter L2 with SWITCHYARD loss/round-trip canary. |

## Disruption Operations Lead

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | An empty supplied repair set could be mislabeled no admissible repair. | P2 | WP-007 | Fixed: it remains incomplete/unevaluated absent independently checked neighborhood completion, normally WP-011. |
| 2 | Handoff must recheck staleness after repair evaluation. | P3 | WP-007 | Resolved with immediate pre-handoff baseline-bond check. |
| 3 | Retry/circuit evidence must expose stranded work rather than only protect execution. | P3 | WP-003/009/010 | Assigned to WP-009/010 backend evidence; WP-003 only preserves or rejects declared labels and claims no runtime catch-up. |

## Safety and Authority Guardian

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Package closure or L2 could read as operational safety/approval. | P2 | Execution Contract / gates | Fixed: levels support only named analytical claims; separate authority decisions cannot mutate results. |
| 2 | CLI/rendering can strengthen claims even when the core is correct. | P3 | WP-008 | Resolved through machine/human parity and claim-removal/strengthening tests. |
| 3 | External accept/reject/revise must be new provenance. | P3 | WP-007 / adopter gates | Resolved explicitly with no allocation, dispatch, or actuation surface. |

## Rust Systems Engineer

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | The provisional package name and one-package boundary needed an execution-time gate. | P2 | Shared levels / WP-001 | Fixed: name collision, license/repo metadata, lockfile, MSRV, unsafe, dependency, and release posture precede manifest creation. |
| 2 | L2 meanings after WP-005 were previously underdefined. | P3 | WP-006..011 | Fixed with package-specific adversarial L2 evidence. |
| 3 | Schema/CLI and backend boundaries could create premature packages. | P3 | WP-008..010 | Resolved with independent-ownership entry decisions and core I/O isolation. |

## Scope Keeper

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Listing eleven packages could be interpreted as authorization for all. | P2 | Scope / table | Fixed: every package is blocked; final Review can open WP-001 only, and later gates remain independent. |
| 2 | CRAFTWORKS/ARCADE lessons could expand SWITCHYARD into workflow orchestration. | P3 | WP-003 | Resolved: no runtime queue/dispatcher, task orchestration, or generic workflow model. |
| 3 | RLINE extraction is not a SWITCHYARD package. | P3 | External gates / orphan check | Resolved as a future TRACKER-owned wave after two-consumer proof. |

## Source Custody Auditor

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Later bakeoff/backend packages could acquire or persist sources under the first-slice Source Plan. | P2 | WP-009/010 | Fixed: actual licensed/restricted, persistent, networked, process, FFI, or diagnostic-bearing use reopens Source Plan and needs a dossier. |
| 2 | Rail/aviation source fixtures must remain consumer-owned. | P3 | WP-004/005 / gates | Resolved with synthetic canaries and immutable mapping/loss/custody receipts only. |
| 3 | Queue-gap fixtures must remain invented rather than disguised operational records. | P3 | WP-003 | Resolved through locally authored synthetic entities/values and persistent labeling. |

## Synthesis

Roles reviewed: 8

P1 blockers: 0 | P2 issues: 8 | P3 notes: 16

Verdict: APPROVED-WITH-CONDITIONS

Top finding: package planning must convert queue/fairness failure lessons into
checker fixtures without silently authorizing a runtime scheduler, generator,
or domain policy.

Cross-role consensus: preserve exact truth, consumer policy, source ownership,
negative outcomes, deterministic evidence, bounded repair, and external
authority at every package boundary.

## Amendments Applied

1. Separated queue-like model fixtures from runtime scheduling/generation.
2. Split SWITCHYARD contract canaries from consumer-owned adopter L2 and
   strengthened repair/authority handoff gates.
3. Added package-specific entry, L2, custody, name/package, and later-backend
   reopening controls.

All P2 findings are fixed. P3 findings are fixed or assigned to Verification,
Validation, external adopter L2, or a named conditional package. Work Packages
reaches fixed point with implementation still blocked.
