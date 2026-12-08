# Pulse 02: Exact Model and Admission

## Goal

Implement the bounded WP-001 product contract without entering candidate
checking or feasibility.

## Implemented surface

- one private-module `switchyard-core` Rust library with root re-exports;
- validated opaque owner/entity/revision identities and immutable parent bonds;
- checked `i64` ticks, positive `u64` durations/scales, exact quantities, and
  half-open intervals;
- explicit artifact kinds, all twelve evaluation-basis dimensions, applicable
  revision sets, non-applicability declarations, service-profile coverage, and
  consumer-owned policy declarations;
- neutral requests, ordered operations, alternatives, resources, requirements,
  closed constraint families, and distinct constraint categories;
- synthetic/public/licensed/restricted/pointer-only source posture plus
  revisioned declared authorization records; and
- deterministic staged admission returning accepted, invalid, unsupported, or
  denied, with sorted typed diagnostics and no feasibility result.

Accepted collections normalize by full owner/namespace/local identity,
revision, and artifact kind. Parent cycles, duplicate identities/revisions/
bonds/order, unresolved or mismatched references, missing applicable revisions,
unsupported semantics, horizon/quantity mismatch, custody denial, and declared
limit violations fail closed.

## Retained synthetic tests

Fourteen integration tests cover:

- a complete accepted neutral basis and declaration-order invariance;
- a contradictory/impossible but structurally well-formed basis remaining
  accepted for later feasibility checking;
- checked time/quantity overflow, underflow, dimension, scale, duration, and
  half-open touching behavior;
- missing/denied/conflicting authorization and incomplete source metadata;
- missing applicability, unsupported constraints, category mismatch, expansion
  receipt, horizon, order, reference, resource, limit, identity, revision, and
  parent-cycle failures; and
- preservation of the declared hard constraint category.

All values and identities are invented and labeled synthetic. No domain or
external source payload is present.

## Initial verification

Rust 1.85.0 `cargo fmt`, `cargo check`, strict Clippy, and all-target tests pass
with 14 integration tests. `cargo-deny 0.20.2` and `cargo-audit 0.22.2` pass on
the dependency-free locked graph. The local host denies creation of the usual
repository `target/` directory, so receipts set
`CARGO_TARGET_DIR=C:\src\codex-targets\switchyard`; this changes only disposable
build placement, not source, features, dependencies, or command semantics.

## Status

Implementation complete for closeout review. L1 MSRV/current-stable commands,
package inspection, Linux/Windows CI, contract simulation, and eight-role
fixed-point review remain open. WP-002 remains blocked.
