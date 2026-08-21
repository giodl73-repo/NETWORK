---
skill: simulate-contract
topic: switchyard-wp001-exact-foundation
date: 2026-08-21
gate_result: PASS
---

# SWITCHYARD WP-001 Contract Simulation

## Inputs

Contract: `docs/vtrace/REVIEW.md` WP-001 Authorization Contract and
`docs/vtrace/WORK_PACKAGES.md` WP-001 Exact Foundation, traced through
SPEC-001..005, DES-001..005/DES-014/015, and CR-001..014 as applicable.

Actual implementation: commit `f6361f4` (`Cargo.toml`, `src/`, `tests/`, CI and
assurance policy) plus the local L1 command receipts summarized below.

Type: component contract comparison. Depth: standard.

## Gate-token schema sweep

The following metadata satisfies the skill-level gate schema. It is audit
metadata only and does not become a SWITCHYARD product type or API.

| Field | Value | Schema result |
|---|---|---|
| census-distribution | 19 WP-001 contract elements distributed across exact representation, model, admission, assurance, tests, and exclusions | present / mechanism-distribution matched |
| gate-provenance | §S5.5-Sub-task-A | present / required identifier |
| gate-status | PASS | derived from all shared contract elements passing |
| attestation-by | Rust Systems Engineer | present |
| attestation-result | Exact representation, package, and assurance constraints conform at WP-001 L1 | present |
| verification-by | Scope Keeper | present |
| verification-result | No feasibility, solver, adapter, domain policy, I/O, publication, RLINE, or WP-002 surface is present | present |

Schema result: `SCHEMA-DIFF-COMPLETE`; no omission or type failure token applies.

## Element diff

| # | Expected contract element | Actual implementation / evidence | Severity if absent | Result |
|---:|---|---|---|---|
| 1 | Exactly one private/non-publishable library package. | One `switchyard-core` package; `publish = false`; private modules with root re-exports; no workspace. | P1 | pass |
| 2 | Rust 2024, MSRV 1.85.0, committed lockfile, unsafe forbidden. | Manifest, `rust-toolchain.toml`, `Cargo.lock`, and crate-level `#![forbid(unsafe_code)]`; both 1.85.0 and 1.95.0 pass. | P1 | pass |
| 3 | Opaque owner/entity/revision identities, not positions/display names. | Validated owner/namespace/local identities plus exact revision and artifact kind implement total ordering. | P1 | pass |
| 4 | Immutable parent/revision bonds with complete resolution. | Artifact headers own immutable reference/bond vectors; duplicate, unresolved, and cyclic bonds reject. | P1 | pass |
| 5 | Scenario-local `i64` ticks and checked time arithmetic. | `Tick` uses `i64`; add/subtract/difference use checked conversion/operations; overflow/underflow tests pass. | P1 | pass |
| 6 | Positive `u64` durations, exact scales/quantities, no float/tolerance. | Validated duration/scale and exact quantity types; checked add/subtract, `u128` scaling, unit/scale checks; source scan finds no floats. | P1 | pass |
| 7 | Half-open intervals with touching non-overlap. | Constructor enforces nonempty `[start,end)` and tests prove `[0,10)` does not overlap `[10,20)`. | P1 | pass |
| 8 | Finite horizon and explicit transformation/expansion receipts. | Time-domain record requires source/transform references, exact scale/horizon, and expansion receipt when recurrence was required. | P1 | pass |
| 9 | Every required evaluation-basis dimension is applicable with revisions or explicitly non-applicable. | All 12 dimensions are exhaustive; duplicates/missing entries and omitted applicable entity/source/authorization revisions reject. | P1 | pass |
| 10 | Applicable service profiles have revision, period, and comparison role. | Profile record carries header/revision, half-open covered period, and typed role; missing/out-of-horizon profiles reject. | P2 | pass |
| 11 | Neutral requests, operations, alternatives, resources, and requirements preserve identifiers/order. | Closed neutral records retain exact references/order; relationship/order/resource completeness and dimension mismatches reject. | P1 | pass |
| 12 | Constraint families are closed and unsupported required semantics are explicit. | Closed family enum plus `Unsupported` draft representation; admission returns `RejectionKind::Unsupported`. | P1 | pass |
| 13 | Hard/protected/soft/objective/relaxation/uncertainty remain distinct. | Typed category enum survives acceptance; protected-category mismatch rejects; no conversion code exists. | P1 | pass |
| 14 | Policy/applicability ownership remains consumer-declared. | Policy owner must match declaring identity; non-applicability carries owner/rationale; no default topology/fairness/priority exists. | P1 | pass |
| 15 | Source class, redistribution/payload posture, and declared authorization fail closed. | Five source classes, three redistribution states, payload posture, purpose/audience/action/revision records; missing/denied/conflicting decisions and prohibited payload reject. | P1 | pass |
| 16 | Deterministic stable admission and diagnostics. | `BTreeMap`/`BTreeSet`, explicit artifact total order, normalization, sorted/deduplicated diagnostics, and permutation equality test. | P1 | pass |
| 17 | Structural admission must not evaluate feasibility. | An operation duration exceeding its allowed window is intentionally admitted as well-formed; no feasible/infeasible type, checker, search, comparison, or repair path exists. | P1 | pass |
| 18 | Bounded work and typed input failures; no panic/index/I/O path. | Declared absolute/scenario limits, staged typed diagnostics, boxed outcome, no production unwrap/expect/panic/index, no filesystem/network/environment/process/thread use. | P1 | pass |
| 19 | Dependency, package, test, and prohibited-scope closure. | No dependencies/features; fmt/check/Clippy/tests/docs/tree/metadata/package/deny/audit pass; source scans find no domain/solver/unsafe/I/O surface; archive allowlist retains only 14 package files. | P1 | pass |

## Mismatch and limitation register

| ID | Severity | Observation | Disposition |
|---|---|---|---|
| CM-001 | P3 | Concrete root re-exports are visible even though compatibility is pre-1.0. | Accepted for WP-001; `publish = false`, no schema/serialization, and WP-008 owns any public compatibility contract. |
| CM-002 | P3 | Fuzz and mutation versions are fixed but their harnesses/results do not exist. | Correct for L1-only WP-001; creation/execution remains at the applicable L2 gate and is not waived. |
| CM-003 | P3 | Local receipts cover Windows; Linux receipts require remote CI. | Closed: PR #25 run `32513639906` passed pinned Rust 1.85.0 and 1.95.0 lanes on Windows and Ubuntu. |
| CM-004 | P3 | Accepted basis has no feasibility, stale-result, replay, or authority handoff object. | Required absence at WP-001; owned by WP-002 and later packages. |
| CM-005 | P3 | No external/observed adopter or user validation exists. | Product validation and GAUGE/TARMAC adoption remain blocked; synthetic structural evidence is not promoted. |

## Gate result

Element mismatches: 0 P1, 0 P2, 5 controlled P3 limitations.

Gate result: `PASS` for WP-001 component conformance at L1. The retained local
and remote Windows/Linux receipts pass. This result neither authorizes nor
verifies WP-002.
