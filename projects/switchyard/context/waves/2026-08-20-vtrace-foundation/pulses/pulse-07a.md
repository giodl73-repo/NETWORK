# Pulse 07a: Interfaces

## Goal

Define SWITCHYARD's semantic input, capability, evidence, result, repair,
replay, service, custody, adapter, and harness contracts without selecting a
representation or implementation.

## Inputs

- the settled 31-item Specification Baseline and nine contract families;
- the settled logical Architecture and its ten controlled deferrals;
- the systems-survey requirements for standards-aware, loss-detecting adapters
  and visualization-ready evidence; and
- all eight repository roles at standard depth.

## Scope

- twelve target semantic interfaces;
- common identity, revision, purpose, audience, provenance, and custody envelope;
- applicability, constraint, evidence, outcome, and compatibility semantics;
- loss-detecting ingress and egress adapter records;
- solver-independent capability and evidence-qualification exchange; and
- complete mapping of all 31 target specifications.

## Non-goals

- Rust APIs, crates, or implementation types;
- schemas, serialization, file layout, or CLI commands;
- solver, algorithm, or proof-format selection;
- standards/message versions or adopter mappings;
- time, calendar, numeric, persistence, concurrency, or deployment design; and
- Cargo manifests or source code.

## Validation

- all 31 `SPEC-*` items allocated to one or more `IF-*` contracts;
- every interface has owner, consumer, semantics, compatibility, and failure
  posture;
- all eight roles reviewed at standard depth;
- no open P1 or P2 finding;
- no Design artifact, Cargo manifest, or Rust source; and
- repository governance validation commands pass.

## Status

Settled. `docs/vtrace/INTERFACES.md` defines twelve semantic surfaces, maps all
31 target specifications, and reached an eight-role standard-depth fixed point:
0 P1, 8 P2 fixed, and 16 P3 resolved or assigned to named later stages.
Decision: `pass_with_risk` for Interfaces only. Design remains unopened.
