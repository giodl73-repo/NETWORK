# Pulse 09a: Implementation Plan

## Goal

Sequence the future Rust product work without authorizing code or selecting a
solver.

## Inputs

- all settled left-side artifacts through Code Rigor;
- the major-systems and scheduling-method research;
- the R-series reuse audit and upstream enablement backlog; and
- all eight repository roles at standard depth.

## Scope

- one-package, checker-first implementation sequence;
- exact admission, candidate checking, qualification/replay, comparison,
  supplied-candidate repair, neutrality proof, capability bakeoff, and
  conditional generator stages;
- cross-repo sequencing for optional later RLINE extraction; and
- branch, rollback, integration, custody, authority, and stop rules.

## Non-goals

- implementation authorization, Cargo/Rust, solver or dependency selection;
- final work-package entry/exit contracts or verification commands;
- validation acceptance thresholds, complete trace, or final review; and
- immediate RLINE changes or TRACKER pointer updates.

## Validation

- all 31 specifications and 14 Code Rigor constraints map to the sequence;
- all eight roles reviewed with no open P1/P2;
- `git diff --check` and placeholder scan pass; and
- no Cargo manifest, source tree, or Rust source exists.

## Status

Settled as a sequence, with implementation decision `deferred`. The standard
roles review found 0 P1, 8 P2 fixed, and 16 P3 fixed or assigned. Exact admission
and independent checking precede comparison/repair; neutrality precedes the
capability bakeoff; a generator remains conditional; RLINE extraction requires
separate upstream proof and a second consumer. `WORK_PACKAGES.md` is next and
remains unopened.
