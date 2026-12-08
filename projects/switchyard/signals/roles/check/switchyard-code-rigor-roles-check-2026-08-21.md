---
skill: roles-check
topic: switchyard-code-rigor
date: 2026-08-21
roles_used: 8
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# SWITCHYARD Code Rigor Roles Check

## Artifact Identification

- Artifact: `docs/vtrace/CODE_RIGOR.md`
- Type: VTRACE code-rigor and pre-implementation constraint baseline
- Domain signals: exact arithmetic, scheduling/optimization, Rust safety,
  deterministic replay, supply chain, source custody, rail/aviation adapters,
  disruption repair, and authority-sensitive evidence
- Depth: standard

## Role Selection

All installed roles are material. The Scheduling Researcher reviews separation
of computational claims; Rail Capacity Planner and Aviation Slot Coordinator
review domain leakage; Disruption Operations Lead reviews baseline and
cancellation behavior; Safety and Authority Guardian reviews non-claims; Rust
Systems Engineer reviews implementation rigor; Scope Keeper reviews the pre-code
boundary; Source Custody Auditor reviews dependencies, fixtures, and diagnostics.

## Scheduling Researcher

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Exact normalization could be reintroduced as floating-point objective data. | P2 | Exact Representation Rules | Fixed: normalization retains exact numerator/denominator, basis, and comparison rule. |
| 2 | Stable collections alone do not define constraint/conflict evaluation order. | P3 | Exact Representation Rules | Fixed: added total ordering over family and identities; input order is not priority. |
| 3 | Solver completeness could leak through timeout/cancellation. | P3 | CR-013 | Fixed: incomplete search cannot establish infeasibility, no repair, completeness, or optimality. |

## Rail Capacity Planner

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Generic graph reuse could erase exact headway/resource-time semantics. | P2 | Dependency Policy | Fixed by rejecting current floating RLINE graph APIs for hard feasibility and retaining adapter-owned rail semantics. |
| 2 | Equal-tick ordering needs a retained rail-relevant boundary fixture. | P3 | Test Families | Resolved by touching half-open interval/equal-tick tests; GAUGE path/headway fixtures remain an adapter work package. |
| 3 | Civil-time handling must not migrate into the checker. | P3 | Representation Rules | Fixed: finite adapter expansion and receipts are mandatory; core consumes local ticks only. |

## Aviation Slot Coordinator

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | A checked candidate might be rendered as a granted slot. | P2 | CR-014 | Fixed: every result/export retains analytical scope and non-authority labels. |
| 2 | Capacity and fairness policy could enter a generic feature flag. | P3 | Dependency and Feature Policy | Fixed: features cannot change invariant/outcome/authority semantics; policy remains adapter-owned. |
| 3 | Civil-time and cross-day transformation loss needs visibility. | P3 | Data Policy / tests | Resolved through transformation receipts and future adapter loss tests. |

## Disruption Operations Lead

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Cancellation near qualification could create ambiguous partial success. | P2 | CR-013 / tests | Fixed: boundary behavior is explicit and receives before/after-qualification fixtures. |
| 2 | Repair must not mutate the baseline in place. | P3 | Required Test Families | Resolved by mandatory baseline-immutability and changed-commitment tests. |
| 3 | Zero candidate behavior must distinguish complete and incomplete search. | P3 | Required Test Families | Resolved explicitly in test family 7 and CR-013. |

## Safety and Authority Guardian

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Non-authority wording must survive every output boundary, not live only in docs. | P2 | CR-014 | Fixed with mandatory result/export labels and claim-removal tests. |
| 2 | A checker pass cannot imply source or policy completeness. | P3 | CR-014 | Fixed: result carries analytical scope plus source/policy completeness posture. |
| 3 | Backend-native diagnostics can contain unsafe or operationally restricted detail. | P3 | Error, Logging, and Data Policy | Fixed through quarantine and allowlisted minimized diagnostics. |

## Rust Systems Engineer

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Exact integer inputs can still overflow in intermediate arithmetic. | P2 | Exact Representation Rules / CR-004 | Fixed with checked `i128`/`u128` intermediates, checked conversion, and property/boundary tests. |
| 2 | `HashMap` iteration and unstable ties could defeat replay. | P3 | Exact Representation Rules | Fixed with ordered collections or explicit total ordering. |
| 3 | Edition/MSRV and release toolchain claims need executable dual lanes. | P3 | Verification Ladder | Resolved by Rust 2024/MSRV 1.85.0 plus MSRV and current-stable validation. |

## Scope Keeper

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Code Rigor could accidentally authorize package or solver implementation. | P2 | Scope and Gate | Fixed: it authorizes proof planning only and explicitly opens no scaffold, API, schema, CLI, or solver. |
| 2 | A multi-crate architecture would freeze boundaries prematurely. | P3 | Physical Package Boundary | Fixed: first slice is one library package; additional packages need demonstrated independent ownership. |
| 3 | RLINE roadmap could become an unreviewed cross-repo implementation commitment. | P3 | Portfolio Reuse Decision | Resolved: it is an evidence-gated backlog; RLINE work remains a separate child-repo wave and commit. |

## Source Custody Auditor

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Dependency review needs source, license, transitive, and reproducibility controls. | P2 | Dependency Policy | Fixed: all are required; Git and required local-patch dependencies are rejected for the baseline. |
| 2 | Realistic fixtures could import copyrighted or restricted operational data. | P3 | Data Policy | Fixed: fixture rights, transformations, and synthetic status are recorded; copying for realism is prohibited. |
| 3 | Errors/goldens could retain credentials, personal data, or unrestricted backend payloads. | P3 | Error, Logging, and Data Policy | Fixed through rejection/quarantine and minimized allowlisted diagnostics. |

## Synthesis

Roles reviewed: 8

P1 blockers: 0 | P2 issues: 8 | P3 notes: 16

Verdict: APPROVED-WITH-CONDITIONS

Top finding: exact checked arithmetic and independently qualified outcome
semantics must remain inseparable; otherwise a numerically convenient kernel or
backend status could become false scheduling truth.

Cross-role consensus: determinism, claim strength, authority labels, and
dependency direction must be executable invariants rather than documentation
conventions.

## Amendments Applied

1. Tightened exact objective normalization and added a total diagnostic order.
2. Added explicit cancellation/limit claim behavior and boundary tests.
3. Made analytical scope, completeness posture, non-authority labels, and
   minimized diagnostic custody mandatory on every user-facing boundary.

All P2 findings are fixed in `docs/vtrace/CODE_RIGOR.md`. P3 findings are either
fixed there or assigned to named adapter/pre-code work packages. No open P1 or
P2 finding remains, so Code Rigor reaches the repository fixed-point rule with
`pass_with_risk` for this stage only.
