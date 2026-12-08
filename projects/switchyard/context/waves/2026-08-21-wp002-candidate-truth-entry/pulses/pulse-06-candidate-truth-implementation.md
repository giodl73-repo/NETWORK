# Pulse 06: Candidate Truth Implementation

## Goal

Implement only the reviewed WP-002 supplied-candidate checker contract in the
existing dependency-free Rust library package.

## Implemented surface

- exact candidate selections, placements, assignments, checker revision, and
  complete accepted-artifact revision bonds;
- typed admission payloads for `DomainRange`, `Selection`, `Precedence`,
  `TimeWindow`, `ExclusiveResource`, and `CumulativeResource` only;
- exact horizon-covering resource-capacity segments, with static capacity
  normalized to one segment;
- deterministic validity-first checking, release-before-acquire event sweeps,
  bounded counters, cooperative cancellation checkpoints, and atomic
  qualification;
- exactly the six authorized primary outcomes, typed established violations,
  explicit assumptions, custody/evaluation/objective/non-authority postures,
  and normalized candidate snapshots; and
- in-memory replay classification for identical, changed, stale,
  checker-incompatible, and unavailable evidence.

No generator, search, solver, model-infeasibility proof, no-repair claim,
comparison, repair, adapter, schema, CLI, serialization, dependency, second
crate, ambient I/O, or operational authority surface was added.

## Retained synthetic tests

Fourteen WP-002 integration tests cover feasible and violating candidates,
all six family surfaces, exact profile boundaries, malformed/legacy input,
out-of-horizon input, stale scenario/artifact/checker bonds, derived overflow,
checked-item and sweep limits, cancellation before and after result bonding,
input permutation, and replay identity/change/unavailable classification.
The fourteen WP-001 tests remain green. Every fixture is invented and
synthetic.

## Initial verification

Current local Rust passes formatting, all-target tests, strict all-target/all-
feature Clippy, doctests, private-item documentation, and `git diff --check`.
The eight installed roles produced 24 findings; all eight P2 amendments are
implemented and no P1/P2 remains.

## Status

Implementation is complete for this pulse. Pulse 07 remains separate and must
run the frozen independent oracle, adversarial/property/fuzz-style, mutation,
MSRV/current-stable Windows/Linux, dependency/license/advisory, packaging,
contract, custody, claim-removal, and final role evidence before WP-002 can
close at core L2.
