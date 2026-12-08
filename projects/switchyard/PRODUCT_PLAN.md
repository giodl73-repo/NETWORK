# SWITCHYARD Product Plan

## Thesis

Complex scheduling becomes reviewable when resource/time constraints, policy
choices, infeasibility, and repair tradeoffs are explicit artifacts rather than
hidden inside a solver score or operator spreadsheet.

## Product outcome

SWITCHYARD should let an analyst provide versioned requests, resources,
constraints, objectives, and disruptions; determine whether a plan is
feasible; inspect the cause of infeasibility; compare bounded repairs; and
replay the result deterministically.

## Implementation destination

SWITCHYARD is intended to become a working Rust scheduling engine, not a
documentation-only study. After the pre-code gate, the implementation should
include:

- a product-neutral Rust core that represents and evaluates resource- and
  time-constrained schedules;
- explainable feasibility, conflict, comparison, and bounded-repair behavior;
- a command-line and scenario harness for deterministic experiments and
  regression evidence; and
- stable adapter boundaries through which GAUGE, TARMAC, and future consumers
  supply domain semantics without moving their policy into the core.

The current principles-first work determines the semantic contracts that code
must honor. It deliberately postpones crate boundaries, public APIs, algorithms,
and solver selection until Architecture, Interfaces, Design, Code Rigor, and
the verification and validation plans justify those choices.

## Sequencing

1. **VTRACE foundation:** settle mission, operating scenarios, requirements,
   target specification, architecture, interfaces, design, and code rigor one
   artifact at a time.
2. **Pre-code proof plan:** define verification, validation, trace, review,
   crate boundaries, solver boundary, fixtures, and work packages.
3. **Rust foundation and neutral feasibility slice:** only after the gate,
   establish the reviewed Rust structure and implement a minimal resource/time
   feasibility model with a job-shop control fixture.
4. **Rail adoption:** let GAUGE own and validate a rail adapter and cyclic
   timetable scenario.
5. **Aviation adoption:** let TARMAC own and validate an aviation adapter and
   declared-capacity scenario.
6. **Disruption repair:** add bounded repair alternatives only after baseline
   feasibility and explanations are trustworthy.

## Non-goals

- reservations, ticketing, booking, pricing, or revenue management;
- live dispatch, signalling, air-traffic control, or operational authority;
- turn-by-turn routing or a replacement for ROUTE;
- demand, weather, infrastructure-capacity, or travel-time forecasting;
- generic workflow or AI-agent orchestration;
- hiding policy priorities in an undocumented weighted objective;
- selecting a solver, schema, public API, or Cargo workspace during mission.

## Consumer gate

SWITCHYARD remains shared infrastructure only while GAUGE and TARMAC provide two
real, independently validated adopter paths. Reusable kernels may move to RLINE
only after repeated, stable needs are demonstrated.
