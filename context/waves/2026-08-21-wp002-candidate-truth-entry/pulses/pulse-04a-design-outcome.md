# Pulse 04a: Candidate Outcome Design

## Goal

Align the deterministic checker and outcome mapper with the settled candidate-
violation Interfaces without selecting or implementing Rust surfaces.

## Allowed changes

- `docs/vtrace/DESIGN.md`;
- the WP-002 candidate-outcome Design role report;
- this pulse and its wave ledger.

## Decision

Only one complete, current, representable, fully qualified candidate reaches the
candidate-truth fork: an empty violation set yields `feasible candidate`; a
nonempty deterministic set yields `candidate violates constraints`. Invalid,
stale, internal-failure, and incomplete conditions take precedence and cannot be
overwritten. Model infeasibility and no repair are unavailable in WP-002.

## Validation

- `git diff --check`;
- checker pipeline, outcome precedence, evidence, identity/replay, and fault
  mapping inspection;
- eight installed roles, 24 findings, zero open P1/P2;
- Requirements, Specification, Interfaces, and Work Packages remain unchanged;
  and
- Cargo/Rust remain unchanged with no WP-002 authorization claim.

## Status

Settled with `pass_with_risk` for Design alignment only. Work Packages alignment
is next and remains unopened in this pulse.
