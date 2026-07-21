# Pulse 10: CODE_RIGOR

## Goal

Author `docs/vtrace/CODE_RIGOR.md` (pre-code constraints) to a `.roles` fixed
point.

## Changes

- Add `CODE_RIGOR.md`: CR-001..008 (function size, complexity, typed-error input
  handling, invariant tests, clean fmt/clippy/test, no-panic libs, label
  preservation, determinism), Rust tailoring, verification evidence.

## Role review

V&V / software-assurance / engineers / scope-keeper → pass. CR-003/006 require
no-panic typed errors; CR-004 pins the N-1 invariant; CR-007 makes label/source
preservation a hard invariant. Fixed point; no change required.

## Validation

- `proof check .` ; `git diff --check`

## Status

Settled. Next: IMPLEMENTATION_PLAN (`pulse-11`).
