---
skill: roles-check
topic: switchyard-wp004-rail-canary-entry
date: 2026-08-29
roles_used: 8
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# SWITCHYARD WP-004 Rail Canary Entry Roles Check

## Artifact Identification and Role Selection

Artifact: WP-004 implementation-entry amendment to `REVIEW.md` and Pulse 01.
Type: bounded implementation authorization. Domain signals: rail mapping,
semantic loss, exact time/resource constraints, custody, adapter ownership,
test architecture, evidence inheritance, and operational authority. All eight
installed roles apply.

## Review

### Scheduling Researcher

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Mapping a rail label cannot add a constraint family or protected-obligation semantics absent from the current checker. | P2 | Exact canary matrix | Fixed: a label maps only to an already representable exact predicate/category; otherwise it is `unsupported`. |
| 2 | A round trip can preserve fields while changing the decision question. | P3 | Loss rule | Preservation requires question-equivalent order, multiplicity, category, ownership, time/unit, custody, and authority—not field population. |
| 3 | A checked candidate cannot establish timetable or model feasibility. | P3 | Egress | The canary retains candidate-local truth and prohibits model, timetable, and granted-path strengthening. |

### Rail Capacity Planner

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | SWITCHYARD could accidentally define blocks, junctions, platforms, possessions, headways, or connection policy. | P2 | Authorized surface | Fixed: rail concepts remain opaque adapter-owned source tokens; only exact neutral resources, requirements, occupancies, and existing predicates cross. |
| 2 | Ordered paths may repeat resources; set-like normalization would be lossy. | P3 | Ordered path | Order and multiplicity must survive; reorder/dedup mutations fail. |
| 3 | Analytical output must never render as a granted or published train path. | P3 | Egress and authority | Exact non-authority label and claim-removal test are mandatory. |

### Aviation Slot Coordinator

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | WP-004 must not become a shared transport adapter that preauthorizes aviation semantics or WP-005. | P2 | Stop rule | Fixed: WP-005 retains separate entry and no rail result is inherited as aviation evidence. |
| 2 | Request, analytical candidate, and external allocation must remain distinct across domains. | P3 | Authority boundary | Rail requested/analytical/granted distinctions are retained without claiming a universal policy implementation. |
| 3 | Rail labels must not seed fairness, priority, or historic-right behavior in the neutral core. | P3 | Unsupported policy | Narrative labels are inert or unsupported unless identical existing exact semantics apply. |

### Disruption Operations Lead

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Possession and capacity-change tokens could be misread as an outage model, repair generator, or operational response. | P2 | Possession/capacity change | Fixed: only a complete finite exact capacity profile is checked; no disruption truth, response, repair, or commitment decision is added. |
| 2 | Transformation or basis revision changes must make prior receipts stale. | P3 | Immutable basis | Every receipt bonds exact canary, basis, source/custody, mapping, and result revisions. |
| 3 | A failed rendering cannot modify analytical truth. | P3 | Egress | Handoff fails independently while the neutral result remains unchanged. |

### Safety and Authority Guardian

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | “Rail canary L1” could be presented as rail correctness, safety, compliance, adoption, or permission to operate. | P2 | Entry/result | Fixed: all such claims are expressly prohibited; external GAUGE adoption remains open. |
| 2 | Headway/separation values are declared analytical premises, not certified safe rules. | P3 | Headway/separation | Owner/revision and exact unit must survive; no safe or standards-compliant label is available. |
| 3 | A feasible supplied candidate is not an allocation or dispatch decision. | P3 | Egress | Non-authority posture and claim-removal mutations are mandatory. |

### Rust Systems Engineer

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | IF-011 expectations could prematurely create a public schema/API or production mapper. | P2 | Physical boundary | Fixed: only test/support Rust and Markdown evidence; no `src`, manifest, lockfile, CI, serialization, or export change. |
| 2 | A test-only mapper must not substitute for production admission/checking. | P3 | L1 exit | Analytical cases traverse the existing production boundary; test logic compares mappings but invents no outcome. |
| 3 | Input-order changes must not alter receipt truth or semantic-loss classification. | P3 | Determinism | Permutation checks are mandatory under VER-004/006. |

### Scope Keeper

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | WP-004 could expand into GAUGE implementation, a calendar engine, real fixture acquisition, or the experiment harness. | P2 | Authorized/prohibited surface | Fixed with test-only synthetic scope and named GAUGE, Source Plan, and WP-008 boundaries. |
| 2 | This pulse must advance only Review. | P3 | Wave boundary | Only `REVIEW.md`, wave/pulse metadata, and the roles report change. |
| 3 | Later adoption/comparison/repair packages cannot inherit canary authorization. | P3 | Stop rule | Separate authorization and changesets are mandatory. |

### Source Custody Auditor

| # | Finding | Severity | Section | Recommendation / disposition |
|---:|---|---|---|---|
| 1 | Rail examples may embed standards text, operator data, real identifiers, or copyrighted timetable content despite a synthetic label. | P2 | Source Plan decision | Fixed: executable content is locally invented with opaque identities; all non-synthetic cases are payload-free metadata sentinels. |
| 2 | Public accessibility cannot be treated as redistribution permission. | P3 | Custody matrix | Explicitly prohibited; missing purpose/audience/derivation/disclosure permission denies use. |
| 3 | Synthetic canary evidence must not become observed rail or adopter evidence. | P3 | Result | EVID-VAL-002 and VAL-SCN-001 remain blocked by the external GAUGE package. |

## Synthesis

Roles reviewed: 8

P1 blockers: 0 | P2 issues: 8 fixed | P3 notes: 16 fixed or assigned

Verdict: `APPROVED-WITH-CONDITIONS`

Top finding: WP-004 remains product-neutral only if rail concepts are opaque,
adapter-owned source tokens and every unsupported or question-changing mapping
fails closed rather than teaching SWITCHYARD rail policy.

Cross-role consensus: authorize a locally invented test-only contract canary,
preserve exact loss/custody/authority receipts, and keep GAUGE adoption entirely
separate.

## Amendments Applied

1. Limited implementation to test/support and evidence surfaces with no
   production, dependency, schema, CI, or external-source change.
2. Added nine exact preservation/rejection rows covering ordered paths,
   resources, separation, obligations, capacity changes, time transformations,
   profiles, custody, and authority-safe egress.
3. Made question-changing loss fail closed and separated WP-004 canary L1 from
   GAUGE adopter L2, real validation, and every operational claim.

All P2 findings are fixed. P3 findings are fixed or assigned to WP-004 L1, the
external GAUGE adopter gate, WP-008, or separately reviewed later work. Fixed
point: `pass_with_risk` for WP-004 test-only entry.
