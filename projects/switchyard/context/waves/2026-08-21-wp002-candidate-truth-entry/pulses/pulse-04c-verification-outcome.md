# Pulse 04c: Candidate Outcome Verification

## Goal

Align WP-002 outcome fixtures and the independent exhaustive oracle with the
settled candidate-local violation contract.

## Allowed changes

- `docs/vtrace/VERIFICATION.md`;
- the WP-002 Verification role report;
- this pulse and its wave ledger.

## Decision

The oracle classifies invalid versus complete candidates and, only for a
complete candidate, exact-basis satisfaction versus candidate violation with
normalized violation tuples. It never emits or implies model infeasibility or
no repair. VER-002 covers the six WP-002-applicable classes and deterministic
precedence; stronger claims remain WP-011 work.

## Validation

- `git diff --check`;
- VER-002/003, oracle purpose/domain/algorithm, fixture, evidence, stop-rule,
  and current-status inspection;
- eight installed roles, 24 findings, zero open P1/P2;
- upstream contracts plus Validation and Trace remain unchanged; and
- existing WP-001 Cargo/Rust remain unchanged with no WP-002 core-L2 claim.

## Status

Settled with `pass_with_risk` for Verification alignment only. Validation
alignment is next and remains unopened in this pulse.
