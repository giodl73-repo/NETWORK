# Wave: WP-001 Exact Foundation

## Goal

Implement one private Rust library package that either admits a complete finite
exact neutral scheduling basis or rejects it structurally, without evaluating
feasibility.

## Authorization

Final Review commit `118b4d4c122f6d6d4037edfb7ac285e00b0e3186`
authorizes WP-001 entry only. This wave stops after WP-001 L1 closure. WP-002 and
all later product, adopter, solver, RLINE, publication, and TRACKER work remain
blocked.

## Pulse table

| Pulse | Title | Status | Outcome |
|---:|---|---|---|
| 01 | Pre-manifest entry | settled | Package identity, metadata, dependency/features, tool versions/configuration, toolchains, source posture, and exclusions reached eight-role fixed point before manifest creation. |
| 02 | Exact model and admission | settled | Implemented the bounded WP-001 contract with fourteen retained synthetic integration tests and no feasibility surface. |
| 03 | L1 and closeout | complete | Contract simulation, eight-role fixed point, pinned Windows/Linux MSRV/stable L1, assurance, and package inspection pass. |

## Success criteria

- one `switchyard-core` library package with a committed lockfile;
- Rust 2024, MSRV 1.85.0, `#![forbid(unsafe_code)]`, no runtime dependencies,
  no features, and no ambient I/O;
- validated exact identity, revision, time, quantity, interval, category,
  applicability, custody, and finite-basis structures;
- deterministic typed admission with no feasibility result;
- VER-001, VER-004, VER-016, and VER-017 L1 evidence passes; and
- all eight roles and the WP-001 contract simulation reach fixed point.

## Non-goals

- candidate checking, feasibility, explanation, generation, optimization,
  comparison, repair, replay, solver/backend, CLI, schema, or serialization;
- filesystem/network/persistence, logging initialization, credentials, or
  external source acquisition;
- rail/aviation semantics or adapters, runtime queue/fairness policy, RLINE,
  publication, cross-repository work, or TRACKER pointer updates.

## Stop rule

An entry-check failure, open P1/P2, unsupported accepted input, unchecked hard
arithmetic, nondeterminism, hidden dependency/I/O, domain/authority leakage,
custody failure, or unavailable required L1 check blocks closure. Do not weaken
the contract. Do not begin WP-002 in this wave.

## Outcome

WP-001 is complete at L1. The wave stops here: no checker, feasibility result,
solver, adapter, adopter evidence, or operational claim was created.
