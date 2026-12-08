---
topic: r-series-reuse-audit
date: 2026-08-21
scope: TRACKER portfolio
decision: adopt-patterns-without-runtime-dependencies
---

# R-Series Reuse Audit

## Decision

SWITCHYARD should reuse proven portfolio conventions now, but it should not add
an R-series runtime dependency in its first implementation slice. RLINE is the
only product-neutral R-series kernel owner, yet its current graph and
multiobjective APIs use `f64`, while SWITCHYARD hard feasibility requires exact
integer time and capacity arithmetic. RPLAN and RCOUNT provide strong package,
canonicalization, verification, negative-fixture, and audit-transcript patterns,
but their domain models remain election-specific. RUNE is a later contract
evidence option, not a prerequisite for the first checker.

This preserves `ARCH-010`: extraction or dependency follows repeated stable
consumer pressure rather than anticipated reuse.

## Repositories Inspected

| Repository | Reusable evidence | Mismatch or boundary | SWITCHYARD disposition |
|---|---|---|---|
| RLINE `rgraph-core` | Deterministic graph traversal, explicit graph errors, stable tie ordering, connectivity and path kernels. | Weighted edges and path distances are `f64`; a scheduling resource-time network is not yet a demonstrated generic graph kernel. | Borrow validation and ordering patterns. Do not depend on it for the exact checker. Reassess after two concrete SWITCHYARD uses can name an unchanged product-neutral API. |
| RLINE `ropt-core` | Pareto dominance/fronts, deterministic seed derivation, exact and greedy budget selection, typed numeric failures. | Objective vectors are `f64`; budget selection is not scheduling feasibility or proof. | Use as design evidence for explicit fronts and seed-domain separation. Do not use it for hard feasibility or claim qualification. |
| RLINE `rstat-core` | Finite-value checks, deterministic summary/quantile behavior, L1/L2 numeric stress tests. | Statistical summaries are analytical evidence, not exact hard constraints. | Candidate for later soft-metric and benchmark analysis only; keep outputs unable to become hard truth without exact conversion. |
| RLINE `rctx-core` / `rhist-*` | Provenance, package identity, lineage, read/write verification. | Current records are generic but SWITCHYARD custody and revision bonds are not yet concrete Rust contracts. | Borrow append-only lineage and verifier separation. Reassess after the neutral artifact schema is stable. |
| RPLAN | Canonical hashing, portable package boundary, audit certificates, retained positive/negative fixtures, one-way dependency direction. | District-plan assignment semantics are product-specific. | Adopt package/checker/certificate testing patterns; no dependency. |
| RCOUNT | Independent verification, reconciliation, audit replay, structured failure fixtures, optional bridges rather than core coupling. | Election-count and risk-limiting-audit semantics are out of scope. | Adopt independent replay and optional-adapter patterns; no dependency. |
| RUNE | Versioned neutral descriptors, compatibility checking, retained registries/evidence packets, compile-fail tests. | The first slice has no stable public Rust contract to describe; early derives would freeze vocabulary. | Defer adoption until types and schema reach a reviewed compatibility boundary. Never make RUNE output define scheduling semantics. |
| RALLY | Seeded deterministic runs, structured findings, comparison and evidence-packet conventions, ordered maps. | Game mechanics and its current RNG are not scheduling or statistical guarantees. SCENARIUM is the extracted neutral evidence owner. | Do not add a new RALLY dependency. Borrow only the scenario-to-run-to-evidence shape through SCENARIUM evaluation. |
| ROUTE | Mature Applied Systems gates, service-truth labeling, source custody, bounded graph/simulation checks, VTRACE Code Rigor precedent. | ROUTE is a domain product and must not become an upstream library. | Borrow gate and non-claim discipline; no code dependency. |

## Adjacent Non-R-Series Evidence

SCENARIUM is the strongest portfolio precedent for a small public Rust evidence
crate: explicit Rust 2021/MSRV 1.74, ordered deterministic serialization,
structured failures, retained fixtures, Clippy-as-error, package checks, and a
real adoption/deletion test. SWITCHYARD should borrow that release discipline.
It should evaluate an adapter only after its own scenario/result contracts are
stable; the first checker must not depend on a generic evidence packet to be
correct.

## Adoption Rules

1. **Pattern reuse is immediate.** Typed errors, stable ordering, retained
   positive/negative fixtures, independent checking, append-only lineage, and
   locked release gates enter Code Rigor.
2. **Runtime reuse is evidence-gated.** A dependency needs a named capability,
   exact semantic match, compatible numeric posture, license review, maintenance
   owner, and a net deletion or interoperability benefit.
3. **Extraction needs repeated pressure.** Move a SWITCHYARD kernel to RLINE only
   after at least two real uses inside SWITCHYARD or a second independent
   consumer demonstrate the same product-neutral API and tests.
4. **Adapters point inward.** GAUGE, TARMAC, RUNE, SCENARIUM, and future solver
   adapters may translate at boundaries; they do not define the neutral model.
5. **No TRACKER-relative builds.** Local peer patches are developer conveniences,
   never required build correctness. Released or pinned sources must reproduce
   independently of the portfolio checkout.

## Recommendation

Proceed to Code Rigor with `adopt-patterns-without-runtime-dependencies`. The
first Rust slice should remain a single SWITCHYARD-owned exact candidate-checker
package. Revisit RLINE, RUNE, and SCENARIUM separately after the first retained
checker fixtures establish actual API pressure.

## RLINE Upstream Enablement Backlog

RLINE's stated purpose is generic graph, math, statistics, and optimization
kernels. The current mismatch is a roadmap input, not a reason to fork those
kernels permanently. After SWITCHYARD proves a local exact shape, open a
separate RLINE wave for the smallest independently useful upgrades:

| Candidate | Generic acceptance evidence | Extraction trigger |
|---|---|---|
| Exact weighted graph kernel | Integer/rational weight abstraction; checked path accumulation; deterministic total tie order; overflow and disconnected fixtures; no scheduling vocabulary. | SWITCHYARD and one other consumer use the same trait and error semantics. |
| Exact objective/dominance kernel | Generic totally ordered exact components with declared direction; lexicographic, epsilon, and Pareto operations; no hidden scalarization; stable fronts. | Two consumers demonstrate the same comparison contract without adapters that re-encode policy. |
| Checked quantity primitives | Unit/scale-bearing exact values, checked add/subtract/multiply/convert, structured range/scale errors, property tests. | Repeated identical arithmetic types occur across at least two product-neutral kernels. |
| Deterministic proof/certificate helpers | Versioned basis bond, claim scope, checker revision, canonical ordering, and independent verification hooks. | At least two domains produce equivalent claim-scoped certificates; product outcome vocabularies remain downstream. |
| Kernel conformance corpus | Positive, negative, overflow, permutation, replay, and cross-platform fixtures consumable without TRACKER-relative paths. | A candidate extraction exists and both source and adopter pass the same retained corpus. |

The migration sequence is: prove locally, specify the neutral seam, implement
and release in RLINE, run source/adopter equivalence tests, switch SWITCHYARD to
the released dependency, then delete the local duplicate. RLINE changes and
SWITCHYARD adoption remain separate child-repo commits and reviews; TRACKER
records their dependency order only after both are reproducible.
