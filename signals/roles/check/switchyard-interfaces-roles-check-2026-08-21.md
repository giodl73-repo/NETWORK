---
skill: roles-check
topic: switchyard-interfaces
date: 2026-08-21
roles_used: 8
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# SWITCHYARD Interfaces Roles Check

## Artifact and Roles

Artifact: `docs/vtrace/INTERFACES.md`; type: target semantic interface contract.

All eight installed roles were selected because these contracts govern neutral
scheduling semantics, adapters, evaluation capabilities, evidence, repair,
authority, implementation constraints, and source custody.

## Review

### Scheduling Researcher

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Unsupported scope before invocation and a backend contradicting advertised support had an ambiguous outcome mapping. | P2 | IF-003 / Error Mapping | Make pre-invocation unsupported input invalid and post-selection contradiction an internal failure. |
| 2 | Candidate feasibility, search completeness, and optimality need distinct fields. | P3 | IF-004/005/007 | Preserve checked-candidate and search/claim posture separately. |
| 3 | Minimal conflict and no-repair claims require claim-specific evidence. | P3 | IF-004/006/007 | Retain qualified scope and forbid inference from absent candidates. |

### Rail Capacity Planner

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Deferring time representation could permit silent civil-time, recurrence, or exception normalization at the adapter. | P2 | Common Envelope | Require source time-basis and explicit transformation receipts now. |
| 2 | Ordered paths, repeated resource use, connections, and coupling must survive as more than identifiers. | P3 | Common Envelope / IF-011 | Preserve order, multiplicity, hierarchy, and round-trip evidence. |
| 3 | Requested, candidate, and granted/published paths need distinct kinds. | P3 | IF-011 | Extend the domain authority-kind distinction to rail. |

### Aviation Slot Coordinator

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Capacity mapping could retain an identity while losing resource dimension, time/profile basis, owner, or aggregation consequence. | P2 | IF-011 | Require each capacity declaration to preserve those semantics. |
| 2 | Movement request, analytical candidate, and coordinator allocation must remain distinct. | P3 | IF-011 | Require separate semantic kinds through ingress and egress. |
| 3 | Standards, fairness, historic rights, and allocation rules remain TARMAC/coordinator-owned. | P3 | Deferrals | Keep exact mappings and policy outside the neutral interface. |

### Disruption Operations Lead

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | A repair candidate could omit a baseline commitment and make the omission look like an authorized removal. | P2 | IF-007 | Require complete baseline and newly proposed commitment lineage. |
| 2 | Zero candidates must not mean no repair unless bounded completion is qualified. | P3 | IF-004/005/007 | Retain exact completion and bound posture. |
| 3 | Changed limits, cancellation, or disruption revisions must stale or reclassify comparison. | P3 | IF-003/008 | Keep them in exact basis and replay records. |

### Safety and Authority Guardian

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | “Permitted next handoff” could be implemented as executable approval or operations commands. | P2 | IF-005 | Restrict it to advisory routing and enumerate prohibited actuation. |
| 2 | Rendering and migration may preserve or weaken but never upgrade claim strength. | P3 | Shared States / IF-011 | Retain monotone evidence and failed-handoff behavior. |
| 3 | External decisions cannot mutate analytical results. | P3 | IF-008 / Authority | Preserve external provenance only. |

### Rust Systems Engineer

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Interface negotiation lacked a deterministic selection and no-silent-downgrade rule. | P2 | Compatibility / IF-003 | Require one recorded compatible revision and feature/evidence preservation. |
| 2 | Unbounded structural input can defeat later resource controls before backend invocation. | P3 | Common Envelope | Add declared input/reference/output structural limits. |
| 3 | Rust types, errors, wire formats, and version notation remain premature. | P3 | Deferrals | Preserve semantics while assigning representation to Design/Code Rigor. |

### Scope Keeper

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Passenger-service vocabulary in IF-009 could become mandatory for job-shop or other neutral consumers. | P2 | IF-009 | State that each subsection is applicability-gated and may be non-applicable. |
| 2 | Semantic records must not imply JSON, files, a CLI, or a network service. | P3 | Scope | Retain encoding-neutral status and explicit deferrals. |
| 3 | Adapter mappings must not turn SWITCHYARD into a standards registry or vertical suite. | P3 | IF-011 | Leave source standards and policy with adopters. |

### Source Custody Auditor

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Aggregate or derived outputs may disclose restricted inputs through inference even without raw payload. | P2 | IF-010 | Require independent disclosure review for aggregates, small groups, links, and combinations. |
| 2 | Backend logs and fault material need restricted-intermediate posture. | P3 | IF-010 | Route all diagnostics through authorization-aware projection. |
| 3 | Mapping preservation claims need future test/source evidence rather than field-presence assertions. | P3 | IF-011 | Require evidence references and adopter-owned primary sources. |

## Synthesis

Roles reviewed: 8

P1 blockers: 0 | P2 issues: 8 | P3 notes: 16

Verdict: APPROVED-WITH-CONDITIONS

Top finding: interface failures must distinguish unsupported declared input from
a selected backend contradicting its own advertised capability.

Cross-role consensus: exact basis, category, time, capacity, commitment,
evidence, custody, and authority semantics must survive every boundary without
forcing domain-specific or implementation-specific representation.

## Amendments

1. Clarified capability negotiation, deterministic contract selection,
   no-silent-downgrade behavior, structural limits, and exact failure mapping.
2. Strengthened time-transformation, capacity, authority-kind, commitment-
   lineage, and applicability contracts for cross-domain fidelity.
3. Restricted handoffs to advisory routing and extended custody projection to
   inference, aggregate, linked-identifier, and diagnostic leakage.

All P2 findings are fixed. P3 notes are resolved in the interface artifact or
assigned to Design, Code Rigor, Source Plan, adopter mapping, or proof planning.
Fixed point: `pass_with_risk` for Interfaces only. Design remains unopened.
