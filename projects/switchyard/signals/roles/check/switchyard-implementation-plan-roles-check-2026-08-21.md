---
skill: roles-check
topic: switchyard-implementation-plan
date: 2026-08-21
roles_used: 8
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# SWITCHYARD Implementation Plan Roles Check

## Artifact Identification and Selection

The artifact is a high-risk pre-code implementation sequence spanning exact
Rust arithmetic, scheduling claims, rail/aviation adapters, disruption repair,
capability evaluation, source custody, and cross-repo kernel extraction. All
eight installed roles are therefore selected at standard depth.

## Scheduling Researcher

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Supplied repair candidates cannot establish exhaustive `no admissible repair`. | P2 | Sequencing | Fixed: WP-005 requires separately checked neighborhood completion evidence for that claim. |
| 2 | The generator might be selected before neutral-domain evidence. | P3 | Sequencing | Fixed: bakeoff follows job-shop/GAUGE/TARMAC neutrality proof. |
| 3 | Performance might dominate correctness/evidence in the bakeoff. | P3 | Planning constraints | Resolved: correctness, evidence strength, unsupported features, and limits are retained alongside performance. |

## Rail Capacity Planner

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | A generic fixture could omit ordered path, headway, or connection semantics. | P2 | Validation constraints | Fixed: all three are mandatory in the GAUGE round-trip plan. |
| 2 | Rail policy could become a core constraint family default. | P3 | Boundaries | Resolved by consumer-owned loss-recording adapters and contrasting job-shop proof. |
| 3 | An analytical path must never be rendered as granted. | P3 | Boundary rules | Resolved by persistent authority/non-claim tests. |

## Aviation Slot Coordinator

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Aviation validation did not explicitly require capacity-slice and separation preservation. | P2 | Validation constraints | Fixed: both and request/allocation labels are now named. |
| 2 | Solver output might be confused with coordinator allocation. | P3 | Boundaries | Resolved: adapters preserve request, candidate, and allocation distinctions. |
| 3 | Fairness/historic-right policy must remain outside features and core defaults. | P3 | Plan-wide | Resolved by Code Rigor inheritance and consumer-owned policy boundary. |

## Disruption Operations Lead

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | The plan must explicitly keep repair acceptance with a human/consumer authority. | P2 | Source mapping / boundaries | Fixed: no package selects or accepts a candidate. |
| 2 | Repair completeness and empty supplied candidates were ambiguous. | P3 | Sequencing | Fixed with the separate completion-evidence rule. |
| 3 | Baseline mutation could simplify implementation at the cost of auditability. | P3 | WP-005 | Resolved: immutable baseline-relative change accounting is an entry invariant. |

## Safety and Authority Guardian

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Candidate selection/acceptance authority needed an implementation-wide prohibition. | P2 | Source mapping | Fixed: the prohibition now applies to every package. |
| 2 | Non-authority labels need removal/strengthening tests. | P3 | Planning constraints | Resolved through retained claim-removal and authority-label fixtures. |
| 3 | Backend-native diagnostics can exceed safe handoff scope. | P3 | WP-003 / Code Rigor inheritance | Resolved by minimized diagnostics and custody tests. |

## Rust Systems Engineer

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | An oracle sharing production functions would not independently test the checker. | P2 | Verification constraints | Fixed: separate algorithm/implementation and semantic comparison are required. |
| 2 | A second implementation language is not automatically independent. | P3 | Verification constraints | Fixed: independence is algorithmic/reviewed; second language is optional. |
| 3 | Crate/service proliferation could precede stable ownership seams. | P3 | Implementation thesis | Resolved: one package and private modules by default. |

## Scope Keeper

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | A settled implementation plan might be mistaken for code authorization. | P2 | Scope / Readiness Gate | Fixed: decision is deferred until five named artifacts and explicit WP authorization. |
| 2 | Conditional RLINE work could enter the critical path. | P3 | Sequencing | Resolved: WP-RLINE-001 is optional, cross-repo, and separately gated. |
| 3 | VTRACE vocabulary could leak into the product API. | P3 | Product/process split | Resolved by explicit non-product boundary. |

## Source Custody Auditor

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Capability benchmarks require configuration and source custody as well as timing. | P2 | Planning constraints | Fixed: workloads, configuration, hardware/toolchain, limits, seeds, and unsupported results are retained. |
| 2 | Transport fixtures could contain restricted operational data. | P3 | Planning constraints | Resolved by synthetic-first, pointer-only/restricted, and minimized-output tests. |
| 3 | Cross-repo builds must not rely on the TRACKER checkout. | P3 | Branch/cross-repo control | Resolved: upstream release precedes adopter migration; reproducibility is independent. |

## Synthesis

Roles reviewed: 8

P1 blockers: 0 | P2 issues: 8 | P3 notes: 16

Verdict: APPROVED-WITH-CONDITIONS

Top finding: a supplied-candidate repair phase cannot claim exhaustive failure;
`no admissible repair` requires checked completion for the exact neighborhood.

Cross-role consensus: checker truth, human authority, domain policy, benchmark
evidence, and generic-kernel ownership must stay separate throughout sequencing.

## Amendments Applied

1. Restricted WP-005 claim strength and made human/consumer acceptance external.
2. Strengthened rail and aviation round-trip obligations.
3. Required an independently implemented checker oracle and evidence-complete
   capability measurements.

All P2 findings are fixed. P3 findings are fixed or assigned to the named
pending proof artifact/work package. The plan reaches role fixed point, while
implementation remains deferred exactly as the artifact states.
