# Pulse 04e: Candidate Outcome Trace

## Goal

Restore bidirectional trace across candidate-local outcomes, later model-level
claims, their owning packages, and their verification/validation evidence.

## Allowed changes

- `docs/vtrace/TRACE.md`;
- the WP-002 Trace role report;
- this pulse and its wave ledger.

## Decision

WP-002 owns six candidate-truth/degraded classes and closes only the first
three staged trace rows. Model infeasibility belongs to WP-011 qualification;
no repair requires WP-007 supplied-repair truth plus WP-011 completion
qualification. Neither stronger claim may borrow WP-002 checker/oracle evidence.

## Validation

- `git diff --check`;
- forward/reverse outcome, package, verification, validation, evidence, status,
  and orphan inspection;
- eight installed roles, 24 findings, zero open P1/P2;
- upstream VTRACE contracts remain unchanged; and
- Cargo/Rust remain unchanged with no WP-002 authorization claim.

## Status

Settled with `pass_with_risk` for Trace alignment only. The WP-002 entry review
is next and remains a separate gate.
