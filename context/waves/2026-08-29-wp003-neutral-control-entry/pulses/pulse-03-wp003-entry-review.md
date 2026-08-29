# Pulse 03: WP-003 Neutral Control Entry Review

## Goal

Decide whether a synthetic job-shop control can enter implementation without
expanding the settled candidate-checking contract or inheriting real-world
validation claims.

## Basis

The Review binds child-repository main
`b1ac33cdd8377bcacee3bd1bf41347bdf471b029`, retained WP-002 core-L2 evidence,
and the WP-002 `simulated_pass` receipt. The simulation is sufficient only for
this synthetic entry decision.

## Decision

`pass_with_risk`: after this Review merges, WP-003 may add a test-only scenario
builder, invented neutral job-shop fixtures, focused integration tests, and
job-shop L2 evidence inside the existing package. Every scenario must use the
production admission and supplied-candidate checker boundary.

The fixed corpus covers saturation, omission, hard latest finish, permutation,
fail-closed protected/policy/preemption cases, and independent-branch evidence.
`ObjectivePosture` remains `NotEvaluated`; unsupported objectives, fairness,
protected-obligation, queue-policy, partial-runtime, search, and repair
semantics cannot be invented.

## Boundary

This pulse changes documentation and review evidence only. It authorizes no
production Rust, new API, crate, dependency, scheduler/generator, solver,
dispatcher, adapter, schema/CLI, external source, RLINE/TRACKER change, domain
claim, or operational authority.

## Status

Settled at the eight-role fixed point with zero open P1/P2 findings. Pulse 04
may open separately after this Review merges.
