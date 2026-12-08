---
skill: roles-check
topic: switchyard-wp001-exact-foundation
date: 2026-08-21
roles_used: 8
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# SWITCHYARD WP-001 Exact Foundation Roles Check

## Artifact

Artifact: committed WP-001 Rust implementation `f6361f4`, retained tests,
package/CI/assurance configuration, and contract simulation.

Type: Rust component and work-package closeout. Depth: standard. All eight roles
apply because the first product code establishes the neutral model boundary.

## Scheduling Researcher

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | `Accepted` could be mistaken for a feasible basis. | P2 | Crate docs / admission tests | Fixed: structural-only non-claims are explicit and an impossible but well-formed basis is retained as accepted. |
| 2 | Unsupported semantics could collapse into invalid or infeasible. | P3 | Rejection classification | Fixed: `Unsupported` is a distinct primary rejection with a retained fixture. |
| 3 | Input order could become priority. | P3 | Normalization | Fixed: semantic total ordering and permutation equality affect presentation only; no allocation behavior exists. |

## Rail Capacity Planner

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Exact intervals/resources could embed rail headway, path, or authority policy. | P2 | Model/source inspection | Fixed: only neutral records/families exist; separation must be explicit and no rail vocabulary or adapter exists. |
| 2 | Half-open touching could be marketed as sufficient railway separation. | P3 | Interval contract | Fixed: docs describe interval mechanics only; headway remains an explicit later consumer rule. |
| 3 | Structural acceptance could look like a granted train path. | P3 | Outcome boundary | Fixed: no feasibility, service, grant, dispatch, or authority result type exists. |

## Aviation Slot Coordinator

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Capacity/policy declarations could acquire slot, fairness, historic-right, or seasonal defaults. | P2 | Neutral model | Fixed: policy ownership is explicit and no aviation, slot, fairness, priority, or civil-time behavior exists. |
| 2 | `AcceptedBasis` could be confused with an allocated slot. | P3 | Crate docs | Fixed: it is explicitly structural and non-operational. |
| 3 | Coordinator authorization could be inferred from declared source authorization. | P3 | Custody model | Fixed: the authorization is source-use/purpose/audience posture only and creates no allocation authority. |

## Disruption Operations Lead

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Revision bonds could silently grow stale-result, comparison, or repair semantics. | P2 | Package scope | Fixed: WP-001 only admits exact revisions; no baseline comparison, replay, handoff, or repair code exists. |
| 2 | Missing references or operation resources could be defaulted. | P3 | Completeness checks | Fixed: unresolved relationships and missing requirements reject with typed diagnostics. |
| 3 | Contradictory hard declarations could be rejected as malformed. | P3 | Feasibility boundary | Fixed: the retained impossible-window case proves contradiction remains for the later checker. |

## Safety and Authority Guardian

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | The first Rust package could be described as scheduling or operational readiness. | P2 | Claims/status | Fixed: only structural admission is claimed; all validation, adoption, safety, regulatory, and authority evidence remains blocked. |
| 2 | “Authorization” could imply authenticated identity or permission. | P3 | Source model | Fixed: records represent caller-declared decisions only; no identity provider, credential, or authentication behavior exists. |
| 3 | Package output might omit the non-authority warning. | P3 | Library documentation | Fixed at crate root and closeout docs; no user-facing result/export surface exists. |

## Rust Systems Engineer

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Strict review found an input-dependent `matches[0]`, an oversized outcome enum, and an overbroad package archive. | P2 | Admission/outcome/package | Fixed: safe `first()`, boxed accepted basis, and a 14-file package allowlist; Clippy/package verification pass. |
| 2 | Assurance tools newer than the package MSRV could raise the claimed baseline. | P3 | Tooling | Fixed: tools run under pinned stable 1.95.0; library/build/tests independently pass 1.85.0. |
| 3 | Large fixture helpers exceed the 60-line soft cap. | P3 | Tests/support | Accepted with local CR-001 rationale at 64/62 lines to keep complete cross-record and unit-bond variants auditable; production functions remain within the cap. |

## Scope Keeper

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Foundational modeling could accidentally implement WP-002 candidate truth. | P2 | Source/API scan | Fixed: no candidate, feasibility, conflict, checker, outcome qualification, generator, comparison, repair, replay, or solver surface exists. |
| 2 | Package/CI setup could create a workspace or feature matrix. | P3 | Manifest | Fixed: one package, no features, no dependencies, and `publish = false`. |
| 3 | RLINE, GAUGE, TARMAC, or TRACKER could become build inputs. | P3 | Repository boundary | Fixed: no dependency/cross-repo change; TRACKER-relative build paths are absent. |

## Source Custody Auditor

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Source metadata could be accepted without complete posture or coherent authorization. | P2 | Custody admission | Fixed: class-specific metadata, payload/redistribution, exact purpose/audience, and missing/denied/conflicting authorization fixtures fail closed. |
| 2 | Synthetic tests could be presented as observed scheduling evidence. | P3 | Fixture custody | Fixed: all fixture identities/values are invented and explicitly synthetic; closeout claims structural conformance only. |
| 3 | Errors/debug output could leak unrestricted payload. | P3 | Diagnostics | Fixed for WP-001: diagnostics carry only typed codes/stages and opaque IDs; there is no payload, serializer, logger, or output projection. |

## Synthesis

Roles reviewed: 8

P1 blockers: 0 | P2 issues: 8 | P3 notes: 16

Verdict: APPROVED-WITH-CONDITIONS

Top finding: the first code must make structural acceptance useful without
creating even an accidental feasibility, domain-policy, or authority result.

Cross-role consensus: the implementation holds that boundary, fails malformed/
unsupported/denied input closed, and stops after the retained remote L1
evidence passes.

## Amendments Applied

1. Fixed unsafe input indexing and large outcome representation found during
   strict code review.
2. Added exact basis-coverage, authorization-revision, relationship, arithmetic,
   limit, package-allowlist, and adversarial evidence controls.
3. Preserved one-package/no-dependency/no-domain/no-feasibility scope and an
   explicit WP-001 stop before the checker.

All P2 findings are fixed. P3 findings are fixed or assigned to WP-002/L2,
adopter/Validation gates, WP-008 compatibility, or later Source Plan reopening.
Local and remote L1 evidence passed; the implementation is at fixed point.
