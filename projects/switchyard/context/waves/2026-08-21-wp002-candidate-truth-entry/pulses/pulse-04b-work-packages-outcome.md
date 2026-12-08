# Pulse 04b: Candidate Outcome Work Packages

## Goal

Align the WP-002 entry, product, and exit contracts with the settled candidate-
violation outcome and the exact semantics required before checker code.

## Allowed changes

- `docs/vtrace/WORK_PACKAGES.md`;
- the WP-002 Work Packages role report;
- this pulse and its wave ledger.

## Decision

WP-002 may produce feasible candidate, candidate violation, invalid, stale,
internal failure, or incomplete evaluation under deterministic precedence. It
cannot produce model infeasibility or no repair. Entry additionally requires a
reviewed typed payload and evidence contract for every authorized constraint
family; the existing structural family/category/reference record is not enough
to infer an executable predicate.

## Validation

- `git diff --check`;
- WP-002 table, product, entry, exit, oracle, package, and gate inspection;
- eight installed roles, 24 findings, zero open P1/P2;
- Requirements, Specification, Interfaces, Design, Verification, Validation,
  and Trace remain unchanged; and
- Cargo/Rust remain unchanged with no WP-002 authorization claim.

## Status

Settled with `pass_with_risk` for Work Packages alignment only. Verification
alignment is next and remains unopened in this pulse.
