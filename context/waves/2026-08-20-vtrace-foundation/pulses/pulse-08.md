# Pulse 08: Design

## Goal

Select exact neutral scheduling semantics, invariants, checker behavior,
comparison/repair posture, and the capability bakeoff without selecting a
solver product or opening code.

## Inputs

- settled Specification, Architecture, and twelve semantic Interfaces;
- the nineteen-source scheduling algorithm and proof-strategy literature review;
- the major-systems workload and boundary findings; and
- all eight repository roles at standard depth.

## Scope

- scenario-local integer time, half-open intervals, finite recurrence expansion,
  exact hard-feasibility quantities, and stable ordering;
- first-baseline neutral entity and hard-constraint vocabulary;
- deterministic candidate checking and claim-specific qualification;
- explicit multiobjective, baseline-local repair, profile, network-form, and
  resilience design;
- a capability-family bakeoff and smallest coherent post-gate Rust slice; and
- controlled deferrals to Code Rigor, Source Plan, proof planning, and adopter
  validation.

## Non-goals

- solver product or dependency selection;
- Rust edition, MSRV, crates, APIs, serialization, CLI, or source code;
- standards versions or adapter implementations;
- concrete consumer policy measures;
- performance thresholds or benchmark claims; and
- Code Rigor or right-side proof artifacts.

## Validation

- all twelve `IF-*` contracts allocated;
- nineteen-source literature threshold and all four tiers complete;
- all eight roles reviewed at standard depth;
- no open P1 or P2 finding;
- no Code Rigor artifact, Cargo manifest, or Rust source; and
- repository governance validation commands pass.

## Status

Settled. The nineteen-source literature review met its standard-depth threshold,
and `docs/vtrace/DESIGN.md` allocates all twelve target interfaces and reached an
eight-role fixed point: 0 P1, 8 P2 fixed, and 16 P3 resolved or assigned to
named later stages. Decision: `pass_with_risk` for Design only. Code Rigor
remains unopened.
