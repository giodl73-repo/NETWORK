# Pulse 03: Candidate Outcome Interfaces

## Goal

Propagate the settled outcome Specification into encoding-neutral result,
qualification, conflict, handoff, error-mapping, and compatibility semantics.

## Allowed changes

- `docs/vtrace/INTERFACES.md`;
- the WP-002 candidate-outcome Interfaces role report;
- this pulse and its wave ledger.

## Decision

IF-004 through IF-006 now carry `candidate violates constraints` as a
candidate-local primary outcome. It requires one complete rejected-candidate
bond and checker-established violations. It cannot be converted into model
infeasibility, invalid input, no repair, authority denial, causality, minimality,
or operational judgment. Consumers unable to preserve the new exhaustive class
are incompatible with the successor outcome contract.

## Validation

- `git diff --check`;
- IF-004/005/006, error mapping, and compatibility inspection;
- eight installed roles, 24 findings, zero open P1/P2;
- Requirements, Specification, and Design remain unchanged in this pulse; and
- Cargo/Rust remain unchanged with no WP-002 authorization claim.

## Status

Settled with `pass_with_risk` for the outcome Interfaces amendment only. Design
alignment is next and remains unopened in this pulse.
