# Pulse 01: Candidate Outcome Requirements

## Goal

Close the blocking mismatch between the candidate-checker design and the
exhaustive primary-outcome taxonomy before WP-002 code is authorized.

## Allowed changes

- `docs/vtrace/REQUIREMENTS.md`;
- the WP-002 candidate-outcome Requirements role report;
- this pulse, its wave ledger, and `context/waves/PHASES.md`.

## Decision

Add `candidate violates constraints` as a primary outcome distinct from
`infeasible`. The former is established by checking one complete supplied
candidate; the latter remains a model-scope claim requiring separate qualified
evidence. Candidate rejection, limit, cancellation, fault, or search behavior
cannot establish model infeasibility.

## Validation

- `git diff --check`;
- exact REQ-006/007/009/010 inspection;
- eight installed roles, 24 findings, zero open P1/P2;
- Specification, Interfaces, Design, Rust, and Cargo remain unchanged; and
- no WP-002 implementation authorization is claimed.

## Status

Settled with `pass_with_risk` for the outcome Requirements amendment only. The
Specification outcome amendment is next and remains unopened in this pulse.
