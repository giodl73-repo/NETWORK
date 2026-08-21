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

## Sequencing

1. **VTRACE foundation:** settle mission, operating scenarios, requirements,
   target specification, architecture, interfaces, design, and code rigor one
   artifact at a time.
2. **Pre-code proof plan:** define verification, validation, trace, review,
   crate boundaries, solver boundary, fixtures, and work packages.
3. **Neutral feasibility slice:** only after the gate, implement a minimal
   resource/time feasibility model and job-shop control fixture.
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
