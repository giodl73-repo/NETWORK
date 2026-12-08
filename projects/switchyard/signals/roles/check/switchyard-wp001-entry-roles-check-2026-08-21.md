---
skill: roles-check
topic: switchyard-wp001-entry
date: 2026-08-21
roles_used: 8
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# SWITCHYARD WP-001 Entry Roles Check

## Artifact

Artifact: WP-001 wave, pre-manifest pulse, `deny.toml`, and
`rust-toolchain.toml`.

Type: implementation entry checkpoint. Depth: standard. All eight roles apply
because this checkpoint fixes the only authorized package boundary before code.

## Scheduling Researcher

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | A foundation package could silently include feasibility or a candidate checker. | P2 | Product surface | Fixed: typed structural admission is the only result; all analytical outcomes are forbidden. |
| 2 | Contradictory but well-formed constraints could be rejected as invalid. | P3 | Admission boundary | Assigned to implementation tests: structural validity remains distinct from feasibility. |
| 3 | Property tooling could introduce randomized, irreproducible evidence. | P3 | Assurance tools | Fixed: WP-001 uses deterministic exhaustive matrices with stable cases. |

## Rail Capacity Planner

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Exact resource/time records could gain rail headway, path, or authority semantics. | P2 | Non-goals | Fixed: domain vocabulary, standards, civil time, allocation, and adapters are prohibited. |
| 2 | Half-open intervals could be described as a rail separation rule. | P3 | Product surface | Fixed: separation remains an explicit later neutral constraint, not inferred policy. |
| 3 | Synthetic fixtures could resemble operator data. | P3 | Custody | Fixed: invented neutral fixture identities/values carry synthetic labeling. |

## Aviation Slot Coordinator

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Capacity records could acquire slot, priority, fairness, seasonal, or coordinator policy. | P2 | Non-goals | Fixed: all aviation vocabulary/policy and allocation authority are prohibited. |
| 2 | Admission might be labeled slot acceptance. | P3 | Product surface | Fixed: results are structural only and explicitly non-operational. |
| 3 | A generic resource identity might be confused with airport ownership. | P3 | Model | Assigned to code/docs: identities are opaque and infer no domain or authority. |

## Disruption Operations Lead

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Revision bonds could grow repair/staleness evaluation in WP-001. | P2 | Scope | Fixed: bonds are represented and validated only; replay, staleness classification, and repair stay blocked. |
| 2 | Missing references could be filled for convenience. | P3 | Admission | Assigned to negative tests: unresolved or conflicting bonds reject deterministically. |
| 3 | Entry failure could be bypassed by creating the manifest first. | P3 | Pulse sequencing | Fixed: checkpoint artifacts are committed before manifest creation. |

## Safety and Authority Guardian

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Package creation could be mistaken for analytical or operational readiness. | P2 | Decision | Fixed: manifest authorization is not implementation, verification, validation, or authority evidence. |
| 2 | “Accepted” could imply approved service. | P3 | Product result | Fixed: accepted means structurally admitted only. |
| 3 | Library docs could omit the non-authority boundary. | P3 | Closeout | Assigned to crate/package documentation and final source inspection. |

## Rust Systems Engineer

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Package name, MSRV, metadata, lockfile, dependencies, features, and assurance tools were provisional. | P2 | Entry tables | Fixed with dated collision checks and exact package/tool/configuration decisions. |
| 2 | New assurance tools require newer Rust than the library MSRV. | P3 | Tool lanes | Fixed: tools execute under pinned current stable and do not alter MSRV evidence. |
| 3 | Fuzz setup would create another Cargo package. | P3 | Fuzz control | Fixed: version is pinned, but harness creation remains blocked until applicable L2 authorization. |

## Scope Keeper

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | A new implementation wave could continue into WP-002 after foundation closure. | P2 | Stop rule | Fixed: the wave ends after WP-001 L1 and explicitly blocks the checker. |
| 2 | CI/tool configuration could become a workspace or product feature. | P3 | Package boundary | Fixed: assurance-only configuration; one library and no features. |
| 3 | RLINE or consumer adapters could appear as helpful dependencies. | P3 | Dependencies | Fixed: no dependencies and no cross-repository changes. |

## Source Custody Auditor

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Implementation entry could begin downloading domain fixtures. | P2 | Source decision | Fixed: no external payload; invented neutral synthetic fixtures only. |
| 2 | A crates.io 404 could be treated as ownership of the name. | P3 | Identity | Fixed: dated collision evidence is expressly not a reservation. |
| 3 | Structural custody records could imply authentication or privacy protection. | P3 | Deferred claims | Fixed: authentication, encryption, persistence, redaction, and secure deletion remain absent. |

## Synthesis

Roles reviewed: 8

P1 blockers: 0 | P2 issues: 8 | P3 notes: 16

Verdict: APPROVED-WITH-CONDITIONS

Top finding: the entry checkpoint must open one structural-admission package
without opening feasibility, domain policy, evidence claims, or later work.

Cross-role consensus: fail closed, keep the package dependency-free and
domain-neutral, preserve honest greenfield status, and stop before WP-002.

## Amendments Applied

1. Fixed exact identity, metadata, MSRV, lockfile, dependency/feature, and tool
   decisions before manifest creation.
2. Made structural-only outcomes, source restrictions, domain/authority
   non-claims, and one-package scope explicit.
3. Added deterministic assurance allocation and a mandatory WP-001 stop rule.

All P2 findings are fixed. P3 findings are fixed or assigned to exact WP-001
implementation tests, documentation, L1 closeout, or later authorized gates.
