---
skill: roles-check
topic: switchyard-wp002-candidate-outcome-work-packages
date: 2026-08-21
roles_used: 8
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# SWITCHYARD WP-002 Candidate Outcome Work Packages Roles Check

## Artifact Identification and Role Selection

Artifact: `docs/vtrace/WORK_PACKAGES.md`; type: implementation work-package
contract alignment. Domain signals: exact constraint payloads, candidate
checking, result precedence, oracle independence, limits/cancellation, conflict
evidence, package boundaries, authority, custody, and core L2. All eight
installed roles were selected.

## Review

### Scheduling Researcher

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | A family tag plus references does not define an exact executable scheduling predicate. | P2 | WP-002 entry | Fixed with a family-by-family typed payload/semantics prerequisite. |
| 2 | Candidate rejection could still be described as infeasibility in exit fixtures. | P3 | WP-002 exit | Fixed to candidate satisfaction/violation truth only. |
| 3 | Oracle and production projections need the same semantic domain without shared evaluation code. | P3 | WP-002 entry/exit | Fixed as an explicit projection and independence gate. |

### Rail Capacity Planner

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Precedence, separation, capacity, and quota meaning cannot be inferred from reference order. | P2 | WP-002 entry | Fixed by exact payload/reference-kind/applicability contracts. |
| 2 | Candidate conflict evidence must remain bound to the exact checked inventory. | P3 | WP-002 product | Fixed in result bonds. |
| 3 | Candidate truth cannot grant, reject, or prioritize a train path. | P3 | Scope/authority | Preserved by analytical-only and non-authority bonds. |

### Aviation Slot Coordinator

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | A violated candidate must not become airport-capacity infeasibility or an allocation denial. | P2 | WP-002 product/exit | Fixed by unavailable model-infeasibility and authority claims. |
| 2 | Policy meaning cannot be guessed from constraint family names. | P3 | WP-002 entry | Fixed with reject/unsupported posture for unrepresented semantics. |
| 3 | No TARMAC mapping, fairness rule, or airport policy belongs in WP-002. | P3 | Package boundary | Preserved in the existing single-library neutral slice. |

### Disruption Operations Lead

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Exit did not enforce precedence among invalid, stale, failure, incomplete, and candidate truth. | P2 | WP-002 product/exit | Fixed with complete-qualification and non-overwrite rules. |
| 2 | Cancellation before versus after qualification needs exact retained cases. | P3 | WP-002 exit | Fixed in the fixture contract. |
| 3 | No-repair cannot arise from one failed or absent candidate. | P3 | WP-002 prohibited claims | Fixed as unavailable until later qualification. |

### Safety and Authority Guardian

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | A checker result could be read as operational authorization if scope bonds were optional. | P2 | WP-002 product | Fixed with mandatory non-authority and exact-basis bonds. |
| 2 | Candidate satisfaction does not establish safety, legality, or source completeness. | P3 | Product/exit | Preserved as prohibited claim strengthening. |
| 3 | Model infeasibility requires a later independent qualifier. | P3 | WP-002/WP-011 boundary | Preserved and made absent by construction in WP-002. |

### Rust Systems Engineer

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Coding against the current structural `Constraint` record would force hidden semantics or under-checking. | P2 | WP-002 entry | Fixed by blocking code on exact typed family/candidate contracts. |
| 2 | Package/API/dependency and rollback surfaces were not explicit entry bonds. | P3 | WP-002 entry | Fixed: existing library, private changes, no new dependency/crate/I/O. |
| 3 | Input-range and derived-overflow faults need different outcome fixtures. | P3 | WP-002 exit | Fixed in core-L2 evidence cases. |

### Scope Keeper

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | “All result classes” pulled WP-011 model-proof outcomes into WP-002. | P2 | WP table/exit | Fixed to WP-002-applicable classes with stronger claims unavailable. |
| 2 | Work Packages alignment could be mistaken for code authorization. | P3 | Gate/pulse | Fixed: separate entry review and no Rust authorization. |
| 3 | No generator, solver, harness, serialization, CLI, or adapter belongs here. | P3 | WP-002 entry | Preserved in the bounded package surface. |

### Source Custody Auditor

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Result identity omitted the checked inventory and checker/contract revision. | P2 | WP-002 product | Fixed in mandatory result bonds. |
| 2 | Fixture custody and safe diagnostics remain required at core L2. | P3 | WP-002 entry/exit | Preserved in evidence planning and bonds. |
| 3 | Oracle inputs must be projected synthetic values, not shared production evaluation objects. | P3 | WP-002 entry | Fixed by the independent projection contract. |

## Synthesis

Roles reviewed: 8

P1 blockers: 0 | P2 issues: 8 | P3 notes: 16

Verdict: APPROVED-WITH-CONDITIONS

Top finding: WP-002 cannot truthfully check a constraint family until its full
exact payload, reference kinds, applicability, and violation evidence are
fixed; the present structural record is not executable semantics.

Cross-role consensus: authorize only a single-library, exact, independently
checked candidate-truth slice; keep model infeasibility, no repair, domain
policy, operational authority, generators, and harnesses outside WP-002.

## Amendments Applied

1. Added the exact family/candidate semantics entry gate and bounded physical
   package/API surface.
2. Replaced ambiguous valid/infeasible and all-result exit language with the
   six WP-002-applicable outcomes and deterministic precedence.
3. Strengthened result bonds, independent projections, fault-origin fixtures,
   and claim-removal evidence.

All P2 findings are fixed. P3 findings are fixed or assigned to Verification,
Validation, Trace, the WP-002 entry review, and core L2. Fixed point:
`pass_with_risk` for Work Packages alignment only. Verification remains
unopened.
