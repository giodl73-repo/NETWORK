# Pulse 02: Candidate Outcome Specification

## Goal

Propagate the settled candidate-violation requirement into the controlled
Specification Baseline without choosing a Rust surface or checker algorithm.

## Allowed changes

- `docs/vtrace/SPECIFICATION_BASELINE.md`;
- the WP-002 candidate-outcome Specification role report;
- this pulse and its wave ledger.

## Decision

SPEC-006 through SPEC-009 now define candidate violation and model
infeasibility as mutually exclusive, evidence-scoped outcomes. Candidate
violation retains the rejected candidate bond and correction handoff. It cannot
become feasibility, model infeasibility, no repair, authority denial, causality,
or minimality without separate evidence.

## Validation

- `git diff --check`;
- exact SPEC-006..009, CONTRACT-002, and SPEC-NF-002 inspection;
- eight installed roles, 24 findings, zero open P1/P2;
- Requirements and Interfaces remain unchanged in this pulse; and
- Cargo/Rust remain unchanged with no WP-002 authorization claim.

## Status

Settled with `pass_with_risk` for the outcome Specification amendment only.
The Interfaces outcome amendment is next and remains unopened in this pulse.
