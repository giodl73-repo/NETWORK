---
skill: roles-check
topic: switchyard-source-plan
date: 2026-08-21
roles_used: 8
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# SWITCHYARD Source Plan Roles Check

## Artifact Identification

Artifact: `docs/vtrace/SOURCE_PLAN.md`

Type: pre-code source custody, authorization, fixture, derivation, projection,
retention, and incident plan.

Domain signals: restricted/personal/operational data, standards rights, Rust
memory, solver/backend boundaries, domain adapters, benchmarking, diagnostics,
authority, and cross-repo custody.

Depth: standard. All eight installed roles are selected because custody changes
can alter analytical truth, domain mappings, repair handoff, and safety claims.

## Scheduling Researcher

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Custody denial lacked stage-specific product outcome mapping. | P2 | Authorization Decision Model | Fixed with admission/capability/retention/projection/stale mappings that never fabricate infeasibility. |
| 2 | A minimized backend view could silently weaken the scheduling question. | P3 | Minimization | Resolved: semantic insufficiency stops invocation; hard/protected elements cannot be omitted. |
| 3 | Derived aggregates could appear analytically complete after withholding. | P3 | Derivation / Projection | Resolved: denial and withheld state stay distinct from zero/non-applicable/unavailable. |

## Rail Capacity Planner

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | GAUGE adoption could be interpreted as permission to copy restricted operational rail payload. | P2 | Fixture Ownership | Fixed: actual restricted/licensed payload reopens Source Plan before adoption. |
| 2 | Rail standards/source bytes must remain GAUGE-custodied and pointer-first. | P3 | Standards / Fixtures | Resolved through GAUGE ownership and SWITCHYARD synthetic canary/receipt only. |
| 3 | A source update must stale the path analysis rather than silently refresh it. | P3 | Standards and Domain Sources | Resolved by explicit source/custody/mapping revision behavior. |

## Aviation Slot Coordinator

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | TARMAC adoption could be interpreted as permission to copy airline/airport restricted material. | P2 | Fixture Ownership | Fixed: actual restricted/licensed payload requires reopened review; synthetic canary and safe receipt are the default. |
| 2 | Capacity and policy source ownership must survive minimization. | P3 | Principals / Mapping | Resolved: TARMAC asserts mapping/owner/loss, not broader rights or allocation authority. |
| 3 | Output withholding cannot turn a request/candidate into an allocation. | P3 | Projection | Resolved through sufficient-projection failure and strengthening tests. |

## Disruption Operations Lead

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Revocation/staleness at handoff needed a distinct behavior. | P2 | Failure Mapping | Fixed: new work/current handoff stops on stale/revoked custody without rewriting historical evidence. |
| 2 | Incident response must freeze downstream repair promotion, not only the source fixture. | P3 | Incident Posture | Fixed through distribution/evidence/adopter freeze and recipient assessment. |
| 3 | External accept/reject/revise authority remains separate from custody authorization. | P3 | Principals | Resolved: it is a new provenance event and cannot strengthen analysis. |

## Safety and Authority Guardian

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Caller-supplied authorization could be mistaken for authenticated access control. | P2 | Trust Boundary | Fixed: every first-slice decision is labeled `declared authorization`; real identity binding remains prohibited. |
| 2 | A failed audience projection must not change or selectively beautify the result. | P3 | Projection / Failure Mapping | Resolved: underlying result is preserved and insufficient handoff fails closed. |
| 3 | Source custody does not certify correctness, safety, approval, or compliance. | P3 | Principals / Scope | Resolved explicitly for source owners, adapters, engine, and decision makers. |

## Rust Systems Engineer

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | “Invocation lifetime” could imply secure memory zeroization. | P2 | Storage / Deletion | Fixed: ordinary Rust drop makes no zeroization/swap/dump/host-security guarantee; payload prohibition is the control. |
| 2 | Source pointers and stable pseudonyms can leak even without payload values. | P3 | Minimization | Fixed with audience-safe aliases and an authorized resolution boundary. |
| 3 | Core logging could bypass the structured projection contract. | P3 | Diagnostics | Resolved: core initializes no logger and returns allowlisted structured diagnostics only. |

## Scope Keeper

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Source Plan could accidentally authorize security/storage implementation. | P2 | Scope / First Slice | Fixed: no identity provider, access service, credentials, encryption, persistence, network, acquisition, or code is authorized. |
| 2 | Concrete schema/digest decisions belong to WP-008, not this artifact. | P3 | Source Record / Deferrals | Resolved as semantic fields only with named later gate. |
| 3 | RLINE and adopter custody remain separate repository decisions. | P3 | Fixture Ownership | Resolved through owner-local source fixtures and future TRACKER/RLINE gate. |

## Source Custody Auditor

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Synthetic data could be a disguised or lightly perturbed restricted record. | P2 | Derivation | Fixed: first-slice synthetic fixtures use invented entities/values; derivation from real sensitive data requires authorization and reopening. |
| 2 | Incident handling must address clones, caches, packages, and recipients rather than promise Git deletion. | P3 | Incident Posture | Fixed through downstream assessment/notification and explicit non-erasure claim. |
| 3 | Public accessibility alone does not justify committed bytes. | P3 | Source Classes / Standards | Resolved through pointer-first handling and explicit redistribution review. |

## Synthesis

Roles reviewed: 8

P1 blockers: 0 | P2 issues: 8 | P3 notes: 16

Verdict: APPROVED-WITH-CONDITIONS

Top finding: custody enforcement must not be confused with solver truth or with
authenticated real-world access control.

Cross-role consensus: deny by default, keep source payload with its owner,
minimize every boundary, preserve withheld/lineage state, and reopen the plan
before any actual restricted, persistent, networked, or backend use.

## Amendments Applied

1. Added stage-specific custody failure mapping without infeasibility leakage.
2. Labeled first-slice decisions as declared—not authenticated—authorization and
   removed zeroization/pointer-safety overclaims.
3. Tightened synthetic/adopter payload rules and incident/downstream handling.

All P2 findings are fixed. P3 findings are fixed or assigned to Source Plan
reopening, WP-008, external adopter L2, WP-009/010, or the future TRACKER/RLINE
gate. Source Plan reaches fixed point with implementation still blocked.
