# Pulse 08a: Code Rigor

## Goal

Select the Rust, numeric, dependency, safety, validation, and physical-package
constraints needed for proof planning without opening implementation.

## Inputs

- settled Specification, Architecture, Interfaces, and Design;
- the scheduling-method literature and major-systems survey;
- a local audit of RLINE, RPLAN, RCOUNT, RUNE, RALLY, ROUTE, and SCENARIUM; and
- all eight repository roles at standard depth.

## Scope

- Rust edition/MSRV and one-package first-slice boundary;
- exact integer representations, checked intermediate arithmetic, deterministic
  ordering, typed errors, bounds, cancellation, and non-authority labels;
- dependency, feature, unsafe, source-custody, fixture, and compatibility policy;
- L0/L1/L2 validation and adversarial test families; and
- an evidence-triggered path for future generic kernel extraction into RLINE.

## Non-goals

- Cargo manifest, source tree, Rust types/functions, schema, CLI, or CI workflow;
- solver product, SDK, backend protocol, certificate format, or benchmark winner;
- immediate RLINE/RUNE/SCENARIUM dependency or cross-repo implementation; and
- domain policy, operational data, allocation, dispatch, or safety authority.

## Validation

- all eight roles reviewed at standard depth;
- no open P1 or P2 finding;
- all Design/Architecture Code Rigor deferrals resolved or reassigned to a named
  pre-code work package;
- `git diff --check` and governance placeholder scan pass; and
- no `Cargo.toml`, `src/`, or Rust source exists.

## Status

Settled. `docs/vtrace/CODE_RIGOR.md` reached an eight-role fixed point: 0 P1,
8 P2 fixed, and 16 P3 fixed or assigned. The companion R-series audit adopts
proven portfolio patterns without adding a premature dependency and records a
separate prove-local/extract/equivalence/adopt sequence for RLINE. Decision:
`pass_with_risk` for Code Rigor only. The pre-code proof plan remains unopened,
and no implementation or solver is authorized.
