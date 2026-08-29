# Pulse 04: WP-003 Implementation and Verification

## Goal

Implement and verify the authorized invented job-shop control on the unchanged
WP-002 admission and supplied-candidate checker boundary.

## Immutable basis

- entry Review merge: `055bf1fca551447fdd2b053739d791e8d4a9e8ba`;
- implementation commit: `3fa786e686f7aafb3c5b0a9d194d211fe5c5ae7e`;
- PR: #40; exact final-head CI receipt retained on the PR;
- fixtures: `tests/support/mod.rs` and `tests/wp003_neutral_control.rs`.

## Evidence

- Eight exact controls pass: saturation, omission, latest finish, permutation,
  protected fail-closed, undeclared preemption, inert policy label, and
  independent branches.
- Saturation retains `[10,20)`, observed quantity 3, limit 2, and participating
  references; it remains one supplied-candidate violation.
- The full active suite passes 52 tests: 14 WP-001, 27 WP-002, two oracle, one
  deterministic property, and eight WP-003 controls.
- `ORACLE-DOMAIN-001` reproduces 462,484 cases and all three prior digests with
  zero mismatch. Both 100k campaigns reproduce their exact seeds, counts, and
  digests.
- Strict format/check/Clippy/doc, package/tree/metadata, dependency/license/
  advisory, mutation, MSRV/current, and Windows/Linux gates pass.
- Contract simulation reports 0 P1 and 0 open P2 mismatches. Eight roles report
  0 P1, 8 P2 fixed, and 16 P3 fixed or assigned.

## Scope and non-claims

Only test/support Rust and evidence changed. Production Rust, public API,
manifest, lockfile, CI, dependency, scheduler/generator, solver, dispatcher,
adapter, schema/CLI, external source, and TRACKER remain unchanged.

The result verifies transport-neutral expression of the tested exact boundary.
It does not validate users, adopters, objectives, fairness, protected service,
model feasibility, optimization, safety, allocation, dispatch, or operations.

## Decision

`pass_with_risk` for WP-003 job-shop L2 Verification. EVID-VER-003 is settled.
The separate WP-003 Validation component remains pending and blocks full WP-003
closure and later package entry.
